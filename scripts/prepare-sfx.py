#!/usr/bin/env python3
"""Prepare a sound effect for the game.

Usage:
    python3 scripts/prepare-sfx.py <in-audio> <name> [--max 1.5] [--level 0.8]

Writes assets/sfx/<name>.wav: mono, 22.05 kHz, 16-bit WAV (tiny, and plays without delay),
- silence at the start trimmed (the sound must start the instant it is triggered),
- quiet tail trimmed and a 15 ms fade at the end (no click),
- cut to --max seconds,
- peak normalised to --level, so all effects sit at a similar volume.
Then add it to SFX_FILES in ui/audio.rs.
"""
import argparse
import os
import subprocess
import tempfile

import numpy as np
import soundfile as sf

RATE = 22_050


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("src")
    ap.add_argument("name")
    ap.add_argument("--max", type=float, default=1.5)
    ap.add_argument("--level", type=float, default=0.8)
    a = ap.parse_args()
    try:
        x, rate = sf.read(a.src, always_2d=True, dtype="float32")
    except RuntimeError:
        tmp = tempfile.NamedTemporaryFile(suffix=".wav", delete=False).name
        subprocess.run(["afconvert", "-f", "WAVE", "-d", "LEI16", a.src, tmp], check=True)
        x, rate = sf.read(tmp, always_2d=True, dtype="float32")
        os.unlink(tmp)
    x = x.mean(axis=1)
    peak = float(np.abs(x).max()) or 1.0
    loud = np.nonzero(np.abs(x) > peak * 0.02)[0]
    start = max(0, loud[0] - int(0.002 * rate))
    end = loud[-1] + int(0.01 * rate)
    x = x[start:end][: int(a.max * rate)]
    n = int(len(x) * RATE / rate)
    x = np.interp(np.linspace(0, len(x) - 1, n), np.arange(len(x)), x).astype(np.float32)
    f = min(len(x), int(0.015 * RATE))
    x[-f:] *= np.linspace(1, 0, f, dtype=np.float32)
    x = x / max(1e-6, float(np.abs(x).max())) * a.level
    os.makedirs("assets/sfx", exist_ok=True)
    out = os.path.join("assets", "sfx", a.name + ".wav")
    sf.write(out, x, RATE, subtype="PCM_16")
    print(f"{out}: {len(x) / RATE:.2f} s, {os.path.getsize(out) // 1024} KB (trimmed {start / rate * 1000:.0f} ms of lead-in)")


if __name__ == "__main__":
    main()
