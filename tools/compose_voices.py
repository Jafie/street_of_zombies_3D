"""Compose the voices: writes the cries of the characters in assets/sounds/.

    pip install numpy soundfile
    python tools/compose_voices.py

Everything is synthesized here, no sample is used. A voice is made like the real ones: the vocal
cords give a buzz, and the throat and the mouth resonate at a few frequencies, the formants, which
make the vowel. Moving the formants goes from one vowel to the next.

The zombies have a simple voice, which suits them. The player has a more faithful one: no two pulses
of the vocal cords are the same, and the voice goes from tense to breathy as it dies away.

The curves (pitch, formants, loudness) are lists of (time in seconds, value) points.
"""

import sys
from pathlib import Path

import numpy as np
import soundfile as sf

RATE = 44100
PEAK = 0.9
# Width of each formant, in Hz: the narrower, the more it rings
BANDWIDTHS = (90, 110, 170, 250, 300)

rng = np.random.default_rng(666)


def seconds(duration):
    return np.arange(int(duration * RATE)) / RATE


def curve(points, t):
    times, values = zip(*points)
    return np.interp(t, times, values)


def smooth_noise(t, speed):
    """Random wave between about -1 and 1, changing `speed` times per second"""
    knots = rng.uniform(-1, 1, int(t[-1] * speed) + 3)
    return np.interp(t * speed, np.arange(len(knots)), knots)


def resonate(sound, freqs, bandwidth):
    """Resonance whose frequency follows `freqs`, with the same gain for the lowest frequencies"""
    radius = np.exp(-np.pi * np.broadcast_to(bandwidth, len(sound)) / RATE)
    b = 2 * radius * np.cos(2 * np.pi * freqs / RATE)
    c = -radius * radius
    a = 1 - b - c
    output = np.zeros_like(sound)
    last, before_last = 0.0, 0.0
    for i in range(len(sound)):
        value = a[i] * sound[i] + b[i] * last + c[i] * before_last
        output[i] = value
        last, before_last = value, last
    return output


def band(sound, low, high, low_order=6, silence=0):
    """Keep what is between two frequencies. Without some `silence` after it, in samples, the start
    of the sound spills a little over its end."""
    size = len(sound) + silence
    freqs = np.maximum(np.fft.rfftfreq(size, 1 / RATE), 1e-3)
    gains = 1 / np.sqrt((1 + (low / freqs) ** low_order) * (1 + (freqs / high) ** 6))
    return np.fft.irfft(np.fft.rfft(sound, size) * gains, size)[: len(sound)]


def vocal_cords(t, pitch, roughness):
    """Buzz of the vocal cords. `roughness`, from 0 to 1, makes the pulses uneven: a growl."""
    pitch = pitch * (1 + (0.01 + 0.08 * roughness) * smooth_noise(t, 70))
    turns = np.cumsum(pitch) / RATE
    phase = turns % 1

    # The cords open slowly and close at once, then stay closed
    opening, closing = 0.45, 0.16
    flow = np.where(
        phase < opening,
        0.5 - 0.5 * np.cos(np.pi * phase / opening),
        np.where(phase < opening + closing, np.cos(np.pi / 2 * (phase - opening) / closing), 0.0),
    )
    # One pulse out of two is weaker, and each has its own strength
    pulse = turns.astype(int)
    strengths = 1 - roughness * rng.uniform(0, 0.5, pulse[-1] + 1)
    strengths[1::2] *= 1 - 0.55 * roughness
    # What leaves the mouth is the change of the air flow
    return np.diff(flow * strengths[pulse], prepend=0.0) * RATE / 1000, flow


def voice(t, pitch, formants, loudness, roughness, breath):
    """Someone, or something, saying a vowel. `formants` has one curve per formant."""
    pitch = curve(pitch, t)
    buzz, flow = vocal_cords(t, pitch, roughness)
    # The air is heard mostly while the cords are open
    air = band(rng.standard_normal(len(t)), 400, 6000) * (0.3 + 0.7 * flow)
    sound = (buzz + breath * air) * curve(loudness, t)
    for points, bandwidth in zip(formants, BANDWIDTHS):
        sound = resonate(sound, curve(points, t), bandwidth * (1 + 0.5 * roughness))
    return sound


