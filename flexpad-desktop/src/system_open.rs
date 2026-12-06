use std::ffi::OsStr;
use std::io;
use std::process::Command;

// Opening

pub fn open(target: &OsStr) -> io::Result<()> {
    let mut child = command(target)?.spawn()?;
    // On Unix an exited child stays a zombie until its parent waits for it.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

// Commands

#[cfg(windows)]
fn command(target: &OsStr) -> io::Result<Command> {
    // Command::new("explorer") would look next to the exe first, so a planted explorer.exe in
    // the folder of the portable ZIP would run instead of the system one.
    let mut command = Command::new(windows_directory()?.join("explorer.exe"));
    command.arg(target);
    Ok(command)
}

#[cfg(target_os = "macos")]
fn command(target: &OsStr) -> io::Result<Command> {
    let mut command = Command::new("open");
    command.arg(target);
    Ok(command)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn command(target: &OsStr) -> io::Result<Command> {
    let mut command = Command::new("xdg-open");
    command.arg(target);
    Ok(command)
}

// Windows directory

#[cfg(windows)]
fn windows_directory() -> io::Result<std::path::PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::SystemInformation::GetSystemWindowsDirectoryW;

    let mut buffer = vec![0u16; 260];
    loop {
        let capacity = u32::try_from(buffer.len()).unwrap_or(u32::MAX);
        let length = unsafe { GetSystemWindowsDirectoryW(buffer.as_mut_ptr(), capacity) } as usize;
        if length == 0 {
            return Err(io::Error::last_os_error());
        }
        // On a too small buffer the function returns the needed size including the terminating null.
        if length < buffer.len() {
            buffer.truncate(length);
            return Ok(std::ffi::OsString::from_wide(&buffer).into());
        }
        buffer.resize(length, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn windows_starts_explorer_from_the_windows_folder() {
        let command = command(OsStr::new("Profiles")).unwrap();
        let program = std::path::Path::new(command.get_program());

        assert!(program.is_absolute(), "{}", program.display());
        assert!(program.ends_with("explorer.exe"));
        assert!(program.exists(), "{}", program.display());
        assert_eq!(command.get_args().collect::<Vec<_>>(), ["Profiles"]);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_uses_open() {
        let command = command(OsStr::new("/tmp")).unwrap();

        assert_eq!(command.get_program(), "open");
        assert_eq!(command.get_args().collect::<Vec<_>>(), ["/tmp"]);
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn linux_uses_xdg_open() {
        let command = command(OsStr::new("/tmp")).unwrap();

        assert_eq!(command.get_program(), "xdg-open");
        assert_eq!(command.get_args().collect::<Vec<_>>(), ["/tmp"]);
    }
}
