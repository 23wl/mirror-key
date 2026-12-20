//! The window, setup wizard and live dashboard.

use crate::hook;
use crate::keyboard_view::{legend, show_keyboard};
use crate::model::*;
use crate::theme::*;
use crate::tray::{self, Tray, TrayAction};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Label, Layout, Margin, Pos2,
    RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2, ViewportCommand,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const RAIL_W: f32 = 252.0;

// ---------------------------------------------------------------------------
// Saved settings
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct Config {
    version: u32,
    setup_complete: bool,
    mirror_active: bool,
    profile: KeyboardProfile,
    fn_keys: Vec<FnCombo>,
    wasd: [KeyId; 4],
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            setup_complete: false,
            mirror_active: false,
            profile: KeyboardProfile::default(),
            fn_keys: Vec::new(),
            wasd: WASD,
        }
    }
}

fn config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("MirrorKey").join("config.json")
}

fn load_config() -> Option<Config> {
    let text = std::fs::read_to_string(config_path()).ok()?;
    serde_json::from_str(&text).ok()
}

fn save_config(config: &Config) -> Result<(), String> {
    let path = config_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// App state
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Setup,
    Dashboard,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Welcome,
    Layout,
    Fn,
    Wasd,
    Review,
}

impl Step {
    fn number(self) -> usize {
        match self {
            Self::Welcome => 0,
            Self::Layout => 1,
            Self::Fn => 2,
            Self::Wasd => 3,
            Self::Review => 4,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FnStage {
    Esc,
    Eight,
    Extra,
    Done,
}

struct Notice {
    text: String,
    color: Color32,
    until: Instant,
}

pub struct MirrorApp {
    config: Config,
    screen: Screen,
    step: Step,
    // Keyboard check
    layout_stage: LayoutStage,
    layout_error: Option<String>,
    // Fn layer
    fn_stage: FnStage,
    // WASD home
    wasd_tmp: [Option<KeyId>; 4],
    wasd_slot: usize,
    wasd_error: Option<String>,
    // Input capture
    capture_held: Option<KeyId>,
    notice: Option<Notice>,
    tray: Option<Tray>,
    quitting: bool,
    hook_error: Option<String>,
}

impl MirrorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install(&cc.egui_ctx);
        let mut config = load_config().unwrap_or_default();
        if validate_wasd_choice(config.wasd, &config.fn_keys).is_err() {
            config.wasd = WASD;
            config.mirror_active = false;
        }
        let screen = if config.setup_complete {
            Screen::Dashboard
        } else {
            Screen::Setup
        };
        let tray = tray::create();
        let hook_error = hook::start().err();
        let wasd_tmp = [
            Some(config.wasd[0]),
            Some(config.wasd[1]),
            Some(config.wasd[2]),
            Some(config.wasd[3]),
        ];
        let app = Self {
            config,
            screen,
            step: Step::Welcome,
            layout_stage: if screen == Screen::Dashboard {
                LayoutStage::Done
            } else {
                LayoutStage::Esc
            },
            layout_error: None,
            fn_stage: FnStage::Done,
            wasd_tmp,
            wasd_slot: 4,
            wasd_error: None,
            capture_held: None,
            notice: None,
            tray,
            quitting: false,
            hook_error,
        };
        app.apply_engine();
        app.update_tray_tooltip();
        app
    }

    fn current_mirror(&self) -> Mirror {
        build_mirror(
            self.config.wasd,
            &self.config.fn_keys,
            &self.config.profile,
        )
    }

    fn apply_engine(&self) {
        let mirror = self.current_mirror();
        let active = self.screen == Screen::Dashboard && self.config.mirror_active;
        hook::update_engine(&mirror.map, active);
    }

    fn update_tray_tooltip(&self) {
        if let Some(tray) = &self.tray {
            let text = if self.screen == Screen::Setup {
                "Mirror Key — setup"
            } else if self.config.mirror_active {
                "Mirror Key — mirror on · Ctrl+Alt+M to pause"
            } else {
                "Mirror Key — paused · Ctrl+Alt+M to start"
            };
            tray.set_tooltip(text);
        }
    }

    fn set_notice(&mut self, text: impl Into<String>, color: Color32, ms: u64) {
        self.notice = Some(Notice {
            text: text.into(),
            color,
            until: Instant::now() + Duration::from_millis(ms),
        });
    }

    fn notice_view(&self) -> Option<(&str, Color32)> {
        self.notice.as_ref().and_then(|n| {
            if Instant::now() < n.until {
                Some((n.text.as_str(), n.color))
            } else {
                None
            }
        })
    }

    fn wants_capture(&self) -> bool {
        if self.screen != Screen::Setup {
            return false;
        }
        match self.step {
            Step::Layout => self.layout_stage != LayoutStage::Done,
            Step::Fn => matches!(self.fn_stage, FnStage::Esc | FnStage::Eight | FnStage::Extra),
            Step::Wasd => self.wasd_slot < 4,
            _ => false,
        }
    }

    fn finish_setup(&mut self) {
        if let Err(err) = validate_wasd_choice(self.config.wasd, &self.config.fn_keys) {
            self.set_notice(err, ORANGE_DEEP, 5000);
            return;
        }
        self.config.setup_complete = true;
        self.config.mirror_active = true;
        self.screen = Screen::Dashboard;
        self.capture_held = None;
        self.apply_engine();
        self.update_tray_tooltip();
        match save_config(&self.config) {
            Ok(()) => {
                let keys = labels_joined(&self.config.wasd);
                self.set_notice(
                    format!("Mirror is on. {keys} now types W A S D."),
                    TEAL_DEEP,
                    3500,
                );
            }
            Err(err) => self.set_notice(
                format!("Mirror is on, but the settings did not save: {err}"),
                ORANGE_DEEP,
                6000,
            ),
        }
    }

    fn toggle_mirror(&mut self) {
        if !self.config.setup_complete {
            return;
        }
        self.config.mirror_active = !self.config.mirror_active;
        self.apply_engine();
        self.update_tray_tooltip();
        match save_config(&self.config) {
            Ok(()) => {
                if self.config.mirror_active {
                    let keys = labels_joined(&self.config.wasd);
                    self.set_notice(format!("Mirror is on. {keys} now types W A S D."), TEAL_DEEP, 2500);
                } else {
                    self.set_notice("Mirror paused. Every key types normally again.", INK_SOFT, 2500);
                }
            }
            Err(err) => self.set_notice(format!("Could not save settings: {err}"), ORANGE_DEEP, 5000),
        }
    }

    fn open_window(ctx: &egui::Context) {
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }

    fn handle_tray(&mut self, ctx: &egui::Context) {
        let actions = match &self.tray {
            Some(tray) => tray.poll(),
            None => return,
        };
        for action in actions {
            match action {
                TrayAction::Open => Self::open_window(ctx),
                TrayAction::ToggleMirror => {
                    if self.screen == Screen::Dashboard {
                        self.toggle_mirror();
                    } else {
                        Self::open_window(ctx);
                    }
                }
                TrayAction::Quit => {
                    self.quitting = true;
                    self.config.mirror_active = false;
                    let _ = save_config(&self.config);
                    self.apply_engine();
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
    }

    // ----- Setup navigation -------------------------------------------------

    fn clear_layout_combos(&mut self) {
        self.config
            .fn_keys
            .retain(|c| c.combo != "Fn + 1" && c.combo != "Fn + arrow");
    }

    fn begin_layout_fresh(&mut self) {
        self.config.profile.reset_probes();
        self.config.profile.form_override = None;
        self.clear_layout_combos();
        self.layout_stage = LayoutStage::Esc;
        self.layout_error = None;
        self.step = Step::Layout;
        self.screen = Screen::Setup;
        self.notice = None;
        self.capture_held = None;
    }

    fn layout_skip(&mut self) {
        let out = layout_advance(
            &mut self.config.profile,
            &mut self.config.fn_keys,
            self.layout_stage,
            None,
        );
        self.layout_error = out.error;
        self.layout_stage = out.next;
    }

    fn layout_restart(&mut self) {
        self.config.profile.reset_probes();
        self.config.profile.form_override = None;
        self.clear_layout_combos();
        self.layout_stage = LayoutStage::Esc;
        self.layout_error = None;
        self.capture_held = None;
    }

    fn go_fn_fresh(&mut self) {
        self.layout_error = None;
        self.fn_stage = FnStage::Esc;
        self.step = Step::Fn;
        self.capture_held = None;
        self.notice = None;
    }

    fn fn_skip_current(&mut self) {
        self.fn_stage = match self.fn_stage {
            FnStage::Esc => FnStage::Eight,
            FnStage::Eight | FnStage::Extra => FnStage::Done,
            FnStage::Done => FnStage::Done,
        };
        self.capture_held = None;
        self.notice = None;
    }

    fn go_wasd_fresh(&mut self) {
        self.wasd_tmp = [None; 4];
        self.wasd_slot = 0;
        self.wasd_error = None;
        self.step = Step::Wasd;
        self.capture_held = None;
        self.notice = None;
    }

    fn go_wasd_existing(&mut self) {
        self.wasd_tmp = [
            Some(self.config.wasd[0]),
            Some(self.config.wasd[1]),
            Some(self.config.wasd[2]),
            Some(self.config.wasd[3]),
        ];
        self.wasd_slot = 4;
        self.wasd_error = None;
        self.step = Step::Wasd;
        self.capture_held = None;
        self.notice = None;
    }

    fn wasd_reset(&mut self) {
        self.wasd_tmp = [None; 4];
        self.wasd_slot = 0;
        self.wasd_error = None;
        self.capture_held = None;
        self.notice = None;
    }

    fn complete_wasd(&mut self) {
        let Some(chosen) = array_from_tmp(self.wasd_tmp) else {
            self.wasd_error = Some("Four keys are needed for W, A, S and D.".into());
            return;
        };
        match validate_wasd_choice(chosen, &self.config.fn_keys) {
            Ok(()) => {
                self.config.wasd = chosen;
                self.wasd_error = None;
            }
            Err(err) => self.wasd_error = Some(err),
        }
    }

    fn apply_preset(&mut self, preset: [KeyId; 4]) {
        match validate_wasd_choice(preset, &self.config.fn_keys) {
            Ok(()) => {
                self.config.wasd = preset;
                self.wasd_tmp = [
                    Some(preset[0]),
                    Some(preset[1]),
                    Some(preset[2]),
                    Some(preset[3]),
                ];
                self.wasd_slot = 4;
                self.wasd_error = None;
                self.capture_held = None;
            }
            Err(err) => {
                self.wasd_error = Some(err);
            }
        }
    }

    fn accept_wasd_key(&mut self, key: KeyId) {
        let slot = self.wasd_slot;
        if slot >= 4 {
            return;
        }
        let label = key.display_label();
        if self.wasd_tmp[..slot].iter().flatten().any(|k| *k == key) {
            self.wasd_error = Some(format!(
                "{label} is already used for {}. Press a different key.",
                ["W", "A", "S", "D"][self.wasd_tmp[..slot].iter().position(|k| *k == Some(key)).unwrap_or(0)]
            ));
            return;
        }
        if WASD.contains(&key) {
            self.wasd_error = Some(
                "W A S D is the left-hand preset. Pick four keys outside W A S D, or tap that preset."
                    .into(),
            );
            return;
        }
        if !can_be_movement_key(key) {
            self.wasd_error = Some(format!(
                "{label} cannot be used for movement. Pick a letter, number or arrow key."
            ));
            return;
        }
        if is_typing_key(key) && self.config.fn_keys.iter().any(|c| c.output == key) {
            self.wasd_error = Some(format!(
                "{label} is one of your Fn keys. Pick another key so that combo keeps working."
            ));
            return;
        }

        self.wasd_tmp[slot] = Some(key);
        self.wasd_error = None;
        self.wasd_slot = slot + 1;
        if self.wasd_slot == 4 {
            self.complete_wasd();
        }
    }

    fn on_captured_key(&mut self, raw: RawKey) {
        match self.step {
            Step::Layout => {
                let out = layout_advance(
                    &mut self.config.profile,
                    &mut self.config.fn_keys,
                    self.layout_stage,
                    Some(raw),
                );
                self.layout_error = out.error;
                self.layout_stage = out.next;
            }
            Step::Fn => match self.fn_stage {
                FnStage::Esc => {
                    if raw.key == ESC {
                        self.set_notice(
                            "That arrived as plain Esc. Hold Fn while you press Esc, or skip this combo.",
                            ORANGE_DEEP,
                            3800,
                        );
                        return;
                    }
                    let added = add_fn_combo(
                        &mut self.config.fn_keys,
                        FnCombo::from_raw("Fn + Esc", raw),
                    );
                    let text = if added {
                        format!("Saved: Fn + Esc → {}. It is protected.", raw.label())
                    } else {
                        format!("{} is already on the protected list.", raw.label())
                    };
                    self.set_notice(text, TEAL_DEEP, 3200);
                    self.fn_stage = FnStage::Eight;
                }
                FnStage::Eight => {
                    if raw.key == KeyId::plain(0x09) {
                        self.set_notice(
                            "That arrived as plain 8. Hold Fn while you press 8, or skip this combo.",
                            ORANGE_DEEP,
                            3800,
                        );
                        return;
                    }
                    let added = add_fn_combo(
                        &mut self.config.fn_keys,
                        FnCombo::from_raw("Fn + 8", raw),
                    );
                    let text = if added {
                        format!("Saved: Fn + 8 → {}. It is protected.", raw.label())
                    } else {
                        format!("{} is already on the protected list.", raw.label())
                    };
                    self.set_notice(text, TEAL_DEEP, 3200);
                    self.fn_stage = FnStage::Done;
                }
                FnStage::Extra => {
                    let added = add_fn_combo(
                        &mut self.config.fn_keys,
                        FnCombo::from_raw("Fn + key", raw),
                    );
                    let text = if added {
                        format!("Saved: Fn combo → {}. It is protected.", raw.label())
                    } else {
                        format!("{} is already on the protected list.", raw.label())
                    };
                    self.set_notice(text, TEAL_DEEP, 3200);
                    self.fn_stage = FnStage::Done;
                }
                FnStage::Done => {}
            },
            Step::Wasd => self.accept_wasd_key(raw.key),
            Step::Welcome | Step::Review => {}
        }
    }

    fn nav_step(&mut self, target: Step) {
        if self.screen != Screen::Setup {
            return;
        }
        if target == self.step {
            return;
        }
        match target {
            Step::Welcome => {
                self.step = Step::Welcome;
                self.capture_held = None;
            }
            Step::Layout => {
                self.step = Step::Layout;
                self.layout_error = None;
                self.capture_held = None;
            }
            Step::Fn => {
                self.step = Step::Fn;
                self.fn_stage = FnStage::Done;
                self.capture_held = None;
                self.notice = None;
            }
            Step::Wasd => {
                self.go_wasd_existing();
            }
            Step::Review => {
                self.step = Step::Review;
                self.capture_held = None;
            }
        }
    }

    fn start_edit(&mut self, step: Step) {
        self.screen = Screen::Setup;
        self.config.mirror_active = false;
        self.capture_held = None;
        self.notice = None;
        self.apply_engine();
        self.update_tray_tooltip();
        let _ = save_config(&self.config);
        match step {
            Step::Wasd => self.go_wasd_existing(),
            other => {
                self.step = other;
                if other == Step::Layout {
                    self.layout_error = None;
                }
                self.fn_stage = FnStage::Done;
            }
        }
    }

    fn reset_everything(&mut self) {
        self.config.profile = KeyboardProfile::default();
        self.config.fn_keys.clear();
        self.config.wasd = WASD;
        self.layout_stage = LayoutStage::Esc;
        self.layout_error = None;
        self.fn_stage = FnStage::Done;
        self.wasd_tmp = [Some(K_W), Some(K_A), Some(K_S), Some(K_D)];
        self.wasd_slot = 4;
        self.wasd_error = None;
        self.capture_held = None;
        self.step = Step::Welcome;
        self.notice = None;
    }

    fn preview_wasd(&self) -> [KeyId; 4] {
        if self.wasd_slot == 4 {
            if let Some(chosen) = array_from_tmp(self.wasd_tmp) {
                if validate_wasd_choice(chosen, &self.config.fn_keys).is_ok() {
                    return chosen;
                }
            }
        }
        self.config.wasd
    }

    // ----- Top-level layout -------------------------------------------------

    fn sidebar(&mut self, ui: &mut Ui, height: f32) -> Option<Step> {
        let mut clicked = None;
        Frame::new()
            .fill(RAIL_BG)
            .inner_margin(Margin {
                left: 26,
                right: 26,
                top: 28,
                bottom: 24,
            })
            .show(ui, |ui| {
                ui.set_width(RAIL_W - 52.0);
                ui.set_min_height(height - 52.0);
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);

                // Mark + wordmark
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let (mark, _) = ui.allocate_exact_size(Vec2::new(38.0, 38.0), Sense::hover());
                    paint_mark(ui.painter(), mark);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.add(
                            Label::new(
                                RichText::new("MIRROR KEY")
                                    .font(font_display(25.0))
                                    .color(RAIL_TEXT),
                            )
                            .selectable(false),
                        );
                        ui.add(
                            Label::new(
                                RichText::new("LEFT HAND ON THE MOUSE")
                                    .font(font_mono(8.8))
                                    .color(RAIL_MUTED),
                            )
                            .selectable(false),
                        );
                    });
                });

                ui.add_space(38.0);
                ui.add(
                    Label::new(
                        RichText::new(if self.screen == Screen::Setup {
                            "SETUP"
                        } else {
                            "AT A GLANCE"
                        })
                        .font(font_mono_med(10.5))
                        .color(RAIL_FAINT),
                    )
                    .selectable(false),
                );
                ui.add_space(12.0);

                if self.screen == Screen::Setup {
                    let steps = [
                        (Step::Layout, "01", "Keyboard", "Size and Fn layer"),
                        (Step::Fn, "02", "Fn layer", "Custom keys"),
                        (Step::Wasd, "03", "WASD home", "Your comfortable keys"),
                        (Step::Review, "04", "Review", "Check and switch on"),
                    ];
                    for (target, number, title, sub) in steps {
                        let active = self.step == target;
                        let done = self.step.number() > target.number();
                        if rail_step(ui, number, title, sub, active, done) {
                            clicked = Some(target);
                        }
                        ui.add_space(6.0);
                    }
                } else {
                    let form = self.config.profile.form_factor();
                    let mirror = self.current_mirror();
                    rail_stat(ui, "FORM", form.title(), "Detected on this PC");
                    rail_stat(
                        ui,
                        "WASD HOME",
                        &labels_joined(&self.config.wasd),
                        "Types W A S D",
                    );
                    rail_stat(
                        ui,
                        "SWAPPED KEYS",
                        &mirror.changed_count().to_string(),
                        "Each one swaps back",
                    );
                    rail_stat(
                        ui,
                        "FN KEYS",
                        &self.config.fn_keys.len().to_string(),
                        "Learned and protected",
                    );
                }

                // Status block pinned to the bottom.
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.add(
                        Label::new(
                            RichText::new("Nothing leaves this PC.")
                                .font(font_body(12.0))
                                .color(RAIL_FAINT),
                        )
                        .selectable(false),
                    );
                    ui.add_space(12.0);
                    let (dot, title, sub) = if self.screen == Screen::Setup {
                        (ORANGE, "SETUP IN PROGRESS", "Keys are listened to only here.")
                    } else if self.config.mirror_active {
                        (OK_GREEN, "MIRROR ON", "Ctrl + Alt + M or the tray pauses it.")
                    } else {
                        (RAIL_MUTED, "MIRROR PAUSED", "Ctrl + Alt + M brings it back.")
                    };
                    ui.add(
                        Label::new(
                            RichText::new(sub)
                                .font(font_body(12.0))
                                .color(RAIL_MUTED),
                        )
                        .selectable(false),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let (r, _) =
                            ui.allocate_exact_size(Vec2::new(9.0, 9.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 4.0, dot);
                        ui.add(
                            Label::new(
                                RichText::new(title)
                                    .font(font_mono_med(11.0))
                                    .color(RAIL_TEXT),
                            )
                            .selectable(false),
                        );
                    });
                    ui.add_space(14.0);
                    let line = ui.available_width();
                    let (r, _) = ui.allocate_exact_size(Vec2::new(line, 1.0), Sense::hover());
                    ui.painter().rect_filled(r, 0, RAIL_LINE);
                });
            });
        clicked
    }

    // ----- Main area switch -------------------------------------------------

    fn main_area(&mut self, ui: &mut Ui) {
        Frame::new()
            .fill(PAPER)
            .inner_margin(Margin {
                left: 42,
                right: 38,
                top: 30,
                bottom: 24,
            })
            .show(ui, |ui| {
                ui.set_width((ui.available_width()).max(100.0));
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        match self.screen {
                            Screen::Setup => self.setup_ui(ui),
                            Screen::Dashboard => self.dashboard_ui(ui),
                        }
                        ui.add_space(12.0);
                    });
            });
    }

    fn setup_ui(&mut self, ui: &mut Ui) {
        match self.step {
            Step::Welcome => self.ui_welcome(ui),
            Step::Layout => self.ui_layout(ui),
            Step::Fn => self.ui_fn(ui),
            Step::Wasd => self.ui_wasd(ui),
            Step::Review => self.ui_review(ui),
        }
    }
}

