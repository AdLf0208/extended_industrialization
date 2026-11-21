# Extended Industrialization → Horizon, slice 1 (the electric canning machine)

Ported from **Extended Industrialization 1.16.5** (`Swedz/Extended-Industrialization`, **MIT**),
the ATM10 1.21.1 jar `extended-industrialization-1.16.5-1.21.1.jar` (2,254,555 B, SHA-256
`cd64b296…518e`; the pack's row is `1.16.4-1.21.1` — same code, one version string and some
localisation apart), kept at `ports/_shared/licence-cache/` as the licence evidence. Upstream was
read as **source analysis only** (repository `92d3a31…`, shallow clone, deleted after
[`FINDINGS.md`](FINDINGS.md) was written); the port is a clean-room Rust rewrite and no Java class
was decompiled.

**LOCAL-ONLY** until the maintainer approves publishing (ARCHITECTURE.md §8). MIT is licence rank 0
(permissive); the approval is still required.

Status: **slice 1 implemented and verified in game** — one block,
`extended_industrialization:electric_canning_machine`: a 32,000 FE buffer, two item input slots,
two item output slots, two 16,000 mB tanks and Modern Industrialization's LV `CrafterComponent`
tick, over the jar's two **water** canning recipes. Everything else in the mod is a planned gap
(below).

## Class + tier, approach, licence, and the parent surface

- **Class `content`, tier `machines`** (`ports/ledger.csv`, from
  `horizon/docs/modpacks/atm10-mods.csv`: `extended_industrialization,1.16.4-1.21.1,content,machines`).
  Role **add-on** (its parent is `modern_industrialization`), priority P0.
- **Approach** (`horizon/docs/modpacks.md`): a `machines` feature is a block entity, its state in
  NBT, a container, a fluid tank, an energy capability, a recipe tick and a readout — which is
  exactly this slice. The GUI, the multiblock framework, the renderers and the tesla network are
  the tier's later halves and are deferred.
- **Licence: MIT → rank 0**, read from the jar's `META-INF/neoforge.mods.toml` (`license = "MIT"`),
  its `LICENSE` ("MIT License / Copyright (c) 2024 Swedz") and `audit_licences.py --mod
  extended_industrialization --fetch` → **AUDITED**. Copied into the package as `LICENSE`, with
  [`LICENSE-NOTICE.md`](LICENSE-NOTICE.md).
- **The parent surface this slice binds to (ruling 2026-11-21, "an add-on needs the parent's
  surface").** Upstream the machine *is* an MI machine: `MachineTier.LV`,
  `MachineInventoryComponent`, `EnergyComponent` and `CrafterComponent`. This slice binds to
  **behaviour numbers, not to parent ids**: it reimplements `CrafterComponent`'s tick and the LV
  tier in [`src/runtime.rs`](src/runtime.rs) and names **no** `modern_industrialization:` id in any
  carried file (checked: `grep -rn modern_industrialization assets/ data/` is empty; the manifest's
  description and two doc comments mention the tier by name, no id is referenced).
  So it runs and is proved with the parent **absent** — the e2e's game carries this package only.
  That is the campaign's sanctioned shape for an add-on of **our own** ports (ARCHITECTURE §3, "a
  port can only call the pin's hooks/helpers, never another port's Rust … add-ons of our own ports
  are fine: the code is re-implemented in the child crate using the parent port as the pattern",
  as `mekmm` was).
  What it does *not* get from the parent is the MI item set, and that is why the machine's own
  crafting recipe and every other EI machine recipe are gaps (below).
- Queue position: licence **rank 0**, mechanics, add-on behind a `ported-partial` parent, and the
  one EI machine family whose jar recipes are entirely vanilla.

## What the slice is

`extended_industrialization:electric_canning_machine`, one block:

