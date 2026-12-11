#!/usr/bin/env python3
"""Generate the large furnaces' recipe table in src/runtime.rs.

Upstream's furnace list (`FurnaceMachineRecipeType`) is its own machine recipes -- none
in the jar -- plus every vanilla smelting recipe converted by
`RecipeConversions.ofSmelting`: `eu = 2`, `duration` = the smelting cooking time, one
item in and the smelting result out. So the table is exactly vanilla's smelting rows at
26.3, read from the prepared resources (`data/minecraft/recipe/*.json`, ingredient a
plain item id; the tag-ingredient rows are not carried). `--check` verifies the section
in runtime.rs without writing.
"""
from __future__ import annotations

import json
import os
import sys
from pathlib import Path

PORT = Path(__file__).resolve().parent.parent
RUNTIME = PORT / "src" / "runtime.rs"
BEGIN = "    // GENERATED_FURNACE_BEGIN"
END = "    // GENERATED_FURNACE_END"
EU = 2


def rows(resources: Path) -> list[str]:
    out = []
    for path in sorted((resources / "data/minecraft/recipe").glob("*.json")):
        data = json.loads(path.read_text())
        if data.get("type") != "minecraft:smelting":
            continue
        ingredient = data.get("ingredient")
        result = data.get("result") or {}
        if not isinstance(ingredient, str) or ingredient.startswith("#"):
            continue
        if not str(result.get("id", "")).startswith("minecraft:"):
            continue
        ns, stem = "minecraft", path.stem
        recipe_id = f"extended_industrialization:furnace/generated/{ns}/{stem}"
        out.append(
            "    BatchRecipe {\n"
            f'        id: "{recipe_id}",\n'
            f'        input: "{ingredient}",\n'
            "        input_amount: 1,\n"
            f'        output: "{result["id"]}",\n'
            f'        output_amount: {int(result.get("count", 1))},\n'
            f"        eu: {EU},\n"
            f'        duration: {int(data.get("cookingtime", 200))},\n'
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
            print(f"generated furnace table ok: {len(new_rows)} rows")
            return 0
        print("generated furnace table is stale; run tools/gen_furnace_recipes.py")
        return 1
    RUNTIME.write_text(text[:start] + wanted + text[end:])
    print(f"wrote {len(new_rows)} generated furnace rows")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
