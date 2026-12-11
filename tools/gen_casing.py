#!/usr/bin/env python3
"""Generate the package's port-authored textures: the LV/MV/HV machine casing plates.

Upstream's machine models name `modern_industrialization:block/casing/<tier>` as their casing and
composite EI's overlays on top (`modern_industrialization:machine`, a loader 26.3 does not have).
Another mod's namespace cannot be referenced from this package, so each casing is drawn here: a
16x16 steel plate with rivets, deterministic and regenerable with `--check`.

The overlay textures beside them are the jar's own (MIT), copied byte-for-byte; only these three
base plates are generated. `lv_machine_casing.png` is slice 1's plate, unchanged.
"""
from __future__ import annotations

import struct
import sys
import zlib
from pathlib import Path

WIDTH = HEIGHT = 16
OUT_DIR = Path("assets/extended_industrialization/textures/block")

# Each tier's plate palette: a cool steel, a warmer alloy, a darker blue steel, then the two
# bricked boiler casings (`MachineCasings.BRICKED_BRONZE` and `BRICKED_STEEL`), which read as
# fire-clay brick rather than plate.
PALETTES = {
    "lv": (
        (104, 112, 124, 255),  # base
        (132, 141, 154, 255),  # light
        (78, 85, 95, 255),  # dark
        (160, 168, 180, 255),  # rivet
        (58, 63, 71, 255),  # shadow
    ),
    "mv": (
        (118, 124, 118, 255),
        (146, 152, 144, 255),
        (88, 94, 88, 255),
        (172, 178, 168, 255),
        (64, 69, 64, 255),
    ),
    "hv": (
        (96, 104, 126, 255),
        (124, 134, 158, 255),
        (72, 79, 98, 255),
        (152, 162, 186, 255),
        (52, 58, 74, 255),
    ),
    "ev": (
        (88, 86, 122, 255),  # the EV hatch's darker violet-steel plate (slice 16)
        (114, 112, 150, 255),  # light
        (64, 62, 94, 255),  # dark
        (146, 142, 182, 255),  # rivet
        (48, 46, 72, 255),  # shadow
    ),
    "steel": (
        (138, 144, 152, 255),
        (166, 174, 186, 255),
        (104, 110, 120, 255),
        (190, 198, 210, 255),
        (72, 78, 88, 255),
    ),
    "bronze": (
        (150, 108, 74, 255),  # the bronze composter's plate (slice 8), plain not bricked
        (178, 134, 98, 255),  # light
        (116, 82, 56, 255),  # dark
        (204, 168, 124, 255),  # rivet
        (84, 60, 40, 255),  # shadow
    ),
    "bricked_bronze": (
        (140, 96, 66, 255),
        (164, 118, 84, 255),
        (112, 74, 50, 255),
        (186, 146, 110, 255),
        (78, 50, 34, 255),
    ),
    "bricked_steel": (
        (106, 108, 112, 255),
        (134, 138, 144, 255),
        (80, 82, 86, 255),
        (162, 168, 176, 255),
        (54, 56, 60, 255),
    ),
}

# The casings whose fire-clay brick courses are drawn over the plate.
BRICKED = frozenset({"bricked_bronze", "bricked_steel"})


def pixel(
    x: int,
    y: int,
    palette: tuple[tuple[int, int, int, int], ...],
    bricked: bool = False,
) -> tuple[int, int, int, int]:
    """The colour of (x, y): a bevelled plate with a rivet in each corner, or brick courses."""
    base, light, dark, rivet, shadow = palette
    edge = x in (0, WIDTH - 1) or y in (0, HEIGHT - 1)
    inner_edge = x in (1, WIDTH - 2) or y in (1, HEIGHT - 2)
    if (x, y) in {(2, 2), (13, 2), (2, 13), (13, 13)}:
        return rivet
    if edge:
        # Light from the north-west, shade on the south-east.
        return light if x == 0 or y == 0 else shadow
    if inner_edge:
        return dark
    if bricked:
        # Three courses of brick with staggered vertical joints, on a plate's own edge.
        mortar = (
            y in (5, 10)
            or (y < 5 and x == 8)
            or (5 < y < 10 and x in (4, 12))
            or (y > 10 and x == 8)
        )
        if mortar:
            return shadow
        # A lit top edge on every brick, so the courses read at 16x16.
        if y in (3, 8, 13):
            return light
        return base
    # A faint plate seam down the middle, so the casing is not a flat colour.
    if x == 8:
        return dark
    return base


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
    check = "--check" in sys.argv[1:]
    status = 0
    for tier, palette in PALETTES.items():
        out = OUT_DIR / f"{tier}_machine_casing.png"
        bricked = tier in BRICKED
        data = png(
            [
                [pixel(x, y, palette, bricked) for x in range(WIDTH)]
                for y in range(HEIGHT)
            ]
        )
        if check:
            if not out.exists():
                print(f"missing {out}", file=sys.stderr)
                status = 1
            elif out.read_bytes() != data:
                print(f"{out} does not match the generator", file=sys.stderr)
                status = 1
            else:
                print(f"{out} matches ({len(data)} bytes)")
            continue
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_bytes(data)
        print(f"wrote {out} ({len(data)} bytes)")
    return status


if __name__ == "__main__":
    raise SystemExit(main())
