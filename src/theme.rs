//! Visual language: warm paper, ink, safety orange and teal.
//! A printed workshop manual, not a dashboard.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId,
    Frame, Label, Margin, Painter, Pos2, Rect, Response, RichText, Sense, Shadow, Stroke, StrokeKind,
    Ui, Vec2,
};
use std::sync::Arc;

// ----- Palette --------------------------------------------------------------

pub const INK: Color32 = Color32::from_rgb(0x21, 0x1E, 0x1A);
pub const INK_SOFT: Color32 = Color32::from_rgb(0x3A, 0x34, 0x2D);
pub const PAPER: Color32 = Color32::from_rgb(0xF2, 0xED, 0xE3);
pub const PAPER_DEEP: Color32 = Color32::from_rgb(0xE7, 0xDF, 0xD1);
pub const CARD: Color32 = Color32::from_rgb(0xFB, 0xF8, 0xF2);
pub const HAIRLINE: Color32 = Color32::from_rgb(0xD3, 0xC9, 0xB9);
pub const MUTED: Color32 = Color32::from_rgb(0x7A, 0x71, 0x63);
pub const FAINT: Color32 = Color32::from_rgb(0x9A, 0x90, 0x80);

pub const ORANGE: Color32 = Color32::from_rgb(0xEC, 0x5A, 0x2A);
pub const ORANGE_HOT: Color32 = Color32::from_rgb(0xFF, 0x6D, 0x38);
pub const ORANGE_DEEP: Color32 = Color32::from_rgb(0xB8, 0x3D, 0x16);
pub const ORANGE_SOFT: Color32 = Color32::from_rgb(0xFA, 0xDD, 0xCB);

pub const TEAL: Color32 = Color32::from_rgb(0x1E, 0x64, 0x69);
pub const TEAL_DEEP: Color32 = Color32::from_rgb(0x14, 0x47, 0x4B);
pub const TEAL_SOFT: Color32 = Color32::from_rgb(0xD6, 0xE6, 0xE1);

pub const FN_SOFT: Color32 = Color32::from_rgb(0xF1, 0xE3, 0xB9);
pub const FN_INK: Color32 = Color32::from_rgb(0x6A, 0x54, 0x1E);
pub const PROTECT: Color32 = Color32::from_rgb(0xE5, 0xDD, 0xCF);
pub const PROTECT_INK: Color32 = Color32::from_rgb(0x72, 0x69, 0x5C);
pub const PROTECT_LIP: Color32 = Color32::from_rgb(0xC2, 0xB7, 0xA5);
pub const KEY_LIP: Color32 = Color32::from_rgb(0x2E, 0x29, 0x23);

pub const RAIL_BG: Color32 = Color32::from_rgb(0x21, 0x1E, 0x1A);
pub const RAIL_TEXT: Color32 = Color32::from_rgb(0xF2, 0xED, 0xE3);
pub const RAIL_MUTED: Color32 = Color32::from_rgb(0x9B, 0x91, 0x82);
pub const RAIL_FAINT: Color32 = Color32::from_rgb(0x5E, 0x56, 0x4B);
pub const RAIL_LINE: Color32 = Color32::from_rgb(0x3A, 0x34, 0x2D);
pub const OK_GREEN: Color32 = Color32::from_rgb(0x5A, 0x9E, 0x6A);

// ----- Fonts ----------------------------------------------------------------

fn arc_family(name: &str) -> FontFamily {
    FontFamily::Name(Arc::<str>::from(name))
}

pub fn font_display(size: f32) -> FontId {
    FontId::new(size, arc_family("display"))
}

pub fn font_display_soft(size: f32) -> FontId {
    FontId::new(size, arc_family("display-soft"))
}

pub fn font_body(size: f32) -> FontId {
    FontId::new(size, arc_family("body"))
}

pub fn font_body_med(size: f32) -> FontId {
    FontId::new(size, arc_family("body-med"))
}

pub fn font_body_semi(size: f32) -> FontId {
    FontId::new(size, arc_family("body-semi"))
}

pub fn font_mono(size: f32) -> FontId {
    FontId::new(size, arc_family("mono"))
}

