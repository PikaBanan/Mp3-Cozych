use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

use crate::app::{BtnKind, CozychApp, PlaybackState};
use crate::theme::*;

use super::corner_brackets;

impl CozychApp {
    pub(super) fn draw_deck(&mut self, ui: &mut Ui, ctx: &egui::Context, rect: Rect) {
        let painter = ui.painter().clone();

        // Корпус деки
        hard_shadow(&painter, rect, 18, vec2(6.0, 7.0), alpha(OUTLINE, 115));
        painter.rect_filled(rect, CornerRadius::same(18), TEAL);
        painter.rect_stroke(rect, CornerRadius::same(18), Stroke::new(3.0, OUTLINE), StrokeKind::Inside);
        painter.rect_filled(
            Rect::from_min_max(
                pos2(rect.left() + 16.0, rect.top() + 5.0),
                pos2(rect.right() - 16.0, rect.top() + 7.0),
            ),
            CornerRadius::same(1),
            alpha(CREAM, 55),
        );
        painter.rect_filled(
            Rect::from_min_max(
                pos2(rect.left() + 3.0, rect.bottom() - 13.0),
                pos2(rect.right() - 3.0, rect.bottom() - 3.0),
            ),
            CornerRadius {
                nw: 2,
                ne: 2,
                sw: 13,
                se: 13,
            },
            shade(TEAL, 0.86),
        );

        // Пиксельные заклёпки в углах корпуса
        painter.rect_filled(
            Rect::from_min_size(pos2(rect.left() + 11.0, rect.top() + 12.0), vec2(4.0, 4.0)),
            CornerRadius::same(0),
            alpha(CREAM, 130),
        );
        painter.rect_filled(
            Rect::from_min_size(pos2(rect.right() - 15.0, rect.top() + 12.0), vec2(4.0, 4.0)),
            CornerRadius::same(0),
            alpha(ORANGE, 230),
        );

        let inner = rect.shrink2(vec2(20.0, 18.0));
        let header_h = 68.0;
        let header = Rect::from_min_size(inner.min, vec2(inner.width(), header_h));

        // --- Бренд ---
        let brand_w = (inner.width() * 0.30).clamp(146.0, 196.0);
        let icon_rect = Rect::from_min_size(pos2(header.left(), header.top() + 6.0), vec2(34.0, 22.0));
        draw_cassette_icon(&painter, icon_rect, ORANGE, CREAM);
        painter.text(
            pos2(icon_rect.right() + 9.0, header.top() + 17.0),
            Align2::LEFT_CENTER,
            "КОЗЫЧЬ",
            pixel_font(13.0),
            CREAM,
        );
        btext_fit(
            &painter,
            pos2(header.left(), header.top() + 47.0),
            Align2::LEFT_CENTER,
            "mp3 • кассетная дека",
            17.0,
            alpha(CREAM, 215),
            brand_w - 6.0,
        );

        // --- Экранчик ---
        let display = Rect::from_min_max(pos2(header.left() + brand_w + 8.0, header.top()), header.max);
        let dr = 8u8;
        painter.rect_filled(display.translate(vec2(0.0, 2.5)), CornerRadius::same(dr), alpha(OUTLINE, 150));
        painter.rect_filled(display, CornerRadius::same(dr), DARK);
        painter.rect_stroke(display, CornerRadius::same(dr), Stroke::new(2.5, OUTLINE), StrokeKind::Inside);
        painter.rect_stroke(
            display.shrink(3.5),
            CornerRadius::same(dr - 2),
            Stroke::new(1.0, alpha(CREAM, 20)),
            StrokeKind::Inside,
        );

        let active = self.slot_active();
        let (status_text, status_color) = match (active, self.state) {
            (false, _) => ("ЖДУ КАССЕТУ", alpha(CREAM, 165)),
            (true, PlaybackState::Playing) => ("ИГРАЕТ", TEAL),
            (true, PlaybackState::Paused) => ("ПАУЗА", ORANGE),
            (true, PlaybackState::Stopped) => ("СТОП", alpha(CREAM, 190)),
        };
        let led_c = pos2(display.left() + 15.0, display.top() + 17.0);
        let led_alpha = if active && self.state == PlaybackState::Playing {
            (0.62 + 0.38 * (self.time * 5.0).sin()) * 255.0
        } else if active {
            150.0
        } else {
            80.0
        };
        painter.circle_filled(led_c, 4.5, alpha(status_color, led_alpha.clamp(0.0, 255.0) as u8));
        if active && self.state == PlaybackState::Playing {
            painter.circle_stroke(led_c, 6.5, Stroke::new(1.2, alpha(status_color, 90)));
        }
        ptext(
            &painter,
            pos2(display.left() + 26.0, display.top() + 17.0),
            Align2::LEFT_CENTER,
            status_text,
            8.0,
            status_color,
        );
        ptext(
            &painter,
            pos2(display.right() - 12.0, display.top() + 17.0),
            Align2::RIGHT_CENTER,
            "STEREO",
            7.0,
            alpha(CREAM, 110),
        );

        let (line2, line2_color) = if let Some(toast) = &self.toast {
            (toast.text.clone(), ORANGE)
        } else if let Some(idx) = self.slot_index() {
            (self.tracks[idx].title.clone(), CREAM)
        } else if !self.tracks.is_empty() {
            ("вставь кассету — и поехали".to_owned(), alpha(CREAM, 140))
        } else {
            ("полка пуста — добавь музыку в папку".to_owned(), alpha(CREAM, 140))
        };
        btext_fit(
            &painter,
            pos2(display.left() + 14.0, display.top() + 45.0),
            Align2::LEFT_CENTER,
            &line2,
            23.0,
            line2_color,
            display.width() - 28.0,
        );

        // --- Раскладка по вертикали ---
        let gap = 12.0;
        let progress_h = 30.0;
        let buttons_h = 56.0;
        let bottom_h = 48.0;
        let door_top = header.bottom() + gap;
        let after_door = gap + progress_h + gap + buttons_h + gap + bottom_h;
        let door_h = (inner.bottom() - door_top - after_door).max(120.0);
        let door_rect = Rect::from_min_size(pos2(inner.left(), door_top), vec2(inner.width(), door_h));
        let progress_rect = Rect::from_min_size(pos2(inner.left(), door_rect.bottom() + gap), vec2(inner.width(), progress_h));
        let buttons_rect = Rect::from_min_size(pos2(inner.left(), progress_rect.bottom() + gap), vec2(inner.width(), buttons_h));
        let bottom_rect = Rect::from_min_size(pos2(inner.left(), buttons_rect.bottom() + gap), vec2(inner.width(), bottom_h));

        self.deck_drop_rect = door_rect.expand(12.0);
        let pointer = ctx.input(|i| i.pointer.latest_pos());
        let drop_hover = self.dragging.is_some() && pointer.is_some_and(|p| self.deck_drop_rect.contains(p));

        self.draw_door(&painter, door_rect, drop_hover);
        self.draw_progress(ui, ctx, &painter, progress_rect);
        self.draw_transport(ui, ctx, &painter, buttons_rect);
        self.draw_bottom(ui, ctx, &painter, bottom_rect);
    }

