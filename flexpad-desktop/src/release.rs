#[cfg(test)]
mod tests {
    // Constants

    const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
    const APP_CHANGELOG: &str = include_str!("../CHANGELOG.md");
    const FIRMWARE_MANIFEST: &str = include_str!("../../flexpad-firmware/Cargo.toml");
    const FIRMWARE_CHANGELOG: &str = include_str!("../../flexpad-firmware/CHANGELOG.md");
    const APP_LOCKFILE: &str = include_str!("../Cargo.lock");
    const FIRMWARE_LOCKFILE: &str = include_str!("../../flexpad-firmware/Cargo.lock");
    const BUILD_SCRIPT: &str = include_str!("../build.rs");
    const MAIN_SOURCE: &str = include_str!("main.rs");
    const INSTALLER: &str = include_str!("../../installer/FlexPad.iss");
    const DEBIAN_CONTROL: &str = include_str!("../../installer/linux/control");
    const RPM_SPEC: &str = include_str!("../../installer/linux/flexpad.spec");
    const LINUX_COPYRIGHT: &str = include_str!("../../installer/linux/copyright");
    const MACOS_INFO: &str = include_str!("../../installer/macos/Info.plist");
    const RELEASE_WORKFLOW: &str = include_str!("../../.github/workflows/release.yml");
    const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
    const UNRELEASED: &str = "Unreleased";
    const RELEASE_1_2_3: &str = "## [1.2.3] - 2026-01-01

### English

- New

### Deutsch

- Neu
";

    // Helpers

    fn package_version(manifest: &str) -> Option<&str> {
        manifest
            .lines()
            .skip_while(|line| line.trim() != "[package]")
            .skip(1)
            .take_while(|line| !line.trim_start().starts_with('['))
            .find_map(|line| {
                let value = line.trim().strip_prefix("version")?.trim_start();
                value
                    .strip_prefix('=')?
                    .trim()
                    .strip_prefix('"')?
                    .strip_suffix('"')
            })
    }

    fn changelog_headings(changelog: &str) -> impl Iterator<Item = &str> {
        changelog
            .lines()
            .filter_map(|line| line.strip_prefix("## [")?.split_once(']'))
            .map(|(name, _)| name)
    }