// ---------------------------------------------------------------------------
// eframe::App
// ---------------------------------------------------------------------------

impl eframe::App for MirrorApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Closing the window hides it to the tray; Quit from the tray exits.
        if ctx.input(|i| i.viewport().close_requested())
            && self.tray.is_some()
            && !self.quitting
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }

        self.handle_tray(ctx);

        // Global shortcut Ctrl + Alt + M: left-handed mirror on / normal off.
        let toggles = hook::take_toggles();
        if self.screen == Screen::Dashboard {
            for _ in 0..toggles.min(8) {
                self.toggle_mirror();
            }
        }

        let want = self.wants_capture();
        hook::set_capture(want);
        let events = hook::drain_capture();
        if want {
            for ev in events {
                if ev.down {
                    if self.capture_held != Some(ev.key) {
                        self.capture_held = Some(ev.key);
                        if !is_modifier_key(ev.key) {
                            self.on_captured_key(ev);
                        }
                    }
                } else if self.capture_held == Some(ev.key) {
                    self.capture_held = None;
                }
            }
        } else {
            self.capture_held = None;
        }

        let wait_ms = if want {
            16
        } else if self.screen == Screen::Setup {
            33
        } else {
            180
        };
        ctx.request_repaint_after(Duration::from_millis(wait_ms));
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(PAPER).inner_margin(Margin::same(0)))
            .show(ui, |ui| {
                let full = ui.available_size();
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let clicked = ui
                        .allocate_ui_with_layout(
                            Vec2::new(RAIL_W, full.y),
                            Layout::top_down(Align::Min),
                            |ui| self.sidebar(ui, full.y),
                        )
                        .inner;
                    if let Some(step) = clicked {
                        self.nav_step(step);
                    }
                    ui.allocate_ui_with_layout(
                        Vec2::new((full.x - RAIL_W).max(100.0), full.y),
                        Layout::top_down(Align::Min),
                        |ui| self.main_area(ui),
                    );
                });
            });
    }
}

