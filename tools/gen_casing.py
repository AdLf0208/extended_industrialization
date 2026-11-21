#!/usr/bin/env python3
"""Generate the package's one port-authored texture: the LV machine casing.

Upstream's canning machine model names `modern_industrialization:block/casing/lv` as its casing and
composites EI's `overlay_front`/`overlay_side` on top (`modern_industrialization:machine`, a loader
26.3 does not have). Another mod's namespace cannot be referenced from this package, so the casing is
drawn here: a 16x16 steel plate with rivets, deterministic and regenerable with `--check`.

The four overlay textures beside it are the jar's own (MIT), copied byte-for-byte; only this base
plate is generated.
"""
from __future__ import annotations

import struct
import sys
import zlib
from pathlib import Path

WIDTH = HEIGHT = 16
OUT = Path("assets/extended_industrialization/textures/block/lv_machine_casing.png")

# The plate's palette: a cool steel, as Modern Industrialization's LV casing reads.
BASE = (104, 112, 124, 255)
LIGHT = (132, 141, 154, 255)
DARK = (78, 85, 95, 255)
RIVET = (160, 168, 180, 255)
SHADOW = (58, 63, 71, 255)


def pixel(x: int, y: int) -> tuple[int, int, int, int]:
    """The colour of (x, y): a bevelled plate with a rivet in each corner."""
    edge = x in (0, WIDTH - 1) or y in (0, HEIGHT - 1)
    inner_edge = x in (1, WIDTH - 2) or y in (1, HEIGHT - 2)
    if (x, y) in {(2, 2), (13, 2), (2, 13), (13, 13)}:
        return RIVET
    if edge:
        # Light from the north-west, shade on the south-east.
        return LIGHT if x == 0 or y == 0 else SHADOW
    if inner_edge:
        return DARK
    # A faint plate seam down the middle, so the casing is not a flat colour.
    if x == 8:
        return DARK
    return BASE


def png(pixels: list[list[tuple[int, int, int, int]]]) -> bytes:
    raw = bytearray()
    for row in pixels:
        raw.append(0)  # filter: none
        for r, g, b, a in row:
            raw += bytes((r, g, b, a))

    def chunk(kind: bytes, body: bytes) -> bytes:
        return (
            struct.pack(">I", len(body))
            + kind
            + body
            + struct.pack(">I", zlib.crc32(kind + body) & 0xFFFFFFFF)
        )

    header = struct.pack(">IIBBBBB", WIDTH, HEIGHT, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
        + chunk(b"IEND", b"")
    )


def main() -> int:
    data = png([[pixel(x, y) for x in range(WIDTH)] for y in range(HEIGHT)])
    check = "--check" in sys.argv[1:]
    if check:
        if not OUT.exists():
            print(f"missing {OUT}", file=sys.stderr)
            return 1
        if OUT.read_bytes() != data:
            print(f"{OUT} does not match the generator", file=sys.stderr)
            return 1
        print(f"{OUT} matches ({len(data)} bytes)")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_bytes(data)
    print(f"wrote {OUT} ({len(data)} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