    fn draw_door(&self, painter: &egui::Painter, door_rect: Rect, drop_hover: bool) {
        painter.rect_filled(door_rect.translate(vec2(0.0, 3.0)), CornerRadius::same(12), alpha(OUTLINE, 150));
        painter.rect_filled(door_rect, CornerRadius::same(12), DARK);
        painter.rect_stroke(door_rect, CornerRadius::same(12), Stroke::new(2.5, OUTLINE), StrokeKind::Inside);

        // Верхняя планочка дверцы
        ptext(painter, pos2(door_rect.left() + 14.0, door_rect.top() + 11.0), Align2::LEFT_CENTER, "TAPE", 6.5, alpha(CREAM, 130));
        for i in 0..3 {
            let x = door_rect.left() + 52.0 + i as f32 * 8.0;
            painter.rect_filled(
                Rect::from_min_size(pos2(x, door_rect.top() + 9.0), vec2(4.0, 4.0)),
                CornerRadius::same(0),
                if i == 0 { ORANGE } else { alpha(CREAM, 70) },
            );
        }
        ptext(painter, pos2(door_rect.right() - 14.0, door_rect.top() + 11.0), Align2::RIGHT_CENTER, "AUTO STOP", 6.5, alpha(CREAM, 130));

        let win = Rect::from_min_max(
            pos2(door_rect.left() + 12.0, door_rect.top() + 22.0),
            pos2(door_rect.right() - 12.0, door_rect.bottom() - 12.0),
        );
        painter.rect_filled(win, CornerRadius::same(8), DARK_SOFT);
        painter.rect_stroke(win, CornerRadius::same(8), Stroke::new(2.0, OUTLINE), StrokeKind::Inside);

        // Лёгкая пиксельная сетка стекла
        let dot = alpha(CREAM, 14);
        let mut gy = win.top() + 10.0;
        while gy < win.bottom() - 6.0 {
            let mut gx = win.left() + 10.0;
            while gx < win.right() - 6.0 {
                painter.rect_filled(
                    Rect::from_min_size(pos2(gx, gy), vec2(2.0, 2.0)),
                    CornerRadius::same(0),
                    dot,
                );
                gx += 16.0;
            }
            gy += 16.0;
        }

        if drop_hover {
            painter.rect_filled(win, CornerRadius::same(8), alpha(ORANGE, 24));
            painter.rect_stroke(win.expand(2.0), CornerRadius::same(9), Stroke::new(2.5, ORANGE), StrokeKind::Outside);
        }

        if let Some(idx) = self.slot_index() {
            let style = cassette_style(idx);
            let title = self.tracks[idx].title.clone();
            let ch = (win.height() - 28.0).clamp(64.0, 228.0);
            let cw = ch * 1.58;
            let t = 1.0 - self.insert_anim.clamp(0.0, 1.0);
            let e = 1.0 - (1.0 - t).powi(3);
            let scale = 1.0 + 0.10 * (1.0 - e);
            let base = Rect::from_center_size(win.center(), vec2(cw, ch));
            let c_rect = Rect::from_center_size(
                base.center() + vec2(0.0, -18.0 * (1.0 - e)),
                base.size() * scale,
            );
            draw_cassette(painter, c_rect, style, &title, self.spin, self.progress(), true);

            // Блики стекла поверх кассеты
            let gl = Rect::from_min_max(
                pos2(win.left() + 8.0, win.top() + 7.0),
                pos2(win.left() + win.width() * 0.42, win.top() + 11.0),
            );
            painter.rect_filled(gl, CornerRadius::same(2), alpha(CREAM, 20));
            let gl2 = Rect::from_min_max(
                pos2(win.left() + win.width() * 0.30, win.top() + 7.0),
                pos2(win.left() + win.width() * 0.34, win.top() + win.height() * 0.55),
            );
            painter.rect_filled(gl2, CornerRadius::same(2), alpha(CREAM, 12));
        } else {
            let ch = (win.height() - 34.0).clamp(56.0, 152.0);
            let cw = (ch * 1.58).min((win.width() - 60.0).max(80.0));
            let ph = Rect::from_center_size(win.center() + vec2(0.0, 2.0), vec2(cw, ch));

            if drop_hover {
                painter.rect_filled(ph, CornerRadius::same(7), alpha(ORANGE, 22));
                corner_brackets(painter, ph, 22.0, Stroke::new(3.5, ORANGE));
            } else {
                corner_brackets(painter, ph, 16.0, Stroke::new(2.5, alpha(CREAM, 140)));
            }

            let arrow_col = if drop_hover { ORANGE } else { alpha(CREAM, 185) };
            icon_down_arrow(
                painter,
                pos2(ph.center().x, ph.top() + ph.height() * 0.30),
                (ph.height() * 0.27).clamp(18.0, 32.0),
                arrow_col,
            );

            if drop_hover {
                ptext(painter, pos2(win.center().x, ph.center().y + 16.0), Align2::CENTER_CENTER, "ОТПУСКАЙ!", 15.0, ORANGE);
                btext(painter, pos2(win.center().x, ph.center().y + 38.0), Align2::CENTER_CENTER, "кассета почти на месте", 17.0, alpha(CREAM, 220));
            } else {
                let psize = if ph.width() >= 265.0 { 9.0 } else if ph.width() >= 205.0 { 7.5 } else { 6.0 };
                let l1 = fit_text(painter, "ПЕРЕТАЩИ КАССЕТУ СЮДА", pixel_font(psize), ph.width() - 18.0);
                painter.text(pos2(win.center().x, ph.center().y + 14.0), Align2::CENTER_CENTER, l1, pixel_font(psize), CREAM);
                btext_fit(
                    painter,
                    pos2(win.center().x, ph.center().y + 35.0),
                    Align2::CENTER_CENTER,
                    "или дважды кликни по кассете на полке",
                    16.0,
                    alpha(CREAM, 185),
                    win.width() - 40.0,
                );
            }
        }
    }

