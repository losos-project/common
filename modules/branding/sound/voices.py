"""The building blocks of the start-up sound: sample-rate helpers, filters,
oscillators, envelopes and the four instruments the passage uses (a supersaw
pad, a sine bass, FM bells and a hall reverb).

A port of the parts of cinetic's synth.py that the passage uses
(https://github.com/Leonxlnx/cinetic, MIT, copyright 2026 Leonxlnx; the
licence is in ../art/CREDITS.md). Noise comes from fixed seeds, so the same
code always renders the same samples.
"""

import numpy as np
from scipy import signal

SR = 48000


def ns(d):
    return max(1, int(round(d * SR)))


def tt(d):
    return np.arange(ns(d)) / SR


def lp(f, order=2):
    return signal.butter(order, float(np.clip(f, 10, SR * 0.45)), "low", fs=SR, output="sos")


def hp(f, order=2):
    return signal.butter(order, float(np.clip(f, 10, SR * 0.45)), "high", fs=SR, output="sos")


def filt(x, sos):
    return signal.sosfilt(sos, x, axis=0)


def mtof(m):
    return 440.0 * 2 ** ((m - 69) / 12)


def _blep(ph, dt):
    y = np.zeros_like(ph)
    m1 = ph < dt
    t1 = ph[m1] / dt[m1]
    y[m1] = t1 + t1 - t1 * t1 - 1
    m2 = ph > 1 - dt
    t2 = (ph[m2] - 1) / dt[m2]
    y[m2] = t2 * t2 + t2 + t2 + 1
    return y


def sine(freq, d):
    return np.sin(2 * np.pi * np.cumsum(np.full(ns(d), float(freq))) / SR)


def saw(freq, d, phase0=0.0):
    """PolyBLEP band-limited saw."""
    f = np.full(ns(d), float(freq))
    ph, dt = (phase0 + np.cumsum(f) / SR) % 1.0, f / SR
    return 2 * ph - 1 - _blep(ph, dt)


def adsr(d, a=0.005, dcy=0.1, s=0.7, r=0.2):
    n = ns(d)
    env = np.full(n, float(s))
    na, nd, nr = min(n, max(1, int(a * SR))), int(dcy * SR), int(r * SR)
    env[:na] = np.linspace(0, 1, na)
    if na + nd < n:
        env[na:na + nd] = np.linspace(1, s, nd)
    if 0 < nr < n:
        env[-nr:] *= np.linspace(1, 0, nr) ** 1.5
    return env


def sat(x, drive=1.5):
    return np.tanh(x * drive) / np.tanh(drive)


def pan2(x, pan=0.0):
    a = (float(np.clip(pan, -1, 1)) + 1) * np.pi / 4
    return np.stack([x * np.cos(a), x * np.sin(a)], axis=1)


def place(dst, x, t, gain=1.0, pan=0.0, tail=0.006):
    """Add x into the stereo buffer dst at t seconds, with a short fade at its end."""
    i = int(round(t * SR))
    if i >= len(dst):
        return
    x = pan2(x, pan) if x.ndim == 1 else x.copy()
    nf = min(len(x), int(tail * SR))
    if nf > 1:
        x[-nf:] *= (np.cos(np.linspace(0, np.pi / 2, nf)) ** 2)[:, None]
    n = min(len(x), len(dst) - i)
    dst[i:i + n] += x[:n] * gain


# ---- instruments
def supersaw(freq, d, cutoff, a, r, seed, voices=5, detune=0.11):
    """Pad note: five saws spread over +-detune semitones and across the field."""
    rng = np.random.default_rng(seed)
    out = np.zeros((ns(d), 2))
    for v in range(voices):
        off = (v - (voices - 1) / 2) / ((voices - 1) / 2 + 1e-9) * detune
        s = saw(freq * 2 ** (off / 12), d, rng.random())
        ang = ((v / max(1, voices - 1) - 0.5) * 1.4 + 1) * np.pi / 4
        out[:, 0] += s * np.cos(ang)
        out[:, 1] += s * np.sin(ang)
    out = filt(out / voices, lp(cutoff, 2))
    return out * adsr(d, a, 0.3, 0.85, r)[:, None]


def bass(freq, d, drive=1.2, h2=0.22):
    """Sine bass with its 2nd harmonic and a little saw, low-passed and saturated."""
    x = sine(freq, d) + sine(freq * 2, d) * h2 + saw(freq, d) * 0.06
    x = sat(filt(x, lp(900, 2)), drive) * adsr(d, 0.006, 0.12, 0.8, 0.08)
    k = min(len(x), ns(0.4))
    x[-k:] *= np.linspace(1, 0, k)
    return x


def fm_bell(freq, d, index, ratio, tau):
    d = max(d, 5 * tau)
    t = tt(d)
    mod = np.sin(2 * np.pi * freq * ratio * t) * index * np.exp(-t / 0.35)
    x = np.sin(2 * np.pi * freq * t + mod) * np.exp(-t / tau)
    x += np.sin(2 * np.pi * freq * 2.0 * t) * np.exp(-t / (tau * 0.35)) * 0.15
    return x * np.minimum(1, t / 0.003)


def hall(rt60=2.8, pre=0.025, lpf=5500, seed=3):
    """Stereo noise-tail impulse response with air absorption, unit energy."""
    n = ns(rt60 * 1.2)
    t = np.arange(n) / SR
    rng = np.random.default_rng(seed)
    ir = np.stack([rng.standard_normal(n), rng.standard_normal(n)], axis=1) * np.exp(-6.9 * t / rt60)[:, None]
    ir = filt(ir, lp(lpf, 1))
    ir = np.concatenate([np.zeros((ns(pre), 2)), ir])
    return ir / np.sqrt(np.sum(ir ** 2))


def reverb(x):
    h = hall()
    return np.stack([signal.fftconvolve(x[:, c], h[:, c])[:len(x)] for c in (0, 1)], axis=1)