    fn changelog_section<'a>(changelog: &'a str, version: &str) -> Option<&'a str> {
        let heading = format!("## [{version}]");
        let start = changelog.find(&heading)? + heading.len();
        let rest = &changelog[start..];
        let end = rest.find("\n## [").unwrap_or(rest.len());
        Some(rest[..end].trim())
    }

    fn assert_both_languages(section: &str) {
        assert!(section.contains("### English"), "{section}");
        assert!(section.contains("### Deutsch"), "{section}");
    }

    fn assert_unreleased_is_valid(changelog: &str) {
        let position = changelog_headings(changelog).position(|name| name == UNRELEASED);
        assert!(matches!(position, None | Some(0)), "{position:?}");

        let section = changelog_section(changelog, UNRELEASED).unwrap_or_default();
        if !section.is_empty() {
            assert_both_languages(section);
        }
    }

    fn assert_newest_release_is(changelog: &str, version: &str) {
        let newest = changelog_headings(changelog).find(|name| *name != UNRELEASED);
        assert!(
            newest == Some(version),
            "the newest version section of the changelog must be [{version}], not {newest:?}"
        );
        let section = changelog_section(changelog, version).unwrap_or_default();
        let date = section
            .lines()
            .next()
            .and_then(|heading| heading.strip_prefix("- "));
        assert!(
            date.is_some_and(is_date),
            "the heading of [{version}] must be '## [{version}] - YYYY-MM-DD'"
        );
        assert!(
            section.contains("### English") && section.contains("### Deutsch"),
            "the [{version}] section needs English and Deutsch"
        );
    }

    fn is_date(text: &str) -> bool {
        let number = |part: &str, digits: usize| {
            (part.len() == digits && part.bytes().all(|byte| byte.is_ascii_digit()))
                .then(|| part.parse::<u32>().ok())
                .flatten()
        };
        let parts: Vec<&str> = text.split('-').collect();
        let [year, month, day] = parts.as_slice() else {
            return false;
        };
        matches!(
            (number(year, 4), number(month, 2), number(day, 2)),
            (Some(_), Some(1..=12), Some(1..=31))
        )
    }

    fn contains_version_literal(line: &str) -> bool {
        line.split(|c: char| !c.is_ascii_digit() && c != '.')
            .any(|word| word.split('.').filter(|part| !part.is_empty()).count() >= 3)
    }

    fn assert_lockfile_has(lockfile: &str, name: &str, version: &str) {
        let entry = format!("name = \"{name}\"\nversion = \"{version}\"");
        assert!(
            lockfile.contains(&entry),
            "Cargo.lock has another version of {name}"
        );
    }

    fn assert_contains_all(text: &str, name: &str, expected: &[&str]) {
        for part in expected {
            assert!(text.contains(part), "{name} lacks {part}");
        }
    }

    // App

    #[test]
    fn app_changelog_keeps_unreleased_on_top() {
        assert_unreleased_is_valid(APP_CHANGELOG);
    }

    #[test]
    fn newest_app_changelog_section_matches_the_version() {
        assert_newest_release_is(APP_CHANGELOG, APP_VERSION);
    }

    // Firmware

    #[test]
    fn firmware_changelog_keeps_unreleased_on_top() {
        assert_unreleased_is_valid(FIRMWARE_CHANGELOG);
    }

    #[test]
    fn newest_firmware_changelog_section_matches_the_version() {
        let firmware = package_version(FIRMWARE_MANIFEST).expect("firmware version");
        assert_newest_release_is(FIRMWARE_CHANGELOG, firmware);
    }

    #[test]
    fn lockfiles_match_the_package_versions() {
        assert_lockfile_has(APP_LOCKFILE, "flexpad-desktop", APP_VERSION);
        let firmware = package_version(FIRMWARE_MANIFEST).expect("firmware version");
        assert_lockfile_has(FIRMWARE_LOCKFILE, "flexpad-firmware", firmware);
    }

    #[test]
    fn new_app_requires_released_firmware_changes() {
        assert_contains_all(
            RELEASE_WORKFLOW,
            "release.yml",
            &[
                "if: steps.app.outputs.exists == 'false' && steps.firmware.outputs.exists == 'true'",
                r"inside = ($0 ~ /^## \[Unreleased\]/)",
                "flexpad-firmware/CHANGELOG.md)\n          if [ -n \"$unreleased\" ]; then",
            ],
        );
    }

    #[test]
    fn app_embeds_the_current_firmware_version() {
        assert_eq!(
            package_version(FIRMWARE_MANIFEST),
            Some(crate::flasher::FIRMWARE_VERSION)
        );
    }

    // Packages

    #[test]
    fn executable_takes_the_package_version() {
        assert_contains_all(
            BUILD_SCRIPT,
            "build.rs",
            &[
                "env::var(\"CARGO_PKG_VERSION\")",
                "(\"FileVersion\", version.as_str())",
                "(\"ProductVersion\", version.as_str())",
            ],
        );
    }

    #[test]
    fn executable_loads_its_dlls_only_from_system32() {
        assert_contains_all(
            BUILD_SCRIPT,
            "build.rs",
            &["cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800"],
        );
        assert_contains_all(
            MAIN_SOURCE,
            "main.rs",
            &[
                "fn main() -> iced::Result {\n    // wgpu",
                "SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);",
            ],
        );
    }

    #[test]
    fn installer_takes_version_and_address_from_the_release_workflow() {
        assert_contains_all(
            INSTALLER,
            "FlexPad.iss",
            &[
                "#ifndef AppVersion\n  #error",
                "#ifndef AppUrl\n  #error",
                "AppVersion={#AppVersion}",
                "AppPublisherURL={#AppUrl}",
            ],
        );
        for line in INSTALLER.lines() {
            assert!(
                line.starts_with("MinVersion=") || !contains_version_literal(line),
                "FlexPad.iss hard-codes a version: {line}"
            );
        }
    }

    #[test]
    fn linux_and_macos_packages_take_the_version_from_the_release_workflow() {
        for (name, text) in [("control", DEBIAN_CONTROL), ("flexpad.spec", RPM_SPEC)] {
            assert!(text.contains("\nVersion: APP_VERSION\n"), "{name}");
            assert!(
                !text.lines().any(contains_version_literal),
                "{name} hard-codes a version"
            );
        }
        assert!(MACOS_INFO.contains("APP_VERSION"), "Info.plist");
        assert!(
            !MACOS_INFO.lines().any(contains_version_literal),
            "Info.plist hard-codes a version"
        );
    }

    #[test]
    fn packages_take_the_repository_address_from_the_manifest() {
        assert!(REPOSITORY.starts_with("https://"), "{REPOSITORY}");
        for (name, text) in [
            ("FlexPad.iss", INSTALLER),
            ("control", DEBIAN_CONTROL),
            ("flexpad.spec", RPM_SPEC),
            ("copyright", LINUX_COPYRIGHT),
        ] {
            assert!(
                !text.contains(REPOSITORY),
                "{name} hard-codes the repository address"
            );
        }
        for (name, text) in [
            ("control", DEBIAN_CONTROL),
            ("flexpad.spec", RPM_SPEC),
            ("copyright", LINUX_COPYRIGHT),
        ] {
            assert!(text.contains("APP_URL"), "{name} lacks APP_URL");
        }
    }

    #[test]
    fn release_workflow_passes_versions_and_address_on() {
        assert_contains_all(
            RELEASE_WORKFLOW,
            "release.yml",
            &[
                "uses: TripleT3005/TripleT3005/actions/release-version@main",
                "manifest-path: flexpad-desktop/Cargo.toml",
                "manifest-path: flexpad-firmware/Cargo.toml",
                "tag-prefix: firmware-v",
                "echo \"REPOSITORY_URL=$address\" >> \"$GITHUB_ENV\"",
                "uses: TripleT3005/TripleT3005/actions/inno-setup@main",
                "script: installer/FlexPad.iss",
                "defines: AppUrl=${{ env.REPOSITORY_URL }}",
                "flexpad-desktop/target/release/flexpad.exe",
                "uses: TripleT3005/TripleT3005/actions/linux-packages@main",
                "control: installer/linux/control",
                "spec: installer/linux/flexpad.spec",
                "replacements: APP_URL=${{ env.REPOSITORY_URL }}",
                r#"sed "s|APP_URL|$REPOSITORY_URL|" installer/linux/copyright"#,
                "uses: TripleT3005/TripleT3005/actions/macos-app@main",
                "version: ${{ env.VERSION }}",
                "uses: TripleT3005/TripleT3005/actions/publish-release@main",
            ],
        );
    }

    #[test]
    fn language_and_layout_files_link_to_the_issues() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let issues = format!("{REPOSITORY}/issues");
        for (folder, extension) in [
            (root.join("lang"), "lang"),
            (root.join("../layouts"), "layout"),
        ] {
            for entry in std::fs::read_dir(&folder).expect("folder exists") {
                let path = entry.expect("entry").path();
                if path.extension().is_none_or(|found| found != extension) {
                    continue;
                }
                let text = std::fs::read_to_string(&path).expect("readable file");
                let link = text
                    .lines()
                    .find_map(|line| line.strip_prefix("# Please report")?.split_once(": "))
                    .map(|(_, link)| link.trim());
                assert_eq!(link, Some(issues.as_str()), "{}", path.display());
            }
        }
    }

    // Helpers

    #[test]
    fn helpers_read_versions() {
        let manifest =
            "[package]\nname = \"x\"\nversion = \"1.2.3\"\n\n[dependencies]\nversion = \"9\"\n";
        let changelog =
            "# Changelog\n\n## [1.2.3] - 2026-01-01\n\ntext\n\n## [1.2.2] - 2025-12-01\n\nold\n";
        let with_unreleased = "# Changelog\n\n## [Unreleased]\n\nnew\n\n## [1.2.3] - 2026-01-01\n";

        assert_eq!(package_version(manifest), Some("1.2.3"));
        assert_eq!(changelog_section(with_unreleased, UNRELEASED), Some("new"));
        assert_eq!(
            changelog_section(changelog, "1.2.3"),
            Some("- 2026-01-01\n\ntext")
        );
        assert_eq!(changelog_section(changelog, "0.9.0"), None);
        assert!(contains_version_literal("AppVersion=1.2.3"));
        assert!(!contains_version_literal("AppVersion={#AppVersion}"));
        assert!(!contains_version_literal("MinVersion=10.0"));
        assert!(is_date("2026-12-07"));
        assert!(!is_date("2026-13-01"));
        assert!(!is_date("2026-12-7"));
        assert!(!is_date("07.12.2026"));
        assert!(!is_date("2026-12-07 (beta)"));
    }

    #[test]
    fn newest_release_section_is_validated() {
        assert_newest_release_is(
            &format!(
                "# Changelog

## [Unreleased]

{RELEASE_1_2_3}
## [1.2.2] - 2025-12-01
"
            ),
            "1.2.3",
        );
        assert_newest_release_is(
            &format!(
                "# Changelog

{RELEASE_1_2_3}"
            ),
            "1.2.3",
        );
    }

    #[test]
    #[should_panic(expected = "must be [1.2.4], not Some(\"1.2.3\")")]
    fn version_without_changelog_section_is_rejected() {
        assert_newest_release_is(
            &format!(
                "# Changelog

## [Unreleased]

{RELEASE_1_2_3}"
            ),
            "1.2.4",
        );
    }

    #[test]
    #[should_panic(expected = "must be [1.2.3], not None")]
    fn changelog_without_version_sections_is_rejected() {
        assert_newest_release_is(
            "# Changelog

## [Unreleased]
",
            "1.2.3",
        );
    }

    #[test]
    #[should_panic(expected = "must be '## [1.2.3] - YYYY-MM-DD'")]
    fn version_heading_without_date_is_rejected() {
        assert_newest_release_is(
            &format!(
                "# Changelog

{}",
                RELEASE_1_2_3.replace(" - 2026-01-01", "")
            ),
            "1.2.3",
        );
    }

    #[test]
    #[should_panic(expected = "[1.2.3] section needs English and Deutsch")]
    fn version_section_in_one_language_is_rejected() {
        assert_newest_release_is(
            "# Changelog

## [1.2.3] - 2026-01-01

### English

- New
",
            "1.2.3",
        );
    }
}