pub fn font_mono_med(size: f32) -> FontId {
    FontId::new(size, arc_family("mono-med"))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let default_prop = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let default_mono = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add("barlow", include_bytes!("../assets/fonts/Barlow-Regular.ttf"));
    add("barlow-med", include_bytes!("../assets/fonts/Barlow-Medium.ttf"));
    add("barlow-semi", include_bytes!("../assets/fonts/Barlow-SemiBold.ttf"));
    add("plex-mono", include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"));
    add("plex-mono-med", include_bytes!("../assets/fonts/IBMPlexMono-Medium.ttf"));
    add(
        "plex-cond-semi",
        include_bytes!("../assets/fonts/IBMPlexSansCondensed-SemiBold.ttf"),
    );
    add(
        "plex-cond-bold",
        include_bytes!("../assets/fonts/IBMPlexSansCondensed-Bold.ttf"),
    );

    // Each family lists its own weight first, then lighter weights of the
    // same design, then IBM Plex Mono for arrows and dashes (Barlow has no
    // arrow glyphs), and finally egui's built-in fallback fonts.
    let fallback: Vec<String> = default_prop.clone();
    let mut family = |name: &str, primary: &str, rest: &[&str]| {
        let mut list: Vec<String> = vec![primary.to_owned()];
        list.extend(rest.iter().map(|s| (*s).to_owned()));
        list.extend(fallback.iter().cloned());
        fonts.families.insert(arc_family(name), list);
    };
    family("body", "barlow", &["plex-mono"]);
    family("body-med", "barlow-med", &["barlow", "plex-mono"]);
    family(
        "body-semi",
        "barlow-semi",
        &["barlow-med", "barlow", "plex-mono"],
    );
    family("mono", "plex-mono", &["barlow"]);
    family("mono-med", "plex-mono-med", &["plex-mono", "barlow"]);
    family(
        "display",
        "plex-cond-bold",
        &["plex-cond-semi", "plex-cond-bold", "plex-mono", "barlow-semi", "barlow"],
    );
    family(
        "display-soft",
        "plex-cond-semi",
        &["plex-cond-bold", "plex-mono", "barlow-med", "barlow"],
    );

    fonts.families.insert(
        FontFamily::Proportional,
        vec!["barlow".to_owned(), "plex-mono".to_owned()]
            .into_iter()
            .chain(default_prop)
            .collect(),
    );
    fonts.families.insert(
        FontFamily::Monospace,
        vec!["plex-mono".to_owned()]
            .into_iter()
            .chain(default_mono)
            .collect(),
    );

    ctx.set_fonts(fonts);
    ctx.set_theme(egui::ThemePreference::Light);
    ctx.all_styles_mut(|style| {
        style.visuals = egui::Visuals::light();
        style.visuals.panel_fill = PAPER;
        style.visuals.window_fill = PAPER;
        style.visuals.extreme_bg_color = PAPER_DEEP;
        style.visuals.faint_bg_color = CARD;
        style.visuals.override_text_color = Some(INK);
        style.visuals.selection.bg_fill = ORANGE_SOFT;
        style.visuals.selection.stroke = Stroke::new(1.0, INK);
        style.visuals.widgets.noninteractive.bg_fill = PAPER;
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, HAIRLINE);
        style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, INK);
        style.visuals.widgets.inactive.bg_fill = CARD;
        style.visuals.widgets.inactive.weak_bg_fill = CARD;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, INK);
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, INK);
        style.visuals.widgets.inactive.corner_radius = CornerRadius::same(2);
        style.visuals.widgets.hovered.bg_fill = ORANGE_SOFT;
        style.visuals.widgets.hovered.weak_bg_fill = ORANGE_SOFT;
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, INK);
        style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, INK);
        style.visuals.widgets.hovered.corner_radius = CornerRadius::same(2);
        style.visuals.widgets.active.bg_fill = ORANGE;
        style.visuals.widgets.active.weak_bg_fill = ORANGE;
        style.visuals.widgets.active.bg_stroke = Stroke::new(1.0, INK);
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, INK);
        style.visuals.widgets.active.corner_radius = CornerRadius::same(2);
        style.spacing.item_spacing = Vec2::new(10.0, 10.0);
        style.spacing.button_padding = Vec2::new(16.0, 8.0);
        style.spacing.scroll.bar_width = 5.0;
        style.spacing.scroll.floating = false;
        style.text_styles.insert(
            egui::TextStyle::Body,
            font_body(16.0),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            font_body_semi(15.0),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            font_body(13.0),
        );
    });
}

