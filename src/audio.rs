use std::fs::File;
use std::path::Path;

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

/// Обёртка над rodio: один Player на приложение, умеет грузить трек с начала,
/// ставить на паузу, искать позицию и крутить громкость.
pub struct AudioEngine {
    _handle: MixerDeviceSink,
    player: Player,
    volume: f32,
}

impl AudioEngine {
    pub fn new() -> Result<Self, String> {
        let handle = DeviceSinkBuilder::open_default_sink()
            .map_err(|e| format!("аудиоустройство не найдено ({e})"))?;
        let player = Player::connect_new(handle.mixer());
        player.set_volume(0.8);
        Ok(Self {
            _handle: handle,
            player,
            volume: 0.8,
        })
    }

    /// Загружает файл и запускает воспроизведение. Возвращает длительность в секундах,
    /// если её удалось определить.
    pub fn load(&mut self, path: &Path) -> Result<Option<f64>, String> {
        let file = File::open(path).map_err(|e| format!("файл не открывается ({e})"))?;
        let decoder = Decoder::try_from(file).map_err(|e| format!("формат не декодируется ({e})"))?;
        let total = decoder.total_duration().map(|d| d.as_secs_f64());
        self.player.stop();
        self.player.append(decoder);
        self.player.set_volume(self.volume);
        self.player.play();
        Ok(total)
    }

    pub fn play(&self) {
        self.player.play();
    }

    pub fn pause(&self) {
        self.player.pause();
    }

    pub fn stop(&self) {
        self.player.stop();
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        self.player.set_volume(self.volume);
    }

    pub fn seek(&self, secs: f64) {
        let _ = self.player.try_seek(std::time::Duration::from_secs_f64(secs.max(0.0)));
    }

    pub fn position(&self) -> f64 {
        self.player.get_pos().as_secs_f64()
    }

    pub fn is_empty(&self) -> bool {
        self.player.empty()
    }
}

/// Определяет длительность файла без звукового устройства (нужно для
/// беззвучного режима, когда аудио не поднялось).
pub fn probe_duration(path: &Path) -> Option<f64> {
    let file = File::open(path).ok()?;
    let decoder = Decoder::try_from(file).ok()?;
    decoder.total_duration().map(|d| d.as_secs_f64())
}
