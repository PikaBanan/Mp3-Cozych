"""Генератор демо-кассет для Mp3-Cozych.

Синтезирует четыре коротких уютных lo-fi/чиптюн-петли в WAV (22.05 кГц, моно),
кладет их в папку music/ рядом с Cargo.toml.
Запуск:  python scripts/gen_demo_music.py
"""
from __future__ import annotations

import math
import random
import wave
from pathlib import Path

import numpy as np

SR = 22050
ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "music"


def midi(n: float) -> float:
    return 440.0 * 2.0 ** ((n - 69.0) / 12.0)


def env_exp(n: int, attack: float, decay: float, sr: int = SR) -> np.ndarray:
    t = np.arange(n) / sr
    a = np.clip(t / max(attack, 1e-4), 0.0, 1.0)
    d = np.exp(-np.maximum(t - attack, 0.0) / max(decay, 1e-4))
    return a * d


def env_adsr(n: int, a: float, d: float, s: float, r: float, sr: int = SR) -> np.ndarray:
    t = np.arange(n) / sr
    dur = n / sr
    e = np.zeros(n)
    for i in range(n):
        x = t[i]
        if x < a:
            e[i] = x / a if a > 0 else 1.0
        elif x < a + d:
            e[i] = 1.0 - (1.0 - s) * (x - a) / d
        elif x < dur - r:
            e[i] = s
        else:
            e[i] = s * max(0.0, (dur - x) / max(r, 1e-4))
    return e


def add(buf: np.ndarray, start: float, sig: np.ndarray, gain: float = 1.0) -> None:
    i = int(start * SR)
    if i >= len(buf):
        return
    j = min(len(buf), i + len(sig))
    if j > i:
        buf[i:j] += sig[: j - i] * gain


def triangle(phase: np.ndarray) -> np.ndarray:
    return 2.0 / math.pi * np.arcsin(np.sin(phase))


def square(phase: np.ndarray) -> np.ndarray:
    return np.sign(np.sin(phase))


def lowpass_fft(x: np.ndarray, cutoff: float) -> np.ndarray:
    n = len(x)
    spec = np.fft.rfft(x)
    freqs = np.fft.rfftfreq(n, 1.0 / SR)
    roll = np.clip(1.0 - (freqs - cutoff * 0.6) / (cutoff * 0.8), 0.0, 1.0)
    roll = roll * roll * (3 - 2 * roll)  # smoothstep
    return np.fft.irfft(spec * roll, n)


def tape_finish(x: np.ndarray, hiss: float = 0.012, crackle: float = 0.25, seed: int = 1) -> np.ndarray:
    rng = random.Random(seed)
    n = len(x)
    x = lowpass_fft(x, 5200.0)
    noise = np.random.default_rng(seed).normal(0.0, 1.0, n)
    noise = lowpass_fft(noise, 3800.0)
    x = x + noise * hiss
    # редкие щелчки/потрескивания винила
    clicks = np.zeros(n)
    for _ in range(int(crackle * n / SR * 6)):
        pos = rng.randrange(0, max(1, n - 64))
        clicks[pos : pos + 24] += (rng.random() * 2 - 1) * np.linspace(1.0, 0.0, 24) * 0.35
    x = x + clicks
    # мягкое насыщение ленты
    x = np.tanh(x * 1.15) / 1.15
    peak = np.max(np.abs(x)) or 1.0
    return x / peak * 0.82


def render_track(compose, bpm: float, bars: int, seed: int, hiss: float = 0.012) -> np.ndarray:
    beat = 60.0 / bpm
    dur = bars * 4 * beat + 2.2
    buf = np.zeros(int(dur * SR))
    compose(buf, beat, bars)
    # плавное затухание в конце
    fade = int(1.8 * SR)
    buf[-fade:] *= np.linspace(1.0, 0.0, fade) ** 1.5
    return tape_finish(buf, hiss=hiss, seed=seed)


# --- инструменты -----------------------------------------------------------------

def pad_note(freq: float, dur: float, detune: float = 0.0) -> np.ndarray:
    n = int(dur * SR)
    t = np.arange(n) / SR
    vib = 1.0 + 0.0025 * np.sin(2 * math.pi * 0.35 * t)
    ph = 2 * math.pi * freq * (1 + detune) * t * vib
    sig = 0.55 * np.sin(ph) + 0.22 * triangle(ph * 2.0) + 0.10 * np.sin(ph * 3.0)
    return sig * env_adsr(n, 0.28, 0.5, 0.72, 0.7)


