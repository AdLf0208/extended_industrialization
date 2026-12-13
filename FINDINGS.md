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

## Slice 3 — the solar boilers (tag `1.16.5-1.21.1`, commit `f028c60c`)

`SolarBoilerMachineBlockEntity` is a plain MI `MachineBlockEntity` with `Tickable` and
`SteamMachineTierHolder`; there is no machine recipe table — the juice is in its components.

| What | Upstream | Where |
|---|---|---|
| tier rate | `maxEuProduction = bronze ? 4 : 8` (EU a tick, and 1 mB of steam is 1 EU in MI) | the constructor |
| water/steam tanks | `FluidType.BUCKET_VOLUME * (bronze ? 8 : 16)` each; input `standardInputSlot`, output `lockedOutputSlot(capacity, MIFluids.STEAM)` | the constructor |
| steam production | `SteamProductionComponent(fluidStorage, [water, distilled_water], STEAM, () -> (long)(maxEuProduction * getEfficiency(true)), () -> 16)` | the constructor |
| the rule | in usable sunlight, simulate inserting the rate; if any fits, spend `ceil((fits - buffer)/16)` water clamped to the tank, add `used * 16` to the buffer, insert `min(rate, buffer)` and subtract it; return the water found (blank only when there is none) | `SteamProductionComponent.tryMakeSteam` |
| calcification | one tick whenever the water found is **not** distilled; 3 h clean (`216,000`), then 3 h down to `MINIMUM_EFFICIENCY` 0.33; `getEfficiency = 0.33 + 0.67 * (1 - calcification)` | `SolarBoilerCalcificationComponent` |
| axe | `stack.is(ItemTags.AXES)` in `useItemOn` resets the component, plays `AXE_SCRAPE`; the electric/steam/diesel tools take their own fuel first | `useItemOn` |
| output | `autoExtractFluids` to every direction every tick | `tick` |
| daylight | the same `SolarSunlightComponent` slice 2 already ports as `Sun` (`canOperate`, the parabola, sky/rain/thunder) | shared |
| recipes | `craft/{bronze,steel}.json` (fire-clay bricks, bronze/steel boiler, `c:glass_blocks`, `c:plates/silver`) and the steel upgrade (packer/unpacker/assembler variants) | `data/.../solar_boiler/` |

At this pin the campaign's `modern_industrialization` port has **no steam fluid** (it models steam
as an FE buffer), so the port declares `extended_industrialization:steam` tank-only; the 26.3 data
set also spells the axe tag `minecraft:axes`, not NeoForge's `c:axes`.

## Slice 6 — the electric honey extractor (tag `1.16.5-1.21.1`, commit `f028c60c`)

`HoneyExtractorBehavior.java`, `FluidHarvestingBehavior.java`,
`FluidHarvestingMachineBlockEntity.java` and `ElectricFluidHarvestingMachineBlockEntity.java`
(plus `EIMachines.java`'s builder and `EIFluids.HONEY`):

| What | Upstream | Where |
|---|---|---|
| machine | `ElectricFluidHarvestingMachineBlockEntity`, LV tier, `euCost` **4**, tank `32 * BUCKET_VOLUME` locked to `EIFluids.HONEY`, buffer `new EnergyComponent(this, 3200)` insertable for LV cables only, redstone control, **no item slots** | `EIMachines.java` builder; the electric BE class |
| tick | if enabled (redstone) and `canOperate()`: consume `euCost` EU, `pumpingTicks += 1` when paid; at `totalPumpingTicks` (= **100**) run `operate()` and reset | `FluidHarvestingMachineBlockEntity.tick` |
| hive test | the block entity at `blockPos.relative(orientation.facingDirection)` is a `BeehiveBlockEntity`; the level is the block state's `HONEY_LEVEL` | `HoneyExtractorBehavior.getHive`/`operate` |
| harvest | `honey_level > 0`: set the level to `level - 1`, then add `min((long) multiplier * BUCKET_VOLUME / 5, remainingSpace)` honey (electric multiplier **2** → **400 mB**) | `HoneyExtractorBehavior.operate` |
| steel twin | `euCost` **2** (steam), multiplier **1** (200 mB), 16-bucket steam input + honey output tanks | `SteamFluidHarvestingMachineBlockEntity`, `HoneyExtractorBehavior.STEEL` |

Inputs named by the rule: the honey fluid (`extended_industrialization:honey`), a
`minecraft:beehive`/`bee_nest` neighbour with its `honey_level` state, FE energy, and the facing.
The jar's extractor recipes are craft/assembler only (MI components); the operation rule above is
runtime-generated, not a data file. Upstream defect kept out of the port: the level drops before
the tank room is measured, so a full tank eats a level for nothing (see `notes.md`).

## Slice 7 — the steel honey extractor (tag `1.16.5-1.21.1`, commit `f028c60c`)

Verified against the jar's classes/data (`extended-industrialization-1.16.5-1.21.1.jar`) as well
as the tag source (`EIMachines.java:310-320`, `SteamFluidHarvestingMachineBlockEntity.java`,
`HoneyExtractorBehavior.java`, `FluidHarvestingMachineBlockEntity.java`):

| What | Upstream | Where |
|---|---|---|
| machine | `SteamFluidHarvestingMachineBlockEntity`, steel tier (`bronze=false`), `euCost` **2**, two tanks of `16 * BUCKET_VOLUME`: `lockedInputSlot(capacity, MIFluids.STEAM)` then `lockedOutputSlot(capacity, honey)`, **no energy buffer, no item slots** | `EIMachines.java` builder; the steam BE class |
| EU source | `EuConsumerBehavior.steam(this)` — the `euCost` is paid out of the steam input tank (1 mB of steam = 1 EU), so **2 mB a pumping tick** | `SteamFluidHarvestingMachineBlockEntity.createEuConsumerBehavior` |
| tick | identical to slice 6's: `canOperate()` (a `BeehiveBlockEntity` in the facing direction), consume `euCost`, `pumpingTicks += 1` when paid, at `totalPumpingTicks` (= **100**) run `operate()` and reset | `FluidHarvestingMachineBlockEntity.tick` |
| harvest | `honey_level > 0`: set the level to `level - 1`, then add `min((long) multiplier * BUCKET_VOLUME / 5, remainingSpace)` honey (steel multiplier **1** → **200 mB**) | `HoneyExtractorBehavior.operate`, `STEEL` creator `(m, e, 100, 1)` |
| electric twin (comparison) | `euCost` **4 EU of FE**, buffer `new EnergyComponent(this, 3200)`, tank `32 * BUCKET_VOLUME`, multiplier **2** → 400 mB | slice 6 |

The port keeps slice 6's full-tank fix (the level is taken only when the whole 200 mB fits).
The waste collectors (`EIMachines.java:335-365`) are the same machine class with manure output.

## Slice 8 — the composter (tag `1.16.5-1.21.1`, commit `f028c60c`)

Verified against the jar's data (`recipe/composter/fertilizer/composted_manure.json`, the three
`machines/composter/{craft,assembler,packer,unpacker}` recipe sets, blockstates/models/loot) and
the tag source (`EIMachines.java:268-280`, `ComposterMachineRecipeType.java`, `EIFluids.java:49-50`,
`EIItems.java:100`); the MI tier numbers come from MI's `MachineTier` and
`SingleBlockCraftingMachines.registerMachineTiers`/`buildComponent` (master, read 2026-12-10):

