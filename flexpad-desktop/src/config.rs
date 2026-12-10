use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::profile::{self, Profile};
use crate::{i18n, texts};

// Constants

const APP_FOLDER: &str = "FlexPad";
const SETTINGS_FILE: &str = "settings.json";
const WINDOW_FILE: &str = "window.json";
const PROFILES_FOLDER: &str = "profiles";
#[cfg(all(unix, not(target_os = "macos")))]
const LINUX_APP_FOLDER: &str = "flexpad";
const MAX_FILE_STEM_LENGTH: usize = 64;
const FALLBACK_FILE_STEM: &str = "profile";
const MAX_IMPORT_BYTES: u64 = 1024 * 1024;
const RESERVED_FILE_STEMS: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

// Directories

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDirs {
    pub config: PathBuf,
    pub data: PathBuf,
    pub state: PathBuf,
}

impl AppDirs {
    #[cfg(windows)]
    pub fn from_env(var: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let base = absolute_var(&var, "APPDATA")?.join(APP_FOLDER);
        let state = absolute_var(&var, "LOCALAPPDATA")
            .map_or_else(|| base.clone(), |local| local.join(APP_FOLDER));
        Some(Self {
            config: base.clone(),
            data: base,
            state,
        })
    }

    #[cfg(target_os = "macos")]
    pub fn from_env(var: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let base = absolute_var(&var, "HOME")?
            .join("Library")
            .join("Application Support")
            .join(APP_FOLDER);
        Some(Self {
            config: base.clone(),
            data: base.clone(),
            state: base,
        })
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    pub fn from_env(var: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let home = absolute_var(&var, "HOME");
        let config = absolute_var(&var, "XDG_CONFIG_HOME")
            .or_else(|| home.as_ref().map(|home| home.join(".config")))?;
        let data = absolute_var(&var, "XDG_DATA_HOME")
            .or_else(|| home.as_ref().map(|home| home.join(".local").join("share")))?;
        let state = absolute_var(&var, "XDG_STATE_HOME")
            .or_else(|| home.as_ref().map(|home| home.join(".local").join("state")))?;
        Some(Self {
            config: config.join(LINUX_APP_FOLDER),
            data: data.join(LINUX_APP_FOLDER),
            state: state.join(LINUX_APP_FOLDER),
        })
    }

    pub fn profiles(&self) -> PathBuf {
        self.data.join(PROFILES_FOLDER)
    }

    pub fn settings(&self) -> PathBuf {
        self.config.join(SETTINGS_FILE)
    }

    pub fn window(&self) -> PathBuf {
        self.state.join(WINDOW_FILE)
    }
}

fn absolute_var(var: &impl Fn(&str) -> Option<String>, name: &str) -> Option<PathBuf> {
    var(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

fn env_var(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

pub fn app_dirs() -> &'static AppDirs {
    static DIRS: OnceLock<AppDirs> = OnceLock::new();
    DIRS.get_or_init(|| {
        AppDirs::from_env(env_var).unwrap_or_else(|| AppDirs {
            config: PathBuf::from(APP_FOLDER),
            data: PathBuf::from(APP_FOLDER),
            state: PathBuf::from(APP_FOLDER),
        })
    })
}

pub fn profiles_dir() -> PathBuf {
    let path = app_dirs().profiles();
    if !path.exists() {
        let _ = fs::create_dir_all(&path);
    }
    path
}

// Files

pub fn write_atomically(path: &Path, contents: &[u8]) -> io::Result<()> {
    let file_name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path without file name"))?;
    let mut temp_name = std::ffi::OsString::from(".");
    temp_name.push(file_name);
    temp_name.push(format!(".{}.tmp", std::process::id()));
    let temp_path = path.with_file_name(temp_name);
    let result = fs::File::create(&temp_path)
        .and_then(|mut file| {
            file.write_all(contents)?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&temp_path, path));
    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result
}

fn is_same_file(a: &Path, b: &Path) -> bool {
    matches!(
        (fs::canonicalize(a), fs::canonicalize(b)),
        (Ok(a), Ok(b)) if a == b
    )
}

// Migration

pub fn legacy_dir(var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    absolute_var(&var, "USERPROFILE")
        .or_else(|| absolute_var(&var, "HOME"))
        .map(|home| home.join(APP_FOLDER))
}

pub fn migrate_legacy_files() -> usize {
    legacy_dir(env_var).map_or(0, |legacy| move_legacy_files(&legacy, app_dirs()))
}

fn move_legacy_files(legacy: &Path, dirs: &AppDirs) -> usize {
    if !legacy.is_dir() || legacy == dirs.config || legacy == dirs.data {
        return 0;
    }
    let mut moved = usize::from(move_file(&legacy.join(SETTINGS_FILE), &dirs.settings()));
    let legacy_profiles = legacy.join(PROFILES_FOLDER);
    if let Ok(entries) = fs::read_dir(&legacy_profiles) {
        let profiles = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|s| s.to_str()) == Some("json"));
        for path in profiles {
            if let Some(name) = path.file_name() {
                moved += usize::from(move_file(&path, &dirs.profiles().join(name)));
            }
        }
    }
    let _ = fs::remove_dir(&legacy_profiles);
    let _ = fs::remove_dir(legacy);
    moved
}

fn move_file(from: &Path, to: &Path) -> bool {
    if !from.is_file() || to.exists() {
        return false;
    }
    if let Some(parent) = to.parent()
        && fs::create_dir_all(parent).is_err()
    {
        return false;
    }
    fs::rename(from, to).is_ok() || (fs::copy(from, to).is_ok() && fs::remove_file(from).is_ok())
}

// Settings

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSettings {
    pub last_profile: Option<String>,
    #[serde(default)]
    pub advanced_mode: bool,
    #[serde(default = "default_check_for_updates")]
    pub check_for_updates: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

fn default_check_for_updates() -> bool {
    true
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            last_profile: None,
            advanced_mode: false,
            check_for_updates: default_check_for_updates(),
            language: None,
        }
    }
}

