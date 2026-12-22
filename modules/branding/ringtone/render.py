"""The default incoming call ringtone: a phonk remix of Windows Phone 8.1
Ringtones — Trance, rendered from code at build time so no recording sits in
the repository.

    python3 render.py out.wav
"""

import sys
import wave

import numpy as np

from master import finish
from score import DUR, music
from voices import SR, ns


def render():
    return finish(music(ns(DUR)))


def write(path, x):
    pcm = np.clip(np.round(x * 32767), -32768, 32767).astype("<i2")
    with wave.open(path, "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(pcm.tobytes())


if __name__ == "__main__":
    write(sys.argv[1], render())
