#!/usr/bin/env python3
"""Generate the canning machine's runtime-generated recipe rows in src/runtime.rs.

Upstream generates them at runtime (`CanningMachineRecipeType`): canned-food rows
for every registry food with nutrition > 0 outside the jar's
`generated_recipes_blacklist/canning_food` tag (tin cans x ceil(nutrition/2) + the
food -> that many canned food, plus the food's remainder item, 2 EU x 100) and
bucket fill/empty rows for every unique fluid source (1000 mB, 2 EU x 100). At
26.3 the nutrition and remainder live on the item's `minecraft:food` /
`minecraft:use_remainder` components in the prepared resources' items.json, and
the vanilla fluid registry in registries.json. One further row is EI's own
mulch (upstream food, EIItems.java:100, nutrition 2; the item this package
registers). EI's own honey and distilled-water bucket pairs are carried too:
both fluids are registered as world fluids with their bucket items
(`extended_industrialization:honey_bucket`, slice 25, upstream
`EIFluids.java:44-47`; `extended_industrialization:distilled_water_bucket`,
slice 26, upstream `EIFluids.java:55`), so their fill/empty rows generate
like the vanilla pairs. Slice 27 adds manure and composted manure
(`EIFluids.java:49-50`, switched to world fluids) and the four acid/fertilizer
fluids (`EIFluids.java:51-54`, declared as world fluids) the same way.
Slice 28 adds EI's own crystallized honey food row (EIItems.java:102,
nutrition 3, no remainder) beside mulch. Blazing essence and steam stay
blocked (`WorldFluid.gas`, deviation 44).
`--check` verifies the section without writing.
"""
from __future__ import annotations

import json
import math
import os
import sys
from pathlib import Path

PORT = Path(__file__).resolve().parent.parent
RUNTIME = PORT / "src" / "runtime.rs"
BEGIN = "    // GENERATED_CANNING_BEGIN"
END = "    // GENERATED_CANNING_END"

# The jar's canning_food blacklist (data/.../tags/item/generated_recipes_blacklist/
# canning_food.json): neither item generates a row upstream.
BLACKLIST = {"extended_industrialization:canned_food", "minecraft:ominous_bottle"}

# EI's own foods this package registers (EIItems.java:100: mulch nutrition 2,
# no remainder; EIItems.java:102: crystallized honey nutrition 3, no remainder,
# slice 28 - the item is registered in horizon/item/crystallized_honey.json).
EXTRA_FOODS = [
    ("extended_industrialization:mulch", 2, None),
    ("extended_industrialization:crystallized_honey", 3, None),
]

# EI fluids this package registers with a bucket item (slice 25: honey is a
# world fluid here, so the pin brings `extended_industrialization:honey_bucket`;
# slice 26: distilled water likewise, upstream EIFluids.java:55). Their
# fill/empty rows generate exactly like the vanilla pairs.
EXTRA_BUCKET_FLUIDS = [
    "extended_industrialization:honey",
    "extended_industrialization:distilled_water",
    "extended_industrialization:manure",
    "extended_industrialization:composted_manure",
    "extended_industrialization:phosphoric_acid",
    "extended_industrialization:potassium_chloride",
    "extended_industrialization:potassium_hydroxide",
    "extended_industrialization:npk_fertilizer",
]


def slice_field(name: str, type_name: str, elems: list[tuple[str, str]]) -> list[str]:
    """One recipe field as rustfmt lays it out: a single element collapses onto the
    `&[Type {` line, several expand one element per block."""
    if not elems:
        return [f"        {name}: &[],"]
    if len(elems) == 1:
        first, second = elems[0]
        return [
            f"        {name}: &[{type_name} {{",
            f"            {first}",
            f"            {second}",
            "        }],",
        ]
    out = [f"        {name}: &["]
    for first, second in elems:
        out += [
            f"            {type_name} {{",
            f"                {first}",
            f"                {second}",
            "            },",
        ]
    out.append("        ],")
    return out


def item_elems(pairs: list[tuple[str, int]]) -> list[tuple[str, str]]:
    return [(f'item: ItemSpec::plain("{item}"),', f"amount: {amount},") for item, amount in pairs]


