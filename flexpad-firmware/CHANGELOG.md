# Changelog: FlexPad firmware

All notable changes to the FlexPad firmware for the ESP32-S3, grouped by version in the style of [Keep a Changelog](https://keepachangelog.com/). The section of each version is used as its release notes (tag `firmware-v<version>`). Changes on `dev` that are not released yet are collected under [Unreleased] and move into the section of the next version. Up to 1.1.0, firmware and app were released together; those versions are described in the [changelog of the app](../flexpad-desktop/CHANGELOG.md).

Alle wichtigen Änderungen an der FlexPad-Firmware für den ESP32-S3, gegliedert nach Version im Stil von [Keep a Changelog](https://keepachangelog.com/de/). Der Abschnitt einer Version wird als ihre Release-Notizen verwendet (Tag `firmware-v<Version>`). Änderungen auf `dev`, die noch nicht veröffentlicht sind, stehen unter [Unreleased] und wandern mit der nächsten Version in deren Abschnitt. Bis 1.1.0 erschienen Firmware und App gemeinsam; diese Versionen beschreibt der [Changelog der App](../flexpad-desktop/CHANGELOG.md).

## [1.5.3] - 2026-12-13

### English

#### Changed
- Updated third-party components: esp-hal 1.3.0 with esp-rtos 0.5.0, esp-bootloader-esp-idf 0.7.0, esp-backtrace 0.21.0, esp-println 0.19.0, esp-rom-sys 0.1.6, xtensa-lx-rt 0.24.0, embassy-usb 0.7.0, embassy-sync 0.9.0 and embassy-time 0.5.2. The firmware is built with the Xtensa Rust toolchain 1.100.0.0 and reads and writes the stored configuration through esp-hal's flash driver instead of esp-storage, which was discontinued.

#### Security
- Updated *heapless* to 0.9.4, which fixes several memory-safety bugs in its data structures (RUSTSEC-2026-0574 to RUSTSEC-2026-0582). The firmware uses them indirectly through embassy-sync. The other libraries the firmware is built from are updated to their latest compatible versions as well.
- When a smaller configuration replaces a larger one, the rest of the older configuration, such as macro texts, no longer stays behind in the flash memory of the device. Saving erases these leftovers; if the configuration does not get smaller, saving keeps its short pause.

### Deutsch

#### Geändert
- Fremdkomponenten aktualisiert: esp-hal 1.3.0 mit esp-rtos 0.5.0, esp-bootloader-esp-idf 0.7.0, esp-backtrace 0.21.0, esp-println 0.19.0, esp-rom-sys 0.1.6, xtensa-lx-rt 0.24.0, embassy-usb 0.7.0, embassy-sync 0.9.0 und embassy-time 0.5.2. Die Firmware wird mit der Xtensa-Rust-Toolchain 1.100.0.0 gebaut und liest und schreibt die gespeicherte Konfiguration über den Flash-Treiber von esp-hal statt über das eingestellte esp-storage.

#### Sicherheit
- *heapless* auf 0.9.4 aktualisiert, das mehrere Speicherfehler in seinen Datenstrukturen behebt (RUSTSEC-2026-0574 bis RUSTSEC-2026-0582). Die Firmware nutzt sie indirekt über embassy-sync. Die übrigen Bibliotheken, aus denen die Firmware gebaut wird, sind ebenfalls auf dem neuesten passenden Stand.
- Ersetzt eine kleinere Konfiguration eine größere, bleibt der Rest der älteren Konfiguration, etwa Makrotexte, nicht mehr im Flash-Speicher des Geräts zurück. Das Speichern löscht diese Reste; wird die Konfiguration nicht kleiner, bleibt die Pause beim Speichern kurz.

## [1.5.2] - 2026-12-07

### English

#### Changed
- Saving a configuration pauses the keys and encoders for a shorter time, because only the part of the flash memory the configuration needs is erased.
- Internally, the firmware takes the commands, replies and limits of the serial protocol from the same shared source as the app, so the two sides cannot drift apart unnoticed; its behaviour stays the same.
- Updated third-party components: pin-project-lite 0.2.19 (the previous version was withdrawn by its authors).

#### Fixed
- A configuration that names the same function or pin role twice in one tile is rejected (`duplicate_function`, `duplicate_role`) instead of restarting the device when too many functions came together.
- Testing a macro with a very long key, media or action name or delay value returns a shortened error instead of a cut-off reply without line end, which made the test time out and broke the next command.
- If the device could not use its stored configuration (for example after installing an older firmware), the next configuration you save is kept after unplugging instead of an older stored one coming back.

#### Security
- The firmware release is built with fixed versions of the ESP build tools (espup, espflash), and only the installation of the ESP toolchain gets access to the GitHub token, not the build scripts of third-party components.

### Deutsch

#### Geändert
- Beim Speichern einer Konfiguration stehen Tasten und Drehregler kürzer still, weil nur der Teil des Flash-Speichers gelöscht wird, den die Konfiguration braucht.
- Intern bezieht die Firmware Befehle, Antworten und Grenzen des seriellen Protokolls aus derselben gemeinsamen Quelle wie die App, sodass beide Seiten nicht unbemerkt auseinanderlaufen können; ihr Verhalten bleibt gleich.
- Fremdkomponenten aktualisiert: pin-project-lite 0.2.19 (die bisherige Version wurde von ihren Autoren zurückgezogen).

#### Behoben
- Eine Konfiguration, die in einer Kachel dieselbe Funktion oder Pin-Rolle doppelt nennt, wird abgelehnt (`duplicate_function`, `duplicate_role`), statt das Gerät neu zu starten, wenn dadurch zu viele Funktionen zusammenkamen.
- Wird ein Makro mit einem sehr langen Tasten-, Medien- oder Aktionsnamen oder Verzögerungswert getestet, kommt eine gekürzte Fehlermeldung statt einer abgeschnittenen Antwort ohne Zeilenende, durch die der Test in eine Zeitüberschreitung lief und der nächste Befehl fehlschlug.
- Konnte das Gerät seine gespeicherte Konfiguration nicht verwenden (z. B. nach dem Aufspielen einer älteren Firmware), bleibt die nächste gespeicherte Konfiguration nach dem Abziehen erhalten, statt dass eine ältere gespeicherte zurückkommt.

#### Sicherheit
- Das Firmware-Release wird mit festen Versionen der ESP-Werkzeuge (espup, espflash) gebaut, und nur die Installation der ESP-Toolchain bekommt Zugriff auf den GitHub-Token, nicht die Build-Skripte von Fremdkomponenten.

## [1.5.1] - 2026-12-05

### English

#### Added
- The firmware image and its license file come with a build provenance attestation (`gh attestation verify <file> --repo TripleT3005/FlexPad`).

#### Changed
- The license file of the firmware no longer lists components that are only used while building.

### Deutsch

#### Neu
- Firmware-Image und Lizenzdatei haben einen Herkunftsnachweis (`gh attestation verify <Datei> --repo TripleT3005/FlexPad`).

#### Geändert
- Die Lizenzdatei der Firmware nennt keine Komponenten mehr, die nur beim Bauen verwendet werden.

## [1.5.0] - 2026-11-26

### English

#### Added
- Long press for buttons and the push button of an encoder (function `long_press`, time `long_press_ms`, 200–2000 ms, default 500). With a long-press macro, a short press runs on release and a long press as soon as the time is reached; without one, a button still runs its macro right when it is pressed.
- Repeat while held (`repeat`, `repeat_delay_ms` 100–2000 ms, default 500, `repeat_interval_ms` 20–1000 ms, default 100): the macro of a button runs again and again until it is released, e.g. for volume or arrow keys. Repeat only applies without a long-press macro.

### Deutsch

#### Neu
- Langes Drücken für Taster und den Drucktaster eines Encoders (Funktion `long_press`, Zeit `long_press_ms`, 200–2000 ms, Standard 500). Mit Makro für langes Drücken läuft das kurze Drücken beim Loslassen und das lange, sobald die Zeit erreicht ist; ohne löst ein Taster wie bisher sofort beim Drücken aus.
- Wiederholen beim Halten (`repeat`, `repeat_delay_ms` 100–2000 ms, Standard 500, `repeat_interval_ms` 20–1000 ms, Standard 100): Das Makro eines Tasters läuft immer wieder, bis er losgelassen wird, z. B. für Lautstärke oder Pfeiltasten. Wiederholen gilt nur ohne Makro für langes Drücken.

## [1.4.0] - 2026-11-25

### English

#### Added
- Toggle switches (kind `switch`): one macro when the switch is turned on and one when it is turned off, debounced like a button. At start, the firmware only takes note of the position and runs no macro.

### Deutsch

#### Neu
- Kippschalter (Art `switch`): ein Makro beim Einschalten und eines beim Ausschalten, entprellt wie ein Taster. Beim Start merkt sich die Firmware nur die Stellung und führt kein Makro aus.

## [1.3.0] - 2026-11-24

### English

#### Added
- Text actions can be typed for the keyboard layouts English (UK) (`en-GB`), German (Switzerland) (`de-CH`) and French (`fr`), next to English (US) (`us`) and German (`de`).

#### Changed
- The keyboard layouts are built from the files in the folder `layouts`; English (US) and German type exactly as before.

### Deutsch

#### Neu
- Textaktionen lassen sich für die Tastaturlayouts Englisch (UK) (`en-GB`), Deutsch (Schweiz) (`de-CH`) und Französisch (`fr`) tippen, neben Englisch (US) (`us`) und Deutsch (`de`).

#### Geändert
- Die Tastaturlayouts entstehen aus den Dateien im Ordner `layouts`; Englisch (US) und Deutsch tippen genau wie bisher.

## [1.2.1] - 2026-11-24

### English

#### Added
- Each firmware release includes a file with the licenses of all third-party components.

### Deutsch

#### Neu
- Jedes Firmware-Release enthält eine Datei mit den Lizenzen aller Fremdkomponenten.

## [1.2.0] - 2026-11-01

### English

#### Added
- `GET_DEVICE_INFO` also reports the protocol version (`DEVICE_INFO:FlexPad,<serial number>,<firmware version>,1`), so the app can tell whether it understands a device without comparing version numbers.

### Deutsch

#### Neu
- `GET_DEVICE_INFO` meldet zusätzlich die Protokollversion (`DEVICE_INFO:FlexPad,<Seriennummer>,<Firmware-Version>,1`), damit die App erkennt, ob sie ein Gerät versteht, ohne Versionsnummern zu vergleichen.