// ----- Small text helpers ---------------------------------------------------

pub fn kicker(ui: &mut Ui, text: &str, color: Color32) -> Response {
    ui.add(
        Label::new(
            RichText::new(text.to_uppercase())
                .font(font_mono_med(11.5))
                .color(color),
        )
        .selectable(false),
    )
}

pub fn h1(ui: &mut Ui, text: &str, size: f32) -> Response {
    ui.add(
        Label::new(
            RichText::new(text)
                .font(font_display(size))
                .color(INK)
                .line_height(Some(size * 0.96)),
        )
        .wrap()
        .selectable(false),
    )
}

pub fn h2(ui: &mut Ui, text: &str, size: f32) -> Response {
    ui.add(
        Label::new(
            RichText::new(text)
                .font(font_display_soft(size))
                .color(INK)
                .line_height(Some(size * 1.0)),
        )
        .wrap()
        .selectable(false),
    )
}

pub fn lead(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Label::new(
            RichText::new(text)
                .font(font_body(16.5))
                .color(INK_SOFT)
                .line_height(Some(24.0)),
        )
        .wrap()
        .selectable(false),
    )
}

pub fn body_text(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Label::new(
            RichText::new(text)
                .font(font_body(14.5))
                .color(INK_SOFT)
                .line_height(Some(21.0)),
        )
        .wrap()
        .selectable(false),
    )
}

pub fn meta(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Label::new(
            RichText::new(text)
                .font(font_mono(11.5))
                .color(MUTED)
                .line_height(Some(17.0)),
        )
        .wrap()
        .selectable(false),
    )
}

pub fn tiny(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Label::new(
            RichText::new(text)
                .font(font_body(12.5))
                .color(MUTED)
                .line_height(Some(17.0)),
        )
        .wrap()
        .selectable(false),
    )
}

pub fn rule(ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0, HAIRLINE);
}

/// A crisp offset-shadow card, like a printed card laid on paper.
pub fn card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.5, INK))
        .corner_radius(CornerRadius::same(2))
        .inner_margin(Margin::same(24))
        .shadow(Shadow {
            offset: [5, 5],
            blur: 0,
            spread: 0,
            color: INK,
        })
}

pub fn quiet_card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, HAIRLINE))
        .corner_radius(CornerRadius::same(2))
        .inner_margin(Margin::same(18))
}

// ----- Custom buttons -------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Quiet,
}

pub fn button(ui: &mut Ui, label: &str, kind: ButtonKind) -> Response {
    button_full(ui, label, kind, true, 0.0, 44.0)
}

pub fn button_enabled(ui: &mut Ui, label: &str, kind: ButtonKind, enabled: bool) -> Response {
    button_full(ui, label, kind, enabled, 0.0, 44.0)
}

