#!/usr/bin/env python3
"""Generate the composter's runtime-generated recipe table in src/runtime.rs.

Upstream generates one recipe per compostable item at runtime
(`ComposterMachineRecipeType.generate`): `max(1, floor((8 / chance) / 2))` of the item in,
2 bone meal out, 2 EU x 100 ticks. At 26.3 the chance lives on the item's
`minecraft:compostable` component (`layers`: low = 30%, low_medium = 50%, medium = 65%,
medium_high = 85%, always_add_one = 100%), so the table is regenerated from the prepared
26.3 resources' items.json. `--check` verifies the section in runtime.rs without writing.
"""
from __future__ import annotations

import json
import os
import sys
from pathlib import Path

PORT = Path(__file__).resolve().parent.parent
RUNTIME = PORT / "src" / "runtime.rs"
BEGIN = "    // GENERATED_COMPOST_BEGIN"
END = "    // GENERATED_COMPOST_END"

CHANCES = {
    "low": 0.30,
    "low_medium": 0.50,
    "medium": 0.65,
    "medium_high": 0.85,
    "always_add_one": 1.00,
}


def amount_needed(chance: float) -> int:
    amount = int((8.0 / chance) / 2.0)  # floor for positive values
    return max(1, amount)


def rows(resources: Path) -> list[str]:
    items = json.loads((resources / "items.json").read_text())
    out = []
    for item in sorted(items):
        compostable = items[item].get("minecraft:compostable")
        if not compostable:
            continue
        layer = compostable["layers"].rsplit("/", 1)[-1]
        ns, path = item.split(":", 1)
        recipe_id = f"extended_industrialization:composter/generated/{ns}/{path}_to_bonemeal"
        amount = amount_needed(CHANCES[layer])
        # Multi-line, as rustfmt lays the row out, so --check holds after `cargo fmt`.
        out.append(
            "    GeneratedCompost {\n"
            f'        id: "{recipe_id}",\n'
            f'        item: "{item}",\n'
            f"        amount: {amount},\n"
            "    },"
        )
    return out


def section(new_rows: list[str]) -> str:
    return BEGIN + "\n" + "\n".join(new_rows) + "\n" + END


def main() -> int:
    resources = Path(
        os.environ.get("HORIZON_RES", "/home/adlf/Desktop/horizon/.local/horizon-client/26.3")
    )
    new_rows = rows(resources)
    text = RUNTIME.read_text()
    start = text.index(BEGIN)
    end = text.index(END) + len(END)
    wanted = section(new_rows)
    if "--check" in sys.argv:
        if text[start:end] == wanted:
            print(f"generated compost table ok: {len(new_rows)} rows")
            return 0
        print("generated compost table is stale; run tools/gen_composter_recipes.py")
        return 1
    RUNTIME.write_text(text[:start] + wanted + text[end:])
    print(f"wrote {len(new_rows)} generated compost rows")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
