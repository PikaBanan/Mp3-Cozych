use std::fs;
use std::path::PathBuf;

use eframe::egui::{self, Key, Rect};

use crate::audio::AudioEngine;
use crate::library::{
    cassettes_word, collect_audio, default_music_dir, folder_signature, fmt_time, is_audio_path,
    load_settings, pretty_title, save_settings, settings_file, Track,
};
use crate::theme;
use crate::ui;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlaybackState {
    Stopped,
    Playing,
    Paused,
}

#[derive(Clone)]
pub struct DragState {
    pub path: PathBuf,
    pub offset: egui::Vec2,
    pub size: egui::Vec2,
}

pub struct Toast {
    pub text: String,
    pub ttl: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Prev,
    PlayPause,
    Stop,
    Next,
    Eject,
}

impl BtnKind {
    pub fn idx(self) -> u8 {
        match self {
            BtnKind::Prev => 0,
            BtnKind::PlayPause => 1,
            BtnKind::Stop => 2,
            BtnKind::Next => 3,
            BtnKind::Eject => 4,
        }
    }
}

pub struct CozychApp {
    // Библиотека
    pub music_dir: PathBuf,
    pub settings_path: PathBuf,
    pub library_sig: Vec<(PathBuf, u64, u64)>,
    pub tracks: Vec<Track>,
    pub scan_timer: f32,

    // Аудио
    pub audio: Option<AudioEngine>,
    pub silent_warned: bool,
    pub slot_path: Option<PathBuf>,
    pub slot_title: String,
    pub state: PlaybackState,
    pub total: f64,
    pub pos: f64,
    pub started_at: f32,
    pub volume: f32,
    pub vol_dirty: bool,
    pub vu_l: f32,
    pub vu_r: f32,

    // Анимации и UI-состояние
    pub time: f32,
    pub spin: f32,
    pub insert_anim: f32,
    pub dragging: Option<DragState>,
    pub deck_drop_rect: Rect,
    pub toast: Option<Toast>,
}

