#!/usr/bin/env python3
"""Rebuilds restina.ico from the SVGs. Needs rsvg-convert."""

import struct
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
SOURCES = {16: "icon-small.svg", 20: "icon-small.svg", 24: "icon-small.svg",
           32: "icon.svg", 48: "icon.svg", 256: "icon.svg"}


def render(size, name):
    command = ["rsvg-convert", "-w", str(size), "-h", str(size), HERE / name]
    return subprocess.run(command, check=True, capture_output=True).stdout


# PNG-compressed entries keep the executable small (Windows Vista and later).
images = [(size, render(size, name)) for size, name in SOURCES.items()]
offset = 6 + 16 * len(images)
header = struct.pack("<3H", 0, 1, len(images))
for size, png in images:
    side = size % 256  # 0 means 256
    header += struct.pack("<4B2H2I", side, side, 0, 0, 1, 32, len(png), offset)
    offset += len(png)
(HERE / "restina.ico").write_bytes(header + b"".join(png for _, png in images))
