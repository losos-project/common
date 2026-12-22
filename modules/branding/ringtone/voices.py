"""Phonk synthesis voices for the default incoming call ringtone:
808 cowbell, distorted 808 sub-bass, phonk kick, Memphis clap, trap
hi-hats, dark pad and a short lo-fi room reverb.

Deterministic (fixed seeds), using only numpy and scipy.
"""

import numpy as np
from scipy import signal

SR = 48000


def ns(d):
    return max(1, int(round(d * SR)))


def tt(d):
    return np.arange(ns(d)) / SR


def lp(f, order=2):
    return signal.butter(order, float(np.clip(f, 15, SR * 0.45)), "low", fs=SR, output="sos")


def hp(f, order=2):
    return signal.butter(order, float(np.clip(f, 15, SR * 0.45)), "high", fs=SR, output="sos")


def bp(lo, hi, order=2):
    f0 = float(np.clip(lo, 20, SR * 0.42))
    f1 = float(np.clip(hi, f0 + 20, SR * 0.45))
    return signal.butter(order, [f0, f1], "bandpass", fs=SR, output="sos")


def filt(x, sos):
    return signal.sosfilt(sos, x, axis=0)


def mtof(m):
    return 440.0 * 2 ** ((m - 69) / 12)


def sat(x, drive=2.0):
    return np.tanh(x * drive) / np.tanh(drive)


def pan2(x, pan=0.0):
    a = (float(np.clip(pan, -1, 1)) + 1) * np.pi / 4
    return np.stack([x * np.cos(a), x * np.sin(a)], axis=1)


def place_wrap(dst, x, t, gain=1.0, pan=0.0, tail=0.004):
    """Add x into circular stereo buffer dst at t seconds (wraps for seamless loops)."""
    n_dst = len(dst)
    i = int(round(t * SR)) % n_dst
    x = pan2(x, pan) if x.ndim == 1 else x.copy()
    nf = min(len(x), int(tail * SR))
    if nf > 1:
        x[-nf:] *= (np.cos(np.linspace(0, np.pi / 2, nf)) ** 2)[:, None]
    x *= gain
    pos = 0
    while pos < len(x):
        chunk = min(len(x) - pos, n_dst - i)
        dst[i : i + chunk] += x[pos : pos + chunk]
        pos += chunk
        i = 0


def cowbell(freq, d=0.22, accent=1.0, detune=0.004):
    """Classic drift-phonk 808 cowbell: dual inharmonic squares, bandpass & drive."""
    t = tt(d)
    f1 = float(freq)
    f2 = f1 * 1.481  # TR-808 540/800 Hz metallic ratio
    sq1 = np.sign(np.sin(2 * np.pi * f1 * t))
    sq2 = np.sign(np.sin(2 * np.pi * f2 * (1.0 + detune) * t + 0.4))
    sq3 = np.sign(np.sin(2 * np.pi * f1 * (1.0 - detune) * t + 1.1)) * 0.35
    raw = sq1 * 0.55 + sq2 * 0.50 + sq3
    tone = filt(raw, bp(max(220, f1 * 0.85), min(9500, f1 * 4.2), 2))
    env = (0.35 * np.exp(-t / 0.018) + 0.65 * np.exp(-t / (0.085 + 0.055 * accent)))
    env *= np.minimum(1.0, t / 0.0015)
    body = sat(tone * env * (1.6 + 0.8 * accent), 2.4)
    # Subtle stereo width via tiny Haas-like harmonic offset
    side = filt(sq2 * env, bp(f1 * 1.1, min(8500, f1 * 3.5), 2)) * 0.14
    return np.stack([body + side, body - side], axis=1)


def sub808(freq, d, glide_from=None, drive=3.1):
    """Distorted phonk 808 bass with punchy pitch drop and optional glide."""
    t = tt(d)
    f0 = float(freq)
    if glide_from is not None:
        f = f0 + (float(glide_from) - f0) * np.exp(-t / 0.045)
    else:
        f = f0 * (1.0 + 1.15 * np.exp(-t / 0.018))
    ph = 2 * np.pi * np.cumsum(f) / SR
    core = np.sin(ph) + 0.28 * np.sin(2 * ph + 0.2) + 0.10 * np.sin(3 * ph)
    env = np.minimum(1.0, t / 0.003) * np.exp(-t / max(0.28, d * 0.92))
    # Asymmetric soft clipping gives warm phonk 808 harmonics
    x = np.tanh((core * env + 0.05) * drive) / np.tanh(drive)
    x = filt(x, lp(420, 2))
    return filt(x, hp(28, 2))