def normalize(sound):
    return sound / np.abs(sound).max()


def finish(sound):
    sound = band(sound, 60, 9000)
    # Nothing shall click at the end
    sound[-RATE // 100:] *= np.linspace(1, 0, RATE // 100)
    # Rounding the peaks off makes it louder, to be heard over the music
    return np.tanh(1.8 * normalize(sound))


def zombie_hit():
    """A short, hoarse "uh" """
    t = seconds(0.3)
    return finish(voice(
        t,
        pitch=[(0, 105), (0.05, 122), (0.3, 72)],
        formants=[
            [(0, 560), (0.06, 610), (0.3, 470)],
            [(0, 1080), (0.3, 960)],
            [(0, 2250)],
            [(0, 3100)],
            [(0, 3900)],
        ],
        loudness=[(0, 0), (0.012, 1), (0.1, 0.85), (0.2, 0.3), (0.29, 0)],
        roughness=0.6,
        breath=0.35,
    ))


def zombie_death():
    """A long "urrg" going down, choked at the end"""
    t = seconds(0.95)
    # The tongue rolls the "r"
    roll = 1 - curve([(0, 0), (0.18, 0), (0.3, 0.5), (0.62, 0.55), (0.72, 0)], t) * (
        0.5 + 0.5 * np.sin(2 * np.pi * 25 * t))
    groan = voice(
        t,
        pitch=[(0, 100), (0.1, 128), (0.4, 88), (0.75, 58), (0.95, 48)],
        formants=[
            [(0, 540), (0.12, 590), (0.35, 480), (0.62, 430), (0.74, 230), (0.95, 200)],
            # The second and third formants meet when the back of the tongue closes the mouth: a "g"
            [(0, 1050), (0.2, 1080), (0.45, 1180), (0.62, 1250), (0.74, 1650)],
            [(0, 2250), (0.2, 2050), (0.45, 1620), (0.62, 1640), (0.74, 1900)],
            [(0, 3000)],
            [(0, 3800)],
        ],
        loudness=[(0, 0), (0.02, 0.9), (0.15, 1), (0.62, 0.8), (0.74, 0.22), (0.82, 0.12), (0.86, 0)],
        roughness=0.85,
        breath=0.4,
    )
    release = band(rng.standard_normal(len(t)), 900, 2200)
    release *= curve([(0, 0), (0.835, 0), (0.84, 1), (0.86, 0.35), (0.94, 0)], t)
    return finish(normalize(groan * roll) + 0.16 * normalize(release))


def human_pulse(phase, laxness):
    """One period of the vocal cords, by the Liljencrants-Fant model: the change of the air flow.
    `laxness` goes from 0.3, a tense voice, to 2.7, a breathy one."""
    back = (-1 + 4.8 * laxness) / 100
    skew = (22.4 + 11.8 * laxness) / 100
    peak = 2 * (0.11 * laxness / (0.5 + 1.2 * skew) - back) / skew
    closing = min(peak * (1 + skew), 0.97)
    back = max(min(back, (1 - closing) * 0.6), 0.002)
    decay = 1 / back
    for _ in range(60):
        decay = (1 - np.exp(-decay * (1 - closing))) / back

    def flow_change(growth, x):
        opened = np.exp(growth * (x - closing)) * np.sin(np.pi * x / peak) / np.sin(np.pi * closing / peak)
        closed = (np.exp(-decay * (x - closing)) - np.exp(-decay * (1 - closing))) / (decay * back)
        return -np.where(x < closing, opened, closed)

    # Find the growth for which all the air let in is let out by the end of the period
    grid = np.linspace(0, 1, 2000, endpoint=False)
    low, high = -40.0, 200.0
    for _ in range(50):
        middle = (low + high) / 2
        if flow_change(middle, grid).sum() > 0:
            low = middle
        else:
            high = middle
    return flow_change((low + high) / 2, phase)


def human_cords(duration, pitch, laxness, loudness, roughness, rng):
    """Buzz of the vocal cords, and how open they are. Each pulse differs a little from the last."""
    # Drawn at a higher rate, or the sharp edges of the pulses would whistle
    over = 4
    rate = RATE * over
    count = int(duration * RATE) * over
    pulses = np.zeros(count)
    time, drift, is_weak = 0.004, 0.0, False
    while time < duration - 0.02:
        rough = curve(roughness, time)
        # The pitch wanders slowly, plus a small accident at each pulse
        drift = 0.8 * drift + rng.normal(0, 0.006)
        period = (1 + drift + rng.normal(0, 0.006 + 0.035 * rough)) / curve(pitch, time)
        strength = curve(loudness, time) * (1 + rng.normal(0, 0.03 + 0.12 * rough))
        if is_weak:
            strength *= 1 - 0.45 * rough
            period *= 1 + 0.05 * rough
        start, end = int(np.ceil(time * rate)), min(int(np.ceil((time + period) * rate)), count)
        phase = (np.arange(start, end) / rate - time) / period
        pulses[start:end] += strength * human_pulse(phase, max(curve(laxness, time), 0.32))
        time += period
        is_weak = not is_weak
    buzz = np.fft.irfft(np.fft.rfft(pulses)[: count // over // 2 + 1], count // over) / over
    flow = np.maximum(np.cumsum(pulses)[::over], 0)
    return buzz, flow / flow.max()


def human_mouth(sound, t, formants, flow):
    for i, (points, bandwidth) in enumerate(zip(formants, (80, 100, 150, 220, 280))):
        # The throat rings less while the cords are open
        damping = 1 + (1.0 if i == 0 else 0.4) * flow
        sound = resonate(sound, curve(points, t), bandwidth * damping)
    # Without the highest resonances, the voice seems to come from behind a door
    for freq in range(5500, 11000, 1000):
        sound = resonate(sound, np.full(len(t), freq), 0.08 * freq)
    # A mouth wide open lets the high frequencies out: up to 12 dB more
    size = len(sound) + RATE // 4
    freqs = np.fft.rfftfreq(size, 1 / RATE)
    gains = 10 ** (12 / 20 * freqs**2 / (freqs**2 + 1900**2))
    return np.fft.irfft(np.fft.rfft(sound, size) * gains, size)[: len(sound)]


def human_voice(t, pitch, laxness, formants, loudness, roughness, breath, rng):
    """Someone saying a vowel. Every setting is a curve, and `formants` has one per formant."""
    buzz, flow = human_cords(len(t) / RATE, pitch, laxness, loudness, roughness, rng)
    air = band(rng.standard_normal(len(t)), 300, 9000, low_order=4, silence=RATE // 4)
    # The air leaves in puffs while the voice sounds, then blows steadily
    voiced = np.clip(curve(loudness, t) * 3, 0, 1)
    air *= curve(breath, t) * (1 - voiced + voiced * (0.25 + 0.75 * flow))
    air = 1.2 * np.diff(air, prepend=0.0) + 0.25 * air
    return human_mouth(buzz + 0.5 * air, t, formants, flow)


def human_finish(sound, rng):
    sound = np.tanh(1.3 * normalize(band(sound, 75, 13000, low_order=4, silence=RATE // 4)))
    # A hint of the street around: faint echoes in the first hundredths of a second
    length = int(0.07 * RATE)
    echoes = rng.standard_normal(length) * np.exp(-np.arange(length) / (0.016 * RATE))
    echoes[: int(0.004 * RATE)] = 0
    echoes = band(echoes, 200, 4500, low_order=4, silence=RATE // 4)
    echoes *= 0.16 / np.sqrt((echoes**2).sum())
    result = np.convolve(sound, echoes)
    result[: len(sound)] += sound
    result = np.tanh(1.5 * normalize(result))
    result[-RATE // 50:] *= np.linspace(1, 0, RATE // 50)
    return result


def player_hit():
    """A sharp "ah!", out of breath at the end"""
    return human_finish(
        human_voice(
            seconds(0.33),
            pitch=[(0, 180), (0.04, 248), (0.09, 240), (0.2, 160), (0.33, 120)],
            laxness=[(0, 0.36), (0.09, 0.396), (0.18, 0.936), (0.28, 1.8)],
            formants=[
                [(0, 700), (0.05, 800), (0.25, 660)],
                [(0, 1300), (0.05, 1340), (0.25, 1200)],
                [(0, 2600)],
                [(0, 3500)],
                [(0, 4500)],
            ],
            loudness=[(0, 0.5), (0.02, 1), (0.12, 0.9), (0.2, 0.35), (0.26, 0)],
            roughness=[(0, 0.35), (0.05, 0.18), (0.2, 0.2)],
            breath=[(0, 0.05), (0.1, 0.09), (0.2, 0.17), (0.26, 0.12), (0.32, 0)],
            # The accidents of this voice were chosen by ear: another seed is another "ah!"
            rng=np.random.default_rng(55),
        ),
        np.random.default_rng(1),
    )


def transformation_heartbeat():
    """The heart of the player, about to stop: two dull thumps"""
    t = seconds(0.55)

    def thump(start, pitch, strength):
        age = np.maximum(t - start, 0)
        # The skin of a drum, which relaxes at once
        body = np.sin(2 * np.pi * np.cumsum(pitch * (1 + 1.3 * np.exp(-age * 45))) / RATE)
        # Small speakers cannot play the lowest notes: the harmonics let them be heard
        body = np.tanh(2.2 * body)
        return strength * body * np.exp(-age * 17) * np.clip(age / 0.006, 0, 1)

    sound = thump(0.01, 58, 1) + thump(0.23, 70, 0.7)
    sound = band(sound, 35, 900)
    sound[-RATE // 50:] *= np.linspace(1, 0, RATE // 50)
    return np.tanh(1.4 * normalize(sound))


def transformation_crack():
    """Bones breaking inside of a body: a burst of dry snaps, and the flesh around"""
    rng = np.random.default_rng(13)
    t = seconds(0.6)
    snaps = np.zeros(len(t))
    # A few loud snaps, each with small ones right after it
    for start, strength in [(0.015, 1.0), (0.07, 0.55), (0.16, 0.85), (0.205, 0.4), (0.31, 0.6)]:
        for _ in range(6):
            time = start + rng.exponential(0.012)
            begin = int(time * RATE)
            size = min(int(0.03 * RATE), len(t) - begin)
            age = np.arange(size) / RATE
            ring = sum(
                np.sin(2 * np.pi * freq * age + rng.uniform(0, 6)) * np.exp(-age * decay)
                for freq, decay in [
                    (rng.uniform(700, 1100), 260),
                    (rng.uniform(1700, 2600), 420),
                    (rng.uniform(3200, 4800), 700),
                ]
            )
            click = rng.standard_normal(size) * np.exp(-age * 900)
            snaps[begin:begin + size] += strength * rng.uniform(0.35, 1) * (0.6 * ring + click)
    # The flesh: wet, low, and following the snaps
    flesh = band(rng.standard_normal(len(t)), 140, 700, silence=RATE // 4)
    flesh *= 0.5 + 0.5 * smooth_noise(t, 60)
    flesh *= curve([(0, 0), (0.03, 1), (0.12, 0.45), (0.18, 0.9), (0.33, 0.6), (0.55, 0)], t)
    sound = normalize(band(snaps, 250, 9000, silence=RATE // 4)) + 0.42 * normalize(flesh)
    return human_finish(sound, np.random.default_rng(2))


def transformation_moan():
    """The voice of the player in pain, which becomes the one of a zombie"""
    t = seconds(1.75)
    human = normalize(human_voice(
        t,
        pitch=[(0, 165), (0.18, 215), (0.5, 196), (0.75, 208), (1.1, 150), (1.75, 88)],
        laxness=[(0, 0.9), (0.2, 0.45), (0.7, 0.5), (1.2, 0.7), (1.75, 1.4)],
        formants=[
            # "aaah" closing to "ooh"
            [(0, 480), (0.2, 720), (0.8, 690), (1.3, 520), (1.75, 430)],
            [(0, 1150), (0.2, 1230), (0.8, 1180), (1.3, 950), (1.75, 860)],
            [(0, 2500)],
            [(0, 3450)],
            [(0, 4400)],
        ],
        loudness=[(0, 0), (0.12, 0.75), (0.3, 1), (0.55, 0.7), (0.75, 1), (1.3, 0.6), (1.7, 0)],
        roughness=[(0, 0.2), (0.6, 0.45), (1.2, 1)],
        breath=[(0, 0.12), (0.5, 0.08), (1.3, 0.2), (1.7, 0.1), (1.75, 0)],
        rng=np.random.default_rng(21),
    ))
    zombie = normalize(voice(
        t,
        pitch=[(0, 108), (0.6, 104), (1.1, 82), (1.75, 52)],
        formants=[
            [(0, 560), (0.8, 580), (1.3, 480), (1.75, 400)],
            [(0, 1080), (0.8, 1060), (1.75, 900)],
            [(0, 2250)],
            [(0, 3100)],
            [(0, 3900)],
        ],
        loudness=[(0, 0), (0.5, 0.2), (0.8, 0.9), (1.35, 1), (1.72, 0)],
        roughness=0.8,
        breath=0.4,
    ))
    # Both are heard at the same time in the middle: two throats in one
    turned = curve([(0.35, 0), (1.25, 1)], t)
    return human_finish(
        human * np.cos(turned * np.pi / 2) + 1.1 * zombie * np.sin(turned * np.pi / 2),
        np.random.default_rng(3),
    )


def transformation_growl():
    """The first growl of a new zombie: "rrraaah" """
    t = seconds(1.25)
    roll = 1 - curve([(0, 0.55), (0.25, 0.5), (0.45, 0.12), (0.8, 0.15), (1.1, 0.5)], t) * (
        0.5 + 0.5 * np.sin(2 * np.pi * np.cumsum(curve([(0, 24), (1.25, 17)], t)) / RATE))
    pitch = [(0, 62), (0.2, 82), (0.45, 132), (0.75, 118), (1.25, 56)]
    formants = [
        [(0, 330), (0.25, 420), (0.45, 740), (0.8, 690), (1.25, 420)],
        [(0, 1000), (0.45, 1220), (0.8, 1160), (1.25, 920)],
        [(0, 2050), (0.45, 2400), (1.25, 2100)],
        [(0, 3100)],
        [(0, 3900)],
    ]
    loudness = [(0, 0), (0.05, 0.45), (0.25, 0.6), (0.45, 1), (0.8, 0.85), (1.2, 0)]
    growl = voice(t, pitch, formants, loudness, roughness=0.95, breath=0.5)
    # A larger throat, an octave below
    chest = voice(
        t, [(time, hz / 2) for time, hz in pitch], formants, loudness, roughness=0.7, breath=0.2
    )
    return human_finish(
        (normalize(growl) + 0.55 * normalize(chest)) * roll, np.random.default_rng(4)
    )


VOICES = {
    "zombie_hit": zombie_hit,
    "zombie_death": zombie_death,
    "player_hit": player_hit,
    "transformation_heartbeat": transformation_heartbeat,
    "transformation_crack": transformation_crack,
    "transformation_moan": transformation_moan,
    "transformation_growl": transformation_growl,
}


def main():
    output = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent.parent / "assets/sounds"
    output.mkdir(parents=True, exist_ok=True)

    for name, compose in VOICES.items():
        sound = compose()
        path = output / f"{name}.ogg"
        with sf.SoundFile(path, "w", RATE, 1, format="OGG", subtype="VORBIS", compression_level=0.5) as file:
            file.write(sound * PEAK / np.abs(sound).max())
        print(f"{path}: {len(sound) / RATE:.2f} s, {path.stat().st_size // 1024} KiB")


if __name__ == "__main__":
    main()
