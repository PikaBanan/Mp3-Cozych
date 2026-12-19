#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod library;
mod theme;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Mp3-Cozych")
            .with_inner_size([1140.0, 700.0])
            .with_min_inner_size([1000.0, 630.0])
            .with_decorations(false)
            .with_resizable(true)
            .with_icon(app_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Mp3-Cozych",
        options,
        Box::new(|cc| Ok(Box::new(app::CozychApp::new(cc)))),
    )
}

/// Пиксельная иконка окна 32×32: оранжевая кассета с кремовой этикеткой.
fn app_icon() -> egui::IconData {
    const W: i32 = 32;
    const H: i32 = 32;
    const OUTLINE: [u8; 3] = [0x1E, 0x29, 0x28];
    const ORANGE: [u8; 3] = [0xD0, 0x54, 0x2D];
    const ORANGE_HI: [u8; 3] = [0xDD, 0x80, 0x58];
    const CREAM: [u8; 3] = [0xFF, 0xED, 0xB7];
    const TEAL: [u8; 3] = [0x4A, 0xBA, 0x94];
    const DARK: [u8; 3] = [0x2B, 0x3A, 0x39];

    let mut rgba = vec![0u8; (W * H * 4) as usize];
    let mut put = |x: i32, y: i32, c: [u8; 3]| {
        if x >= 0 && y >= 0 && x < W && y < H {
            let i = ((y * W + x) * 4) as usize;
            rgba[i] = c[0];
            rgba[i + 1] = c[1];
            rgba[i + 2] = c[2];
            rgba[i + 3] = 255;
        }
    };
    let in_rrect = |x: i32, y: i32, x0: i32, y0: i32, x1: i32, y1: i32, r: i32| -> bool {
        if x < x0 || y < y0 || x > x1 || y > y1 {
            return false;
        }
        let cx = x.clamp(x0 + r, x1 - r);
        let cy = y.clamp(y0 + r, y1 - r);
        (x - cx).pow(2) + (y - cy).pow(2) <= r * r
    };
    let in_circle = |x: i32, y: i32, cx: i32, cy: i32, r2: i32| -> bool {
        (x - cx).pow(2) + (y - cy).pow(2) <= r2
    };

    for y in 0..H {
        for x in 0..W {
            if in_rrect(x, y, 1, 5, 30, 27, 4) {
                put(x, y, OUTLINE);
            }
        }
    }
    for y in 0..H {
        for x in 0..W {
            if in_rrect(x, y, 2, 6, 29, 26, 3) {
                put(x, y, ORANGE);
            }
        }
    }

    // Блик по верхнему краю корпуса
    for x in 6..=25 {
        put(x, 7, ORANGE_HI);
    }

    // Этикетка
    for y in 10..=17 {
        for x in 5..=19 {
            if in_rrect(x, y, 5, 10, 19, 17, 1) {
                put(x, y, CREAM);
            }
        }
    }
    // «Строчки» на этикетке
    for x in 7..=17 {
        put(x, 12, DARK);
    }
    for x in 7..=11 {
        put(x, 14, ORANGE);
        put(x, 15, ORANGE);
    }
    for x in 13..=17 {
        put(x, 14, DARK);
        put(x, 15, DARK);
    }

    // Акценты справа от этикетки
    for x in 21..=27 {
        for y in 11..=12 {
            put(x, y, TEAL);
        }
    }
    for x in 21..=25 {
        put(x, 14, CREAM);
    }

    // Катушки
    for (cx, cy) in [(11, 21), (21, 21)] {
        for y in 15..=27 {
            for x in 5..=27 {
                if in_circle(x, y, cx, cy, 17) {
                    put(x, y, OUTLINE);
                } else if in_circle(x, y, cx, cy, 10) {
                    put(x, y, CREAM);
                } else if in_circle(x, y, cx, cy, 2) {
                    put(x, y, DARK);
                }
            }
        }
    }

    egui::IconData {
        rgba,
        width: W as u32,
        height: H as u32,
    }
}