def pluck_note(freq: float, dur: float = 0.9, bright: float = 0.35, decay: float = 0.22) -> np.ndarray:
    n = int(dur * SR)
    t = np.arange(n) / SR
    ph = 2 * math.pi * freq * t
    sig = 0.65 * triangle(ph) + bright * np.sin(ph * 2.0) * np.exp(-t / 0.12) + 0.18 * np.sin(ph)
    return sig * env_exp(n, 0.006, decay)


def bell_note(freq: float, dur: float = 1.6) -> np.ndarray:
    n = int(dur * SR)
    t = np.arange(n) / SR
    ph = 2 * math.pi * freq * t
    sig = (
        0.55 * np.sin(ph)
        + 0.25 * np.sin(ph * 2.01) * np.exp(-t / 0.35)
        + 0.12 * np.sin(ph * 3.99) * np.exp(-t / 0.18)
    )
    return sig * env_exp(n, 0.008, 0.55)


def bass_note(freq: float, dur: float = 0.6) -> np.ndarray:
    n = int(dur * SR)
    t = np.arange(n) / SR
    ph = 2 * math.pi * freq * t
    sig = 0.8 * np.sin(ph) + 0.25 * triangle(ph) + 0.06 * np.sin(ph * 2)
    return sig * env_exp(n, 0.012, 0.33)


def kick(amp: float = 0.5) -> np.ndarray:
    n = int(0.32 * SR)
    t = np.arange(n) / SR
    f = 46.0 + 90.0 * np.exp(-t / 0.035)
    ph = 2 * math.pi * np.cumsum(f) / SR
    return np.sin(ph) * np.exp(-t / 0.11) * amp


def hat(rng: np.random.Generator, dur: float = 0.045, amp: float = 0.12) -> np.ndarray:
    n = int(dur * SR)
    noise = rng.normal(0, 1, n)
    noise = noise - np.concatenate(([0.0], noise[:-1]))  # грубый хайпас
    return noise * np.exp(-np.arange(n) / SR / 0.014) * amp


def rim(rng: np.random.Generator, amp: float = 0.16) -> np.ndarray:
    n = int(0.08 * SR)
    noise = rng.normal(0, 1, n)
    t = np.arange(n) / SR
    return (noise * 0.7 + np.sin(2 * math.pi * 170 * t) * 0.5) * np.exp(-t / 0.018) * amp


def chord_pad(buf, start, notes, dur, gain=0.16):
    for k, m in enumerate(notes):
        add(buf, start, pad_note(midi(m), dur, detune=(k - 1.5) * 0.0012), gain)


# --- треки -----------------------------------------------------------------------


def track_warm_evening(buf, beat: float, bars: int):
    """Тёплый вечер — Fmaj7 / Dm7 / Bbmaj7 / C7, 78 bpm."""
    chords = [
        [53, 57, 60, 64],  # Fmaj7
        [50, 53, 57, 60],  # Dm7
        [46, 50, 53, 57],  # Bbmaj7
        [48, 52, 55, 58],  # C7
    ]
    melody = [
        [(0.0, 69, 1.0), (1.0, 72, 0.5), (1.5, 76, 1.0), (2.75, 72, 1.0)],
        [(0.0, 74, 1.0), (1.0, 72, 0.5), (1.5, 69, 1.0), (2.5, 67, 1.2)],
        [(0.0, 65, 1.0), (1.0, 69, 0.5), (1.5, 74, 1.0), (2.75, 77, 1.0)],
        [(0.0, 76, 1.0), (1.0, 74, 0.5), (1.5, 72, 1.0), (2.5, 67, 1.2)],
        [(0.0, 69, 0.5), (0.5, 72, 0.5), (1.0, 76, 1.0), (2.0, 72, 0.5), (2.5, 69, 1.0)],
        [(0.0, 72, 1.0), (1.0, 74, 1.0), (2.0, 69, 0.5), (2.5, 65, 1.0)],
        [(0.0, 67, 0.5), (0.5, 69, 0.5), (1.0, 74, 1.0), (2.0, 72, 0.5), (2.5, 69, 1.0)],
        [(0.0, 72, 1.5), (1.5, 76, 0.5), (2.0, 77, 1.5)],
    ]
    for bar in range(bars):
        ch = chords[bar % 4]
        t0 = bar * 4 * beat
        chord_pad(buf, t0, ch, 4 * beat + 0.35, 0.13)
        root = ch[0] - 12
        add(buf, t0, bass_note(midi(root), 1.6), 0.30)
        add(buf, t0 + 2 * beat, bass_note(midi(root), 1.2), 0.22)
        add(buf, t0 + 3.5 * beat, bass_note(midi(root + 7), 0.5), 0.14)
        for (b, m, d) in melody[bar % len(melody)]:
            add(buf, t0 + b * beat, bell_note(midi(m), 1.5), 0.18)
        # мягкий хай-хэт на 2 и 4
        rng = np.random.default_rng(100 + bar)
        add(buf, t0 + 1 * beat, hat(rng, 0.04, 0.05))
        add(buf, t0 + 3 * beat, hat(rng, 0.04, 0.05))