// ---------------------------------------------------------------------------
// Setup screens
// ---------------------------------------------------------------------------

impl MirrorApp {
    fn ui_welcome(&mut self, ui: &mut Ui) {
        top_line(ui, "MIRROR KEY / SETUP GUIDE", "ABOUT ONE MINUTE");
        ui.add_space(18.0);
        h1(ui, "Put the mouse in\nyour left hand.", 64.0);
        ui.add_space(12.0);
        ui.scope(|ui| {
            ui.set_max_width(640.0);
            lead(
                ui,
                "Mirror Key flips the typing side of your keyboard. Your right hand moves with W A S D at P L ; ' — or at any four keys you pick. Enter, Backspace, Space, Windows and your Fn keys stay where they are.",
            );
        });
        ui.add_space(24.0);

        let demo_profile = KeyboardProfile::default();
        let demo = build_mirror(PALS, &[], &demo_profile);
        let kw = ui.available_width().min(760.0);
        show_keyboard(ui, kw, FormFactor::Compact60, &demo, 0.0);
        ui.add_space(10.0);
        legend(ui);

        ui.add_space(26.0);
        ui.horizontal(|ui| {
            if button_full(ui, "Start setup →", ButtonKind::Primary, true, 210.0, 48.0).clicked() {
                self.begin_layout_fresh();
            }
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.add_space(5.0);
                meta(ui, "4 STEPS · NO ACCOUNT · WORKS OFFLINE");
            });
        });
        ui.add_space(14.0);
        tiny(
            ui,
            "You can close this window at any time. Ctrl + Alt + M, or the tray menu, switches the mirror on and off.",
        );
    }

    fn ui_layout(&mut self, ui: &mut Ui) {
        top_line(ui, "STEP 01 / 04 · KEYBOARD CHECK", "LISTENING FOR KEYS");
        ui.add_space(14.0);
        h1(ui, "What board are you on?", 48.0);
        ui.add_space(8.0);
        ui.scope(|ui| {
            ui.set_max_width(720.0);
            lead(
                ui,
                "Press the keys we ask for. If a key is missing, choose “No key here”. The answers tell us your size and which keys live on the Fn layer.",
            );
        });
        ui.add_space(20.0);

        let avail = ui.available_width();
        let gap = 24.0;
        let left_w = (avail * 0.56).clamp(420.0, 545.0);
        let right_w = (avail - left_w - gap).max(240.0);
        let mut restart = false;
        let mut go_fn = false;
        let mut skip_now = false;
        let mut override_choice: Option<Option<FormFactor>> = None;

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    card_frame().show(ui, |ui| {
                        ui.set_width(left_w - 48.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        if self.layout_stage != LayoutStage::Done {
                            let info = probe_info(self.layout_stage);
                            prompt_header(ui, "KEYBOARD PROBE", info.number_text, true);
                            ui.add_space(10.0);
                            h2(ui, info.title, 32.0);
                            ui.add_space(16.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 16.0;
                                prompt_keycap(ui, info.keycap, keycap_width(info.keycap), 96.0, ORANGE);
                                ui.vertical(|ui| {
                                    ui.add_space(4.0);
                                    kicker(ui, "WHAT TO PRESS", MUTED);
                                    ui.add_space(5.0);
                                    body_text(ui, info.helper);
                                });
                            });
                            ui.add_space(16.0);
                            if let Some(err) = &self.layout_error {
                                notice_line(ui, err, ORANGE_DEEP);
                                ui.add_space(10.0);
                            }
                            ui.horizontal(|ui| {
                                if button(ui, "No key here", ButtonKind::Secondary).clicked() {
                                    skip_now = true;
                                }
                                ui.add_space(8.0);
                                if button(ui, "Restart check", ButtonKind::Quiet).clicked() {
                                    restart = true;
                                }
                            });
                            ui.add_space(14.0);
                            tiny(
                                ui,
                                "The app listens only while a probe is on screen. Modifier keys are ignored.",
                            );
                        } else {
                            let form = self.config.profile.form_factor();
                            prompt_header(ui, "BOARD CHECK COMPLETE", "SAVED", false);
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 14.0;
                                ui.label(
                                    RichText::new(form.title())
                                        .font(font_display(58.0))
                                        .color(INK),
                                );
                                ui.vertical(|ui| {
                                    ui.add_space(12.0);
                                    let (r, _) = ui.allocate_exact_size(Vec2::new(40.0, 5.0), Sense::hover());
                                    ui.painter().rect_filled(r, CornerRadius::same(1), ORANGE);
                                    ui.add_space(8.0);
                                    meta(ui, "FORM FACTOR DETECTED");
                                });
                            });
                            ui.add_space(8.0);
                            body_text(ui, form.blurb());
                            ui.add_space(14.0);
                            let fn_line = if self.config.fn_keys.is_empty() {
                                "No Fn keys found yet. You can teach them on the next screen.".to_string()
                            } else {
                                format!(
                                    "Learned from the check: {}",
                                    self.config
                                        .fn_keys
                                        .iter()
                                        .filter(|c| c.combo == "Fn + 1" || c.combo == "Fn + arrow")
                                        .map(|c| format!("{} → {}", c.combo, c.output_label))
                                        .collect::<Vec<_>>()
                                        .join("  ·  ")
                                )
                            };
                            if self
                                .config
                                .fn_keys
                                .iter()
                                .any(|c| c.combo == "Fn + 1" || c.combo == "Fn + arrow")
                            {
                                tiny(ui, &fn_line);
                                ui.add_space(14.0);
                            }
                            ui.horizontal_wrapped(|ui| {
                                if button(ui, "Continue to Fn layer →", ButtonKind::Primary).clicked() {
                                    go_fn = true;
                                }
                                ui.add_space(8.0);
                                if button(ui, "Test again", ButtonKind::Quiet).clicked() {
                                    restart = true;
                                }
                            });
                        }
                    });
                },
            );
            ui.add_space(gap);
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    quiet_card_frame().show(ui, |ui| {
                        ui.set_width(right_w - 36.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        kicker(ui, "What we know", ORANGE_DEEP);
                        ui.add_space(10.0);
                        knowledge_row(ui, "Esc", &self.profile_label_esc(), self.layout_stage, 1);
                        knowledge_row(ui, "F row", &self.config.profile.f_row_label(), self.layout_stage, 2);
                        knowledge_row(ui, "Arrows", &self.config.profile.arrows_label(), self.layout_stage, 3);
                        let numpad_text = if probe_finished(self.layout_stage, 4) {
                            if self.config.profile.numpad { "Found" } else { "Not found" }
                        } else {
                            "—"
                        };
                        knowledge_row(ui, "Numpad", numpad_text, self.layout_stage, 4);
                        let print_asked = self.config.profile.f_row_dedicated
                            && self.config.profile.arrows_dedicated
                            && !self.config.profile.numpad;
                        let print_text = if print_asked && self.layout_stage == LayoutStage::Done {
                            if self.config.profile.print_screen { "Found" } else { "Not found" }
                        } else {
                            "—"
                        };
                        knowledge_row(ui, "Print Screen", print_text, self.layout_stage, 5);
                        ui.add_space(14.0);
                        rule(ui);
                        ui.add_space(14.0);
                        kicker(ui, "Name this board", MUTED);
                        ui.add_space(6.0);
                        tiny(
                            ui,
                            "Wrong name? Override it. The keys and the mirror behave the same either way.",
                        );
                        ui.add_space(10.0);
                        let mut auto_profile = self.config.profile.clone();
                        auto_profile.form_override = None;
                        let auto_form = auto_profile.form_factor();
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            if chip(ui, &format!("Auto · {}", auto_form.title()), self.config.profile.form_override.is_none(), true).clicked() {
                                override_choice = Some(None);
                            }
                            for f in FormFactor::ALL {
                                let selected = self.config.profile.form_override == Some(f);
                                if chip(ui, f.title(), selected, true).clicked() {
                                    override_choice = Some(Some(f));
                                }
                            }
                        });
                    });
                    ui.add_space(16.0);
                    ui.scope(|ui| {
                        ui.set_max_width(right_w);
                        tiny(
                            ui,
                            "Fn never reaches Windows by itself. We only see what the keyboard sends after Fn is held — and we keep that key out of the mirror.",
                        );
                    });
                },
            );
        });

        if let Some(choice) = override_choice {
            self.config.profile.form_override = choice;
        }
        if skip_now {
            self.layout_skip();
        }
        if restart {
            self.layout_restart();
        }
        if go_fn {
            self.go_fn_fresh();
        }
    }

    fn profile_label_esc(&self) -> &'static str {
        if self.config.profile.esc_seen {
            "Found"
        } else if probe_finished(self.layout_stage, 1) {
            "Skipped"
        } else {
            "—"
        }
    }

    fn ui_fn(&mut self, ui: &mut Ui) {
        top_line(ui, "STEP 02 / 04 · FN LAYER", "CUSTOM KEYS STAY PUT");
        ui.add_space(14.0);
        h1(ui, "Teach it your Fn keys.", 48.0);
        ui.add_space(8.0);
        ui.scope(|ui| {
            ui.set_max_width(740.0);
            lead(
                ui,
                "On a 60% board, Fn unlocks the keys that are not there. Press the combos you use. Windows only shows the result, so the app records that result and keeps it out of the mirror.",
            );
        });
        ui.add_space(20.0);

        let avail = ui.available_width();
        let gap = 24.0;
        let left_w = (avail * 0.56).clamp(420.0, 545.0);
        let right_w = (avail - left_w - gap).max(240.0);
        let mut skip_now = false;
        let mut finish_now = false;
        let mut extra = false;
        let mut go_wasd = false;

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    card_frame().show(ui, |ui| {
                        ui.set_width(left_w - 48.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        match self.fn_stage {
                            FnStage::Esc | FnStage::Eight | FnStage::Extra => {
                                let (combo_tag, title, keycap, helper) = match self.fn_stage {
                                    FnStage::Esc => (
                                        "FN COMBO 1 OF 2",
                                        "Press Fn + Esc",
                                        "Fn + Esc",
                                        "Hold Fn and press Esc, exactly as you do on your keyboard. The app records whatever Windows receives. The result becomes a protected key.",
                                    ),
                                    FnStage::Eight => (
                                        "FN COMBO 2 OF 2",
                                        "Press Fn + 8",
                                        "Fn + 8",
                                        "Hold Fn and press 8. On most 60% boards Windows receives F8.",
                                    ),
                                    _ => (
                                        "EXTRA COMBO",
                                        "Press another Fn combo",
                                        "Fn + key",
                                        "Hold Fn and press any other combo you need. Whatever arrives is added to the protected list.",
                                    ),
                                };
                                prompt_header(ui, combo_tag, "LISTENING", true);
                                ui.add_space(10.0);
                                h2(ui, title, 32.0);
                                ui.add_space(16.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 16.0;
                                    prompt_keycap(ui, keycap, keycap_width(keycap), 96.0, ORANGE);
                                    ui.vertical(|ui| {
                                        ui.add_space(4.0);
                                        kicker(ui, "HOLD FN, THEN PRESS", MUTED);
                                        ui.add_space(5.0);
                                        body_text(ui, helper);
                                    });
                                });
                                ui.add_space(16.0);
                                if let Some((text, color)) = self.notice_view() {
                                    notice_line(ui, text, color);
                                    ui.add_space(10.0);
                                }
                                ui.horizontal_wrapped(|ui| {
                                    if matches!(self.fn_stage, FnStage::Esc | FnStage::Eight) {
                                        if button(ui, "Skip this combo", ButtonKind::Secondary).clicked() {
                                            skip_now = true;
                                        }
                                        ui.add_space(8.0);
                                        if button_enabled(ui, "Finish here", ButtonKind::Quiet, true).clicked() {
                                            finish_now = true;
                                        }
                                    } else if button(ui, "Cancel", ButtonKind::Secondary).clicked() {
                                        finish_now = true;
                                    }
                                });
                                ui.add_space(14.0);
                                tiny(
                                    ui,
                                    "You can hold any key with Fn. Only the key that arrives in Windows is recorded.",
                                );
                            }
                            FnStage::Done => {
                                prompt_header(ui, "FN LAYER", "READY", false);
                                ui.add_space(10.0);
                                h2(ui, "Custom keys stay custom.", 32.0);
                                ui.add_space(12.0);
                                body_text(
                                    ui,
                                    "Each combo listed here is protected. If a combo makes a typing key such as 0, that key also leaves the mirror. F-keys and arrows are protected in every case.",
                                );
                                ui.add_space(12.0);
                                if let Some((text, color)) = self.notice_view() {
                                    notice_line(ui, text, color);
                                    ui.add_space(10.0);
                                }
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    if button(ui, "Continue to WASD home →", ButtonKind::Primary).clicked() {
                                        go_wasd = true;
                                    }
                                    ui.add_space(8.0);
                                    if button(ui, "Teach another combo +", ButtonKind::Secondary).clicked() {
                                        extra = true;
                                    }
                                });
                                ui.add_space(14.0);
                                tiny(
                                    ui,
                                    if self.config.fn_keys.is_empty() {
                                        "Nothing learned yet. That is fine for a full-size board — continue when ready."
                                    } else {
                                        "You can come back to this step at any time from the left rail."
                                    },
                                );
                            }
                        }
                    });
                },
            );
            ui.add_space(gap);
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    quiet_card_frame().show(ui, |ui| {
                        ui.set_width(right_w - 36.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        kicker(ui, "Learned combos", ORANGE_DEEP);
                        ui.add_space(10.0);
                        if self.config.fn_keys.is_empty() {
                            tiny(
                                ui,
                                "Nothing yet. Skip through the two prompts if your board has a full key set.",
                            );
                        } else {
                            let combos = self.config.fn_keys.clone();
                            for (i, combo) in combos.iter().enumerate() {
                                if i > 0 {
                                    ui.add_space(10.0);
                                    rule(ui);
                                    ui.add_space(10.0);
                                }
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    ui.vertical(|ui| {
                                        ui.add(
                                            Label::new(
                                                RichText::new(&combo.combo)
                                                    .font(font_mono_med(12.5))
                                                    .color(INK),
                                            )
                                            .selectable(false),
                                        );
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            ui.add(
                                                Label::new(
                                                    RichText::new("→")
                                                        .font(font_mono(13.0))
                                                        .color(MUTED),
                                                )
                                                .selectable(false),
                                            );
                                            ui.add(
                                                Label::new(
                                                    RichText::new(&combo.output_label)
                                                        .font(font_body_semi(22.0))
                                                        .color(INK),
                                                )
                                                .selectable(false),
                                            );
                                        });
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                                        let bg = if is_typing_key(combo.output) {
                                            FN_SOFT
                                        } else {
                                            TEAL_SOFT
                                        };
                                        let fg = if is_typing_key(combo.output) {
                                            FN_INK
                                        } else {
                                            TEAL_DEEP
                                        };
                                        let tag_text = if is_typing_key(combo.output) {
                                            "KEPT AS IS"
                                        } else {
                                            "PROTECTED"
                                        };
                                        tag(ui, tag_text, fg, bg);
                                    });
                                });
                                if is_typing_key(combo.output) {
                                    ui.add_space(4.0);
                                    tiny(
                                        ui,
                                        "This is a typing key, so it also leaves the mirror and types 0 normally.",
                                    );
                                }
                            }
                        }
                        ui.add_space(14.0);
                        rule(ui);
                        ui.add_space(12.0);
                        tiny(
                            ui,
                            "Fn itself never reaches Windows. We protect what it sends, so your missing keys keep their job.",
                        );
                    });
                },
            );
        });

        if skip_now {
            self.fn_skip_current();
        }
        if finish_now {
            self.fn_stage = FnStage::Done;
            self.capture_held = None;
        }
        if extra {
            self.fn_stage = FnStage::Extra;
            self.capture_held = None;
        }
        if go_wasd {
            self.go_wasd_fresh();
        }
    }

    fn ui_wasd(&mut self, ui: &mut Ui) {
        top_line(ui, "STEP 03 / 04 · WASD HOME", "PRESS FOUR KEYS");
        ui.add_space(14.0);
        h1(ui, "Where does WASD feel right?", 48.0);
        ui.add_space(8.0);
        ui.scope(|ui| {
            ui.set_max_width(760.0);
            lead(
                ui,
                "Rest the hand you move with where it is comfortable, then press those four keys in order: W, A, S, D. We swap them with W A S D and reverse the rest of your typing keys.",
            );
        });
        ui.add_space(20.0);

        let avail = ui.available_width();
        let gap = 24.0;
        let left_w = (avail * 0.58).clamp(430.0, 560.0);
        let right_w = (avail - left_w - gap).max(240.0);
        let preset_clicked = std::cell::Cell::new(None::<[KeyId; 4]>);
        let mut reset_now = false;
        let mut to_review = false;

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    card_frame().show(ui, |ui| {
                        ui.set_width(left_w - 48.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        if self.wasd_slot < 4 {
                            let target_letters = ["W", "A", "S", "D"];
                            prompt_header(
                                ui,
                                "WASD HOME",
                                &format!("KEY {} OF 4", self.wasd_slot + 1),
                                true,
                            );
                            ui.add_space(10.0);
                            h2(
                                ui,
                                &format!("Press the key for {}.", target_letters[self.wasd_slot]),
                                32.0,
                            );
                            ui.add_space(16.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                for i in 0..4 {
                                    let value = self.wasd_tmp[i].map(|k| k.display_label());
                                    slot_box(
                                        ui,
                                        target_letters[i],
                                        value.as_deref(),
                                        i == self.wasd_slot,
                                    );
                                }
                            });
                            ui.add_space(10.0);
                            tiny(
                                ui,
                                "Use the keys you would rest your moving fingers on: forward, left, back, right.",
                            );
                            ui.add_space(12.0);
                            if let Some(err) = &self.wasd_error {
                                notice_line(ui, err, ORANGE_DEEP);
                                ui.add_space(10.0);
                            }
                            ui.horizontal(|ui| {
                                if button(ui, "Clear keys", ButtonKind::Quiet).clicked() {
                                    reset_now = true;
                                }
                            });
                            ui.add_space(14.0);
                            rule(ui);
                            ui.add_space(12.0);
                            kicker(ui, "Or pick a preset", MUTED);
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                                for (label, preset) in [
                                    ("Left · W A S D", WASD),
                                    ("Right · P L ; '", PALS),
                                    ("IJKL", IJKL),
                                    ("Arrows", ARROWS),
                                ] {
                                    if chip(ui, label, false, true).clicked() {
                                        preset_clicked.set(Some(preset));
                                    }
                                }
                            });
                        } else {
                            let chosen = self.wasd_tmp;
                            let choice = array_from_tmp(chosen).unwrap_or(self.config.wasd);
                            prompt_header(ui, "WASD HOME READY", "READY", false);
                            ui.add_space(10.0);
                            let title = if choice == WASD {
                                "W A S D stays home.".to_string()
                            } else {
                                format!("{} → W A S D", labels_joined(&choice))
                            };
                            h2(ui, &title, 32.0);
                            ui.add_space(14.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
                                for i in 0..4 {
                                    swap_row(ui, Some(choice[i].label()), ["W", "A", "S", "D"][i], 128.0);
                                }
                            });
                            ui.add_space(14.0);
                            body_text(
                                ui,
                                if choice == PALS {
                                    "Rest your right hand on P, L, ; and '. It now types W, A, S, D. Shift stays held, so sprinting works."
                                } else if choice == WASD {
                                    "Your usual home stays. Every other typing key flips across the middle of the board."
                                } else {
                                    "Rest your hand on these four keys. They now type W, A, S, D. Shift stays held, so sprinting works."
                                },
                            );
                            ui.add_space(12.0);
                            if let Some(err) = &self.wasd_error {
                                notice_line(ui, err, ORANGE_DEEP);
                                ui.add_space(10.0);
                            }
                            ui.horizontal_wrapped(|ui| {
                                if button(ui, "Continue to review →", ButtonKind::Primary).clicked() {
                                    to_review = true;
                                }
                                ui.add_space(8.0);
                                if button(ui, "Set up again", ButtonKind::Quiet).clicked() {
                                    reset_now = true;
                                }
                            });
                            ui.add_space(14.0);
                            tiny(
                                ui,
                                "To choose different keys, click “Set up again” or pick a preset on the right.",
                            );
                        }
                    });
                },
            );
            ui.add_space(gap);
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    quiet_card_frame().show(ui, |ui| {
                        ui.set_width(right_w - 36.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        kicker(ui, "The swap", ORANGE_DEEP);
                        ui.add_space(6.0);
                        tiny(
                            ui,
                            "Each chosen key takes the place of one WASD key. The swap works both ways.",
                        );
                        ui.add_space(10.0);
                        let complete = self.wasd_slot == 4;
                        let chosen = self.preview_wasd();
                        for i in 0..4 {
                            let physical = if complete {
                                Some(chosen[i].label())
                            } else {
                                self.wasd_tmp[i].map(|k| k.label())
                            };
                            swap_row(
                                ui,
                                physical,
                                ["W", "A", "S", "D"][i],
                                (right_w - 36.0).max(120.0),
                            );
                            ui.add_space(8.0);
                        }
                        ui.add_space(4.0);
                        rule(ui);
                        ui.add_space(12.0);
                        kicker(ui, "Quick picks", MUTED);
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            let current = self.preview_wasd();
                            for (label, preset) in [
                                ("W A S D", WASD),
                                ("P L ; '", PALS),
                                ("I J K L", IJKL),
                                ("↑ ← ↓ →", ARROWS),
                            ] {
                                if chip(ui, label, complete && current == preset, true).clicked() {
                                    preset_clicked.set(Some(preset));
                                }
                            }
                        });
                        ui.add_space(12.0);
                        tiny(
                            ui,
                            "With P L ; ' the row after the swap reads Q E R T Y U I O [ ] \\ on the top line, and every other typing row flips the same way.",
                        );
                    });
                },
            );
        });

        if let Some(preset) = preset_clicked.get() {
            self.apply_preset(preset);
        }
        if reset_now {
            self.wasd_reset();
        }
        if to_review {
            let ready = self.wasd_error.is_none()
                && array_from_tmp(self.wasd_tmp) == Some(self.config.wasd)
                && validate_wasd_choice(self.config.wasd, &self.config.fn_keys).is_ok();
            if ready {
                self.step = Step::Review;
                self.capture_held = None;
            } else if self.wasd_error.is_none() {
                self.wasd_error = Some("Pick four keys first, or choose a preset.".into());
            }
        }

        // Full-width live preview under the cards.
        ui.add_space(22.0);
        let mirror = build_mirror(
            self.preview_wasd(),
            &self.config.fn_keys,
            &self.config.profile,
        );
        ui.horizontal(|ui| {
            kicker(ui, "Live preview", ORANGE_DEEP);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                meta(ui, "WHITE KEYS STAY · TEAL KEYS MIRROR");
            });
        });
        ui.add_space(10.0);
        let kw = ui.available_width().min(940.0);
        show_keyboard(ui, kw, self.config.profile.form_factor(), &mirror, 0.0);
        ui.add_space(8.0);
        legend(ui);
    }

    fn ui_review(&mut self, ui: &mut Ui) {
        top_line(ui, "STEP 04 / 04 · REVIEW", "NOTHING IS LIVE YET");
        ui.add_space(14.0);
        h1(ui, "Check the flip. Then switch it on.", 48.0);
        ui.add_space(8.0);
        ui.scope(|ui| {
            ui.set_max_width(760.0);
            lead(
                ui,
                "Orange is your new movement home. Teal keys type their partner across the board. Grey keys keep their normal job.",
            );
        });
        ui.add_space(16.0);

        let form = self.config.profile.form_factor();
        let mirror = self.current_mirror();
        let kw = ui.available_width().min(960.0);
        show_keyboard(ui, kw, form, &mirror, 0.0);
        ui.add_space(8.0);
        legend(ui);
        ui.add_space(18.0);

        let mut enable = false;
        let mut back_wasd = false;
        let mut start_over = false;
        let avail = ui.available_width();
        let col_w = ((avail - 24.0) / 3.0).max(150.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(12.0, 0.0);
            // Column 1: detected.
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    quiet_card_frame().show(ui, |ui| {
                        ui.set_width(col_w - 38.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        kicker(ui, "Detected", ORANGE_DEEP);
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(form.title())
                                .font(font_display(30.0))
                                .color(INK),
                        );
                        ui.add_space(4.0);
                        body_text(ui, form.blurb());
                        ui.add_space(8.0);
                        let combos = if self.config.fn_keys.is_empty() {
                            "Fn keys: none learned".to_string()
                        } else {
                            format!(
                                "Fn keys: {}",
                                self.config
                                    .fn_keys
                                    .iter()
                                    .map(|c| format!("{} → {}", c.combo, c.output_label))
                                    .collect::<Vec<_>>()
                                    .join(" · ")
                            )
                        };
                        tiny(ui, &combos);
                    });
                },
            );
            // Column 2: WASD home.
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    quiet_card_frame().show(ui, |ui| {
                        ui.set_width(col_w - 38.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        kicker(ui, "WASD home", ORANGE_DEEP);
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(labels_joined(&self.config.wasd))
                                .font(font_display(30.0))
                                .color(INK),
                        );
                        ui.add_space(4.0);
                        body_text(
                            ui,
                            if self.config.wasd == WASD {
                                "Standard home. Every other typing key flips across the middle."
                            } else {
                                "These four keys type W, A, S and D. Shift stays held while you press them."
                            },
                        );
                    });
                },
            );
            // Column 3: stays put.
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    quiet_card_frame().show(ui, |ui| {
                        ui.set_width(col_w - 38.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        kicker(ui, "Stays put", ORANGE_DEEP);
                        ui.add_space(8.0);
                        body_text(
                            ui,
                            "Enter · Backspace · Tab · Caps Lock · Space · Esc · Shift · Ctrl · Alt · Windows · Menu · Fn · arrows · F-keys · numpad.",
                        );
                        ui.add_space(6.0);
                        tiny(
                            ui,
                            &format!(
                                "{} keys swap. Fn key outputs are never mirrored.",
                                mirror.changed_count()
                            ),
                        );
                    });
                },
            );
        });

        ui.add_space(20.0);
        if let Some((text, color)) = self.notice_view() {
            notice_line(ui, text, color);
            ui.add_space(10.0);
        }
        ui.horizontal_wrapped(|ui| {
            if button_full(ui, "Turn on mirror →", ButtonKind::Primary, true, 232.0, 50.0).clicked() {
                enable = true;
            }
            ui.add_space(8.0);
            if button(ui, "Back to WASD home", ButtonKind::Secondary).clicked() {
                back_wasd = true;
            }
            ui.add_space(8.0);
            if button(ui, "Start over", ButtonKind::Quiet).clicked() {
                start_over = true;
            }
        });
        ui.add_space(12.0);
        tiny(
            ui,
            "The mirror starts as soon as you press the orange button. You can pause it from this window or the tray menu. If a game runs as administrator, run Mirror Key as administrator too.",
        );

        if enable {
            self.finish_setup();
        } else if back_wasd {
            self.step = Step::Wasd;
            self.go_wasd_existing();
        } else if start_over {
            self.reset_everything();
        }
    }

    // ----- Dashboard --------------------------------------------------------

    fn dashboard_ui(&mut self, ui: &mut Ui) {
        if !hook::SUPPORTED {
            ui.add_space(2.0);
            Frame::new()
                .fill(FN_SOFT)
                .stroke(Stroke::new(1.0, FN_INK))
                .corner_radius(CornerRadius::same(2))
                .inner_margin(Margin::symmetric(14, 9))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    tiny(
                        ui,
                        "Preview mode: key capture and the mirror work only on Windows 11. This build shows the full interface.",
                    );
                });
            ui.add_space(14.0);
        }
        top_line(ui, "MIRROR / LIVE", "GLOBAL HOOK · WINDOWS 11");
        ui.add_space(14.0);

        let active = self.config.mirror_active;
        let avail = ui.available_width();
        let toggle_w = 214.0;
        let mut toggle_clicked = false;
        let mut edit_welcome = false;
        let mut edit_wasd = false;

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(
                Vec2::new((avail - toggle_w - 20.0).max(260.0), 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                    ui.add(
                        Label::new(
                            RichText::new(if active {
                                "Mirror is on."
                            } else {
                                "Mirror is paused."
                            })
                            .font(font_display(58.0))
                            .color(INK)
                            .line_height(Some(56.0)),
                        )
                        .selectable(false),
                    );
                    ui.add_space(8.0);
                    let lead_text = if active {
                        format!(
                            "{} now types W A S D. The rest of your typing keys are reversed for the other hand.",
                            labels_joined(&self.config.wasd)
                        )
                    } else if self.config.setup_complete {
                        "Keys type normally again. Your setup is saved, and one click or Ctrl + Alt + M brings it back."
                            .to_string()
                    } else {
                        "Finish setup to switch the mirror on.".to_string()
                    };
                    ui.scope(|ui| {
                        ui.set_max_width(560.0);
                        lead(ui, &lead_text);
                    });
                    ui.add_space(18.0);
                    ui.horizontal_wrapped(|ui| {
                        let label = if active {
                            "Pause mirror"
                        } else {
                            "Turn mirror on"
                        };
                        if button_full(
                            ui,
                            label,
                            if active {
                                ButtonKind::Secondary
                            } else {
                                ButtonKind::Primary
                            },
                            true,
                            200.0,
                            46.0,
                        )
                        .clicked()
                        {
                            toggle_clicked = true;
                        }
                        ui.add_space(6.0);
                        if button(ui, "Change WASD home", ButtonKind::Secondary).clicked() {
                            edit_wasd = true;
                        }
                        ui.add_space(6.0);
                        if button(ui, "Reconfigure", ButtonKind::Quiet).clicked() {
                            edit_welcome = true;
                        }
                    });
                    ui.add_space(12.0);
                    meta(ui, "SHORTCUT · CTRL + ALT + M TOGGLES MIRROR ON / OFF");
                },
            );
            ui.add_space(20.0);
            ui.allocate_ui_with_layout(
                Vec2::new(toggle_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    if status_panel(ui, active, toggle_w).clicked() {
                        toggle_clicked = true;
                    }
                },
            );
        });

        if toggle_clicked {
            self.toggle_mirror();
        }
        if edit_welcome {
            self.start_edit(Step::Welcome);
        }
        if edit_wasd {
            self.start_edit(Step::Wasd);
        }

        ui.add_space(18.0);
        let form = self.config.profile.form_factor();
        let mirror = self.current_mirror();
        let kw = ui.available_width().min(960.0);
        show_keyboard(ui, kw, form, &mirror, 0.0);
        ui.add_space(8.0);
        legend(ui);

        ui.add_space(18.0);
        let avail = ui.available_width();
        let col_w = ((avail - 24.0) / 3.0).max(150.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(12.0, 0.0);
            // Detected
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    quiet_card_frame().show(ui, |ui| {
                        ui.set_width(col_w - 38.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        kicker(ui, "Detected", ORANGE_DEEP);
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(form.title())
                                .font(font_display(28.0))
                                .color(INK),
                        );
                        ui.add_space(4.0);
                        tiny(
                            ui,
                            &format!(
                                "{}  ·  {}  ·  {} Fn key(s) protected",
                                self.config.profile.f_row_label(),
                                self.config.profile.arrows_label(),
                                self.config.fn_keys.len()
                            ),
                        );
                    });
                },
            );
            // Home
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    quiet_card_frame().show(ui, |ui| {
                        ui.set_width(col_w - 38.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        kicker(ui, "WASD home", ORANGE_DEEP);
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(labels_joined(&self.config.wasd))
                                .font(font_display(28.0))
                                .color(INK),
                        );
                        ui.add_space(4.0);
                        tiny(
                            ui,
                            if self.config.wasd == WASD {
                                "Standard home. The rest of the board flips."
                            } else {
                                "Types W A S D. Shift stays held while you press."
                            },
                        );
                    });
                },
            );
            // Swap count
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    quiet_card_frame().show(ui, |ui| {
                        ui.set_width(col_w - 38.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        kicker(ui, "Swapped keys", ORANGE_DEEP);
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!("{} keys", mirror.changed_count()))
                                .font(font_display(28.0))
                                .color(INK),
                        );
                        ui.add_space(4.0);
                        tiny(
                            ui,
                            "Each one swaps back. Enter, Space, Windows and Fn stay put.",
                        );
                    });
                },
            );
        });

        ui.add_space(14.0);
        if let Some((text, color)) = self.notice_view() {
            notice_line(ui, text, color);
            ui.add_space(8.0);
        }
        if let Some(err) = &self.hook_error {
            notice_line(ui, err, ORANGE_DEEP);
            ui.add_space(8.0);
        }
        tiny(
            ui,
            "Closing this window keeps the mirror running in the tray. Press Ctrl + Alt + M in any app to switch between left and right. Right-click the tray icon to pause or quit.",
        );
    }
}

