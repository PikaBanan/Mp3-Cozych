use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub const AUDIO_EXTS: [&str; 5] = ["mp3", "wav", "flac", "ogg", "oga"];

#[derive(Clone)]
pub struct Track {
    pub path: PathBuf,
    pub title: String,
}

pub fn is_audio_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Собирает аудиофайлы из папки (рекурсивно, до `depth` уровней).
pub fn collect_audio(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth == 0 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            collect_audio(&path, depth - 1, out);
        } else if ft.is_file() && is_audio_path(&path) {
            out.push(path);
        }
    }
}

/// Подпись папки: путь + размер + время изменения каждого файла.
/// По ней приложение понимает, что содержимое папки поменялось.
pub fn folder_signature(files: &[PathBuf]) -> Vec<(PathBuf, u64, u64)> {
    let mut sig: Vec<(PathBuf, u64, u64)> = files
        .iter()
        .map(|p| {
            let (len, mtime) = fs::metadata(p)
                .map(|m| {
                    let mt = m
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map(|d| d.as_millis() as u64)
                        .unwrap_or(0);
                    (m.len(), mt)
                })
                .unwrap_or((0, 0));
            (p.clone(), len, mtime)
        })
        .collect();
    sig.sort();
    sig
}

/// Достаёт из имени файла человеческое название:
/// `01 - Тёплый вечер.wav` -> `Тёплый вечер`.
pub fn pretty_title(path: &Path) -> String {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "без названия".to_owned());
    let cleaned = stem.replace('_', " ");
    let trimmed = cleaned.trim();
    let chars: Vec<char> = trimmed.chars().collect();
    let mut digits = 0;
    while digits < chars.len() && chars[digits].is_ascii_digit() {
        digits += 1;
    }
    if digits > 0 && digits < chars.len() {
        let mut j = digits;
        while j < chars.len() && matches!(chars[j], ' ' | '.' | '-' | ')' | ']' | '_') {
            j += 1;
        }
        if j > digits {
            let rest: String = chars[j..].iter().collect();
            let rest = rest.trim().to_string();
            if !rest.is_empty() {
                return rest;
            }
        }
    }
    if trimmed.is_empty() {
        "без названия".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Склонение слова «кассета».
pub fn cassettes_word(n: usize) -> &'static str {
    let n100 = n % 100;
    let n10 = n % 10;
    if (11..=14).contains(&n100) {
        "кассет"
    } else if n10 == 1 {
        "кассета"
    } else if (2..=4).contains(&n10) {
        "кассеты"
    } else {
        "кассет"
    }
}

pub fn fmt_time(secs: f64) -> String {
    let s = if secs.is_finite() && secs > 0.0 {
        secs.round() as u64
    } else {
        0
    };
    format!("{}:{:02}", s / 60, s % 60)
}

// --- настройки (папка с музыкой и громкость) --------------------------------

pub fn settings_file() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        PathBuf::from(appdata).join("Mp3-Cozych").join("settings.txt")
    } else {
        std::env::temp_dir().join("Mp3-Cozych").join("settings.txt")
    }
}

pub fn load_settings(path: &Path) -> (Option<PathBuf>, Option<f32>) {
    let mut dir = None;
    let mut volume = None;
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("dir=") {
                let v = v.trim();
                if !v.is_empty() {
                    dir = Some(PathBuf::from(v));
                }
            } else if let Some(v) = line.strip_prefix("volume=") {
                if let Ok(f) = v.trim().parse::<f32>() {
                    volume = Some(f.clamp(0.0, 1.0));
                }
            }
        }
    }
    (dir, volume)
}

pub fn save_settings(path: &Path, dir: &Path, volume: f32) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let text = format!("dir={}\nvolume={:.3}\n", dir.display(), volume);
    let _ = fs::write(path, text);
}