| What | Upstream | Where |
|---|---|---|
| machine | `hook.builder("composter", …, RecipeTypes.COMPOSTER).bronze().steel().electric()`, GUI `SteamMode.BOTH`: 2 item inputs, 2 item outputs, one 16-bucket fluid input, one 16-bucket fluid output; model overlays front + top | `EIMachines.java:268-280`, jar `models/block/{bronze,steel,electric}_composter.json` |
| recipe type | item in/out **and** fluid in/out; `fillRecipeList` = manager recipes **plus** generated ones when the runtime-generated-recipes config is on | `EIMachines.java:124`, `ComposterMachineRecipeType.fillRecipeList` |
| manager recipe (the jar's one data row) | `composter/fertilizer/composted_manure`: **4 EU × 100**, item inputs 1 `minecraft:bone_meal` + 1 `extended_industrialization:mulch`, fluid input **150 mB manure**, fluid output **200 mB composted_manure**, **no item output** | jar data file; `ComposterRecipesServerDatagenProvider` |
| generated family | per compostable item: `max(1, floor((8 / chance) / 2))` in, **2 bone meal** out, **2 EU × 100**, no fluids; chance is vanilla's `ComposterBlock.getValue(item)` | `ComposterMachineRecipeType.generate` |
| fluids | `manure` (`0x211404`) and `composted_manure` (`0x301b00`), both lava-like full-opacity tank fluids with buckets and blocks | `EIFluids.java:49-50` |
| tiers | `MachineTier.BRONZE("bronze", steam, maxEu 2, baseEu 2)`, `STEEL(steam, 4, 4)`, `LV(electric, 32, 8)` with a 3,200 EU buffer; the steam slot is a locked steam input of 2 buckets (bronze) / 4 buckets (steel) **ahead of** the recipe fluid inputs, and `CrafterComponent` never starts a recipe whose `eu` exceeds the tier ceiling | MI `MachineTier.java`, `SingleBlockCraftingMachines.buildComponent` |

Consequences the port keeps: the manager recipe (eu 4) cannot start on bronze (ceiling 2) but
runs on steel (4 EU/t of steam, 100 ticks) and electric (base 8, 50 ticks); the generated rows
(eu 2) run on all three. At 26.3 a compostable item's chance is its `minecraft:compostable`
component (`low` 30%, `low_medium` 50%, `medium` 65%, `medium_high` 85%, `always_add_one` 100%),
so the generated amounts are 13/8/6/4/4; the port's table (`tools/gen_composter_recipes.py`) is
regenerated from the prepared resources. The machine's own craft/assembler/packer/unpacker
recipes name MI components this campaign's MI port does not register, so they are not carried
(the creative tab is the entry point, as for slices 1–7).

## Slice 9 — the brewery (tag `1.16.5-1.21.1`, commit `f028c60c`)

Verified against the jar (its `recipe/machines/brewery/{craft,assembler}` files, models,
loot tables, overlays and guide) and the tag source (`EIMachines.java:282-296`,
`BreweryMachineRecipeType.java`, `EIFluids.java:56`):

| What | Upstream | Where |
|---|---|---|
| machine | `hook.builder("brewery", …, RecipeTypes.BREWERY).steel().electric()`, GUI `SteamMode.BOTH`: a fluid input locked to blazing essence (**32 buckets**), **3 item inputs, 3 item outputs**, no fluid output, `.steamSlotPosition(5, 45)`; model overlays front + side (+ active) on steel/LV casings | `EIMachines.java:282-296`, jar `models/block/{steel,electric}_brewery.json` |
| recipe type | `fillRecipeList` = manager recipes **plus** generated ones (`buildMixes` + `buildContainers` + `buildModded`); the jar ships **no** brewery manager/data recipes — only the blocks' craft and assembler rows | `BreweryMachineRecipeType.fillRecipeList`; jar `recipe/machines/brewery/` |
| generated rule (every row) | `new MIMachineRecipeBuilder(this, 4, 5 * 20)`: **4 EU × 100 ticks**, item inputs **4 of the base potion + 1 reagent**, fluid input **1 mB `blazing_essence`**, item output **4 of the brewed potion**, no fluid output; the guide states it plainly: exactly 1 mB and exactly 4 potions a brew | `BreweryMachineRecipeType.generate:68-80`; jar `guide/machines/brewery.md` |
| generated families | mixes: for every allowed container item and every potion mix, input = that item carrying `potion_contents(from)`, output = it carrying `(to)`; container changes: for every container mix and every brewable potion; modded: one generated row per NeoForge brewing recipe | `buildMixes`/`generateMix`, `buildContainers`/`generateContainer`, `buildModded` |
| fluid | `blazing_essence` (`0xFFD942`, lava-like, gas), made by an MI blast-furnace recipe (1 blaze powder → **20 mB**, 2 EU × 200) in the jar's `recipe/vanilla_recipes/blast_furnace/blazing_essence.json` | `EIFluids.java:56`; jar data file |
| tiers | `MachineTier.STEEL` (steam, maxEu 4, baseEu 4) and `LV` (electric, 32/8, 3,200 EU buffer); the steam slot is a locked steam input of **4 buckets ahead of** the recipe fluid input, as for the composter | MI `MachineTier.java`, `SingleBlockCraftingMachines.buildComponent` |

At 26.3 the vanilla brewing graph (upstream's mixes + container changes) is data-driven:
`data/minecraft/recipe/brewing/*.json` in the prepared resources (**279 rows**, every one an
input potion item carrying a named potion + a plain reagent → an output potion item carrying
its potion). The port's table (`tools/gen_brewery_recipes.py`) is regenerated from those
files, one row per file, so the generated rule maps row-for-row. The modded family has no
rows at 26.3 without other mods' brewing recipes (deviation 24). The machine's own
craft/assembler recipes name MI components this campaign's MI port does not register, and the
essence blast-furnace recipe is an MI recipe type, so none are carried (the creative tab is
the entry point, as for slices 1–8); the essence enters through the tank capability.

Platform fact measured while proving it (deviation 25): vanilla potions stack to 1 at 26.3
(`minecraft:max_stack_size: 1` in the prepared `items.json`), so a generated run's four
potions cannot sit in one vanilla-capped slot, and the pin's block-entity tick writeback
rejects a snapshot holding `count > max_stack_size` (`CountExceeded`, whole snapshot
rejected — the finishing tick froze at 392/400 EU). The port's recipe slots therefore hold a
full stack (64), and a stack put above its item's limit carries a
`minecraft:max_stack_size` patch widening it to the slot's 64, which both validations read.

## Slice 10 — the waste collectors (tag `1.16.5-1.21.1`, commit `f028c60c`)

Verified against the jar (`extended-industrialization-1.16.5-1.21.1.jar`: the three
blockstates/models/loot tables, the `waste_collector` top overlays, the craft/assembler/
packer/unpacker recipe sets) and the tag source (`EIMachines.java:335-365`,
`WasteCollectorBehavior.java`, `SteamFluidHarvestingMachineBlockEntity.java`,
`ElectricFluidHarvestingMachineBlockEntity.java`, `FluidHarvestingMachineBlockEntity.java`):

| What | Upstream | Where |
|---|---|---|
| machine | `hook.builder("bronze_waste_collector", …, new SteamFluidHarvestingMachineBlockEntity(…, true, 1, WasteCollectorBehavior.BRONZE, 8 * BUCKET_VOLUME, MANURE))`, steel twin `(false, 2, STEEL, 16 * BUCKET_VOLUME, …)`, electric `(new ElectricFluidHarvestingMachineBlockEntity(…, 4, ELECTRIC, 32 * BUCKET_VOLUME, …))`; model: top overlay, active | `EIMachines.java:335-370` |
| tanks | steam tiers: `lockedInputSlot(capacity, MIFluids.STEAM)` then `lockedOutputSlot(capacity, manure)`; electric: the one `lockedOutputSlot(capacity, manure)`, plus `new EnergyComponent(this, 3200)` insertable on LV cables; **no item slots** | the two BE classes |
| behaviour | `WasteCollectorBehavior(m, e, 15 * 20, multiplier, range)`: BRONZE `(300, 1, 0)`, STEEL `(300, 2, 0)`, ELECTRIC `(300, 4, 0)`; `MAX_ANIMALS = 1`, `MANURE_PER_ANIMAL = 500` | `WasteCollectorBehavior.java:15-20` |
| source rule | `canOperate()`: `animalsFound = min(countAnimalsInArea(), 1) > 0`; the area is the machine's column (`range` 0: `minY + 1` to `maxY + 3`), counting `Animal` entities — **not** a faced block (no facing read anywhere in the class) | `WasteCollectorBehavior.java:33-67` |
| harvest | every `totalPumpingTicks` (300) paid ticks: `min((long) multiplier * MANURE_PER_ANIMAL * animalsFound, remainingSpace)` of manure — **500 / 1,000 / 2,000 mB** by tier, capped by the tank room (the operator keeps upstream's cap; unlike the extractor, no level is consumed, so slice 6's defect shape does not arise) | `WasteCollectorBehavior.java:40-53`; `FluidHarvestingMachineBlockEntity.tick:105-116` |
| EU source | steam tiers pay `euCost` mB of steam a tick out of the input tank (1 mB = 1 EU; cycle costs **300 / 600 mB**); electric pays `euCost` EU of FE a tick out of the 3,200 EU buffer (cycle cost **1,200 EU = 12,000 FE**); an unpaid tick banks nothing, banked ticks are saved (`pumpingTicks`) | `SteamFluidHarvestingMachineBlockEntity:38-41`, `ElectricFluidHarvestingMachineBlockEntity:45-62`, base `tick:105-116` |
| recipes | craft/assembler/packer/unpacker rows only (`recipe/machines/waste_collector/…`), naming MI components (`fluid_pipes`, `copper_rotor`, `bronze_machine_casing`, `pump`, `tin_rotor`, `basic_machine_hull`, `tin_cable`, `steel_upgrade`) — not carried, as for slices 1–9 | jar data |

The operation rule above is runtime-generated behaviour, not a data file. At the pin every
input is carryable: `manure` is this package's own declared tank-only fluid (slice 8), the
animal count is a level entity query over the column box filtered to the pin's animal kind,
and the tick is slices 6–7's framework at the waste parameters. The electric twin's
`RedstoneControlComponent` and both twins' fluid auto-extract are not ported (deviation 26);
the manure leaves through the fluid capability instead.

## Slice 11 — the farmers (tag `1.16.5-1.21.1`, commit `f028c60c`)

Verified against the jar (`extended-industrialization-1.16.5-1.21.1.jar`: the two farmer
blockstates/models/loot tables, the farmer overlays, the `farmer_simple_tall_crop_size` data
map, the `farmer_dirt`/`farmer_plantable`/`farmer_voidable` tags, the craft/assembler recipes,
the guide) and the tag source (`EIMachines.java:130-137`, `FarmerBlockEntity.java`
[`ShapeWrapper.complete`], `FarmerShapeMatcher.java`, `SteamFarmerBlockEntity.java`,
`ElectricFarmerBlockEntity.java`, `FarmerComponent.java` and its task classes; MI's
`ShapeTemplate`/`ShapeMatcher` read at MI master for the template coordinates and the
`toWorldPos` rotation):

| What | Upstream | Where |
|---|---|---|
| machines | `hook.builder("steam_farmer", …, SteamFarmerBlockEntity::new).builtinModel(BRONZE_PLATED_BRICKS, "farmer", front+top+active)` and electric twin on `STEEL`; both `FarmerBlockEntity extends BasicMultiblockMachineBlockEntity` | `EIMachines.java:130-138` |
| shape sizes | steam `ShapeWrapper(2)`: heights 4, 5; electric `ShapeWrapper(4)`: heights 4–7 (`height = i + 4`) | the two block entities' `SHAPES` |
| shape layers | top (`y=0`), second (`y=-1`) and bottom (`y=-height+1`) layers are the base casing 3×3 (`add3by3` x −1..1, z 0..2, controller cell removed at build); middle layers are pipe casing, hollow centre skipped then filled with pipe casing at `(0, y, 1)`; hatch flags only on middle layers: `ITEM_INPUT, ITEM_OUTPUT, FLUID_INPUT` (+ `ENERGY_INPUT` electric) | `ShapeWrapper.complete:270-286`; MI `ShapeTemplate.add3by3` |
| casings | steam base `MI bronze_plated_bricks`, pipe `MI bronze_machine_casing_pipe`, hatch casing `Casings.BRONZE_PIPE` (imitates the pipe block); electric base `MI steel_machine_casing`, pipe `MI steel_machine_casing_pipe`, hatch `STEEL_PIPE` | `Steam/ElectricFarmerBlockEntity` static `SHAPES`; `EIMachines.java:84-85` |
| dirt disc | at `y=-1`: every `(x, z)` with `x²+z² < (int)((4.5 + 2i)²)`, skipping `|x|≤1 ∧ |z|≤1`, added at template `(x, -1, z+1)`; the `DIRT` member accepts the `farmer_dirt` tag blocks or a water fluid state; crops stand on `dirtPos.above()` | `ShapeWrapper.complete:288-307,225-230`; jar tag `farmer_dirt` (soul_sand, netherrack, `#minecraft:dirt`, `#c:sands`, `#neoforge:villager_farmlands`, `#nylium`, modded farmlands) |
| rotation | `toWorldPos`: NORTH `(−x,y,z)`, SOUTH `(x,y,−z)`, EAST `(−z,y,−x)`, WEST `(z,y,x)` | MI `ShapeMatcher.toWorldPos:71-82` |
| tick | `FarmerBlockEntity.tick`: if enabled and shape valid, `consumeEu(getEuCost())`; only a positive draw marks active and calls `farmer.tick()`. Base euCost 32 (steam) / 64 (electric, guide: "32 EU/t of steam … 64 EU/t"); steam draws out of the fluid inputs (`SteamHelper.consumeSteamEu`), electric sums its matched energy hatches | `FarmerBlockEntity.java:175-200,143-149`; the two `consumeEu` overrides |
| component tick | `processTick++` (wrap at `60*20` after the tasks run); tasks run in `FarmerTaskType` order | `FarmerComponent.tick:187-209` |
| process rates | steam: TILLING (1,1), HYDRATING (1,1), HARVESTING (1, 2*20), PLANTING (1,10); electric: TILLING (1,1), HYDRATING (1,1), FERTILIZING (1,1), HARVESTING (Integer.MAX_VALUE, 5), PLANTING (1,5). A task runs when `processTick % interval == 0`, at most `maxOperations` successes | `Steam/ElectricFarmerBlockEntity.PROCESS_RATES`; `FarmerTask.run:48-61` |
| harvesting | first tile (`FarmerBlockMap` order = the disc offsets' order) whose crop has a handler and `isFullyGrown`: handlers are `BushBlockHarvestable` (BushBlock with an integer `age`, fully grown at max age; the one crop block), `SimpleTallCropHarvestable` (data-map blocks, whole column `0..=maxHeight` when taller than one), `GrowingPlantHarvestable` (upward growing plants, column of 2+), `TreeHarvestable`; drops are the per-block loot rolls (`state.getDrops`), simulated into the item outputs first — voidable-tagged drops (`farmer_voidable`) may be discarded when they do not fit, others block the harvest (and cache the drops); harvested blocks become air (or their fluid's legacy block) | `HarvestingFarmerTask.java`; the four harvestable classes; jar data map (`cactus`, `sugar_cane`, max_height 3) |
| planting | plantables from the item inputs (`farmer_plantable` tag), tried on each tile in order under the planting mode (steam default AS_NEEDED: any plantable on the first suitable tile; electric default ALTERNATING_LINES: `line % plantables.size()` — coincident for one type); a tile plants when its crop cell is air/its fluid's legacy block and the placement state can stand on the soil; the item is taken from the inputs | `PlantingFarmerTask.java`; `PlantingMode.java`; `StandardFarmerPlantable`/`SpecialFarmerPlantable` |
| tilling / hydrating | tilling only when the GUI toggle is on (`tilling` defaults false) and water is simulated available (50 mB): dirt-tag blocks become farmland via the hoe-till tool state. Hydrating: farmland below moisture 7 is set to 7, paying 50 mB of water a tile | `TillingFarmerTask.java`; `HydratingFarmerTask.java`; `FarmerComponent.consumeWater/tick` |
| recipes | craft/assembler rows only (`recipe/machines/farmer/…`), naming MI components (`robot_arm`, `large_motor`, `large_pump`, `steel_machine_casing`, `analog_circuit`, `motor`, `steel_combine`, `bronze_machine_casing_pipe`) — not carried, as for slices 1–10 | jar data |

At the pin every input the ported half names is carryable: the shape is a pure rule over
block reads (MI's chunk listeners are replaced by a fresh match each tick); crop ids and
`age` read off the level; drops roll through the pin's block-drops read
(`level.block_drops`, the analogue of upstream's `state.getDrops`); harvested blocks leave
with `level.set_block(air)` and planted ones go in with `level.set_block` of the block item's
state. Upstream's hatch blocks (item/fluid/energy) have no counterpart in this port, so the
controller carries the equivalent slots/tanks/buffer (deviation 27), and the GUI shape/Tilling/
planting-mode selection, hydrating, fertilizing, trees and growing plants are not ported
(deviations 28–30).

## Slice 12 — the large furnace family (tag `1.16.5-1.21.1`, commit `f028c60c`)

Verified against the jar (`extended-industrialization-1.16.5-1.21.1.jar`: the four
controllers' blockstates/models/loot tables, the `large_furnace`/`large_macerator` overlays,
the `large_electric_furnace_tier` data map, the craft/assembler recipes, the batching guide)
and the tag source (`EIMachines.java:145-210`, `EIConfig.java` BatchingMachines,
`LargeElectricFurnaceBlockEntity.java`; the multiplied classes in tesseract-neoforge —
`MultipliedCrafterComponent`, `EuCostTransformer(s)`, the abstract steam/electric multiplied
block entities — read at its master as analysis only; MI's `ShapeTemplate`/`ShapeMatcher`
for the template coordinates and rotation):

| What | Upstream | Where |
|---|---|---|
| machines | four controllers: `large_steam_furnace` (`SteamMultipliedCraftingMultiblockBlockEntity`, FURNACE), `large_electric_furnace` (`LargeElectricFurnaceBlockEntity`, FURNACE, LV), `large_steam_macerator` (MACERATOR), `large_electric_macerator` (MACERATOR, LV) — the brief named three of the four; the jar's fourth (steam macerator) is carried too, measured over the pointer | `EIMachines.java:154-210` |
| steam furnace shape | `ShapeTemplate.Builder(FIREBRICKS)`: `add3by3(-1, fireClayBricks, false, ITEM_INPUT+ITEM_OUTPUT+FLUID_INPUT)`, `add3by3(0, bronzePlatedBricks, true, NO_HATCH)`, `add3by3(1, bronzePlatedBricks, false, NO_HATCH)`; 25 members (hollow centre `(0,0,1)` at the controller layer, controller `(0,0,0)` removed at build) | `EIMachines.java:145-153`; MI `ShapeTemplate.add3by3/build` |
| electric furnace shapes | two templates by coil tier: `add3by3(0, heatproofMachineCasing, false, ITEM+ENERGY_INPUT)`, `add3by3(1, coil, true, NO_HATCH)`, `add3by3(2, heatproof, false, hatches)`; tiers from the data map: cupronickel 16 / 0.75, kanthal 32 / 0.75 (the code's `DEFAULT_TIERS` agree); the GUI `rangedShapeSelection` picks the active shape | `LargeElectricFurnaceBlockEntity.java:79-87,117-140`; jar `data_maps/block/large_electric_furnace_tier.json` |
| macerator shapes | `add3by3LevelsRoofed(-1, 1, member, hatches)`: bottom/top full with hatch flags, middle hollow without; steam member MI bronze plated bricks with ITEM+FLUID hatch flags, electric member EI steel plated bricks with ITEM+ENERGY flags | `EIMachines.java:175-210`; MI `add3by3LevelsRoofed` (hollow except at min/max Y) |
| batching config | `EIConfig.Batch​ingMachines` defaults: largeSteamMaceratorSize 8 / EU 0.75, largeSteamFurnaceSize 8 / 0.75, largeElectricMaceratorSize 16 / 0.75; sizes are maxima (configurable) | `EIConfig.java:105-153` |
| multiplier | `calculateMultiplier`: item-input multiplier (matching items across input hatches / input amount, capped at max) and item-output multiplier (binary search, largest whose outputs all fit) and the fluid pair; any stage ≤ 1 yields 1; `max > 1` gates the whole computation | `MultipliedCrafterComponent.java` |
| EU cost | `recipeEnergy = transform(totalEu) = (long)(totalEu × multiplier × percentage)`; the per-tick rate is `getRecipeMaxEu` with base/recipe/ceiling each transformed the same way (`(long)(eu × multiplier × pct) + bonus`); steam base is the overclock component's bronze 2 (steel hatch → 4), ceiling = base; electric LV base 8, ceiling 32 | `EuCostTransformer.PercentageEuCostTransformer`; `AbstractModularCrafterComponent.updateActiveRecipe/getRecipeMaxEu`; the two abstract multiplied BEs |
| tick | `AbstractMultipliedCraftingMultiblockBlockEntity.tick`: NOT_MATCHED does nothing but decay efficiency; TRYING_TO_RESUME waits for outputs to fit; NORMAL_OPERATION runs `tickRecipe` (start takes `multiplier ×` inputs, finish puts `multiplier ×` outputs) | the abstract class; `MultipliedCrafterComponent.tryStartRecipe/putItemOutputs` |
| recipes | furnace: `MIMachineRecipeTypes.FURNACE` = its own machine recipes (none in the jar) + every vanilla smelting recipe converted at eu 2, duration = cooking time — regenerated from the prepared 26.3 smelting rows (67 plain-item rows); macerator: `MIMachineRecipeTypes.MACERATOR`, MI's own rows — the plain vanilla deterministic set carried (13 rows, eu 2 × 100, the ancient-debris row × 800); tag-input rows and MI-material rows are not carried | jar data; MI jar `recipe/vanilla_recipes/macerator/` |
| recipes (own blocks) | craft/assembler rows only (`recipe/machines/large_{steam,electric}_{furnace,macerator}/…`), naming MI components — not carried, as for slices 1–11; the creative tab is the entry point | jar data |

At the pin every input the ported half names is carryable on the farmers' discipline: the
shape is a pure runtime rule over block reads (fresh match per tick; the matched index picks
the electric furnace's coil tier and cap); the tick is the slice 1/8 `CrafterComponent` at
the transformed total with the multiplier the inputs and output room allow; tanks, slots and
the buffer sit on the controller in place of the shape's hatches (deviation 31) — no
`blocked(<symbol>)` was needed. Upstream's hatch blocks, the steam steel-upgrade hatch and
overclock catalysts, the GUI shape selection, upgrades/redstone/overdrive and the macerator's
tag/material rows are recorded deviations below.

## Slice 13 — the processing array (tag `1.16.5-1.21.1`, commit `f028c60c`)

Verified against the jar (`extended-industrialization-1.16.5-1.21.1.jar`: the
`processing_array` blockstate/model/loot table, its two front overlays, the craft/assembler
recipes, the empty-by-default `processing_array_blacklist` item tag — no data file in the
jar, so the default blacklist is empty) and the tag source
(`EIMachines.java:140-143`, `ProcessingArrayBlockEntity.java`,
`ProcessingArrayMachineComponent.java`, `ProcessingArrayMachineSlot.java`,
`EIConfig.java`; the multiplied classes in tesseract-neoforge —
`MultipliedCrafterComponent`, `EuCostTransformers`, the abstract electric multiplied
block entity — read at master `ba46c224` as analysis only, clone deleted):

| What | Upstream | Where |
|---|---|---|
| machine | `processing_array` on `AbstractElectricMultipliedCraftingMultiblockBlockEntity` at `MachineTier.LV` (base 8, ceiling 32, 3,200 EU buffer through its energy hatches) — an electric **multiplied** multiblock like slice 12's, not a hatch-interface block | `EIMachines.java:140-143`; `ProcessingArrayBlockEntity` constructor |
| shapes | **four** registered templates (`SPLIT` truncated by `processingArrayMaxSize`, default 4), not two: depths 3, 5, 7, 9 — `x` −1..1, `y` −1..1, `z` 0..depth−1, controller `(0,0,0)` removed: **26 / 44 / 62 / 80 members** | `ProcessingArrayBlockEntity` static builder; `EIConfig.processingArrayMaxSize` (default 4) |
| shape members | centre column `x==0 && y==0` is MI stainless casing **pipe**; middle-row sides `x!=0 && y==0` are a `PredicateSimpleMember` on the common `glass_blocks` tag with `minecraft:glass` as fallback; everything else MI **clean stainless steel machine casing** | the static builder (`SimpleMember`, `PredicateSimpleMember`) |
| hatch flags (casing positions only; glass/pipe carry none) | front layer `z==0`: `ENERGY_INPUT`; top row `y==1, z>0`: `ITEM_INPUT + FLUID_INPUT`; bottom row `y==-1, z>0`: `ITEM_OUTPUT + FLUID_OUTPUT` | the static builder's `HatchFlags` |
| machine slot | **not a placed block**: a GUI slot (`HackySlot`, `CONFIGURABLE_STACKS`) holding a stack of machine **items** (`ProcessingArrayMachineComponent`, saved as `machinesStack`, dropped on break); the slot's max stack is the active shape's cap | `ProcessingArrayMachineSlot`; `ProcessingArrayMachineComponent` |
| acceptance rule | the item is not in `processing_array_blacklist` (empty by default), is a `BlockItem`, its block is a `MachineBlock`, and its block entity instance is an `ElectricCraftingMachineBlockEntity` — of EI's registrations: the **electric** tier of the single-block crafting families (bending machine, alloy smelter, canning machine, composter, brewery). This port registers the electric canning machine, electric composter and electric brewery (bending/alloy are not ported — MI items) | `ProcessingArrayMachineSlot.isMachine/getMachine`; `EIMachines.singleBlockCrafting` |
| recipe type + batch cap | `getRecipeType()` is the placed machine's; `getMaxMultiplier()` is the placed machines' **count** (capped in practice by the shape's slot max: `(int)(8 * 2^index)` = 8/16/32/64 for shapes 0–3). Not a size × machines product: the count already cannot exceed the shape's cap | `getRecipeType/getMaxMultiplier/getMachineStackSize` |
| EU semantics | `EuCostTransformers.percentage(processingArrayEU)`, default **1.0** (`EIConfig.Batch​ingMachines`, the tooltip line omitted at 1): total = `(long)(totalEu × multiplier × 1.0)`; per-tick base/recipe/ceiling transform the same way | `getEuCostTransformer`; `EIConfig.java:158-163`; `PercentageEuCostTransformer` |
| multiplier | `MultipliedCrafterComponent.calculateMultiplier` (slice 12's): item-input multiplier, item-output binary search, fluid-input and fluid-output multipliers against `getMaxMultiplier()`; any stage ≤ 1 yields 1 | tesseract `MultipliedCrafterComponent` |
| shape selection | GUI `ShapeSelection` cycles the four shapes, refusing a shrink below the placed machines' count; the matched shape at any tick is what this port reads (deviation 33) | `ProcessingArrayBlockEntity` constructor |
| recipes (own block) | craft/assembler rows (`recipe/machines/processing_array/…`), naming MI components (`robot_arm`, `digital_circuit`, `assembler`, `clean_stainless_steel_machine_casing`) — not carried, as for slices 1–12; the creative tab is the entry point | jar data |

At the pin every input the ported half names is carryable on the farmers'/slice-12
discipline: the shape is a pure runtime rule over block reads (fresh match per tick; the
matched index gives the machine cap the placed count is clamped to); the tick is slice 12's
multiplied tick generalised over each accepted family's recipe list (the array's own recipe
type is the placed machine's); the machine stack is a fifth container slot on the controller;
tanks, recipe slots and the LV buffer sit on the controller in place of the shape's hatches
(deviation 33) — no `blocked(<symbol>)` was needed. Upstream's hatch blocks, the GUI machine
slot and shape selection, upgrades/redstone/overdrive (the slot panel the array re-registers
when upgrades are disallowed) and the bending/alloy families (not ported in this package at
all) are recorded deviations/gates below.

## Slice 14 — the electric beacon (tag `1.16.5-1.21.1`, commit `f028c60c`)

Verified against the jar (`extended-industrialization-1.16.5-1.21.1.jar`: the
`electric_beacon` blockstate/model/loot table, its `electric_beacon` texture, the
craft/assembler recipes, the guide) and the tag source (`EIMachines.java:216-225`,
`ElectricBeaconMachineBlockEntity.java`, `ElectricBeaconShapeMatcher.java`,
`BeaconBeamComponent.java`, `BeaconEffectComponent.java`, `EIConfig`-free constants in the
two components; the vanilla potion table in the pin's own
`horizon-client-core/src/potions.rs`):

| What | Upstream | Where |
|---|---|---|
| machine | `hook.builder("electric_beacon", …, ElectricBeaconMachineBlockEntity::new)` with `ElectricBeaconMachineBlock` (render shape MODEL), `lightLevel 15`, `noOcclusion`, item rarity RARE; a `BasicMultiblockMachineBlockEntity` — **not** a single-block machine (the slice brief's "single-family block" pointer corrected by the artefact) | `EIMachines.java:216-225`; `ElectricBeaconMachineBlock.java` |
| shapes | **four** pyramid templates (`MAX_LAYERS` 4): for index `i`, `size = i + 1`, layers `layer = 0..=size` at `y = -layer-1`, each a `(2*layer+3)^2` square centred on the controller column (3x3 at the top, one wider a layer) — 34 / 83 / 164 / 285 members | `ElectricBeaconMachineBlockEntity` static builder:289-321 |
| members | bottom layer (`layer == size`): MI `steel_machine_casing` with `ENERGY_INPUT + ITEM_INPUT + ITEM_OUTPUT` hatch flags; other layers: centre column MI `steel_machine_casing_pipe`, everything else a `beacon_base_blocks`-tag metal (`SimpleMember.forBlockTag(Blocks.IRON_BLOCK, …)`) | the static builder |
| beam | `BeaconBeamComponent.calculateBeamSections`: from `controllerPos.above()` to the WORLD_SURFACE heightmap; a block with no beacon colour multiplier and light-blocking ≥ 15 (not bedrock) empties the sections — the beacon is inactive. Coloured blocks tint sections (renderer) | `BeaconBeamComponent.java:51-97` |
| tick | shape valid + redstone allows + beam active: `effect.tryConsumePotion(inventory)` **first**, then `consumeEu(getEuCost())` over the matched energy hatches; `active = eu == euCost` (a partial payment is drained and the tick does not count) | `ElectricBeaconMachineBlockEntity.tick:200-249` |
| EU cost | `getEuCostPerEffect() = 256`, cost = 256 × active effects **a tick**; the guide: "256 EU/t per effect" (a speed potion lasts 4 minutes for 256 EU/t, turtle master 20 s at 512) | `:136-144`; jar guide `machines/beacon.md` |
| potion rule | input stack carrying `potion_contents` with effects: skip instantaneous and `electric_beacon/blacklist`-tagged effects (the jar ships **no** blacklist tag file, so the blacklist is empty); 1..3 effects (`MAX_EFFECTS`, though the comment says no larger than 6); run ticks = `ceil(minDuration * 0.5)` (infinite = 10 min); take one potion, put one glass bottle out | `BeaconEffectComponent.java:76-211` |
| application | every `gameTime % (4 * 20) == 0` tick while paid: players in `AABB(controller).inflate(range).expandTowards(0, height, 0)`, `range = layers * 20 + 10` (30/50/70/90, `layers = shapeIndex + 1`), each effect `(effect, (9 + layers*2) * 20 ticks, amplifier, ambient, visible)`; `remainingEffectTicks` decrements only on paid ticks with effects loaded | `:100-123`; guide table |
| full netherite | an advancement trigger when the largest shape's iron positions are all netherite (not carried) | `:171-198` |
| recipes (own block) | craft (advanced machine casing, emerald plates, glass, nether star, pump, steel large plate) and assembler rows naming MI components — not carried, as for slices 1–13; the creative tab is the entry point | jar data `recipe/machines/electric_beacon/` |

At the pin every input the ported half names is carryable on the farmers'/slice-11
discipline: the shape is a pure runtime rule over block reads (fresh match per tick; the
square centred pyramid reads the same under MI's facing rotation, so offsets are world
offsets); the beam's opaque-column test is the pin's sky read one above the controller
(coloured glass passes light in both — the tinted sections and the beam renderer are not
ported); applying an effect is `LivingRef::add_effect` with an `ActiveEffect` (ambient,
visible, icon), the targets the level's entities in the inflated box filtered to players;
the potion rule reads `potion_contents.potion` off the input stack against the generated
vanilla table. Slots and the LV buffer sit on the controller in place of the shape's
hatches (deviation 35) — no `blocked(<symbol>)` was needed. Upstream's hatch blocks, the
GUI shape/effects view, the redstone control, the advancement trigger, sounds and the
beam renderer are recorded deviations below.

## Slice 15 — the machine chainer (tag `1.16.5-1.21.1`, commit `f028c60c`)

Verified against the jar (`machine_chainer` / `machine_chainer_relay` blockstates,
models, loot tables, the five-plus-one overlay textures and the guide
`machines/machine_chainer.md`) and the tag source
(`EIMachines.java:372`, `EIBlocks.java:49`, `EIConfig.java:17-34`,
`MachineChainerMachineBlockEntity.java`, `ChainerComponent.java`,
`ChainerLinks.java`, the three `Chainer*Handler.java` and the three linkables;
`CableTier.java` read in the modern_industrialization clone already in
`ports/_shared/upstream/`):

| What | Upstream | Where |
|---|---|---|
| machine | `hook.builder("machine_chainer", …, MachineChainerMachineBlockEntity::new)` with only `registerCapabilities` — an MI machine (LV casing in its model) with **no inventory of its own** (`getInventory()` is `MIInventory.EMPTY`) and **no tanks or buffer**: its item, fluid and energy handlers are the linked machines' own, combined | `EIMachines.java:372-374`; `MachineChainerMachineBlockEntity.java:65-75,168-171` |
| link line | from the chainer along its `orientation.facingDirection` (any direction, up/down included), positions `1..=maxConnections` consecutive: a success joins, the first failure that does not invalidate everything **ends the chain** | `ChainerLinks.invalidate:263-299`; guide |
| connections cap | `machineChainerMaxConnections`, config range 1..128, default **64** | `EIConfig.java:20-23` |
| linkables | three behaviours: the relay tag (success, no handlers — filler); any MI `MachineBlockEntity` (success only if it exposes an item, fluid or energy handler); the `#machine_chainer/linkable` tag (MI barrels/tanks by default). A chainer facing along or against our line, or whose links recursively contain our origin, **fails and clears everything** at its position | `ChainerRelayLinkable.java`; `MachineBlockLinkable.java:test`; `TaggedLinkable.java`; jar tag files |
| link rebuild | on placement/casing change, on neighbour-notify at the origin, a linked cell, the cell after the chain or the fail cell, and every 200 ticks | `MachineChainerMachineBlockEntity.java:110-139,205-220`; `ChainerComponent.java:46-56` |
| energy cap | `getMaxTransfer() = cableTier.getMaxTransfer() * machineChainerMaxTransferMultiplier` (config default **3**, 0 = infinite); LV cable `getMaxTransfer()` = `eu * 8` = 32 * 8 = **256 EU/t**, so one handler call moves at most **768 EU**. Handlers only touch linked machines whose cable tier `canConnect` (equal tier: LV here); insertable on every face but the output direction, extractable only there | `MachineChainerMachineBlockEntity.java:161-165`; `EIConfig.java:31-34`; `CableTier.java:51,115-117`; `ChainerEnergyHandler.java:receive/extract`; capability registration `:272-280` |
| items/fluids | the same aggregated handlers: slots and tanks of every linked machine appear as one combined handler at the chainer, gated on the redstone control allowing operation (default ignore) | `ChainerItemHandler.java`; `ChainerFluidHandler.java`; tick `:222-236` (auto-extract in the output direction) |
| persistence | only `connected_machines` (the count) and `fail_position` are saved; handlers are rebuilt from the world | `ChainerComponent.java:135-153` |
| relay block | `EIBlocks.java:49`: a plain `Block` (metal map colour, destroy time 4, requires correct tool), tagged `machine_chainer/relay`; cube-column model, advanced-hull ends, EI relay-side texture | `EIBlocks.java:49`; jar model |
| own recipes | assembler rows naming MI components (advanced hull, large motor/pump, 64x pipes/cable for the chainer; plates/coil/pipes for the relay) — not carried, as for slices 1-14 | jar data `recipe/machines/machine_chainer*/` |

At the pin the energy half is carryable (a block-energy capability with
insert/extract and a per-call cap, a tick that scans block reads and pushes
through the capability — slices 1-14's surface), so the FE leg is ported.
The item/fluid half is not: `Registrar::block_container` and the tank
declaration are static descriptions of the block's **own** block entity
(`ModContainer` slot count/faces, tank capacities); `surface.json` has no
registration by which a block's handler could proxy other block entities'
slots or tanks, so the combined item/fluid handler is
`blocked(no proxy container/tank handler registration)`. The chain scan, the
relay pass-through, the caps and the EU forwarding are ported; upstream's
auto-extract toggles, output-direction sidedness, client highlight renderer
and the `machine_chainer_many` advancement trigger are recorded deviations.

## Slice 16 — the tesla family (tag `1.16.5-1.21.1`, commit `f028c60c`)

Verified against the jar (blockstates/models/loot for the coil, lethal coil,
tower, receiver, five receiver hatches, five windings, particle generator and
polished silver casing; the overlay/winding textures; the guide
`machines/tesla.md`; the `tesla_tower_tier` data map and the `tesla` damage
type) and the tag source (`EIMachines.java:212,399-440`, `EIConfig.java:66-99`,
`TeslaCoilMachineBlockEntity.java`, `TeslaTowerBlockEntity.java` +
`TeslaTowerShapes.java` + `TeslaTowerTier.java`, `TeslaReceiverMachineBlockEntity.java`,
`TeslaReceiverHatchBlockEntity.java`, `LethalTeslaCoilMachineBlockEntity.java`,
`TeslaParticleGeneratorMachineBlockEntity.java`, the `network/` package
(`TeslaNetwork`, `TeslaTransferLimits`, `TeslaTransmitterComponent`,
`TeslaReceiverComponent`, `TeslaReceiver`), `TeslaCalibratorItem.java`,
`TeslaHandheldReceiverItem.java`, `PlayerTeslaReceiver.java`,
`TeslaTowerUpgradeComponent.java`; `CableTier.java` and `CasingComponent.java`
and `ShapeTemplate.java` read in the modern_industrialization clone):

| What | Upstream | Where |
|---|---|---|
| network | one transmitter per network, keyed by its own `WorldPos`; receivers join by key, and may take energy only when the transmitter is loaded, of exactly the receiver's cable tier, and within range on every axis (same dimension unless interdimensional). Voltage is checked before range | `TeslaNetwork.java:48-200`; `TeslaReceiver.java:26-53`; `TeslaReceiverComponent.java:53-68`; guide |
| linking | the calibrator: sneak-use a transmitter to select its key onto the held stack (`selected_tesla_network` component), use a receiver to link it; receiver placement with the calibrator in the offhand links too; sneak-use air clears the selection | `TeslaCalibratorItem.java:36-114`; guide |
| coil | `tesla_coil` (LV casing model): buffer `30 * 20 * eu` EU behind the casing-selected tier (default LV, `CasingComponent` reading a hull item; `canInsertEu` = equal tier), insertable only. Tick: pay passive drain `tier.eu / 16` EU (LV 2) — only a full payment transmits, up to `tier.getMaxTransfer()` (LV 256 EU/t), range `teslaCoilRange` (config default **32**). A singing note block drops the drain to 1 EU and stops transmission | `TeslaCoilMachineBlockEntity.java:82-103,240-284`; `EIConfig.java:66-71`; `CasingComponent.java:150-187` |
| tower | `tesla_tower` multiblock (clean-stainless casing model): 17 layers x 7 x 7 through `LayeredBuilder` (`#` controller at the base centre; 212 members: 23 clean-stainless `S` energy-hatch positions, 16 pipe `P`, 129 polished-silver `T`, 44 winding `W`/`w`); five registered tiers by winding block with transfer/drain/range from the shape tier (copper 1,536 EU / 64 EU / 32, electrum 6,144 / 256 / 64, aluminum 49,152 / 1,024 / 128, annealed 393,216 / 4,096 / 256, superconductor 6,144,000,000 / 16,384 / 512) and voltage from the matched energy hatches (all one cable tier); the range source is the top-load position (3 behind, 14 up). Tick as the coil's, gated on a valid shape | `TeslaTowerShapes.java:28-121`; `TeslaTowerBlockEntity.java:74-79,145-156,183-223,292-321,333-339`; jar `data_maps/block/tesla_tower_tier.json` |
| receiver | `tesla_receiver` (LV casing model): buffer `30 * 20 * eu` EU, tier from its casing hull; the network inserts through it, cables extract on the output face only; its tick auto-outputs on that face. Priority -16..16 orders the fair share | `TeslaReceiverMachineBlockEntity.java:74-85,207-228,258-266`; `TeslaReceiverComponent.java:27,115-123,163-177` |
| distribution | `TeslaNetwork.receive`: priority buckets, then `TransferHelper.distributeLong` (shuffle, sort by simulated room, fair share `remaining / remaining-targets`) | `TeslaNetwork.java:152-176`; tesseract `TransferHelper.java:568-602` |
| receiver hatches | `{lv,mv,hv,ev,superconductor}_tesla_receiver_hatch` (`CableTier.allTiers()`), each its tier's `30 * 20 * eu` EU buffer, insertable at equal tier only, an `ENERGY_INPUT` hatch whose receiver component feeds a multiblock directly; right-clicking another tier's hatch swaps it | `EIMachines.java:409-415`; `TeslaReceiverHatchBlockEntity.java:74-79,176-197,248-322` |
| lethal coil | `lethal_tesla_coil`: buffer `30 * 20 * eu`, every 20 ticks if it can pay `eu / 8` EU (+ enchantment module surcharge) it hurts every living entity in the +/-2 box (config range 2) for the tier's damage (`eu / 16`, superconductor `Integer.MAX_VALUE` by config) from the `tesla` damage type as a fake player (the placer); players only when its toggle is on and not the placer | `LethalTeslaCoilMachineBlockEntity.java:52-62,91-102`; `LethalTeslaCoilComponent.java:64-157`; `EIConfig.java:77-99` |
| particle generator | `tesla_particle_generator`: no-collision, no-occlusion, instabreak decorative block; its tick only sets the active flag for the client arc renderer (five sizes, force-hide toggle) | `TeslaParticleGeneratorMachineBlockEntity.java:52-129`; `EIMachines.java:430-440` |
| handheld / player | `tesla_handheld_receiver`: holding it on a transmitter selects that network onto the stack; a player carrying it becomes a mobile receiver charging the inventory's energy items (no voltage check — `getCableTier` throws). `tesla_interdimensional_upgrade` in a tower's upgrade slot makes its receivers' range/dimension checks pass | `TeslaHandheldReceiverItem.java:29-62`; `PlayerTeslaReceiver.java:14-92`; `TeslaTowerUpgradeComponent.java:22-45`; `TeslaNetwork.java:95` |
| renderer | client block-entity renderers draw arc models (`tesla/<part>`) between transmitter and receivers from the active flag, with plasma shaders, buzzing/singing sounds and electrocuted-entity packets — no server logic | `client/ber/tesla/**`, `client/model/tesla/**`, `TeslaCoilMachineBlockEntity.java:85-92,166-182` |
| own recipes | craft/assembler rows naming MI components (hulls, cables, casings) — not carried, as for slices 1-15; the creative tab is the entry point | jar data `recipe/machines/{tesla_*,*_tesla_receiver_hatch}` |

At the pin the coil/tower/receiver/hatch energy leg is carryable on the
precedent surface (a block-energy capability with insert/extract, a tick that
scans block reads and pushes through the capability, the shape matched fresh
— slices 11-15), with three real gates: the calibrator's selected-network
component cannot be written (the use hooks hand the held stack read-only —
`UseOnEvent.stack`/`OnItemUseFirstEvent.stack` are `&ItemStack` in
`surface.json`, the slice-3 axe precedent — so linking is the
range-and-voltage rule alone, deviation 39); the superconductor hatch's and
tower tier's FE rates overflow the declared i32 `ModEnergyBuffer` capacity
(`blocked(ModEnergyBuffer capacity i32 overflow)` for the SV hatch, saturation
recorded for the SV tower tier); and the lethal coil's custom `tesla` damage
type has no registration surface in the content API
(`blocked(no damage-type registration)`). The handheld/player receivers ride
on the same calibrator component write, so they are gated with it. The
particle generator and the arc renderer are client-only (separable, recorded).

## Slice 17 — the large configurable chest (tag `1.16.5-1.21.1`, commit `f028c60c`)

Verified against the jar (`extended-industrialization-1.16.5-1.21.1.jar`: the
`large_configurable_chest` blockstate/model/loot table, the `large_steel_crate`
casing texture, the craft/packer recipes) and the tag source
(`EIMachines.java:394-397`, `LargeConfigurableChestMachineBlockEntity.java`; MI's
`ConfigurableItemStack`/`AbstractConfigurableStack`/`MIStorage`/`OrientationComponent`
and its identical 27-slot `ConfigurableChestMachineBlockEntity` read in the
`modern_industrialization` clone at `a02b76f` as analysis only):

| What | Upstream | Where |
|---|---|---|
| machine | `hook.builder("large_configurable_chest", …, LargeConfigurableChestMachineBlockEntity::new)` with `builtinModel(Casings.LARGE_STEEL_CRATE, front(false).active(false))` and `registerItemApi` only — no fluid/energy registration | `EIMachines.java:394-397` |
| slots | **54** × `ConfigurableItemStack.standardIOSlot(true)` (`playerInsert` + `pipesInsert` + `pipesExtract`), GUI `SlotPositions` 9x6 at (8,30), background height 180+54; MI's own chest is the same at 27 | `LargeConfigurableChestMachineBlockEntity.java:32-38`; `ConfigurableChestMachineBlockEntity.java:49-57` |
| per-slot config | `pipesInsert`/`pipesExtract` (both on fresh), `playerLockable`/`playerLocked` + `lockedInstance`, `adjCap` default 64 clamped 0..64 — all saved per slot with the item key and amount | `AbstractConfigurableStack.java:51-57,74-87,345-361`; `ConfigurableItemStack.java:83-91,147-162,179-186` |
| insert/extract filter | `MIStorage.insert` filters `canPipesInsert` (and capacity `min(adjCap, maxStack) - amount`); `AbstractConfigurableStack.extract` returns 0 unless `pipesExtract`; direction is never consulted | `MIStorage.java:101-108`; `AbstractConfigurableStack.java:282-297` |
| sidedness | `registerItemApi` hands back the one inventory handler for every direction — there are **no per-face modes** and no input/output slot routing | `MachineBlockEntity.java:259-264` |
| orientation | `OrientationComponent.Params(true /*hasOutput*/, true /*hasExtractItems*/, false)`: `facingDirection`, one `outputDirection` (default NORTH, set from the placer's view on placement; sneak-wrench sets it to the clicked face), `extractItems`/`extractFluids` toggles — all saved | `OrientationComponent.java:40-64,95-121` |
| tick | shuffle-free push: if `orientation.extractItems`, `inventory.autoExtractItems(level, pos, outputDirection)` — `TransferHelper.moveAll` into the neighbour's item handler when it is not full, every tick | `LargeConfigurableChestMachineBlockEntity.java:58-70`; `MIInventory.java:89-102` |
| casing/model | `Casings.LARGE_STEEL_CRATE = registerCubeAll("large_steel_crate", …)` (EI's own 996 B texture, `cube_all`); jar block model is MI's `machine` loader over it with default auto/output overlays | `EIMachines.java:87`; jar `models/block/large_configurable_chest.json`, `models/machine_casing/large_steel_crate.json` |
| own recipes | craft (MI configurable_chest ×2 over an MI conveyor) and packer (4 EU × 100) rows naming MI items — not carried, as for slices 1-16; the creative tab is the entry point | jar data `recipe/machines/large_configurable_chest/` |

At the pin the ported half is carryable: the 54-slot all-faces container is a
static `ModContainer`; the per-slot insert toggle + adjusted capacity ride
`can_place_item` (the pin's `Container.canPlaceItem` hook, asked by every
insertion path including the `ITEMS` capability); the auto-extract push is an
`ITEMS` capability insert in a transaction; the output face/toggle and slot
configs are saved NBT behind the `chestslot`/`chestout` harness commands. Three
parts have no pin surface and are gated per part: per-face modes
(`blocked(no per-face container admission hook)` — and upstream has none),
the extract toggle on the external capability path
(`blocked(no can-take/extract admission hook)`), and lock-by-item
(`blocked(no item-id resolution in can_place_item)` — no host, opaque key).

## Slice 18 — the universal transformer (tag `1.16.5-1.21.1`, commit `f028c60c`)

Verified against the jar (`extended-industrialization-1.16.5-1.21.1.jar`: the
`universal_transformer` blockstate/model/loot table, its side/top overlay
textures, the craft/assembler recipes) and the tag source
(`EIMachines.java:376-379`, `UniversalTransformerMachineBlockEntity.java`,
`TransformerTierComponent.java`,
`machines/guicomponent/universaltransformer/UniversalTransformerSlots.java`;
MI's `CableTier.java`, `EnergyComponent.java`, `EnergyHelper.java` and
`OrientationComponent.java` read in the `modern_industrialization` clone at
`a02b76f` as analysis only):

| What | Upstream | Where |
|---|---|---|
| machine | `hook.builder("universal_transformer", …, UniversalTransformerMachineBlockEntity::new)` with `builtinModel(CableTier.LV.casing, …, top+side, front(false).active(false).outputTextureEnergy())` and `registerEnergyApi` only — `getInventory()` is `MIInventory.EMPTY`, no tanks | `EIMachines.java:376-379`; `UniversalTransformerMachineBlockEntity.java:79-83` |
| tiers | two `TransformerTierComponent`s (from, to): the casing item in each GUI slot names its tier (`CableTier.itemKey` match: MV advanced hull, HV turbo hull, EV highly-advanced hull, SV quantum hull; LV's key is null, so an empty/unmatched slot stays LV). Defaults LV/LV; saved as `casing_from`/`casing_to`; casing stacks are `DropableComponent` drops | `TransformerTierComponent.java:33-76,88-103`; `CableTier.java:51-55` |
| buffer | one `EnergyComponent` of capacity `200 * max(from.eu, to.eu)` EU (LV/LV 6,400 EU, LV/MV 25,600 EU, EV/EV 1,638,400 EU); `storedEu` saved | `UniversalTransformerMachineBlockEntity.java:55`; `EnergyComponent.java` |
| handlers | `buildInsertable(from::canInsertEu)` and `buildExtractable(to::canInsertEu && redstone)` — per-call uncapped (`receive`/`extract` bounded only by room/stored), gated by `canConnect(tier)` equality on each side | `:56-57`; `EnergyComponent.java` (`buildInsertable`/`buildExtractable`) |
| face routing | step-up (`from.eu < to.eu`): output face is extractable, all others insertable. Step-down/equal: output face insertable, all others extractable | `:93-96,177-192` (`registerEnergyApi`) |
| tick | step-up: `EnergyHelper.autoOutput` to the output neighbour only; else to every direction but the output. `autoOutput` gates on `storage.canConnect(toTier)` then `EnergyStorageUtil.move(source, dest, Long.MAX_VALUE)` — no per-tick cap in the transformer | `:99-120`; MI `EnergyHelper.java:38-47` |
| orientation | `OrientationComponent.Params(true, false, false)`: `outputDirection` default NORTH (placement sets it from the placer's view; sneak-wrench sets the clicked face), saved | `:47`; MI `OrientationComponent.java:41-44,95-121` |
| item use | right-click with an energy item drains the item into the buffer, else charges the item from it (per-stack-count loop) | `:122-175` |
| model | MI `machine` loader over the LV casing, EI side/top overlays, MI `output_energy` overlay; jar blockstate is the single `""` variant | jar `models/block/universal_transformer.json` |
| own recipes | craft (tin/aluminum/electrum cables over a basic hull) and assembler rows naming MI items — not carried, as for slices 1-17; the creative tab is the entry point | jar data `recipe/machines/universal_transformer/` |

The brief's numeric-ratio pointer is corrected by the artefact: EU is
conserved through the one buffer (insert EU out = extract EU out), so at
this port's 10 FE/EU the moved FE in equals the moved FE out exactly; the
tiers show as capacity (`200 * max`), face routing (step-up vs the rest)
and TO-tier acceptance. At the pin the buffer/tick half is carryable on
the chainer/chest surface (a static `ModEnergyBuffer` at the EV/EV
ceiling, a tick that reads neighbour blocks and pushes through the energy
capability, saved tiers/output behind a harness command). Gated per part:
the dynamic capacity and the insert/extract face split
(`blocked(no dynamic capacity/face routing in ModEnergyBuffer)` — static
registration), source-tier admission on capability insert
(`blocked(no energy insert admission hook)`), the casing GUI slots and
their drops (MI hull items this package cannot register; no GUI carrier),
the redstone gate and the item drain/charge use (no port precedent), and
superconductor pairings (`blocked(ModEnergyBuffer capacity i32 overflow)`,
the SV hatch precedent). A neighbour's cable tier has no Horizon surface
(no cable blocks are ported); the block's own tier is the proxy, as for
the tesla receivers (deviation 39's shape).

## Slice 19 — the nano suit and electric tools (tag `1.16.5-1.21.1`, commit `f028c60c`)

Read against the tag source (`EIItems.java:71-85`, `item/ElectricToolItem.java`,
`item/ElectricArmorItem.java`, `item/nanosuit/NanoSuitArmorItem.java`,
`item/nanosuit/ability/*`, `EIArmorMaterials.java`, `item/ToggleableItem.java`;
MI's `CableTier.java` eu/max-transfer and `GraviChestPlateItem.ENERGY_CAPACITY`
in the `modern_industrialization` clone as analysis only) and the jar's item
models/textures/lang/recipes. Full census:
`nanosuit-0.1.18/census.log` in the evidence dir.

| What | Upstream | Where |
|---|---|---|
| tools | `electric_chainsaw` (CHAINSAW), `electric_mining_drill` (DRILL), `nano_saber` (SABER), `nano_quantum_saber` (SABER quantum, no energy capability), `ultimate_laser_drill` (ULTIMATE), all `simpleEnergyItem` except the quantum saber; stacksTo 1, components mode/speed/energy/tool | `EIItems.java:72-76`; `ElectricToolItem.java:369-381` |
| tool capacity | `60*20*CableTier.getMaxTransfer()` EU: HV tiers 9,830,400 EU, ULTIMATE (EV) 78,643,200 EU; quantum saber 0 | `ElectricToolItem.java:107-203,833-836` |
| tool cost | `ENERGY_COST` 2048 EU: single mine/hit/strip/flatten/shear 2048, 3x3 area 6144 once, saber sweep 8192 | `:103,567-610,702-707,898-965,968-989` |
| tool speed | charged+correct `speedSetting*10` (setting 1..10, default 10), 3x3 quartered, charged-wrong 1, flat 0; correct = supported ability && !netherite-incorrect, or Tool rules when flat | `:728-750,709-725` |
| tool damage | `Type.damage()-1`: drill 7, chainsaw 9, saber 14, ultimate 19, only while charged (event clears flat); quantum saber takes MI infinite damage instead | `:753-788` |
| tool modes | sneak+use cycles: drill silk->fortune, chainsaw/ultimate silk->fortune+looting, saber looting->beheading; charged tool's enchantments gain the mode's at max level | `:300-364,898-910,1005-1016` |
| 3x3 + speed set | `ToggleableItem` activated (default false) toggled by inventory secondary-click; speed by client key packet | `ElectricToolItem.java:449-481`; `ToggleableItem.java`; `network/packet/ModifyElectricToolSpeedPacket` |
| suit pieces | 9 `NanoSuitArmorItem`s (`EIItems.java:77-85`): nano helmet/chestplate/gravichestplate/leggings/boots + 4 quantum; every piece `simpleEnergyItem` incl. quantum | `EIItems.java:173-224` |
| suit capacity | default `60*20*MV-max` = 1,228,800 EU; gravichestplate override MI `1<<24` EU; quantum capacity 0 (registered, reads empty) | `NanoSuitArmorItem.java:44,57,102-112` |
| suit defence | NANO/GRAVICHESTPLATE materials: 6 defence every type, toughness 3, knockback 0.1, enchantability 0, repair supplier throws. NANO_QUANTUM: defence map empty (0), toughness 0, knockback 0.1 | `EIArmorMaterials.java:41-67` |
| suit energy gate | `hasEnergy` = stored >= 1024 EU (quantum always); flat clears ALL attribute modifiers (no protection at all); `onHurt` pays 1024 EU per hit | `ElectricArmorItem.java:72-102`; `NanoSuitArmorItem.java:137-147` |
| abilities | helmet night vision (4 EU/t, infinite NV added/removed), leggings speed +0.4 multiplied-base (2 EU/t), boots step +1 multiplied-base (2 EU/t), gravichestplate creative flight (1024 EU/t while flying), quantum chest creative flight (free); default activated true, inventory-click toggle | `ability/*`; `NanoSuitArmorItem.java:162-216` |
| quantum extras | MI `QUANTUM_ARMOR` attribute +1/piece and saber `INFINITE_DAMAGE` — MI-namespace attributes | `NanoSuitArmorItem.java:122-133`; `ElectricToolItem.java:755-763` |
| recipes/models | craft/assembler recipes name MI components (not carried); jar item models are `neoforge:item_layers` composites (base + emissive overlay + quantum layer) over the jar textures | jar `recipe/tool/*`, `models/item/nano_*`, `models/item/electric_*` |

Gate at `11cd443` (per part, census log has the full table): the item FE
store and charge (`ITEM_ENERGY`), energy-gated break speed
(`player_break_speed` + `is_correct_tool_for_drops`), per-block cost
(`player_destroyed_block`), flat no-drops (`block_drops`), mode
enchantments (`get_enchantment_level`, `enchanted_block_loot`), hurt cost
(`hurt_enemy`), strip/flatten (`use_on` + pure tables), shear
(`item_interact_mob` + sheep NBT), the sweep's damage (`EntityRef::hurt`),
flat-clears-modifiers and speed/step modifiers
(`item_attribute_modifier`), worn ticks and night vision
(`player_tick_post`, `add_effect`/`remove_effect`), the armor damage drain
(`armor_hurt`) are all expressible. Blocked/deviation per part: the
travelling sweep entity (`blocked(no custom sweep entity type registration
in package)` — instant-arc form ported), 3x3/speed toggles
(`blocked(no inventory-click hook)`, `blocked(no client-to-server key
action)` — harness `toolset` instead), creative flight
(`blocked(no creative-flight attribute)` at 26.3 — driven through
`PlayerAbilities.may_fly` in the tick instead), quantum invulnerability and
infinite saber damage (`blocked(MIRegistries attributes are MI's)` —
quantum defence map 0 and saber-type damage shipped as the jar declares
them outside those attributes). Adjacent census rows: `steam_chainsaw`
(steam, separate family) and `robot_auto_feeder` (feeder gadget) are not
this slice.

## Slice 20 — the steam chainsaw and robot auto feeder (tag `1.16.5-1.21.1`, commit `f028c60c`)

Read against the tag source (`EIItems.java:71,87-89`, `item/SteamChainsawItem.java`,
`item/RobotAutoFeederItem.java`, `item/tooltip/SteamChainsawTooltipComponent.java`; the jar's
item models/textures/lang/recipes and the `curios:shoulders` tag) and the jar. Full census:
`steamfeeder-0.1.19/census.log` in the evidence dir. The brief's pointers are corrected by the
artefact on both families: the chainsaw holds **water**, not steam, and burns **fuel items**
stored inside it; the feeder is an energy gadget, not a robot.

| What | Upstream | Where |
|---|---|---|
| steam chainsaw | `SteamChainsawItem extends Item implements DynamicToolItem, ItemContainingItemHelper`, tags axes/hoes/swords/`c:tools/shear`, handheld model, rarity UNCOMMON, stacksTo 1; components `SILK_TOUCH=true`, `STEAM_DRILL_FUEL=EMPTY`, `WATER=0` | `EIItems.java:71`; `SteamChainsawItem.java:91-99` |
| water charge | `FULL_WATER 18000`; `use` raycasts fluids ANY and fills to full from still/flowing water; inventory auto-fill from a water-container stack whose total water × count ≥ 1000 (source never drained) | `:89,216-246,272-279,425-448` |
| fuel store | `StorageBehaviour`: capacity = the resource's max stack, insert only `burnTime > 0`; `useFuel` consumes one item when water > 0 and the fire is out, setting burn = maxBurn = that fuel's burn time, the crafting remainder reinserted into the tool | `:75-87,194-213,318-337` |
| burn tick | `inventoryTick`: burning spends 5 burn ticks and 5 water a tick; at burn 0 the fuel record is removed | `:282-306` |
| usability | `canUse`: water > 0 and (burning or a stored fuel that would light); destroy speed diamond-tier (8) when correct else 1, 0 when unusable; attack damage +7 mainhand only when usable, cleared by event otherwise | `:124-178,308-316` |
| actions | `mineBlock`/`hurtEnemy`/shear (shear tag + `IShearable`) call `useFuel`; `useOn` strips (`AXE_STRIP`, axis kept) when usable and axes-tagged; sneak+use toggles silk touch; `getAllEnchantments` carries silk touch alone when on (foil likewise), ungated by usability | `:181-192,249-270,339-388` |
| feeder | `RobotAutoFeederItem implements ISimpleEnergyItem`: capacity `CableTier.LV.getMaxTransfer() * 256` = 65,536 EU, in/out cap the capacity; `hasEnergy` ≥ 256 EU | `RobotAutoFeederItem.java:32-70`; `EIItems.java:89` (`simpleEnergyItem`) |
| feed tick | `inventoryTick`, server, `gameTime % 20 == 0`, player, foodLevel ≤ 18, hasEnergy: extract one canned food (inventory, then Curios mod-slot contents, then nested `ItemHandler.ITEM` containers), `eat` it directly (food properties, sounds, consume trigger, effect, consume 1), container (the food's `usingConvertsTo`) back to the origin handler else inventory else drop, then pay 256 EU | `:90-202` |
| canned food / tin can | `canned_food`: nutrition 2, saturationModifier 0.3, fast, converts to `tin_can`; wolf/cat food tags. `tin_can`: plain item | `EIItems.java:87-88` |
| recipes | craft rows naming MI components (`c:gears/copper`, furnace, bucket, diamond, `iron_large_plate` / bronze curved plate, electronic circuit, motor, robot arm, redstone battery) — not carried, as for slices 1–19 | jar `recipe/tool/craft/{steam_chainsaw,robot_auto_feeder}.json` |

Gate at `11cd443` (per part, census log has the full table): the water/fuel/silk state is a
custom-data stack record (slice 19's shape); the world fill is a server look-ray sample of
`level_fluid_state` (eye position + rotation, `entity_eye_position`/`entity_rotation`); fuel
burn times are `item_burn_time`; break speed/drops/enchantments/attribute clearing are slice
19's hooks; strip/shear/hurt/mine triggers are its Part methods; the carried tick is the
`inventory_tick` item Part; the feeder's buffer is `ITEM_ENERGY` at 655,360 FE, its trigger and
eat are `player_food` + `player_feed`, its canned extraction is `player_inventory_slots` +
`player_set_inventory_slot`. Blocked/deviation per part: the fuel GUI click
(`blocked(no inventory-click transfer hook)` — `container_click` is cancel-only,
`item_stacked_on_other` is contract=cancel; harness `steamfuel` instead), nested-container
extraction and its tin-can return-to-origin (expressible in principle through `ITEM_ITEMS`,
not ported — no container item exists in this package to prove it against; the main-inventory
path is ported), the Curios shoulders slot (not ported — no curios slot type registered here;
the main-inventory tick is), and the fuel crafting remainder (expressible through
`item_crafting_remainder`, not ported — remainder fuels lose the remainder). Upstream defect
fixed: the auto-fill never drains its water source (`tryFillWater` fills from a bucket without
taking the bucket's water, so one bucket is endless 18,000 mB charges); the port extracts the
1000 mB it fills from, so the bucket empties — proved in game.

## Slice 21 — the tesla calibrator and lethal coil (tag `1.16.5-1.21.1`, commit `f028c60c`)

Gate-first re-derivation of slice 16's two tesla verdicts against the current pin (`11cd443`,
`surface.json` greps + in-game probe in `teslacalibrator-0.1.20/census.log` and
`surface-gate.log`; jar sha256 `cd64b296…518e`). Both slice-16 verdicts were wrong at this pin —
the first read only the use-event field, the second only the registrar traits:

| Part | Upstream (tag `1.16.5-1.21.1`) | Gate at `11cd443` |
|---|---|---|
| calibrator item | `tesla_calibrator` (`EIItems.java:92`, stacksTo 1, generated model): sneak-use a transmitter selects its key onto the held stack (`selected_tesla_network` component: position + block, `TeslaCalibratorItem.java:69-78`), non-sneak use on a receiver links it (`:79-99`), sneak-use air clears (`:104-115`), placement with the calibrator in the offhand links too (`:36-57`) | **expressible** — `UseOnEvent.stack` is `&ItemStack`, but inventory-slot write-back persists stack state through use hooks in game (slices 19–20: `hand_place(...).stack(host)` + `set_held_stack`); the selection rides `custom_data ei_tesla_selected`. The receiver write is `block_entity(level,pos)` + `merge_data` (the `chestslot` route). One click reaches both `use_on` and `use_item` at this pin, so the clear is guarded to later ticks (upstream's consuming `onItemUseFirst`). Offhand placement link: shipped slice 30 (`0.1.29`) — `ItemPart::on_block_placed_by` on the receiver/hatch items writes the offhand selection onto the fresh BE (see the slice 30 gate below) |
| handheld + player receivers | `tesla_handheld_receiver` (`EIItems.java:93`): use on a transmitter selects onto the stack; a carrier becomes a mobile receiver charging inventory energy items, no voltage check (`TeslaHandheldReceiverItem.java:29-62`, `PlayerTeslaReceiver.java:24-47`) | selection expressible by the same slot-write route; player charging needs a transmitter-tick player scan + `ITEM_ENERGY` inserts (the `toolcharge` route) — expressible in principle, **deferred** (outside this slice's assertion) |
| interdimensional upgrade | `tesla_interdimensional_upgrade` (`EIItems.java:95`, stacksTo 1, EPIC) in a tower upgrade slot makes range/dimension checks pass (`TeslaTowerUpgradeComponent.java:22-45`) | **`blocked(no tower upgrade-slot surface)`** — the tower declares an energy buffer only, no container/upgrade slot; stands |
| lethal coil | `lethal_tesla_coil` (LV casing model, WITHER/DRAGON_IMMUNE, destroyTime 4, resistance 3,600,000; `EIMachines.java:417-428`): buffer `30 * 20 * eu` EU, every 20th affordable tick pays `eu / 8` EU (+ enchantment-module surcharge) and hurts every living entity in the ±2 box for `eu / 16` (superconductor `Integer.MAX_VALUE` by config) from the `tesla` damage type as a fake player (the placer); players only when its panel toggle is on and never the placer (`LethalTeslaCoilMachineBlockEntity.java:52-62,91-102`; `LethalTeslaCoilComponent.java:64-157,159-182`; `EIConfig.java:77-99`) | **expressible** — no damage registrar exists in any of the 33 registrar traits, but the content datapack file `data/extended_industrialization/damage_type/tesla.json` (message `extended_industrialization.tesla`, scaling never, exhaustion 0.1) registers into the pin's damage catalog: probed in game (`/damage … extended_industrialization:tesla` applied 1.0, cow 10.0 → 9.0, matching the `minecraft:generic` control — `e2e-0.1.20-default-probe2.log`). `EntityRef::hurt(host, type, amount, causing, direct)` is the hurt surface. Gated parts: the fake-player source (no fake-player surface; hurts carry no causing entity), the placer exclusion (no placed-by surface), the enchantment-module surcharge and the kill advancement trigger (no surfaces) |

Implemented: the calibrator item and linking (a receiver feeds only from the transmitter its
saved key names; link → voltage → range, upstream's check order), and the lethal coil at LV
(192,000 FE buffer, 40 FE a hit every 20 paid ticks, 2.0 damage, ±2 box, players toggle behind
the `lethalplayers` harness command, default off). Proved in game (slice 21 ladder in
`notes.md`): unlinked receivers inert under power (`no_link`, 0 FE), the calibrator flips the
parsed `info` link to `success` with slice 16's exact FE cycles (tower 16,000 → 0, receiver
0 → 15,360; coil fair shares), the lethal cow falls 10.0 → 8.0 → 6.0 at exactly 40 FE a hit
with unpowered and out-of-box controls untouched, and the player keeps 20.0 with the toggle
off and drops to 18.0 with it on.

## Slice 22 — the tesla handheld receiver and player receivers (tag `1.16.5-1.21.1`, commit `f028c60c`)

Gate-first re-derivation of slice 21's deferred handheld verdict, read against the tag source
plus the tesseract library it delegates to (`ChargeInventoryHelper.java`, `TransferHelper.java`
in `Swedz/tesseract-neoforge`, analysis only; full census in
`teslahandheld-0.1.21/census.log`):

| Part | Upstream (tag `1.16.5-1.21.1`) | Gate at `11cd443` |
|---|---|---|
| handheld selection | `tesla_handheld_receiver` (`EIItems.java:93`, stacksTo 1, no energy capability): **plain** use on a transmitter selects its key onto the held stack (`onItemUseFirst`, no sneak — `TeslaHandheldReceiverItem.java:29-62`); sneak-use air clears (`:64-73`) | **expressible** — slice 21's slot write-back route (`hand_place`/`set_held_stack`, `custom_data ei_tesla_selected`); the trigger differs from the calibrator's sneak-select. Same-click clear guarded by `ei_tesla_selected_at` |
| carrier = player receiver | the player tick scans armor+main+offhand+modslot stacks and registers one `PlayerTeslaReceiver` per distinct selected key (`TeslaNetworkReceiversPlayerMixin.java` tick TAIL; `PlayerTeslaReceiver.java:24-47`) | **expressible** — the transmitter tick scans fresh (slice-16 discipline): `host.players().server_players()` + `PlayerRef::inventory_slots` + entity position floor; linked when a carried handheld names the tick's network |
| voltage | **none**: `PlayerTeslaReceiver.getCableTier()` throws; it inherits `TeslaReceiver.checkReceiveFrom` (dimension, then per-axis range) with no tier term — the tier compare lives only in `TeslaReceiverComponent` for block receivers | **expressible by omission** — player targets bypass the tick's tier filter (`tesla_player_check`: link → range) |
| range/dimension | `TeslaNetwork.receive` cleans mobile receivers failing `checkReceiveFrom` at receive time (`cleanBucket`); `TeslaNetwork.update` admits mobile receivers on transmitter-loaded alone | **expressible** — same-level player scan (dimension by construction) + per-axis cube from the transmitter source, applied in the tick filter |
| carrier inventory charge | `ChargeInventoryHelper.charge(items, maxReceive)`: **sequential** fill in armor → main → offhand → modslot order, each stack up to what remains (`tesseract ChargeInventoryHelper.java:22-36`) — no fair split inside one carrier | **expressible** — `ItemPlace::PlayerSlot` (0..35 main, 100..103 armor, -106 offhand at the pin) + `ITEM_ENERGY` inserts in transactions (the `toolcharge` route); the pure rule is unit-tested (`tesla_player_charge`) |
| cross-receiver fair share | `TeslaNetwork.receive`: priority buckets (mobile = 0), then `TransferHelper.distributeLong` — shuffle, simulate each receiver's `receiveEnergy(max)`, sort ascending by simulated amount, each takes `remaining / remaining-targets` | **expressible** — the runtime tick unifies block and player targets in that order (room = buffer room / total inventory room); shuffle not ported (slice 16's recorded order) |
| modslot contents | carried energy items in EIModSlot (Curios shoulders) contents charge too (`PlayerTeslaReceiver.java:40`; the mixin scans them for handhelds) | **`blocked(no mod-slot contents surface in this package)`** — no Curios slot type is registered here (slice 20 feeder precedent); armor/main/offhand charge |

Implemented: the handheld item (selection Part, tooltip) and player receivers in the
transmitter tick (scan, clean-by-range, unified fair share, sequential inventory charge),
with the readout's fed count including carriers. Proved in game (slice 22 ladder in
`notes.md`): plain-use selection makes the tower readout feed the carrier; one copper-tower
cycle parsed exact (tower 16,000 → 0 paying the 640 drain, the carrier's flat drill
0 → 15,360 FE, the still-unlinked block receiver 0); a cleared selection and an out-of-range
carrier stay flat under power (drill 0, tower drain-only).

## Bending/alloy gate (tag `1.16.5-1.21.1`, commit `f028c60c`; no bump)

Jar-first census of the two remaining machine families (full logs in
`bendingalloy-0.1.22/`: `census-raw.log`, `census-rows.log`, `census-package.log`,
`census-verdicts.log`; jar sha256 `cd64b296…518e`, 2,254,555 B; upstream clone
deleted after the census). Registrations: recipe types `bending_machine` and
`alloy_smelter`, item inputs/outputs only (`EIMachines.java:121-122`); bending
machine tiers bronze/steel/electric and alloy smelter tiers steel/electric,
both `SteamMode.BOTH` (`EIMachines.java:230-252` — bending 1 input/1 output,
alloy smelter 2 inputs/1 output). Rows: bending is generated over MI's whole
material registry (plate -> curved plate, rod -> ring, 2 EU x
`200*timeFactor/2`) — 22 rows in the jar; alloy smelter is five hand-listed
alloys in nugget/ingot/block forms (4 EU x 200/1800) plus Create-conditional
brass — 15 rows. Gate: a row carries only if its concrete input items and its
output item are registered by this package (77 ids re-derived from
`data/horizon/{block,item}`: 53 blocks, 24 standalone items — no plate, rod,
curved plate, ring, ingot, dust, nugget or storage-block material item) or are
vanilla. Result: 0 of 37 rows carry. Every bending output is
`modern_industrialization:<material>_curved_plate`/`_ring` and every alloy
output `modern_industrialization:<alloy>_ingot` (brass `create:brass_ingot`),
all `blocked(<output item>)` with `c:`-tag inputs likewise unregistered. The
one EI-namespace output, silver bending to
`extended_industrialization:silver_curved_plate` (`EIMaterials.java:31-32,55,62-65`
puts the curved-plate part on EI for the silver material), is
`blocked(c:plates/silver)` — MI's silver plate — and that item is not
registered in this package either. The machine Be/block-entity surfaces are
expressible on the canning/composter precedents (steam tiers, LV 32,000 FE
buffer), but with no carryable row the five machine parts stand
`blocked(no carryable row over registered materials)`; minting EI stand-ins
for MI material parts was rejected as in deviation 32 (casing stand-ins exist
for shape building, deviation 27/31/33, not as a material registry). The
processing array's gate still answers `None` for both electric tiers
(deviation 34). No code, no version bump: 0.1.21 (453,504 B, sha256
`5d21bd14…cc49d31`) re-verified unchanged (219 tests, clippy, fmt,
generators `--check`).

## Slice 23 — the canning machine's generated families (tag `1.16.5-1.21.1`, commit `f028c60c`)

`CanningMachineRecipeType.java:34-151` (behind `EIConfig`'s
`runtimeGeneratedRecipes.canningMachine`, default true) generates two families
at 2 EU x 100 on top of the manager rows: canned food — every registry item
with food properties (nutrition > 0) outside `generated_recipes_blacklist/
canning_food` (`extended_industrialization:canned_food`,
`minecraft:ominous_bottle` in the jar's tag) gets `ceil(nutrition/2)` tin cans
+ 1 food -> that many canned food, plus its `usingConvertsTo` item or, failing
that, its crafting-remainder item; and buckets — every unique fluid source
outside the (in the jar, absent) `canning_buckets` blacklist gets a fill pair
(1000 mB + the bucket's crafting-remainder item, falling back to
`Items.BUCKET`, -> the fluid's bucket item) and its mirror. The machine is
`EIMachines.java:123` (item+fluid in/out) registered at `:254` as
`.steel().electric()`; this package registers the electric tier only.

Gate (evidence `canning-0.1.22/`, re-derived from the jar, this package's
77 registrations and the prepared 26.3 resources): 44 vanilla foods carry
(nutrition and `minecraft:use_remainder` read from items.json — the remainder
is a bowl for the four stews/soups and a glass bottle for the honey bottle),
EI's mulch carries (registered here, nutrition 2 at `EIItems.java:100`), and
the water/lava bucket pairs carry (fluid registry sources water+lava, bucket
items vanilla). Blocked: `crystallized_honey`'s canned row (food at
`EIItems.java:102`, item not registered here), the bucket pairs of the nine
EIFluids fluids (`EIFluids.java:37-55`, each `create()` registers a bucket
item upstream; none registered here, four fluids undeclared here) and of this
package's tank-only steam, each `blocked(<fluid>_bucket)`; other mods' foods
and fluids as a class (deviations 21/44 shape). The port carries the 49 rows
in the shared `RECIPES` table (`tools/gen_canning_recipes.py`) and proves the
apple row in game (2 tin cans + 1 apple -> 2 canned food, exactly 200 EU).

## Slice 24 — the steel canning machine (tag `1.16.5-1.21.1`, commit `f028c60c`)

Re-read for this slice (clone deleted after): `EIMachines.java:254-266` —
`hook.builder("canning_machine", …).steel().electric()`, `SteamMode.BOTH`,
`itemInputs(58, 27, 1, 2)`, `itemOutputs(102, 27, 1, 2)`, `fluidInput(38, 27, 16)`,
`fluidOutput(122, 27, 16)`, front+side overlays — and the jar's steel artefacts
(blockstate, steel-casing model, loot table, craft/assembler recipes naming MI
components this port does not carry as recipes). The tier numbers are the ones
slices 8/9 derived from MI: `MachineTier.STEEL` (steam, maxEu 4, baseEu 4) with a
locked steam input of 4 buckets ahead of the recipe fluid inputs
(`MachineTier.java`, `SingleBlockCraftingMachines.buildComponent` — see the slice
8/9 rows above), so the steel machine pays the shared recipe table's EU in mB of
steam from tank 0. Gate evidence: `steamtier-0.1.23/gate.log`.

## Slice 25 — the EI bucket items gate (tag `1.16.5-1.21.1`, commit `f028c60c`)

Re-read for this slice (clone deleted after): `EIFluids.java:44-56` — nine
MIFluidHolders, each `create(...)` registering the fluid, its liquid block and
its bucket item (`create()` includes `holder.block()` and
`holder.bucketItem()`, lines 73-74); honey (`:44-47`) additionally carries the
`c:buckets/honey` item tag, and blazing essence (`:56`) is created with
`isGas` true. The jar ships the nine `<fluid>_bucket` item models, textures
and lang keys (and `block.extended_industrialization.honey` for the liquid
block). MI's jar likewise ships `steam_bucket`, so this package's steam pair
in deviation 44 names a real upstream bucket. Gate: does the pin register a
bucket item for a fluid a package declares? Yes — `declare_world_fluid`
(`WorldFluid.bucket` true) synthesises the liquid block, the flowing form and
the `<fluid>_bucket` item; the pin's own `world_fluid_tests` prove it in game
and the campaign's theurgy port uses it for `sal_ammoniac_bucket`. Per fluid
the verdict is expressible for all nine EI fluids and steam; the gas fluids
(blazing essence, steam) have no gas form in `WorldFluid`, a recorded
deviation for when they are carried. Implemented as the minimal subset:
honey as a world fluid plus its generated canning bucket pair (1000 mB,
2 EU x 100), proved in game fill and empty with a distilled-water
wrong-fluid control inert (`buckets-0.1.24/gate.log`; deviation 44).

## Slice 26 — the remaining EI bucket fluids gate (`bucketfluids-0.1.25/gate.log`)

Re-read the jar this slice (2,254,555 B, sha256 `cd64b296…518e`): bucket item
model+texture and lang keys for all nine EI fluids, block lang keys for all
nine, no `steam_bucket` in the EI jar. Per-fluid verdicts against pin
`11cd443` (`declare_world_fluid` in `parts/fluids.rs:33-39`, `WorldFluid`
fields in `world/world_fluid.rs:6-27`): distilled water (`EIFluids.java:55`,
not gas), manure (:49), composted manure (:50), phosphoric acid (:51),
potassium chloride (:52), potassium hydroxide (:53) and npk fertilizer (:54)
are all expressible — the pin brings liquid block, flowing form and bucket
item per fluid. Explicit gas-caveat decision: blazing essence (`isGas` true,
:56) and MI steam are **excluded, `blocked(WorldFluid.gas)`** — `WorldFluid`
has tick_delay/drop_off/slope/source_conversion/bucket only, no gas form, so
including either would fake a gas as a flowing liquid. Implemented as the
minimal subset: distilled water as a world fluid plus its generated canning
bucket pair (1000 mB, 2 EU x 100), proved in game fill and empty with a
manure wrong-fluid control inert; manure/composted-manure and the four
acid/fertilizer pairs are expressible-deferred (deviation 44).

## Slice 29 — the tesla interdimensional upgrade gate (`teslaupgrade-0.1.28/gate.log`)

Gate-first re-derivation of deviation 39's `blocked(no tower upgrade-slot
surface)` against the jar and pin `11cd443` (fresh greps; jar sha256
`cd64b296…518e`; tag `1.16.5-1.21.1` source re-read). The verdict is
overturned — the slice-16/21 reading mistook this port's then-current tower
declaration (energy buffer only) for a pin limit.

| Part | Upstream (tag `1.16.5-1.21.1`) | Gate at `11cd443` |
|---|---|---|
| upgrade item | `tesla_interdimensional_upgrade` (`EIItems.java:95`, plain Item, stacksTo 1, rarity EPIC, generated model) | **expressible** — content item (stick template, max_stack_size 1, rarity epic, jar model + byte-identical 891 B texture), the tesla_calibrator/crystallized precedents |
| tower slot | `TeslaTowerUpgradeComponent` (`SimpleItemStackComponent "tesla_tower_upgrade_stack"`): one stack on the tower BE; GUI slot `TESLA_TOWER_UPGRADE` (UPGRADES group, limit 64, checker = upgrade only); `onUse` copies 1 from the hand and consumes it while the slot is empty | **expressible** — one-slot `ModContainer` on the tower controller (the farmers/array/beacon controller surface), `TowerPart` reads slot 0 in its tick; consumption by `BlockPart::use_item_on` + `BlockEntityRef::set_item_slot` in a transaction + hand-slot write (`hand_place`/`set_held_stack` route). Item-id admission filter: `blocked(no item-id resolution in can_place_item)` (no host in the event, deviation 40) — any stack may enter, only the upgrade counts |
| transmit rule | `TeslaTransmitterComponent.isInterdimensional` (component lookup; the coil has none); `TeslaReceiverComponent` checks voltage first, then `TeslaReceiver` returns SUCCESS at once when interdimensional, skipping dimension + range; mobiles inherit the same shortcut, no voltage | **expressible** — the flag through `tesla_check` / `tesla_player_check` / the tick; receiver find past range by `LevelRef::block_entities` in chunk-aligned 128-tile boxes (64-chunk limit) over ±512 blocks, loaded chunks, full height. Cross-dimension reception **deferred** (own-level scan; `Levels::list_levels` unprobed) |
| recipe | MI assembler row (superconductor windings, MI upgrade/processing unit, PVC fluid) | not carried, as every MI-component recipe here |

Implemented at `11cd443` (`0.1.28`): the item, the controller slot with
right-click consumption, and the interdimensional transmit rule with the
enumeration scan, proved in game (far receiver: `too_far` inert without the
upgrade, exact 7,680 FE fair share with it; `SELFTEST=teslaupgrade`
inverts). Deviation 39 updated; deviations 40-43 unchanged.

## Slice 30 — the tesla offhand placement link gate (`offhandlink-0.1.29/gate.log`)

Gate-first re-derivation of deviation 39's deferred offhand placement link
against the jar and pin `11cd443` (fresh greps; jar sha256
`cd64b296…518e`, 2,254,555 B; tag `1.16.5-1.21.1` source at commit
`f028c60c` re-read this slice, clone deleted after the gate log was
written).

| Part | Upstream (tag `1.16.5-1.21.1`) | Gate at `11cd443` |
|---|---|---|
| placement link | `TeslaCalibratorItem.java:36-57`: global `EntityPlaceEvent` handler (LOWEST) — entity is a player, offhand stack `has(SELECTED_TESLA_NETWORK)` (component presence only, no item-id check), placed block entity `instanceof TeslaReceiver` (`TeslaReceiverMachineBlockEntity` and `TeslaReceiverHatchBlockEntity`, both `TeslaReceiver.Delegate`) -> `setNetwork(key)` + sync + link-success message | **expressible** — `ItemPart::on_block_placed_by` (server, listen, item scope; SDK dispatch keys Parts by the placed stack's item id; event carries stack/placer/pos/state; hook doc: placed-by writes are not overwritten by stack-data application). One placed-by Part on the receiver item + each declared hatch item |
| offhand read | `player.getItemInHand(OFF_HAND)`; writers of the component: calibrator sneak-select (`TeslaCalibratorItem.java:74`), handheld plain use (`TeslaHandheldReceiverItem.java:43`) | **expressible** — `hand_place(player, Hand::Off).stack(host)` (slices 19-21 route); condition is `tesla_selected_of` presence, upstream-faithful (no item-id check) |
| link write | `receiver.setNetwork(key)`, `machine.setChanged()` + `sync()` | **expressible** — `block_entity(level,pos).merge_data` patch `tesla_link`, the calibrator use's exact route (slice 21) |
| hatch replace-swap | `TeslaReceiverHatchBlockEntity.tryReplaceHatch:248` reads the offhand selection when a hatch item replaces an existing hatch in main hand (:287-295) | carried in slice 31 (`0.1.30`) — see the slice-31 gate table below; deviation 39 |

Slice 31 gate (`hatchswap-0.1.30/gate.log`, jar-first from
`TeslaReceiverHatchBlockEntity.tryReplaceHatch:248-307`, tag
`1.16.5-1.21.1` at `f028c60c`): a held hatch item of a different tier swaps
the block in place; the new block entity loads the old saved data (MI
`EnergyComponent` EU clamped to the new capacity, `TeslaReceiverComponent`
saved key always restored), the old item drops at the clicked-face neighbour
in survival, and a main-hand click's offhand selection overwrites the key.
Every part expressible at `11cd443` over the declared tiers (`BlockPart::
use_item_on`, `block_state_id` + `set_block`, the `merge_data` carry write,
slice 21's offhand hand-slot read); swapping into the superconductor hatch
stays `blocked(ModEnergyBuffer capacity i32 overflow)`. Implemented at
`11cd443` (`0.1.30`): the `use_item_on_block` hook (ItemBeforeBlock phase) on hatch clicks and the
pure `tesla_hatch_swap` rule, proved in game (electrum overwrite to `link
success` at the exact carried buffer; empty-offhand unlinked swap `no_link`
inert under power; `SELFTEST=hatchswap` inverts).

Implemented at `11cd443` (`0.1.29`): the placed-by Part, the pure
`tesla_offhand_link` rule, proved in game (empty-offhand placement
`no_link` under power; offhand-calibrator placement `link success` on
its first readout and its exact FE share; `SELFTEST=teslaoffhand`
inverts). Deviation 39 updated; deviations 40-43 unchanged.
