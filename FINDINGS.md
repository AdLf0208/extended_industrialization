# Findings — Extended Industrialization 1.16.5

Read before writing a line of Rust, from two artefacts only:

- the ATM10 jar `extended-industrialization-1.16.5-1.21.1.jar` (2,254,555 B, SHA-256
  `cd64b296cdd847248268b0de84c3f32b6e3e17c95b685c84ad16035bdfdc518e`), kept at
  `ports/_shared/licence-cache/` (the licence audit fetched it; the pack's own row is
  `1.16.4-1.21.1`, and the two differ only in the version string and localisation);
- the upstream repository `https://github.com/Swedz/Extended-Industrialization`, shallow
  clone at `92d3a313b81a49bc521ddaf1031a423b463fa4c2` (2026-11-14), read as **analysis
  only** and deleted once this file was written.

No Java class was decompiled: the behaviours below come from the repository's sources and
from the jar's own `data/` and `assets/`.

## What the mod is

An **add-on to Modern Industrialization**: its machines *are* MI machine blocks
(`SingleBlockCraftingMachines` and the multiblock framework), registered with MI's
`MachineTier`, `MachineInventoryComponent`, `EnergyComponent` and `CrafterComponent`, and
they run MI's `MachineRecipeType` recipe objects. `neoforge.mods.toml` declares
`modern_industrialization [2.5.12,2.6)` **required** (and `tesseract_api` required).

Size: 67 blockstates, 99 item models, 393 recipes, 53 loot tables, 1 fluid pair
(`honey`, `composted_manure`), 4 damage types, 10 loot modifiers, 36 advancements.

## The canning machine (this slice)

| | |
|---|---|
| recipe type | `extended_industrialization:canning_machine` — item in/out **and** fluid in/out (`withItemInputs().withFluidInputs().withItemOutputs().withFluidOutputs()`) |
| registration | `EIMachines#singleBlockCrafting`: `hook.builder("canning_machine", …, RecipeTypes.CANNING_MACHINE).steel().electric()` |
| GUI slots | `itemInputs(58, 27, 1, 2)` → **2 item inputs**; `itemOutputs(102, 27, 1, 2)` → **2 item outputs**; `fluidInput(38, 27, 16)` and `fluidOutput(122, 27, 16)` → **two tanks of 16 buckets** (`ioBucketCapacity` is buckets in `registerMachineTiers`) |
| tier | `.electric()` registers the `MachineTier.LV` block: `registerMachineTiers` passes **3200 EU** capacity, and `MachineTier.LV` is `maxEu 32, baseEu 8` |
| crop/ports | the machine is an `ElectricCraftingMachineBlockEntity`, so its tick is MI's `CrafterComponent` |

### The tick (`CrafterComponent.tickRecipe`, MI 2.5.12)

1. **Start** (`usedEnergy == 0`): if the buffer holds ≥ 1 EU, look for a recipe whose item
   inputs are in the slots, whose fluid inputs are in the input tank and whose outputs have
   room. At the start it **takes the item and fluid inputs at once** and simulates the
   outputs.
2. **Process**: `eu = min(recipeMaxEu, recipeEnergy - usedEnergy)`, where
   `recipeMaxEu = min(totalEu, min(max(baseEu, eu) + efficiencyTicks * totalEu / 600, maxEu))`
   and `totalEu = eu * duration`. When `usedEnergy == recipeEnergy` the item and fluid
   outputs go in, the run clears and the efficiency gains one tick.
3. **Efficiency**: a finished run adds a tick (up to the recipe's own maximum), a starved
   tick removes one; at zero the machine forgets its recipe. A warm machine only reconsiders
   its active recipe (`getRecipes` answers just that one).

For `eu = 2, duration = 100` that is 200 EU a run: **25 ticks** at 8 EU a tick cold, and
the overclock reaches the 32 EU/t cap at 72 ticks (`8 + 72 * 200 / 600 = 32`).

### The recipes in the jar's data (the only two this slice carries)

`data/extended_industrialization/recipe/canning_machine/{filling,emptying}/minecraft/water_bottle.json`:

| id | inputs | outputs | eu × duration |
|---|---|---|---|
| `…/filling/minecraft/water_bottle` | 1 × `minecraft:glass_bottle`, 350 mB `minecraft:water` | 1 × `minecraft:potion` with `minecraft:potion_contents.potion = minecraft:water` | 2 × 100 |
| `…/emptying/minecraft/water_bottle` | 1 × `minecraft:potion` with `minecraft:potion_contents.potion = minecraft:water` | 1 × `minecraft:glass_bottle`, 350 mB `minecraft:water` | 2 × 100 |

The pairing's component matters: the emptying recipe's ingredient is a
`neoforge:components` one (`items: minecraft:potion` + `components:
{minecraft:potion_contents: {potion: minecraft:water}}`), so a plain or any other potion is
*not* an input.

The jar's other two canning recipes fill and empty **honey**
(`extended_industrialization:honey`, entered as the `c:honey` fluid tag). Beyond the pair,
`CanningMachineRecipeType` generates recipes at runtime for **every food** (tin can + food →
canned food) and for **every bucket** (fill/empty), none of which is a file in the jar.

## What this slice does not touch

`EIMachines` and the blockstates list the rest: bending machine, alloy smelter, composter,
brewery, honey extractor, farmer, solar boiler, the LV/MV/HV solar panels, large electric
furnace/macerator, processing array, electric beacon, machine chainer and its relay, large
configurable chest, universal transformer, the whole tesla family (coil, lethal coil, tower,
receiver, receiver hatches, windings, particle generator), the photovoltaic-cell items, the
nano suit and electric tools, and the four damage types / ten loot modifiers / 36
advancements.

## Why the slice is the canning machine

It is the one machine family whose **data recipes are self-contained**: both water recipes
name only vanilla items and vanilla water, so the whole parity chain — block, buffer, both
tanks, both item pairs, the recipe tick and the two outputs — can be exercised in game
without a second mod's items. Every other EI machine's recipes name
`modern_industrialization:` items (plates, casings, hulls) that this campaign's MI port
(`ported-partial`: the electric macerator and nine dusts) does not register.
