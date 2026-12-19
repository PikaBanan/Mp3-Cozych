use eframe::egui::{
    self, Align2, CornerRadius, CursorIcon, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2,
    vec2,
};
use eframe::egui::scroll_area::ScrollBarVisibility;

use crate::app::{CozychApp, DragState};
use crate::library::cassettes_word;
use crate::theme::*;

use super::draw_small_button;

impl CozychApp {
    pub(super) fn draw_shelf(&mut self, ui: &mut Ui, ctx: &egui::Context, rect: Rect) {
        let painter = ui.painter().clone();

        // Панель-шкаф
        hard_shadow(&painter, rect, 16, vec2(6.0, 7.0), alpha(OUTLINE, 110));
        painter.rect_filled(rect, CornerRadius::same(16), BROWN);
        painter.rect_stroke(rect, CornerRadius::same(16), Stroke::new(3.0, OUTLINE), StrokeKind::Inside);
        painter.rect_filled(
            Rect::from_min_max(
                pos2(rect.left() + 14.0, rect.top() + 5.0),
                pos2(rect.right() - 14.0, rect.top() + 7.0),
            ),
            CornerRadius::same(1),
            alpha(CREAM, 45),
        );

        // Шапка полки
        painter.text(
            pos2(rect.left() + 16.0, rect.top() + 24.0),
            Align2::LEFT_CENTER,
            "ПОЛКА",
            pixel_font(15.0),
            CREAM,
        );
        let count_text = format!("{} {}", self.tracks.len(), cassettes_word(self.tracks.len()));
        painter.text(
            pos2(rect.left() + 17.0, rect.top() + 43.0),
            Align2::LEFT_CENTER,
            count_text,
            body_font(16.0),
            alpha(CREAM, 195),
        );

        // Кнопка выбора папки
        let folder_btn = Rect::from_min_size(
            pos2(rect.right() - 16.0 - 96.0, rect.top() + 15.0),
            vec2(96.0, 30.0),
        );
        let folder_resp = ui.interact(folder_btn, ui.scope_id().with("pick_folder_btn"), Sense::click());
        draw_small_button(&painter, &folder_resp, folder_btn, CREAM, DARK, "ПАПКА", true);
        if folder_resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        let pick_folder = folder_resp.clicked();

        // Тёмная задняя стенка шкафа
        let list_rect = Rect::from_min_max(
            pos2(rect.left() + 12.0, rect.top() + 58.0),
            pos2(rect.right() - 12.0, rect.bottom() - 32.0),
        );
        painter.rect_filled(list_rect, CornerRadius::same(10), BROWN_DARK);
        painter.rect_stroke(
            list_rect,
            CornerRadius::same(10),
            Stroke::new(2.0, alpha(OUTLINE, 170)),
            StrokeKind::Inside,
        );
        // Пиксельная «текстура» задней стенки
        let grain = alpha(BROWN_LIGHT, 34);
        let mut gy = list_rect.top() + 10.0;
        while gy < list_rect.bottom() - 6.0 {
            let mut gx = list_rect.left() + 10.0 + ((gy as i32 / 10) % 2) as f32 * 7.0;
            while gx < list_rect.right() - 8.0 {
                painter.rect_filled(
                    Rect::from_min_size(pos2(gx, gy), vec2(3.0, 2.0)),
                    CornerRadius::same(0),
                    grain,
                );
                gx += 18.0;
            }
            gy += 14.0;
        }

        if self.tracks.is_empty() {
            self.draw_empty_shelf(&painter, list_rect);
        } else {
            self.draw_shelf_scroll(ui, list_rect);
        }

        // Подвал: какая папка открыта
        let footer = Rect::from_min_max(
            pos2(rect.left() + 12.0, list_rect.bottom() + 1.0),
            pos2(rect.right() - 12.0, rect.bottom() - 4.0),
        );
        let footer_resp = ui.interact(footer, ui.scope_id().with("folder_footer"), Sense::click());
        let fg = if footer_resp.hovered() { CREAM } else { alpha(CREAM, 190) };
        icon_folder(&painter, pos2(footer.left() + 10.0, footer.center().y), 13.0, fg);
        let name = format!("папка: {}", self.folder_name());
        btext_fit(
            &painter,
            pos2(footer.left() + 24.0, footer.center().y),
            Align2::LEFT_CENTER,
            &name,
            16.0,
            fg,
            footer.width() - 90.0,
        );
        ptext(
            &painter,
            pos2(footer.right() - 2.0, footer.center().y),
            Align2::RIGHT_CENTER,
            "→ В ДЕКУ",
            6.5,
            alpha(CREAM, 135),
        );
        if footer_resp.clicked() {
            self.set_toast(format!("папка с музыкой: {}", self.music_dir.display()));
        }

        if pick_folder {
            self.pick_folder();
        }
    }