def track_balcony(buf, beat: float, bars: int):
    """Кассета с балкона — Am7 / Fmaj7 / Cmaj7 / G7, 96 bpm, бодрый арпеджио."""
    chords = [
        [45, 52, 55, 60, 64],  # Am7
        [41, 48, 52, 57, 60],  # Fmaj7
        [48, 52, 55, 59, 64],  # Cmaj7
        [43, 50, 53, 59, 62],  # G7(9)
    ]
    rng = np.random.default_rng(7)
    for bar in range(bars):
        ch = chords[bar % 4]
        t0 = bar * 4 * beat
        chord_pad(buf, t0, ch[1:], 4 * beat + 0.2, 0.10)
        add(buf, t0, bass_note(midi(ch[0]), 1.4), 0.34)
        add(buf, t0 + 2 * beat, bass_note(midi(ch[0]), 1.0), 0.28)
        add(buf, t0 + 3 * beat, bass_note(midi(ch[0] + 7), 0.7), 0.18)
        pattern = [0, 1, 2, 3, 2, 1, 2, 4]
        if bar % 2 == 1:
            pattern = [1, 2, 3, 2, 4, 3, 2, 1]
        for k, idx in enumerate(pattern):
            note = ch[min(idx, len(ch) - 1)] + 12
            add(buf, t0 + k * 0.5 * beat, pluck_note(midi(note), 0.55, 0.30, 0.16), 0.17)
        # мелодия поверх — колокольчик
        if bar % 4 == 0:
            add(buf, t0, bell_note(midi(76), 1.4), 0.14)
            add(buf, t0 + 2.5 * beat, bell_note(midi(72), 1.2), 0.13)
        elif bar % 4 == 1:
            add(buf, t0 + 1.0 * beat, bell_note(midi(72), 1.3), 0.13)
            add(buf, t0 + 3.0 * beat, bell_note(midi(69), 1.2), 0.12)
        elif bar % 4 == 2:
            add(buf, t0 + 0.5 * beat, bell_note(midi(79), 1.3), 0.13)
            add(buf, t0 + 2.5 * beat, bell_note(midi(76), 1.2), 0.12)
        else:
            add(buf, t0 + 1.5 * beat, bell_note(midi(74), 1.3), 0.13)
            add(buf, t0 + 3.0 * beat, bell_note(midi(71), 1.2), 0.12)
        # ритм
        add(buf, t0, kick(0.45))
        add(buf, t0 + 2 * beat, kick(0.38))
        add(buf, t0 + 1 * beat, rim(rng, 0.10))
        add(buf, t0 + 3 * beat, rim(rng, 0.10))
        for k in range(8):
            add(buf, t0 + k * 0.5 * beat, hat(rng, 0.035, 0.07 if k % 2 == 0 else 0.045))


def track_night_tram(buf, beat: float, bars: int):
    """Ночной трамвай — Dm7 / Bbmaj7 / Gm7 / A7, 74 bpm, меланхолично."""
    chords = [
        [50, 57, 60, 65],  # Dm7
        [46, 53, 57, 62],  # Bbmaj7
        [43, 50, 53, 58],  # Gm7
        [45, 52, 55, 61],  # A7
    ]
    melody = [
        [(0.0, 74, 1.5), (1.5, 72, 0.5), (2.0, 69, 1.5)],
        [(0.0, 70, 1.0), (1.0, 74, 0.5), (1.5, 77, 1.5), (3.0, 74, 0.8)],
        [(0.0, 72, 1.0), (1.0, 70, 0.5), (1.5, 67, 1.5), (3.0, 65, 0.8)],
        [(0.0, 69, 2.0), (2.0, 73, 1.0), (3.0, 76, 1.0)],
        [(0.0, 74, 1.0), (1.0, 77, 1.0), (2.0, 81, 1.5)],
        [(0.0, 79, 0.5), (0.5, 77, 0.5), (1.0, 74, 1.5), (2.5, 70, 1.0)],
        [(0.0, 67, 1.0), (1.0, 70, 0.5), (1.5, 74, 1.5), (3.0, 72, 0.8)],
        [(0.0, 73, 1.5), (1.5, 76, 0.5), (2.0, 73, 1.0), (3.0, 69, 1.0)],
    ]
    rng = np.random.default_rng(23)
    for bar in range(bars):
        ch = chords[bar % 4]
        t0 = bar * 4 * beat
        chord_pad(buf, t0, ch, 4 * beat + 0.45, 0.14)
        root = ch[0] - 12
        add(buf, t0, bass_note(midi(root), 2.2), 0.30)
        add(buf, t0 + 2.5 * beat, bass_note(midi(root), 1.2), 0.20)
        for (b, m, d) in melody[bar % len(melody)]:
            add(buf, t0 + b * beat, bell_note(midi(m), 1.9), 0.17)
        # щётки
        add(buf, t0 + 1 * beat, hat(rng, 0.06, 0.035))
        add(buf, t0 + 3 * beat, hat(rng, 0.06, 0.035))
        if bar % 2 == 1:
            add(buf, t0 + 3.5 * beat, hat(rng, 0.03, 0.03))


