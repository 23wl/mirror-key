//! The keyboard drawing. It is a schematic US-QWERTY board built in layout
//! units, so the same drawing fits every form factor and shows the mirror
//! result key by key.

use crate::model::{
    FormFactor, KeyId, Mirror, BACKSPACE, CAPS, CTRL, ENTER, ESC, LALT, LEFT, LWIN, MENU, RIGHT,
    ROW_BOTTOM, ROW_HOME, ROW_NUMBER, ROW_TOP, RSHIFT, RALT, RCTRL, SPACE, TAB, UP, DOWN,
};
use crate::theme::*;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum KStyle {
    Plain,
    Movement,
    Mirrored,
    FnKept,
    Protected,
}

struct Palette {
    fill: Color32,
    lip: Color32,
    text: Color32,
    corner: Color32,
}

fn palette(style: KStyle) -> Palette {
    match style {
        KStyle::Plain => Palette {
            fill: CARD,
            lip: KEY_LIP,
            text: INK,
            corner: MUTED,
        },
        KStyle::Movement => Palette {
            fill: ORANGE,
            lip: ORANGE_DEEP,
            text: INK,
            corner: INK_SOFT,
        },
        KStyle::Mirrored => Palette {
            fill: TEAL_SOFT,
            lip: TEAL,
            text: TEAL_DEEP,
            corner: TEAL,
        },
        KStyle::FnKept => Palette {
            fill: FN_SOFT,
            lip: Color32::from_rgb(0xBD, 0xA4, 0x62),
            text: FN_INK,
            corner: FN_INK,
        },
        KStyle::Protected => Palette {
            fill: PROTECT,
            lip: PROTECT_LIP,
            text: PROTECT_INK,
            corner: PROTECT_INK,
        },
    }
}

fn special_style(key: KeyId, mirror: &Mirror) -> KStyle {
    if mirror.is_movement(key) {
        KStyle::Movement
    } else if mirror.is_mapped(key) && !is_plain_row_key(key) {
        KStyle::Movement
    } else {
        KStyle::Protected
    }
}

fn is_plain_row_key(key: KeyId) -> bool {
    ROW_NUMBER.contains(&key)
        || ROW_TOP.contains(&key)
        || ROW_HOME.contains(&key)
        || ROW_BOTTOM.contains(&key)
}

fn typing_style(key: KeyId, mirror: &Mirror) -> KStyle {
    if mirror.is_movement(key) {
        KStyle::Movement
    } else if mirror.is_mapped(key) {
        KStyle::Mirrored
    } else if mirror.is_fn_protected(key) {
        KStyle::FnKept
    } else {
        KStyle::Plain
    }
}

fn draw_arrow(painter: &Painter, center: Pos2, size: f32, label: &str, color: Color32) {
    let stroke = Stroke::new((size * 0.17).clamp(1.5, 3.2), color);
    let h = size * 0.5;
    let (from, to) = match label {
        "←" => (center + Vec2::new(h, 0.0), center - Vec2::new(h, 0.0)),
        "→" => (center - Vec2::new(h, 0.0), center + Vec2::new(h, 0.0)),
        "↑" => (center + Vec2::new(0.0, h), center - Vec2::new(0.0, h)),
        _ => (center - Vec2::new(0.0, h), center + Vec2::new(0.0, h)),
    };
    let dir = (to - from).normalized();
    let side = Vec2::new(-dir.y, dir.x);
    let back = to - dir * (h * 0.62);
    painter.line_segment([from, to], stroke);
    painter.line_segment([to, back + side * (h * 0.52)], stroke);
    painter.line_segment([to, back - side * (h * 0.52)], stroke);
}

