"""The master bus of the start-up sound: low cut, mono bass, a bus
compressor, soft saturation and the film's loudness.

A port of cinetic's master.py (MIT, ../art/CREDITS.md).
"""

import numpy as np
from scipy import signal

from voices import SR, filt, hp, ns

# The film masters its whole soundtrack to -14 LUFS; over this passage that came to 1.05
# (a least-squares fit of this render against the film's own audio), so the sound is as
# loud as it is in the film.
GAIN = 1.05
CEILING = 0.77


def bus_comp(x, thr=-14.0, ratio=2.0, attack=0.015, release=0.12, rms=0.005, hop=48):
    det = signal.sosfilt(signal.butter(1, 1 / (2 * np.pi * rms), "low", fs=SR, output="sos"), np.mean(x ** 2, axis=1))
    nb = int(np.ceil(len(x) / hop))
    d = np.pad(det, (0, nb * hop - len(det)), mode="edge").reshape(nb, hop).max(axis=1)
    target = -np.maximum(0, 10 * np.log10(np.maximum(d, 1e-12)) - thr) * (1 - 1 / ratio)
    att, rel = np.exp(-hop / (attack * SR)), np.exp(-hop / (release * SR))
    g = np.empty(nb)
    cur = 0.0
    for i, v in enumerate(target.tolist()):
        cur = v + (cur - v) * (att if v < cur else rel)
        g[i] = cur
    gr = np.interp(np.arange(len(x)), np.arange(nb) * hop + hop / 2, g)
    return x * (10 ** (gr / 20))[:, None]


def finish(x):
    x = filt(x, hp(28, 2))
    mid = x.mean(axis=1, keepdims=True)  # mono below 120 Hz
    side = filt((x[:, :1] - x[:, 1:]) / 2, hp(120, 2))
    x = np.concatenate([mid + side, mid - side], axis=1)
    x = bus_comp(x)
    x = np.tanh(x * 0.9 * 1.15) / np.tanh(1.15)  # glue: soft saturation and a little air
    x = x + filt(x, signal.butter(1, 2500, "high", fs=SR, output="sos")) * 0.25
    x = x * GAIN
    peak = np.max(np.abs(x))
    if peak > CEILING:
        x *= CEILING / peak
    k = ns(0.003)
    x[:k] *= (0.5 - 0.5 * np.cos(np.pi * np.arange(k) / (k - 1)))[:, None]
    x[-480:] = 0
    return x