// ---------------------------------------------------------------------------
// Painting helpers
// ---------------------------------------------------------------------------

fn paint_mark(painter: &egui::Painter, rect: egui::Rect) {
    const RADIUS: u8 = 4;
    painter.rect_filled(rect, CornerRadius::same(RADIUS), ORANGE);
    let c = rect.center();
    let h = rect.height();
    // Left arrow pointing right, right arrow pointing left: the mirror mark.
    let tri = |a: Vec2, b: Vec2, d: Vec2| {
        vec![c + a, c + b, c + d]
    };
    painter.add(egui::Shape::convex_polygon(
        tri(Vec2::new(-0.28 * h, -0.20 * h), Vec2::new(-0.28 * h, 0.20 * h), Vec2::new(-0.02 * h, 0.0)),
        INK,
        Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        tri(Vec2::new(0.28 * h, -0.20 * h), Vec2::new(0.28 * h, 0.20 * h), Vec2::new(0.02 * h, 0.0)),
        INK,
        Stroke::NONE,
    ));
}

fn rail_step(ui: &mut Ui, number: &str, title: &str, sub: &str, active: bool, done: bool) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 56.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hovered = response.hovered();
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, CornerRadius::same(2), Color32::from_rgb(0x2D, 0x29, 0x23));
        painter.rect_filled(
            egui::Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
            CornerRadius::same(1),
            ORANGE,
        );
    } else if hovered {
        painter.rect_filled(rect, CornerRadius::same(2), Color32::from_rgb(0x28, 0x24, 0x20));
    }
    let x = rect.left() + 14.0;
    if done && !active {
        painter.circle_filled(Pos2::new(x + 2.0, rect.top() + 20.0), 3.5, ORANGE);
    } else {
        painter.text(
            Pos2::new(x, rect.top() + 19.0),
            Align2::LEFT_CENTER,
            number,
            font_mono_med(11.0),
            if active { ORANGE } else if hovered { RAIL_TEXT } else { RAIL_FAINT },
        );
    }
    painter.text(
        Pos2::new(x + 30.0, rect.top() + 19.0),
        Align2::LEFT_CENTER,
        title,
        font_body_semi(15.0),
        if active { RAIL_TEXT } else if hovered { RAIL_TEXT } else { Color32::from_rgb(0xD6, 0xCD, 0xBF) },
    );
    painter.text(
        Pos2::new(x + 30.0, rect.top() + 38.0),
        Align2::LEFT_CENTER,
        sub,
        font_body(12.0),
        RAIL_MUTED,
    );
    response.clicked()
}

