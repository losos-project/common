"""Phonk remix of Windows Phone 8.1 Ringtones — Trance (140 BPM, E minor).

8-bar seamless loop (13.714 s):
- Bars 1–4: The Trance dotted-16th hook (C5-G5 / A4-E5-D5 / F#5-E5-B4 /
  F#5-G4-D5-G5) played on a saturated 808 cowbell over distorted 808
  sub-bass (C2 -> A1 -> E2 -> G1/D2), phonk kick, Memphis clap and trap hats.
- Bars 5–8: The ascending Trance climax (G5 -> A5 -> B5 -> D6/E6 turnaround)
  on octave-layered cowbell and dark Memphis pad, wrapping seamlessly to bar 1.
"""

import numpy as np

from voices import (
    SR,
    clap,
    cowbell,
    dark_pad,
    filt,
    hat,
    hp,
    kick,
    mtof,
    ns,
    place_wrap,
    reverb_wrap,
    sub808,
)

BPM = 140.0
BEAT = 60.0 / BPM
STEP = BEAT / 4.0
BAR = 16 * STEP
BARS = 8
DUR = BARS * BAR

# Bars 1–4: exact 16th-note Windows Phone 8.1 Trance hook transcribed to MIDI.
HOOK_BARS = (
    (72, 72, 79, 72, 72, 79, 72, 72, 79, 72, 72, 79, 72, 72, 79, 72),  # C
    (76, 69, 76, 67, 69, 76, 76, 69, 76, 69, 69, 74, 69, 69, 74, 69),  # Am
    (78, 76, 76, 71, 76, 76, 76, 71, 76, 76, 76, 76, 71, 76, 76, 71),  # Em
    (78, 67, 78, 74, 78, 78, 67, 74, 78, 67, 67, 79, 74, 67, 79, 79),  # G/D
)

# Bars 5–8: ascending lead (G5 -> A5 -> B5 -> D6/E6 turnaround) over Trance arp.
CLIMAX_LEAD = (
    (0, 79), (2, 79), (5, 79), (8, 79), (11, 79), (14, 79),  # Bar 5: G5
    (16, 81), (18, 81), (21, 81), (24, 81), (27, 81), (30, 81),  # Bar 6: A5
    (32, 83), (34, 83), (37, 83), (40, 83), (43, 83), (46, 83),  # Bar 7: B5
    (48, 83), (50, 83), (53, 83), (56, 83), (58, 86), (59, 86), (61, 88), (62, 88), (63, 83),  # Bar 8 turnaround
)

# Distorted 808 bassline following the Trance root progression (C2, A1, E2, G1->D2).
BASS_EVENTS = (
    # (bar, step, midi, dur_steps, glide_from_midi)
    (0, 0, 36, 6, None), (0, 6, 36, 4, None), (0, 10, 48, 2, 36), (0, 12, 36, 4, None),
    (1, 0, 33, 6, None), (1, 6, 33, 4, None), (1, 10, 45, 2, 33), (1, 12, 33, 4, None),
    (2, 0, 40, 6, None), (2, 6, 40, 4, None), (2, 10, 47, 2, 40), (2, 12, 40, 4, None),
    (3, 0, 31, 6, None), (3, 6, 31, 2, None), (3, 8, 38, 4, 31), (3, 12, 38, 4, None),
    (4, 0, 36, 6, None), (4, 6, 36, 4, None), (4, 10, 48, 2, 36), (4, 12, 36, 4, None),
    (5, 0, 33, 6, None), (5, 6, 33, 4, None), (5, 10, 45, 2, 33), (5, 12, 33, 4, None),
    (6, 0, 40, 6, None), (6, 6, 40, 4, None), (6, 10, 52, 2, 40), (6, 12, 40, 4, None),
    (7, 0, 40, 6, None), (7, 6, 40, 2, None), (7, 8, 35, 4, 40), (7, 12, 35, 4, None),
)

PAD_CHORDS = (
    (4, (48, 55, 60, 64)),  # C
    (5, (45, 52, 57, 60)),  # Am
    (6, (40, 47, 52, 55)),  # Em
    (7, (40, 47, 54, 59)),  # Em9 / B turnaround
)