def rows(resources: Path) -> list[str]:
    items = json.loads((resources / "items.json").read_text())
    registries = json.loads((resources / "registries.json").read_text())
    out: list[str] = []

    foods = []
    for item in sorted(items):
        if item in BLACKLIST:
            continue
        food = items[item].get("minecraft:food") or {}
        if food.get("nutrition", 0) > 0:
            remainder = (items[item].get("minecraft:use_remainder") or {}).get("id")
            foods.append((item, food["nutrition"], remainder))
    foods += EXTRA_FOODS

    for item, nutrition, remainder in sorted(foods):
        count = math.ceil(nutrition / 2)
        ns, path = item.split(":", 1)
        recipe_id = (
            "extended_industrialization:canning_machine/generated/canned_food/"
            f"{ns}/{path}"
        )
        outputs = [("extended_industrialization:canned_food", count)]
        if remainder:
            outputs.append((remainder, 1))
        lines = [
            "    CanningRecipe {",
            f'        id: "{recipe_id}",',
            "        eu: 2,",
            "        duration: 100,",
            *slice_field(
                "item_inputs",
                "ItemInput",
                item_elems([("extended_industrialization:tin_can", count), (item, 1)]),
            ),
            *slice_field("fluid_inputs", "FluidInput", []),
            *slice_field("item_outputs", "ItemOutput", item_elems(outputs)),
            *slice_field("fluid_outputs", "FluidOutput", []),
            "    },",
        ]
        out.append("\n".join(lines))

    # Bucket rows: every vanilla fluid source with a `<fluid>_bucket` item.
    for fluid in sorted(registries["minecraft:fluid"]["entries"]):
        if fluid == "minecraft:empty" or fluid.startswith("minecraft:flowing_"):
            continue
        _, path = fluid.split(":", 1)
        full = f"minecraft:{path}_bucket"
        if full not in items:
            continue
        fluid_ref = "WATER" if fluid == "minecraft:water" else f'"{fluid}"'
        fluid_elem = [(f"fluid: {fluid_ref},", "amount: 1_000,")]
        for direction in ("filling", "emptying"):
            recipe_id = (
                "extended_industrialization:canning_machine/generated/"
                f"{direction}/minecraft/{path}_bucket"
            )
            if direction == "filling":
                lines = [
                    "    CanningRecipe {",
                    f'        id: "{recipe_id}",',
                    "        eu: 2,",
                    "        duration: 100,",
                    *slice_field(
                        "item_inputs", "ItemInput", item_elems([("minecraft:bucket", 1)])
                    ),
                    *slice_field("fluid_inputs", "FluidInput", fluid_elem),
                    *slice_field(
                        "item_outputs", "ItemOutput", item_elems([(full, 1)])
                    ),
                    *slice_field("fluid_outputs", "FluidOutput", []),
                    "    },",
                ]
            else:
                lines = [
                    "    CanningRecipe {",
                    f'        id: "{recipe_id}",',
                    "        eu: 2,",
                    "        duration: 100,",
                    *slice_field(
                        "item_inputs", "ItemInput", item_elems([(full, 1)])
                    ),
                    *slice_field("fluid_inputs", "FluidInput", []),
                    *slice_field(
                        "item_outputs",
                        "ItemOutput",
                        item_elems([("minecraft:bucket", 1)]),
                    ),
                    *slice_field("fluid_outputs", "FluidOutput", fluid_elem),
                    "    },",
                ]
            out.append("\n".join(lines))

    # EI bucket rows: this package's own fluids registered with a bucket item,
    # the same fill/empty shape as the vanilla pairs above.
    for fluid in EXTRA_BUCKET_FLUIDS:
        ns, path = fluid.split(":", 1)
        full = f"{fluid}_bucket"
        fluid_elem = [(f'fluid: "{fluid}",', "amount: 1_000,")]
        for direction in ("filling", "emptying"):
            recipe_id = (
                "extended_industrialization:canning_machine/generated/"
                f"{direction}/{ns}/{path}_bucket"
            )
            if direction == "filling":
                lines = [
                    "    CanningRecipe {",
                    f'        id: "{recipe_id}",',
                    "        eu: 2,",
                    "        duration: 100,",
                    *slice_field(
                        "item_inputs", "ItemInput", item_elems([("minecraft:bucket", 1)])
                    ),
                    *slice_field("fluid_inputs", "FluidInput", fluid_elem),
                    *slice_field(
                        "item_outputs", "ItemOutput", item_elems([(full, 1)])
                    ),
                    *slice_field("fluid_outputs", "FluidOutput", []),
                    "    },",
                ]
            else:
                lines = [
                    "    CanningRecipe {",
                    f'        id: "{recipe_id}",',
                    "        eu: 2,",
                    "        duration: 100,",
                    *slice_field(
                        "item_inputs", "ItemInput", item_elems([(full, 1)])
                    ),
                    *slice_field("fluid_inputs", "FluidInput", []),
                    *slice_field(
                        "item_outputs",
                        "ItemOutput",
                        item_elems([("minecraft:bucket", 1)]),
                    ),
                    *slice_field("fluid_outputs", "FluidOutput", fluid_elem),
                    "    },",
                ]
            out.append("\n".join(lines))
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
            print(f"generated canning table ok: {len(new_rows)} rows")
            return 0
        print("generated canning table is stale; run tools/gen_canning_recipes.py")
        return 1
    RUNTIME.write_text(text[:start] + wanted + text[end:])
    print(f"wrote {len(new_rows)} generated canning rows")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
