#!/usr/bin/env python3
"""Generate the electric beacon's vanilla potion table in src/runtime.rs.

Upstream reads the effects off whatever potion the input slot holds
(`BeaconEffectComponent.takeItemInput` -> `PotionContents.getAllEffects`): each
effect with its amplifier, the run lasting half the shortest effect. At 26.3 the
vanilla potions are code-defined, and Horizon's own port of that code is data in
this tree: `POTIONS` in the pin checkout's
`crates/horizon-client-core/src/potions.rs` (id, then (effect, duration ticks,
amplifier) rows). The table is regenerated from it, one row per potion, so the
beacon's numbers are the game's numbers. Modded potions (whose effects only a
mod's own potion registry knows) are not carried, as for the brewery's recipes.
`--check` verifies the section in runtime.rs without writing.
"""
from __future__ import annotations

import os
import re
import sys
from pathlib import Path

PORT = Path(__file__).resolve().parent.parent
RUNTIME = PORT / "src" / "runtime.rs"
BEGIN = "    // GENERATED_BEACON_BEGIN"
END = "    // GENERATED_BEACON_END"


def pin_potions() -> Path:
    pin = os.environ.get("BEACON_PIN_POTIONS")
    if pin:
        return Path(pin)
    return (
        PORT.parent.parent
        / "ports/_shared/pins/horizon-11cd443/crates/horizon-client-core/src/potions.rs"
    )


def rows() -> list[str]:
    text = pin_potions().read_text()
    start = text.index("pub const POTIONS")
    block = text[start : text.index("];", start)]
    out = []
    for match in re.finditer(
        r'p\(\s*"([^"]+)"\s*,\s*"[^"]*"\s*,\s*&\[([^\]]*)\]\s*,?\s*\)', block, re.DOTALL
    ):
        potion_id, effects_text = match.group(1), match.group(2)
        effects = re.findall(
            r'\(\s*"([^"]+)"\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*\)', effects_text
        )
        out.append(row(potion_id, effects))
    return out


def row(potion_id: str, effects: list[tuple[str, str, str]]) -> str:
    # Always the expanded form: rustfmt expands the whole array once any row wraps,
    # empty-effects rows included (measured: slices of fmt --check diffs).
    if not effects:
        return (
            "    BeaconPotion {\n"
            f'        id: "minecraft:{potion_id}",\n'
            "        effects: &[],\n"
            "    },"
        )
    lines = [
        "    BeaconPotion {",
        f'        id: "minecraft:{potion_id}",',
    ]
    if len(effects) == 1:
        effect, dur, amp = effects[0]
        lines.append("        effects: &[BeaconPotionEffect {")
        lines.append(f'            id: "minecraft:{effect}",')
        lines.append(f"            amplifier: {amp},")
        lines.append(f"            duration: {dur},")
        lines.append("        }],")
    else:
        lines.append("        effects: &[")
        for effect, dur, amp in effects:
            lines.append("            BeaconPotionEffect {")
            lines.append(f'                id: "minecraft:{effect}",')
            lines.append(f"                amplifier: {amp},")
            lines.append(f"                duration: {dur},")
            lines.append("            },")
        lines.append("        ],")
    lines.append("    },")
    return "\n".join(lines)


def section(new_rows: list[str]) -> str:
    return BEGIN + "\n" + "\n".join(new_rows) + "\n" + END


def main() -> int:
    new_rows = rows()
    text = RUNTIME.read_text()
    start = text.index(BEGIN)
    end = text.index(END) + len(END)
    wanted = section(new_rows)
    if "--check" in sys.argv:
        if text[start:end] == wanted:
            print(f"generated beacon potion table ok: {len(new_rows)} rows")
            return 0
        print("generated beacon potion table is stale; run tools/gen_beacon_potions.py")
        return 1
    RUNTIME.write_text(text[:start] + wanted + text[end:])
    print(f"wrote {len(new_rows)} generated beacon potion rows")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