pub fn load_user_settings() -> UserSettings {
    let path = app_dirs().settings();
    if let Ok(content) = fs::read_to_string(path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        UserSettings::default()
    }
}

pub fn save_user_settings(settings: &UserSettings) {
    let path = app_dirs().settings();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = write_atomically(&path, json.as_bytes());
    }
}

// Profiles

pub fn profile_file_stem(profile_name: &str) -> String {
    let stem: String = profile_name
        .trim()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(MAX_FILE_STEM_LENGTH)
        .collect();
    if stem.is_empty() {
        FALLBACK_FILE_STEM.to_string()
    } else if RESERVED_FILE_STEMS
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(&stem))
    {
        format!("{stem}_")
    } else {
        stem
    }
}

pub fn profile_path(profile_name: &str) -> PathBuf {
    profile_path_in(&app_dirs().profiles(), profile_name)
}

fn profile_path_in(dir: &Path, profile_name: &str) -> PathBuf {
    dir.join(format!("{}.json", profile_file_stem(profile_name)))
}

// Names that differ only in case lead to the same file on Windows and macOS, so the file system
// decides whether two profile paths are the same.
pub fn is_same_profile(a: &Path, b: &Path) -> bool {
    a == b || is_same_file(a, b)
}

pub fn overwrites_other_profile(target: &Path, current: Option<&Path>) -> bool {
    target.exists() && !current.is_some_and(|current| is_same_profile(current, target))
}

pub fn save_profile_to_disk(config: &Profile) -> Result<PathBuf, String> {
    save_profile_in(&profiles_dir(), config)
}

fn save_profile_in(dir: &Path, config: &Profile) -> Result<PathBuf, String> {
    let file_path = profile_path_in(dir, &config.profile_name);
    if file_path.parent() != Some(dir) {
        return Err(i18n::text(texts::ERROR_INVALID_FILE_NAME));
    }

    let json_str = config.to_pretty_json()?;
    write_atomically(&file_path, json_str.as_bytes()).map_err(|e| e.to_string())?;

    Ok(file_path)
}

pub fn replace_profile_on_disk(config: &Profile, old_path: &Path) -> Result<PathBuf, String> {
    replace_profile_in(&profiles_dir(), config, old_path)
}

fn replace_profile_in(dir: &Path, config: &Profile, old_path: &Path) -> Result<PathBuf, String> {
    let new_path = profile_path_in(dir, &config.profile_name);
    // On case-insensitive file systems a rename that only changes the case points to the
    // same file, so it is renamed first; removing the old path afterwards would remove both.
    if old_path != new_path && is_same_file(old_path, &new_path) {
        fs::rename(old_path, &new_path).map_err(|e| e.to_string())?;
    }
    let saved_path = save_profile_in(dir, config)?;
    if old_path != saved_path && old_path.exists() && !is_same_file(old_path, &saved_path) {
        let _ = fs::remove_file(old_path);
    }
    Ok(saved_path)
}