- a **32,000 FE buffer** (`native_block_entity_energy`, API 142; the int `energy` in the saved
  compound) that any face may fill and nothing may drain — upstream's
  `EnergyComponent.buildInsertable`. `registerMachineTiers` passes **3200 EU** for an LV electric
  machine, and this mod's convention (shared with the campaign's `modern_industrialization` port)
  is **1 EU = 10 FE**, so 3,200 EU = 32,000 FE;
- **2 item input slots and 2 item output slots** (`ModContainer`; `itemInputs(…, 1, 2)` /
  `itemOutputs(…, 1, 2)`): hoppers insert into 0..1 and pull from 2..3;
- **two 16,000 mB tanks** (`native_block_entity_fluids`, API 54; the `fluids` list the engine's
  `read_tanks`/`write_tanks` use, `{Fluid, Amount}` per tank, an empty one as `minecraft:empty`):
  tank 0 is what a recipe fills itself from, tank 1 what it fills (`ioBucketCapacity` 16 buckets
  each, `MachineInventoryComponent`'s fluid inputs before its fluid outputs);
- **`CrafterComponent`'s tick** in the pure runtime: a run starts when the buffer holds at least
  1 EU and one recipe's item inputs are in the slots and its fluid inputs in tank 0, takes those
  inputs at the start, consumes `min(recipeMaxEu, recipeEnergy - usedEnergy)` EU a tick, and puts
  the item outputs in slots 2..3 and the fluid output in tank 1 when `usedEnergy == eu * duration`;
- the **LV tier's numbers**: base rate `max(8, eu)` EU/t, ceiling 32 EU/t, and the
  efficiency-tick overclock `base + efficiency * totalEu / 600` — 25 ticks for the 200-EU water
  recipes cold, 7 at the 72-tick maximum; one finished run adds a tick, a starved tick removes one,
  and a warm machine stays locked to its recipe until the ticks reach zero;
- **the jar's two water recipes** (the only canning recipes whose inputs exist in 26.3 without MI):
  filling a glass bottle from 350 mB of water into a water bottle, and emptying a water bottle
  back into 350 mB and a glass bottle;
- `/extended_industrialization info <x> <y> <z>` — the readout the e2e asserts — plus `energy` and
  `fluid`, the harness controls (precedent: `/modern_industrialization energy`,
  `/powah set`, `/industrialforegoing`).

## Behaviour (upstream → this port)

| | Upstream | This port |
|---|---|---|
| buffer | `EnergyComponent` over `casing::getEuCapacity`, 3,200 EU for LV | 32,000 FE at 1 EU = 10 FE, in the block's `Capabilities.Energy.BLOCK` store |
| insert | `insertEu(max)` = `min(max, capacity - stored)`, every face | `max_insert = capacity`, every `insert_face`; `max_extract = 0` |
| slots | `itemInputs 2`, `itemOutputs 2`, all faces, `canPlaceItem`/`canTakeItemThroughFace` | the same: `inputs 0..1`, `outputs 2..3`, every face reaches every slot |
| tanks | 16 buckets in, 16 buckets out | 16,000 mB each; `inputs [0]`, `outputs [1]` |
| start | `usedEnergy == 0`, `consumeEu(1, SIMULATE) == 1`, `canStartRecipe` (items **and** fluids), takes both at once | same, plus a start-time output-room check on items and the output tank |
| rate | `min(totalEu, min(max(baseEu, eu) + eff*total/600, maxEu))` | same, unit-tested (8 cold, 32 at 72 ticks) |
| progress | `usedEnergy` grows by the EU consumed | same; the info line prints it in thousandths |
| finish | item and fluid outputs put at the end, `usedEnergy = 0` | same; both put, both asserted in game |
| overclock | +1 on a finished run, -1 on a starved tick, clamped on a recipe change, forgotten at zero | same, unit-tested |
| warm lock | while `efficiency > 0`, only the active recipe is considered | same, unit-tested |
| potion input | `neoforge:components` ingredient: `minecraft:potion` + `potion_contents.potion = minecraft:water` | the item input carries `potion: Some("minecraft:water")`; a plain/awkward potion is refused (unit + in-game differential) |
| block | MI's `MachineBlock` properties (`destroyTime 4.0`, resistance 6.0, `requiresCorrectToolForDrops`, `mineable/pickaxe` + `needs_stone_tool`) | iron-block template: hardness 4.0, resistance 6.0, stone sounds, requires the right tool, both tags |
| model | `modern_industrialization:machine` loader: casing + front/side overlays composited, `active` variants | a plain model: the port's own LV casing with the jar's front and side overlays as thin outer quads, no `active` state |
| GUI | progress, energy and efficiency bars, slot panel, auto-extract, side configuration | none: the container and both tanks are the automation path and the command is the readout |
| loot | self-drop with its contents in components | self-drop; the buffer, tanks and slots are spilled by the engine, not carried on the item |

## Hooks declared (SDK, API 0.2)

| Hook (API) | Where | What it does |
|---|---|---|
| `block_entity` (15) | `Machine::block_entity` | The block gets a block entity (type `…:electric_canning_machine_block_entity`). |
| `block_entity_ticks` (15) | `Machine::block_entity_ticks` | It ticks on the server. |
| `block_entity_container` (16) | `Registrar::block_container` | Two input slots, two output slots. |
| `block_entity_fluids` (54) | `Registrar::block_fluids` | The two 16,000 mB tanks. |
| `block_entity_energy` (142) | `Registrar::block_energy` | The 32,000 FE buffer. |
| `block_entity_tick` (17) | `Machine::block_entity_tick` | One tick of the machine. |
| `register_commands` (8) | `register_commands` | `/extended_industrialization info\|energy\|fluid`. |
| `perform_command` (8) | `run_mod_command` | The command bodies. |

**8 hooks, all stamped at `0a875da`; no unstamped hook, no guessed API.** Every capability is a
real one: the e2e reaches the slots with vanilla's `/item replace block … container.N`, the tank
with a command that inserts **through `LEVEL.capability(…, FLUIDS, …)`**, and the buffer is what
`native_energy_insert`/`native_move_energy` fill.

## Commands (readout + harness controls)

```
/extended_industrialization info <x> <y> <z>
extended_industrialization:electric_canning_machine at 0,100,0: 30000/32000 FE (3000 EU), in: 650 mB of minecraft:water, out: empty, slots [0=empty, 1=empty, 2=minecraft:potion(minecraft:water) x1, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=249
/extended_industrialization energy <amount> <x> <y> <z>   (operator level 2)
Energy set to 32000 FE.
/extended_industrialization fluid <amount> <x> <y> <z>    (operator level 2, fills tank 0 with water through the fluid capability)
Inserted 1000 mB of minecraft:water into tank 0.
```

`t=` is the world game time, so a read can tell a fresh reply from a stale one. `energy` and `fluid`
are harness controls, not upstream gameplay (upstream has a GUI instead); the `fluid` control is
deliberately a **capability client**, so it fails if the block does not publish its tank.

## Content (`.hmod`)

`assets/` and `data/` carry the block, a creative tab, the blockstate, a port-authored block model,
the item model and 26.3 item definition, the lang keys, the 26.3 self-drop loot table (the
**singular typed** condition), the `mineable/pickaxe` and `needs_stone_tool` tags, and five
textures: the jar's four canning-machine overlays (MIT, byte-identical) and one port-authored LV
casing plate ([`tools/gen_casing.py`](tools/gen_casing.py), `--check` reproduces it). **No crafting
recipe is carried**: the machine's own recipe needs six MI components (`analog_circuit`,
`basic_machine_hull`, `fluid_pipes`, `tin_rotor`, `conveyor`, `pump`) that this campaign's MI port
does not register, so carrying it would drop it at load. The block is obtainable from its creative
tab.

