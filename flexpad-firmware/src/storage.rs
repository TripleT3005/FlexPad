use crc::{CRC_32_ISO_HDLC, Crc};

// Constants

pub const SLOT_SIZE: u32 = 32 * 1024;
pub const SLOT_COUNT: u32 = 2;
pub const PARTITION_SIZE: u32 = SLOT_SIZE * SLOT_COUNT;
pub const HEADER_SIZE: usize = 16;
const MAGIC: [u8; 4] = *b"FPC1";
// The flash driver writes whole 32-bit words only.
const WORD_SIZE: usize = 4;
const CHUNK_SIZE: usize = 256;
// Smallest erasable unit of the ESP32-S3 flash.
const SECTOR_SIZE: usize = 4096;
const ERASED: u8 = 0xFF;

// Flash access

pub trait ConfigFlash {
    type Error;

    fn read(&mut self, offset: u32, bytes: &mut [u8]) -> Result<(), Self::Error>;
    fn write(&mut self, offset: u32, bytes: &[u8]) -> Result<(), Self::Error>;
    fn erase(&mut self, from: u32, to: u32) -> Result<(), Self::Error>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageError<E> {
    Flash(E),
    TooLarge,
}

impl<E> From<E> for StorageError<E> {
    fn from(error: E) -> Self {
        StorageError::Flash(error)
    }
}

// Slots

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredConfig {
    pub slot: u32,
    pub sequence: u32,
    pub length: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Header {
    sequence: u32,
    length: u32,
    crc: u32,
}

impl Header {
    fn encode(&self) -> [u8; HEADER_SIZE] {
        let mut bytes = [0; HEADER_SIZE];
        bytes[..4].copy_from_slice(&MAGIC);
        bytes[4..8].copy_from_slice(&self.sequence.to_le_bytes());
        bytes[8..12].copy_from_slice(&self.length.to_le_bytes());
        bytes[12..].copy_from_slice(&self.crc.to_le_bytes());
        bytes
    }

    fn decode(bytes: &[u8; HEADER_SIZE]) -> Option<Self> {
        let word = |index: usize| {
            u32::from_le_bytes([
                bytes[index],
                bytes[index + 1],
                bytes[index + 2],
                bytes[index + 3],
            ])
        };
        (bytes[..4] == MAGIC).then(|| Self {
            sequence: word(4),
            length: word(8),
            crc: word(12),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadedConfig {
    pub stored: StoredConfig,
    pub accepted: bool,
}

pub const fn max_data_size() -> usize {
    SLOT_SIZE as usize - HEADER_SIZE
}

pub fn load<F: ConfigFlash>(
    flash: &mut F,
    buffer: &mut [u8],
) -> Result<Option<StoredConfig>, F::Error> {
    let mut best: Option<StoredConfig> = None;
    for slot in 0..SLOT_COUNT {
        let Some(found) = read_slot(flash, slot, buffer)? else {
            continue;
        };
        if best.is_none_or(|current| found.sequence > current.sequence) {
            best = Some(found);
        }
    }
    if let Some(found) = best {
        read_slot(flash, found.slot, buffer)?;
    }
    Ok(best)
}

// The newest slot is returned even when its content is rejected, so that the next save
// overwrites it instead of an older slot whose higher sequence would win after a restart.
pub fn load_checked<F: ConfigFlash>(
    flash: &mut F,
    buffer: &mut [u8],
    accept: impl FnOnce(&[u8]) -> bool,
) -> Result<Option<LoadedConfig>, F::Error> {
    Ok(load(flash, buffer)?.map(|stored| LoadedConfig {
        stored,
        accepted: accept(&buffer[..stored.length]),
    }))
}

fn read_slot<F: ConfigFlash>(
    flash: &mut F,
    slot: u32,
    buffer: &mut [u8],
) -> Result<Option<StoredConfig>, F::Error> {
    let base = slot * SLOT_SIZE;
    let mut header_bytes = [0; HEADER_SIZE];
    flash.read(base, &mut header_bytes)?;
    let Some(header) = Header::decode(&header_bytes) else {
        return Ok(None);
    };
    let length = header.length as usize;
    let padded = length.next_multiple_of(WORD_SIZE);
    if length > max_data_size() || padded > buffer.len() {
        return Ok(None);
    }
    flash.read(base + HEADER_SIZE as u32, &mut buffer[..padded])?;
    if crc32(&buffer[..length]) != header.crc {
        return Ok(None);
    }
    Ok(Some(StoredConfig {
        slot,
        sequence: header.sequence,
        length,
    }))
}

pub fn save<F: ConfigFlash>(
    flash: &mut F,
    current: Option<StoredConfig>,
    data: &[u8],
) -> Result<StoredConfig, StorageError<F::Error>> {
    if data.len() > max_data_size() {
        return Err(StorageError::TooLarge);
    }
    let (slot, sequence) = match current {
        Some(stored) => (
            (stored.slot + 1) % SLOT_COUNT,
            stored.sequence.wrapping_add(1),
        ),
        None => (0, 1),
    };
    let base = slot * SLOT_SIZE;
    let used = (HEADER_SIZE + data.len()).next_multiple_of(SECTOR_SIZE) as u32;
    flash.erase(base, base + used)?;
    erase_leftovers(flash, base + used, base + SLOT_SIZE)?;

    let mut chunk = [0xFF; CHUNK_SIZE];
    let mut offset = 0;
    while offset < data.len() {
        let length = (data.len() - offset).min(CHUNK_SIZE);
        let padded = length.next_multiple_of(WORD_SIZE);
        chunk[..length].copy_from_slice(&data[offset..offset + length]);
        chunk[length..padded].fill(0xFF);
        flash.write(base + (HEADER_SIZE + offset) as u32, &chunk[..padded])?;
        offset += length;
    }

    let header = Header {
        sequence,
        length: data.len() as u32,
        crc: crc32(data),
    };
    flash.write(base, &header.encode())?;
    Ok(StoredConfig {
        slot,
        sequence,
        length: data.len(),
    })
}

// Leftovers of a larger or interrupted save are never read, because the CRC covers only the
// stored length, but they may still hold macro texts of an older profile. Only sectors that are
// not blank are erased, so that a typical save keeps its short pause.
fn erase_leftovers<F: ConfigFlash>(flash: &mut F, from: u32, to: u32) -> Result<(), F::Error> {
    let mut chunk = [0; CHUNK_SIZE];
    for sector in (from..to).step_by(SECTOR_SIZE) {
        let end = sector + SECTOR_SIZE as u32;
        if !is_blank(flash, sector, end, &mut chunk)? {
            flash.erase(sector, end)?;
        }
    }
    Ok(())
}

fn is_blank<F: ConfigFlash>(
    flash: &mut F,
    from: u32,
    to: u32,
    chunk: &mut [u8; CHUNK_SIZE],
) -> Result<bool, F::Error> {
    for offset in (from..to).step_by(CHUNK_SIZE) {
        flash.read(offset, chunk)?;
        if chunk.iter().any(|&byte| byte != ERASED) {
            return Ok(false);
        }
    }
    Ok(true)
}

// Checksum

// The profiles already stored on devices use CRC-32 as in zlib (ISO-HDLC); changing it would discard them.
const CRC32: Crc<u32> = Crc::<u32>::new(&CRC_32_ISO_HDLC);

pub fn crc32(data: &[u8]) -> u32 {
    CRC32.checksum(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test flash

    struct NorFlash {
        bytes: Vec<u8>,
        fail_after_writes: Option<usize>,
        erased_bytes: usize,
    }

    impl NorFlash {
        fn new() -> Self {
            Self {
                bytes: vec![ERASED; PARTITION_SIZE as usize],
                fail_after_writes: None,
                erased_bytes: 0,
            }
        }
    }

    impl ConfigFlash for NorFlash {
        type Error = ();

        fn read(&mut self, offset: u32, bytes: &mut [u8]) -> Result<(), ()> {
            assert_eq!(offset as usize % WORD_SIZE, 0);
            assert_eq!(bytes.len() % WORD_SIZE, 0);
            let start = offset as usize;
            bytes.copy_from_slice(&self.bytes[start..start + bytes.len()]);
            Ok(())
        }

        fn write(&mut self, offset: u32, bytes: &[u8]) -> Result<(), ()> {
            assert_eq!(offset as usize % WORD_SIZE, 0);
            assert_eq!(bytes.len() % WORD_SIZE, 0);
            if let Some(remaining) = self.fail_after_writes.as_mut() {
                if *remaining == 0 {
                    return Err(());
                }
                *remaining -= 1;
            }
            let start = offset as usize;
            for (target, &byte) in self.bytes[start..start + bytes.len()].iter_mut().zip(bytes) {
                *target &= byte;
            }
            Ok(())
        }

        fn erase(&mut self, from: u32, to: u32) -> Result<(), ()> {
            assert_eq!(from as usize % SECTOR_SIZE, 0);
            assert_eq!(to as usize % SECTOR_SIZE, 0);
            self.erased_bytes += (to - from) as usize;
            self.bytes[from as usize..to as usize].fill(ERASED);
            Ok(())
        }
    }

    fn is_erased_behind(flash: &NorFlash, stored: StoredConfig) -> bool {
        let base = (stored.slot * SLOT_SIZE) as usize;
        let data_end = (HEADER_SIZE + stored.length).next_multiple_of(WORD_SIZE);
        flash.bytes[base + data_end..base + SLOT_SIZE as usize]
            .iter()
            .all(|&byte| byte == ERASED)
    }

    fn load_text(flash: &mut NorFlash) -> Option<String> {
        let mut buffer = vec![0; max_data_size()];
        let stored = load(flash, &mut buffer).unwrap()?;
        Some(String::from_utf8(buffer[..stored.length].to_vec()).unwrap())
    }

    // Checksum

    #[test]
    fn crc32_matches_reference() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    // Slots

    #[test]
    fn empty_flash_has_no_config() {
        assert_eq!(load_text(&mut NorFlash::new()), None);
    }

    #[test]
    fn saved_config_can_be_loaded() {
        let mut flash = NorFlash::new();

        let stored = save(&mut flash, None, br#"{"tiles":[]}"#).unwrap();

        assert_eq!(
            stored,
            StoredConfig {
                slot: 0,
                sequence: 1,
                length: 12
            }
        );
        assert_eq!(load_text(&mut flash).as_deref(), Some(r#"{"tiles":[]}"#));
    }

    #[test]
    fn saves_alternate_between_slots_and_newest_wins() {
        let mut flash = NorFlash::new();
        let first = save(&mut flash, None, b"first").unwrap();
        let second = save(&mut flash, Some(first), b"second, longer than a chunk? no").unwrap();
        let third = save(&mut flash, Some(second), b"third").unwrap();

        assert_eq!((first.slot, second.slot, third.slot), (0, 1, 0));
        assert_eq!(third.sequence, 3);
        assert_eq!(load_text(&mut flash).as_deref(), Some("third"));
    }

    #[test]
    fn interrupted_save_keeps_previous_config() {
        let mut flash = NorFlash::new();
        let first = save(&mut flash, None, b"working config").unwrap();
        flash.fail_after_writes = Some(1);

        let data = vec![b'x'; 3 * CHUNK_SIZE];
        assert!(save(&mut flash, Some(first), &data).is_err());

        assert_eq!(load_text(&mut flash).as_deref(), Some("working config"));
    }

    #[test]
    fn corrupted_slot_is_ignored() {
        let mut flash = NorFlash::new();
        let first = save(&mut flash, None, b"good").unwrap();
        let second = save(&mut flash, Some(first), b"newer").unwrap();
        let data_offset = (second.slot * SLOT_SIZE) as usize + HEADER_SIZE;
        flash.bytes[data_offset] ^= 0x01;

        assert_eq!(load_text(&mut flash).as_deref(), Some("good"));
    }

    #[test]
    fn rejected_newest_config_is_overwritten_by_the_next_save() {
        let mut flash = NorFlash::new();
        let first = save(&mut flash, None, b"old").unwrap();
        let second = save(&mut flash, Some(first), b"older valid").unwrap();
        save(&mut flash, Some(second), b"rejected").unwrap();
        let mut buffer = vec![0; max_data_size()];

        let loaded = load_checked(&mut flash, &mut buffer, |data| data != b"rejected")
            .unwrap()
            .unwrap();
        assert!(!loaded.accepted);
        let saved = save(&mut flash, Some(loaded.stored), b"new").unwrap();

        assert_eq!((saved.slot, saved.sequence), (1, 4));
        assert_eq!(load_text(&mut flash).as_deref(), Some("new"));
    }

    #[test]
    fn accepted_config_is_reported_as_accepted() {
        let mut flash = NorFlash::new();
        let stored = save(&mut flash, None, b"good").unwrap();
        let mut buffer = vec![0; max_data_size()];

        let loaded = load_checked(&mut flash, &mut buffer, |data| data == b"good").unwrap();

        assert_eq!(
            loaded,
            Some(LoadedConfig {
                stored,
                accepted: true
            })
        );
    }

    #[test]
    fn empty_flash_loads_nothing_to_check() {
        let mut buffer = vec![0; max_data_size()];

        let loaded = load_checked(&mut NorFlash::new(), &mut buffer, |_| true).unwrap();

        assert_eq!(loaded, None);
    }

    #[test]
    fn large_configs_span_many_chunks() {
        let mut flash = NorFlash::new();
        let data: String = (0..max_data_size())
            .map(|index| char::from(b'a' + (index % 26) as u8))
            .collect();

        save(&mut flash, None, data.as_bytes()).unwrap();

        assert_eq!(load_text(&mut flash), Some(data));
    }

    #[test]
    fn save_erases_only_the_sectors_it_uses() {
        let mut flash = NorFlash::new();

        save(&mut flash, None, &vec![b'a'; SECTOR_SIZE - HEADER_SIZE]).unwrap();
        assert_eq!(flash.erased_bytes, SECTOR_SIZE);

        flash.erased_bytes = 0;
        save(&mut flash, None, &vec![b'b'; SECTOR_SIZE - HEADER_SIZE + 1]).unwrap();
        assert_eq!(flash.erased_bytes, 2 * SECTOR_SIZE);

        let mut flash = NorFlash::new();
        save(&mut flash, None, b"").unwrap();
        assert_eq!(flash.erased_bytes, SECTOR_SIZE);
    }

    #[test]
    fn smaller_save_ignores_leftovers_of_a_larger_one() {
        let mut flash = NorFlash::new();
        let pattern = |length: usize, offset: u8| -> String {
            (0..length)
                .map(|index| char::from(b'a' + (index as u8).wrapping_add(offset) % 26))
                .collect()
        };
        let big = pattern(3 * SECTOR_SIZE + 123, 0);
        let small = pattern(77, 5);
        let bigger = pattern(max_data_size(), 11);

        let first = save(&mut flash, None, big.as_bytes()).unwrap();
        let second = save(&mut flash, Some(first), b"other slot").unwrap();
        assert_eq!(load_text(&mut flash).as_deref(), Some("other slot"));

        let third = save(&mut flash, Some(second), small.as_bytes()).unwrap();
        assert_eq!(third.slot, first.slot);
        assert_eq!(load_text(&mut flash), Some(small));
        assert!(is_erased_behind(&flash, third));

        let fourth = save(&mut flash, Some(third), b"other slot again").unwrap();
        let fifth = save(&mut flash, Some(fourth), bigger.as_bytes()).unwrap();
        assert_eq!(fifth.slot, first.slot);
        assert_eq!(load_text(&mut flash), Some(bigger));
    }

    #[test]
    fn save_erases_leftovers_only_where_they_are() {
        let mut flash = NorFlash::new();
        let first = save(&mut flash, None, &vec![b'a'; 3 * SECTOR_SIZE]).unwrap();
        let second = save(&mut flash, Some(first), b"other slot").unwrap();

        flash.erased_bytes = 0;
        let third = save(&mut flash, Some(second), b"small").unwrap();
        assert_eq!(flash.erased_bytes, 4 * SECTOR_SIZE);
        assert!(is_erased_behind(&flash, third));

        flash.erased_bytes = 0;
        let fourth = save(&mut flash, Some(third), b"other slot again").unwrap();
        assert_eq!(flash.erased_bytes, SECTOR_SIZE);
        assert!(is_erased_behind(&flash, fourth));
    }

    #[test]
    fn save_erases_data_of_an_interrupted_save() {
        let mut flash = NorFlash::new();
        let first = save(&mut flash, None, b"working config").unwrap();
        flash.fail_after_writes = Some(2 * SECTOR_SIZE / CHUNK_SIZE);
        assert!(save(&mut flash, Some(first), &vec![b'x'; 3 * SECTOR_SIZE]).is_err());
        flash.fail_after_writes = None;

        let second = save(&mut flash, Some(first), b"new").unwrap();

        assert_eq!(second.slot, 1);
        assert_eq!(load_text(&mut flash).as_deref(), Some("new"));
        assert!(is_erased_behind(&flash, second));
    }

    #[test]
    fn rejects_data_larger_than_a_slot() {
        let mut flash = NorFlash::new();
        let data = vec![0; max_data_size() + 1];

        assert_eq!(save(&mut flash, None, &data), Err(StorageError::TooLarge));
    }
}