fn rail_stat(ui: &mut Ui, label: &str, value: &str, sub: &str) {
    ui.add(
        Label::new(
            RichText::new(label)
                .font(font_mono_med(10.0))
                .color(RAIL_FAINT),
        )
        .selectable(false),
    );
    ui.add_space(4.0);
    ui.add(
        Label::new(
            RichText::new(value)
                .font(font_display(27.0))
                .color(RAIL_TEXT),
        )
        .selectable(false),
    );
    ui.add_space(2.0);
    ui.add(
        Label::new(
            RichText::new(sub)
                .font(font_body(12.0))
                .color(RAIL_MUTED),
        )
        .selectable(false),
    );
    ui.add_space(14.0);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
    ui.painter().rect_filled(r, 0, RAIL_LINE);
    ui.add_space(14.0);
}

fn top_line(ui: &mut Ui, left: &str, right: &str) {
    ui.horizontal(|ui| {
        kicker(ui, left, ORANGE_DEEP);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            meta(ui, right);
        });
    });
}

fn prompt_header(ui: &mut Ui, left: &str, right: &str, listening: bool) {
    ui.horizontal(|ui| {
        kicker(ui, left, ORANGE_DEEP);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if listening {
                let time = ui.input(|i| i.time);
                meta(ui, right);
                let (r, _) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), Sense::hover());
                lamp(ui.painter(), r.center(), 4.0, ORANGE, time, true);
            } else {
                tag(ui, right, PAPER, INK);
            }
        });
    });
}