    fn draw_progress(&mut self, ui: &mut Ui, ctx: &egui::Context, painter: &egui::Painter, rect: Rect) {
        let has_track = self.slot_active();
        let total = self.total.max(0.0);
        let enabled = has_track && total > 0.1 && self.state != PlaybackState::Stopped;

        let time_w = 54.0;
        let track_rect = Rect::from_min_max(
            pos2(rect.left() + time_w, rect.center().y - 6.0),
            pos2(rect.right() - time_w, rect.center().y + 6.0),
        );
        let hit = Rect::from_min_max(
            pos2(track_rect.left() - 8.0, rect.top()),
            pos2(track_rect.right() + 8.0, rect.bottom()),
        );
        let resp = ui.interact(
            hit,
            ui.scope_id().with("seek_slider"),
            if enabled { Sense::click_and_drag() } else { Sense::hover() },
        );
        if enabled && (resp.dragged() || resp.clicked()) {
            if let Some(p) = resp.interact_pointer_pos() {
                let ratio = ((p.x - track_rect.left()) / track_rect.width().max(1.0)).clamp(0.0, 1.0) as f64;
                self.seek_to(ratio * total);
            }
        }
        if enabled && resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }

        let ratio = if has_track && total > 0.0 {
            (self.pos / total).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let pos_txt = self.seconds_label(if has_track { self.pos.max(0.0) } else { 0.0 });
        let tot_txt = self.seconds_label(total);
        let tcol = alpha(CREAM, if has_track { 230 } else { 110 });
        ptext(painter, pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, &pos_txt, 8.0, tcol);
        ptext(painter, pos2(rect.right(), rect.center().y), Align2::RIGHT_CENTER, &tot_txt, 8.0, tcol);

        // Дорожка
        let bar = Rect::from_center_size(track_rect.center(), vec2(track_rect.width(), 10.0));
        painter.rect_filled(bar.translate(vec2(0.0, 2.0)), CornerRadius::same(3), alpha(OUTLINE, 80));
        painter.rect_filled(bar, CornerRadius::same(3), DARK);
        painter.rect_stroke(bar, CornerRadius::same(3), Stroke::new(1.5, OUTLINE), StrokeKind::Inside);
        let inner_bar = bar.shrink2(vec2(2.0, 2.0));
        if ratio > 0.0 {
            let fw = inner_bar.width() * ratio;
            if fw > 1.0 {
                let fr = Rect::from_min_size(inner_bar.min, vec2(fw.max(2.0), inner_bar.height()));
                painter.rect_filled(fr, CornerRadius::same(2), if enabled { ORANGE } else { alpha(ORANGE, 160) });
                painter.rect_filled(
                    Rect::from_min_max(fr.min, pos2(fr.right(), fr.top() + 2.0)),
                    CornerRadius::same(1),
                    alpha(CREAM, 70),
                );
            }
        }

        // Бегунок
        let knob_c = pos2(bar.left() + 2.0 + (bar.width() - 4.0) * ratio, bar.center().y);
        let pressed = enabled && resp.is_pointer_button_down_on();
        let knob = Rect::from_center_size(knob_c + vec2(0.0, if pressed { 1.5 } else { 0.0 }), vec2(12.0, 20.0));
        painter.rect_filled(knob.translate(vec2(2.0, 3.0)), CornerRadius::same(3), alpha(OUTLINE, 160));
        painter.rect_filled(knob, CornerRadius::same(3), if enabled { CREAM } else { alpha(CREAM, 150) });
        painter.rect_stroke(knob, CornerRadius::same(3), Stroke::new(2.0, OUTLINE), StrokeKind::Inside);
    }