    fn draw_empty_shelf(&self, painter: &egui::Painter, list_rect: Rect) {
        let cx = list_rect.center().x;
        let cy = list_rect.center().y;

        let card = Rect::from_center_size(pos2(cx, cy - 54.0), vec2(118.0, 75.0));
        draw_cassette(painter, card, cassette_style(0), "", 0.0, 0.35, true);

        painter.text(
            pos2(cx, cy + 4.0),
            Align2::CENTER_CENTER,
            "ПОЛКА ПУСТА",
            pixel_font(12.0),
            CREAM,
        );
        let hint = format!(
            "положи mp3, wav, flac или ogg в папку {}",
            self.folder_name()
        );
        painter.text(
            pos2(cx, cy + 28.0),
            Align2::CENTER_CENTER,
            fit_text(painter, &hint, body_font(17.0), list_rect.width() - 24.0),
            body_font(17.0),
            alpha(CREAM, 200),
        );
        painter.text(
            pos2(cx, cy + 48.0),
            Align2::CENTER_CENTER,
            "или нажми «ПАПКА» и выбери свою",
            body_font(17.0),
            alpha(CREAM, 200),
        );
        painter.text(
            pos2(cx, cy + 74.0),
            Align2::CENTER_CENTER,
            "файлы можно просто перетащить в окно",
            body_font(15.0),
            alpha(CREAM, 140),
        );
    }

    fn draw_shelf_scroll(&mut self, ui: &mut Ui, list_rect: Rect) {
        let content_w = list_rect.width() - 2.0;
        let side_pad = 8.0;
        let col_gap = 10.0;
        let reserve = 14.0; // место под скроллбар
        let card_w = ((content_w - reserve - side_pad * 2.0 - col_gap) / 2.0)
            .floor()
            .max(100.0);
        let card_h = (card_w / 1.58).round();
        let row_h = card_h + 32.0;
        let rows = self.tracks.len().div_ceil(2);

        // Что случилось с кассетами за этот кадр (применяем после отрисовки)
        let mut drag_started: Option<(std::path::PathBuf, egui::Vec2, egui::Vec2)> = None;
        let mut drag_stopped = false;
        let mut activated: Option<usize> = None;

        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(list_rect.shrink(1.0))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );

