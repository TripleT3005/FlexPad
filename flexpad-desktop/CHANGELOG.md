# Changelog: FlexPad configurator

All notable changes to the FlexPad configurator (desktop app), grouped by version in the style of [Keep a Changelog](https://keepachangelog.com/). The section of each version is used as its release notes (tag `v<version>`). Changes on `dev` that are not released yet are collected under [Unreleased] and move into the section of the next version. Up to 1.1.0, app and firmware were released together, so those sections also list firmware changes; the firmware has its own [changelog](../flexpad-firmware/CHANGELOG.md) since then.

Alle wichtigen Änderungen am FlexPad-Konfigurator (Desktop-App), gegliedert nach Version im Stil von [Keep a Changelog](https://keepachangelog.com/de/). Der Abschnitt einer Version wird als ihre Release-Notizen verwendet (Tag `v<Version>`). Änderungen auf `dev`, die noch nicht veröffentlicht sind, stehen unter [Unreleased] und wandern mit der nächsten Version in deren Abschnitt. Bis 1.1.0 erschienen App und Firmware gemeinsam, diese Abschnitte nennen daher auch Änderungen an der Firmware; seitdem hat die Firmware ihren eigenen [Changelog](../flexpad-firmware/CHANGELOG.md).

## [Unreleased]

### English

#### Changed
- Updated third-party components: swash 0.2.11 with skrifa 0.50.0 for drawing text, ordered-float 5.5.1, ureq 3.6.1, uuid 1.30.0.
- On Linux, the configurator now reads the system's light or dark mode from the desktop portal itself, through zbus 6. This drops mundy and zbus 5 with zvariant, zvariant_derive and zbus_names, which no longer receive updates.

#### Security
- Linux: updated rustix to 1.1.7, which fixes three security advisories rated low.

### Deutsch

#### Geändert
- Fremdkomponenten aktualisiert: swash 0.2.11 mit skrifa 0.50.0 zum Zeichnen von Text, ordered-float 5.5.1, ureq 3.6.1, uuid 1.30.0.
- Unter Linux liest der Konfigurator den hellen oder dunklen Modus des Systems jetzt selbst über das Desktop-Portal, mit zbus 6. Dadurch entfallen mundy und zbus 5 mit zvariant, zvariant_derive und zbus_names, die keine Updates mehr bekommen.

#### Sicherheit
- Linux: rustix auf 1.1.7 aktualisiert; das behebt drei niedrig eingestufte Sicherheitsmeldungen.

## [1.8.3] - 2026-12-13

### English

#### Changed
- Includes firmware 1.5.3.

#### Fixed
- Saving a profile under a name that differs from another profile only in case (e.g. `desk` and `Desk`) now asks before overwriting it, as for any existing profile. Before, it replaced the other profile on Windows and macOS without asking.
- Presets and the default macros of new tiles press the letters of the keyboard layout chosen in the profile, e.g. "Select All" presses Ctrl+A instead of Ctrl+Q and "Close Tab" Ctrl+W instead of Ctrl+Z on a French layout.
- After a firmware update or a new scan, **Connect** uses the device as found by the latest scan, so the app no longer reports outdated firmware after a successful update.
- On Windows, the window opens where it was closed again when the monitors use different scaling, instead of elsewhere or off screen.

#### Security
- Updated *serde_json* to 1.0.157, which fixes a crash on specially crafted JSON (RUSTSEC-2026-0650), for example in an imported profile.
- The update check now offers the hybrid post-quantum key exchange X25519MLKEM768. With a server that supports it, a recorded connection is protected against being decrypted later with a quantum computer. For this, FlexPad now takes its TLS cryptography from *aws-lc-rs* instead of *ring*. The other libraries FlexPad is built from are updated as well.

### Deutsch

#### Geändert
- Enthält Firmware 1.5.3.

#### Behoben
- Wer ein Profil unter einem Namen speichert, der sich von einem anderen Profil nur in der Groß-/Kleinschreibung unterscheidet (z. B. `desk` und `Desk`), wird jetzt vor dem Überschreiben gefragt wie bei jedem vorhandenen Profil. Bisher wurde das andere Profil unter Windows und macOS ohne Rückfrage ersetzt.
- Vorlagen und die Standardmakros neuer Kacheln drücken die Buchstaben des im Profil gewählten Tastaturlayouts, z. B. drückt „Select All“ bei französischem Layout Strg+A statt Strg+Q und „Close Tab“ Strg+W statt Strg+Z.
- Nach einem Firmware-Update oder einem neuen Scan verbindet **Connect** das Gerät mit den Daten des letzten Scans; die App meldet nach einem erfolgreichen Update keine veraltete Firmware mehr.
- Unter Windows öffnet das Fenster bei Monitoren mit unterschiedlicher Skalierung wieder dort, wo es geschlossen wurde, statt an anderer Stelle oder außerhalb des Bildschirms.

#### Sicherheit
- *serde_json* auf 1.0.157 aktualisiert, das einen Absturz bei präpariertem JSON behebt (RUSTSEC-2026-0650), etwa in einem importierten Profil.
- Die Update-Prüfung bietet jetzt den hybriden Post-Quanten-Schlüsselaustausch X25519MLKEM768 an. Mit einem Server, der ihn unterstützt, ist eine mitgeschnittene Verbindung davor geschützt, später mit einem Quantencomputer entschlüsselt zu werden. Dafür nimmt FlexPad die Kryptografie für TLS jetzt aus *aws-lc-rs* statt aus *ring*. Die übrigen Bibliotheken, aus denen FlexPad gebaut wird, sind ebenfalls aktualisiert.

## [1.8.2] - 2026-12-07

### English

#### Changed
- The workspace redraws with less effort: the dot grid is only drawn again when the window size or theme changes, and the tiles are no longer copied for every redraw while dragging or highlighting.
- On Windows, `flexpad.exe` no longer needs the Visual C++ Redistributable, because the C runtime is now built in.
- A firmware update checks each written part of the flash against the firmware with an MD5 digest, like esptool, and reports an error if the content differs instead of restarting into a damaged firmware.
- Several internal robustness improvements: app and firmware take the commands, replies and limits of the serial protocol from one shared source, so the two sides cannot drift apart unnoticed, and the build takes the version of the included firmware only from the package section of the firmware manifest.
- Includes firmware 1.5.2.
- Updated third-party components: pin-project-lite 0.2.19 (the previous version was withdrawn by its authors).

#### Fixed
- Renaming a profile no longer loses it when saving under the new name fails; the old file is only removed after the new one has been saved.
- Copying a profile twice no longer overwrites the first copy.
- Loading the configuration from the device no longer overwrites a local profile of the same name that has different content; it is saved under a free name such as `Desk_2`.
- Profiles, settings and the window position are written to a temporary file first, so a crash or power loss while saving no longer leaves a truncated file.
- Profiles in the profile folder that were saved with a byte order mark (e.g. by an editor) can be opened again, like imported files.
- A delay can only be added to a macro for whole numbers from 0 to 60000 ms; until now a typo silently became 50 ms and longer delays were rejected by the device together with the whole configuration.
- A profile that is too large for the device is rejected before sending with the reason `too_large` instead of a device error about a too long line.
- The profile list shows the names of the profiles instead of their file names (`Büro & Stream` instead of `Büro___Stream`) and is sorted alphabetically instead of in the order of the file system.
- New tiles are numbered (`tile_4`) instead of getting an ID from the clock, which could in rare cases repeat the ID of an existing tile so that selecting or moving one tile also affected the other.
- If “New Profile” cannot save the new profile (e.g. because the profile folder is read-only), an error is shown and the name of the current profile stays as it was; until now nothing was reported and the name field already showed the name of the unsaved copy.
- If the configuration loaded from the device cannot be saved as a profile, an error is shown and no profile stays selected; until now the error went unnoticed, and the next “Save” could remove the profile that was selected before.
- Changing the language, the advanced mode or the update check while the profile name is being edited no longer stores the unsaved name as the last profile, so the next start opens the last saved profile again instead of the first one in the list.
- On Linux and macOS, “Open profile folder” and the link to a new version no longer leave a finished helper process behind until FlexPad is closed.
- The result of a macro test no longer stays visible after switching, importing, copying or loading a profile from the device, after disconnecting or after deleting the tile; until now a tile with the same ID in the other profile showed it, even if a late answer from the device arrived only after the switch.

#### Security
- On Windows, `flexpad.exe` loads the system DLLs it links against only from the Windows system folder, so a DLL with the same name placed next to the program (e.g. in the downloads folder) is no longer loaded.
- On Windows, the graphics libraries that are loaded while the program runs (e.g. `vulkan-1.dll`, `dxcompiler.dll`) also come only from the Windows system folder, and “Open profile folder” and the link to a new version start the Explorer of the Windows folder instead of an `explorer.exe` placed next to the program.

### Deutsch

#### Geändert
- Die Arbeitsfläche wird sparsamer neu gezeichnet: Das Punktraster wird nur bei geänderter Fenstergröße oder anderem Farbschema neu erstellt, und die Kacheln werden beim Ziehen und Hervorheben nicht mehr bei jedem Neuzeichnen kopiert.
- Unter Windows braucht `flexpad.exe` das Visual C++ Redistributable nicht mehr, weil die C-Laufzeit jetzt eingebaut ist.
- Ein Firmware-Update prüft jeden geschriebenen Teil des Flash-Speichers wie esptool per MD5-Prüfsumme gegen die Firmware und meldet einen Fehler, wenn der Inhalt abweicht, statt in eine beschädigte Firmware neu zu starten.
- Mehrere interne Verbesserungen der Robustheit: App und Firmware beziehen Befehle, Antworten und Grenzen des seriellen Protokolls aus einer gemeinsamen Quelle, sodass beide Seiten nicht unbemerkt auseinanderlaufen können, und der Build liest die Version der enthaltenen Firmware nur noch aus dem Paketabschnitt des Firmware-Manifests.
- Enthält Firmware 1.5.2.
- Fremdkomponenten aktualisiert: pin-project-lite 0.2.19 (die bisherige Version wurde von ihren Autoren zurückgezogen).

#### Behoben
- Beim Umbenennen eines Profils geht es nicht mehr verloren, wenn das Speichern unter dem neuen Namen fehlschlägt; die alte Datei wird erst entfernt, wenn die neue gespeichert ist.
- Ein zweites Kopieren eines Profils überschreibt die erste Kopie nicht mehr.
- Das Laden der Konfiguration vom Gerät überschreibt kein lokales Profil gleichen Namens mit anderem Inhalt mehr; sie wird unter einem freien Namen wie `Desk_2` gespeichert.
- Profile, Einstellungen und die Fensterposition werden zuerst in eine temporäre Datei geschrieben, sodass ein Absturz oder Stromausfall beim Speichern keine abgeschnittene Datei mehr hinterlässt.
- Profile im Profilordner, die mit Byte-Order-Mark gespeichert wurden (z. B. von einem Editor), lassen sich wieder öffnen, wie importierte Dateien.
- Eine Pause lässt sich nur noch mit ganzen Zahlen von 0 bis 60000 ms zu einem Makro hinzufügen; bisher wurde ein Tippfehler still zu 50 ms und längere Pausen lehnte das Gerät samt der ganzen Konfiguration ab.
- Ein Profil, das zu groß für das Gerät ist, wird vor dem Senden mit dem Grund `too_large` abgelehnt statt mit einem Gerätefehler über eine zu lange Zeile.
- Die Profilliste zeigt die Namen der Profile statt ihrer Dateinamen (`Büro & Stream` statt `Büro___Stream`) und ist alphabetisch sortiert statt in der Reihenfolge des Dateisystems.
- Neue Kacheln werden durchnummeriert (`tile_4`), statt eine ID aus der Uhrzeit zu bekommen, die in seltenen Fällen die ID einer vorhandenen Kachel wiederholen konnte, sodass Auswählen oder Verschieben einer Kachel auch die andere betraf.
- Kann „Neues Profil“ das neue Profil nicht speichern (z. B. weil der Profilordner schreibgeschützt ist), erscheint eine Fehlermeldung und der Name des aktuellen Profils bleibt unverändert; bisher wurde nichts gemeldet und das Namensfeld zeigte schon den Namen der nicht gespeicherten Kopie.
- Lässt sich die vom Gerät geladene Konfiguration nicht als Profil speichern, erscheint eine Fehlermeldung und kein Profil bleibt ausgewählt; bisher blieb der Fehler unbemerkt, und das nächste „Speichern“ konnte das vorher ausgewählte Profil entfernen.
- Wird die Sprache, der erweiterte Modus oder die Update-Prüfung umgeschaltet, während der Profilname bearbeitet wird, merkt sich FlexPad nicht mehr den ungespeicherten Namen als letztes Profil; der nächste Start öffnet wieder das zuletzt gespeicherte Profil statt des ersten in der Liste.
- Unter Linux und macOS lassen „Profilordner öffnen“ und der Hinweis auf eine neue Version keinen beendeten Hilfsprozess mehr zurück, bis FlexPad geschlossen wird.
- Das Ergebnis eines Makrotests bleibt nach dem Wechseln, Importieren, Kopieren oder Laden eines Profils vom Gerät, nach dem Trennen und nach dem Löschen der Kachel nicht mehr stehen; bisher zeigte es eine Kachel mit derselben ID im anderen Profil an, auch wenn die Antwort des Geräts erst nach dem Wechsel kam.

#### Sicherheit
- Unter Windows lädt `flexpad.exe` die System-DLLs, gegen die es gelinkt ist, nur noch aus dem Windows-Systemordner; eine gleichnamige DLL neben dem Programm (z. B. im Download-Ordner) wird nicht mehr geladen.
- Unter Windows kommen auch die Grafikbibliotheken, die erst während der Laufzeit geladen werden (z. B. `vulkan-1.dll`, `dxcompiler.dll`), nur noch aus dem Windows-Systemordner, und „Profilordner öffnen“ und der Hinweis auf eine neue Version starten den Explorer aus dem Windows-Ordner statt einer `explorer.exe` neben dem Programm.

## [1.8.1] - 2026-12-05

### English

#### Added
- Every release file comes with a build provenance attestation; `gh attestation verify <file> --repo TripleT3005/FlexPad` checks that it was built by the release workflow.

#### Changed
- The Linux packages and the Linux archive run on systems with glibc 2.35 or newer, e.g. Ubuntu 22.04 and Debian 12.
- `THIRD-PARTY-LICENSES.txt` no longer lists components that are only used while building, such as procedural macros.
- Includes firmware 1.5.1.
- Updated third-party components: windows-sys 0.101.0.

#### Fixed
- A pre-release of the app (e.g. 1.9.0-beta.1) now shows the update notice for the final release of the same version.
- The `.rpm` marks the license texts as licenses, so they stay installed on systems that skip documentation.

### Deutsch

#### Neu
- Zu jeder Release-Datei gibt es einen Herkunftsnachweis; `gh attestation verify <Datei> --repo TripleT3005/FlexPad` prüft, dass sie vom Release-Workflow gebaut wurde.

#### Geändert
- Die Linux-Pakete und das Linux-Archiv laufen auf Systemen mit glibc 2.35 oder neuer, z. B. Ubuntu 22.04 und Debian 12.
- `THIRD-PARTY-LICENSES.txt` nennt keine Komponenten mehr, die nur beim Bauen verwendet werden, etwa prozedurale Makros.
- Enthält Firmware 1.5.1.
- Fremdkomponenten aktualisiert: windows-sys 0.101.0.

#### Behoben
- Eine Vorabversion der App (z. B. 1.9.0-beta.1) zeigt jetzt den Update-Hinweis für das fertige Release derselben Version.
- Das `.rpm` kennzeichnet die Lizenztexte als Lizenzen, sodass sie auch auf Systemen installiert bleiben, die keine Dokumentation installieren.

## [1.8.0] - 2026-11-26

### English

#### Added
- Buttons and the push button of the EC11 encoder have a second function **Long press**. Once it has a macro, a short press runs on release and a long press as soon as **Long press after (ms)** is reached (default 500 ms); without one, a button still runs its macro right when it is pressed.
- New parameter **Repeat while held** for buttons and the push button of the encoder: the macro runs again every **Repeat every (ms)** after **Repeat after (ms)** until the button is released, e.g. for volume or arrow keys. It is hidden while the long press has a macro.
- Both need firmware 1.5.0 or newer, which the app installs with **Update firmware**. Own component definitions can use `long_press` and the new parameters.

### Deutsch

#### Neu
- Taster und der Drucktaster des EC11-Encoders haben eine zweite Funktion **Long press** (Lang drücken). Sobald sie ein Makro hat, läuft das kurze Drücken beim Loslassen und das lange, sobald **Long press after (ms)** erreicht ist (Standard 500 ms); ohne löst ein Taster wie bisher sofort beim Drücken aus.
- Neuer Parameter **Repeat while held** (Beim Halten wiederholen) für Taster und den Drucktaster des Encoders: Das Makro läuft nach **Repeat after (ms)** alle **Repeat every (ms)** erneut, bis der Taster losgelassen wird, z. B. für Lautstärke oder Pfeiltasten. Er ist ausgeblendet, solange langes Drücken ein Makro hat.
- Beides braucht Firmware 1.5.0 oder neuer, die die App mit **Update firmware** installiert. Eigene Bauteil-Definitionen können `long_press` und die neuen Parameter nutzen.

## [1.7.1] - 2026-11-26

### English

#### Fixed
- Long messages in the status bar wrap onto a second line instead of squeezing the language list, "Check for updates" and the version number.
- The device list is as wide as the device names, so a name such as `FlexPad-14C19F46A1DC (COM3)` no longer breaks onto two lines.

### Deutsch

#### Behoben
- Lange Meldungen in der Statusleiste brechen in eine zweite Zeile um, statt die Sprachauswahl, „Check for updates“ und die Versionsnummer zusammenzudrücken.
- Die Geräteauswahl ist so breit wie die Gerätenamen, ein Name wie `FlexPad-14C19F46A1DC (COM3)` bricht also nicht mehr auf zwei Zeilen um.

## [1.7.0] - 2026-11-25

### English

#### Added
- New component **Toggle switch** in **Add Tile**: one macro for **Turn on** and one for **Turn off**, run once each time the switch is flipped. It needs firmware 1.4.0 or newer, which the app installs with **Update firmware**.
- The wiring test shows flipping a toggle switch in the status bar, e.g. "Switch on GPIO 5 turned off – Light".
- Own component definitions can use the new kind `switch`.

### Deutsch

#### Neu
- Neues Bauteil **Toggle switch** (Kippschalter) unter **Add Tile**: je ein Makro für **Turn on** (Einschalten) und **Turn off** (Ausschalten), das bei jedem Umlegen einmal läuft. Es braucht Firmware 1.4.0 oder neuer, die die App mit **Update firmware** installiert.
- Der Verdrahtungstest zeigt das Umlegen eines Kippschalters in der Statusleiste, z. B. „Switch on GPIO 5 turned off – Light“.
- Eigene Bauteil-Definitionen können die neue Art `switch` nutzen.

## [1.6.0] - 2026-11-25

### English

#### Added
- **Export...** saves the current profile as a JSON file wherever you choose, e.g. to pass it on or keep a backup.
- **Import...** adds a profile file to the profile list and opens it. Older formats are converted; if a profile with the same name exists, the imported one gets a new name such as `Desk_2` instead of replacing it.
- **Open profile folder** opens the profile folder in your file manager.

#### Changed
- The profile actions are now in one **Profile** menu at the end of the profile row: New Profile, Save Profile, Import, Export and Open profile folder.

### Deutsch

#### Neu
- **Export...** speichert das aktuelle Profil als JSON-Datei an einem frei wählbaren Ort, z. B. zum Weitergeben oder als Sicherung.
- **Import...** nimmt eine Profildatei in die Profilliste auf und öffnet sie. Ältere Formate werden umgewandelt; gibt es schon ein Profil mit demselben Namen, bekommt das importierte einen neuen Namen wie `Desk_2`, statt es zu ersetzen.
- **Open profile folder** öffnet den Profilordner im Dateimanager.

#### Geändert
- Die Profil-Aktionen liegen jetzt in einem Menü **Profile** am Ende der Profilzeile: Neues Profil, Profil speichern, Importieren, Exportieren und Profilordner öffnen.

## [1.5.0] - 2026-11-25

### English

#### Added
- Components are described in JSON files. Your own definitions in the folder `components` next to the settings appear in **Add Tile**, e.g. another encoder model with different defaults or an encoder without a push button; see `docs/components.md`.

### Deutsch

#### Neu
- Bauteile sind in JSON-Dateien beschrieben. Eigene Definitionen im Ordner `components` neben den Einstellungen erscheinen unter **Add Tile**, z. B. ein anderes Encoder-Modell mit anderen Standardwerten oder ein Encoder ohne Drucktaster; siehe `docs/components.md`.

## [1.4.0] - 2026-11-24

### English

#### Added
- New keyboard layouts for text actions: English (UK), German (Switzerland) and French, next to English (US) and German. The **Layout** list shows them by name, and the macro editor labels the keys accordingly.
- Each keyboard layout is a file in the folder `layouts`, so new layouts need no programming. [LAYOUTS.md](../LAYOUTS.md) describes the format and lists all layouts and whether they have been reviewed.

#### Changed
- Includes firmware 1.3.0, which is needed for the new layouts.

### Deutsch

#### Neu
- Neue Tastaturlayouts für Textaktionen: Englisch (UK), Deutsch (Schweiz) und Französisch, neben Englisch (US) und Deutsch. Die Liste **Layout** zeigt sie mit Namen, und der Makro-Editor beschriftet die Tasten passend.
- Jedes Tastaturlayout ist eine Datei im Ordner `layouts`, neue Layouts brauchen also kein Programmieren. [LAYOUTS.md](../LAYOUTS.md) beschreibt das Format und listet alle Layouts und ob sie geprüft sind.

#### Geändert
- Enthält Firmware 1.3.0, die für die neuen Layouts nötig ist.

## [1.3.0] - 2026-11-24

### English

#### Added
- The app is available in 51 languages, including German dialects and fun languages such as Pirate English. It follows the system language and falls back to English; the **Language** list in the status bar changes it.
- Translations can be extended or corrected without rebuilding: language files in the folder `lang` next to the settings add languages or replace single texts. [LANGUAGES.md](LANGUAGES.md) lists all languages and whether they have been reviewed.

#### Changed
- The rows at the top of the window wrap instead of squeezing buttons when texts are long or the window is narrow.

### Deutsch

#### Neu
- Die App gibt es in 51 Sprachen, darunter deutsche Dialekte und Spaßsprachen wie Piratenenglisch. Sie folgt der Systemsprache und fällt sonst auf Englisch zurück; die Liste **Sprache** in der Statusleiste stellt sie um.
- Übersetzungen lassen sich ohne Neubau ergänzen oder korrigieren: Sprachdateien im Ordner `lang` neben den Einstellungen fügen Sprachen hinzu oder ersetzen einzelne Texte. [LANGUAGES.md](LANGUAGES.md) listet alle Sprachen und ob sie geprüft sind.

#### Geändert
- Die Zeilen oben im Fenster brechen um, statt Schaltflächen zusammenzudrücken, wenn Texte lang sind oder das Fenster schmal ist.

## [1.2.3] - 2026-11-24

### English

#### Added
- Release packages, the setup and the Linux packages include the licenses of all third-party components in `THIRD-PARTY-LICENSES.txt`.

#### Changed
- Includes firmware 1.2.1.
- Updated third-party components: ureq 3.5.2.

### Deutsch

#### Neu
- Release-Pakete, Setup und Linux-Pakete enthalten die Lizenzen aller Fremdkomponenten in `THIRD-PARTY-LICENSES.txt`.

#### Geändert
- Enthält Firmware 1.2.1.
- Fremdkomponenten aktualisiert: ureq 3.5.2.

## [1.2.2] - 2026-11-01

### English

#### Fixed
- New app versions are announced on Discord even when no new firmware is released at the same time.

### Deutsch

#### Behoben
- Neue App-Versionen werden auch dann auf Discord angekündigt, wenn nicht gleichzeitig eine neue Firmware erscheint.

## [1.2.1] - 2026-11-01

### English

#### Changed
- App, setup and packages take their icon in every size from one logo file; it looks the same as before.

### Deutsch

#### Geändert
- App, Setup und Pakete beziehen ihr Icon in jeder Größe aus einer einzigen Logo-Datei; es sieht aus wie bisher.

## [1.2.0] - 2026-11-01

### English

#### Changed
- The configurator uses the green of the logo for buttons, selections and tiles; backgrounds stay neutral gray in light and dark mode. All colors are defined in one place (`flexpad-desktop/src/theme.rs`).
- The connection state in the status bar is a colored dot instead of an emoji, and the arrows of the function list no longer show as blue emoji on Windows.
- App and firmware have their own version numbers and release notes. The note about an outdated firmware compares the device with the firmware built into the app, and a device with a newer protocol than the app understands asks for an app update.

### Deutsch

#### Geändert
- Der Konfigurator nutzt das Grün des Logos für Knöpfe, Auswahl und Kacheln; Hintergründe bleiben im hellen und dunklen Modus neutral grau. Alle Farben sind an einer Stelle festgelegt (`flexpad-desktop/src/theme.rs`).
- Der Verbindungsstatus in der Statusleiste ist ein farbiger Punkt statt eines Emojis, und die Pfeile der Funktionsliste erscheinen unter Windows nicht mehr als blaue Emojis.
- App und Firmware haben eigene Versionsnummern und Release-Notizen. Der Hinweis auf eine veraltete Firmware vergleicht das Gerät mit der in die App eingebauten Firmware, und ein Gerät mit neuerem Protokoll, als die App versteht, bittet um ein Update der App.

## [1.1.0] - 2026-11-01

### English

#### Added
- The window remembers its position and size (also maximized) in `window.json` in the local app data of the computer, separate from the roaming settings. On first start it opens centered at its minimum size; if the saved position is no longer on any screen, e.g. after unplugging a second monitor, it falls back to that. On Windows the position is restored, on macOS and Linux only the size.

#### Changed
- **Scan** is only available while no device is connected, **Connect** only with a selected device, and **Load Config** and **Set Config** only while connected.
- The update check asks GitHub only for the latest release instead of a list of releases.

#### Fixed
- Drop-down lists no longer look broken for a moment when their content changes: the window is drawn with the graphics card again, with software drawing as fallback.
- "Advanced View" no longer touches the "Tile Inspector" title.

### Deutsch

#### Neu
- Das Fenster merkt sich Position und Größe (auch maximiert) in `window.json` in den lokalen App-Daten des Rechners, getrennt von den mitwandernden Einstellungen. Beim ersten Start öffnet es sich mittig in seiner Mindestgröße; liegt die gespeicherte Position auf keinem Bildschirm mehr, etwa nach dem Abstecken eines zweiten Monitors, fällt es darauf zurück. Unter Windows wird die Position wiederhergestellt, unter macOS und Linux nur die Größe.

#### Geändert
- **Scan** ist nur ohne verbundenes Gerät verfügbar, **Connect** nur mit ausgewähltem Gerät, **Load Config** und **Set Config** nur bei bestehender Verbindung.
- Die Update-Prüfung fragt bei GitHub nur noch das neueste Release ab statt einer Liste von Releases.

#### Behoben
- Auswahllisten sehen nicht mehr kurz kaputt aus, wenn sich ihr Inhalt ändert: Das Fenster wird wieder mit der Grafikkarte gezeichnet, Software-Zeichnen bleibt als Rückfall.
- „Advanced View“ klebt nicht mehr am Titel „Tile Inspector“.

## [1.0.0] - 2026-11-01

### English

#### Added
- The configurator checks GitHub for a newer release at start and every 24 hours and shows "Version x.y.z available" in the status bar with a link to the release page. Nothing is downloaded. The check can be switched off with "Check for updates" in the status bar; then no request is made.
- The configurator points out when the firmware of the connected device is older than the app.
- "Test" button next to each function in the Tile Inspector: runs the macro once on the connected device without saving and shows the answer, e.g. an unknown key, at the function.
- Wiring test: while connected, pressing a button or turning an encoder briefly highlights its tile on the canvas; pins without a tile are named in the status bar, e.g. "GPIO 12 pressed – not assigned".
- "Update firmware" next to the outdated-firmware note writes the firmware built into the app to the FlexPad, with a progress bar, and restarts it. The profile stored on the device is kept.
- A board in bootloader mode (e.g. a new board, or after holding BOOT) is found by "Scan" and can be set up with "Install firmware".

#### Changed
- Tidier window: device and profile each have one toolbar row at the top, notes about the firmware appear in a bar below them only when needed, and the connection state, messages, the update notice and "Check for updates" are in a status bar at the bottom. "Scan Devices" is now "Scan".
- The configurator draws its window in software instead of through the graphics card and uses about a third fewer third-party packages.
- The configurator reads from the device in the background all the time, so device events and command answers no longer get in each other's way; unplugging is noticed right away.

### Deutsch

#### Neu
- Der Konfigurator prüft beim Start und alle 24 Stunden bei GitHub, ob es ein neueres Release gibt, und zeigt in der Statusleiste „Version x.y.z available“ mit Link zur Release-Seite an. Es wird nichts heruntergeladen. Die Prüfung lässt sich mit „Check for updates“ in der Statusleiste abschalten; dann erfolgt keine Anfrage.
- Der Konfigurator weist darauf hin, wenn die Firmware des verbundenen Geräts älter ist als die App.
- Knopf „Test“ neben jeder Funktion im Tile Inspector: führt das Makro einmal auf dem verbundenen Gerät aus, ohne zu speichern, und zeigt die Antwort, z. B. eine unbekannte Taste, an der Funktion an.
- Verdrahtungstest: Solange die App verbunden ist, hebt ein Tastendruck oder eine Encoder-Drehung die Kachel kurz auf der Arbeitsfläche hervor; Pins ohne Kachel nennt die Statusleiste, z. B. „GPIO 12 pressed – not assigned“.
- „Update firmware“ neben dem Hinweis auf veraltete Firmware schreibt die in die App eingebaute Firmware mit Fortschrittsbalken auf den FlexPad und startet ihn neu. Das auf dem Gerät gespeicherte Profil bleibt erhalten.
- Ein Board im Bootloader-Modus (z. B. ein neues Board oder nach Halten von BOOT) findet „Scan“, und „Install firmware“ richtet es ein.

#### Geändert
- Aufgeräumteres Fenster: Gerät und Profil haben oben je eine Werkzeugzeile, Hinweise zur Firmware erscheinen nur bei Bedarf in einer Leiste darunter, und Verbindungsstatus, Meldungen, Update-Hinweis und „Check for updates“ stehen in einer Statusleiste unten. „Scan Devices“ heißt jetzt „Scan“.
- Der Konfigurator zeichnet sein Fenster per Software statt über die Grafikkarte und nutzt rund ein Drittel weniger Fremdpakete.
- Der Konfigurator liest im Hintergrund ständig vom Gerät, sodass sich Ereignisse und Antworten auf Befehle nicht mehr in die Quere kommen; das Abziehen des Geräts wird sofort bemerkt.

## [0.2.0] - 2026-10-31

### English

#### Added
- Text actions are typed by the device, for the keyboard layout chosen in the profile (English (US) or German), including umlauts, AltGr symbols such as `@` and `€` and accented letters via dead keys. Characters the layout cannot type are skipped.
- The configurator lists the characters of a text action that the keyboard layout of the profile cannot type, e.g. umlauts on a US layout.
- Keyboard layout in the profile (English (US) or German): keys in the configurator are shown with the labels printed on that layout, e.g. "Z" for the key next to "T" on a German keyboard.

#### Changed
- The window keeps responding while the app talks to the device. Scan Devices, Connect, Load Config and Set Config are disabled until the running access is finished, and the status line shows what is running.
- Keys are stored as physical key positions (`KeyA`, `ControlLeft`, `Semicolon`, …), the same names the firmware uses. Older profiles are converted automatically when loaded.
- Macros are stored in the profile as a list of actions instead of a comma-separated string. Older profiles are converted when loaded, and the firmware still runs profiles stored on the device before the update. **Advanced View** now shows the macro as JSON.
- Text in macros is stored exactly as typed; umlauts are no longer replaced by `ae`, `oe` etc.
- Settings and profiles are stored in the usual folder of each system (`%APPDATA%\FlexPad` on Windows, `~/Library/Application Support/FlexPad` on macOS, `~/.config/flexpad` and `~/.local/share/flexpad` on Linux) instead of a visible `FlexPad` folder in the home directory. Existing files are moved once on start.

#### Fixed
- Text actions no longer change with every edit of the macro (`y` and `z` swapped back and forth).
- Commas, backslashes and quotes in text actions no longer break the macro.
- Profiles whose name contains a space are selected again on start and after saving.

#### Security
- Profile file names only use letters, digits, `-` and `_`. A profile name with `/`, `\` or `..`, for example one read from a device, can no longer write outside the profiles folder; names that Windows does not allow are saved under an adjusted file name.

### Deutsch

#### Neu
- Textaktionen werden vom Gerät getippt, passend zum im Profil gewählten Tastaturlayout (English (US) oder German), einschließlich Umlauten, AltGr-Zeichen wie `@` und `€` und Buchstaben mit Akzent über Tottasten. Zeichen, die das Layout nicht tippen kann, werden übersprungen.
- Der Konfigurator listet die Zeichen einer Textaktion auf, die das Tastaturlayout des Profils nicht tippen kann, z. B. Umlaute bei US-Layout.
- Tastaturlayout im Profil (English (US) oder German): Tasten werden im Konfigurator mit den Beschriftungen dieses Layouts angezeigt, z. B. „Z“ für die Taste neben „T“ auf einer deutschen Tastatur.

#### Geändert
- Das Fenster reagiert weiter, während die App mit dem Gerät spricht. Scan Devices, Connect, Load Config und Set Config sind gesperrt, bis der laufende Zugriff fertig ist, und die Statuszeile zeigt, was gerade läuft.
- Tasten werden als physische Tastenpositionen gespeichert (`KeyA`, `ControlLeft`, `Semicolon`, …), mit denselben Namen wie in der Firmware. Ältere Profile werden beim Laden automatisch umgestellt.
- Makros werden im Profil als Liste von Aktionen statt als kommagetrennter String gespeichert. Ältere Profile werden beim Laden umgewandelt, und die Firmware führt Profile, die vor dem Update auf dem Gerät gespeichert wurden, weiterhin aus. **Advanced View** zeigt das Makro jetzt als JSON.
- Text in Makros wird genau so gespeichert, wie er eingegeben wurde; Umlaute werden nicht mehr durch `ae`, `oe` usw. ersetzt.
- Einstellungen und Profile liegen im üblichen Ordner des jeweiligen Systems (`%APPDATA%\FlexPad` unter Windows, `~/Library/Application Support/FlexPad` unter macOS, `~/.config/flexpad` und `~/.local/share/flexpad` unter Linux) statt in einem sichtbaren Ordner `FlexPad` im Benutzerverzeichnis. Vorhandene Dateien werden beim Start einmalig verschoben.

#### Behoben
- Textaktionen ändern sich nicht mehr bei jeder Bearbeitung des Makros (`y` und `z` wurden hin- und hergetauscht).
- Kommas, Backslashes und Anführungszeichen in Textaktionen zerstören das Makro nicht mehr.
- Profile mit Leerzeichen im Namen werden beim Start und nach dem Speichern wieder ausgewählt.

#### Sicherheit
- Dateinamen von Profilen bestehen nur aus Buchstaben, Ziffern, `-` und `_`. Ein Profilname mit `/`, `\` oder `..`, etwa von einem Gerät gelesen, kann nicht mehr außerhalb des Profilordners schreiben; Namen, die Windows nicht erlaubt, werden unter einem angepassten Dateinamen gespeichert.

## [0.1.0] - 2026-10-31

### English

#### Added
- First release of the FlexPad configurator for Windows, macOS and Linux and of the FlexPad firmware for the ESP32-S3.
- Place push buttons and EC11 rotary encoders on a canvas, choose their GPIO pins and assign macros to pressing, turning right and turning left.
- Macros from presets or step by step: press and release keys, delays and media keys (volume, mute, play, next, previous).
- Debounce time, steps per detent and turning direction adjustable per tile.
- Profiles are stored on your computer and on the device; **Load Config** shows the complete profile on any computer. Profiles of earlier development versions are converted when loaded.
- The device works without the app once configured, checks every configuration before saving it and keeps the previous one if saving is interrupted.
- The firmware is available as a single image to flash with `espflash`.

### Deutsch

#### Neu
- Erstes Release des FlexPad-Konfigurators für Windows, macOS und Linux und der FlexPad-Firmware für den ESP32-S3.
- Taster und EC11-Drehencoder auf einer Arbeitsfläche platzieren, ihre GPIO-Pins wählen und Makros für Drücken, Rechtsdrehen und Linksdrehen zuordnen.
- Makros aus Vorlagen oder Schritt für Schritt: Tasten drücken und loslassen, Pausen und Medientasten (Lautstärke, Stumm, Wiedergabe, Weiter, Zurück).
- Entprellzeit, Schritte pro Raste und Drehrichtung pro Kachel einstellbar.
- Profile werden auf dem Rechner und auf dem Gerät gespeichert; **Load Config** zeigt an jedem Rechner das vollständige Profil. Profile früherer Entwicklungsstände werden beim Laden übernommen.
- Einmal eingerichtet, arbeitet das Gerät ohne die App, prüft jede Konfiguration vor dem Speichern und behält die vorherige, wenn das Speichern unterbrochen wird.
- Die Firmware gibt es als einzelnes Image zum Flashen mit `espflash`.
