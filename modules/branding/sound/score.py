"""The passage of the launch film's score the start-up sound is: its last
seven seconds, the film's 48.0 s to 55.0 s.

G major at 120 BPM. On the first downbeat a Gadd9 rings out on a
supersaw pad and a strum of FM bells over a sine bass. A bar later the pad
moves to Cmaj9 and the bells play the logo's motif, G4 D5 A5, on beats 1, 1.5
and 2.5. The rest is the hall reverb ringing out under a fade.

The arrangement follows cinetic's score.py (MIT, ../art/CREDITS.md).
"""

import numpy as np

from voices import SR, bass, filt, fm_bell, hp, mtof, place, reverb, supersaw

DUR = 7.0  # seconds, the film's 48.0 s to 55.0 s
BEAT = 0.5


def music(n):
    pad, low, bells = (np.zeros((n, 2)) for _ in range(3))

    # Pad: Gadd9 (G3 B3 D4 A4), then Cmaj9 (E3 B3 D4 C5), each held 4.2 s.
    for at, chord, seeds in ((0.0, (55, 59, 62, 69), (1028, 1045, 1062, 1079)),
                             (2.0, (52, 59, 62, 72), (1029, 1046, 1063, 1080))):
        for m, seed in zip(chord, seeds):
            place(pad, supersaw(mtof(m), 4.2, 1700, 0.02, 2.2, seed), at, 0.187)
    pad = filt(pad, hp(170, 2))

    # Bass: G1 under the first chord, just after the downbeat, then C2.
    place(low, bass(mtof(31), 2.0), 0.06, 0.27)
    place(low, bass(mtof(36), 3.2), 2.0, 0.27)

    # Bells: the Gadd9 strummed upwards (G3 A4 B4 D5), then the motif G4 D5 A5.
    for k, m in enumerate((55, 69, 71, 74)):
        place(bells, fm_bell(mtof(m), 4.5, 2.0, 3.5, 1.8), 0.02 * k, 0.10 - 0.015 * k)
    for k, (m, beat) in enumerate(((67, 0.0), (74, 0.5), (81, 1.5))):
        place(bells, fm_bell(mtof(m), 3.0, 1.4, 3.5, 1.3), 2.0 + beat * BEAT, (0.10 - 0.015 * k) * 0.8,
              0.12 * (k % 2 * 2 - 1))

    send = filt(pad * 0.25 + bells * 0.6, hp(250, 2))
    mix = low * 0.55 + pad * 1.6 + bells * 1.5 + reverb(send) * 0.6

    # Section levels (0.65 for the resolve, 1.0 for the held end) and the film's end fade.
    t = np.arange(n) / SR
    level = 0.65 + 0.35 / (1 + np.exp(-(t - 4.0) / 0.03))
    fade = np.clip((DUR - 0.03 - t) / 1.3, 0, 1) ** 2
    return mix * (level * fade)[:, None]