        egui::ScrollArea::vertical()
            .id_salt("cozych_shelf_scroll")
            .auto_shrink([false, false])
            .scroll_bar_visibility(ScrollBarVisibility::AlwaysVisible)
            .show(&mut child, |ui| {
                ui.set_width(content_w);
                ui.add_space(6.0);

                for row in 0..rows {
                    let (row_rect, _) = ui.allocate_exact_size(vec2(content_w, row_h), Sense::hover());
                    let p = ui.painter().clone();

                    // Деревянная полочка под рядом кассет
                    let plank = Rect::from_min_max(
                        pos2(row_rect.left() + 2.0, row_rect.top() + card_h + 13.0),
                        pos2(row_rect.right() - reserve, row_rect.top() + card_h + 23.0),
                    );
                    let width = row_rect.width();
                    let _ = width;
                    p.rect_filled(plank.translate(vec2(0.0, 3.0)), CornerRadius::same(2), alpha(OUTLINE, 100));
                    p.rect_filled(plank, CornerRadius::same(2), BROWN_LIGHT);
                    p.rect_filled(
                        Rect::from_min_max(plank.min, pos2(plank.right(), plank.top() + 2.0)),
                        CornerRadius::same(1),
                        alpha(CREAM, 55),
                    );
                    p.rect_stroke(
                        plank,
                        CornerRadius::same(2),
                        Stroke::new(1.5, alpha(OUTLINE, 190)),
                        StrokeKind::Inside,
                    );

                    for col in 0..2 {
                        let idx = row * 2 + col;
                        if idx >= self.tracks.len() {
                            break;
                        }
                        let card_rect = Rect::from_min_size(
                            pos2(
                                row_rect.left() + side_pad + col as f32 * (card_w + col_gap),
                                row_rect.top() + 2.0,
                            ),
                            vec2(card_w, card_h),
                        );
                        let path = self.tracks[idx].path.clone();
                        let title = self.tracks[idx].title.clone();
                        let being_dragged = self
                            .dragging
                            .as_ref()
                            .is_some_and(|d| d.path == path);

                        let resp = ui.interact(
                            card_rect,
                            ui.scope_id().with(("cassette", idx)),
                            Sense::click_and_drag(),
                        );

                        if !being_dragged {
                            let lift = if resp.hovered() && self.dragging.is_none() {
                                2.0
                            } else {
                                0.0
                            };
                            let draw_rect = card_rect.translate(vec2(0.0, -lift));
                            let style = cassette_style(idx);
                            draw_cassette(
                                &p,
                                draw_rect,
                                style,
                                &title,
                                self.time * 0.45 + idx as f32 * 0.7,
                                0.35,
                                true,
                            );
                            if resp.hovered() && self.dragging.is_none() {
                                let r = (card_h * 0.085).round() as u8 + 1;
                                p.rect_stroke(
                                    draw_rect.expand(2.0),
                                    CornerRadius::same(r),
                                    Stroke::new(2.0, CREAM),
                                    StrokeKind::Outside,
                                );
                            }
                        } else {
                            // На полке осталась «дырка» от взятой кассеты
                            let r = (card_h * 0.085).round() as u8;
                            p.rect_filled(card_rect, CornerRadius::same(r), alpha(OUTLINE, 70));
                            p.rect_stroke(
                                card_rect,
                                CornerRadius::same(r),
                                Stroke::new(1.5, alpha(CREAM, 85)),
                                StrokeKind::Inside,
                            );
                        }

                        if resp.hovered() && self.dragging.is_none() {
                            ui.ctx().set_cursor_icon(CursorIcon::Grab);
                        }
                        if resp.drag_started() {
                            let pointer = ui
                                .ctx()
                                .input(|i| i.pointer.interact_pos().or(i.pointer.latest_pos()))
                                .unwrap_or(card_rect.center());
                            drag_started = Some((path.clone(), pointer - card_rect.min, card_rect.size()));
                        }
                        if resp.drag_stopped() {
                            drag_stopped = true;
                        }
                        if resp.double_clicked() {
                            activated = Some(idx);
                        }
                    }

                    ui.add_space(6.0);
                }
                ui.add_space(6.0);
            });

        if let Some((path, offset, size)) = drag_started {
            self.dragging = Some(DragState { path, offset, size });
        }
        if drag_stopped {
            if let Some(drag) = self.dragging.take() {
                let over_deck = ui
                    .ctx()
                    .input(|i| i.pointer.latest_pos())
                    .is_some_and(|p| self.deck_drop_rect.contains(p));
                if over_deck {
                    self.insert_path(drag.path, true);
                }
            }
        }
        if let Some(idx) = activated {
            if let Some(track) = self.tracks.get(idx) {
                let path = track.path.clone();
                self.insert_path(path, true);
            }
        }
    }
}
