# <img src="assets/icons/icon.svg" alt="" width="40" height="40" align="center"> FlexPad

<!-- web:skip -->
[English](#english) · [Deutsch](#deutsch)
<!-- /web:skip -->

## English

FlexPad is a freely configurable macro pad based on the ESP32-S3. The board acts as a USB keyboard and media controller and runs key sequences when a button is pressed, a toggle switch is flipped or an encoder is turned. A cross-platform desktop app written in Rust ([iced](https://iced.rs/)) lets you place buttons, toggle switches and rotary encoders on a canvas, assign GPIO pins and macros, and transfers the configuration to the device over USB serial; the firmware is written in Rust as well ([esp-hal](https://github.com/esp-rs/esp-hal), [Embassy](https://embassy.dev/)).

> Feedback and bug reports are welcome as [issues](../../issues). Not affiliated with or endorsed by Espressif Systems.

<p>
  <img src="assets/screenshot-light.png" alt="FlexPad configurator with five tiles and the Tile Inspector (light mode)" width="49%">
  <img src="assets/screenshot-dark.png" alt="FlexPad configurator with five tiles and the Tile Inspector (dark mode)" width="49%">
</p>

### Features
- Up to 25 inputs on one ESP32-S3: push buttons, toggle switches and EC11 rotary encoders
- Macros made of key presses and releases, delays, media keys and text
- Visual editor: place tiles on a canvas, assign pins and build macros from presets or step by step
- Debounce time, encoder resolution and direction adjustable per tile
- Buttons with a second macro on a long press, or repeating their macro while held (e.g. for volume or arrow keys)
- Profiles stored locally and on the device; the device works without the app once configured
- Text typed for five keyboard layouts: English (US and UK), German, German (Switzerland) and French
- App in 51 languages, including German dialects and a few fun languages
- No driver, no account, no network access except an optional update check (see [Privacy](#privacy))

### Hardware
| Part | Notes |
|---|---|
| ESP32-S3 board with native USB and at least 8 MB flash | Developed with an ESP32-S3 dev module with 16 MB flash and 8 MB octal PSRAM (N16R8). Boards with only 4 MB flash cannot store a profile, because the profile partition starts after the first 4 MB. |
| Push buttons | One side to a GPIO pin, the other side to GND. Internal pull-ups are used, no resistors needed. |
| EC11 rotary encoder (optional) | Pins A and B to two GPIO pins, the middle pin C to GND. The push button of the encoder like a normal button. |
| Toggle switch (optional) | Like a push button: one side to a GPIO pin, the other side to GND. Closed is on, open is off. |

**Usable pins:** 1, 2, 4–18, 21, 38–42, 47, 48 (25 inputs). Left out on purpose: GPIO 0, 3, 45 and 46 (strapping pins), 19/20 (USB) and 33–37, which modules with octal PSRAM or octal flash (such as N16R8) use internally.

### Installation
Download the app from [Releases](../../releases) (releases named `FlexPad <version>`, tag `v<version>`). The app contains the matching firmware and installs or updates it on the board (see [Firmware](#firmware)). The firmware is also published on its own as `FlexPad firmware <version>` (tag `firmware-v<version>`). Changes are listed in the changelogs of the [app](flexpad-desktop/CHANGELOG.md) and the [firmware](flexpad-firmware/CHANGELOG.md).

#### App
**Windows:** run `FlexPad-<version>-windows-x64-setup.exe`. It installs for the current user without administrator rights (to `%LOCALAPPDATA%\Programs\FlexPad`); "Install for all users" installs to `C:\Program Files\FlexPad` and asks for administrator rights. Options: Start menu entry (on), desktop shortcut (off). Instead of the installer you can use the portable archive `…-windows-x64-portable.zip`.

**macOS:** open `…-macos-arm64.dmg` (Apple silicon) and drag FlexPad into the Applications folder.

**Linux:** on Debian, Ubuntu, Linux Mint and similar, install `flexpad_<version>_amd64.deb` (e.g. `sudo apt install ./flexpad_1.2.0_amd64.deb`); on Fedora, openSUSE and similar, install `flexpad-<version>-1.x86_64.rpm` (e.g. `sudo dnf install ./flexpad-1.2.0-1.x86_64.rpm`). Both add FlexPad to the application menu. For other distributions, extract `…-linux-x64.tar.gz` and start `flexpad`; it needs `libudev` and glibc 2.35 or newer (e.g. Ubuntu 22.04, Debian 12, Fedora 36). To access the USB serial port, your user must be in the group `dialout` (Debian, Ubuntu, Fedora) or `uucp` (Arch): `sudo usermod -aG dialout $USER`, then log in again.

The app is not signed, so the system may warn on the first start:
- **Windows:** SmartScreen → "More info" → "Run anyway"
- **macOS:** the app is not notarized by Apple. On the first start macOS refuses to open it; then choose System Settings → Privacy & Security → "Open Anyway" (on older versions: right-click the app → "Open"). This is needed only once.

Each download has a `.sha256` file to verify it, and the release notes link a VirusTotal scan. `gh attestation verify <file> --repo TripleT3005/FlexPad` checks that a file was built by the release workflow of this repository.

#### Installer parameters
| Parameter | Effect |
|---|---|
| `/CURRENTUSER` | Install for the current user only (default) |
| `/ALLUSERS` | Install for all users (asks for administrator rights) |
| `/DIR="C:\Path"` | Installation folder |
| `/SILENT`, `/VERYSILENT` | Without wizard (with or without progress window) |
| `/SUPPRESSMSGBOXES` | No message boxes in silent mode |
| `/TASKS="desktopicon"` | Add a desktop shortcut; without the parameter there is none |
| `/NOICONS` | No Start menu entry |
| `/LOG="C:\Path\setup.log"` | Write a log file |

Example: `FlexPad-1.2.0-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="desktopicon"`

Profiles and settings are stored per user and are not set by the installer. Uninstalling removes the program and its shortcuts but keeps your profiles and settings (see [Privacy](#privacy) for the folders).

#### Firmware
The app contains the firmware of its own version and writes it itself, no extra tool needed:

- **Update:** if the connected FlexPad runs an older firmware, a bar above the canvas shows "Update firmware". The app restarts the FlexPad into its bootloader, writes the firmware and restarts it.
- **First installation or recovery:** hold **BOOT**, press **RESET**, release **BOOT** (or hold **BOOT** while plugging in the board), then click **Scan**. A bar above the canvas shows "Install firmware" for the board in bootloader mode.

Do not unplug the board while the progress bar is shown. If the board does not restart by itself afterwards, press **RESET** or unplug it briefly. The profile stored on the device is kept: only bootloader, partition table and app are written, and the image ends before the profile partition.

Alternatively, `FlexPad-firmware-<version>-esp32s3.bin` from the firmware release contains bootloader, partition table and firmware in one image for an ESP32-S3 with at least 8 MB flash. It is written with [espflash](https://github.com/esp-rs/espflash) (prebuilt downloads on its releases page, or `cargo install espflash`):

1. Put the board into download mode: hold **BOOT**, press **RESET**, release **BOOT**. If the FlexPad firmware is already running, sending `REBOOT_BOOTLOADER` over its serial port does the same.
2. `espflash write-bin --chip esp32s3 --no-stub --before no-reset --after no-reset --port <port> 0x0 FlexPad-firmware-<version>-esp32s3.bin`
3. Press **RESET** (or unplug the board briefly). The board then shows up as "FlexPad".

A profile already stored on the device is kept: the image ends before the profile partition.

### Usage
1. Connect the FlexPad via USB and start the app.
2. **Scan**, select the device and **Connect**.
3. Choose the **Keyboard layout** of the computer the pad is used with; the key names in the macro editor follow it.
4. **Load Config** reads the configuration stored on the device.
5. Add tiles with **Add Tile** (button, EC11 encoder, toggle switch or [your own components](#components)), drag them into place and select one to edit it in the **Tile Inspector**:
   - **Pins**: choose the GPIO pin for each connection of the component (only free, usable pins are offered),
   - **Parameters**: debounce time, and for encoders the steps per detent and the direction. For buttons and the push button of an encoder: **Repeat while held** with the time until the first repeat and the time between repeats, or, once the long press has a macro, the time after which a press counts as long (default 500 ms),
   - **Functions** (e.g. press, long press, turn right, turn left; for a toggle switch turn on and turn off): open one to edit its macro. Without a long-press macro, a button runs its macro right when it is pressed; with one, a short press runs on release and a long press as soon as the time is reached. Long press and repeat exclude each other,
   - in a function, build the macro from **Presets** or add actions (Press, Release, Delay, Media, Text) one by one. Presets and the macros of new tiles press the letters of the keyboard layout chosen in the profile, e.g. "Select All" presses Ctrl and the key labeled A, which is `KeyQ` on a French layout; so choose the layout first. **Advanced View** shows the macro as raw JSON for editing.
   - **Test** next to a function runs its macro once on the connected device without saving anything; the answer (queued, busy or the reason for an error) is shown at the function. The macro types into the window that has the focus; text uses the keyboard layout of the profile stored on the device.
6. The **Profile** menu at the end of the profile row holds the profile actions: **Save Profile** stores the profile on your computer, **New Profile** saves a copy under a new name. **Set Config** sends the profile to the device.
7. To pass a profile on or keep a backup, **Export...** in the same menu saves the current profile as a JSON file wherever you choose. **Import...** reads such a file (older formats are converted), adds it to the profile list and opens it; if a profile with that name already exists, the import gets a new name such as `Desk_2` instead of replacing it. **Open profile folder** opens the profile folder in your file manager. On Linux the file dialogs need `zenity` or `kdialog`.

Wiring test: while the app is connected, pressing a button, flipping a toggle switch or turning an encoder briefly highlights its tile on the canvas, and the status bar names the pin (e.g. "GPIO 12 pressed – not assigned" for a pin no tile uses, or "Switch on GPIO 5 turned off – Light").

#### Updates
At start and then every 24 hours, the app checks whether a newer release exists and then shows "Version x.y.z available" in the status bar; a click opens the release page. Nothing is downloaded or installed automatically. **Check for updates** in the status bar switches the check off (see [Privacy](#privacy)).

#### Languages
The app comes in 51 languages, including German dialects and a few fun languages; [LANGUAGES.md](flexpad-desktop/LANGUAGES.md) lists all codes. With **Automatic** in the **Language** list of the status bar, it follows the system language (on Linux `LANGUAGE`, `LC_ALL`, `LC_MESSAGES` and `LANG`) and falls back to English; dialects and fun languages are only used when chosen there. The choice is saved in the settings. This README names the buttons with their English labels.

The translations were generated by Claude (AI). Most of them have not been checked by a native speaker yet; [LANGUAGES.md](flexpad-desktop/LANGUAGES.md) and the header of each file show which ones have. If you notice a mistake or know a better wording, please open an [issue](../../issues) or a pull request. Reviewers are credited with their GitHub name in the language file and in [LANGUAGES.md](flexpad-desktop/LANGUAGES.md), if they agree.

The texts are plain text files named after the language code, e.g. `de.lang` or `pt-BR.lang`, with one `key = text` per line, in [`flexpad-desktop/lang`](flexpad-desktop/lang). They are built into the app. To add a language or change single texts, put a file with the same format into the folder `lang` next to the settings (on Windows `%APPDATA%\FlexPad\lang`, on macOS `~/Library/Application Support/FlexPad/lang`, on Linux `~/.config/flexpad/lang`); its texts take priority. To start a new language, copy [`en.lang`](flexpad-desktop/lang/en.lang), translate the texts after the `=` and keep the keys and placeholders such as `{name}`. Missing texts are taken from the fallback language (`language.fallback`), otherwise from English.

#### Components
The components offered by **Add Tile** are described in JSON files: name, pins, functions with their default macros, and parameters. Button, EC11 encoder and toggle switch are built in. To add your own, e.g. another encoder model with different defaults or an encoder without a push button, put a definition into the folder `components` next to the settings (on Windows `%APPDATA%\FlexPad\components`, on macOS `~/Library/Application Support/FlexPad/components`, on Linux `~/.config/flexpad/components`) and restart the app. Each definition uses one of the kinds the firmware knows (`button`, `encoder`, `switch`), so no new firmware is needed. [docs/components.md](docs/components.md) describes the format.

#### Keyboard layouts
Text actions are typed for the keyboard layout chosen in the profile: English (US), English (UK), German, German (Switzerland) or French, as on Windows and Linux (macOS places some characters elsewhere). Characters the layout cannot type are skipped by the device; the macro editor names them. Each layout is a file `<code>.layout` in [`layouts`](layouts) with labels and characters per key position; the firmware and the app compile them in, so a new layout needs a new build of both, but no code. [LAYOUTS.md](LAYOUTS.md) describes the format and lists all layouts and whether they have been reviewed. The layout files were generated by Claude (AI); if a character is typed wrongly, please open an [issue](../../issues) or a pull request.

### How it works
The firmware polls the configured pins every millisecond, debounces buttons and switches, decodes encoders and runs the assigned macro as USB HID keyboard and consumer control (media keys) reports. The profile is stored as JSON in its own flash partition with two slots and a checksum, so it survives a restart and an interrupted save.

The app and the device talk over the USB serial port of the board (line-based text commands, each terminated with `\n`). The complete protocol and profile format are described in [docs/protocol.md](docs/protocol.md); overview:

| Command | Response |
|---|---|
| `GET_DEVICE_INFO` | `DEVICE_INFO:FlexPad,<serial number>,<firmware version>,<protocol version>` |
| `GET_CONFIG` | `CONFIG_DATA:<profile JSON>` |
| `SET_CONFIG:<profile JSON>` | `CONFIG_SAVED`, or `CONFIG_ERROR:<reason>` (e.g. `unusable_pin:35`, `duplicate_pin:4`) without changing the stored profile |
| `RUN_MACRO:<function JSON>` | Runs a macro for testing, e.g. `RUN_MACRO:{"actions":[{"media":"mute"}]}`: `MACRO_QUEUED`, or `MACRO_ERROR:<reason>` |
| `REBOOT_BOOTLOADER` | `REBOOTING:bootloader`, then the board restarts in download mode for flashing |
| – | Sent by the device: `EVENT:PIN:<pin>:PRESSED`/`RELEASED` and `EVENT:ENCODER:<pin a>:RIGHT`/`LEFT` |

Each function of a tile holds a macro as a list of actions: `{"press":"<key>"}`, `{"release":"<key>"}`, `{"delay":<ms>}`, `{"media":"<action>"}` and `{"text":"<text>"}` (typed with the keyboard layout chosen in the profile, see [Keyboard layouts](#keyboard-layouts)). Example (copy): `{"actions":[{"press":"ControlLeft"},{"press":"KeyC"},{"delay":50},{"release":"KeyC"},{"release":"ControlLeft"}]}`. Older profiles with comma-separated macro strings (`P:ControlLeft,P:KeyC,…`) are converted when loaded.

Key names describe the physical key position on a US keyboard, using the names of [`KeyboardEvent.code`](https://developer.mozilla.org/en-US/docs/Web/API/UI_Events/Keyboard_event_code_values) (`KeyA`, `Digit1`, `ControlLeft`, `Semicolon`, `IntlBackslash`, `NumpadAdd`, `F13` …). On a German layout, `Semicolon` therefore types `ö` and `KeyZ` types `y`. The app shows the keys with the labels of the keyboard layout chosen in the profile (e.g. `KeyY` as "Z" on a German layout); older names from earlier versions (`lctrl`, `ael`, `kp_1` …) are converted when a profile is loaded. Macros run in the background: the device keeps answering serial commands, and all keys are released when a macro ends.

### Privacy
- **The firmware never connects to the internet.** The app makes one optional request, the update check: at start and then every 24 hours while it runs, it sends an HTTPS GET request to `https://api.github.com/repos/TripleT3005/FlexPad/releases/latest` and receives the information about the latest release (version number and link), which is compared with the installed version; if it is newer, "Version x.y.z available" appears in the status bar at the bottom and opens the release page in your browser when clicked. Nothing is downloaded or installed. GitHub sees your IP address and the `User-Agent` `FlexPad/<version>`; nothing else is sent. Switch it off with **Check for updates** in the status bar (saved in the settings); then the app makes no request at all.
- The app only talks to serial ports on your computer. To find FlexPad devices it only opens USB serial ports whose USB serial number starts with `FlexPad-` (Espressif vendor ID `303A`) and asks them with `GET_DEVICE_INFO`; other devices are not touched. A scan also looks in the port list for an ESP32-S3 in bootloader mode (`303A:0009`) without opening it; that port is only opened when you click "Install firmware" or "Update firmware".
- Profiles and settings are stored per user: on Windows in `%APPDATA%\FlexPad`, on macOS in `~/Library/Application Support/FlexPad`, on Linux settings in `~/.config/flexpad` and profiles in `~/.local/share/flexpad` (or the folders set in `XDG_CONFIG_HOME` and `XDG_DATA_HOME`). Files from the folder `FlexPad` in the home directory used by earlier versions are moved there once on start. Position and size of the window belong to the computer and are kept in `window.json`: on Windows in `%LOCALAPPDATA%\FlexPad`, on macOS next to the settings, on Linux in `~/.local/state/flexpad` (or `XDG_STATE_HOME`). The device stores the complete profile you send to it, so **Load Config** shows the same profile on any computer. It also keeps the profile saved before, so that an interrupted save does not lose the configuration; each save completely overwrites the older of the two. Older profiles are converted to the current format when loaded.
- The language files are built into the app or read from the local `lang` folder next to the settings; choosing a language makes no network request.
- Component definitions are built into the app or read from the local `components` folder next to the settings; they cause no network requests.
- **Export...** and **Import...** only write or read the file you choose in the file dialog, and **Open profile folder** only opens the local profile folder; none of them makes a network request. The dialogs are those of the system (on macOS via `osascript`, on Linux via `zenity` or `kdialog`).
- The device identifies itself with a serial number derived from the chip's MAC address.

<!-- web:skip -->

### Building
#### Desktop app
Requires [Rust](https://www.rust-lang.org/tools/install) 1.88 or newer (edition 2024). On Linux, the serial port library also needs `libudev` (e.g. `sudo apt install libudev-dev pkg-config`).

```
cd flexpad-desktop
cargo run --release
```

`cargo test` runs the unit tests; CI checks formatting, `clippy` and tests on Windows, Linux and macOS.

What app and firmware must agree on lives in [`flexpad-shared`](flexpad-shared): the protocol version, the component kinds with their limits and input pins, the key names and the keyboard layouts from [`layouts`](layouts). Both build it as a dependency; `cargo test --all-features` in that folder runs its own tests. A change there affects both programs, so it usually needs a new firmware version.

The license list for releases is created with [`third_party_licenses.py`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/third_party_licenses.py) (Python 3, standard library only), e.g. `python third_party_licenses.py --manifest-path flexpad-desktop/Cargo.toml --rust-std --output THIRD-PARTY-LICENSES.txt` in the repository root. The Windows installer needs this file.

Without further setup the app is built without firmware, and firmware updates are disabled. To embed a firmware image, point `FLEXPAD_FIRMWARE_IMAGE` to a merged image (built as in [Firmware](#firmware-1) with `espflash save-image --chip esp32s3 --merge --skip-padding --flash-size 8mb --partition-table partitions.csv <elf> <image>`), e.g. `FLEXPAD_FIRMWARE_IMAGE=/path/to/firmware.bin cargo build --release`. The release workflow does this with the firmware built in the same run.

The icons in [`assets/icons`](assets/icons) (ICO and PNG in all common sizes) are generated from `icon.svg` with [`render-icons.mjs`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/render-icons.mjs), which needs Node.js and Edge or Chrome: `node render-icons.mjs assets/icons`. The app, the setup, the Linux and macOS packages and the release announcement take their icon from there.

#### Firmware
The firmware in `flexpad-firmware/` needs `espflash` and the Xtensa Rust toolchain in the version the workflows use (`ESP_TOOLCHAIN_VERSION`; esp-hal 1.3 needs 1.100.0.0 or newer):

```
cargo install espup espflash --locked
espup install --targets esp32s3 --toolchain-version 1.100.0.0
```

Afterwards, open a new terminal (Linux and macOS: `. ~/export-esp.sh`) and build. The repository does not select the toolchain itself, so select it once for the folder with `rustup override set esp` (stored in rustup, not in the repository) or call `cargo +esp …`:

```
cd flexpad-firmware
rustup override set esp
cargo build --release
cargo +stable test --lib --target <host target>   # protocol tests on your computer, e.g. x86_64-pc-windows-msvc
```

To flash, the board must be in download mode. If the FlexPad firmware is already running, send `REBOOT_BOOTLOADER` over the serial port; otherwise hold **BOOT**, press **RESET** and release **BOOT**. Then flash to the new port:

```
espflash flash --no-stub --before no-reset --after watchdog-reset --partition-table partitions.csv --port <port> target/xtensa-esp32s3-none-elf/release/flexpad-firmware
```

After flashing, press **RESET** (or unplug the board briefly) to start the firmware. `espflash` may report an error for the final `FlashEnd` step; the firmware is written anyway. The profile is stored in its own partition `flexpad` (64 KB) and is kept when a new firmware is flashed.

#### Releases
App and firmware have their own versions: `flexpad-desktop/Cargo.toml` with [flexpad-desktop/CHANGELOG.md](flexpad-desktop/CHANGELOG.md), and `flexpad-firmware/Cargo.toml` with [flexpad-firmware/CHANGELOG.md](flexpad-firmware/CHANGELOG.md). A test and the release workflow check that each version matches the newest section of its changelog. When a new version is merged into `main`, the release workflow publishes it: the app as `v<version>` (marked as latest release), the firmware as `firmware-v<version>`; the changelog section becomes the release notes. The app always contains the current firmware, so a new firmware version also needs a new app version, otherwise the release fails; a new app version alone does not need a firmware release. Changes without a new version are collected under `[Unreleased]`; a release fails while that section still has entries. Versions `0.x` and versions with a suffix like `1.1.0-beta.1` are published as pre-releases. Compatibility between app and firmware is decided by the protocol version in `GET_DEVICE_INFO` (see [docs/protocol.md](docs/protocol.md)), not by equal version numbers.

Dependabot updates of components built into the app or the firmware are not entered in the changelogs one by one, but collected in the section of the next version of the app or the firmware, in English and German, e.g. `Updated third-party components: tokio 1.54.1.` [`dependency_updates.py`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/dependency_updates.py) with `--manifest-path flexpad-desktop/Cargo.toml --changelog flexpad-desktop/CHANGELOG.md` lists them for the app since its last release and suggests the entry; for the firmware, use `--manifest-path flexpad-firmware/Cargo.toml --changelog flexpad-firmware/CHANGELOG.md --tag-pattern firmware-v*`. The release workflow fails if one of them is missing from the section of the new version.

<!-- /web:skip -->

### License
[MIT](LICENSE)

Release packages, the installer and the Linux packages include `THIRD-PARTY-LICENSES.txt` with the licenses of all third-party components built into the app and its embedded firmware; each firmware release has its own `FlexPad-firmware-<version>-third-party-licenses.txt`. The CI fails if a dependency uses a license that is not on the allow list in [`third_party_licenses.py`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/third_party_licenses.py).

## Deutsch

FlexPad ist ein frei konfigurierbares Makropad auf Basis des ESP32-S3. Das Board meldet sich als USB-Tastatur und Mediensteuerung und führt Tastenfolgen aus, wenn ein Taster gedrückt, ein Kippschalter umgelegt oder ein Encoder gedreht wird. Eine plattformübergreifende Desktop-App in Rust ([iced](https://iced.rs/)) platziert Taster, Kippschalter und Drehencoder auf einer Arbeitsfläche, ordnet GPIO-Pins und Makros zu und überträgt die Konfiguration per USB-Seriell auf das Gerät; auch die Firmware ist in Rust geschrieben ([esp-hal](https://github.com/esp-rs/esp-hal), [Embassy](https://embassy.dev/)).

> Rückmeldungen und Fehlerberichte gern als [Issue](../../issues). Keine Verbindung zu Espressif Systems und nicht von Espressif unterstützt.

<p>
  <img src="assets/screenshot-light.png" alt="FlexPad-Konfigurator mit fünf Kacheln und dem Tile Inspector (heller Modus)" width="49%">
  <img src="assets/screenshot-dark.png" alt="FlexPad-Konfigurator mit fünf Kacheln und dem Tile Inspector (dunkler Modus)" width="49%">
</p>

### Funktionen
- Bis zu 25 Eingänge an einem ESP32-S3: Taster, Kippschalter und EC11-Drehencoder
- Makros aus Drücken und Loslassen von Tasten, Pausen, Medientasten und Text
- Grafischer Editor: Kacheln auf einer Arbeitsfläche platzieren, Pins zuordnen und Makros aus Vorlagen oder Schritt für Schritt erstellen
- Entprellzeit, Encoder-Auflösung und Drehrichtung pro Kachel einstellbar
- Taster mit einem zweiten Makro für langes Drücken oder mit Wiederholen, solange sie gedrückt sind (z. B. für Lautstärke oder Pfeiltasten)
- Profile lokal und auf dem Gerät gespeichert; einmal eingerichtet, arbeitet das Gerät ohne die App
- Text für fünf Tastaturlayouts: Englisch (US und UK), Deutsch, Deutsch (Schweiz) und Französisch
- App in 51 Sprachen, darunter deutsche Dialekte und einige Spaßsprachen
- Kein Treiber, kein Konto, keine Netzwerkzugriffe außer einer optionalen Update-Prüfung (siehe [Datenschutz](#datenschutz))

### Hardware
| Bauteil | Hinweise |
|---|---|
| ESP32-S3-Board mit nativem USB und mindestens 8 MB Flash | Entwickelt mit einem ESP32-S3-Dev-Module mit 16 MB Flash und 8 MB Octal-PSRAM (N16R8). Boards mit nur 4 MB Flash können kein Profil speichern, weil die Profil-Partition erst nach den ersten 4 MB beginnt. |
| Taster | Eine Seite an einen GPIO-Pin, die andere an GND. Die internen Pull-ups werden genutzt, Widerstände sind nicht nötig. |
| EC11-Drehencoder (optional) | Pins A und B an zwei GPIO-Pins, der mittlere Pin C an GND. Der Taster des Encoders wie ein normaler Taster. |
| Kippschalter (optional) | Wie ein Taster: eine Seite an einen GPIO-Pin, die andere an GND. Geschlossen ist ein, offen ist aus. |

**Nutzbare Pins:** 1, 2, 4–18, 21, 38–42, 47, 48 (25 Eingänge). Bewusst ausgenommen: GPIO 0, 3, 45 und 46 (Strapping-Pins), 19/20 (USB) und 33–37, die Module mit Octal-PSRAM oder Octal-Flash (z. B. N16R8) intern nutzen.

### Installation
Die App gibt es unter [Releases](../../releases) (Releases mit Namen `FlexPad <Version>`, Tag `v<Version>`). Die App enthält die passende Firmware und installiert oder aktualisiert sie auf dem Board (siehe [Firmware](#firmware-2)). Die Firmware erscheint außerdem einzeln als `FlexPad firmware <Version>` (Tag `firmware-v<Version>`). Änderungen stehen in den Changelogs von [App](flexpad-desktop/CHANGELOG.md) und [Firmware](flexpad-firmware/CHANGELOG.md).

#### App
**Windows:** `FlexPad-<Version>-windows-x64-setup.exe` ausführen. Es installiert für den aktuellen Benutzer ohne Administratorrechte (nach `%LOCALAPPDATA%\Programs\FlexPad`); „Für alle Benutzer installieren“ installiert nach `C:\Program Files\FlexPad` und fragt nach Administratorrechten. Optionen: Startmenü-Eintrag (an), Desktop-Verknüpfung (aus). Statt des Installers geht auch das portable Archiv `…-windows-x64-portable.zip`.

**macOS:** `…-macos-arm64.dmg` (Apple Silicon) öffnen und FlexPad in den Ordner Programme ziehen.

**Linux:** Unter Debian, Ubuntu, Linux Mint und ähnlichen `flexpad_<Version>_amd64.deb` installieren (z. B. `sudo apt install ./flexpad_1.2.0_amd64.deb`), unter Fedora, openSUSE und ähnlichen `flexpad-<Version>-1.x86_64.rpm` (z. B. `sudo dnf install ./flexpad-1.2.0-1.x86_64.rpm`). Beide tragen FlexPad ins Anwendungsmenü ein. Für andere Distributionen `…-linux-x64.tar.gz` entpacken und `flexpad` starten; es braucht `libudev` und glibc 2.35 oder neuer (z. B. Ubuntu 22.04, Debian 12, Fedora 36). Für den Zugriff auf den USB-Seriell-Port muss der eigene Benutzer in der Gruppe `dialout` (Debian, Ubuntu, Fedora) bzw. `uucp` (Arch) sein: `sudo usermod -aG dialout $USER`, danach neu anmelden.

Die Anwendung ist nicht signiert, deshalb warnt das System beim ersten Start eventuell:
- **Windows:** SmartScreen → „Weitere Informationen“ → „Trotzdem ausführen“
- **macOS:** Die App ist nicht von Apple beglaubigt. Beim ersten Start verweigert macOS das Öffnen; dann unter Systemeinstellungen → Datenschutz & Sicherheit „Dennoch öffnen“ wählen (bei älteren Versionen: Rechtsklick auf die App → „Öffnen“). Das ist nur einmal nötig.

Zu jedem Download gibt es eine `.sha256`-Datei, um ihn zu prüfen, und die Release-Notizen verlinken einen VirusTotal-Scan. `gh attestation verify <Datei> --repo TripleT3005/FlexPad` prüft, dass eine Datei vom Release-Workflow dieses Repos gebaut wurde.

#### Installer-Parameter
| Parameter | Wirkung |
|---|---|
| `/CURRENTUSER` | Nur für den aktuellen Benutzer installieren (Standard) |
| `/ALLUSERS` | Für alle Benutzer installieren (fragt nach Administratorrechten) |
| `/DIR="C:\Pfad"` | Installationsordner |
| `/SILENT`, `/VERYSILENT` | Ohne Assistent (mit oder ohne Fortschrittsfenster) |
| `/SUPPRESSMSGBOXES` | Keine Meldungsfenster bei stiller Installation |
| `/TASKS="desktopicon"` | Desktop-Verknüpfung anlegen; ohne den Parameter gibt es keine |
| `/NOICONS` | Kein Startmenü-Eintrag |
| `/LOG="C:\Pfad\setup.log"` | Protokolldatei schreiben |

Beispiel: `FlexPad-1.2.0-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="desktopicon"`

Profile und Einstellungen gelten pro Benutzer und werden vom Installer nicht gesetzt. Die Deinstallation entfernt Programm und Verknüpfungen, lässt Profile und Einstellungen aber stehen (Ordner siehe [Datenschutz](#datenschutz)).

#### Firmware
Die App enthält die Firmware ihrer eigenen Version und schreibt sie selbst, ohne zusätzliches Werkzeug:

- **Aktualisieren:** Läuft auf dem verbundenen FlexPad eine ältere Firmware, zeigt eine Leiste über der Arbeitsfläche „Update firmware“. Die App startet den FlexPad in seinen Bootloader neu, schreibt die Firmware und startet ihn wieder.
- **Erstinstallation oder Wiederherstellung:** **BOOT** gedrückt halten, **RESET** drücken, **BOOT** loslassen (oder **BOOT** beim Einstecken gedrückt halten), dann **Scan** klicken. Für das Board im Bootloader-Modus zeigt eine Leiste über der Arbeitsfläche „Install firmware“.

Das Board nicht abziehen, solange der Fortschrittsbalken zu sehen ist. Startet es danach nicht von selbst neu, **RESET** drücken oder es kurz abziehen. Das auf dem Gerät gespeicherte Profil bleibt erhalten: Geschrieben werden nur Bootloader, Partitionstabelle und App, und das Image endet vor der Profil-Partition.

Alternativ enthält `FlexPad-firmware-<Version>-esp32s3.bin` aus dem Firmware-Release Bootloader, Partitionstabelle und Firmware in einem Image für einen ESP32-S3 mit mindestens 8 MB Flash. Geschrieben wird es mit [espflash](https://github.com/esp-rs/espflash) (fertige Downloads auf dessen Release-Seite oder `cargo install espflash`):

1. Das Board in den Download-Modus bringen: **BOOT** gedrückt halten, **RESET** drücken, **BOOT** loslassen. Läuft bereits die FlexPad-Firmware, geht das auch, indem man über ihren seriellen Port `REBOOT_BOOTLOADER` sendet.
2. `espflash write-bin --chip esp32s3 --no-stub --before no-reset --after no-reset --port <port> 0x0 FlexPad-firmware-<Version>-esp32s3.bin`
3. **RESET** drücken (oder das Board kurz abziehen). Danach meldet sich das Board als „FlexPad“.

Ein bereits gespeichertes Profil bleibt erhalten: Das Image endet vor der Profil-Partition.

### Bedienung
1. FlexPad per USB anschließen und die App starten.
2. **Scan**, das Gerät auswählen und **Connect**.
3. Unter **Keyboard layout** das Tastaturlayout des Rechners wählen, an dem das Pad benutzt wird; die Tastennamen im Makro-Editor richten sich danach.
4. **Load Config** liest die auf dem Gerät gespeicherte Konfiguration.
5. Mit **Add Tile** Kacheln hinzufügen (Taster, EC11-Encoder, Kippschalter oder [eigene Bauteile](#bauteile)), an die gewünschte Stelle ziehen und zum Bearbeiten im **Tile Inspector** auswählen:
   - **Pins**: für jeden Anschluss des Bauteils den GPIO-Pin wählen (angeboten werden nur freie, nutzbare Pins),
   - **Parameter**: Entprellzeit, bei Encodern zusätzlich Schritte pro Raste und Drehrichtung. Bei Tastern und dem Drucktaster eines Encoders: **Repeat while held** mit der Zeit bis zur ersten Wiederholung und der Zeit zwischen den Wiederholungen oder, sobald langes Drücken ein Makro hat, die Zeit, ab der ein Druck als lang gilt (Standard 500 ms),
   - **Funktionen** (z. B. Drücken, Lang drücken, Rechts drehen, Links drehen; beim Kippschalter Einschalten und Ausschalten): aufklappen, um das Makro zu bearbeiten. Ohne Makro für langes Drücken löst ein Taster sofort beim Drücken aus; mit einem läuft das kurze Drücken beim Loslassen und das lange, sobald die Zeit erreicht ist. Langes Drücken und Wiederholen schließen sich aus,
   - in einer Funktion das Makro aus **Presets** übernehmen oder Aktionen (Press, Release, Delay, Media, Text) einzeln hinzufügen. Vorlagen und die Makros neuer Kacheln drücken die Buchstaben des im Profil gewählten Tastaturlayouts, z. B. drückt „Select All“ Strg und die mit A beschriftete Taste, bei französischem Layout also `KeyQ`; das Layout daher zuerst wählen. **Advanced View** zeigt das Makro als rohes JSON zum Bearbeiten.
   - **Test** neben einer Funktion führt ihr Makro einmal auf dem verbundenen Gerät aus, ohne etwas zu speichern; die Antwort (in der Warteschlange, ausgelastet oder der Grund eines Fehlers) erscheint an der Funktion. Das Makro tippt in das Fenster, das den Fokus hat; Text verwendet das Tastaturlayout des auf dem Gerät gespeicherten Profils.
6. Das Menü **Profile** am Ende der Profilzeile enthält die Profil-Aktionen: **Save Profile** speichert das Profil auf dem Rechner, **New Profile** speichert eine Kopie unter neuem Namen. **Set Config** überträgt das Profil auf das Gerät.
7. Zum Weitergeben oder Sichern speichert **Export...** im selben Menü das aktuelle Profil als JSON-Datei an einem frei wählbaren Ort. **Import...** liest eine solche Datei (ältere Formate werden umgewandelt), nimmt sie in die Profilliste auf und öffnet sie; gibt es schon ein Profil mit diesem Namen, bekommt der Import einen neuen Namen wie `Desk_2`, statt es zu ersetzen. **Open profile folder** öffnet den Profilordner im Dateimanager. Unter Linux brauchen die Dateidialoge `zenity` oder `kdialog`.

Verdrahtungstest: Solange die App verbunden ist, hebt ein Tastendruck, das Umlegen eines Kippschalters oder eine Encoder-Drehung die zugehörige Kachel kurz auf der Arbeitsfläche hervor, und die Statusleiste nennt den Pin (z. B. „GPIO 12 pressed – not assigned“ für einen Pin ohne Kachel oder „Switch on GPIO 5 turned off – Light“).

#### Updates
Beim Start und danach alle 24 Stunden prüft die App, ob es ein neueres Release gibt, und zeigt dann in der Statusleiste „Version x.y.z available“; ein Klick öffnet die Release-Seite. Es wird nichts automatisch heruntergeladen oder installiert. **Check for updates** in der Statusleiste schaltet die Prüfung ab (siehe [Datenschutz](#datenschutz)).

#### Sprachen
Die App gibt es in 51 Sprachen, darunter deutsche Dialekte und einige Spaßsprachen; [LANGUAGES.md](flexpad-desktop/LANGUAGES.md) listet alle Codes. Mit **Automatisch** in der Liste **Sprache** in der Statusleiste folgt sie der Systemsprache (unter Linux `LANGUAGE`, `LC_ALL`, `LC_MESSAGES` und `LANG`) und fällt sonst auf Englisch zurück; Dialekte und Spaßsprachen werden nur verwendet, wenn man sie dort auswählt. Die Wahl wird in den Einstellungen gespeichert. Diese README nennt die Schaltflächen mit ihren englischen Beschriftungen.

Die Übersetzungen wurden von Claude (KI) erzeugt. Die meisten hat noch keine Muttersprachlerin und kein Muttersprachler geprüft; welche geprüft sind, zeigen [LANGUAGES.md](flexpad-desktop/LANGUAGES.md) und der Kopf jeder Datei. Wenn dir ein Fehler auffällt oder du eine bessere Formulierung kennst, eröffne gern ein [Issue](../../issues) oder einen Pull Request. Mit Einverständnis wird die prüfende Person mit ihrem GitHub-Namen in der Sprachdatei und in [LANGUAGES.md](flexpad-desktop/LANGUAGES.md) genannt.

Die Texte liegen in einfachen Textdateien, benannt nach dem Sprachcode, z. B. `de.lang` oder `pt-BR.lang`, mit einem `Schlüssel = Text` pro Zeile, in [`flexpad-desktop/lang`](flexpad-desktop/lang). Sie sind in die App eingebaut. Um eine Sprache zu ergänzen oder einzelne Texte zu ändern, legst du eine Datei im selben Format in den Ordner `lang` neben den Einstellungen (unter Windows `%APPDATA%\FlexPad\lang`, unter macOS `~/Library/Application Support/FlexPad/lang`, unter Linux `~/.config/flexpad/lang`); ihre Texte haben Vorrang. Für eine neue Sprache kopierst du [`en.lang`](flexpad-desktop/lang/en.lang), übersetzt die Texte nach dem `=` und lässt die Schlüssel und Platzhalter wie `{name}` unverändert. Fehlende Texte kommen aus der Rückfallsprache (`language.fallback`), sonst aus Englisch.

#### Bauteile
Die Bauteile, die **Add Tile** anbietet, sind in JSON-Dateien beschrieben: Name, Pins, Funktionen mit ihren Standard-Makros und Parameter. Taster, EC11-Encoder und Kippschalter sind eingebaut. Für eigene, z. B. ein anderes Encoder-Modell mit anderen Standardwerten oder einen Encoder ohne Drucktaster, legst du eine Definition in den Ordner `components` neben den Einstellungen (unter Windows `%APPDATA%\FlexPad\components`, unter macOS `~/Library/Application Support/FlexPad/components`, unter Linux `~/.config/flexpad/components`) und startest die App neu. Jede Definition nutzt eine der Arten, die die Firmware kennt (`button`, `encoder`, `switch`), eine neue Firmware ist also nicht nötig. [docs/components.md](docs/components.md) beschreibt das Format.

#### Tastaturlayouts
Textaktionen werden für das im Profil gewählte Tastaturlayout getippt: Englisch (US), Englisch (UK), Deutsch, Deutsch (Schweiz) oder Französisch, wie unter Windows und Linux (macOS legt einige Zeichen auf andere Tasten). Zeichen, die das Layout nicht tippen kann, überspringt das Gerät; der Makro-Editor nennt sie. Jedes Layout ist eine Datei `<code>.layout` in [`layouts`](layouts) mit Beschriftungen und Zeichen pro Tastenposition; Firmware und App binden sie beim Bauen ein, ein neues Layout braucht also einen neuen Build von beiden, aber keinen Code. [LAYOUTS.md](LAYOUTS.md) beschreibt das Format und listet alle Layouts und ob sie geprüft sind. Die Layout-Dateien wurden von Claude (KI) erzeugt; wenn ein Zeichen falsch getippt wird, eröffne gern ein [Issue](../../issues) oder einen Pull Request.

### Funktionsweise
Die Firmware fragt die konfigurierten Pins jede Millisekunde ab, entprellt Taster und Schalter, wertet Encoder aus und führt das zugeordnete Makro als USB-HID-Tastatur- und Mediensteuerungs-Reports aus. Das Profil liegt als JSON in einer eigenen Flash-Partition mit zwei Speicherplätzen und Prüfsumme; es übersteht so einen Neustart und ein unterbrochenes Speichern.

App und Gerät sprechen über den USB-Seriell-Port des Boards miteinander (zeilenbasierte Textbefehle, jeweils mit `\n` abgeschlossen). Das vollständige Protokoll und das Profilformat beschreibt [docs/protocol.md](docs/protocol.md) (auf Englisch); Überblick:

| Befehl | Antwort |
|---|---|
| `GET_DEVICE_INFO` | `DEVICE_INFO:FlexPad,<Seriennummer>,<Firmware-Version>,<Protokollversion>` |
| `GET_CONFIG` | `CONFIG_DATA:<Profil-JSON>` |
| `SET_CONFIG:<Profil-JSON>` | `CONFIG_SAVED` oder `CONFIG_ERROR:<grund>` (z. B. `unusable_pin:35`, `duplicate_pin:4`), ohne das gespeicherte Profil zu ändern |
| `RUN_MACRO:<funktions-JSON>` | Führt ein Makro zum Testen aus, z. B. `RUN_MACRO:{"actions":[{"media":"mute"}]}`: `MACRO_QUEUED` oder `MACRO_ERROR:<grund>` |
| `REBOOT_BOOTLOADER` | `REBOOTING:bootloader`, danach startet das Board zum Flashen im Download-Modus neu |
| – | Vom Gerät gesendet: `EVENT:PIN:<pin>:PRESSED`/`RELEASED` und `EVENT:ENCODER:<pin a>:RIGHT`/`LEFT` |

Jede Funktion einer Kachel enthält ein Makro als Liste von Aktionen: `{"press":"<taste>"}` drücken, `{"release":"<taste>"}` loslassen, `{"delay":<ms>}` warten, `{"media":"<aktion>"}` Medientaste und `{"text":"<text>"}` Text tippen (mit dem im Profil gewählten Tastaturlayout, siehe [Tastaturlayouts](#tastaturlayouts)). Beispiel (Kopieren): `{"actions":[{"press":"ControlLeft"},{"press":"KeyC"},{"delay":50},{"release":"KeyC"},{"release":"ControlLeft"}]}`. Ältere Profile mit kommagetrennten Makro-Strings (`P:ControlLeft,P:KeyC,…`) werden beim Laden umgewandelt.

Tastennamen beschreiben die physische Tastenposition auf einer US-Tastatur, mit den Namen von [`KeyboardEvent.code`](https://developer.mozilla.org/en-US/docs/Web/API/UI_Events/Keyboard_event_code_values) (`KeyA`, `Digit1`, `ControlLeft`, `Semicolon`, `IntlBackslash`, `NumpadAdd`, `F13` …). Bei deutschem Layout tippt `Semicolon` daher `ö` und `KeyZ` ein `y`. Die App zeigt die Tasten mit den Beschriftungen des im Profil gewählten Tastaturlayouts (z. B. `KeyY` als „Z“ bei deutschem Layout); ältere Namen früherer Versionen (`lctrl`, `ael`, `kp_1` …) werden beim Laden eines Profils umgestellt. Makros laufen im Hintergrund: Das Gerät beantwortet weiter serielle Befehle, und am Ende eines Makros werden alle Tasten losgelassen.

### Datenschutz
- **Die Firmware verbindet sich nie mit dem Internet.** Die App macht eine einzige optionale Anfrage, die Update-Prüfung: beim Start und danach alle 24 Stunden, solange sie läuft, sendet sie eine HTTPS-GET-Anfrage an `https://api.github.com/repos/TripleT3005/FlexPad/releases/latest` und erhält die Angaben zum neuesten Release (Versionsnummer und Link), die mit der installierten Version verglichen werden; ist sie neuer, erscheint in der Statusleiste unten „Version x.y.z available“, ein Klick öffnet die Release-Seite im Browser. Es wird nichts heruntergeladen oder installiert. GitHub sieht deine IP-Adresse und den `User-Agent` `FlexPad/<Version>`; sonst wird nichts gesendet. Abschalten lässt sich die Prüfung mit **Check for updates** in der Statusleiste (wird in den Einstellungen gespeichert); dann macht die App überhaupt keine Anfrage.
- Die App spricht nur mit seriellen Ports am eigenen Rechner. Um FlexPad-Geräte zu finden, öffnet sie nur USB-Seriell-Ports, deren USB-Seriennummer mit `FlexPad-` beginnt (Espressif-Hersteller-ID `303A`), und fragt sie mit `GET_DEVICE_INFO` ab; andere Geräte bleiben unberührt. Ein Scan sucht in der Portliste außerdem nach einem ESP32-S3 im Bootloader-Modus (`303A:0009`), ohne ihn zu öffnen; dieser Port wird nur geöffnet, wenn man „Install firmware“ oder „Update firmware“ klickt.
- Profile und Einstellungen liegen pro Benutzer unter Windows in `%APPDATA%\FlexPad`, unter macOS in `~/Library/Application Support/FlexPad`, unter Linux die Einstellungen in `~/.config/flexpad` und die Profile in `~/.local/share/flexpad` (bzw. in den Ordnern aus `XDG_CONFIG_HOME` und `XDG_DATA_HOME`). Dateien aus dem Ordner `FlexPad` im Benutzerverzeichnis, den frühere Versionen nutzten, werden beim Start einmalig dorthin verschoben. Position und Größe des Fensters gehören zum Rechner und liegen in `window.json`: unter Windows in `%LOCALAPPDATA%\FlexPad`, unter macOS neben den Einstellungen, unter Linux in `~/.local/state/flexpad` (bzw. `XDG_STATE_HOME`). Das Gerät speichert das komplette Profil, das man ihm schickt; **Load Config** zeigt daher an jedem Rechner dasselbe Profil. Zusätzlich behält es das zuvor gespeicherte Profil, damit ein unterbrochenes Speichern die Konfiguration nicht verliert; jedes Speichern überschreibt das ältere der beiden vollständig. Ältere Profile werden beim Laden ins aktuelle Format übernommen.
- Die Sprachdateien sind in die App eingebaut oder werden aus dem lokalen Ordner `lang` neben den Einstellungen gelesen; die Sprachwahl löst keine Netzwerkanfrage aus.
- Bauteil-Definitionen sind in die App eingebaut oder werden aus dem lokalen Ordner `components` neben den Einstellungen gelesen; sie lösen keine Netzwerkanfragen aus.
- **Export...** und **Import...** schreiben bzw. lesen nur die Datei, die man im Dateidialog wählt, und **Open profile folder** öffnet nur den lokalen Profilordner; keine davon löst eine Netzwerkanfrage aus. Die Dialoge sind die des Systems (unter macOS über `osascript`, unter Linux über `zenity` oder `kdialog`).
- Das Gerät meldet sich mit einer Seriennummer, die aus der MAC-Adresse des Chips gebildet wird.

<!-- web:skip -->

### Bauen
#### Desktop-App
Voraussetzung ist [Rust](https://www.rust-lang.org/tools/install) 1.88 oder neuer (Edition 2024). Unter Linux braucht die Seriell-Bibliothek zusätzlich `libudev` (z. B. `sudo apt install libudev-dev pkg-config`).

```
cd flexpad-desktop
cargo run --release
```

`cargo test` führt die Unit-Tests aus; die CI prüft Formatierung, `clippy` und Tests unter Windows, Linux und macOS.

Was App und Firmware gleich sehen müssen, steht in [`flexpad-shared`](flexpad-shared): die Protokollversion, die Bauteilarten mit ihren Grenzwerten und Eingangspins, die Tastennamen und die Tastaturlayouts aus [`layouts`](layouts). Beide bauen die Crate als Abhängigkeit ein; `cargo test --all-features` in diesem Ordner führt ihre eigenen Tests aus. Eine Änderung dort betrifft beide Programme und braucht daher meist eine neue Firmware-Version.

Die Lizenzliste für Releases entsteht mit [`third_party_licenses.py`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/third_party_licenses.py) (Python 3, nur Standardbibliothek), z. B. mit `python third_party_licenses.py --manifest-path flexpad-desktop/Cargo.toml --rust-std --output THIRD-PARTY-LICENSES.txt` im Wurzelordner des Repos. Der Windows-Installer braucht diese Datei.

Ohne weitere Einstellung wird die App ohne Firmware gebaut, Firmware-Updates sind dann abgeschaltet. Um ein Firmware-Image einzubetten, `FLEXPAD_FIRMWARE_IMAGE` auf ein zusammengeführtes Image setzen (gebaut wie unter [Firmware](#firmware-3) mit `espflash save-image --chip esp32s3 --merge --skip-padding --flash-size 8mb --partition-table partitions.csv <elf> <image>`), z. B. `FLEXPAD_FIRMWARE_IMAGE=/pfad/zu/firmware.bin cargo build --release`. Der Release-Workflow macht das mit der Firmware, die im selben Lauf gebaut wird.

Die Icons in [`assets/icons`](assets/icons) (ICO und PNG in allen gängigen Größen) entstehen aus `icon.svg` mit [`render-icons.mjs`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/render-icons.mjs), das Node.js und Edge oder Chrome braucht: `node render-icons.mjs assets/icons`. App, Setup, Linux- und macOS-Pakete und die Release-Ankündigung nehmen ihr Icon von dort.

#### Firmware
Die Firmware in `flexpad-firmware/` braucht `espflash` und die Xtensa-Rust-Toolchain in der Version, die die Workflows nutzen (`ESP_TOOLCHAIN_VERSION`; esp-hal 1.3 braucht 1.100.0.0 oder neuer):

```
cargo install espup espflash --locked
espup install --targets esp32s3 --toolchain-version 1.100.0.0
```

Danach ein neues Terminal öffnen (Linux und macOS: `. ~/export-esp.sh`) und bauen. Das Repo wählt die Toolchain nicht selbst aus; sie wird einmalig für den Ordner mit `rustup override set esp` gewählt (gespeichert bei rustup, nicht im Repo) oder per `cargo +esp …` aufgerufen:

```
cd flexpad-firmware
rustup override set esp
cargo build --release
cargo +stable test --lib --target <host-target>   # Protokoll-Tests auf dem Rechner, z. B. x86_64-pc-windows-msvc
```

Zum Flashen muss das Board im Download-Modus sein. Läuft bereits die FlexPad-Firmware, über den seriellen Port `REBOOT_BOOTLOADER` senden; sonst **BOOT** gedrückt halten, **RESET** drücken und **BOOT** loslassen. Dann auf den neuen Port flashen:

```
espflash flash --no-stub --before no-reset --after watchdog-reset --partition-table partitions.csv --port <port> target/xtensa-esp32s3-none-elf/release/flexpad-firmware
```

Nach dem Flashen **RESET** drücken (oder das Board kurz abziehen), damit die Firmware startet. `espflash` meldet beim letzten Schritt `FlashEnd` eventuell einen Fehler; die Firmware ist trotzdem geschrieben. Das Profil liegt in einer eigenen Partition `flexpad` (64 KB) und bleibt beim Flashen einer neuen Firmware erhalten.

#### Releases
App und Firmware haben eigene Versionen: `flexpad-desktop/Cargo.toml` mit [flexpad-desktop/CHANGELOG.md](flexpad-desktop/CHANGELOG.md) und `flexpad-firmware/Cargo.toml` mit [flexpad-firmware/CHANGELOG.md](flexpad-firmware/CHANGELOG.md). Ein Test und der Release-Workflow prüfen, dass jede Version zum neuesten Abschnitt ihres Changelogs passt. Landet eine neue Version auf `main`, veröffentlicht der Release-Workflow sie: die App als `v<Version>` (als neuestes Release markiert), die Firmware als `firmware-v<Version>`; der Changelog-Abschnitt wird zu den Release-Notizen. Die App enthält immer die aktuelle Firmware, eine neue Firmware-Version braucht also auch eine neue App-Version, sonst schlägt das Release fehl; eine neue App-Version allein braucht kein Firmware-Release. Änderungen ohne neue Version stehen unter `[Unreleased]`; ein Release schlägt fehl, solange dieser Abschnitt noch Einträge hat. Versionen `0.x` und Versionen mit Zusatz wie `1.1.0-beta.1` erscheinen als Vorabversion. Ob App und Firmware zusammenpassen, entscheidet die Protokollversion in `GET_DEVICE_INFO` (siehe [docs/protocol.md](docs/protocol.md)), nicht gleiche Versionsnummern.

Dependabot-Updates von Komponenten, die in der App oder der Firmware stecken, kommen nicht einzeln in die Changelogs, sondern gesammelt in den Abschnitt der nächsten Version von App bzw. Firmware, auf Englisch und Deutsch, z. B. `Fremdkomponenten aktualisiert: tokio 1.54.1.` [`dependency_updates.py`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/dependency_updates.py) mit `--manifest-path flexpad-desktop/Cargo.toml --changelog flexpad-desktop/CHANGELOG.md` listet sie für die App seit ihrem letzten Release auf und schlägt den Eintrag vor; für die Firmware mit `--manifest-path flexpad-firmware/Cargo.toml --changelog flexpad-firmware/CHANGELOG.md --tag-pattern firmware-v*`. Der Release-Workflow schlägt fehl, wenn eines davon im Abschnitt der neuen Version fehlt.

<!-- /web:skip -->

### Lizenz
[MIT](LICENSE)

Release-Pakete, Installer und Linux-Pakete enthalten `THIRD-PARTY-LICENSES.txt` mit den Lizenzen aller Fremdkomponenten, die in der App und ihrer eingebetteten Firmware stecken; jedes Firmware-Release hat eine eigene `FlexPad-firmware-<Version>-third-party-licenses.txt`. Die CI schlägt fehl, wenn eine Abhängigkeit eine Lizenz verwendet, die nicht auf der Liste erlaubter Lizenzen in [`third_party_licenses.py`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/third_party_licenses.py) steht.