    fn draw_transport(&mut self, ui: &mut Ui, ctx: &egui::Context, painter: &egui::Painter, rect: Rect) {
        let specs: [(BtnKind, f32); 5] = [
            (BtnKind::Prev, 56.0),
            (BtnKind::PlayPause, 88.0),
            (BtnKind::Stop, 56.0),
            (BtnKind::Next, 56.0),
            (BtnKind::Eject, 56.0),
        ];
        let gap = 12.0;
        let total: f32 = specs.iter().map(|s| s.1).sum::<f32>() + gap * 4.0;
        let mut x = rect.center().x - total * 0.5;
        let bh = 50.0;
        let by = rect.top() + 1.0;
        let mut clicked: Option<BtnKind> = None;

        for (kind, bw) in specs {
            let r = Rect::from_min_size(pos2(x, by), vec2(bw, bh));
            x += bw + gap;

            let enabled = match kind {
                BtnKind::Prev | BtnKind::Next => !self.tracks.is_empty(),
                BtnKind::PlayPause => !self.tracks.is_empty() || self.slot_active(),
                BtnKind::Stop => self.slot_active() && self.state != PlaybackState::Stopped,
                BtnKind::Eject => self.slot_active(),
            };
            let resp = ui.interact(
                r,
                ui.scope_id().with(("transport", kind.idx())),
                if enabled { Sense::click() } else { Sense::hover() },
            );
            let hovered = enabled && resp.hovered();
            let pressed = enabled && resp.is_pointer_button_down_on();
            if hovered {
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }

            let base_fill = if kind == BtnKind::PlayPause { ORANGE } else { CREAM };
            let fg = if kind == BtnKind::PlayPause { CREAM } else { DARK };
            let face = r.translate(vec2(0.0, if pressed { 3.0 } else { 0.0 }));

            painter.rect_filled(
                r.translate(if pressed { vec2(2.0, 2.0) } else { vec2(4.0, 5.0) }),
                CornerRadius::same(6),
                alpha(OUTLINE, 150),
            );
            let fill = if !enabled {
                alpha(shade(base_fill, 0.72), 165)
            } else if hovered {
                mix(base_fill, Color32::WHITE, 0.18)
            } else {
                base_fill
            };
            painter.rect_filled(face, CornerRadius::same(6), fill);
            painter.rect_stroke(face, CornerRadius::same(6), Stroke::new(2.5, OUTLINE), StrokeKind::Inside);
            painter.rect_filled(
                Rect::from_min_max(pos2(face.left() + 6.0, face.top() + 3.0), pos2(face.right() - 6.0, face.top() + 5.0)),
                CornerRadius::same(1),
                alpha(CREAM, 70),
            );

            let icon_col = if enabled { fg } else { alpha(fg, 120) };
            let c = face.center();
            let s = if kind == BtnKind::PlayPause { 20.0 } else { 17.5 };
            match kind {
                BtnKind::Prev => icon_prev(painter, c, s, icon_col),
                BtnKind::Next => icon_next(painter, c, s, icon_col),
                BtnKind::Stop => icon_stop(painter, c, s, icon_col),
                BtnKind::Eject => icon_eject(painter, c, s, icon_col),
                BtnKind::PlayPause => {
                    if self.state == PlaybackState::Playing && self.slot_active() {
                        icon_pause(painter, c, s, icon_col);
                    } else {
                        icon_play(painter, c + vec2(1.5, 0.0), s, icon_col);
                    }
                }
            }

            if resp.clicked() && enabled {
                clicked = Some(kind);
            }
        }

        if let Some(kind) = clicked {
            self.on_transport(kind);
        }
    }