pub fn device_profile_name(requested: &str, config: &Profile) -> String {
    device_profile_name_in(&app_dirs().profiles(), requested, config)
}

fn device_profile_name_in(dir: &Path, requested: &str, config: &Profile) -> String {
    unique_profile_name(requested, |name| {
        let path = profile_path_in(dir, name);
        let differs = |existing: Profile| {
            existing.keyboard_layout != config.keyboard_layout || existing.tiles != config.tiles
        };
        path.exists() && read_profile_file(&path).map_or(true, differs)
    })
}

pub fn unique_profile_name(name: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let name = name.trim();
    if !is_taken(name) {
        return name.to_string();
    }
    (2u32..)
        .map(|number| {
            let suffix = format!("_{number}");
            let base: String = name
                .chars()
                .take(MAX_FILE_STEM_LENGTH.saturating_sub(suffix.len()))
                .collect();
            format!("{base}{suffix}")
        })
        .find(|candidate| !is_taken(candidate))
        .unwrap_or_else(|| name.to_string())
}

pub fn read_profile_file(path: &Path) -> Result<Profile, String> {
    let mut json = String::new();
    fs::File::open(path)
        .and_then(|file| file.take(MAX_IMPORT_BYTES + 1).read_to_string(&mut json))
        .map_err(|error| error.to_string())?;
    if json.len() as u64 > MAX_IMPORT_BYTES {
        return Err(i18n::text(texts::ERROR_FILE_TOO_LARGE));
    }
    profile::parse_profile(json.trim_start_matches('\u{feff}'))
}

pub fn export_profile(config: &Profile, path: &Path) -> Result<(), String> {
    let json = config.to_pretty_json()?;
    write_atomically(path, json.as_bytes()).map_err(|error| error.to_string())
}

pub fn list_saved_profiles() -> Vec<(String, PathBuf)> {
    list_profiles_in(&app_dirs().profiles())
}

// Shows the name stored in each profile, sorted by it; a file that cannot be read keeps its
// file name, so it still appears and loading it reports the error.
fn list_profiles_in(dir: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut profiles: Vec<(String, PathBuf)> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|s| s.to_str()) == Some("json"))
        .filter_map(|path| {
            let file_stem = path.file_stem()?.to_str()?.to_string();
            let name = read_profile_file(&path)
                .ok()
                .map(|profile| profile.profile_name.trim().to_string())
                .filter(|name| !name.is_empty())
                .unwrap_or(file_stem);
            Some((name, path))
        })
        .collect();
    profiles.sort_by_cached_key(|(name, path)| (name.to_lowercase(), path.clone()));
    profiles
}

#[cfg(test)]
mod tests {
    use super::*;

    // Settings

    #[test]
    fn update_check_is_on_by_default() {
        assert!(UserSettings::default().check_for_updates);
        let old: UserSettings =
            serde_json::from_str(r#"{"last_profile":"A","advanced_mode":true}"#).unwrap();
        assert!(old.check_for_updates);
        assert!(old.advanced_mode);
        let off: UserSettings =
            serde_json::from_str(r#"{"last_profile":null,"check_for_updates":false}"#).unwrap();
        assert!(!off.check_for_updates);
    }

    // Directories

    fn vars<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        }
    }

