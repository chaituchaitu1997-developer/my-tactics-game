#!/usr/bin/env python3
"""Prepare a music file (WAV/MP3/...) for the game: small OGG that loops cleanly.

Usage:
    python3 scripts/prepare-music.py <in-audio> <track-name> [--seconds 60] [--quality 0.8] [--no-loop]
    python3 scripts/prepare-music.py <in-audio> <track-name> --start 24.1 --end 85.19   (loop section)

Writes assets/music/<track-name>.ogg:
- leading/trailing silence trimmed (a silent tail would pause the loop),
- optionally cut to --seconds (at a quiet moment near that length),
- a 30 ms crossfade of the end into the start, so the loop has no click (unless --no-loop,
  for jingles),
- normalised to a steady level,
- mono, 32 kHz, OGG Vorbis at --quality (0..1 compression level, higher = smaller; 0.8 is about 48 kbps).
Audio budget for the whole game: 5 MB (see docs/PROMPTS_AUDIO.md).

Needs: pip3 install --user soundfile ; macOS afconvert for MP3/AAC input.
"""
import argparse
import os
import subprocess
import sys
import tempfile

import numpy as np
import soundfile as sf

RATE = 32_000


def load(path):
    try:
        data, rate = sf.read(path, always_2d=True, dtype="float32")
    except RuntimeError:
        # MP3 / AAC: decode with macOS afconvert first.
        tmp = tempfile.NamedTemporaryFile(suffix=".wav", delete=False).name
        subprocess.run(["afconvert", "-f", "WAVE", "-d", "LEI16", path, tmp], check=True)
        data, rate = sf.read(tmp, always_2d=True, dtype="float32")
        os.unlink(tmp)
    return data.mean(axis=1), rate


def resample(x, rate, to):
    if rate == to:
        return x
    n = int(len(x) * to / rate)
    return np.interp(np.linspace(0, len(x) - 1, n), np.arange(len(x)), x).astype(np.float32)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("src")
    ap.add_argument("name")
    ap.add_argument("--seconds", type=float, default=0.0, help="cut to about this length (0 = keep)")
    ap.add_argument("--quality", type=float, default=0.8)
    ap.add_argument("--no-loop", action="store_true")
    ap.add_argument("--even", action="store_true", help="even out a crescendo: steady loudness through the section")
    ap.add_argument("--keep-level", action="store_true", help="do not normalise (source already levelled)")
    ap.add_argument("--fade", type=float, default=0.03, help="loop crossfade in seconds (longer hides a less exact loop)")
    ap.add_argument("--start", type=float, help="loop section start (seconds), e.g. after an intro")
    ap.add_argument("--end", type=float, help="loop section end (seconds); fine-tuned to match --start")
    a = ap.parse_args()

    x, rate = load(a.src)
    if a.start is not None and a.end is not None:
        # Fine-tune the end (within 25 ms) so the waveform there lines up with the start,
        # then keep exactly that section: the loop jumps from the end back to the start.
        s0, e0 = int(a.start * rate), int(a.end * rate)
        w, d = int(0.05 * rate), int(0.025 * rate)
        ref = x[s0: s0 + w]
        e = max(range(e0 - d, e0 + d), key=lambda i: float(np.dot(ref, x[i: i + w])))
        x = x[s0:e]
        print(f"loop section {a.start:.2f}-{e / rate:.3f} s")
    env = np.abs(x)
    if a.start is None:
        nz = np.nonzero(env > 0.003)[0]
        x = x[nz[0]: nz[-1] + 1]
    if a.seconds and len(x) > a.seconds * rate:
        # Cut at the quietest 50 ms window within 3 s of the requested length.
        target = int(a.seconds * rate)
        win = int(0.05 * rate)
        lo, hi = max(win, target - 3 * rate), min(len(x) - win, target + 3 * rate)
        best = min(range(lo, hi, win // 2), key=lambda i: float(np.abs(x[i - win: i]).mean()))
        x = x[:best]
    x = resample(x, rate, RATE)
    if a.even:
        # Smooth loudness curve (3 s windows), then a gain that flattens it, so a track
        # that keeps getting louder loops without a volume jump.
        w = 3 * RATE
        env = np.sqrt(np.convolve(x * x, np.ones(w) / w, mode="same")) + 1e-4
        k = np.ones(w // 2) / (w // 2)
        env = np.convolve(np.pad(env, (w // 4, w // 4), mode="edge"), k, mode="same")[w // 4: -w // 4]
        x = (x * (float(np.median(env)) / env)).astype(np.float32)
    if not a.no_loop:
        n = int(a.fade * RATE)
        fade = np.linspace(0, 1, n, dtype=np.float32)
        x[:n] = x[:n] * fade + x[-n:] * (1 - fade)
        x = x[:-n]
    else:
        n = int(0.2 * RATE)
        x[-n:] *= np.linspace(1, 0, n, dtype=np.float32)
    if not a.keep_level:
        x = x / max(1e-6, float(np.abs(x).max())) * 0.89
    os.makedirs("assets/music", exist_ok=True)
    out = os.path.join("assets", "music", a.name + ".ogg")
    sf.write(out, x, RATE, format="OGG", subtype="VORBIS", compression_level=a.quality)
    kb = os.path.getsize(out) / 1024
    secs = len(x) / RATE
    print(f"{out}: {secs:.1f} s, {kb:.0f} KB ({kb * 8 / secs:.0f} kbps)")
    total = sum(os.path.getsize(os.path.join("assets/music", f)) for f in os.listdir("assets/music"))
    if os.path.isdir("assets/sfx"):
        total += sum(os.path.getsize(os.path.join("assets/sfx", f)) for f in os.listdir("assets/sfx"))
    print(f"all audio now: {total / 1024 / 1024:.2f} MB of the 5 MB budget")


if __name__ == "__main__":
    sys.exit(main())
