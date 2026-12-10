#!/usr/bin/env python3
"""Generate the brewery's runtime-generated recipe table in src/runtime.rs.

Upstream generates its brewery recipes at runtime (`BreweryMachineRecipeType`): every
vanilla brewing mix and container change becomes one machine recipe — 4 of the base potion
and 1 reagent in, 4 of the brewed potion out, 1 mB of blazing essence in, 4 EU x 100 ticks.
At 26.3 that vanilla graph is data-driven (`data/minecraft/recipe/brewing/*.json` in the
prepared resources: an input potion item carrying a named potion, a plain reagent, an
output potion item carrying its potion), so the table is regenerated from those files.
`--check` verifies the section in runtime.rs without writing.
"""
from __future__ import annotations

import json
import os
import sys
from pathlib import Path

PORT = Path(__file__).resolve().parent.parent
RUNTIME = PORT / "src" / "runtime.rs"
BEGIN = "    // GENERATED_BREWERY_BEGIN"
END = "    // GENERATED_BREWERY_END"


def potion_of(ingredient: dict) -> str:
    return ingredient["potion_contents"]["potions"]


def spec_field(name: str, item: str, potion: str) -> str:
    # Multi-line, as rustfmt lays the row out past 100 columns, so --check holds after
    # `cargo fmt`.
    line = f'        {name}: ItemSpec::with_potion("{item}", "{potion}"),'
    if len(line) <= 100:
        return line
    return (
        f"        {name}: ItemSpec::with_potion(\n"
        f'            "{item}",\n'
        f'            "{potion}",\n'
        "        ),"
    )


def rows(resources: Path) -> list[str]:
    out = []
    for path in sorted((resources / "data/minecraft/recipe/brewing").glob("*.json")):
        data = json.loads(path.read_text())
        recipe_id = (
            "extended_industrialization:brewery/generated/minecraft/" + path.stem
        )
        out.append(
            "    BreweryRecipe {\n"
            f'        id: "{recipe_id}",\n'
            + spec_field("input", data["input"]["item"], potion_of(data["input"]))
            + "\n"
            + f'        reagent: "{data["reagent"]["item"]}",\n'
            + spec_field(
                "output",
                data["output"]["id"],
                data["output"]["components"]["minecraft:potion_contents"]["potion"],
            )
            + "\n"
            + "    },"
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
            print(f"generated brewery table ok: {len(new_rows)} rows")
            return 0
        print("generated brewery table is stale; run tools/gen_brewery_recipes.py")
        return 1
    RUNTIME.write_text(text[:start] + wanted + text[end:])
    print(f"wrote {len(new_rows)} generated brewery rows")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