    #[cfg(windows)]
    #[test]
    fn windows_uses_roaming_for_settings_and_local_for_the_window() {
        let dirs = AppDirs::from_env(vars(&[
            ("APPDATA", r"C:\Users\u\AppData\Roaming"),
            ("LOCALAPPDATA", r"C:\Users\u\AppData\Local"),
        ]))
        .unwrap();
        let without_local =
            AppDirs::from_env(vars(&[("APPDATA", r"C:\Users\u\AppData\Roaming")])).unwrap();

        assert_eq!(
            dirs.settings(),
            PathBuf::from(r"C:\Users\u\AppData\Roaming\FlexPad\settings.json")
        );
        assert_eq!(
            dirs.profiles(),
            PathBuf::from(r"C:\Users\u\AppData\Roaming\FlexPad\profiles")
        );
        assert_eq!(
            dirs.window(),
            PathBuf::from(r"C:\Users\u\AppData\Local\FlexPad\window.json")
        );
        assert_eq!(
            without_local.window(),
            PathBuf::from(r"C:\Users\u\AppData\Roaming\FlexPad\window.json")
        );
        assert_eq!(AppDirs::from_env(vars(&[("APPDATA", "relative")])), None);
        assert_eq!(AppDirs::from_env(vars(&[])), None);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_uses_application_support() {
        let dirs = AppDirs::from_env(vars(&[("HOME", "/Users/u")])).unwrap();

        assert_eq!(
            dirs.settings(),
            PathBuf::from("/Users/u/Library/Application Support/FlexPad/settings.json")
        );
        assert_eq!(
            dirs.profiles(),
            PathBuf::from("/Users/u/Library/Application Support/FlexPad/profiles")
        );
        assert_eq!(
            dirs.window(),
            PathBuf::from("/Users/u/Library/Application Support/FlexPad/window.json")
        );
        assert_eq!(AppDirs::from_env(vars(&[])), None);
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn linux_follows_the_xdg_base_directories() {
        let dirs = AppDirs::from_env(vars(&[("HOME", "/home/u")])).unwrap();
        let custom = AppDirs::from_env(vars(&[
            ("HOME", "/home/u"),
            ("XDG_CONFIG_HOME", "/cfg"),
            ("XDG_DATA_HOME", "relative"),
            ("XDG_STATE_HOME", "/st"),
        ]))
        .unwrap();

        assert_eq!(
            dirs.settings(),
            PathBuf::from("/home/u/.config/flexpad/settings.json")
        );
        assert_eq!(
            dirs.profiles(),
            PathBuf::from("/home/u/.local/share/flexpad/profiles")
        );
        assert_eq!(
            dirs.window(),
            PathBuf::from("/home/u/.local/state/flexpad/window.json")
        );
        assert_eq!(custom.window(), PathBuf::from("/st/flexpad/window.json"));
        assert_eq!(
            custom.settings(),
            PathBuf::from("/cfg/flexpad/settings.json")
        );
        assert_eq!(
            custom.profiles(),
            PathBuf::from("/home/u/.local/share/flexpad/profiles")
        );
        assert_eq!(AppDirs::from_env(vars(&[])), None);
    }

    // Migration

    fn temp_dir(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("flexpad-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn write(path: &Path, content: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    #[test]
    fn legacy_dir_is_flexpad_in_the_home_folder() {
        let (user, home) = if cfg!(windows) {
            (r"C:\Users\u", r"C:\h")
        } else {
            ("/home/u", "/h")
        };
        assert_eq!(
            legacy_dir(vars(&[("USERPROFILE", user), ("HOME", home)])),
            Some(PathBuf::from(user).join("FlexPad"))
        );
        assert_eq!(
            legacy_dir(vars(&[("HOME", home)])),
            Some(PathBuf::from(home).join("FlexPad"))
        );
        assert_eq!(legacy_dir(vars(&[("HOME", "relative")])), None);
        assert_eq!(legacy_dir(vars(&[])), None);
    }

    #[test]
    fn moves_settings_and_profiles_and_removes_the_empty_folder() {
        let root = temp_dir("move");
        let legacy = root.join("FlexPad");
        let dirs = AppDirs {
            config: root.join("config"),
            data: root.join("data"),
            state: root.join("state"),
        };
        write(&legacy.join("settings.json"), "{}");
        write(&legacy.join("profiles").join("Desk.json"), "desk");

        let moved = move_legacy_files(&legacy, &dirs);

        assert_eq!(moved, 2);
        assert_eq!(fs::read_to_string(dirs.settings()).unwrap(), "{}");
        assert_eq!(
            fs::read_to_string(dirs.profiles().join("Desk.json")).unwrap(),
            "desk"
        );
        assert!(!legacy.exists());
        assert_eq!(move_legacy_files(&legacy, &dirs), 0);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn keeps_existing_files_and_unknown_files() {
        let root = temp_dir("keep");
        let legacy = root.join("FlexPad");
        let dirs = AppDirs {
            config: root.join("config"),
            data: root.join("data"),
            state: root.join("state"),
        };
        write(&legacy.join("profiles").join("Desk.json"), "old");
        write(&legacy.join("profiles").join("notes.txt"), "notes");
        write(&dirs.profiles().join("Desk.json"), "new");

        let moved = move_legacy_files(&legacy, &dirs);

        assert_eq!(moved, 0);
        assert_eq!(
            fs::read_to_string(dirs.profiles().join("Desk.json")).unwrap(),
            "new"
        );
        assert!(legacy.join("profiles").join("Desk.json").exists());
        assert!(legacy.join("profiles").join("notes.txt").exists());
        fs::remove_dir_all(root).unwrap();
    }

    // Profile file names

    #[test]
    fn file_stems_keep_letters_digits_dashes_and_underscores() {
        assert_eq!(profile_file_stem("Desk-2_Größe"), "Desk-2_Größe");
        assert_eq!(profile_file_stem(" My Profile "), "My_Profile");
    }

    #[test]
    fn file_stems_replace_invalid_and_path_characters() {
        assert_eq!(
            profile_file_stem(r#"a<b>c:d"e/f\g|h?i*j"#),
            "a_b_c_d_e_f_g_h_i_j"
        );
        assert_eq!(profile_file_stem("../../settings"), "______settings");
        assert_eq!(profile_file_stem(".."), "__");
    }

    #[test]
    fn file_stems_avoid_empty_and_reserved_names() {
        assert_eq!(profile_file_stem(""), "profile");
        assert_eq!(profile_file_stem("   "), "profile");
        assert_eq!(profile_file_stem("CON"), "CON_");
        assert_eq!(profile_file_stem("nul"), "nul_");
        assert_eq!(profile_file_stem("COM1"), "COM1_");
        assert_eq!(profile_file_stem("COM10"), "COM10");
    }

    #[test]
    fn file_stems_are_limited_in_length() {
        assert_eq!(
            profile_file_stem(&"ä".repeat(100)).chars().count(),
            MAX_FILE_STEM_LENGTH
        );
    }

    // Import and export

    #[test]
    fn unique_names_keep_free_names_and_count_up() {
        let taken = |name: &str| ["Desk", "Desk_2"].contains(&name);

        assert_eq!(unique_profile_name(" Studio ", taken), "Studio");
        assert_eq!(unique_profile_name("Desk", taken), "Desk_3");
    }

    #[test]
    fn unique_names_stay_distinct_after_shortening() {
        let long = "a".repeat(80);
        let stem = profile_file_stem(&long);
        let taken = |name: &str| profile_file_stem(name) == stem;

        let unique = unique_profile_name(&long, taken);

        assert_ne!(profile_file_stem(&unique), stem);
        assert!(unique.ends_with("_2"));
        assert!(unique.chars().count() <= MAX_FILE_STEM_LENGTH);
    }

    #[test]
    fn exported_profiles_can_be_imported_again() {
        let root = temp_dir("export");
        let path = root.join("Desk.json");
        let config = Profile {
            profile_name: "Desk".to_string(),
            ..Profile::default()
        };

        export_profile(&config, &path).unwrap();

        assert_eq!(read_profile_file(&path).unwrap(), config);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn imports_legacy_files_with_a_byte_order_mark() {
        let root = temp_dir("bom");
        let path = root.join("old.json");
        write(&path, "\u{feff}{\"pins\":{\"15\":\"MEDIA:mute\"}}");

        let imported = read_profile_file(&path).unwrap();

        assert_eq!(imported.format, profile::FORMAT);
        assert_eq!(imported.tiles[0].pin("switch"), Some(15));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_missing_invalid_and_oversized_files() {
        let root = temp_dir("reject");
        let invalid = root.join("invalid.json");
        let large = root.join("large.json");
        write(&invalid, "not json");
        write(&large, &" ".repeat(MAX_IMPORT_BYTES as usize + 1));

        assert!(read_profile_file(&root.join("missing.json")).is_err());
        assert!(read_profile_file(&invalid).is_err());
        assert_eq!(
            read_profile_file(&large),
            Err(i18n::text(texts::ERROR_FILE_TOO_LARGE))
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn profile_paths_stay_in_the_profiles_folder() {
        for name in [
            "../../settings",
            r"..\..\x",
            "/etc/passwd",
            r"C:\Windows\x",
            "",
        ] {
            assert_eq!(
                profile_path(name).parent(),
                Some(app_dirs().profiles().as_path()),
                "{name}"
            );
        }
    }

    // Files

    fn file_names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    fn named(name: &str) -> Profile {
        Profile {
            profile_name: name.to_string(),
            ..Profile::default()
        }
    }

    #[test]
    fn saved_profiles_are_listed_by_their_names_in_order() {
        let root = temp_dir("list");
        save_profile_in(&root, &named("zebra")).unwrap();
        save_profile_in(&root, &named("Büro & Stream")).unwrap();
        save_profile_in(&root, &named("Alpha")).unwrap();
        write(&root.join("broken.json"), "{");
        write(&root.join("notes.txt"), "not a profile");

        let names: Vec<String> = list_profiles_in(&root)
            .into_iter()
            .map(|(name, _)| name)
            .collect();

        assert_eq!(names, ["Alpha", "broken", "Büro & Stream", "zebra"]);
        assert!(list_profiles_in(&root.join("missing")).is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn atomic_writes_replace_the_file_and_leave_no_temp_file() {
        let root = temp_dir("atomic");
        let path = root.join("settings.json");
        write(&path, "old");

        write_atomically(&path, b"new").unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(file_names(&root), ["settings.json"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn failed_atomic_writes_keep_the_old_file() {
        let root = temp_dir("atomic-fail");
        let path = root.join("settings.json");
        fs::create_dir_all(&path).unwrap();

        assert!(write_atomically(&path, b"new").is_err());
        assert!(path.is_dir());
        assert_eq!(file_names(&root), ["settings.json"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn renaming_a_profile_saves_before_removing_the_old_file() {
        let root = temp_dir("rename");
        let old_path = save_profile_in(&root, &named("Desk")).unwrap();

        let new_path = replace_profile_in(&root, &named("Office"), &old_path).unwrap();

        assert_eq!(file_names(&root), ["Office.json"]);
        assert_eq!(read_profile_file(&new_path).unwrap(), named("Office"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_failed_rename_keeps_the_old_profile() {
        let root = temp_dir("rename-fail");
        let old_path = save_profile_in(&root, &named("Desk")).unwrap();
        fs::create_dir_all(root.join("Office.json")).unwrap();

        assert!(replace_profile_in(&root, &named("Office"), &old_path).is_err());
        assert_eq!(read_profile_file(&old_path).unwrap(), named("Desk"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn renaming_only_the_case_keeps_the_profile() {
        let root = temp_dir("rename-case");
        let old_path = save_profile_in(&root, &named("Desk")).unwrap();

        let new_path = replace_profile_in(&root, &named("desk"), &old_path).unwrap();

        assert_eq!(file_names(&root), ["desk.json"]);
        assert_eq!(read_profile_file(&new_path).unwrap(), named("desk"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn saving_detects_profiles_whose_names_differ_only_in_case() {
        let root = temp_dir("collision");
        let desk = save_profile_in(&root, &named("Desk")).unwrap();
        let office = save_profile_in(&root, &named("Office")).unwrap();
        let lower_desk = profile_path_in(&root, "desk");
        let ignores_case = lower_desk.exists();
        if cfg!(any(windows, target_os = "macos")) {
            assert!(ignores_case, "the temp folder should ignore case");
        }

        assert_eq!(
            overwrites_other_profile(&lower_desk, Some(&office)),
            ignores_case
        );
        assert_eq!(overwrites_other_profile(&lower_desk, None), ignores_case);
        assert!(overwrites_other_profile(&desk, Some(&office)));
        assert!(!overwrites_other_profile(&lower_desk, Some(&desk)));
        assert!(!overwrites_other_profile(&desk, Some(&desk)));
        assert!(!overwrites_other_profile(
            &profile_path_in(&root, "Studio"),
            Some(&office)
        ));
        assert_eq!(is_same_profile(&desk, &lower_desk), ignores_case);
        assert!(!is_same_profile(&desk, &office));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn device_profiles_reuse_equal_profiles_and_never_replace_others() {
        let root = temp_dir("device");
        let device = named("Desk");

        assert_eq!(device_profile_name_in(&root, "Desk", &device), "Desk");
        save_profile_in(&root, &device).unwrap();
        assert_eq!(device_profile_name_in(&root, "Desk", &device), "Desk");

        let changed = Profile {
            tiles: Vec::new(),
            ..named("Desk")
        };
        assert_eq!(device_profile_name_in(&root, "Desk", &changed), "Desk_2");
        save_profile_in(&root, &named("Desk_2")).unwrap();
        assert_eq!(device_profile_name_in(&root, "Desk", &changed), "Desk_3");
        fs::remove_dir_all(root).unwrap();
    }
}