/// Папка с музыкой по умолчанию: `music` рядом с рабочей папкой, рядом с exe
/// или в папке проекта. Если ничего нет — создаём `music` в рабочей папке.
pub fn default_music_dir() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let cwd_music = cwd.join("music");
    if cwd_music.is_dir() {
        return cwd_music;
    }
    if let Some(exe_dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf())) {
        let exe_music = exe_dir.join("music");
        if exe_music.is_dir() {
            return exe_music;
        }
    }
    // Путь к папке проекта имеет смысл только при разработке (`cargo run` из
    // любого места). В release-сборке exe должен быть самодостаточным.
    if cfg!(debug_assertions) {
        let manifest_music = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("music");
        if manifest_music.is_dir() {
            return manifest_music;
        }
    }
    if fs::create_dir_all(&cwd_music).is_ok() {
        return cwd_music;
    }
    if let Some(exe_dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf())) {
        let exe_music = exe_dir.join("music");
        let _ = fs::create_dir_all(&exe_music);
        return exe_music;
    }
    cwd_music
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_are_humanized() {
        assert_eq!(pretty_title(Path::new("01 - Тёплый вечер.wav")), "Тёплый вечер");
        assert_eq!(pretty_title(Path::new("02_Кассета_с_балкона.mp3")), "Кассета с балкона");
        assert_eq!(pretty_title(Path::new("03. Ночной трамвай.flac")), "Ночной трамвай");
        assert_eq!(pretty_title(Path::new("Полка у окна.ogg")), "Полка у окна");
        assert_eq!(pretty_title(Path::new("1984.mp3")), "1984");
        assert_eq!(pretty_title(Path::new("07 - .mp3")), "07 -");
    }

    #[test]
    fn cassette_word_declension() {
        for (n, word) in [
            (1, "кассета"),
            (4, "кассеты"),
            (5, "кассет"),
            (11, "кассет"),
            (12, "кассет"),
            (14, "кассет"),
            (21, "кассета"),
            (22, "кассеты"),
            (25, "кассет"),
            (101, "кассета"),
            (111, "кассет"),
            (0, "кассет"),
        ] {
            assert_eq!(cassettes_word(n), word, "n = {n}");
        }
    }

    #[test]
    fn time_format() {
        assert_eq!(fmt_time(0.0), "0:00");
        assert_eq!(fmt_time(9.4), "0:09");
        assert_eq!(fmt_time(41.0), "0:41");
        assert_eq!(fmt_time(125.6), "2:06");
        assert_eq!(fmt_time(f64::NAN), "0:00");
    }

    #[test]
    fn audio_extensions() {
        assert!(is_audio_path(Path::new("a.MP3")));
        assert!(is_audio_path(Path::new("a.flac")));
        assert!(is_audio_path(Path::new("a.ogg")));
        assert!(is_audio_path(Path::new("a.oga")));
        assert!(is_audio_path(Path::new("a.wav")));
        assert!(!is_audio_path(Path::new("a.txt")));
        assert!(!is_audio_path(Path::new("a")));
    }

    #[test]
    fn settings_roundtrip() {
        let dir = std::env::temp_dir().join("mp3_cozych_test_settings");
        let _ = fs::create_dir_all(&dir);
        let file = dir.join("settings.txt");
        let music = dir.join("моя музыка");
        save_settings(&file, &music, 0.42);
        let (saved_dir, saved_vol) = load_settings(&file);
        assert_eq!(saved_dir.as_deref(), Some(music.as_path()));
        assert!((saved_vol.unwrap() - 0.42).abs() < 0.001);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scan_finds_audio_recursively() {
        let root = std::env::temp_dir().join("mp3_cozych_test_scan");
        let _ = fs::remove_dir_all(&root);
        let nested = root.join("вложенная");
        fs::create_dir_all(&nested).unwrap();
        fs::write(root.join("one.mp3"), b"x").unwrap();
        fs::write(root.join("note.txt"), b"x").unwrap();
        fs::write(nested.join("two.WAV"), b"x").unwrap();

        let mut files = Vec::new();
        collect_audio(&root, 4, &mut files);
        files.sort();
        assert_eq!(files.len(), 2);
        assert!(files.iter().any(|p| p.ends_with("one.mp3")));
        assert!(files.iter().any(|p| p.ends_with("two.WAV")));

        let sig = folder_signature(&files);
        assert_eq!(sig.len(), 2);
        assert_eq!(sig, folder_signature(&files));
        let _ = fs::remove_dir_all(&root);
    }
}
