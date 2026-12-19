use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontData, FontFamily, FontId, Painter, Pos2, Rect, Shape,
    Stroke, StrokeKind, Vec2, pos2, vec2,
};

// ---------------------------------------------------------------------------
// Палитра (взята с референса)
// ---------------------------------------------------------------------------
pub const TEAL: Color32 = Color32::from_rgb(0x4A, 0xBA, 0x94);
pub const ORANGE: Color32 = Color32::from_rgb(0xD0, 0x54, 0x2D);
pub const CREAM: Color32 = Color32::from_rgb(0xFF, 0xED, 0xB7);
pub const BROWN: Color32 = Color32::from_rgb(0x68, 0x5B, 0x53);
pub const DARK: Color32 = Color32::from_rgb(0x2B, 0x3A, 0x39);

// Производные оттенки — чтобы было чем рисовать тени, блики и глубину.
pub const OUTLINE: Color32 = Color32::from_rgb(0x1E, 0x29, 0x28);
pub const DARK_SOFT: Color32 = Color32::from_rgb(0x22, 0x30, 0x2F);
pub const BROWN_DARK: Color32 = Color32::from_rgb(0x4E, 0x43, 0x3D);
pub const BROWN_LIGHT: Color32 = Color32::from_rgb(0x8A, 0x78, 0x6C);

pub const FAMILY_PIXEL: &str = "pixel";
pub const FAMILY_BODY: &str = "body";

pub fn pixel_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_PIXEL.into()))
}

pub fn body_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_BODY.into()))
}

pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

pub fn shade(c: Color32, k: f32) -> Color32 {
    let f = |x: u8| (x as f32 * k).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

pub fn full_corner(r: u8) -> CornerRadius {
    CornerRadius::same(r)
}

// ---------------------------------------------------------------------------
// Шрифты и стиль egui
// ---------------------------------------------------------------------------
pub fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        FAMILY_PIXEL.to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/PressStart2P-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        FAMILY_BODY.to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Handjet-Medium.ttf"
        ))),
    );

    // Запасные системные шрифты egui — на случай редких символов.
    let fallback: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    for name in [FAMILY_PIXEL, FAMILY_BODY] {
        let list = fonts
            .families
            .entry(FontFamily::Name(name.into()))
            .or_default();
        list.clear();
        list.push(name.to_owned());
        list.extend(fallback.iter().cloned());
    }

    let prop = fonts.families.entry(FontFamily::Proportional).or_default();
    prop.insert(0, FAMILY_BODY.to_owned());
    prop.push(FAMILY_PIXEL.to_owned());

    let mono = fonts.families.entry(FontFamily::Monospace).or_default();
    mono.insert(0, FAMILY_PIXEL.to_owned());
    mono.push(FAMILY_BODY.to_owned());

    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::light();
    visuals.override_text_color = Some(DARK);
    visuals.panel_fill = CREAM;
    visuals.window_fill = CREAM;
    visuals.extreme_bg_color = DARK;
    // Скроллбары берут цвета из виджетов — делаем их кремовыми на коричневой полке.
    visuals.widgets.inactive.bg_fill = CREAM;
    visuals.widgets.inactive.weak_bg_fill = CREAM;
    visuals.widgets.hovered.bg_fill = ORANGE;
    visuals.widgets.hovered.weak_bg_fill = ORANGE;
    visuals.widgets.active.bg_fill = ORANGE;
    visuals.widgets.active.weak_bg_fill = ORANGE;
    ctx.set_visuals(visuals);
}