## Parity coverage (ruling 2026-11-20)

| Family in the jar | Status |
|---|---|
| canning machine, **water** fill (`…/filling/minecraft/water_bottle`) | **tested** — e2e phase "the jar's filling recipe runs": 1 glass bottle + 350 mB → 1 `minecraft:potion(minecraft:water)`, bottle and 350 mB consumed, 200 EU spent |
| canning machine, **water** empty (`…/emptying/minecraft/water_bottle`) | **tested** — e2e phase "the emptying recipe runs": 1 water bottle → 1 glass bottle + 350 mB in tank 1, the bottle consumed |
| canning machine, **honey** fill/empty (2 data recipes) | `blocked(mod-fluid-tank)` — honey is a mod fluid and `native_fluid_insert` (`native_fluids.rs`) takes only `minecraft:water`/`minecraft:lava`, so the tank cannot be filled with it |
| canning machine, generated recipes (every food, every bucket) | **not carried** — they are runtime-generated by `CanningMachineRecipeType`, not files in the jar |
| the block itself | **tested** — placed, read back; the break drops one of its own item (loot); an unmodded game answers `Unknown block type` |
| the four slots | **tested** — `/item replace block … container.N` fills slot 0 and 1 and clears slot 2; the info line reads every slot back |
| the two tanks | **tested** — the fluid control inserts through the capability (1000 mB read back), and the two runs move 350 mB out of tank 0 and 350 mB into tank 1 |
| the buffer | **tested** — no FE runs nothing (control), 32,000 FE set, 200 EU spent per run (32,000 → 30,000 → 28,000 FE) |
| `/extended_industrialization info\|energy\|fluid` | **tested** — every reply is parsed, not merely present |
| bending machine, alloy smelter (data recipes) | **not ported** — their recipes need MI plates/ingots the campaign's MI port does not register |
| composter, brewery, honey extractor, solar boiler (data recipes) | `blocked(mod-fluid-tank)` — each needs a mod fluid (manure, composted manure, blazing essence, honey) |
| farmer / steam farmer, large electric furnace/macerator, processing array, electric beacon, large configurable chest, machine chainer, universal transformer, solar panels (LV/MV/HV) | **not ported** — multiblocks, generators and the tesla network are the tier's next families |
| tesla family (coil, lethal coil, tower, receiver, hatches, windings, particle generator) | **not ported** — needs the tesla network and a renderer |
| nano suit, electric tools, photovoltaic cells | **not ported** — item/armour components and a client renderer |
| 36 advancements, 10 loot modifiers, 4 damage types | **not carried** — they belong to the families above |
| worldgen | none in this mod |