pub fn button_full(
    ui: &mut Ui,
    label: &str,
    kind: ButtonKind,
    enabled: bool,
    min_width: f32,
    height: f32,
) -> Response {
    let font = font_body_semi(15.0);
    let measure = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), INK);
    let extra = match kind {
        ButtonKind::Quiet => 18.0,
        _ => 46.0,
    };
    let width = (measure.size().x + extra).max(min_width);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let painter = ui.painter();

    match kind {
        ButtonKind::Quiet => {
            let color = if !enabled {
                FAINT
            } else if hovered {
                ORANGE_DEEP
            } else {
                INK_SOFT
            };
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                font,
                color,
            );
            if hovered {
                let y = rect.center().y + height * 0.5 - 6.0;
                let half = measure.size().x * 0.5;
                painter.line_segment(
                    [
                        Pos2::new(rect.center().x - half, y),
                        Pos2::new(rect.center().x + half, y),
                    ],
                    Stroke::new(1.5, ORANGE_DEEP),
                );
            }
        }
        ButtonKind::Primary | ButtonKind::Secondary => {
            let lift = if pressed {
                2.0
            } else if hovered {
                1.0
            } else {
                3.0
            };
            let face = Rect::from_min_size(rect.min, Vec2::new(rect.width() - 3.0, rect.height() - 3.0));
            let face = face.translate(Vec2::new(lift * 0.33, lift * 0.33));
            let (fill, text_color, stroke_color, shadow_color) = if !enabled {
                (PAPER_DEEP, FAINT, HAIRLINE, HAIRLINE)
            } else {
                match kind {
                    ButtonKind::Primary => {
                        if hovered {
                            (ORANGE_HOT, INK, INK, INK)
                        } else {
                            (ORANGE, INK, INK, INK)
                        }
                    }
                    _ => {
                        if hovered {
                            (INK, PAPER, INK, ORANGE)
                        } else {
                            (CARD, INK, INK, INK)
                        }
                    }
                }
            };
            let shadow_offset = 3.0 - lift + 0.0;
            if enabled {
                let shadow_rect = face.translate(Vec2::new(shadow_offset, shadow_offset));
                painter.rect_filled(shadow_rect, CornerRadius::same(2), shadow_color);
            }
            painter.rect(
                face,
                CornerRadius::same(2),
                fill,
                Stroke::new(1.5, stroke_color),
                StrokeKind::Inside,
            );
            painter.text(face.center(), Align2::CENTER_CENTER, label, font, text_color);
        }
    }
    response
}

/// Small mono toggle used for presets and form-factor overrides.
pub fn chip(ui: &mut Ui, label: &str, selected: bool, enabled: bool) -> Response {
    let font = font_mono_med(12.5);
    let measure = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), INK);
    let width = measure.size().x + 26.0;
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 32.0), sense);
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    let hovered = enabled && response.hovered();
    let (fill, stroke, color) = if !enabled {
        (PAPER_DEEP, HAIRLINE, FAINT)
    } else if selected {
        (INK, INK, PAPER)
    } else if hovered {
        (ORANGE_SOFT, INK, INK)
    } else {
        (CARD, HAIRLINE, INK)
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(2),
        fill,
        Stroke::new(1.0, stroke),
        StrokeKind::Inside,
    );
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, label, font, color);
    response
}

/// Non-interactive tag with a solid background.
pub fn tag(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    let font = font_mono_med(11.0);
    let measure = ui
        .painter()
        .layout_no_wrap(text.to_uppercase(), font.clone(), fg);
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(measure.size().x + 18.0, 24.0),
        Sense::hover(),
    );
    ui.painter().rect_filled(rect, CornerRadius::same(2), bg);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text.to_uppercase(),
        font,
        fg,
    );
    response
}

/// A large standalone keycap for prompts. `keyboard_view` draws the real board.
pub fn prompt_keycap(ui: &mut Ui, label: &str, width: f32, height: f32, accent: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    let depth = 7.0_f32.min(height * 0.16);
    let lip = Rect::from_min_size(rect.min, Vec2::new(width, height));
    painter.rect_filled(lip, CornerRadius::same(8), accent);
    let face = Rect::from_min_size(
        rect.min + Vec2::new(2.0, 2.0),
        Vec2::new(width - 4.0, height - depth - 2.0),
    );
    painter.rect(
        face,
        CornerRadius::same(6),
        CARD,
        Stroke::new(1.5, INK),
        StrokeKind::Inside,
    );
    let font = if label.chars().count() <= 2 {
        font_display(height * 0.46)
    } else {
        font_body_semi((height * 0.28).min((width - 24.0) / (label.chars().count() as f32 * 0.56)))
    };
    painter.text(
        face.center() - Vec2::new(0.0, 1.0),
        Align2::CENTER_CENTER,
        label,
        font,
        INK,
    );
}

/// A small round "listening" lamp, pulsing with time.
pub fn lamp(painter: &Painter, center: Pos2, radius: f32, color: Color32, time: f64, on: bool) {
    if on {
        let phase = ((time * 2.2).sin() * 0.5 + 0.5) as f32;
        let halo = radius + 2.0 + phase * 4.0;
        painter.circle_filled(
            center,
            halo,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), (40.0 * (1.0 - phase)) as u8),
        );
    }
    painter.circle_filled(center, radius, if on { color } else { HAIRLINE });
}