// ---------------------------------------------------------------------------
// Текст
// ---------------------------------------------------------------------------
pub fn fit_text(painter: &Painter, text: &str, font: FontId, max_w: f32) -> String {
    if max_w <= 0.0 {
        return String::new();
    }
    let measure = |s: &str| -> f32 {
        painter
            .layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x
    };
    if measure(text) <= max_w {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while chars.len() > 1 {
        chars.pop();
        let candidate = format!("{}…", chars.iter().collect::<String>().trim_end());
        if measure(&candidate) <= max_w {
            return candidate;
        }
    }
    "…".to_owned()
}

/// Подбирает размер шрифта под ширину: сначала аккуратно уменьшает кегль
/// (не мельче `min_size`), и только потом обрезает с многоточием.
pub fn fit_title(
    painter: &Painter,
    text: &str,
    max_size: f32,
    min_size: f32,
    max_w: f32,
) -> (String, FontId) {
    let min_size = min_size.min(max_size);
    let mut size = max_size;
    loop {
        let font = body_font(size);
        let w = painter
            .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x;
        if w <= max_w || size <= min_size + 0.01 {
            if w <= max_w {
                return (text.to_owned(), font);
            }
            let font = body_font(min_size);
            let cut = fit_text(painter, text, font.clone(), max_w);
            return (cut, font);
        }
        size = (size * 0.94).max(min_size);
    }
}

pub fn ptext(painter: &Painter, pos: Pos2, anchor: Align2, text: &str, size: f32, color: Color32) {
    painter.text(pos, anchor, text, pixel_font(size), color);
}

pub fn btext(painter: &Painter, pos: Pos2, anchor: Align2, text: &str, size: f32, color: Color32) {
    painter.text(pos, anchor, text, body_font(size), color);
}

pub fn btext_fit(
    painter: &Painter,
    pos: Pos2,
    anchor: Align2,
    text: &str,
    size: f32,
    color: Color32,
    max_w: f32,
) {
    let s = fit_text(painter, text, body_font(size), max_w);
    painter.text(pos, anchor, s, body_font(size), color);
}

pub fn poly(painter: &Painter, pts: Vec<Pos2>, color: Color32) {
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

// ---------------------------------------------------------------------------
// Кассеты
// ---------------------------------------------------------------------------
#[derive(Clone, Copy)]
pub struct CassetteStyle {
    pub body: Color32,
    pub label_bg: Color32,
    pub label_fg: Color32,
    pub accent: Color32,
}

pub fn cassette_style(i: usize) -> CassetteStyle {
    match i % 8 {
        0 => CassetteStyle {
            body: ORANGE,
            label_bg: CREAM,
            label_fg: DARK,
            accent: TEAL,
        },
        1 => CassetteStyle {
            body: TEAL,
            label_bg: CREAM,
            label_fg: DARK,
            accent: ORANGE,
        },
        2 => CassetteStyle {
            body: CREAM,
            label_bg: DARK,
            label_fg: CREAM,
            accent: ORANGE,
        },
        3 => CassetteStyle {
            body: DARK,
            label_bg: ORANGE,
            label_fg: CREAM,
            accent: TEAL,
        },
        4 => CassetteStyle {
            body: BROWN,
            label_bg: CREAM,
            label_fg: DARK,
            accent: ORANGE,
        },
        5 => CassetteStyle {
            body: shade(TEAL, 0.84),
            label_bg: CREAM,
            label_fg: DARK,
            accent: ORANGE,
        },
        6 => CassetteStyle {
            body: shade(ORANGE, 0.86),
            label_bg: CREAM,
            label_fg: DARK,
            accent: TEAL,
        },
        _ => CassetteStyle {
            body: Color32::from_rgb(0xE7, 0xD5, 0x9C),
            label_bg: BROWN,
            label_fg: CREAM,
            accent: ORANGE,
        },
    }
}

/// Рисует кассету в прямоугольник `rect`. `spin` — угол вращения катушек (рад),
/// `progress` — от 0 до 1 (сколько ленты перемотано вправо).
pub fn draw_cassette(
    painter: &Painter,
    rect: Rect,
    st: CassetteStyle,
    title: &str,
    spin: f32,
    progress: f32,
    with_shadow: bool,
) {
    let w = rect.width();
    let h = rect.height();
    if w < 18.0 || h < 12.0 {
        return;
    }
    let unit = h / 110.0;
    let r = (h * 0.085).clamp(3.0, 14.0) as u8;
    let stroke_w = (unit * 2.1).clamp(1.2, 3.0);
    let cr = full_corner(r);

    if with_shadow {
        let sh = rect.translate(vec2(w * 0.04, h * 0.065));
        painter.rect_filled(sh, cr, alpha(OUTLINE, 150));
    }

    // Корпус
    painter.rect_filled(rect, cr, st.body);

    // Нижняя более тёмная полоса-скос
    let inset = stroke_w;
    let band = Rect::from_min_max(
        pos2(rect.left() + inset, rect.top() + h * 0.805),
        pos2(rect.right() - inset, rect.bottom() - inset),
    );
    let band_r = (r as f32 - inset).max(1.0) as u8;
    painter.rect_filled(
        band,
        CornerRadius {
            nw: 1,
            ne: 1,
            sw: band_r,
            se: band_r,
        },
        shade(st.body, 0.85),
    );

    // Блик по верхнему краю
    let hi = Rect::from_min_max(
        pos2(rect.left() + w * 0.05, rect.top() + h * 0.04),
        pos2(
            rect.right() - w * 0.05,
            rect.top() + h * 0.04 + (2.0 * unit).max(1.0),
        ),
    );
    painter.rect_filled(hi, full_corner(2), alpha(CREAM, 60));

    // Крепёжные винтики по углам
    let screw_r = (h * 0.014).max(1.2);
    for (fx, fy) in [(0.045, 0.13), (0.955, 0.13), (0.05, 0.87), (0.95, 0.87)] {
        let c = pos2(rect.left() + w * fx, rect.top() + h * fy);
        painter.circle_filled(c, screw_r, shade(st.body, 0.58));
        painter.circle_stroke(c, screw_r, Stroke::new((unit * 0.7).max(0.6), alpha(OUTLINE, 160)));
    }

    // Этикетка
    let label = Rect::from_min_max(
        pos2(rect.left() + w * 0.075, rect.top() + h * 0.11),
        pos2(rect.left() + w * 0.715, rect.top() + h * 0.505),
    );
    let label_r = (unit * 3.2).clamp(2.0, 6.0) as u8;
    painter.rect_filled(label, full_corner(label_r), st.label_bg);
    painter.rect_stroke(
        label,
        full_corner(label_r),
        Stroke::new((unit * 1.15).max(0.8), alpha(OUTLINE, 210)),
        StrokeKind::Inside,
    );

    // Заголовок на этикетке
    let pad_x = w * 0.028;
    let title_max = (h * 0.195).clamp(9.0, 42.0);
    let title_min = (title_max * 0.64).max(7.5);
    let (fitted, title_font) = fit_title(
        painter,
        title,
        title_max,
        title_min,
        label.width() - pad_x * 2.0,
    );
    painter.text(
        pos2(label.left() + pad_x, label.top() + label.height() * 0.40),
        Align2::LEFT_CENTER,
        fitted,
        title_font,
        st.label_fg,
    );

    // Нижняя строка этикетки: цветная плашка + подпись
    let sub_y = label.bottom() - label.height() * 0.19;
    let chip_h = (h * 0.036).clamp(2.0, 7.0);
    let chip_w = (w * 0.10).max(6.0);
    painter.rect_filled(
        Rect::from_min_size(
            pos2(label.left() + pad_x, sub_y - chip_h * 0.5),
            vec2(chip_w, chip_h),
        ),
        full_corner(1),
        st.accent,
    );
    let sub_size = (h * 0.112).clamp(8.0, 22.0);
    painter.text(
        pos2(label.left() + pad_x + chip_w + w * 0.018, sub_y),
        Align2::LEFT_CENTER,
        "сторона A",
        body_font(sub_size),
        alpha(st.label_fg, 185),
    );

    // Полоски-акценты справа от этикетки
    let sx0 = rect.left() + w * 0.755;
    let sx1 = rect.left() + w * 0.93;
    let stripe_h = (h * 0.052).max(2.5);
    let sy = rect.top() + h * 0.15;
    painter.rect_filled(
        Rect::from_min_size(pos2(sx0, sy), vec2(sx1 - sx0, stripe_h)),
        full_corner(2),
        st.accent,
    );
    painter.rect_filled(
        Rect::from_min_size(pos2(sx0, sy + stripe_h * 1.75), vec2((sx1 - sx0) * 0.6, stripe_h)),
        full_corner(2),
        alpha(st.label_bg, 200),
    );
    ptext(
        painter,
        pos2(sx0, sy + stripe_h * 4.5),
        Align2::LEFT_CENTER,
        "A",
        (h * 0.085).clamp(6.0, 15.0),
        alpha(st.label_bg, 230),
    );

    // Окошко с катушками
    let win = Rect::from_min_max(
        pos2(rect.left() + w * 0.235, rect.top() + h * 0.565),
        pos2(rect.left() + w * 0.765, rect.top() + h * 0.805),
    );
    let win_r = (h * 0.055).max(2.0) as u8;
    painter.rect_filled(win, full_corner(win_r), Color32::from_rgb(0x1F, 0x2C, 0x2B));
    painter.rect_stroke(
        win,
        full_corner(win_r),
        Stroke::new((unit * 1.3).max(0.8), alpha(OUTLINE, 255)),
        StrokeKind::Inside,
    );

    let wy = win.center().y;
    let lx = rect.left() + w * 0.37;
    let rx = rect.left() + w * 0.63;
    let hub_r = (win.height() * 0.27).max(2.2);
    let max_pack = win.height() * 0.455;
    let p = progress.clamp(0.0, 1.0);
    let pack_l = (max_pack * (0.96 - 0.52 * p)).max(hub_r * 1.12);
    let pack_r = (max_pack * (0.44 + 0.52 * p)).max(hub_r * 1.12);
    let tape_color = Color32::from_rgb(0x5D, 0x4C, 0x42);

    // Лента между катушками
    painter.line_segment(
        [pos2(lx, wy), pos2(rx, wy)],
        Stroke::new((pack_l * 0.52).max(1.2), tape_color),
    );
    painter.circle_filled(pos2(lx, wy), pack_l, tape_color);
    painter.circle_filled(pos2(rx, wy), pack_r, tape_color);
    // Блик на рулонах ленты
    painter.circle_stroke(
        pos2(lx, wy),
        pack_l * 0.72,
        Stroke::new((unit * 0.9).max(0.6), alpha(DARK, 130)),
    );
    painter.circle_stroke(
        pos2(rx, wy),
        pack_r * 0.72,
        Stroke::new((unit * 0.9).max(0.6), alpha(DARK, 130)),
    );

    // Катушки
    for cx in [lx, rx] {
        let c = pos2(cx, wy);
        painter.circle_filled(c, hub_r, CREAM);
        painter.circle_stroke(c, hub_r, Stroke::new((unit * 0.9).max(0.8), OUTLINE));
        let spoke = Stroke::new((unit * 1.0).max(0.8), DARK);
        for k in 0..6 {
            let a = spin + k as f32 * std::f32::consts::TAU / 6.0;
            let d = vec2(a.cos(), a.sin());
            painter.line_segment([c + d * (hub_r * 0.16), c + d * (hub_r * 0.80)], spoke);
        }
        painter.circle_filled(c, (hub_r * 0.24).max(1.0), DARK);
    }

    // Нижний «торец» с отверстиями под головку
    let bot = Rect::from_min_max(
        pos2(rect.left() + w * 0.19, rect.top() + h * 0.85),
        pos2(rect.left() + w * 0.81, rect.top() + h * 0.965),
    );
    painter.rect_filled(
        bot,
        full_corner((unit * 2.4).max(1.5) as u8),
        shade(st.body, 0.72),
    );
    for fx in [0.27, 0.73] {
        painter.circle_filled(
            pos2(rect.left() + w * fx, bot.center().y),
            (bot.height() * 0.17).max(0.9),
            alpha(DARK, 190),
        );
    }

    // Контур корпуса поверх всего
    painter.rect_stroke(
        rect,
        cr,
        Stroke::new(stroke_w, OUTLINE),
        StrokeKind::Inside,
    );
}

/// Маленькая кассета-иконка (для логотипа и заголовка).
pub fn draw_cassette_icon(painter: &Painter, rect: Rect, body: Color32, label: Color32) {
    let r = (rect.height() * 0.18).max(2.0) as u8;
    painter.rect_filled(rect, full_corner(r), body);
    painter.rect_stroke(
        rect,
        full_corner(r),
        Stroke::new(1.5, OUTLINE),
        StrokeKind::Inside,
    );
    let w = rect.width();
    let h = rect.height();
    let lab = Rect::from_min_max(
        pos2(rect.left() + w * 0.10, rect.top() + h * 0.18),
        pos2(rect.right() - w * 0.10, rect.top() + h * 0.56),
    );
    painter.rect_filled(lab, full_corner(1), label);
    let win = Rect::from_min_max(
        pos2(rect.left() + w * 0.20, rect.top() + h * 0.62),
        pos2(rect.right() - w * 0.20, rect.bottom() - h * 0.12),
    );
    painter.rect_filled(win, full_corner(1), DARK);
    let wy = win.center().y;
    for fx in [0.36, 0.64] {
        painter.circle_filled(
            pos2(rect.left() + w * fx, wy),
            (win.height() * 0.30).max(1.0),
            CREAM,
        );
    }
}

// ---------------------------------------------------------------------------
// Пиксельные иконки
// ---------------------------------------------------------------------------
pub fn icon_play(painter: &Painter, c: Pos2, s: f32, color: Color32) {
    poly(
        painter,
        vec![
            pos2(c.x - s * 0.34, c.y - s * 0.5),
            pos2(c.x - s * 0.34, c.y + s * 0.5),
            pos2(c.x + s * 0.5, c.y),
        ],
        color,
    );
}

pub fn icon_pause(painter: &Painter, c: Pos2, s: f32, color: Color32) {
    let bar = s * 0.26;
    let gap = s * 0.18;
    painter.rect_filled(
        Rect::from_min_size(pos2(c.x - gap - bar, c.y - s * 0.5), vec2(bar, s)),
        full_corner(1),
        color,
    );
    painter.rect_filled(
        Rect::from_min_size(pos2(c.x + gap, c.y - s * 0.5), vec2(bar, s)),
        full_corner(1),
        color,
    );
}

pub fn icon_stop(painter: &Painter, c: Pos2, s: f32, color: Color32) {
    let h = s * 0.42;
    painter.rect_filled(
        Rect::from_min_size(pos2(c.x - h, c.y - h), vec2(h * 2.0, h * 2.0)),
        full_corner(2),
        color,
    );
}

pub fn icon_prev(painter: &Painter, c: Pos2, s: f32, color: Color32) {
    let bar_w = s * 0.16;
    painter.rect_filled(
        Rect::from_min_size(pos2(c.x - s * 0.5, c.y - s * 0.48), vec2(bar_w, s * 0.96)),
        full_corner(1),
        color,
    );
    let tri_w = s * 0.36;
    let x_right = c.x + s * 0.5;
    poly(
        painter,
        vec![
            pos2(x_right, c.y - s * 0.48),
            pos2(x_right, c.y + s * 0.48),
            pos2(x_right - tri_w, c.y),
        ],
        color,
    );
    let x_mid = x_right - tri_w + s * 0.05;
    poly(
        painter,
        vec![
            pos2(x_mid, c.y - s * 0.48),
            pos2(x_mid, c.y + s * 0.48),
            pos2(x_mid - tri_w, c.y),
        ],
        color,
    );
}

pub fn icon_next(painter: &Painter, c: Pos2, s: f32, color: Color32) {
    let bar_w = s * 0.16;
    painter.rect_filled(
        Rect::from_min_size(pos2(c.x + s * 0.5 - bar_w, c.y - s * 0.48), vec2(bar_w, s * 0.96)),
        full_corner(1),
        color,
    );
    let tri_w = s * 0.36;
    let x_left = c.x - s * 0.5;
    poly(
        painter,
        vec![
            pos2(x_left, c.y - s * 0.48),
            pos2(x_left, c.y + s * 0.48),
            pos2(x_left + tri_w, c.y),
        ],
        color,
    );
    let x_mid = x_left + tri_w - s * 0.05;
    poly(
        painter,
        vec![
            pos2(x_mid, c.y - s * 0.48),
            pos2(x_mid, c.y + s * 0.48),
            pos2(x_mid + tri_w, c.y),
        ],
        color,
    );
}

pub fn icon_eject(painter: &Painter, c: Pos2, s: f32, color: Color32) {
    poly(
        painter,
        vec![
            pos2(c.x, c.y - s * 0.46),
            pos2(c.x + s * 0.5, c.y + s * 0.14),
            pos2(c.x - s * 0.5, c.y + s * 0.14),
        ],
        color,
    );
    painter.rect_filled(
        Rect::from_min_size(pos2(c.x - s * 0.5, c.y + s * 0.24), vec2(s, s * 0.18)),
        full_corner(1),
        color,
    );
}

pub fn icon_down_arrow(painter: &Painter, c: Pos2, s: f32, color: Color32) {
    // Пиксельная стрелка вниз из квадратиков
    let u = (s / 7.0).round().max(1.0);
    let cells: [(i32, i32); 13] = [
        (-1, -3), (0, -3), (1, -3),
        (-1, -2), (0, -2), (1, -2),
        (0, -1),
        (-1, 0), (0, 0), (1, 0),
        (-2, 1), (0, 1), (2, 1),
    ];
    for (cx, cy) in cells {
        painter.rect_filled(
            Rect::from_min_size(pos2(c.x + cx as f32 * u - u * 0.5, c.y + cy as f32 * u - u * 0.5), vec2(u, u)),
            full_corner(0),
            color,
        );
    }
}

pub fn icon_speaker(painter: &Painter, c: Pos2, s: f32, color: Color32) {
    // корпус динамика
    let body = Rect::from_min_size(pos2(c.x - s * 0.5, c.y - s * 0.2), vec2(s * 0.28, s * 0.4));
    painter.rect_filled(body, full_corner(1), color);
    poly(
        painter,
        vec![
            pos2(c.x - s * 0.26, c.y - s * 0.18),
            pos2(c.x - s * 0.02, c.y - s * 0.5),
            pos2(c.x - s * 0.02, c.y + s * 0.5),
            pos2(c.x - s * 0.26, c.y + s * 0.18),
        ],
        color,
    );
    // звуковые волны
    let wave = Stroke::new((s * 0.085).max(1.4), color);
    painter.add(Shape::line(
        vec![
            pos2(c.x + s * 0.10, c.y - s * 0.18),
            pos2(c.x + s * 0.24, c.y),
            pos2(c.x + s * 0.10, c.y + s * 0.18),
        ],
        wave,
    ));
    painter.add(Shape::line(
        vec![
            pos2(c.x + s * 0.24, c.y - s * 0.36),
            pos2(c.x + s * 0.46, c.y),
            pos2(c.x + s * 0.24, c.y + s * 0.36),
        ],
        wave,
    ));
}

pub fn icon_folder(painter: &Painter, c: Pos2, s: f32, color: Color32) {
    let w = s;
    let h = s * 0.74;
    let x0 = c.x - w * 0.5;
    let y0 = c.y - h * 0.5;
    painter.rect_filled(
        Rect::from_min_size(pos2(x0, y0), vec2(w * 0.45, h * 0.24)),
        CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 },
        color,
    );
    painter.rect_filled(
        Rect::from_min_size(pos2(x0, y0 + h * 0.14), vec2(w, h * 0.86)),
        full_corner(2),
        color,
    );
}

/// Жёсткая «пиксельная» тень под панелью.
pub fn hard_shadow(painter: &Painter, rect: Rect, radius: u8, offset: Vec2, color: Color32) {
    painter.rect_filled(rect.translate(offset), full_corner(radius), color);
}