### A review-time pin (not an upstream defect)

The first draft's `put_fluid` labelled an **empty** tank with the fluid it was asked to put in even
when zero millibuckets fit, so a stopped tank would have read `minecraft:water 0 mB`. The tank now
keeps no label unless something went in, and three unit tests pin it (`putting_nothing_into_an_empty_tank_leaves_it_empty`,
`a_full_tank_takes_nothing_more`, `a_tank_of_another_fluid_takes_none_of_this_one`).

## Upstream defects fixed

**The carried loot table was written for 1.21.1 and can never match at 26.3.** The jar's
`data/extended_industrialization/loot_table/blocks/electric_canning_machine.json` puts the
condition in the 1.21.1 **plural** array under the pool:
`"conditions": [{"condition": "minecraft:survives_explosion"}]`. 26.3 wants the **singular typed
condition** on the pool (`"condition": {"type": "minecraft:survives_explosion"}`); with the old
shape every block drops nothing and no error is logged (the campaign lost a run to this in
`factory_blocks`). The port ships the 26.3 shape, and the e2e proves it: breaking the machine with
a stone pickaxe answers
`"drops":{"extended_industrialization:electric_canning_machine":1}`, which the old shape would have
left empty. Worth an upstream report at the next pack bump.

## Deviations and gaps (slice 1)

1. **No crafting recipe** for the machine (see Content); the creative tab is the entry point.
2. **2 of the jar's 4 data recipes.** The honey pair is `blocked(mod-fluid-tank)`; see the coverage
   table.
