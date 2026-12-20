# Mirror Key — plan

Mirror Key is a Windows 11 tray app in Rust. It mirrors the typing half of a
keyboard from left to right, so a left-handed player can keep the mouse in the
left hand and move with the right hand.

## 1. What the user gets

1. **Keyboard check.** The app asks for a few keys. From the answers it finds
   the form factor: 60%, 65%, 75%, TKL, 96/100%, and it learns which keys need
   the `Fn` key.
2. **Fn layer.** The app records `Fn` combos. Example: `Fn + Esc → 0` and
   `Fn + 8 → F8`. A key made by `Fn` is marked as a custom key and is never
   mirrored.
3. **WASD home.** The user presses the four keys that feel right for W, A, S
   and D. Example: `P L ; '`. The app shows the result before it turns on.
4. **Mirror on.** Those four keys now type W, A, S, D. All other typing keys
   are reversed left to right, row by row. Protected keys never change.

## 2. Exact mapping rule

Typing rows (physical US-QWERTY positions):

```
` 1 2 3 4 5 6 7 8 9 0 - =
Q W E R T Y U I O P [ ] \
A S D F G H J K L ; '
Z X C V B N M , . /
```

1. Swap the four WASD keys with the four keys the user picked, one by one:
   `P → W`, `L → A`, `; → S`, `' → D`, and the reverse.
2. Remove those eight keys from their rows. Remove protected typing keys too
   (for example `0` if the user types it with `Fn + Esc`).
3. In each row, pair the remaining keys from the two ends inward. Each pair
   swaps. Example with WASD on `P L ; '`:

```
Q ↔ \    E ↔ ]    R ↔ [    T ↔ O    Y ↔ I    U fixed
F ↔ K    G ↔ J    H fixed
Z ↔ /    X ↔ .    C ↔ ,    V ↔ M    B ↔ N
` ↔ =    1 ↔ -    2 ↔ 9    3 ↔ 8    4 ↔ 7    5 ↔ 6   (with 0 protected)
```

This is a full swap: each mapped key maps back to the other. With the default
`W A S D` position the same rule gives the classic left/right mirror.

**Never mapped:** Enter, Backspace, Tab, Caps Lock, Space, Esc, Shift, Ctrl,
Alt, AltGr, Windows, Menu, Fn, all F-keys, arrows, navigation keys, numpad,
media and vendor keys, and learned Fn outputs. These keep their normal job.

Shift stays held. `Shift + P` therefore sends `Shift + W` (run forward in a
game). Caps Lock, language layout and dead keys keep working because the app
moves physical scan codes, not letters.

## 3. Detection

- **Esc** → baseline.
- **F1 without Fn** → dedicated F-row. If absent, try `Fn + 1` → F1 → F-row on
  the Fn layer, and save the combo.
- **← without Fn** → dedicated arrows. If absent, try the user's `Fn` arrow
  combo and save it.
- **Numpad 0** → numpad present.
- **Print Screen** → separates TKL (80%) from 75% when there is no numpad.
- Result: `60%`, `65%`, `75%`, `TKL 80%`, or `96 / 100%`. The user can
  override the name if their board is unusual.

The app cannot see the `Fn` key itself on most keyboards. It sees the key that
Windows receives after the keyboard firmware handles `Fn`. That is enough to
protect those keys and to detect Fn-layer rows and arrows.

## 4. Windows input engine

- One thread installs `WH_KEYBOARD_LL` and runs a message loop.
- Every event is keyed by physical scan code + extended flag, never by letter.
- A mapped key-down is swallowed and a new scan-code input is sent with
  `SendInput`. A release sends the matching release. Repeated keys repeat.
- Injected events are ignored, so the hook never remaps its own output.
- Keys held while the mirror is paused still release cleanly.
- No mapping runs during setup, so every key press is visible to the wizard.
- A tray icon keeps the app alive after the window is closed. Its menu can
  open the window, pause or resume the mirror, and quit.
- Ctrl + Alt + M is a global shortcut that toggles between the left-handed
  mirror and normal right-handed typing. The hook checks it before the mirror,
  so its own M key is never remapped, and it works while the window is hidden.
- Config lives in `%APPDATA%\MirrorKey\config.json`.

Limit: Windows blocks a low-level hook from changing input for an
administrator window unless Mirror Key also runs as administrator.

## 5. Look

A printed workshop manual, not a generic dashboard: warm paper background,
ink-black type, safety-orange for movement keys and teal for mirrored keys.
Barlow for interface text, IBM Plex Sans Condensed for headlines, IBM Plex
Mono for labels. A left rail tracks the four setup steps. The main area shows
one task at a time with a live, colour-coded keyboard drawing. Sharp corners,
hairline rules, no purple gradients.

## 6. Build and checks

- Rust 2021, `eframe 0.38`, `windows 0.101`, `tray-icon 0.28`.
- Pure mapping and detection logic in `src/model.rs`, covered by unit tests.
- Windows hook and tray behind `cfg(windows)`, with stubs kept for other
  targets. The GUI dependencies are Windows-only because this is a Windows
  app.
- Checks: `cargo test --lib` for the logic on any OS and `cargo check --target
  x86_64-pc-windows-gnu` for the real Windows code. A release build for
  Windows is made with a MinGW-w64 linker.
