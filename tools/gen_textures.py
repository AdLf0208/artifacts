#!/usr/bin/env python3
"""Draw the port's own gold outlines for the everlasting beef and eternal steak.

Review of artifacts 0.2.61 (#4154) found two carried textures were Minecraft's own
`item/beef.png` / `item/cooked_beef.png` with a gold outline added on top:
`assets/artifacts/textures/item/everlasting_beef.png` and `eternal_steak.png` held
every one of the vanilla pixels unchanged (108 and 105 pixels).  The fix is the
overlay route the reviewer named: our files keep ONLY the gold outline on a
transparent background, and the item models layer it over the game's own sprite
(`layer0: minecraft:item/beef` / `minecraft:item/cooked_beef`, `layer1` ours).
No Minecraft texture is read here: every pixel comes from the grids below.

The output is deterministic: each PNG is an RGBA 16x16 image written with the
Python standard library only (zlib + struct), so the same grids always give the
same bytes, and `--check` re-renders in memory and compares byte for byte.

    python3 tools/gen_textures.py            # write the two outlines + models
    python3 tools/gen_textures.py --check    # exit 1 if any file differs

Palette (the gold outline, four shades):
    a #ce6900  b #e49f25  c #ffe95a  d #ffffe4
"""

from __future__ import annotations

import argparse
from pathlib import Path
import struct
import sys
import zlib

ROOT = Path(__file__).resolve().parents[1]
TEXTURES = ROOT / "assets" / "artifacts" / "textures" / "item"
MODELS = ROOT / "assets" / "artifacts" / "models" / "item"

PALETTE = {
    ".": (0, 0, 0, 0),
    "a": (0xCE, 0x69, 0x00, 255),
    "b": (0xE4, 0x9F, 0x25, 255),
    "c": (0xFF, 0xE9, 0x5A, 255),
    "d": (0xFF, 0xFF, 0xE4, 255),
}

# The gold outline only, transparent where the meat is (35 opaque pixels each).
EVERLASTING_BEEF = [
    "................",
    "................",
    ".........ddcc...",
    "........d....c..",
    ".......c......c.",
    "......c........b",
    "....dc.........b",
    "...d...........b",
    "..d............a",
    "..c............a",
    ".c............a.",
    ".c...........a..",
    ".c..........a...",
    "..b........a....",
    "...b.....aa.....",
    "....aaaaa.......",
]

ETERNAL_STEAK = [
    "................",
    "................",
    ".........ddcc...",
    "........d....c..",
    ".......c......b.",
    "......c........b",
    "....dc.........b",
    "...d...........a",
    "..d............a",
    "..c...........a.",
    ".c............a.",
    ".c...........a..",
    "..b.........a...",
    "..b........a....",
    "...aa....aa.....",
    ".....aaaa.......",
]

MODEL_TEMPLATE = """{{
  "parent": "minecraft:item/generated",
  "textures": {{
    "layer0": "minecraft:item/{vanilla}",
    "layer1": "artifacts:item/{own}"
  }}
}}
"""


def paint(rows: list[str]) -> bytes:
    """A 16x16 RGBA PNG from rows of palette keys ('.' is transparent)."""
    if len(rows) != 16 or any(len(row) != 16 for row in rows):
        raise SystemExit("texture rows must be 16x16")
    raw = bytearray()
    for row in rows:
        raw.append(0)  # PNG filter type 0
        for key in row:
            raw.extend(PALETTE[key])
    return png(16, 16, bytes(raw))


def png(width: int, height: int, raw: bytes) -> bytes:
    def chunk(kind: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + kind
            + data
            + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
        )

    header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def build_files() -> dict[Path, bytes]:
    return {
        TEXTURES / "everlasting_beef.png": paint(EVERLASTING_BEEF),
        TEXTURES / "eternal_steak.png": paint(ETERNAL_STEAK),
        MODELS / "everlasting_beef.json": MODEL_TEMPLATE.format(
            vanilla="beef", own="everlasting_beef"
        ).encode(),
        MODELS / "eternal_steak.json": MODEL_TEMPLATE.format(
            vanilla="cooked_beef", own="eternal_steak"
        ).encode(),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true",
                        help="re-render in memory and exit 1 if a file differs")
    args = parser.parse_args()
    files = build_files()
    if args.check:
        stale = []
        for path, data in files.items():
            if not path.is_file() or path.read_bytes() != data:
                stale.append(path.relative_to(ROOT).as_posix())
        if stale:
            print("gen_textures.py --check: STALE: " + ", ".join(stale))
            return 1
        print(f"gen_textures.py --check: {len(files)} own files match the generator")
        return 0
    for path, data in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        print(f"wrote {path.relative_to(ROOT).as_posix()} ({len(data)} B)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