def kick(d=0.19):
    """Hard-hitting phonk kick: fast pitch drop + crisp click transient."""
    t = tt(d)
    f = 46.0 + 135.0 * np.exp(-t / 0.024)
    body = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t / 0.068)
    click = np.sin(2 * np.pi * 1600 * t) * np.exp(-t / 0.003) * 0.35
    x = sat((body + click) * 1.45, 2.2) * np.minimum(1.0, t / 0.001)
    return filt(x, hp(32, 2))


def clap(d=0.20, seed=17):
    """Memphis phonk clap/snare: 3-burst pre-flam noise + snappy 195 Hz body."""
    t = tt(d)
    rng = np.random.default_rng(seed)
    noise = rng.standard_normal(len(t))
    burst = np.zeros_like(t)
    for off in (0.0, 0.011, 0.022):
        dt = np.maximum(0.0, t - off)
        mask = t >= off
        burst[mask] += np.exp(-dt[mask] / 0.012)
    tail = np.exp(-np.maximum(0.0, t - 0.022) / 0.055) * (t >= 0.022) * 0.65
    snare = filt(noise * (burst * 0.75 + tail), bp(900, 6800, 2))
    body = np.sin(2 * np.pi * (195.0 + 70.0 * np.exp(-t / 0.015)) * t) * np.exp(-t / 0.032) * 0.48
    return sat((snare + body) * 1.4, 2.0)


def hat(d=0.055, open_hat=False, seed=31):
    """Metallic TR-808 trap hi-hat with optional open tail."""
    t = tt(d)
    rng = np.random.default_rng(seed)
    metal = sum(np.sign(np.sin(2 * np.pi * f * t)) for f in (312, 468, 534, 712, 845, 1180)) / 6.0
    raw = metal * 0.65 + rng.standard_normal(len(t)) * 0.35
    tau = 0.075 if open_hat else 0.016
    env = np.exp(-t / tau) * np.minimum(1.0, t / 0.0008)
    return filt(raw * env, hp(6800, 2))


def dark_pad(midi_notes, d, seed=42):
    """Dark low-passed Memphis synth bed with subtle tape wobble."""
    t = tt(d)
    rng = np.random.default_rng(seed)
    wobble = 1.0 + 0.0025 * np.sin(2 * np.pi * 1.8 * t)
    out = np.zeros((len(t), 2))
    for k, m in enumerate(midi_notes):
        f0 = mtof(m) * wobble
        for det, pan in ((-0.08, -0.45), (0.08, 0.45)):
            ph = (rng.random() + np.cumsum(f0 * 2 ** (det / 12)) / SR) % 1.0
            out += pan2(2 * ph - 1, pan) * (0.28 / len(midi_notes))
    env = np.minimum(1.0, t / 0.08) * np.clip((d - t) / 0.14, 0, 1)
    return filt(out * env[:, None], lp(1050, 2))


def reverb_wrap(x, rt60=0.95, pre=0.016, lpf=3400, seed=9):
    """Circular stereo lo-fi room reverb so the loop wraps with zero seam."""
    n = len(x)
    m = ns(rt60 * 1.1)
    t = np.arange(m) / SR
    rng = np.random.default_rng(seed)
    ir = np.stack([rng.standard_normal(m), rng.standard_normal(m)], axis=1) * np.exp(-6.9 * t / rt60)[:, None]
    ir = filt(ir, lp(lpf, 1))
    ir = np.concatenate([np.zeros((ns(pre), 2)), ir])
    ir /= np.sqrt(np.sum(ir ** 2))
    out = np.zeros_like(x)
    for c in (0, 1):
        full = signal.fftconvolve(x[:, c], ir[:, c])
        out[:, c] = full[:n]
        tail = full[n:]
        if len(tail) > 0:
            out[: min(n, len(tail)), c] += tail[:n]
    return out