3. **No data-driven machine recipe type.** The pin offers no machine-recipe registry (the recipe
   *kind* API is for the crafting table), so the two recipes are a `const` table in
   [`src/runtime.rs`](src/runtime.rs) with each row's jar path in a comment. Recorded as the issue
   shape "a data-driven machine recipe type". Carrying the recipe JSONs without a parser is not an
   option: an unregistered serializer is a hard load error.
4. **No menu/GUI.** The container has `menu: None`; automation (hoppers, `/item replace`) and the
   command are the interfaces. A GUless container is also what the pin measured as *working*
   (`right_click_block` + `Player::open_menu` is required for a mod menu, which is a later slice).
5. **No block entity write from another entity's tick.** The machine writes only its own payload, so
   the `level_tick_post` trap does not apply here; a future slice that pushes into neighbours must
   use it.
6. **The block has no `active` state**, so the idle model always shows, and there is no light,
   particle or hum. The jar's `overlay_*_active` textures ship but are unused.
7. **No orientation** (upstream's facing is block-entity model data); the port's model faces north.
8. **Breaking the machine loses its buffer and tanks**: the engine spills a mod container's slots
   (the e2e saw the potion drop beside the block), but a machine's FE and fluid are not carried on
   the item. Upstream carries its components; this is a later slice.
9. **Recipes are not re-read on `/reload`** — there is nothing to re-read while the table is a
   `const`.
10. **The rest of the mod**: every family in the coverage table above.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Verification

Pin **`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`**, mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**; SDK `ports/_shared/sdk/0a875da/` (fetched into the
port's `.horizon/sdk`, `build.commit` = the pin). Every build, test and game leg ran through
`ports/tools/build-slot.sh` (never a bare `cargo`/`horizon.py` build; `CARGO_INCREMENTAL=0`; no
`--target-dir`), and the game is the launcher's build of this package
(`native-0a875da-94e62dee31b3`, `native-mods.json` pin = the campaign pin).

### Ladder

| Step | Command | Result |
|---|---|---|
| runtime tests (RED) | `cargo test --offline` with the tests and a tick that does nothing | **10 failed; 11 passed** — `left: None, right: Some("…/filling/minecraft/water_bottle")`, `assertion failed: tick.active`, `left: 0, right: 2` (`sdk-test-red.log`) |
| runtime tests | `cargo test --offline` | **31 passed**, 0 failed (`runtime::` 24, `support::` 7) (`sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (`sdk-clippy.log`) |
| format | `cargo fmt --check` | exit 0 (`sdk-fmt.log`) |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **37,336 B**, SHA-256 `f5f04d87…949c`, `cmp` **identical**, 24 entries (`LICENSE`, `LICENSE-NOTICE.md`, `README.md` inside), no packed `Cargo.lock` (`sdk-build.log`, `sdk-build-second.log`, `package.log`) |
| check | `cargo horizon-mod check extended_industrialization.hmod` | exit 0, `native-mod, format native-1/0a875da…/e59da90…, for 26.3` (`sdk-check.log`) |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, exit 0 (`sdk-fits.log` — a tautology) |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, exit 0 (`sdk-fits-other.log`) |
| in-game | `tools/e2e.sh` on the launcher-built game | **PASS** + `EXIT:0` (`extended_industrialization-e2e/e2e-launcher.log`) |
| counterfactual | `SELFTEST=1 tools/e2e.sh` | `FAIL: SELFTEST: the filling recipe gave minecraft:potion(minecraft:water) x1, so the assertion is alive` + `EXIT:1` |
| control | the same script with `GAME=$CONTROL_GAME` (the same Nightly without the package) | `FAIL: expected extended_industrialization:electric_canning_machine at 0,100,0, got 'minecraft:air'` + `EXIT:1` |
| carried-data dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | `1 recipe/loot file(s), every one in the 26.3 dialect` (the jar's plural loot conditions repaired) |
| log audit | `python3 ports/tools/check-e2e-logs.py extended_industrialization-e2e --strict` | `logs=3 ok=3 missing-exit=0 bad-exit=0` |

Every log prints the package's sha256 and size it ran against (`sdk-test.log` also the three source
hashes). The game build's own `horizon-native-mods/extended_industrialization/` tree was compared
byte for byte with the port's `src/`, `assets/`, `data/`, `horizon-mod.toml` and `Cargo.toml`:
**identical**, so the game under test carries the delivered bytes' sources.

### The in-game check (quoted from `e2e-launcher.log`)

```
  fresh: … at 0,100,0: 0/32000 FE (0 EU), in: empty, out: empty, slots [0=empty, 1=empty, 2=empty, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/0, active none, t=127
  after 40 ticks without FE: … 0/32000 FE …, slots [0=minecraft:glass_bottle x1, …], progress 0/1000, active none, t=179
  fluid: Inserted 1000 mB of minecraft:water into tank 0.
  after the fill: … in: 1000 mB of minecraft:water, …
  energy: Energy set to 32000 FE.
  started: … 30800/32000 FE (3080 EU), in: 650 mB of minecraft:water, out: empty, slots [0=empty, …], progress 600/1000, 80 FE/t, efficiency 0/72, active extended_industrialization:canning_machine/filling/minecraft/water_bottle, t=218
  after the filling run: … 30000/32000 FE (3000 EU), in: 650 mB of minecraft:water, slots [0=empty, 1=empty, 2=minecraft:potion(minecraft:water) x1, 3=empty], progress 0/1000, t=267
  after the emptying run: … 28000/32000 FE (2800 EU), in: 650 mB of minecraft:water, out: 350 mB of minecraft:water, slots [2=minecraft:glass_bottle x1], t=323
  after 40 ticks with an awkward potion: … 28000/32000 FE …, slots [0=minecraft:potion(minecraft:awkward) x1, …], progress 0/1000, active none, t=380
  after the relaunch: … 28000/32000 FE …, in: 650 mB …, out: 350 mB …, slots [0=minecraft:potion(minecraft:awkward) x1, …]
  break: {"block":"minecraft:air","drops":{"extended_industrialization:electric_canning_machine":1,"minecraft:potion":1},…}
  setblock without the package: {"chat":["Unknown block type 'extended_industrialization:electric_canning_machine'",…]}
PASS: the canning machine's two water recipes ran with their ingredients consumed, a non-water potion started no run, and the buffer, both tanks and the slots survived a relaunch
EXIT:0
```

Differentials in the run: a machine with no FE takes nothing and runs nothing; an **awkward** potion
is neither a glass bottle nor a water bottle, so no recipe starts and no water appears; the
unmodded game refuses the id. `SELFTEST=1` flips the filling assertion and the leg fails at it, so
the scenario can fail.

## Next slice

The **bending machine** (`extended_industrialization:electric_bending_machine`) is the next family
of the same shape — one item in, one item out, the same LV crafter — and it is the cheapest way to
extend the table. Its gap line is coverage row "bending machine … **not ported** — their recipes
need MI plates/ingots the campaign's MI port does not register": the port first owes the MI-side
items the bending recipes bend (`c:plates/steel`, `modern_industrialization:steel_curved_plate`),
which belong to `modern_industrialization`, not here. Until those exist, the in-game assertion
cannot be made fail-capable, so the correct next move is the **`photovoltaic_cell` component + the
LV/MV/HV solar panels** (coverage row "solar panels … not ported"): a generator with no item
recipes of their own, provable with `setblock` + `time set day` + the info command, and it reuses
this slice's buffer and tick. The ctl assertion: place `extended_industrialization:lv_solar_panel`
at `0,100,0`, `ctl chat "/extended_industrialization info 0 100 0"` twice twenty ticks apart, and
assert the FE reading **rises** in daylight and **does not rise** under a block placed at
`0,101,0` (the differential), with the same readout's `t=` proving the two reads are distinct.
