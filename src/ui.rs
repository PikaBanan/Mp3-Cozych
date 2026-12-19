mod deck;
mod shelf;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, Id, LayerId, Order, Pos2, Rect, Response, Sense,
    Stroke, StrokeKind, Ui, ViewportCommand, pos2, vec2,
};

use crate::app::{CozychApp, PlaybackState};
use crate::theme::*;

pub(super) const TITLEBAR_H: f32 = 40.0;

pub fn draw_ui(app: &mut CozychApp, ui: &mut Ui, ctx: &egui::Context) {
    let screen = ui.max_rect();
    if screen.width() < 50.0 || screen.height() < 50.0 {
        return;
    }

    draw_background(ui.painter(), screen);

    let title_rect = Rect::from_min_size(screen.min, vec2(screen.width(), TITLEBAR_H));
    app.draw_titlebar(ui, ctx, title_rect);

    let content = Rect::from_min_max(
        pos2(screen.left() + 18.0, title_rect.bottom() + 14.0),
        pos2(screen.right() - 18.0, screen.bottom() - 16.0),
    );
    let shelf_w = (content.width() * 0.36).clamp(330.0, 456.0);
    let shelf_rect = Rect::from_min_max(content.min, pos2(content.left() + shelf_w, content.bottom()));
    let deck_rect = Rect::from_min_max(pos2(shelf_rect.right() + 18.0, content.top()), content.max);

    app.draw_shelf(ui, ctx, shelf_rect);
    app.draw_deck(ui, ctx, deck_rect);
    app.draw_drag_ghost(ctx);

    let busy = app.state == PlaybackState::Playing
        || app.dragging.is_some()
        || app.insert_anim > 0.0
        || app.toast.is_some()
        || app.vol_dirty
        || app.vu_l > 0.01
        || app.vu_r > 0.01;
    ctx.request_repaint_after(std::time::Duration::from_millis(if busy { 16 } else { 200 }));
}

fn pixel_plus(painter: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    painter.rect_filled(Rect::from_center_size(c, vec2(s * 3.0, s)), CornerRadius::same(0), color);
    painter.rect_filled(Rect::from_center_size(c, vec2(s, s * 3.0)), CornerRadius::same(0), color);
}

fn draw_background(painter: &egui::Painter, screen: Rect) {
    painter.rect_filled(screen, CornerRadius::same(0), CREAM);

    // Обои в тонкую полосочку
    let stripe = alpha(Color32::from_rgb(0xE4, 0xCC, 0x8B), 70);
    let mut y = screen.top() + 6.0;
    while y < screen.bottom() {
        painter.line_segment(
            [pos2(screen.left(), y), pos2(screen.right(), y)],
            Stroke::new(1.0, stripe),
        );
        y += 8.0;
    }

    // Редкие пиксельные точки-«обои»
    let dot = alpha(TEAL, 60);
    let mut gy = screen.top() + 8.0;
    while gy < screen.bottom() {
        let mut gx = screen.left() + 8.0;
        while gx < screen.right() {
            painter.rect_filled(
                Rect::from_min_size(pos2(gx, gy), vec2(2.0, 2.0)),
                CornerRadius::same(0),
                dot,
            );
            gx += 24.0;
        }
        gy += 24.0;
    }

    // Пиксельные звёздочки по краям
    pixel_plus(painter, pos2(screen.right() - 9.0, screen.bottom() - 8.0), 2.0, alpha(ORANGE, 190));
    pixel_plus(painter, pos2(screen.left() + 9.0, screen.bottom() - 8.0), 2.0, alpha(TEAL, 190));
    pixel_plus(painter, pos2(screen.left() + 9.0, screen.top() + TITLEBAR_H + 7.0), 1.6, alpha(ORANGE, 170));
}

impl CozychApp {
    fn draw_titlebar(&mut self, ui: &mut Ui, ctx: &egui::Context, rect: Rect) {
        let painter = ui.painter().clone();
        painter.rect_filled(rect, CornerRadius::same(0), DARK);
        painter.rect_filled(
            Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max),
            CornerRadius::same(0),
            ORANGE,
        );

        let cy = rect.center().y - 1.0;

        let icon_rect = Rect::from_min_size(pos2(rect.left() + 14.0, cy - 10.0), vec2(30.0, 20.0));
        draw_cassette_icon(&painter, icon_rect, ORANGE, CREAM);

        let title_tr = painter.text(
            pos2(icon_rect.right() + 10.0, cy),
            Align2::LEFT_CENTER,
            "MP3-КОЗЫЧЬ",
            pixel_font(10.5),
            CREAM,
        );
        painter.text(
            pos2(title_tr.right() + 12.0, cy),
            Align2::LEFT_CENTER,
            "кассетная полка",
            body_font(16.0),
            TEAL,
        );

        // Кнопки окна
        let btn_w = 26.0;
        let btn_h = 24.0;
        let close = Rect::from_min_size(
            pos2(rect.right() - 12.0 - btn_w, cy - btn_h * 0.5),
            vec2(btn_w, btn_h),
        );
        let min = Rect::from_min_size(
            pos2(close.left() - 6.0 - btn_w, cy - btn_h * 0.5),
            vec2(btn_w, btn_h),
        );
        let r_close = ui.interact(close, ui.scope_id().with("win_close"), Sense::click());
        let r_min = ui.interact(min, ui.scope_id().with("win_min"), Sense::click());