    fn draw_bottom(&mut self, ui: &mut Ui, ctx: &egui::Context, painter: &egui::Painter, rect: Rect) {
        // --- VU-метр ---
        let vu_w = (rect.width() * 0.42).clamp(176.0, 238.0);
        let vu_h = rect.height().min(44.0);
        let vu_rect = Rect::from_center_size(pos2(rect.left() + vu_w * 0.5, rect.center().y), vec2(vu_w, vu_h));
        painter.rect_filled(vu_rect.translate(vec2(0.0, 2.0)), CornerRadius::same(6), alpha(OUTLINE, 120));
        painter.rect_filled(vu_rect, CornerRadius::same(6), DARK);
        painter.rect_stroke(vu_rect, CornerRadius::same(6), Stroke::new(2.0, OUTLINE), StrokeKind::Inside);
        ptext(painter, pos2(vu_rect.left() + 10.0, vu_rect.center().y), Align2::LEFT_CENTER, "VU", 6.5, alpha(CREAM, 170));

        let n = 14usize;
        let area_l = vu_rect.left() + 30.0;
        let area_r = vu_rect.right() - 9.0;
        let seg_gap = 2.0;
        let bw = ((area_r - area_l - seg_gap * (n as f32 - 1.0)) / n as f32).clamp(3.0, 8.0);
        let total_w = bw * n as f32 + seg_gap * (n as f32 - 1.0);
        let start_x = (area_l + area_r) * 0.5 - total_w * 0.5;
        let bh = 7.0;
        for (row, level) in [self.vu_l, self.vu_r].into_iter().enumerate() {
            let y = vu_rect.center().y + if row == 0 { -6.5 } else { 6.5 };
            let lit = (level.clamp(0.0, 1.0) * n as f32).round() as usize;
            for i in 0..n {
                let x = start_x + i as f32 * (bw + seg_gap);
                let col = if i < 8 {
                    TEAL
                } else if i < 11 {
                    CREAM
                } else {
                    ORANGE
                };
                let color = if i < lit { col } else { mix(DARK, col, 0.20) };
                painter.rect_filled(
                    Rect::from_min_size(pos2(x, y - bh * 0.5), vec2(bw, bh)),
                    CornerRadius::same(1),
                    color,
                );
            }
        }

        // --- Громкость ---
        let vol_area = Rect::from_min_max(pos2(vu_rect.right() + 14.0, rect.top()), rect.max);
        let vol_resp = ui.interact(vol_area, ui.scope_id().with("volume_slider"), Sense::click_and_drag());
        let icon_c = pos2(vol_area.left() + 10.0, rect.center().y);
        icon_speaker(painter, icon_c, 21.0, CREAM);

        let track = Rect::from_min_max(
            pos2(vol_area.left() + 28.0, rect.center().y - 4.0),
            pos2(vol_area.right() - 42.0, rect.center().y + 4.0),
        );
        if vol_resp.dragged() || vol_resp.clicked() {
            if let Some(p) = vol_resp.interact_pointer_pos() {
                let v = ((p.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0);
                if (v - self.volume).abs() > 0.0005 {
                    self.volume = v;
                    if let Some(engine) = &mut self.audio {
                        engine.set_volume(v);
                    }
                    self.vol_dirty = true;
                }
            }
        }
        if vol_resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }

        painter.rect_filled(track, CornerRadius::same(3), alpha(OUTLINE, 110));
        painter.rect_filled(track.shrink2(vec2(1.5, 1.5)), CornerRadius::same(2), DARK);
        let vol = self.volume.clamp(0.0, 1.0);
        let fill_w = (track.width() - 3.0) * vol;
        if fill_w > 1.0 {
            let fr = Rect::from_min_size(pos2(track.left() + 1.5, track.center().y - 2.5), vec2(fill_w, 5.0));
            painter.rect_filled(fr, CornerRadius::same(2), CREAM);
        }
        let knob_c = pos2(track.left() + 1.5 + (track.width() - 3.0) * vol, track.center().y);
        let pressed = vol_resp.is_pointer_button_down_on();
        let knob = Rect::from_center_size(knob_c + vec2(0.0, if pressed { 1.5 } else { 0.0 }), vec2(10.0, 17.0));
        painter.rect_filled(knob.translate(vec2(2.0, 2.5)), CornerRadius::same(3), alpha(OUTLINE, 150));
        painter.rect_filled(knob, CornerRadius::same(3), ORANGE);
        painter.rect_stroke(knob, CornerRadius::same(3), Stroke::new(2.0, OUTLINE), StrokeKind::Inside);

        let pct = format!("{}%", (vol * 100.0).round() as i32);
        ptext(painter, pos2(vol_area.right(), rect.center().y), Align2::RIGHT_CENTER, &pct, 8.0, alpha(CREAM, 225));

        if self.vol_dirty && !vol_resp.is_pointer_button_down_on() {
            self.save_settings();
            self.vol_dirty = false;
        }
    }
}
