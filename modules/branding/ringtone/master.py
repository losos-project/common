"""Master bus for the phonk ringtone: low cut, mono bass, punchy bus
compressor, warm tape saturation, click-free loop boundaries, and -1.2 dBFS
peak ceiling.
"""

import numpy as np
from scipy import signal

from voices import SR, filt, hp, lp, ns

CEILING = 0.87  # -1.2 dBFS


def bus_comp(x, thr=-12.0, ratio=3.0, attack=0.008, release=0.09, rms=0.004, hop=48):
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
    # Circular double-pass filter prevents start-of-loop transient clicks.
    n = len(x)
    x2 = np.concatenate([x, x], axis=0)
    x2 = filt(x2, hp(28, 2))
    mid = x2.mean(axis=1, keepdims=True)
    side = filt((x2[:, :1] - x2[:, 1:]) / 2, hp(130, 2))
    x2 = np.concatenate([mid + side, mid - side], axis=1)
    x2 = bus_comp(x2)
    # Subtle lo-fi Memphis tape warmth & soft clipping
    x2 = np.tanh(x2 * 1.35) / np.tanh(1.35)
    x2 = filt(x2, lp(13500, 1))
    x = x2[n:].copy()
    peak = np.max(np.abs(x))
    if peak > 0:
        x = x * (CEILING / peak)
    # 3 ms raised-cosine edges: zero click on initial start and on loop wrap
    k = ns(0.003)
    ramp = (0.5 - 0.5 * np.cos(np.pi * np.arange(k) / (k - 1)))[:, None]
    x[:k] *= ramp
    x[-k:] *= ramp[::-1]
    return x
