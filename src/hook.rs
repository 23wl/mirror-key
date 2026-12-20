//! Global low-level keyboard hook and scan-code injection.
//!
//! On Windows this installs `WH_KEYBOARD_LL` on a dedicated thread. On other
//! systems it compiles to a quiet stub so the logic and UI can still be built
//! and tested.

use crate::model::{KeyId, RawKey};
use std::collections::BTreeMap;

pub const SUPPORTED: bool = cfg!(windows);

#[cfg(windows)]
mod imp {
    use super::*;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::{Mutex, OnceLock};

    use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
        KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, VIRTUAL_KEY,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
        UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED, MSG,
        WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    static ENGINE: OnceLock<Mutex<Engine>> = OnceLock::new();
    static CAPTURE_TX: OnceLock<Mutex<Sender<RawKey>>> = OnceLock::new();
    static CAPTURE_RX: OnceLock<Mutex<Receiver<RawKey>>> = OnceLock::new();
    static CAPTURE_ON: AtomicBool = AtomicBool::new(false);
    static STARTED: AtomicBool = AtomicBool::new(false);
    static TOGGLE_COUNT: AtomicUsize = AtomicUsize::new(0);

    /// Marker put on every event we inject. Injected events are also ignored
    /// by the hook itself, so our own output never re-enters the mirror.
    const INJECT_MARK: usize = 0x4D49_5252; // "MIRR"

    /// The shortcut key. Ctrl + Alt + M switches between left-handed mirror
    /// and normal right-handed typing. It is checked before the mirror, so the
    /// M key still toggles when the mirror would otherwise remap it.
    const HOTKEY_M: KeyId = KeyId::plain(0x32);

    #[derive(Default)]
    struct Engine {
        active: bool,
        map: BTreeMap<KeyId, KeyId>,
        /// Physical keys currently held that we changed, and what we sent.
        /// `None` means the key was passed through unchanged.
        held: HashMap<KeyId, Option<KeyId>>,
        // Physical modifier state, used only for the toggle shortcut.
        ctrl_left: bool,
        ctrl_right: bool,
        alt_left: bool,
        hotkey_held: bool,
    }

    struct Injection {
        target: KeyId,
        down: bool,
    }

    #[derive(Default)]
    struct Outcome {
        /// Do not pass the physical event on to Windows.
        swallow: bool,
        injection: Option<Injection>,
        /// One press of the toggle shortcut.
        toggle: bool,
    }

    impl Engine {
        fn on_key(&mut self, key: KeyId, down: bool) -> Outcome {
            // Track physical modifiers. Modifier keys are never mirrored, so
            // this stays correct in both states.
            match (key.scan, key.ext) {
                (0x1D, false) => self.ctrl_left = down,
                (0x1D, true) => self.ctrl_right = down,
                (0x38, false) => self.alt_left = down,
                _ => {}
            }

            // Ctrl + Alt + M (left Alt only, so AltGr is not caught).
            if key == HOTKEY_M {
                if down {
                    if (self.ctrl_left || self.ctrl_right) && self.alt_left {
                        let mut out = Outcome {
                            swallow: true,
                            ..Outcome::default()
                        };
                        if !self.hotkey_held {
                            self.hotkey_held = true;
                            out.toggle = true;
                            // If the mirror was already holding M (the user held
                            // M, then added Ctrl and Alt), let go of its target.
                            if let Some(Some(target)) = self.held.remove(&HOTKEY_M) {
                                out.injection = Some(Injection {
                                    target,
                                    down: false,
                                });
                            }
                        }
                        return out;
                    }
                } else if self.hotkey_held {
                    // Swallow the release even if Ctrl or Alt was let go first.
                    self.hotkey_held = false;
                    return Outcome {
                        swallow: true,
                        ..Outcome::default()
                    };
                }
            }

            if down {
                if self.active {
                    if let Some(target) = self.map.get(&key).copied() {
                        // Auto-repeat keeps sending the same target.
                        self.held.insert(key, Some(target));
                        return Outcome {
                            swallow: true,
                            injection: Some(Injection { target, down: true }),
                            toggle: false,
                        };
                    }
                }
                Outcome::default()
            } else {
                // Release what we pressed, even if the mirror was paused
                // while the key was held down.
                match self.held.remove(&key) {
                    Some(Some(target)) => Outcome {
                        swallow: true,
                        injection: Some(Injection {
                            target,
                            down: false,
                        }),
                        toggle: false,
                    },
                    _ => Outcome::default(),
                }
            }
        }
    }