def _sidechain(n, kick_times):
    """Smooth phonk sidechain ducking envelope triggered by every kick."""
    env = np.ones(n)
    duck_len = ns(0.14)
    curve = 1.0 - 0.62 * np.exp(-np.arange(duck_len) / (0.042 * SR))
    for kt in kick_times:
        i = int(round(kt * SR)) % n
        end = min(n, i + duck_len)
        env[i:end] = np.minimum(env[i:end], curve[: end - i])
        rem = duck_len - (end - i)
        if rem > 0:
            env[:rem] = np.minimum(env[:rem], curve[end - i :])
    return env


def music(n):
    bells, bass, drums, pad = (np.zeros((n, 2)) for _ in range(4))
    kick_times = []

    # 1. Phonk drums: hard kick, Memphis clap on 2 & 4, trap hi-hats + 32nd rolls.
    k_hit = kick()
    for b in range(BARS):
        bt = b * BAR
        k_steps = (0, 6, 10) if b % 2 == 0 else (0, 3, 6, 10, 14)
        for s in k_steps:
            t = bt + s * STEP
            kick_times.append(t)
            place_wrap(drums, k_hit, t, 0.92 if s in (0, 10) else 0.76)

        for s in (4, 12):
            place_wrap(drums, clap(seed=17 + b * 7 + s), bt + s * STEP, 0.64)
        if b in (3, 7):
            for k_idx, sub in enumerate((14.0, 14.5, 15.0, 15.5)):
                place_wrap(drums, clap(0.12, seed=90 + k_idx), bt + sub * STEP, 0.25 + 0.08 * k_idx)

        for s in range(16):
            if s in (2, 10) and b >= 4:
                place_wrap(drums, hat(0.13, open_hat=True, seed=200 + b * 16 + s), bt + s * STEP, 0.24, 0.18)
            elif s in (6, 14) and b % 2 == 1:
                for sub in range(3):
                    place_wrap(drums, hat(0.038, seed=300 + s * 3 + sub), bt + (s + sub / 3.0) * STEP, 0.18, -0.15)
            else:
                vel = 0.22 if s % 2 == 0 else 0.13
                place_wrap(drums, hat(0.045, seed=100 + b * 16 + s), bt + s * STEP, vel, -0.12 if s % 2 else 0.12)

    # 2. Distorted 808 sub-bass.
    for b, s, m, d_steps, glide in BASS_EVENTS:
        g_freq = mtof(glide) if glide is not None else None
        place_wrap(bass, sub808(mtof(m), d_steps * STEP, glide_from=g_freq), b * BAR + s * STEP, 0.74)

    # 3. 808 cowbell melody: Bars 1–4 Trance hook, Bars 5–8 counter-arp + climax lead.
    for b, notes in enumerate(HOOK_BARS):
        for s, m in enumerate(notes):
            acc = 1.0 if s % 3 == 0 else 0.55
            gain = 0.38 if s % 3 == 0 else 0.24
            place_wrap(bells, cowbell(mtof(m), 0.20, accent=acc), b * BAR + s * STEP, gain, 0.08 * ((s % 2) * 2 - 1))
            # Subtler ghost counter-arp under bars 5–8
            place_wrap(bells, cowbell(mtof(m), 0.14, accent=0.35), (b + 4) * BAR + s * STEP, 0.16, -0.14)

    for step_idx, m in CLIMAX_LEAD:
        t = (4 * 16 + step_idx) * STEP
        place_wrap(bells, cowbell(mtof(m), 0.28, accent=1.0), t, 0.44, 0.06)
        place_wrap(bells, cowbell(mtof(m - 12), 0.24, accent=0.7), t, 0.22, -0.06)

    # 4. Dark Memphis pad entering on bars 5–8.
    for b, chord in PAD_CHORDS:
        place_wrap(pad, dark_pad(chord, BAR, seed=42 + b), b * BAR, 0.36)

    duck = _sidechain(n, kick_times)[:, None]
    send = filt(bells * 0.55 + drums * 0.22 + pad * 0.35, hp(320, 2))
    wet = reverb_wrap(send) * 0.34
    return drums * 0.95 + (bass * 0.92 + pad * 0.55) * duck + bells * 0.92 + wet
