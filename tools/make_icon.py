#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Draws the ZeroTier launcher icon (a Famicom-style cartridge with a Zelda triforce on a ZeroTier-amber label, 20x20 pixel art) and writes it at the sizes
used by assets/images/zerotier*.png. Pure standard library (zlib + struct), no image library needed.

usage: make_icon.py <output_dir> [<store_icon_dir>]

The optional second directory receives icon.png (260x260), the store listing icon (128-512 px square).
"""
import struct
import sys
import zlib

PALETTE = {
    ".": None,
    "K": (0x1D, 0x1B, 0x22, 255),  # outline
    "W": (0xF4, 0xEE, 0xDD, 255),  # cream body
    "R": (0x26, 0x27, 0x2E, 255),  # ZeroTier charcoal label
    "D": (0xB8, 0x6E, 0x1C, 255),  # dark amber label border
    "A": (0xFF, 0xB3, 0x54, 255),  # ZeroTier amber
    "G": (0xA9, 0xA3, 0x93, 255),  # grey ridges / connector
    "Y": (0xFF, 0xB3, 0x54, 255),  # amber = triforce gold
}

LABEL = [  # 12 x 7, inside the red label
    "RRRRRRRRRRRR",
    "RRRRRRYRRRRR",
    "RRRRRYYYRRRR",
    "RRRRYRRRYRRR",
    "RRRYYYRYYYRR",
    "RRRRRRRRRRRR",
    "RRWWWWWWWWRR",
]

ROWS = [
    "..KKKKKKKKKKKKKKKK..",
    ".KWWWWWWWWWWWWWWWWK.",
    ".KW" + "D" * 14 + "WK.",
]
ROWS += [".KWD" + row + "DWK." for row in LABEL]
ROWS += [
    ".KW" + "D" * 14 + "WK.",
    ".KWWWWWWWWWWWWWWWWK.",
    ".KW" + "GWGWGWGWGWGWGW" + "WK.",
    ".KW" + "GWGWGWGWGWGWGW" + "WK.",
    ".KWWWWWWWWWWWWWWWWK.",
    "..KKKKKKKKKKKKKKKK..",
    "...K" + "GGGGGGGGGGGG" + "K...",
    "...K" + "GGKGGGGGGKGG" + "K...",
    "...K" + "K" * 12 + "K...",
    "." * 20,
]
assert len(ROWS) == 20 and all(len(r) == 20 for r in ROWS), [len(r) for r in ROWS]


def png(width, height, pixels):
    def chunk(tag, data):
        body = tag + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)

    raw = b"".join(b"\x00" + bytes(v for px in row for v in px) for row in pixels)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)) +
            chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def render(scale):
    out = []
    for row in ROWS:
        line = []
        for ch in row:
            color = PALETTE[ch] or (0, 0, 0, 0)
            line.extend([color] * scale)
        out.extend([line] * scale)
    return png(20 * scale, 20 * scale, out)


if __name__ == "__main__":
    target = sys.argv[1] if len(sys.argv) > 1 else "."
    for name, scale in (("zerotier.png", 5), ("zerotier_100.png", 5), ("zerotier_80.png", 4)):
        with open(f"{target}/{name}", "wb") as f:
            f.write(render(scale))
        print("wrote", name, 20 * scale)
    if len(sys.argv) > 2:
        with open(f"{sys.argv[2]}/icon.png", "wb") as f:
            f.write(render(13))
        print("wrote icon.png", 20 * 13)