    /// Install the hook thread once. Returns an error string if Windows
    /// refuses the hook.
    pub fn start() -> Result<(), String> {
        if STARTED.load(Ordering::SeqCst) {
            return Ok(());
        }
        STARTED.store(true, Ordering::SeqCst);

        let _ = ENGINE.set(Mutex::new(Engine::default()));
        let (tx, rx) = mpsc::channel::<RawKey>();
        let _ = CAPTURE_TX.set(Mutex::new(tx));
        let _ = CAPTURE_RX.set(Mutex::new(rx));

        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
        let spawn = std::thread::Builder::new()
            .name("mirror-key-hook".into())
            .spawn(move || unsafe {
                let hmod = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
                let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), hmod, 0) {
                    Ok(hook) => hook,
                    Err(err) => {
                        let _ = ready_tx.send(Err(format!("Windows refused the keyboard hook: {err}")));
                        return;
                    }
                };
                let _ = ready_tx.send(Ok(()));

                let mut msg = MSG::default();
                // 0 = WM_QUIT, -1 = error. Pump until the thread is told to stop.
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                    let _ = TranslateMessage(&msg);
                    let _ = DispatchMessageW(&msg);
                }
                let _ = UnhookWindowsHookEx(hook);
            });

        if let Err(err) = spawn {
            STARTED.store(false, Ordering::SeqCst);
            return Err(format!("Could not start the hook thread: {err}"));
        }

        match ready_rx.recv_timeout(std::time::Duration::from_secs(5)) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(err)) => {
                STARTED.store(false, Ordering::SeqCst);
                Err(err)
            }
            Err(_) => {
                STARTED.store(false, Ordering::SeqCst);
                Err("The keyboard hook did not start in time.".into())
            }
        }
    }

    pub fn update_engine(map: &BTreeMap<KeyId, KeyId>, active: bool) {
        if let Some(engine) = ENGINE.get() {
            if let Ok(mut engine) = engine.lock() {
                engine.active = active;
                engine.map = map.clone();
            }
        }
    }

    pub fn set_capture(on: bool) {
        CAPTURE_ON.store(on, Ordering::SeqCst);
    }

    pub fn drain_capture() -> Vec<RawKey> {
        let mut out = Vec::new();
        if let Some(rx) = CAPTURE_RX.get() {
            if let Ok(rx) = rx.lock() {
                while let Ok(event) = rx.try_recv() {
                    out.push(event);
                }
            }
        }
        out
    }

    /// Number of shortcut presses since the last call.
    pub fn take_toggles() -> u32 {
        TOGGLE_COUNT.swap(0, Ordering::SeqCst) as u32
    }

    fn inject_scan(target: KeyId, down: bool) {
        let mut flags = KEYEVENTF_SCANCODE;
        if target.ext {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if !down {
            flags |= KEYEVENTF_KEYUP;
        }
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: target.scan,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: INJECT_MARK,
                },
            },
        };
        unsafe {
            SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
        }
    }

    unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code != HC_ACTION as i32 {
            return unsafe { CallNextHookEx(None, code, wparam, lparam) };
        }

        // SAFETY: Windows guarantees lparam points to KBDLLHOOKSTRUCT when
        // code == HC_ACTION for a WH_KEYBOARD_LL hook.
        let data = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };

        // Never remap synthetic input (ours or anyone else's). Pass it on.
        if data.flags.contains(LLKHF_INJECTED) {
            return unsafe { CallNextHookEx(None, code, wparam, lparam) };
        }

        let msg = wparam.0 as u32;
        let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
        if !down && !up {
            return unsafe { CallNextHookEx(None, code, wparam, lparam) };
        }

        let key = KeyId {
            scan: (data.scanCode & 0x00FF) as u16,
            ext: data.flags.contains(LLKHF_EXTENDED),
        };

        // Decide under the lock, inject after dropping it. Injecting can call
        // the hook again for our own synthetic event; that call must not wait
        // for a lock this thread still holds.
        let outcome = if let Some(engine) = ENGINE.get() {
            match engine.lock() {
                Ok(mut engine) => engine.on_key(key, down),
                Err(_) => Outcome::default(),
            }
        } else {
            Outcome::default()
        };

        // The wizard listens to raw events while the mirror is off. Shortcut
        // presses are not offered to the wizard.
        if !outcome.swallow && CAPTURE_ON.load(Ordering::Relaxed) {
            if let Some(tx) = CAPTURE_TX.get() {
                if let Ok(tx) = tx.lock() {
                    let _ = tx.send(RawKey::new(key, data.vkCode, down));
                }
            }
        }

        if outcome.toggle {
            TOGGLE_COUNT.fetch_add(1, Ordering::SeqCst);
        }

        if let Some(injection) = outcome.injection {
            inject_scan(injection.target, injection.down);
        }

        if outcome.swallow {
            // Swallow the physical event. For mirrored keys the target event
            // replaces it; for the shortcut nothing is sent.
            return LRESULT(1);
        }

        unsafe { CallNextHookEx(None, code, wparam, lparam) }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Mutex, OnceLock};

    static CAPTURE_ON: AtomicBool = AtomicBool::new(false);
    static STARTED: AtomicBool = AtomicBool::new(false);
    static CAPTURE_RX: OnceLock<Mutex<Vec<RawKey>>> = OnceLock::new();

    pub fn start() -> Result<(), String> {
        let _ = CAPTURE_RX.set(Mutex::new(Vec::new()));
        STARTED.store(true, Ordering::SeqCst);
        Ok(())
    }

    pub fn update_engine(_map: &BTreeMap<KeyId, KeyId>, _active: bool) {}

    pub fn set_capture(on: bool) {
        CAPTURE_ON.store(on, Ordering::SeqCst);
    }

    pub fn drain_capture() -> Vec<RawKey> {
        let mut out = Vec::new();
        if let Some(rx) = CAPTURE_RX.get() {
            if let Ok(mut rx) = rx.lock() {
                out.append(&mut rx);
            }
        }
        out
    }

    pub fn take_toggles() -> u32 {
        0
    }
}

pub use imp::{drain_capture, set_capture, start, take_toggles, update_engine};
