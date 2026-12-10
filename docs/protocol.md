# FlexPad protocol and profile format

This document describes how the desktop app and the Rust firmware (`flexpad-firmware/`) talk to each other and what a profile looks like. It is the single reference for both sides; when the code and this document disagree, one of them has a bug.

## Serial connection

- USB CDC serial port of the FlexPad (USB ID `303A:1001`, product name `FlexPad`, serial number `FlexPad-<MAC>`). The baud rate setting is ignored.
- Text lines in UTF-8, each terminated with `\n`. A `\r` before it is ignored.
- Lines longer than 16 448 bytes are answered with `ERROR:line_too_long`.
- Every command gets exactly one response line. In addition, the device may send event lines (see [Events](#events)) at any time while the port is open.

## Commands

| Command | Response |
|---|---|
| `GET_DEVICE_INFO` | `DEVICE_INFO:FlexPad,<serial number>,<firmware version>,<protocol version>`; firmware before 1.2.0 sends no protocol version, which means protocol version 1 |
| `GET_CONFIG` | `CONFIG_DATA:<profile JSON>`, exactly as stored; `CONFIG_DATA:{}` if none is stored |
| `SET_CONFIG:<profile JSON>` | `CONFIG_SAVED`, or `CONFIG_ERROR:<reason>` (see [Errors](#errors)); on error the stored profile stays unchanged |
| `RUN_MACRO:<function JSON>` | Runs a [function object](#functions) once, e.g. `RUN_MACRO:{"actions":[{"media":"mute"}]}`; `MACRO_QUEUED`, or `MACRO_ERROR:<reason>`; text actions use the `keyboard_layout` of the stored profile |
| `REBOOT_BOOTLOADER` | `REBOOTING:bootloader`; the device then restarts in the ROM download mode (USB ID `303A:0009`) for flashing |
| anything else | `ERROR:unknown_command` |

The profile JSON must fit on one line (no line breaks inside) and may be up to 16 384 bytes.

The protocol version (currently `1`) increases when commands, responses, events, the profile format or function objects change so that an older app or firmware no longer understands them. App and firmware have their own version numbers; the app compares the protocol version, not the firmware version, to decide whether it can work with a device.

## Events

| Event | Meaning |
|---|---|
| `EVENT:PIN:<pin>:PRESSED` / `RELEASED` | A debounced change of a button or switch pin, including unassigned pins; for a switch, `PRESSED` means on and `RELEASED` off |
| `EVENT:ENCODER:<pin a>:RIGHT` / `LEFT` | One detent of the encoder whose pin A is `<pin a>` |

Events that occur while no serial connection is open are dropped.

## Functions

What a tile does when it is pressed or turned is a function object. So far it holds one macro, a list of actions:

```json
{ "actions": [ { "press": "ControlLeft" }, { "press": "KeyC" }, { "delay": 50 }, { "release": "KeyC" }, { "release": "ControlLeft" } ] }
```

Each action is an object with exactly one member:

| Action | Meaning |
|---|---|
| `{ "press": "<key>" }` | Press a key |
| `{ "release": "<key>" }` | Release a key |
| `{ "delay": <ms> }` | Wait 0–60 000 ms (a whole number) |
| `{ "media": "<name>" }` | Press and release a media key: `vol_up`, `vol_down`, `mute`, `next`, `prev`, `play`, `stop` (also `AudioVolumeUp`, `AudioVolumeDown`, `AudioVolumeMute`, `MediaTrackNext`, `MediaTrackPrevious`, `MediaPlayPause`, `MediaStop`) |
| `{ "text": "<text>" }` | Type text, as a normal JSON string (commas, quotes, `\n` and `\\` need no extra escaping); typed with the `keyboard_layout` of the profile, see [Text and keyboard layouts](#text-and-keyboard-layouts) |

An empty list (or a missing `actions`) means "nothing". Other members of a function object are ignored; they are reserved for functions that are not macros (#47).

Macros run one after another in the background (up to 8 waiting). After each macro, all keys are released. One macro may take up to 512 bytes on the device: about 170 key actions or 500 characters of text.

### Macro strings

Before function objects, a function was a string with comma-separated actions: `P:<key>`, `R:<key>`, `D:<ms>`, `MEDIA:<name>` and `TEXT:<text>`, e.g. `"P:ControlLeft,P:KeyC,D:50,R:KeyC,R:ControlLeft"`. The firmware still accepts such strings in profiles (also in format 1 and the Arduino format) so that a stored profile keeps working after a firmware update; in `TEXT:`, `\n` stands for a line break and a comma ends the text. The app converts them into function objects when a profile is loaded and only writes function objects.

### Text and keyboard layouts

USB keyboards send key positions, not characters; the computer's layout turns them into characters. For a text action, the firmware therefore looks up every character for the `keyboard_layout` of the profile and sends the key position with Shift or AltGr as needed.

The layouts are the files in [`layouts`](../layouts), one per code: `us` (English US), `en-GB` (English UK), `de` (German), `de-CH` (German, Switzerland) and `fr` (French). [LAYOUTS.md](../LAYOUTS.md) lists them and describes the format; each file names the characters its layout can type. All of them type the letters `a`–`z` and `A`–`Z`, digits, space, line break (Enter), tab and all printable ASCII symbols, plus the characters of their keyboard, e.g. `£` and `€` on `en-GB`, `ä ö ü ß` on `de` or `é è ç à ù` on `fr`. Vowels with accents (`â é ò …`) are typed as on the keyboard, with AltGr or a dead key.

Characters the layout cannot type are skipped. The app lists them below the text action.

### Key names

Key names describe the **physical key position** on a US keyboard and use the names of [`KeyboardEvent.code`](https://developer.mozilla.org/en-US/docs/Web/API/UI_Events/Keyboard_event_code_values), case-insensitive:

- Letters and digits: `KeyA`–`KeyZ`, `Digit0`–`Digit9` (short: `a`–`z`, `0`–`9`)
- Modifiers: `ControlLeft`, `ShiftLeft`, `AltLeft`, `MetaLeft`, `ControlRight`, `ShiftRight`, `AltRight`, `MetaRight`
- Function keys: `F1`–`F24`
- Others: `Enter`, `Escape`, `Backspace`, `Tab`, `Space`, `Minus`, `Equal`, `BracketLeft`, `BracketRight`, `Backslash`, `IntlHash`, `Semicolon`, `Quote`, `Backquote`, `Comma`, `Period`, `Slash`, `IntlBackslash`, `CapsLock`, `PrintScreen`, `ScrollLock`, `Pause`, `Insert`, `Home`, `PageUp`, `Delete`, `End`, `PageDown`, `ArrowRight`, `ArrowLeft`, `ArrowDown`, `ArrowUp`, `ContextMenu`
- Numpad: `NumLock`, `Numpad0`–`Numpad9`, `NumpadDivide`, `NumpadMultiply`, `NumpadSubtract`, `NumpadAdd`, `NumpadEnter`, `NumpadDecimal`

The computer's keyboard layout decides which character a position produces: on a German layout, `Semicolon` types `ö` and `KeyZ` types `y`.

The app writes these names and shows them with the labels of the chosen keyboard layout (e.g. `KeyY` as "Z" on a German layout). Older names from earlier versions, e.g. `lctrl`, `rshift`, `lwin`, `esc`, `left_brace`, `ael`, `oel`, `uel`, `sz`, `kp_0`, `kp_enter`, are converted by the app when a profile is loaded; the firmware still accepts them.

## Profile format 2

```json
{
  "format": 2,
  "profile_name": "Desk",
  "keyboard_layout": "de",
  "tiles": [
    {
      "id": "tile_1",
      "display_name": "Copy",
      "component": "button",
      "kind": "button",
      "pins": { "switch": 4 },
      "parameters": { "debounce_ms": 10 },
      "functions": {
        "press": { "actions": [ { "press": "ControlLeft" }, { "press": "KeyC" }, { "delay": 50 }, { "release": "KeyC" }, { "release": "ControlLeft" } ] }
      },
      "x": 50.0,
      "y": 50.0
    },
    {
      "id": "tile_2",
      "display_name": "Volume",
      "component": "ec11",
      "kind": "encoder",
      "pins": { "a": 15, "b": 16, "switch": 17 },
      "parameters": { "steps_per_detent": 4, "reverse": false, "debounce_ms": 10 },
      "functions": {
        "turn_right": { "actions": [ { "media": "vol_up" } ] },
        "turn_left": { "actions": [ { "media": "vol_down" } ] },
        "press": { "actions": [ { "media": "mute" } ] }
      },
      "x": 200.0,
      "y": 50.0
    }
  ]
}
```

The profile is written by the app, stored on the device unchanged and read back with `GET_CONFIG`, so any computer can show and edit the current configuration. The firmware only evaluates `format`, `tiles[].kind`, `pins`, `parameters` and `functions`; all other fields (`id`, `display_name`, `component`, `x`, `y`, …) belong to the app and are kept as they are.

- `pins`: role → GPIO number. A role without a pin is left out (or `null`, `""`).
- `functions`: function → [function object](#functions). A missing function or an empty `actions` list means "nothing".
- `parameters`: missing values use the defaults below; unknown parameters are ignored.
- `component` names the component the tile was created from (`button`, `ec11`, `toggle-switch` or the id of an own [component definition](components.md)). The app uses it for the display; the firmware ignores it.
- `keyboard_layout` (one of the codes in [Text and keyboard layouts](#text-and-keyboard-layouts), e.g. `us`, `en-GB`, `de`, `de-CH` or `fr`, case-insensitive; default `us`) is the layout of the computer the pad is used with. The app uses it to label the keys; the firmware uses it to turn the characters of text actions into key presses (see [Text and keyboard layouts](#text-and-keyboard-layouts)). Other values are rejected.

### Kinds

| Kind | Pin roles | Functions | Parameters (default) |
|---|---|---|---|
| `button` | `switch` | `press`, `long_press` | `debounce_ms` 0–200 (10); `long_press_ms` 200–2000 (500); `repeat` (false); `repeat_delay_ms` 100–2000 (500); `repeat_interval_ms` 20–1000 (100) |
| `encoder` | `a`, `b`, `switch` (optional) | `turn_right`, `turn_left`, `press`, `long_press` | `steps_per_detent` 1, 2 or 4 (4); `reverse` (false); for the switch: `debounce_ms` (10), `long_press_ms`, `repeat`, `repeat_delay_ms`, `repeat_interval_ms` as for `button` |
| `switch` | `switch` | `on`, `off` | `debounce_ms` 0–200 (10) |

- Buttons are wired between the pin and GND; internal pull-ups are used.
- Without a `long_press` macro, `press` runs as soon as a button (or the push button of an encoder) is pressed.
- With a `long_press` macro, the firmware waits: if the button is released before `long_press_ms`, `press` runs on release; if it is held for `long_press_ms`, `long_press` runs right then, while it is still held, and releasing it runs nothing more.
- With `repeat` set and no `long_press` macro, `press` runs on press and then again every `repeat_interval_ms` once the button has been held for `repeat_delay_ms`, until it is released. A repeat is skipped while macros are still waiting, so a slow macro does not pile up and keep running after release. With a `long_press` macro, `repeat` is ignored.
- `long_press`, `long_press_ms` and the `repeat` parameters need firmware 1.5.0 or newer. Older firmware answers `unknown_function` for a `long_press` macro and ignores the parameters.
- A `switch` (toggle switch) is wired like a button: closed (pin at GND) is on, open is off. `on` runs once when it is switched on, `off` once when it is switched off, both debounced like a button. At start and after a new profile, the firmware only takes note of the current position and runs no macro. The kind needs firmware 1.4.0 or newer; older firmware answers `unknown_kind`.
- An encoder needs both `a` and `b` for turning. `steps_per_detent` is 4 for encoders that go through a full A/B cycle per detent (like the common EC11), 2 or 1 for others. `reverse` swaps the directions.

### Usable pins

1, 2, 4–18, 21, 38–42, 47, 48. Each pin may be used once across all tiles.

### Format 1

Profiles without `format` (from app versions before 0.1.0) are still accepted: each entry of `functions` is an object `{ "pin": "<pin>", "macro_str": "<macro>" }` and is treated as a button with default debounce. The format of the former Arduino firmware `{ "pins": { "<pin>": "<macro>" } }` is accepted as well. Both are only meant for the transition.

## Errors

`CONFIG_ERROR:<reason>`:

| Reason | Meaning |
|---|---|
| `too_large` | Profile larger than 16 384 bytes |
| `invalid_json:<position>` | Not valid JSON, e.g. a truncated transfer; byte position of the problem |
| `invalid_structure:<part>` | A part has the wrong type (`root`, `tiles`, `tile`, `pins`, `functions`, `function`, `parameters`) |
| `unsupported_format` | `format` is not 1 or 2 |
| `unknown_layout` | `keyboard_layout` is not one of the layout codes (see [Text and keyboard layouts](#text-and-keyboard-layouts)) |
| `unknown_kind` / `unknown_role` / `unknown_function` | Not listed in [Kinds](#kinds) |
| `duplicate_role` / `duplicate_function` | A tile names the same pin role or function more than once |
| `invalid_parameter:<name>` | Parameter outside its range |
| `invalid_pin` | Pin is not a number |
| `unusable_pin:<pin>` | Pin is not in the list of usable pins |
| `duplicate_pin:<pin>` | Pin used more than once |
| `invalid_macro:<pin>` | A function object or macro string is malformed or contains an unknown action, key or media name |
| `macro_too_large:<pin>` | A single macro takes more than 512 bytes on the device |
| `macros_too_large` | All macros together exceed 8 KB |
| `storage` | Writing to flash failed, e.g. because the flash is smaller than 8 MB and the profile partition lies beyond its end |

`MACRO_ERROR:<reason>`: `invalid_json:<position>`, `invalid_structure:<part>` (`function`, `actions`, `action`), `unknown_action:<name>`, `unknown_key:<name>`, `unknown_media:<name>`, `invalid_delay:<value>`, `invalid_text`, `too_large` (more than 512 bytes), `busy` (queue full).

## Storage

The profile is stored in the flash partition `flexpad` (64 KB, see `flexpad-firmware/partitions.csv`) in two slots of 32 KB. Each save writes the other slot with a sequence number and a CRC32 and writes the header last; on start, the newest valid slot is used. An interrupted save therefore keeps the previous profile.