fn notice_line(ui: &mut Ui, text: &str, color: Color32) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (r, _) = ui.allocate_exact_size(Vec2::new(8.0, 16.0), Sense::hover());
        ui.painter().circle_filled(r.center(), 3.0, color);
        ui.add(
            Label::new(
                RichText::new(text)
                    .font(font_body_med(13.5))
                    .color(color)
                    .line_height(Some(19.0)),
            )
            .wrap()
            .selectable(false),
        );
    });
}

struct ProbeUi {
    number_text: &'static str,
    title: &'static str,
    keycap: &'static str,
    helper: &'static str,
}

fn probe_info(stage: LayoutStage) -> ProbeUi {
    match stage {
        LayoutStage::Esc => ProbeUi {
            number_text: "PROBE 1 OF 5",
            title: "Press Esc",
            keycap: "Esc",
            helper: "The top-left key. No Fn. If your board has no Esc key, choose “No key here”.",
        },
        LayoutStage::F1 => ProbeUi {
            number_text: "PROBE 2 OF 5",
            title: "Press F1",
            keycap: "F1",
            helper: "Without Fn. On a 60% board there is no F1 here — choose “No key here”.",
        },
        LayoutStage::F1Fn => ProbeUi {
            number_text: "PROBE 2 OF 5",
            title: "Press Fn + 1",
            keycap: "Fn + 1",
            helper: "Hold Fn and press 1. Windows should receive F1. If it does not, skip this probe.",
        },
        LayoutStage::Left => ProbeUi {
            number_text: "PROBE 3 OF 5",
            title: "Press ←",
            keycap: "←",
            helper: "The left arrow key, without Fn. On a 60% board it is usually missing — choose “No key here”.",
        },
        LayoutStage::LeftFn => ProbeUi {
            number_text: "PROBE 3 OF 5",
            title: "Press your Fn arrow",
            keycap: "Fn + ←",
            helper: "Hold Fn and press the key that types ← on your board. It is often one of W A S D or I J K L. Skip if there is none.",
        },
        LayoutStage::Numpad => ProbeUi {
            number_text: "PROBE 4 OF 5",
            title: "Press Numpad 0",
            keycap: "Num 0",
            helper: "The 0 on the far-right number pad. NumLock can be on or off. Skip if there is no number pad.",
        },
        LayoutStage::Print => ProbeUi {
            number_text: "PROBE 5 OF 5",
            title: "Press Print Screen",
            keycap: "PrtSc",
            helper: "Usually near the top right. It separates a 75% board from a TKL one. Not sure? Skip it.",
        },
        LayoutStage::Done => ProbeUi {
            number_text: "",
            title: "",
            keycap: "",
            helper: "",
        },
    }
}