impl CozychApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::setup(&cc.egui_ctx);

        let settings_path = settings_file();
        let (saved_dir, saved_volume) = load_settings(&settings_path);
        let music_dir = saved_dir
            .filter(|p| p.is_dir())
            .unwrap_or_else(default_music_dir);
        let volume = saved_volume.unwrap_or(0.8);

        let audio_res = AudioEngine::new();
        let audio_err = audio_res.as_ref().err().cloned();
        let mut audio = audio_res.ok();
        if let Some(engine) = &mut audio {
            engine.set_volume(volume);
        }
        if let Some(err) = &audio_err {
            eprintln!("[mp3-cozych] аудио недоступно: {err}");
        }

        let mut app = Self {
            music_dir,
            settings_path,
            library_sig: Vec::new(),
            tracks: Vec::new(),
            scan_timer: 0.0,
            audio,
            silent_warned: false,
            slot_path: None,
            slot_title: String::new(),
            state: PlaybackState::Stopped,
            total: 0.0,
            pos: 0.0,
            started_at: 0.0,
            volume,
            vol_dirty: false,
            vu_l: 0.0,
            vu_r: 0.0,
            time: 0.0,
            spin: 0.0,
            insert_anim: 0.0,
            dragging: None,
            deck_drop_rect: Rect::NOTHING,
            toast: None,
        };
        app.rescan(true, false);
        app.save_settings();
        if let Some(err) = audio_err {
            app.set_toast(format!("звук недоступен: {err}"));
        }
        app
    }

    pub fn set_toast(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            ttl: 3.6,
        });
    }

    pub fn save_settings(&self) {
        save_settings(&self.settings_path, &self.music_dir, self.volume);
    }

    // --- Библиотека ---------------------------------------------------------

    pub fn rescan(&mut self, force: bool, announce: bool) {
        let mut files = Vec::new();
        collect_audio(&self.music_dir, 4, &mut files);
        files.sort_by(|a, b| {
            a.to_string_lossy()
                .to_lowercase()
                .cmp(&b.to_string_lossy().to_lowercase())
        });
        let sig = folder_signature(&files);
        if !force && sig == self.library_sig {
            return;
        }
        self.library_sig = sig;
        self.tracks = files
            .into_iter()
            .map(|path| {
                let title = pretty_title(&path);
                Track { path, title }
            })
            .collect();

        // Если кассета, которая сейчас в деке, пропала с полки — останавливаемся.
        let mut lost = false;
        if let Some(sp) = &self.slot_path {
            if !self.tracks.iter().any(|t| &t.path == sp) {
                if let Some(engine) = &self.audio {
                    engine.stop();
                }
                self.slot_path = None;
                self.slot_title.clear();
                self.state = PlaybackState::Stopped;
                self.pos = 0.0;
                self.total = 0.0;
                lost = true;
            }
        }
        if lost {
            self.set_toast("кассета исчезла с полки — дека остановлена");
        } else if announce {
            self.set_toast(format!(
                "на полке {} {}",
                self.tracks.len(),
                cassettes_word(self.tracks.len())
            ));
        }
    }

    pub fn pick_folder(&mut self) {
        let dialog = rfd::FileDialog::new()
            .set_title("Где лежит музыка?")
            .set_directory(&self.music_dir);
        if let Some(dir) = dialog.pick_folder() {
            if dir != self.music_dir {
                self.music_dir = dir;
                self.rescan(true, false);
                self.save_settings();
                self.set_toast(format!(
                    "папка: {} • {} {}",
                    self.folder_name(),
                    self.tracks.len(),
                    cassettes_word(self.tracks.len())
                ));
            }
        }
    }

    pub fn folder_name(&self) -> String {
        self.music_dir
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| self.music_dir.display().to_string())
    }

    fn handle_dropped(&mut self, paths: Vec<PathBuf>) {
        let mut switched = false;
        let mut copied = 0usize;
        let mut failed = 0usize;
        for p in paths {
            if p.is_dir() {
                self.music_dir = p;
                self.library_sig.clear();
                switched = true;
                continue;
            }
            if !is_audio_path(&p) {
                continue;
            }
            let Some(name) = p.file_name() else { continue };
            let dest = self.music_dir.join(name);
            if dest == p {
                continue;
            }
            if fs::copy(&p, &dest).is_ok() {
                copied += 1;
            } else {
                failed += 1;
            }
        }
        if switched {
            self.rescan(true, false);
            self.save_settings();
        }
        if copied > 0 {
            self.rescan(true, false);
            self.set_toast(format!("на полке +{copied} {} — уже можно слушать", cassettes_word(copied)));
        } else if failed > 0 {
            self.set_toast("не вышло скопировать файл(ы) в папку с музыкой");
        } else if switched {
            self.set_toast(format!(
                "папка: {} • {} {}",
                self.folder_name(),
                self.tracks.len(),
                cassettes_word(self.tracks.len())
            ));
        }
            }

    // --- Аудио и состояние деки --------------------------------------------

    pub fn slot_index(&self) -> Option<usize> {
        let sp = self.slot_path.as_ref()?;
        self.tracks.iter().position(|t| &t.path == sp)
    }

    pub fn slot_active(&self) -> bool {
        self.slot_path.is_some()
    }

    pub fn progress(&self) -> f32 {
        if self.total > 0.0 {
            (self.pos / self.total).clamp(0.0, 1.0) as f32
        } else {
            0.0
        }
    }

    pub fn insert_path(&mut self, path: PathBuf, autoplay: bool) {
        let title = self
            .tracks
            .iter()
            .find(|t| t.path == path)
            .map(|t| t.title.clone())
            .unwrap_or_else(|| pretty_title(&path));

        let loaded_total: Option<f64> = match &mut self.audio {
            Some(engine) => match engine.load(&path) {
                Ok(d) => d,
                Err(err) => {
                    self.set_toast(format!("кассета зажевалась: {err}"));
                    return;
                }
            },
            None => {
                if !self.silent_warned {
                    self.silent_warned = true;
                    self.set_toast("звук недоступен — играю вхолостую");
                }
                crate::audio::probe_duration(&path)
            }
        };

        self.slot_path = Some(path);
        self.slot_title = title;
        self.total = loaded_total.unwrap_or(0.0);
        self.pos = 0.0;
        self.started_at = self.time;
        self.insert_anim = 1.0;
        self.spin = 0.0;
        self.state = PlaybackState::Playing;
        if !autoplay {
            if let Some(engine) = &self.audio {
                engine.pause();
            }
            self.state = PlaybackState::Paused;
        }
        self.toast = None;
    }

    pub fn toggle_play(&mut self) {
        match self.state {
            PlaybackState::Playing => {
                if let Some(engine) = &self.audio {
                    engine.pause();
                }
                self.state = PlaybackState::Paused;
            }
            PlaybackState::Paused => {
                if let Some(engine) = &self.audio {
                    engine.play();
                }
                self.state = PlaybackState::Playing;
            }
            PlaybackState::Stopped => {
                if let Some(path) = self.slot_path.clone() {
                    self.insert_path(path, true);
                } else if let Some(track) = self.tracks.first() {
                    let path = track.path.clone();
                    self.insert_path(path, true);
                }
            }
        }
    }

    pub fn stop_playback(&mut self) {
        if self.slot_active() {
            if let Some(engine) = &self.audio {
                engine.stop();
            }
            self.state = PlaybackState::Stopped;
            self.pos = 0.0;
        }
    }

    pub fn eject(&mut self) {
        if !self.slot_active() {
            return;
        }
        if let Some(engine) = &self.audio {
            engine.stop();
        }
        self.slot_path = None;
        self.slot_title.clear();
        self.state = PlaybackState::Stopped;
        self.total = 0.0;
        self.pos = 0.0;
        self.insert_anim = 0.0;
    }

    pub fn step_track(&mut self, delta: i32) {
        let n = self.tracks.len();
        if n == 0 {
            return;
        }
        let next = match self.slot_index() {
            Some(i) => (i as i32 + delta).rem_euclid(n as i32) as usize,
            None => {
                if delta >= 0 {
                    0
                } else {
                    n - 1
                }
            }
        };
        let path = self.tracks[next].path.clone();
        self.insert_path(path, true);
    }

    pub fn on_transport(&mut self, kind: BtnKind) {
        match kind {
            BtnKind::Prev => self.step_track(-1),
            BtnKind::Next => self.step_track(1),
            BtnKind::PlayPause => self.toggle_play(),
            BtnKind::Stop => self.stop_playback(),
            BtnKind::Eject => self.eject(),
        }
    }

    pub fn nudge_volume(&mut self, delta: f32) {
        self.volume = (self.volume + delta).clamp(0.0, 1.0);
        if let Some(engine) = &mut self.audio {
            engine.set_volume(self.volume);
        }
        self.vol_dirty = true;
    }

    pub fn seek_to(&mut self, target: f64) {
        let target = target.clamp(0.0, self.total.max(0.0));
        if let Some(engine) = &self.audio {
            engine.seek(target);
        }
        self.pos = target;
    }

    // --- Каждый кадр: таймеры, клавиатура, конец трека, VU ------------------

    fn tick(&mut self, ctx: &egui::Context, dt: f32) {
        self.time += dt;
        self.scan_timer += dt;
        if self.scan_timer >= 1.25 {
            self.scan_timer = 0.0;
            self.rescan(false, false);
        }
        if let Some(toast) = &mut self.toast {
            toast.ttl -= dt;
            if toast.ttl <= 0.0 {
                self.toast = None;
            }
        }

        // Файлы/папки, брошенные в окно из проводника
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if !dropped.is_empty() {
            self.handle_dropped(dropped);
        }

        // Клавиатура
        let (space, left, right, up, down, esc) = ctx.input(|i| {
            (
                i.key_pressed(Key::Space),
                i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::ArrowRight),
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::Escape),
            )
        });
        if self.dragging.is_none() {
            if space {
                self.toggle_play();
            }
            if left {
                self.step_track(-1);
            }
            if right {
                self.step_track(1);
            }
            if up {
                self.nudge_volume(0.05);
            }
            if down {
                self.nudge_volume(-0.05);
            }
            if esc {
                self.eject();
            }
        }

        if self.insert_anim > 0.0 {
            self.insert_anim = (self.insert_anim - dt * 4.6).max(0.0);
        }

        // Дошла ли кассета до конца
        let finished = if self.state == PlaybackState::Playing {
            let settled = self.time - self.started_at > 0.25;
            settled
                && match &self.audio {
                    Some(engine) => engine.is_empty(),
                    None => self.total > 0.0 && self.pos >= self.total,
                }
        } else {
            false
        };

        if self.state == PlaybackState::Playing {
            if let Some(engine) = &self.audio {
                if !finished {
                    self.pos = engine.position().min(self.total.max(0.0));
                }
            } else if !finished {
                self.pos += dt as f64;
            }
            self.spin += dt * 3.8;
        }

        if finished {
            self.step_track(1);
        }

        // Стрелочки VU-метра
        let (target_l, target_r) = if self.state == PlaybackState::Playing && self.slot_active() {
            let t = self.time;
            let l = (0.52 + 0.30 * (t * 7.9).sin() + 0.18 * (t * 13.7 + 1.1).sin()).clamp(0.08, 0.98);
            let r = (0.52 + 0.30 * (t * 6.7 + 0.8).sin() + 0.18 * (t * 11.3 + 2.4).sin()).clamp(0.08, 0.98);
            (l, r)
        } else {
            (0.0, 0.0)
        };
        let k = (dt * 14.0).min(1.0);
        self.vu_l += (target_l - self.vu_l) * k;
        self.vu_r += (target_r - self.vu_r) * k;
    }

    pub fn tick_and_draw(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        self.tick(&ctx, dt);
        ui::draw_ui(self, ui, &ctx);
    }

    pub fn seconds_label(&self, secs: f64) -> String {
        fmt_time(secs)
    }
}

impl eframe::App for CozychApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.tick_and_draw(ui);
    }
}
