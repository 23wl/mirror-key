# Mirror Key

A left-handed keyboard mirror for Windows 11, written in Rust.

Mirror Key flips the typing half of your keyboard so your right hand can move
with W A S D while your left hand stays on the mouse. It checks what kind of
keyboard you have first, learns the keys that live behind the `Fn` key, and
then asks where W A S D feels comfortable.

The interface uses a printed-manual look: warm paper, ink, safety orange for the movement keys and teal for mirrored keys.

## What it does

- **Keyboard check** — press a few keys (Esc, F1, ←, Numpad 0, Print Screen)
  and the app names the form factor: 60%, 65%, 75%, TKL 80% or 96/100%.
  If F1 or the arrows are behind `Fn`, it records `Fn + 1 → F1` and
  `Fn + arrow → ←`.
- **Fn layer** — press `Fn + Esc` and `Fn + 8`, exactly as you do on your
  board. Whatever Windows receives (for example `0` and `F8`) is protected.
  You can teach extra combos too. `Fn` outputs never enter the mirror.
- **WASD home** — press the four keys that feel right for W, A, S, D, or pick
  a preset: `W A S D`, `P L ; '`, `I J K L`, arrows. You see the result
  before anything is switched on.
- **Mirror** — your four keys swap with W A S D one by one. The rest of each
  typing row reverses from the outside in.

Example with `P L ; '`:

```
P → W    L → A    ; → S    ' → D
W → P    A → L    S → ;    D → '
```

The remaining keys in each row reverse:

```
Q ↔ \    E ↔ ]    R ↔ [    T ↔ O    Y ↔ I    U fixed
F ↔ K    G ↔ J    H fixed
Z ↔ /    X ↔ .    C ↔ ,    V ↔ M    B ↔ N
` ↔ =    1 ↔ -    2 ↔ 9    3 ↔ 8    4 ↔ 7    5 ↔ 6    (and 0 stays 0 if it is an Fn key)
```

**Never mirrored:** Enter, Backspace, Tab, Caps Lock, Space, Esc, Shift, Ctrl,
Alt, AltGr, Windows, Menu, Fn, all F-keys, arrows, navigation keys, numpad,
media keys, vendor keys, and learned Fn outputs. Shift and Ctrl stay held, so
`Shift + P` sends `Shift + W` and keeps working for sprinting.

The mapping uses physical scan codes, not letters. That means it follows the
physical key positions on any Windows language layout, and it also works in
games that read raw keyboard input.

## Using the app

1. Start `mirror-key.exe`. On first launch the setup guide opens.
2. **Keyboard**: press the key each probe asks for, or choose “No key here”.
   Wrong keys are rejected and you can retry. The board name can be overridden
   with the chips on the right.
3. **Fn layer**: press `Fn + Esc` and `Fn + 8` (skip if not needed).
4. **WASD home**: press W, A, S, D keys one after another, or use a preset.
   For `P L ; '`, press `P`, `L`, `;`, `'` in that order.
5. **Review**: check the drawing, then press **Turn on mirror**.

Once it is on:

- Press **Ctrl + Alt + M** in any app to switch between the left-handed mirror
  and normal right-handed typing. It works when the window is hidden. Ctrl and
  Alt are never mirrored, and the shortcut is checked before the mirror, so the
  `M` key still toggles even when the mirror would remap it.
- The window can be closed; Mirror Key keeps running in the tray.
- **Right-click the tray icon** to open, pause/resume (also Ctrl+Alt+M) or quit.
- **Left-click the tray icon** to bring the window back.
- Use **Pause mirror** in the window, or **Ctrl + Alt + M** in any app, for an
  instant normal keyboard.
- Settings are saved in `%APPDATA%\MirrorKey\config.json`.

## Build from source

You need [Rust](https://rustup.rs) (stable) and a Windows linker: the MSVC
build tools from Visual Studio (Desktop development with C++), or a MinGW-w64
toolchain using the `x86_64-pc-windows-gnu` target.

```powershell
cargo build --release
.\target\release\mirror-key.exe
```

A ready build from this repository is at `dist\MirrorKey.exe` (Windows 64-bit,
GNU toolchain).

Run the mapping and detection tests on any OS:

```bash
cargo test --lib
```

Check the Windows-only code from a non-Windows machine:

```bash
cargo check --target x86_64-pc-windows-gnu
```

## Good to know

- Windows does not let a normal app change input in an administrator window.
  If a game or app runs as administrator, run Mirror Key as administrator too.
- The hook does not run on the secure desktop (UAC prompts, Ctrl+Alt+Del, the
  login screen). Those always see the normal keyboard.
- `Fn` itself is handled inside the keyboard firmware and never reaches
  Windows. Mirror Key can only protect the key that arrives after `Fn` is held.
- A few games with kernel-level anti-cheat block all low-level keyboard hooks.
- On first use, Windows Defender may ask about a new unrecognised app. The
  build is unsigned; sign it with your own certificate for wider sharing.
- Key labels in the drawing are US-QWERTY labels. The mirror itself works on
  physical positions, so AZERTY or QWERTZ boards mirror their own characters
  at those positions.

## Project layout

| File | Purpose |
| --- | --- |
| `src/main.rs` | Entry point, window options and icon |
| `src/model.rs` | Key tables, keyboard check, Fn combos, WASD validation, mirror map, tests |
| `src/hook.rs` | Windows `WH_KEYBOARD_LL` hook, scan-code `SendInput` injection, held-key tracking, Ctrl+Alt+M toggle |
| `src/app.rs` | Setup wizard, dashboard, settings, tray handling |
| `src/keyboard_view.rs` | Painted keyboard for every form factor and the live mirror |
| `src/theme.rs` | Palette, fonts, custom buttons, cards, keycaps |
| `src/tray.rs` | Tray icon and menu |
| `src/icon.rs` | Procedural app and tray icon |
| `assets/fonts/` | Barlow and IBM Plex fonts under the SIL Open Font License |
| `PLAN.md` | The original plan and mapping rule |

Fonts: Barlow (Jeremy Tribby) and IBM Plex (IBM), both SIL OFL 1.1; licence
texts are in `assets/fonts/`.