fn keycap_width(label: &str) -> f32 {
    match label.chars().count() {
        0..=2 => 94.0,
        3..=5 => 132.0,
        _ => 176.0,
    }
}

fn probe_finished(stage: LayoutStage, number: usize) -> bool {
    let current = match stage {
        LayoutStage::Esc => 1,
        LayoutStage::F1 | LayoutStage::F1Fn => 2,
        LayoutStage::Left | LayoutStage::LeftFn => 3,
        LayoutStage::Numpad => 4,
        LayoutStage::Print => 5,
        LayoutStage::Done => 6,
    };
    current > number
}

fn knowledge_row(ui: &mut Ui, label: &str, value: &str, _stage: LayoutStage, _n: usize) {
    let y = ui.cursor().top();
    ui.horizontal(|ui| {
        ui.add(
            Label::new(
                RichText::new(label)
                    .font(font_body(14.0))
                    .color(INK_SOFT),
            )
            .selectable(false),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let color = match value {
                "—" => FAINT,
                "Not found" | "Skipped" => MUTED,
                "On Fn layer" => ORANGE_DEEP,
                _ => INK,
            };
            ui.add(
                Label::new(
                    RichText::new(value)
                        .font(font_body_semi(14.0))
                        .color(color),
                )
                .selectable(false),
            );
        });
    });
    ui.add_space(6.0);
    rule(ui);
    ui.add_space(6.0);
    let _ = y;
}