/// Paint one key inside `rect`. `big` is what the key types after the mirror;
/// `small` is the physical label shown in the top-left corner when it differs.
#[allow(clippy::too_many_arguments)]
fn paint_key(
    painter: &Painter,
    rect: Rect,
    big: &str,
    small: Option<&str>,
    fn_badge: bool,
    style: KStyle,
    hovered: bool,
    f_key: bool,
) {
    let pal = palette(style);
    let rect = if hovered {
        rect.translate(Vec2::new(0.0, -1.5))
    } else {
        rect
    };
    let radius = (rect.height() * 0.11).clamp(2.5, 6.0).round() as u8;
    let lip = rect;
    painter.rect_filled(lip, CornerRadius::same(radius), pal.lip);

    let depth = (rect.height() * 0.105).clamp(2.0, 5.5);
    let face = Rect::from_min_max(
        rect.min + Vec2::new(1.0, 1.0),
        Pos2::new(rect.max.x - 1.0, rect.max.y - depth),
    );
    if face.width() <= 1.0 || face.height() <= 1.0 {
        return;
    }
    painter.rect_filled(
        face,
        CornerRadius::same(radius.saturating_sub(1)),
        pal.fill,
    );
    if hovered {
        painter.rect_stroke(
            rect,
            CornerRadius::same(radius),
            Stroke::new(1.5, pal.text),
            egui::StrokeKind::Inside,
        );
    }

    let n = big.chars().count();
    let is_arrow = matches!(big, "←" | "→" | "↑" | "↓");
    let f_scale = if f_key { 0.86 } else { 1.0 };

    if is_arrow {
        draw_arrow(
            painter,
            face.center() - Vec2::new(0.0, face.height() * 0.02),
            (face.height() * 0.36).clamp(7.0, 22.0),
            big,
            pal.text,
        );
    } else if n <= 2 {
        // Letters, digits and punctuation: bold and centred.
        let size = (face.height() * 0.43 * f_scale)
            .min(face.width() * 0.52 / (n as f32 * 0.56).max(0.6))
            .clamp(8.0, 25.0);
        let font = if big == "Fn" {
            font_body_semi(size * 0.92)
        } else {
            font_body_semi(size)
        };
        painter.text(
            face.center() - Vec2::new(0.0, face.height() * 0.02),
            Align2::CENTER_CENTER,
            big,
            font,
            pal.text,
        );
    } else {
        // Words such as Enter, Backspace or Num Enter.
        let size = (face.height() * 0.30 * f_scale)
            .min((face.width() - 8.0) / (n as f32 * 0.57))
            .clamp(7.0, 13.5);
        painter.text(
            face.center() - Vec2::new(0.0, face.height() * 0.02),
            Align2::CENTER_CENTER,
            big,
            font_body_med(size),
            pal.text,
        );
    }

    // Physical label in the corner, only when the key changed.
    if let Some(small) = small {
        let size = (face.height() * 0.19).clamp(7.5, 11.0);
        painter.text(
            face.left_top() + Vec2::new(4.0, 2.5),
            Align2::LEFT_TOP,
            small,
            font_mono_med(size),
            pal.corner,
        );
    }
    if fn_badge {
        let size = (face.height() * 0.18).clamp(7.0, 10.5);
        painter.text(
            face.right_top() + Vec2::new(-4.0, 2.5),
            Align2::RIGHT_TOP,
            "FN",
            font_mono_med(size),
            if style == KStyle::FnKept {
                FN_INK
            } else {
                ORANGE_DEEP
            },
        );
    }
}

struct Ctx<'a> {
    painter: &'a Painter,
    mirror: &'a Mirror,
    pointer: Option<Pos2>,
    key_w: f32,
    key_h: f32,
    row_gap: f32,
    gap: f32,
    left: f32,
    top: f32,
}

impl<'a> Ctx<'a> {
    fn cell(&self, col: f32, row: f32, w_units: f32, row_span: f32) -> Rect {
        let x = self.left + col * self.key_w;
        let y = self.top + row * (self.key_h + self.row_gap);
        let w = w_units * self.key_w - self.gap;
        let h = row_span * self.key_h + (row_span - 1.0) * self.row_gap - self.gap;
        Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h))
    }

    fn hovered(&self, rect: Rect) -> bool {
        self.pointer.map(|p| rect.contains(p)).unwrap_or(false)
    }

    /// A key from the typing rows. Its label follows the mirror.
    fn typing(&self, key: KeyId, col: f32, row: f32, w_units: f32) {
        let rect = self.cell(col, row, w_units, 1.0);
        let hovered = self.hovered(rect);
        let style = typing_style(key, self.mirror);
        let target = self.mirror.output(key);
        let mapped = target != key;
        let big = target.display_label();
        let small = if mapped { Some(key.label()) } else { None };
        let fn_badge = style == KStyle::FnKept
            || (self.mirror.is_fn_protected(key) && style != KStyle::Movement);
        paint_key(
            self.painter,
            rect,
            &big,
            small,
            fn_badge,
            style,
            hovered,
            false,
        );
    }

    /// A key outside the typing rows (modifiers, Enter, arrows, numpad...).
    /// It stays protected unless the user picked it as part of the WASD home.
    fn special(&self, key: Option<KeyId>, label: &str, col: f32, row: f32, w_units: f32, row_span: f32, f_key: bool) {
        let rect = self.cell(col, row, w_units, row_span);
        let hovered = self.hovered(rect);
        if let Some(key) = key {
            let style = special_style(key, self.mirror);
            if style == KStyle::Movement {
                let target = self.mirror.output(key);
                let big = target.display_label();
                let small = if target != key { Some(key.label()) } else { None };
                paint_key(
                    self.painter,
                    rect,
                    &big,
                    small,
                    false,
                    KStyle::Movement,
                    hovered,
                    f_key,
                );
                return;
            }
            let fn_badge = self.mirror.is_fn_protected(key);
            let style = if label == "Fn" { KStyle::FnKept } else { KStyle::Protected };
            paint_key(
                self.painter,
                rect,
                label,
                None,
                fn_badge && label != "Fn",
                style,
                hovered,
                f_key,
            );
        } else {
            let style = if label == "Fn" { KStyle::FnKept } else { KStyle::Protected };
            paint_key(self.painter, rect, label, None, false, style, hovered, f_key);
        }
    }
}