def track_window_shelf(buf, beat: float, bars: int):
    """Полка у окна — Cmaj7 / Am7 / Dm7 / G7, 104 bpm, солнечный чиптюн."""
    chords = [
        [48, 52, 55, 59, 64],  # Cmaj7
        [45, 52, 55, 60, 64],  # Am7
        [50, 53, 57, 60, 65],  # Dm7
        [43, 50, 53, 59, 62],  # G7(9)
    ]
    rng = np.random.default_rng(41)
    mel = [
        [(0.0, 76), (0.75, 79), (1.5, 76), (2.0, 74), (3.0, 72)],
        [(0.0, 72), (0.75, 76), (1.5, 72), (2.0, 69), (3.0, 72)],
        [(0.0, 74), (0.75, 77), (1.5, 74), (2.0, 72), (3.0, 69)],
        [(0.0, 71), (0.75, 74), (1.5, 79), (2.0, 74), (3.0, 71)],
    ]
    for bar in range(bars):
        ch = chords[bar % 4]
        t0 = bar * 4 * beat
        chord_pad(buf, t0, ch[1:4], 4 * beat + 0.15, 0.11)
        add(buf, t0, bass_note(midi(ch[0] - 12), 1.1), 0.30)
        add(buf, t0 + 1.5 * beat, bass_note(midi(ch[0] - 12), 0.8), 0.24)
        add(buf, t0 + 2 * beat, bass_note(midi(ch[0] - 12), 1.0), 0.26)
        add(buf, t0 + 3 * beat, bass_note(midi(ch[0] - 5), 0.7), 0.18)
        # арпеджио
        for k in range(8):
            idx = [0, 1, 2, 3, 2, 1, 2, 3][k]
            note = ch[min(idx, len(ch) - 1)] + 12
            add(buf, t0 + k * 0.5 * beat, pluck_note(midi(note), 0.4, 0.32, 0.12), 0.13)
        for (b, m) in mel[bar % 4]:
            add(buf, t0 + b * beat, pluck_note(midi(m), 0.8, 0.5, 0.20), 0.18)
        add(buf, t0, kick(0.40))
        add(buf, t0 + 2 * beat, kick(0.36))
        add(buf, t0 + 1 * beat, rim(rng, 0.09))
        add(buf, t0 + 3 * beat, rim(rng, 0.09))
        for k in range(8):
            add(buf, t0 + k * 0.5 * beat, hat(rng, 0.03, 0.06 if k % 2 == 0 else 0.04))


def save_wav(name: str, data: np.ndarray) -> None:
    OUT.mkdir(exist_ok=True)
    pcm = np.clip(data, -1.0, 1.0)
    pcm = (pcm * 32767.0).astype(np.int16)
    with wave.open(str(OUT / name), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(pcm.tobytes())
    secs = len(data) / SR
    print(f"  {name}: {secs:.1f}s, {len(pcm) * 2 / 1024:.0f} KB")


def main() -> None:
    print("Генерирую демо-кассеты в", OUT)
    tracks = [
        ("01 - Тёплый вечер.wav", track_warm_evening, 78, 12, 1, 0.014),
        ("02 - Кассета с балкона.wav", track_balcony, 96, 14, 2, 0.011),
        ("03 - Ночной трамвай.wav", track_night_tram, 74, 12, 3, 0.016),
        ("04 - Полка у окна.wav", track_window_shelf, 104, 14, 4, 0.011),
    ]
    for name, fn, bpm, bars, seed, hiss in tracks:
        data = render_track(fn, bpm, bars, seed, hiss)
        save_wav(name, data)


if __name__ == "__main__":
    main()