fn slot_box(ui: &mut Ui, target: &str, value: Option<&str>, current: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(72.0, 68.0), Sense::hover());
    let painter = ui.painter();
    let r = rect.shrink(1.0);
    let fill = if current { ORANGE_SOFT } else { CARD };
    let stroke_color = if current {
        INK
    } else if value.is_some() {
        INK_SOFT
    } else {
        HAIRLINE
    };
    painter.rect(
        r,
        CornerRadius::same(3),
        fill,
        Stroke::new(if current { 1.8 } else { 1.2 }, stroke_color),
        StrokeKind::Inside,
    );
    painter.text(
        r.left_top() + Vec2::new(8.0, 6.0),
        Align2::LEFT_TOP,
        target,
        font_mono_med(10.0),
        MUTED,
    );
    match value {
        Some(v) => {
            painter.text(
                r.center() + Vec2::new(0.0, 6.0),
                Align2::CENTER_CENTER,
                v,
                font_body_semi(28.0),
                INK,
            );
        }
        None => {
            painter.text(
                r.center() + Vec2::new(0.0, 6.0),
                Align2::CENTER_CENTER,
                "·",
                font_body_semi(24.0),
                FAINT,
            );
        }
    }
    if current {
        painter.rect_filled(
            egui::Rect::from_min_size(
                Pos2::new(r.left(), r.bottom() + 4.0),
                Vec2::new(r.width(), 3.0),
            ),
            CornerRadius::same(1),
            ORANGE,
        );
    }
}

fn swap_row(ui: &mut Ui, physical: Option<&str>, target: &str, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 44.0), Sense::hover());
    let painter = ui.painter();
    let box_w = 48.0;
    let box_h = 38.0;
    let y = rect.center().y - box_h * 0.5;
    let left = egui::Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(box_w, box_h));
    let right = egui::Rect::from_min_size(
        Pos2::new(rect.right() - box_w, y),
        Vec2::new(box_w, box_h),
    );
    painter.rect(
        left,
        CornerRadius::same(3),
        CARD,
        Stroke::new(1.3, INK_SOFT),
        StrokeKind::Inside,
    );
    painter.text(
        left.center(),
        Align2::CENTER_CENTER,
        physical.unwrap_or("·"),
        font_body_semi(20.0),
        if physical.is_some() { INK } else { FAINT },
    );
    painter.rect(
        right,
        CornerRadius::same(3),
        ORANGE_SOFT,
        Stroke::new(1.3, INK),
        StrokeKind::Inside,
    );
    painter.text(
        right.center(),
        Align2::CENTER_CENTER,
        target,
        font_body_semi(20.0),
        INK,
    );
    painter.text(
        Pos2::new(rect.center().x, rect.center().y),
        Align2::CENTER_CENTER,
        "→",
        font_mono_med(16.0),
        MUTED,
    );
}

fn status_panel(ui: &mut Ui, active: bool, width: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 142.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hovered = response.hovered();
    let painter = ui.painter();
    let face = egui::Rect::from_min_size(rect.min, Vec2::new(width - 4.0, rect.height() - 4.0));
    painter.rect_filled(
        face.translate(Vec2::new(4.0, 4.0)),
        CornerRadius::same(2),
        if active || hovered { ORANGE } else { INK },
    );
    painter.rect(
        face,
        CornerRadius::same(2),
        CARD,
        Stroke::new(1.5, INK),
        StrokeKind::Inside,
    );
    painter.text(
        face.left_top() + Vec2::new(16.0, 14.0),
        Align2::LEFT_TOP,
        "MIRROR",
        font_mono_med(10.5),
        MUTED,
    );
    painter.text(
        face.left_top() + Vec2::new(16.0, 32.0),
        Align2::LEFT_TOP,
        if active { "ON" } else { "PAUSED" },
        font_display(41.0),
        if active { ORANGE_DEEP } else { INK },
    );

    // Toggle track + knob.
    let track = egui::Rect::from_min_size(
        Pos2::new(face.left() + 16.0, face.bottom() - 38.0),
        Vec2::new(54.0, 26.0),
    );
    painter.rect(
        track,
        CornerRadius::same(13),
        if active { ORANGE } else { PAPER_DEEP },
        Stroke::new(1.3, INK),
        StrokeKind::Inside,
    );
    let knob_x = if active {
        track.right() - 13.0
    } else {
        track.left() + 13.0
    };
    painter.circle_filled(
        Pos2::new(knob_x, track.center().y),
        9.0,
        if active { INK } else { MUTED },
    );
    painter.text(
        Pos2::new(track.right() + 9.0, track.center().y),
        Align2::LEFT_CENTER,
        if active { "CLICK TO PAUSE" } else { "CLICK TO START" },
        font_mono_med(8.8),
        MUTED,
    );
    response
}

fn array_from_tmp(tmp: [Option<KeyId>; 4]) -> Option<[KeyId; 4]> {
    Some([tmp[0]?, tmp[1]?, tmp[2]?, tmp[3]?])
}

fn labels_joined(keys: &[KeyId; 4]) -> String {
    keys.iter()
        .map(|k| k.display_label())
        .collect::<Vec<_>>()
        .join(" ")
}