/// Draw the keyboard. Returns the response for the whole drawing.
pub fn show_keyboard(
    ui: &mut Ui,
    width: f32,
    form: FormFactor,
    mirror: &Mirror,
    time: f64,
) -> Response {
    let frow = matches!(form, FormFactor::Compact75 | FormFactor::TenKeyless | FormFactor::FullSize);
    let pad = match form {
        FormFactor::Compact60 => 0.0,
        _ => 3.0,
    };
    let pad_gap = match form {
        FormFactor::Compact60 => 0.0,
        FormFactor::Compact65 => 0.35,
        _ => 0.5,
    };
    let numpad = if form == FormFactor::FullSize { 4.0 } else { 0.0 };
    let num_gap = if form == FormFactor::FullSize { 0.35 } else { 0.0 };
    let total_units = 15.0 + pad_gap + pad + num_gap + numpad;

    let width = width.max(320.0);
    let unit = width / total_units;
    let gap = (unit * 0.105).clamp(2.0, 6.0);
    let key_w = unit;
    let key_h = (unit * 0.93).clamp(24.0, 58.0);
    let row_gap = (unit * 0.125).clamp(3.0, 7.0);
    let f_h = if frow { key_h * 0.70 } else { 0.0 };
    let f_gap = if frow { row_gap * 1.25 } else { 0.0 };
    let total_h = f_h + f_gap + 5.0 * key_h + 4.0 * row_gap;

    let (area, response) = ui.allocate_exact_size(Vec2::new(width, total_h), Sense::hover());
    let painter = ui.painter_at(area);
    let ctx = Ctx {
        painter: &painter,
        mirror,
        pointer: response.hover_pos(),
        key_w,
        key_h,
        row_gap,
        gap,
        left: area.left(),
        top: area.top() + f_h + f_gap,
    };

    // ---- Function row ------------------------------------------------------
    if frow {
        let cell_h = f_h;
        let rect_at = |col: f32, w_units: f32| {
            Rect::from_min_size(
                Pos2::new(area.left() + col * key_w, area.top()),
                Vec2::new(w_units * key_w - gap, cell_h - gap * 0.5),
            )
        };
        let draw_f = |key: Option<KeyId>, label: &str, col: f32, w_units: f32| {
            let rect = rect_at(col, w_units);
            let hovered = ctx.hovered(rect);
            let fn_badge = key
                .map(|k| mirror.is_fn_protected(k))
                .unwrap_or(false);
            paint_key(
                &painter,
                rect,
                label,
                None,
                fn_badge,
                KStyle::Protected,
                hovered,
                true,
            );
        };
        draw_f(Some(ESC), "Esc", 0.0, 1.0);
        let fkeys: [KeyId; 12] = [
            KeyId::plain(0x3B),
            KeyId::plain(0x3C),
            KeyId::plain(0x3D),
            KeyId::plain(0x3E),
            KeyId::plain(0x3F),
            KeyId::plain(0x40),
            KeyId::plain(0x41),
            KeyId::plain(0x42),
            KeyId::plain(0x43),
            KeyId::plain(0x44),
            KeyId::plain(0x57),
            KeyId::plain(0x58),
        ];
        for (i, key) in fkeys.iter().enumerate() {
            draw_f(Some(*key), key.label(), 2.0 + i as f32, 1.0);
        }
        if matches!(form, FormFactor::TenKeyless | FormFactor::FullSize) {
            let p0 = 15.0 + 0.5;
            draw_f(Some(KeyId::ext(0x37)), "PrtSc", p0, 1.0);
            draw_f(Some(KeyId::plain(0x46)), "Scroll", p0 + 1.0, 1.0);
            draw_f(None, "Pause", p0 + 2.0, 1.0);
        }
    }

    // ---- Number row --------------------------------------------------------
    for (i, key) in ROW_NUMBER.iter().enumerate() {
        ctx.typing(*key, i as f32, 0.0, 1.0);
    }
    ctx.special(Some(BACKSPACE), "Backspace", 13.0, 0.0, 2.0, 1.0, false);

    // ---- QWERTY row --------------------------------------------------------
    ctx.special(Some(TAB), "Tab", 0.0, 1.0, 1.5, 1.0, false);
    for (i, key) in ROW_TOP[..12].iter().enumerate() {
        ctx.typing(*key, 1.5 + i as f32, 1.0, 1.0);
    }
    ctx.typing(ROW_TOP[12], 13.5, 1.0, 1.5);

    // ---- Home row ----------------------------------------------------------
    ctx.special(Some(CAPS), "Caps", 0.0, 2.0, 1.75, 1.0, false);
    for (i, key) in ROW_HOME.iter().enumerate() {
        ctx.typing(*key, 1.75 + i as f32, 2.0, 1.0);
    }
    ctx.special(Some(ENTER), "Enter", 12.75, 2.0, 2.25, 1.0, false);

    // ---- Bottom letter row -------------------------------------------------
    ctx.special(Some(RSHIFT), "Shift", 0.0, 3.0, 2.25, 1.0, false);
    for (i, key) in ROW_BOTTOM.iter().enumerate() {
        ctx.typing(*key, 2.25 + i as f32, 3.0, 1.0);
    }
    ctx.special(Some(RSHIFT), "Shift", 12.25, 3.0, 2.75, 1.0, false);

    // ---- Space row ---------------------------------------------------------
    ctx.special(Some(CTRL), "Ctrl", 0.0, 4.0, 1.25, 1.0, false);
    ctx.special(Some(LWIN), "Win", 1.25, 4.0, 1.25, 1.0, false);
    ctx.special(Some(LALT), "Alt", 2.5, 4.0, 1.25, 1.0, false);
    ctx.special(Some(SPACE), "Space", 3.75, 4.0, 6.25, 1.0, false);
    ctx.special(Some(RALT), "Alt", 10.0, 4.0, 1.25, 1.0, false);
    ctx.special(None, "Fn", 11.25, 4.0, 1.25, 1.0, false);
    ctx.special(Some(MENU), "Menu", 12.5, 4.0, 1.25, 1.0, false);
    ctx.special(Some(RCTRL), "Ctrl", 13.75, 4.0, 1.25, 1.0, false);

    // ---- Right pads --------------------------------------------------------
    let pad0 = 15.0 + pad_gap;
    if form != FormFactor::Compact60 {
        // Arrow cluster sits in the bottom two rows of the pad.
        ctx.special(Some(UP), "↑", pad0 + 1.0, 2.0, 1.0, 1.0, false);
        ctx.special(Some(LEFT), "←", pad0, 3.0, 1.0, 1.0, false);
        ctx.special(Some(DOWN), "↓", pad0 + 1.0, 3.0, 1.0, 1.0, false);
        ctx.special(Some(RIGHT), "→", pad0 + 2.0, 3.0, 1.0, 1.0, false);
    }
    match form {
        FormFactor::Compact65 => {
            ctx.special(Some(KeyId::ext(0x53)), "Del", pad0 + 2.0, 0.0, 1.0, 1.0, false);
            ctx.special(Some(KeyId::ext(0x52)), "Ins", pad0 + 2.0, 1.0, 1.0, 1.0, false);
        }
        FormFactor::Compact75 | FormFactor::TenKeyless | FormFactor::FullSize => {
            // Six navigation keys, two rows of three.
            ctx.special(Some(KeyId::ext(0x52)), "Ins", pad0, 0.0, 1.0, 1.0, false);
            ctx.special(Some(KeyId::ext(0x47)), "Home", pad0 + 1.0, 0.0, 1.0, 1.0, false);
            ctx.special(Some(KeyId::ext(0x49)), "PgUp", pad0 + 2.0, 0.0, 1.0, 1.0, false);
            ctx.special(Some(KeyId::ext(0x53)), "Del", pad0, 1.0, 1.0, 1.0, false);
            ctx.special(Some(KeyId::ext(0x4F)), "End", pad0 + 1.0, 1.0, 1.0, 1.0, false);
            ctx.special(Some(KeyId::ext(0x51)), "PgDn", pad0 + 2.0, 1.0, 1.0, 1.0, false);
        }
        _ => {}
    }

    if form == FormFactor::FullSize {
        let n0 = 15.0 + 0.5 + 3.0 + 0.35;
        // Row 0: NumLock / * -.
        ctx.special(Some(KeyId::plain(0x45)), "NumLock", n0, 0.0, 1.0, 1.0, false);
        ctx.special(None, "Num /", n0 + 1.0, 0.0, 1.0, 1.0, false);
        ctx.special(Some(KeyId::plain(0x37)), "Num *", n0 + 2.0, 0.0, 1.0, 1.0, false);
        ctx.special(Some(KeyId::plain(0x4A)), "Num -", n0 + 3.0, 0.0, 1.0, 1.0, false);
        // Digits 7 8 9 and the tall plus key.
        ctx.special(Some(KeyId::plain(0x47)), "Num 7", n0, 1.0, 1.0, 1.0, false);
        ctx.special(Some(KeyId::plain(0x48)), "Num 8", n0 + 1.0, 1.0, 1.0, 1.0, false);
        ctx.special(Some(KeyId::plain(0x49)), "Num 9", n0 + 2.0, 1.0, 1.0, 1.0, false);
        ctx.special(Some(KeyId::plain(0x4E)), "Num +", n0 + 3.0, 1.0, 1.0, 2.0, false);
        // Digits 4 5 6.
        ctx.special(Some(KeyId::plain(0x4B)), "Num 4", n0, 2.0, 1.0, 1.0, false);
        ctx.special(Some(KeyId::plain(0x4C)), "Num 5", n0 + 1.0, 2.0, 1.0, 1.0, false);
        ctx.special(Some(KeyId::plain(0x4D)), "Num 6", n0 + 2.0, 2.0, 1.0, 1.0, false);
        // Digits 1 2 3 and the tall Enter key.
        ctx.special(Some(KeyId::plain(0x4F)), "Num 1", n0, 3.0, 1.0, 1.0, false);
        ctx.special(Some(KeyId::plain(0x50)), "Num 2", n0 + 1.0, 3.0, 1.0, 1.0, false);
        ctx.special(Some(KeyId::plain(0x51)), "Num 3", n0 + 2.0, 3.0, 1.0, 1.0, false);
        ctx.special(Some(KeyId::ext(0x1C)), "Num Enter", n0 + 3.0, 3.0, 1.0, 2.0, false);
        // Wide 0, dot, Enter continues.
        ctx.special(Some(KeyId::plain(0x52)), "Num 0", n0, 4.0, 2.0, 1.0, false);
        ctx.special(Some(KeyId::plain(0x53)), "Num .", n0 + 2.0, 4.0, 1.0, 1.0, false);
    }

    // A tiny time-based wink would be noise here; keep the drawing still.
    let _ = time;
    response
}

/// Three-swatch legend used under the drawing.
pub fn legend(ui: &mut Ui) {
    let items: [(&str, KStyle); 4] = [
        ("WASD home", KStyle::Movement),
        ("Mirrored", KStyle::Mirrored),
        ("Fn key · kept", KStyle::FnKept),
        ("Protected", KStyle::Protected),
    ];
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(18.0, 6.0);
        for (label, style) in items {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), Sense::hover());
            let r = Rect::from_min_size(rect.min + Vec2::new(0.0, 1.0), Vec2::new(13.0, 12.0));
            let pal = palette(style);
            ui.painter().rect_filled(r, CornerRadius::same(2), pal.lip);
            ui.painter().rect_filled(
                r.shrink(1.0),
                CornerRadius::same(2),
                pal.fill,
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(label)
                        .font(font_mono(11.0))
                        .color(MUTED),
                )
                .selectable(false),
            );
        }
    });
}
