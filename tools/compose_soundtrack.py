"""Compose the soundtrack: writes the six looping layers of assets/music/.

    pip install numpy soundfile
    python tools/compose_soundtrack.py

Everything is synthesized here, no sample is used. The layers share the same tempo, chords and
length, so the game can play them on top of each other: one more per difficulty level.

Every sound is written on a circular timeline (what rings past the end continues at the start) and
every filter is applied to the whole loop at once, so the loop has no audible seam.
"""

import sys
from pathlib import Path

import numpy as np
import soundfile as sf

RATE = 44100
BPM = 100
BARS = 16
STEP = RATE * 60 // BPM // 4  # a sixteenth note, in frames
BAR = 16 * STEP
LENGTH = BARS * BAR
TIME = np.arange(LENGTH) / RATE

# Root of each group of four bars, as MIDI notes: D, B flat, E flat, A
ROOTS = [38, 34, 39, 33]
# Peak of all the layers played together
MIX_PEAK = 0.9

rng = np.random.default_rng(666)


def hz(note):
    return 440.0 * 2 ** ((note - 69) / 12)


def root_of_bar(bar):
    return ROOTS[bar // 4]


def silence():
    return np.zeros((LENGTH, 2))


def add(track, start, sound, gain=1.0, pan=0.0):
    """Mix a mono sound into a track, wrapping around the end of the loop. `pan` is -1 to 1."""
    frames = (int(start) + np.arange(len(sound))) % LENGTH
    angle = (pan + 1) * np.pi / 4
    track[frames, 0] += sound * gain * np.cos(angle)
    track[frames, 1] += sound * gain * np.sin(angle)


def spectrum_filter(track, response):
    """Filter a whole loop, circularly. `response` maps frequencies to gains."""
    freqs = np.fft.rfftfreq(len(track), 1 / RATE)
    gains = response(np.maximum(freqs, 1e-3))
    if track.ndim == 2:
        gains = gains[:, None]
    return np.fft.irfft(np.fft.rfft(track, axis=0) * gains, len(track), axis=0)


def lowpass(track, cutoff, order=2):
    return spectrum_filter(track, lambda f: 1 / np.sqrt(1 + (f / cutoff) ** (2 * order)))


def highpass(track, cutoff, order=2):
    return spectrum_filter(track, lambda f: 1 / np.sqrt(1 + (cutoff / f) ** (2 * order)))


def reverb(track, seconds, wet):
    """Large dark hall: convolution with decaying noise"""
    frames = int(seconds * RATE)
    t = np.arange(frames) / RATE
    impulse = np.zeros((LENGTH, 2))
    impulse[:frames] = rng.standard_normal((frames, 2)) * np.exp(-6.9 * t / seconds)[:, None]
    impulse = lowpass(highpass(impulse, 150), 3500, 1)
    impulse /= np.sqrt((impulse**2).sum(axis=0))
    tail = np.fft.irfft(np.fft.rfft(track, axis=0) * np.fft.rfft(impulse, axis=0), LENGTH, axis=0)
    return track + wet * tail


def lfo(cycles, phase=0.0):
    """Slow 0 to 1 wave making a whole number of cycles over the loop"""
    return 0.5 - 0.5 * np.cos(2 * np.pi * (cycles * TIME * RATE / LENGTH + phase))


def seconds(duration):
    return np.arange(int(duration * RATE)) / RATE


def fade(sound, attack, release):
    """Linear attack and release, in seconds"""
    t = np.arange(len(sound)) / RATE
    end = len(sound) / RATE
    return sound * np.clip(t / attack, 0, 1) * np.clip((end - t) / release, 0, 1)


def saw(freq, t, brightness=4000):
    """Sum of harmonics up to `brightness` Hz, so it never aliases"""
    wave = np.zeros_like(t)
    for harmonic in range(1, max(2, int(brightness / freq) + 1)):
        rolloff = 1 / (1 + (harmonic * freq / brightness) ** 2)
        wave += np.sin(2 * np.pi * harmonic * freq * t) * rolloff / harmonic
    return wave


def thump(high, low, duration, bend=30):
    """Drum body: a sine falling from `high` to `low` Hz"""
    t = seconds(duration)
    phase = 2 * np.pi * (low * t + (high - low) * (1 - np.exp(-bend * t)) / bend)
    return fade(np.sin(phase) * np.exp(-5 * t / duration), 0.002, 0.02)


def noise_hit(duration):
    t = seconds(duration)
    return fade(rng.standard_normal(len(t)) * np.exp(-6 * t / duration), 0.001, 0.01)


def metal(freq, duration):
    """Struck metal: inharmonic partials"""
    t = seconds(duration)
    wave = sum(
        np.sin(2 * np.pi * freq * ratio * t + ratio) * np.exp(-(3 + ratio) * t / duration) / ratio**0.7
        for ratio in (1, 2.76, 5.4, 8.93)
    )
    return fade(wave, 0.001, 0.02)


def dread():
    """Always there: a low drone, wind over the ruins and a lonely bell"""
    drone = silence()
    for group, root in enumerate(ROOTS):
        # Neighbour chords overlap for one bar
        t = seconds((4 * BAR + BAR) / RATE)
        start = 4 * group * BAR
        for note, detune, gain, pan in (
            (root, 0.997, 0.5, -0.6),
            (root, 1.003, 0.5, 0.6),
            (root + 7, 1.001, 0.22, -0.3),
            (root + 12, 0.999, 0.25, 0.3),
        ):
            voice = saw(hz(note) * detune, t, 500)
            add(drone, start, fade(voice, BAR / RATE, BAR / RATE), gain, pan)
    drone *= (0.7 + 0.3 * lfo(8))[:, None]

    wind = rng.standard_normal((LENGTH, 2))
    low_wind = highpass(lowpass(wind, 420, 3), 180, 2)
    high_wind = highpass(lowpass(wind, 1100, 3), 600, 3)
    wind = low_wind * lfo(3)[:, None] + high_wind * (lfo(5, 0.3) * lfo(2))[:, None]

    bell = silence()
    # (bar, sixteenth, note): D, E flat, A flat... the minor second and the tritone
    for bar, step, note in (
        (0, 0, 74), (1, 8, 75), (2, 8, 69), (4, 0, 74), (5, 8, 77), (6, 8, 76),
        (8, 0, 75), (9, 8, 74), (10, 8, 69), (12, 0, 73), (13, 8, 76), (14, 8, 75),
    ):
        add(bell, bar * BAR + step * STEP, metal(hz(note), 3.5), 0.16, 0.4 * (-1) ** bar)
    return reverb(drone * 0.55 + wind * 0.9 + reverb(bell, 5, 1.6), 3, 0.35)


def heartbeat():
    """Level 1: a heart beating twice a bar, and a clock"""
    heart, clock = silence(), silence()
    for beat in range(0, BARS * 4, 2):
        start = beat * 4 * STEP
        add(heart, start, thump(95, 46, 0.35), 1.0)
        add(heart, start + 2.6 * STEP, thump(80, 42, 0.4), 0.7)
    for beat in range(BARS * 4):
        add(clock, beat * 4 * STEP, metal(1900 if beat % 2 else 1500, 0.09), 0.13, 0.5 if beat % 2 else -0.5)
    return heart + reverb(clock, 1.8, 0.8)


def pursuit():
    """Level 2: a bass that never stops running"""
    bass, toms = silence(), silence()
    pattern = [0, 0, 12, 0, 1, 0, 0, 12, 0, 0, 12, 0, 1, 0, 6, 1]
    for bar in range(BARS):
        for step, offset in enumerate(pattern):
            t = seconds(0.17)
            freq = hz(root_of_bar(bar) + offset)
            accent = 1.0 if step % 4 == 0 else 0.7
            # The bass gets brighter along the loop
            pluck = saw(freq, t, 500 + 700 * bar / BARS) * np.exp(-9 * t)
            add(bass, bar * BAR + step * STEP, fade(np.tanh(1.8 * pluck), 0.004, 0.03), accent)
        if bar % 4 == 3:
            for index, step in enumerate((8, 10, 12, 13, 14, 15)):
                add(toms, bar * BAR + step * STEP, thump(170 - 12 * index, 80 - 5 * index, 0.4), 0.8, 0.6 - 0.24 * index)
    return bass * 0.55 + reverb(toms, 1.6, 0.6)


def swarm():
    """Level 3: strings sawing at a minor second, over a cluster that swells"""
    strings, cluster = silence(), silence()
    pattern = [12, 13, 12, 15, 12, 13, 12, 18, 12, 13, 12, 15, 19, 18, 15, 13]
    for bar in range(BARS):
        for step, offset in enumerate(pattern):
            t = seconds(0.13)
            note = root_of_bar(bar) + 12 + offset
            bow = sum(saw(hz(note) * detune, t, 3200) for detune in (0.994, 1.0, 1.006))
            accent = 1.0 if step % 4 == 0 else 0.6
            add(strings, bar * BAR + step * STEP, fade(bow, 0.012, 0.05), 0.2 * accent, 0.45 * (-1) ** step)
    for group, root in enumerate(ROOTS):
        t = seconds(4 * BAR / RATE)
        swell = (t / t[-1]) ** 2
        vibrato = 0.004 * np.sin(2 * np.pi * 5.5 * t) / 5.5
        for offset, pan in ((36, -0.8), (37, 0.8), (42, 0.0)):
            voice = saw(hz(root + offset), t + vibrato, 3500) * swell
            add(cluster, 4 * group * BAR, fade(voice, 0.1, 0.12), 0.2, pan)
    return reverb(highpass(strings + cluster, 180), 2.2, 0.5)


def assault():
    """Level 4: industrial drums"""
    kick, snare, hats = silence(), silence(), silence()
    for bar in range(BARS):
        start = bar * BAR
        for step in (0, 3, 6, 8, 11, 14):
            add(kick, start + step * STEP, np.tanh(3 * thump(190, 48, 0.28, 45)), 0.9 if step % 8 == 0 else 0.65)
        rolls = (4, 12) if bar % 4 != 3 else (4, 10, 12, 13, 14, 15)
        for step in rolls:
            add(snare, start + step * STEP, noise_hit(0.22), 0.33)
            add(snare, start + step * STEP, thump(260, 170, 0.16), 0.5)
            add(snare, start + step * STEP, metal(410, 0.5), 0.16, 0.3)
        for step in range(16):
            add(hats, start + step * STEP, noise_hit(0.05), 0.24 if step % 4 == 2 else 0.13, 0.35)
    return kick + reverb(highpass(snare, 140), 1.2, 0.35) + highpass(hats, 7000)


def apocalypse():
    """Level 5: air-raid siren, brass blasts and a choir"""
    # Two sirens, whole cycles over the loop; the phase is made to close on the loop point
    siren = silence()
    for cycles, low, high, pan in ((4, 293.7, 622.3, -0.5), (4, 311.1, 659.3, 0.5)):
        sweep = lfo(cycles, 0.0 if pan < 0 else 0.12) ** 0.6
        freq = low * (high / low) ** sweep
        turns = np.cumsum(freq) / RATE
        turns *= round(turns[-1]) / turns[-1]
        wave = sum(np.sin(2 * np.pi * n * turns) / n for n in (1, 2, 3, 4, 5))
        add(siren, 0, wave * (0.35 + 0.65 * sweep), 0.16, pan)

    brass, choir = silence(), silence()
    for bar in range(BARS):
        root = root_of_bar(bar)
        if bar % 2 == 0:
            t = seconds(1.9)
            blast = sum(saw(hz(root + offset) * detune, t, 1500)
                        for offset in (0, 7, 12, 13) for detune in (0.995, 1.005))
            add(brass, bar * BAR, np.tanh(fade(blast, 0.03, 0.9) * np.exp(-1.1 * t)), 0.75)
        if bar % 4 == 3:
            for step in (8, 11, 14):
                t = seconds(0.3)
                stab = sum(saw(hz(root + offset), t, 2200) for offset in (12, 13, 18))
                add(brass, bar * BAR + step * STEP, np.tanh(fade(stab, 0.01, 0.15)), 0.5)
    for group, root in enumerate(ROOTS):
        t = seconds(4.5 * BAR / RATE)
        for index, offset in enumerate((24, 25, 31, 36)):
            wobble = 0.006 * np.sin(2 * np.pi * (4.7 + 0.3 * index) * t) / 5
            add(choir, 4 * group * BAR, fade(saw(hz(root + offset), t + wobble, 2600), 0.6, 1.1), 0.2, 0.5 * index - 0.75)
    # The formants of an "ah"
    choir = spectrum_filter(
        choir, lambda f: 0.1 + np.exp(-(((f - 700) / 160) ** 2)) + 0.7 * np.exp(-(((f - 1150) / 200) ** 2)))
    return reverb(siren + brass * 0.7 + choir, 3, 0.55)


# File name, composer and loudness (RMS) before the final normalization
LAYERS = [
    ("0_dread", dread, 0.10),
    ("1_heartbeat", heartbeat, 0.085),
    ("2_pursuit", pursuit, 0.095),
    ("3_swarm", swarm, 0.07),
    ("4_assault", assault, 0.12),
    ("5_apocalypse", apocalypse, 0.105),
]


def main():
    output = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent.parent / "assets/music"
    output.mkdir(parents=True, exist_ok=True)

    tracks = []
    for _, compose, loudness in LAYERS:
        track = highpass(compose(), 28)
        tracks.append(track * loudness / np.sqrt((track**2).mean()))

    # A single gain for all the layers keeps their balance. The mix can peak with any number of
    # layers playing, not only with all of them.
    peak = np.abs(np.cumsum(tracks, axis=0)).max()
    for (name, _, _), track in zip(LAYERS, tracks):
        path = output / f"{name}.ogg"
        with sf.SoundFile(path, "w", RATE, 2, format="OGG", subtype="VORBIS", compression_level=0.7) as file:
            # Short blocks: libsndfile overflows its stack on a long Vorbis write
            for block in np.array_split(track * MIX_PEAK / peak, LENGTH // 4096):
                file.write(block)
        print(f"{path}: {path.stat().st_size // 1024} KiB")


if __name__ == "__main__":
    main()