        for (r, resp, is_close) in [(min, &r_min, false), (close, &r_close, true)] {
            let hovered = resp.hovered();
            let bg = if hovered {
                if is_close { ORANGE } else { TEAL }
            } else {
                alpha(CREAM, 22)
            };
            painter.rect_filled(r, CornerRadius::same(3), bg);
            if is_close {
                let c = r.center();
                for (dx, dy) in [(1.0, 1.0), (1.0, -1.0)] {
                    painter.line_segment(
                        [c - vec2(4.5 * dx, 4.5 * dy), c + vec2(4.5 * dx, 4.5 * dy)],
                        Stroke::new(2.2, CREAM),
                    );
                }
            } else {
                painter.rect_filled(
                    Rect::from_center_size(r.center(), vec2(10.0, 2.2)),
                    CornerRadius::same(1),
                    CREAM,
                );
            }
            if hovered {
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
        }

        // Перетаскивание окна за заголовок
        let drag_rect = Rect::from_min_max(
            pos2(rect.left() + 4.0, rect.top()),
            pos2(min.left() - 8.0, rect.bottom() - 2.0),
        );
        let drag_resp = ui.interact(drag_rect, ui.scope_id().with("title_drag"), Sense::click_and_drag());
        if drag_resp.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }

        if r_close.clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if r_min.clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
    }

    fn draw_drag_ghost(&self, ctx: &egui::Context) {
        let Some(drag) = &self.dragging else {
            return;
        };
        let Some(pointer) = ctx.input(|i| i.pointer.latest_pos()) else {
            return;
        };
        let Some(idx) = self.tracks.iter().position(|t| t.path == drag.path) else {
            return;
        };
        let rect = Rect::from_min_size(pointer - drag.offset, drag.size * 1.05);
        let layer = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("cozych_ghost")));
        draw_cassette(
            &layer,
            rect,
            cassette_style(idx),
            &self.tracks[idx].title,
            self.time * 1.3 + idx as f32,
            0.4,
            true,
        );
        if self.deck_drop_rect.contains(pointer) {
            let r = (drag.size.y * 0.085) as u8 + 3;
            layer.rect_stroke(
                rect.expand(3.0),
                CornerRadius::same(r),
                Stroke::new(2.5, ORANGE),
                StrokeKind::Outside,
            );
        }
        ctx.set_cursor_icon(CursorIcon::Grabbing);
    }
}

/// Маленькая пиксельная кнопка с жёсткой тенью (для полки и т.п.).
pub(super) fn draw_small_button(
    painter: &egui::Painter,
    resp: &Response,
    rect: Rect,
    fill: Color32,
    fg: Color32,
    label: &str,
    folder_icon: bool,
) {
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    let face = rect.translate(vec2(0.0, if pressed { 2.0 } else { 0.0 }));

    painter.rect_filled(rect.translate(vec2(3.0, 4.0)), CornerRadius::same(4), alpha(OUTLINE, 150));
    let bg = if hovered { mix(fill, Color32::WHITE, 0.25) } else { fill };
    painter.rect_filled(face, CornerRadius::same(4), bg);
    painter.rect_stroke(face, CornerRadius::same(4), Stroke::new(2.0, OUTLINE), StrokeKind::Inside);
    painter.rect_filled(
        Rect::from_min_max(pos2(face.left() + 3.0, face.top() + 2.0), pos2(face.right() - 3.0, face.top() + 4.0)),
        CornerRadius::same(1),
        alpha(CREAM, 70),
    );

    let fs = 8.0;
    let fitted = fit_text(painter, label, pixel_font(fs), face.width() - 14.0);
    if folder_icon {
        let tw = painter
            .layout_no_wrap(fitted.clone(), pixel_font(fs), fg)
            .size()
            .x;
        let total = 12.0 + 6.0 + tw;
        let start = face.center().x - total * 0.5;
        icon_folder(painter, pos2(start + 6.0, face.center().y + 0.5), 12.0, fg);
        painter.text(
            pos2(start + 12.0 + 6.0, face.center().y),
            Align2::LEFT_CENTER,
            fitted,
            pixel_font(fs),
            fg,
        );
    } else {
        painter.text(face.center(), Align2::CENTER_CENTER, fitted, pixel_font(fs), fg);
    }
}

/// Уголки-скобки, как в видоискателе (для пустой деки).
pub(super) fn corner_brackets(painter: &egui::Painter, rect: Rect, len: f32, stroke: Stroke) {
    let (l, r, t, b) = (rect.left(), rect.right(), rect.top(), rect.bottom());
    for (corner, hx, vy) in [
        (pos2(l, t), 1.0, 1.0),
        (pos2(r, t), -1.0, 1.0),
        (pos2(l, b), 1.0, -1.0),
        (pos2(r, b), -1.0, -1.0),
    ] {
        painter.line_segment([corner, corner + vec2(len * hx, 0.0)], stroke);
        painter.line_segment([corner, corner + vec2(0.0, len * vy)], stroke);
    }
}
