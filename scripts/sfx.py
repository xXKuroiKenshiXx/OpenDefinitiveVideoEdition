"""Synthesize the sound effects in assets/sfx (our own work, released as CC0).

Standard library only. Run from the repository root:  python scripts/sfx.py
"""

import math
import pathlib
import random
import struct
import wave

RATE = 48000
OUT = pathlib.Path("assets/sfx")


def render(seconds, sample):
    return [sample(i / RATE, i / RATE / seconds) for i in range(int(RATE * seconds))]


def noise(seed):
    r = random.Random(seed)
    return lambda: r.uniform(-1.0, 1.0)


def lowpassed(seed, cutoff):
    """Noise through a one-pole low-pass whose cutoff (Hz) follows cutoff(progress)."""
    source, state = noise(seed), [0.0]

    def sample(progress):
        k = 1.0 - math.exp(-2.0 * math.pi * cutoff(progress) / RATE)
        state[0] += k * (source() - state[0])
        return state[0]

    return sample


def whoosh(seconds, top, seed):
    n = lowpassed(seed, lambda p: 200.0 + top * math.sin(math.pi * p) ** 2)
    return render(seconds, lambda t, p: n(p) * math.sin(math.pi * p) ** 2)


def click(seed, at, decay):
    n = noise(seed)
    return lambda t: n() * math.exp(-(t - at) / decay) if t >= at else 0.0


def shutter():
    first, second = click(3, 0.0, 0.008), click(4, 0.09, 0.014)
    return render(0.22, lambda t, p: first(t) + 0.8 * second(t))


def beep(frequency, seconds):
    return render(seconds, lambda t, p: math.sin(2 * math.pi * frequency * t) * min(1.0, t / 0.005, (seconds - t) / 0.02))


def impact():
    n = lowpassed(5, lambda p: 900.0 * (1.0 - p) + 60.0)
    return render(1.4, lambda t, p: math.sin(2 * math.pi * (45.0 * t + 12.0 * (1 - math.exp(-t * 14)))) * math.exp(-t * 3.2) + n(p) * math.exp(-t * 9))


def riser():
    n = lowpassed(6, lambda p: 150.0 + 6000.0 * p * p)
    return render(2.0, lambda t, p: (n(p) + 0.35 * math.sin(2 * math.pi * (110.0 * t + 110.0 * t * t))) * p * p * min(1.0, (1 - p) / 0.02))


def pop():
    return render(0.12, lambda t, p: math.sin(2 * math.pi * (300.0 * t + 2500.0 * t * t)) * math.exp(-t * 35))


SOUNDS = {
    "whoosh-fast": lambda: whoosh(0.45, 6000.0, 1),
    "whoosh-slow": lambda: whoosh(1.1, 3500.0, 2),
    "camera-shutter": shutter,
    "beep": lambda: beep(1000.0, 0.25),
    "countdown-beep": lambda: beep(440.0, 0.12),
    "impact": impact,
    "riser": riser,
    "pop": pop,
}


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, make in SOUNDS.items():
        data = make()
        peak = max(map(abs, data)) or 1.0
        with wave.open(str(OUT / f"{name}.wav"), "wb") as file:
            file.setnchannels(1)
            file.setsampwidth(2)
            file.setframerate(RATE)
            file.writeframes(b"".join(struct.pack("<h", int(v / peak * 0.89 * 32767)) for v in data))
        print(name)


if __name__ == "__main__":
    main()
