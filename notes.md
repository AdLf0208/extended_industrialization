# Extended Industrialization → Horizon, slices 1–31 plus the bending/alloy gate (the canning machine, the solar panels, the solar boilers, distilled water, honey canning, the electric honey extractor, the steel honey extractor, the composter, the brewery, the waste collectors, the farmers, the large furnace family, the processing array, the electric beacon, the machine chainer, the tesla family, the large configurable chest, the universal transformer, the nano suit and electric tools, the steam chainsaw and robot auto feeder, the tesla calibrator and lethal coil, the tesla handheld and player receivers, the bending machine and alloy smelter gate, the canning machine's generated families, the steel canning machine, the honey bucket pair, the distilled water bucket pair, the manure and acid bucket pairs, the crystallized honey item, the tesla interdimensional upgrade, the tesla offhand placement link, the cross-dimension tesla gate, the tesla hatch replace-swap, the mojangtables gate, the lethal coil placer exclusion, the processing array's generated brewery batch, the quantum attributes)

Ported from **Extended Industrialization 1.16.5** (`Swedz/Extended-Industrialization`, **MIT**),
the ATM10 1.21.1 jar `extended-industrialization-1.16.5-1.21.1.jar` (2,254,555 B, SHA-256
`cd64b296…518e`; the pack's row is `1.16.4-1.21.1` — same code, one version string and some
localisation apart), kept at `ports/_shared/licence-cache/` as the licence evidence. Upstream was
read as **source analysis only** (slice 1: repository `92d3a31…`; slices 2–3: tag `1.16.5-1.21.1`,
commit `f028c60c`; slice 3 also read the library's
`tesseract-neoforge/.../compat/mi/component/SteamProductionComponent.java` at its master, because
the boiler delegates its steam arithmetic to it; all shallow clones, deleted after
[`FINDINGS.md`](FINDINGS.md) and this file were written); the port is a clean-room Rust rewrite and
no Java class was decompiled. Files read for slice 3: `SolarBoilerMachineBlockEntity.java`,
`machines/component/solar/boiler/SolarBoilerCalcificationComponent.java`,
`machines/component/solar/SolarSunlightComponent.java`, `EIMachines.java:301-306`,
`EIFluids.java`/`EIItems.java` for the fluid and item names, the jar's two blockstates/models/loot
tables/recipes, and `SteamProductionComponent.java` (the water-to-steam ratio, the fractional
buffer and the "no room still returns the water" branch).

**LOCAL-ONLY** until the maintainer approves publishing (ARCHITECTURE.md §8). MIT is licence rank 0
(permissive); the approval is still required.

Status: **slices 1–31 implemented and verified in game**.

- **Slice 14 — the electric beacon** (`0.1.13`, pin `11cd443`): one pyramid multiblock
  controller (`extended_industrialization:electric_beacon`, the jar's
  `EIMachines.java:216-225` — a multiblock, not the single-block machine the slice
  brief's pointer described) over the jar's four registered shapes (34 / 83 / 164 / 285
  members: beacon-base metal layers with a pipe-casing centre column over a steel
  casing base), reusing slice 11's casing blocks. Matched fresh in the runtime rule
  (the farmers' discipline); the input slot's potion is consumed (the emptied bottle
  comes back out), its effects run for half the shortest effect's duration at
  **256 EU a tick per effect**, and every 80 paid ticks each effect is applied to the
  players in range (30 / 50 / 70 / 90 by layers) for `(9 + 2·layers)·20` ticks. The
  vanilla potion table (46 potions) is regenerated from the pin's own potion registry
  by `tools/gen_beacon_potions.py`. Proved in game (see the slice 14 ladder): the small
  shape forms (parsed `formed yes`), the applying fill's 32,000 FE spends to 0 with
  `minecraft:speed` applied to the player in range (read back through `ctl effects`), and the
  mis-shaped, beam-blocked, unpowered and out-of-range controls spend or apply nothing
  as upstream's tick defines. `SELFTEST=beacon` inverts the applied effect (`EXIT:1`);
  the processing-array, farmer, large-furnace, waste, composter, brewery, extractor,
  honey and distilled legs stay green in the same run.

- **Slice 15 — the machine chainer** (`0.1.14`, pin `11cd443`): one straight-line link
  machine (`extended_industrialization:machine_chainer`, the jar's
  `EIMachines.java:372` — not the single-machine cycle the slice brief's pointer assumed:
  upstream the chainer has no inventory, tanks or buffer of its own, only handlers that
  aggregate the machines in its line) plus the filler
  `extended_industrialization:machine_chainer_relay` (`EIBlocks.java:49`). The chain is
  scanned fresh every tick in the runtime rule: up to 64 positions along the block's
  `facing`, relays passing with no handler, this package's machines joining, the first
  other block ending the chain, and a neighbouring chainer facing along/against the line
  (or chained back to the origin) failing everything. The tick forwards FE from the
  declared transit store into each linked electric machine's buffer through the energy
  capability, capped per tick at 3 × the LV cable transfer (**768 EU = 7,680 FE**). The
  combined item/fluid handlers are `blocked(no proxy container/tank handler
  registration)` — the pin declares only a block's own BE container/tanks (see deviation
  38). Proved in game (see the slice 15 ladder): with a stone in the line the chainer
  holds its 2,000 FE and the target takes nothing; relay linked but store empty, still
  nothing moves; with exactly one canning cycle's 2,000 FE in the store, the chained
  canning machine fills its bottle (350 mB consumed) with both stores parsed spent to 0.
  `SELFTEST=chainer` inverts the filled-bottle assertion (`EXIT:1`); the beacon,
  processing-array, farmer, large-furnace, waste, composter, brewery, extractor, honey
  and distilled legs stay green in the same run.

- **Slice 16 — the tesla family** (`0.1.15`, pin `11cd443`): the tesla coil and
  tower transmitters, the single-block receiver and the LV/MV/HV/EV receiver
  hatches, five winding blocks and the polished silver casing. The tower is
  the jar's 212-block, 17-layer multiblock in five winding tiers (copper built
  in game; all five generated and unit-tested), matched fresh in the runtime
  rule; its energy surface sits on the controller (deviation 39). A
  transmitter pays its passive drain first (coil LV 20 FE/t, copper tower
  640 FE/t) and only a full payment transmits its limit (2,560 / 15,360 FE/t)
  fairly over the same-tier receivers in its range cube, measured from the
  tower's top-load source. Linking was that range-and-voltage rule alone
  in slice 16; slice 21 writes the calibrator's link for real (the
  slot-write route slices 19–20 proved) and registers the lethal coil's
  damage type from content data — see slice 21 below and deviation 39.
  The superconductor hatch remains
  `blocked(ModEnergyBuffer capacity i32 overflow)`. Proved in game (see the slice 16
  ladder): the copper tower forms (parsed `formed yes`, shape 0), one cycle
  spends its 16,000 FE fill to 0 (640 drain + 15,360 sent) with the receiver
  reading back exactly 15,360 FE through `info` and drained through the
  capability, while the mis-shaped, unpowered, wrong-voltage (MV hatch) and
  out-of-range far-receiver controls take nothing; the coil repeats the leg
  at 20 + 2,560 FE. `SELFTEST=tesla` inverts the tower cycle (`EXIT:1`); the
  beacon, chainer, processing-array, farmer, large-furnace, waste, composter,
  brewery, extractor, honey and distilled legs stay green in the same run.

- **Slice 17 — the large configurable chest** (`0.1.16`, pin `11cd443`): one
  54-slot storage block (`extended_industrialization:large_configurable_chest`, the
  jar's `EIMachines.java:394-397` — not the per-face routed chest the slice brief's
  pointer assumed: upstream is one pool of 54 `standardIOSlot(true)` stacks, open
  both ways on every face, with per-slot pipe toggles and adjusted capacities and a
  single output face for auto-extract). The per-slot insert toggle is enforced
  through `can_place_item`, the tick pushes the pipe-extractable stacks into the
  configured output neighbour, and the configuration rides in the saved compound
  behind the `chestslot`/`chestout` harness commands. Blocked: per-face modes
  (`blocked(no per-face container admission hook)`), the capability extract gate
  (`blocked(no can-take/extract admission hook)`) and lock-by-item
  (`blocked(no item-id resolution in can_place_item)` — deviation 40). Proved in
  game (see the slice 17 ladder): five cobblestone pushed through the west face
  land in slot 0, nothing moves while auto-extract is off, a closed slot refuses
  the capability insert (the stack lands in slot 1) and an all-closed chest stores
  nothing, then with output east and extract on the tick empties slot 0 into the
  east neighbour's slot 0 and the stack leaves again through the item capability.
  `SELFTEST=chest` inverts the moved assertion (`EXIT:1`); the tesla, chainer,
  beacon, processing-array, farmer, large-furnace, waste, composter, brewery,
  extractor, honey and distilled legs stay green in the same run.

- **Slice 19 — the nano suit and electric tools** (`0.1.18`, pin `11cd443`): five
  electric tools (`electric_chainsaw`, `electric_mining_drill`, `nano_saber`,
  `nano_quantum_saber`, `ultimate_laser_drill` — `EIItems.java:72-76`) and nine
  nano suit pieces (`nano_{helmet,chestplate,gravichestplate,leggings,boots}` +
  four quantum — `EIItems.java:77-85`), each with its jar `ITEM_ENERGY` buffer
  (tools 98,304,000 FE, ultimate 786,432,000 FE; suit 12,288,000 FE, the
  gravichestplate's 167,772,160 FE, quantum 0) at 2048 EU a use. A charged tool
  mines at speed-setting x10 (flat tools dig at 0 and drop nothing), pays
  20,480 FE a block (61,440 FE once for an area mine), a hit and a strip the
  same; a flat suit piece grants no protection at all, a charged one its 6
  armor/toughness 3 (quantum defence map empty upstream, so 0) and its ability
  (night vision proven worn in game). Blocked/deviation: the travelling saber
  sweep entity, the inventory-click 3x3/speed toggles (harness `toolset`), the
  creative-flight attribute (abilities driven in the tick instead), and MI's
  quantum attributes (deviation 42). Proved in game (see the slice 19 ladder):
  the drill charged through the capability mines diamond ore for exactly
  20,480 FE spent with the diamond out, the flat drill's break drops nothing,
  the chainsaw strips for the same cost, one landed hit spends the same, and
  the worn charged helmet grants `minecraft:night_vision` while draining 40
  FE a tick (flat it grants nothing and reads protection none). `SELFTEST=nanosuit`
  inverts the drill assertion (`EXIT:1`); every earlier leg including the
  transformer stays green in the same run.

- **Slice 20 — the steam chainsaw and robot auto feeder** (`0.1.19`, pin `11cd443`): the
  jar's remaining item family, both pointers corrected by the artefact (see the census). The
  steam chainsaw (`extended_industrialization:steam_chainsaw`, `EIItems.java:71`) holds an
  18,000 mB **water** charge and fuel items inside the stack — no steam tank: aimed at water
  it fills, lit by one burnable fuel item it burns 5 water and 5 burn ticks a tick, strips
  logs while lit (attack +7, diamond-rate digs, silk toggle on sneak-use) and tops itself up
  from a water bucket in the inventory, draining the bucket the jar leaves full (the recorded
  upstream-defect fix). The robot auto feeder (`…:robot_auto_feeder`, `EIItems.java:89`) is a
  655,360 FE gadget: every 20 ticks a carrier at food level 18 or below holding a charge and a
  canned food (`…:canned_food`, nutrition 2) is fed one for exactly 256 EU, the tin can
  (`…:tin_can`) coming back. Blocked/deviation: the fuel GUI click
  (`blocked(no inventory-click transfer hook)` — harness `steamfuel` instead), nested-container
  extraction and the Curios shoulders slot, and the fuel crafting remainder (deviation 43).
  Proved in game (see the slice 20 ladder): the dry saw strips nothing and fills from no stone,
  the water aim fills it to a parsed 18,000 mB, two coal inserted light on the first strip
  (exactly one consumed; the second strip while burning consumes none) with water and burn
  falling together 5 a tick, a drained saw auto-fills from its bucket and empties it, and the
  feeder takes a hunger-10 player to 12 for exactly 2,560 FE (one canned food eaten, tin can
  back) while its no-food, full and flat controls stay inert. `SELFTEST=steamfeeder` inverts
  the one-coal assertion (`EXIT:1`); every earlier leg including the nano suit stays green.

- **Slice 21 — the tesla calibrator and lethal coil** (`0.1.20`, pin `11cd443`): the
  gate re-derivation overturned both slice-16 tesla verdicts at this pin (fresh
  `surface.json` greps in `teslacalibrator-0.1.20/surface-gate.log`). The calibrator
  (`extended_industrialization:tesla_calibrator`, `EIItems.java:92`) selects a
  transmitter's network key onto its stack by sneak-use (the key rides
  `custom_data ei_tesla_selected`, written through the inventory slot — the route
  slices 19-20 proved, where slice 16 read only the read-only use-event field),
  links a receiver by plain use (the key saved on the receiver's block entity),
  and clears on sneak-use air (guarded to later ticks, since one click reaches
  both `use_on` and `use_item` here). A receiver now feeds only from the
  transmitter its saved key names (link, then voltage, then range); the
  handheld/player receivers are expressible by the same routes and deferred,
  the offhand placement link deferred, and the interdimensional upgrade stands
  `blocked(no tower upgrade-slot surface)`. The lethal coil
  (`…:lethal_tesla_coil`, LV) hurts for 2.0 from the package's own `tesla`
  damage type — registered from the content datapack file, probed in game
  (cow 10.0 to 9.0 through `/damage`, matching the generic control) — every
  20 paid ticks for 40 FE in the ±2 box, players behind the default-off
  toggle (`lethalplayers` harness command). Proved in game (see the slice 21
  ladder): unlinked receivers stay inert under power (`no_link`, 0 FE), the
  calibrator flips the parsed `info` link to `success` with slice 16's exact
  FE cycles, and the lethal cow falls 10.0 to 8.0 to 6.0 at exactly 40 FE a hit
  with unpowered and out-of-box controls untouched and the player 20.0 to
  18.0 only with the toggle on. `SELFTEST=tesla` and `SELFTEST=lethal` invert
  their legs (`EXIT:1`); every earlier leg stays green in the same run.

- **Slice 22 — the tesla handheld and player receivers** (`0.1.21`, pin
  `11cd443`): the handheld receiver
  (`extended_industrialization:tesla_handheld_receiver`, `EIItems.java:93`)
  selects a transmitter's network key onto its stack by plain use (upstream's
  `onItemUseFirst`, no sneak — the slot-write route slice 21 proved) and its
  carrier becomes a mobile player receiver of that network: no voltage check
  (upstream `PlayerTeslaReceiver.getCableTier` throws), link then per-axis
  range, charged in the transmitter tick's unified fair share and filled
  sequentially through its inventory's energy items in armor-main-offhand
  order (`ChargeInventoryHelper` upstream). The modslot (Curios) contents
  part is `blocked(no mod-slot contents surface in this package)` — deviation
  39 updated. Proved in game (see the slice 22 ladder): plain-use selection
  flips the tower readout to feed the carrier; one copper cycle parsed exact
  (tower 16,000 to 0 paying the 640 drain, the carrier's flat drill 0 to
  15,360 FE, the unlinked block receiver 0), a cleared selection and an
  out-of-range carrier stayed flat under power. `SELFTEST=teslahandheld`
  inverts the carrier cycle (`EXIT:1`); every earlier leg including the
  calibrator and lethal coil stays green in the same run.

- **Bending/alloy gate (no bump, pin `11cd443`)**: the slice-22 next-slice candidate was
  gated first against this package's registered materials (77 ids re-derived from
  `data/horizon/{block,item}`; evidence `bendingalloy-0.1.22/`). All 37 jar rows are
  `blocked(<item>)` — MI curved-plate/ring/ingot outputs (brass: Create) over MI tag
  inputs, and silver's EI curved plate blocked on `c:plates/silver` — so no TDD, no
  machine blocks and no version bump: the 0.1.21 package (453,504 B, sha256
  `5d21bd14…cc49d31`) is unchanged and re-verified (219 unit tests, clippy, fmt and the
  five generators green in one forwarded slot; deviation 34 carries the per-row
  verdicts). This is an evidence-only slice, not a version.

- **Slice 23 — the canning machine's generated families** (`0.1.22`, pin `11cd443`):
  the runtime-generated rows upstream builds in `CanningMachineRecipeType`,
  gated first against this package's and vanilla 26.3's registrations
  (evidence `canning-0.1.22/`: 49 rows carry — 44 vanilla canned-food rows and
  the mulch row, tin cans x `ceil(nutrition/2)` + 1 food -> that many canned
  food plus the food's bowl/glass-bottle remainder, all 2 EU x 100, and the
  water/lava bucket fill+empty pairs at 1000 mB — regenerated by
  `tools/gen_canning_recipes.py` from the prepared 26.3 items/fluids).
  Blocked: every EI fluid's bucket pair
  (`blocked(extended_industrialization:<fluid>_bucket)` — no bucket item for
  them is registered here), the crystallized-honey row
  (`blocked(extended_industrialization:crystallized_honey)`), and the steel
  canning tier upstream registers beside the electric one. Proved in game:
  2 tin cans + 1 apple -> 2 canned food for exactly 2,000 FE spent with both
  inputs consumed, the glass-bottle wrong-container control inert.
  `SELFTEST=canned` inverts the canned assertion (`EXIT:1`); every earlier
  leg stays green in the same run.

- **Slice 24 — the steel canning machine** (`0.1.23`, pin `11cd443`): the steam
  tier upstream registers beside the electric one (`EIMachines.java:254-266`,
  `.steel().electric()`, `SteamMode.BOTH`), gated first against the jar and the
  pin (`steamtier-0.1.23/gate.log`: every part expressible, no
  `blocked(<symbol>)`). MI's `MachineTier.STEEL` on the composter/brewery
  steam-tier shape: a locked 4,000 mB steam slot ahead of the 16-bucket recipe
  tanks, no FE buffer, the shared `RECIPES` table (slice 23's generated rows
  included) at the tier's fixed 4 EU/t paid in mB of steam. Proved in game:
  the steam-less control runs nothing (parsed steam unchanged at 0, the glass
  bottle and its 350 mB of water untouched), and with exactly 200 mB of steam
  filled the run spends all 200 mB for one water bottle in the output slot
  (parsed steam 200 -> 0, bottle and water consumed). `SELFTEST=steelcanning`
  inverts the water-bottle assertion (`EXIT:1`); the canned-food and every
  earlier leg stay green in the same run. The same slice fixes the tesla
  handheld/calibrator same-click clear race (the guard now covers the tick
  after the select; measured red leg in the ladder).

- **Slice 25 — the EI honey bucket pair** (`0.1.24`, pin `11cd443`): honey is
  registered as a **world fluid** (`declare_world_fluid`, the pin surface the
  gate found — `buckets-0.1.24/gate.log`, jar-first from `EIFluids.java:44-47`):
  the pin brings `extended_industrialization:honey` as a liquid block with its
  flowing form and the `extended_industrialization:honey_bucket` item, so the
  generated honey bucket fill+empty pair (1,000 mB, 2 EU x 100, regenerated by
  `tools/gen_canning_recipes.py` — 51 generated rows) joins the shared canning
  table the electric machine, the steel tier and the processing array run.
  The gate verdict for every other deviation-44 fluid is **expressible by the
  same surface, deferred** (minimal subset); steam and blazing essence carry
  the additional note that the pin's `WorldFluid` has no gas form. Proved in
  game: the distilled-water wrong-fluid control is inert (parsed bucket,
  1,000 mB and 2,000 FE unchanged), 1 empty bucket + 1,000 mB of honey fills
  to the honey bucket (parsed 1,000 -> 0 mB and 2,000 -> 0 FE spent exact),
  and the honey bucket empties back to the bucket and 1,000 mB in tank 1.
  `SELFTEST=bucket` inverts the filled-bucket assertion (`EXIT:1`); the
  steel-tier, canned-food and every earlier leg stay green in the same run.

- **Slice 26 — the EI distilled water bucket pair** (`0.1.25`, pin `11cd443`):
  distilled water is registered as a **world fluid** (`declare_world_fluid`,
  gated first per fluid — `bucketfluids-0.1.25/gate.log`, jar-first from
  `EIFluids.java:55`): the pin brings `extended_industrialization:distilled_water`
  as a liquid block with its flowing form and the
  `extended_industrialization:distilled_water_bucket` item, so the generated
  distilled-water bucket fill+empty pair (1,000 mB, 2 EU x 100, regenerated by
  `tools/gen_canning_recipes.py` — 53 generated rows) joins the shared canning
  table the electric machine, the steel tier and the processing array run.
  The gate's gas-caveat decision, recorded explicitly: `blazing_essence` and
  `steam` are **excluded** — `blocked(WorldFluid.gas)` — because `WorldFluid`
  has no gas form and either would flow as a liquid; their tanks are unchanged.
  Every other remaining fluid (manure, composted manure and the four
  acid/fertilizer fluids) is expressible by the same surface and deferred as
  the minimal subset. Proved in game: the manure wrong-fluid control is inert
  (parsed bucket, 1,000 mB and 2,000 FE unchanged), 1 empty bucket + 1,000 mB
  of distilled water fills to the distilled water bucket (parsed 1,000 -> 0 mB
  and 2,000 -> 0 FE spent exact), and the distilled bucket empties back to the
  bucket and 1,000 mB in tank 1; the honey leg's wrong-fluid control moved
  from distilled water to manure (distilled water now has its pair).
  `SELFTEST=bucketfluids` inverts the filled-bucket assertion (`EXIT:1`); the
  honey, steel-tier, canned-food and every earlier leg stay green in the same
  run.

- **Slice 27 — the EI manure and acid bucket pairs** (`0.1.26`, pin `11cd443`):
  manure and composted manure switch to **world fluids** and
  `phosphoric_acid`, `potassium_chloride`, `potassium_hydroxide` and
  `npk_fertilizer` are declared as world fluids (`declare_world_fluid`, gated
  first per fluid — `manureacids-0.1.26/gate.log`, jar-first from
  `EIFluids.java:49-54`): the pin brings each one's liquid block with its
  flowing form and `<fluid>_bucket` item, so the six generated fill+empty
  pairs (1,000 mB, 2 EU x 100, regenerated by `tools/gen_canning_recipes.py`
  — 65 generated rows) join the shared canning table the electric machine,
  the steel tier and the processing array run. `blazing_essence` and `steam`
  stay excluded `blocked(WorldFluid.gas)` (no gas form in `WorldFluid`);
  blazing essence becomes the honey and distilled legs' wrong-fluid control
  fluid (manure carries its pair now). Proved in game: the 999 mB manure
  insufficient-amount control is inert (parsed bucket, 999 mB and 2,000 FE
  unchanged), 1 empty bucket + 1,000 mB of manure fills to the manure bucket
  (parsed 1,000 -> 0 mB and 2,000 -> 0 FE spent exact), and the manure bucket
  empties back to the bucket and 1,000 mB in tank 1.
  `SELFTEST=manureacids` inverts the filled-bucket assertion (`EXIT:1`); the
  distilled, honey, steel-tier, canned-food and every earlier leg stay green
  in the same run. Deviation 44's manure/composted/acid rows are closed.

- **Slice 28 — the crystallized honey food item** (`0.1.27`, pin `11cd443`):
  `extended_industrialization:crystallized_honey` is registered as a content
  item (`EIItems.java:102` — plain item, food nutrition 3, saturation modifier
  0.3, fast, no remainder; gated first in `crystallizedhoney-0.1.27/gate.log`):
  an apple-template item carrying `minecraft:food` (nutrition 3, saturation
  1.8) and the fast `minecraft:consumable`, with the jar's generated model and
  texture (byte-identical, the MIT mulch/canned precedent), lang and creative
  tab entry. Its generated canned-food row (2 tin cans + 1 crystallized honey
  -> 2 canned food, 2 EU x 100, no remainder; 66 generated rows) joins the
  shared canning table the electric machine, the steel tier and the processing
  array run, closing deviation 44's crystallized row. The MI production routes
  (blast furnace 250 mB honey -> 3, macerator 1 -> 3 sugar) are not carried
  (minimal subset; no MI blast/macerator recipe surface in this package).
  Proved in game: the glass-bottle wrong-container control is inert (parsed
  slots, 2,000 FE unchanged), 2 tin cans + the honey taken at the run start
  fill to 2 canned food (both inputs consumed parsed, exactly 2,000 FE spent).
  `SELFTEST=crystallizedhoney` inverts the produced assertion (`EXIT:1`); the
  manure, distilled, honey, steel-tier, canned-food and every earlier leg stay
  green in the same run. `blazing_essence` and `steam` stay
  `blocked(WorldFluid.gas)`.

- **Slice 29 — the tesla interdimensional upgrade** (`0.1.28`, pin `11cd443`):
  the gate re-derivation overturned deviation 39's
  `blocked(no tower upgrade-slot surface)` (fresh jar + pin greps in
  `teslaupgrade-0.1.28/gate.log`): the tower controller declares the upgrade
  slot as a one-slot container (the farmers/array/beacon controller surface),
  the held upgrade is consumed into it by right-click
  (`TeslaTowerUpgradeComponent.onUse`: copy one from the hand, the slot must
  be empty), and while the slot holds the upgrade the tower's network is
  interdimensional — a linked receiver still passes voltage first, then
  skips the range test entirely (`TeslaReceiver.checkReceiveFrom`'s
  shortcut). An interdimensional tower finds receivers by enumerating loaded
  block entities in ±512-block tiles instead of the ±range cube. The
  `tesla_interdimensional_upgrade` item (EIItems.java:95, stacksTo 1, EPIC,
  jar model/texture) is registered as content. Deviation 39 updated: the
  slot-admission item filter and cross-dimension reception stay deferred.
  Proved in game: the linked far receiver (37 blocks past the copper range)
  reads `too_far` and stays at 0 FE through a powered cycle without the
  upgrade (near receiver takes the whole 15,360 FE), the right-click consumes
  the upgrade from the hand into the slot (parsed inventory 1 -> 0, tower
  readout `upgrade …tesla_interdimensional_upgrade x1`, `receivers 2`), and
  one powered cycle then splits exactly (tower 16,000 -> 0 paying the 640
  drain, far and near receivers 0 -> 7,680 FE each parsed).
  `SELFTEST=teslaupgrade` inverts the far-receiver assertion (`EXIT:1`); the
  crystallized, manure, distilled, honey, steel-tier, canned-food and every
  earlier leg stay green in the same run.

- **Slice 30 — the tesla offhand placement link** (`0.1.29`, pin `11cd443`):
  deviation 39's deferred part, gated first (`offhandlink-0.1.29/gate.log`):
  upstream's link is the global `EntityPlaceEvent` handler in
  `TeslaCalibratorItem.java:36-57` — a player places a receiver-family block
  while the offhand stack carries a selected network (component presence,
  no offhand item-id check; the calibrator and the handheld receiver both
  write that component), and the placed receiver takes the key at once.
  At this pin the notice is `ItemPart::on_block_placed_by` (server, keyed
  by the placed stack's item), so one new placed-by Part rides the receiver
  item and each declared hatch item, reads the placer's offhand stack
  through slice 21's slot route, applies the pure `tesla_offhand_link`
  rule, and writes `tesla_link` onto the fresh block entity — the exact
  `merge_data` route the calibrator's use writes (the hook doc records
  that placed-by writes are not overwritten by stack-data application).
  Proved in game: a receiver hand-placed with an empty offhand reads
  `no_link` on its first readout and stays `no_link` at 0 FE under tower
  power, while one hand-placed with the selected calibrator swapped into
  the offhand reads `link success` on its first readout, counts in the
  tower's fed set (parsed `receivers 3`), and takes its exact 5,120 FE
  third of one powered cycle (the upgrade still in the tower slot).
  `SELFTEST=teslaoffhand` inverts (`EXIT:1`); the upgrade, crystallized,
  manure, distilled, honey, steel-tier, canned-food and every earlier leg
  stay green in the same run. Deviation 39 updated: the offhand placement
  link is carried; the hatch replace-swap offhand read, the slot-admission
  filter and cross-dimension reception stay deferred. Deviations 40-43
  unchanged.

- **Cross-dimension tesla gate (no bump, pin `11cd443`)**: deviation 39's
  remaining part gated first (`crossdim-0.1.29/gate.log`), jar-first from
  `TeslaReceiver.java:28-53` (the interdimensional shortcut returns SUCCESS
  before the dimension test) and `TeslaReceiverComponent` (voltage first,
  then the shortcut). Fresh pin greps narrow slice 29's own-level-scan
  deviation: `Levels::list_levels` exists, `LevelRef::block_entities` and
  the block/BE reads work on parked levels, so the scan CAN cross levels —
  but both FE-write surfaces are in-place-only:
  `blocked(LevelRef::capability)` (the energy capability answers None for a
  level not in place) and `blocked(BlockEntityRef::merge_data)` (every BE
  storage write returns Stale for a parked level). So no TDD, no code
  change and no version bump: the 0.1.29 package (474,465 B, sha256
  `40647a68…ce701d`) is unchanged and re-verified (236 unit tests, clippy,
  fmt, generators, build x2, check/fits and the in-game legs). Deviation 39
  carries the per-part verdicts. This is an evidence-only slice, not a
  version.

- **Slice 31 — the tesla hatch replace-swap** (`0.1.30`, pin `11cd443`):
  deviation 39's remaining expressible part, gated first
  (`hatchswap-0.1.30/gate.log`, jar-first from
  `TeslaReceiverHatchBlockEntity.tryReplaceHatch:248-307`): holding another
  tier's hatch item against a hatch swaps the block in place by hand; the
  new block entity loads the old saved data (buffer EU clamped to the new
  capacity, saved network key carried), the old hatch item drops at the
  clicked-face neighbour in survival, and only a main-hand click whose
  offhand stack carries a selection overwrites the key. One new block Part
  `use_item_on_block` hook at the ItemBeforeBlock phase rides each hatch
  click; the pure rule
  `tesla_hatch_swap` carries the clamping/overwrite maths (unit test
  `a_hatch_swap_carries_buffer_and_link_and_takes_the_offhand_key`).
  Swapping into the superconductor tier stays
  `blocked(ModEnergyBuffer capacity i32 overflow)` (its block entity is not
  declared). Proved in game: an LV hatch linked to the copper tower and
  charged to 12,345 FE, swapped by hand to MV with the electrum-selected
  calibrator in the offhand, reads `link success` to the electrum tower on
  the MV tier at exactly 12,345/768,000 FE (the offhand key overwrote the
  carried copper key — carry-only would read `mismatching_voltage`); an
  unlinked LV hatch swapped with a selection-free offhand reads `no_link`
  at its exact carried 6,789 FE and stays inert through one powered
  electrum cycle (2,560 drain + 61,440 FE sent to the swapped hatch,
  parsed exact). `SELFTEST=hatchswap` inverts (`EXIT:1`); the offhandlink,
  teslaupgrade, crystallized, manure, distilled, honey, steel-tier,
  canned-food and every earlier leg stay green in the same run. Deviation
  39 updated: the hatch replace-swap is carried; deviations 40-43
  unchanged. Cross-dimension reception was not retried (its parked-write
  blocks stand).

- **Slice 32 — the mojangtables gate** (`0.1.31`, pin `11cd443`): PR #1930 item 4
  (the reviewer's 2026-12-13 18:41 re-block, authoritative): the five embedded
  vanilla 26.3 tables leave the shipped `src/runtime.rs` and their families resolve
  from the player's game data at run time instead (gate
  `mojangtables-0.1.31/gate.log`). Canning's generated rows derive per input from
  the food component, the fluid's bucket item and the filled bucket's confirmed
  stem; the composter's from each item's resolved composting chance; the brewery's
  from the `minecraft:brewing` recipes in force (raw json snapshots, matched in mod
  memory); the furnace's from the typed `minecraft:smelting` recipes in force
  (tag-ingredient rows now run too). The beacon's potion table has no runtime read
  at this pin, so that family is gated: a potion in its slot is refused whole —
  not consumed, not spent on, nothing applied — and the readout records
  `blocked no potion-effects read` (deviation 45). The five generator scripts are
  deleted with the tables. Proved in game (see the slice 32 ladder): each migrated
  family reads runtime data exact (the sampled canned-food, bucket, compost,
  brewery and smelting runs parse identical to the table-driven values, with their
  wrong-input controls inert), the gated beacon refuses exactly as recorded, and
  `SELFTEST=beacon` (plus `canned`/`composter`/`brewery`/`large_furnace`) inverts
  (`EXIT:1`); the hatch-swap, offhand-link, tesla-upgrade, crystallized, manure,
  distilled, honey, steel-canning and canned legs stay green in the same run.

- **Slice 33 — the lethal coil placer exclusion** (`0.1.32`, pin `11cd443`):
  deviation 39's placer part, gated first (`lethalplacer-0.1.32/gate.log`):
  upstream records the placing player's UUID on the machine block entity
  (MI `PlacedByComponent`'s saved `placer` string) and the lethal component
  hurts players only with its toggle on and never that placer
  (`LethalTeslaCoilComponent.canDamageEntity`). At this pin the placed-by
  notice slice 30 proved (`ItemPart::on_block_placed_by`, `PlayerRef::uuid`)
  writes that string onto the fresh coil block entity, the tick reads it back,
  and the hurt loop resolves each player entity to its UUID through
  `server_players()` and applies the pure `lethal_can_hurt` rule; the readout
  gains a parsed `placer recorded|none` field. Proved in game (see the slice 33
  ladder): the hand-placed placer keeps parsed 20.0 health over three paid
  hits (120 FE: cow 10.0 -> 8.0 -> 6.0 -> 4.0 at exactly 40 FE a hit) with the
  toggle on, the out-of-box cow stays 10.0 and the unpowered coil freezes, and
  the same player under a setblock-placed coil (placer none) drops 20.0 ->
  18.0 as a non-placer. `SELFTEST=lethal` inverts the placer leg (`EXIT:1`);
  the mojangtables and tesla legs stay green in the same run. Deviation 39
  updated: the placer exclusion is carried; the fake-player source (the pin's
  `fake_player` surface exists; deferred by this slice's scope), the
  enchantment-module surcharge (`blocked(no enchantment-module state on the
  lethal coil in this package)`) and the kill advancement (deferred) stay.

- **Slice 34 — the smalllists runtime reads** (`0.1.33`, pin `11cd443`): PR
  #1930 item 4's remainder (NikitaMGrimm comment 7694826483): the three smaller
  embedded vanilla-derived lists leave the shipped `src/` entirely, gated first
  per list (`smalllists-0.1.33/gate.log`). The farmer's dirt disc membership is
  the jar's own `farmer_dirt` data tag, shipped as a tag file and read at run
  time through `block_in_tag` (`farmer_shape_matches`/`farmer_can_plant` take
  the glue's answer); the tools' strip result resolves from the
  `minecraft:logs`/`minecraft:bamboo_blocks` tags plus the stripped twin's
  registry existence, and the flatten result from `minecraft:turns_into_dirt_path`
  plus `dirt_path`'s registry existence (plain dirt excluded, as vanilla's
  shovel does). No behaviour is gated or deferred. Proved in game (see the
  slice 34 ladder): one disc tile swapped dirt -> sand still forms, to stone
  breaks the shape, back to dirt forms again (parsed `formed` each time); the
  chainsaw strip legs parse the same stripped block at the same 20,480 FE; the
  charged drill flattens `grass_block` to `dirt_path` for exactly 20,480 FE
  with plain dirt inert beside it. `SELFTEST=smalllists` inverts the flatten
  leg (`EXIT:1`); the mojangtables, lethal-placer and tesla legs stay green in
  the same run. The 0.1.31/0.1.32 registry records on PR #1930 still name the
  unfixed lists and are dropped by the orchestrator after this bump.

- **Slice 35 — the processing array's generated brewery batch** (`0.1.34`, pin
  `7ec3f5b`): the port is re-cut at the new pin first (manifest flipped by
  `repin-port.sh --apply`; runtime 240 green at `7ec3f5b` with no
  signature-break adaptations; recut package 480,922 B, sha256
  `2ee3e7a5…55c1bd`, check/fits at the full pin, and the recut e2e PASS on
  recut bytes — mojangtables, lethal-placer, tesla and smalllists legs green
  in that run). Gate first (`arraybatch-0.1.34/gate.log`): upstream batch
  semantics cited per part (`ProcessingArrayBlockEntity.java:92-108` recipe
  type and multiplier from the placed stack, `EIConfig.java:158-161`
  processingArrayEU 1.0, `BreweryMachineRecipeType.java:68-80` the generated
  row), and the pin surfaces per part (the array's slot-4 member invocation,
  slice 32's `recipes_of_type("minecraft:brewing")` candidates, the array's LV
  FE buffer) — every part expressible, no `blocked(<symbol>)`. Deviation 46's
  brewery half is carried: `ArrayRecipeRef::Brewery` carries the
  runtime-resolved candidate by name through the multiplied stages, the placed
  count caps the batch, and the run persists under `genRecipe` and re-derives
  by id each tick; the generated canning/composter halves stay deferred
  (deviation 46 as amended). Proved in game (see the slice 35 ladder): the
  empty-slot control with brewery inputs and 4,000 FE present is parsed inert
  (FE, essence and inputs intact), and one placed electric brewery brews 4
  awkward potions in slot 2 for exactly 4,000 FE (parsed 4000 → 0, batch 1,
  `active generated:brewing|minecraft:brewing/potion_water_nether_wart`) with
  every input consumed. `SELFTEST=arraybatch` inverts (`EXIT:1`); the
  mojangtables, lethal-placer, tesla and smalllists legs stay green in the
  same run.

- **Slice 36 — the lethal coil's fake-player damage source** (`0.1.35`, pin
  `7ec3f5b`): deviation 39's fake-player remainder. Gate first
  (`fakeplayer-0.1.35/gate.log`): upstream `EIDamageTypes.teslaFakePlayer`
  builds the fake player `Tesla` from the placer UUID (empty hand unless an
  enchantment module is present) and the tesla source's direct and causing
  entity are both that fake player; at the pin, `fake_player` construction,
  `hurt` with direct/causing entities and the readout parse are all
  expressible — no `blocked(<symbol>)` for the source. With a placer
  recorded the hurt loop hands the fake player as direct and causing entity
  (`lethal_fake_player`, readout `fake Tesla <placer uuid>`) and removes it
  after; with no placer recorded the hurt still carries no source entity.
  Proved in game (see the slice 36 ladder): the hand-placed coil's kill
  credits `Tesla <placer uuid>` parsed exact against the saved `placer`
  string at exactly 40 FE a hit with the placer kept at 20.0, and
  `SELFTEST=fakeplayer` inverts (`EXIT:1`). The enchantment-module surcharge
  stays `blocked(no enchantment-module state on the lethal coil in this
  package)` and the kill advancement trigger stays deferred (deviation 39).
  Finished by adoption: the predecessor slice died after the default PASS;
  this finish re-verified its logs, ran the missing `SELFTEST=fakeplayer`
  leg on the final bytes and confirmed the package sha256 unchanged.

- **Slice 37 — the lethal coil's kill advancement trigger** (`0.1.36`, pin
  `7ec3f5b`): deviation 39's last lethal-coil remainder bar the
  enchantment-module surcharge. Gate first (`killadvancement-0.1.36/gate.log`):
  upstream fires `KILLED_BY_LETHAL_TESLA_COIL` on the real placer when the
  hurt kills (`LethalTeslaCoilComponent.java:133-142`); at the pin,
  `player_trigger_criterion` fires a mod trigger on a live player and hands
  the criterion's entity conditions to the mod's test, so the award is
  expressible with the killed type captured at fire time. On a lethal kill
  with a placer recorded and online the hurt loop now fires
  `extended_industrialization:killed_by_lethal_tesla_coil` on the real
  placer; the test evaluates the entity predicate (`lethal_kill_criterion_matches`)
  and the verdict persists on the coil as readout `killcrit
  passed|mismatch|none`. The kill-wither advancement ships parentless with
  a stone background (its upstream parents are MI/EI trees not carried;
  a parentless shown root without a background is rejected by the pin's
  advancement parser). Proved in game (see the slice 37 ladder): a cow
  kill fires on the placer and mismatches (wither predicate refuses),
  a wither kill passes and the game completes the advancement, a
  placerless setblock kill credits nobody (killcrit none);
  `SELFTEST=killadvancement` inverts (`EXIT:1`). Resumed after the
  2026-12-14 pause from `killadvancement-0.1.36/STOPPED.md` (gate adopted,
  red tests adopted and run red forwarded, then implemented).

- **Slice 38 — the lethal coil's enchantment module and EU surcharge**
  (`0.1.37`, pin `7ec3f5b`): deviation 39's surcharge remainder. Gate first
  (`enchantmodule-0.1.37/gate.log`): upstream the coil registers an
  EnchantmentModuleComponent in the `enchantment_modules/lethal_tesla_coil`
  tag slot, pays `getEnergyCost(tier) + getAdditionalEuCost(tier)`, and
  hands the fake a diamond sword carrying the module's enchantments;
  today the package registered neither the item nor any slot. The looting
  module item now registers (upstream model/texture carried verbatim, MIT),
  the coil declares a one-slot module container, hand use fits a tagged
  module into the empty slot (tower-upgrade precedent) and mirrors its id
  onto the BE for the tick, and the LV datamap fallback surcharges each
  hit by 320 FE (360 total). A refused criterion fire at the kill tick now
  pends on the BE and retries on later ticks, bounded (found in game:
  the fire can be refused when the placer turn is displaced).
  Applying the enchantments to the fake's sword stays deferred (outside
  the proven assertion set; the fake keeps upstream's no-module empty
  hand). Proved in game (see the slice 38 ladder): fitted hits spend
  exactly 360 FE with the kill still credited to fake Tesla and killcrit
  mismatch, placer kept at parsed 20.0; the module-less control pays the
  plain 40 FE. `SELFTEST=enchantmodule` inverts (`EXIT:1`).

- **Slice 39 — the fake's enchanted held sword: audit close,
  `blocked(fake_player online-UUID refusal)`** (no version bump): gate
  first (`fakesword-0.1.38/gate.log`) verified the stack-enchantment
  write route (the `minecraft:enchantments` component patch, other ports
  cited) and `player_set_inventory_slot` on a fake guest, then in-game
  probes proved the fake is never created in the proof case: at this pin
  `fake_player` returns None when the UUID belongs to the acting player
  or any online guest (`native_server.rs:490-506`), and the placer is
  online by construction. There is therefore no fake to hold the sword
  while the placer can be read back at 20.0 — upstream NeoForge admits
  the same-UUID fake, the pin does not. The slice-36 credit readout is
  unaffected (it names the placer UUID from the coil's saved record), and
  the kill criterion fires on the real placer independently. All slice-39
  product code reverted; package bytes are the published 0.1.37 ones
  (hosted proof in the slice 39 audit section). Revisit only when the pin
  admits a same-UUID connectionless fake (or a held-item write on a real
  player's behalf surface exists); the assertion then is the brief's:
  fitted sword readback looting1+fortune1 with drops census vs the
  module-less plain-drop control.

- **Slice 40 — the chest's slot lock** (`0.1.38`, pin `7ec3f5b`):
  deviation 40's lock-by-item part. Gate first
  (`chestmodes-0.1.38/gate.log`, per part): per-face modes and the
  capability extract gate re-verified blocked at this pin (the
  `can_place_item` event still carries no face; no take-side hook exists);
  lock-by-item expressible because the incoming stack's item id resolves
  host-free through `mod_api::__private::item_key_id` — slice 17's
  no-host reason no longer holds at `7ec3f5b`. A slot now saves its locked
  item id (`chestLock{index}`), the `chestlock` harness command sets or
  clears it, `can_place_item` refuses any other item (an unresolved
  incoming id refuses too), and the info line reads locks back. Proved
  in game hosted (see the slice 40 ladder): locked slot admits its
  cobblestone, refuses stone to the next slot, and admits stone again
  once cleared; `SELFTEST=chestlock` inverts the refusal. The player
  lock (interaction refusal) stays gated — no verified menu-open
  readback surface in this package.

- **Slice 41 — the transformer's redstone gate** (`0.1.39`, pin
  `7ec3f5b`): deviation 41's redstone part. Gate first per part
  (`transformer-0.1.39/gate.log`): casing slots blocked (MI tier hulls
  are not registrable in this namespace; the port's own multiblock
  casings are not CableTier items), dynamic capacity/face-split/FROM
  admission re-verified blocked (static `ModEnergyBuffer`, no energy
  admission hook). The redstone gate lands tick-side: saved mode
  none|low|high (`transformerrs` harness command, readout `redstone
  <mode>`) gates the auto-output against the live neighbor signal —
  upstream's module polarity (`requiresLow != hasSignal`, no module
  always allows) with the command as the module surface. The held-item
  exchange was built and probed in game (capability insert and
  inventory-slot routes): drain direction persists, charge direction
  does not (slot write Ok with the applied stack carrying the energy,
  held tool reads 0 after) — reverted whole rather than ship FE
  destruction, recorded `blocked(held-stack energy insert does not
  persist in use_item_on)`. Proved hosted (see the slice 41 ladder):
  high gate holds 6400 FE with no signal, a redstone block opens it
  onto the east face only; `SELFTEST=transformerrs` inverts the hold.

- **Slice 42 — the quantum attributes** (`0.1.40`, pin `7ec3f5b`):
  deviation 42's quantum parts. Gate first per part
  (`nano10-0.1.40/gate.log`): MI's attribute ids are its namespace and the
  registrar refuses foreign declarations, so this package declares its own
  `quantum_armor` and `infinite_damage` attributes (supplied to
  `minecraft:player`), quantum pieces grant +1 quantum armor each and the
  quantum saber grants only the infinite-damage modifier (upstream's
  builder shape). The readers land in `living_incoming_damage`: a
  quantum-saber weapon sets the amount to `Integer.MAX_VALUE` (MI.java),
  worn quantum pieces roll pieces/4 and cancel the hit under it
  (MIArmorEffects; the worn count is cached in the player tick, the damage
  hook being handed the level only), and the instant sweep's quantum power
  is the same maximum (ElectricToolItem:890). The travelling sweep entity
  is expressible at this pin (`declare_general_entity` plus the new
  `LevelRef::spawn_entity` general spawn) and deferred to the next slice;
  the inventory-click and Alt-wheel toggles have pin surfaces
  (`item_stacked_on_other`, `mouse_scrolling` + payloads) but no headless
  proof route; the creative-flight attribute stays blocked (no such
  attribute in 26.3's registry; flight behaviour rides abilities, landed).
  Proved hosted (see the slice 42 ladder): the suitless fall drops parsed
  20.0 -> 11.0 while the full quantum set cancels the same fall at parsed
  20.0; the charged nano saber leaves the 100 hp golem at exactly 85.0
  where the quantum saber one-shots it by hit and by sweep;
  `SELFTEST=quantum` inverts the fall-cancel assert.

- **Slice 44 — the nano toggles** (`0.1.42`, pin `7ec3f5b`): deviation 42's
  click/wheel remainder. Gate first (`toggles-0.1.42/gate.log`): the 0.1.41
  Next slice and the nano10 2a/2b verdicts quoted, upstream
  `ElectricToolItem.java:469-481`, `NanoSuitArmorItem.java:181-194`,
  `EIClient.java:78-95` and `ModifyElectricToolSpeedPacket.java:19-41`
  re-derived, licence/dispatch gates 0/0, merge state checked (PR #2447
  open, main 0.1.40). Part 2a (inventory secondary-click) re-gated
  expressible only through an offscreen click-slot drive; two hosted
  offscreen runs (49729274858, 49731602094) failed before the toggles leg
  at the pre-existing transformer redstone-gate leg, so the offscreen
  launch is not a usable route for this harness on final bytes and all of
  2a's product code (hook glue, pure toggle rules, click legs) was
  reverted whole: `blocked(no headless inventory-click proof route)`
  (headless click-slot answers no-renderer). Part 2b landed: the
  `mouse_scrolling` hook (Alt held, adjustable-speed main-hand tool,
  bounds) sends the `speedstep up|down` chat command the wheel sends
  (buildinggadgets2 form) and the server command steps the speed with the
  1..10 clamp (`wheel_speed_step_clamps_to_the_jars_bounds`); the wheel
  EVENT drive headless stays `blocked(no gameplay-scroll ctl route)` (the
  in-leg scroll-at probe answers `{"error":"no window yet"}` and stays
  inert, rftoolsutility form), so the toggle is proved through the very
  command the wheel sends. Proved hosted (run 49734147168, head
  491fc709): the scroll-at probe stayed inert parsed while the
  wheel-path speedstep stepped 5 -> 4 -> 5 clamped at 10 beside the inert
  toolset control; the generic inverted `SELFTEST=1` leg failed early at
  the LV panel (`EXIT:1`) and the named `SELFTEST=toggles` flip was not
  reached hosted. 256 unit tests.

- **Top-up gate audit (no bump, pin `7ec3f5b`, 2026-12-16)**: the notes-tail Next slice
  re-gated against the unchanged pin and harness (`topup-0.1.42/gate.log`). Part 2a
  (inventory secondary-click): `item_stacked_on_other` is present, but the only click drive
  is `ctl open-inventory` + `click-slot`, which needs the screen renderer
  (actuallyadditions `tools/e2e.sh:13`, akashictome notes:131) while this harness launches
  `--headless` (`tools/e2e.sh:525`/`:562`) and has no phase selection; the `--offscreen`
  alternative still fails the pre-existing transformer leg on final bytes (runs
  49729274858/49731602094) -> `blocked(no headless inventory-click proof route)` stands.
  Part 2b (Alt-wheel EVENT drive): `mouse_scrolling` is present, but the only wheel route is
  `ctl scroll-at` (GUI pixels, `horizon-ctl-commands.md:99`) and the in-leg probe stays inert
  (`tools/e2e.sh:5839-5845`, rftoolsutility form) -> `blocked(no gameplay-scroll ctl route)`
  stands. The rows behind them re-checked and still pin-blocked: sweep row movement
  (`teleport_to` places no general row), deviations 40 (no face on `can_place_item`, no
  capability take hook), 41, 43, 45 (no item potion-effects read) and cross-dimension tesla
  parked writes. No product change: 0.1.42 stays, package 507,207 B sha `4dfa9d0e…`; the
  standing hosted run 49734147168 (head `491fc709`) is the unchanged-bytes proof.

- **Top-up re-gate 2 (no bump, pin `7ec3f5b`, 2026-12-17)**: the notes-tail Next slice re-gated a
  day after the first audit against the unchanged pin and harness (`topup-0.1.42/gate.log`,
  "Top-up re-gate 2026-12-17"). Part 2a (inventory secondary-click): `item_stacked_on_other` is
  present, but the only click drive is `ctl open-inventory` + `click-slot`, which needs the
  renderer (`agent/mod.rs:1049` "no renderer yet") while this harness launches `--headless`
  (`tools/e2e.sh:525`/`:563`) with no `--offscreen` option and no phase selection; the offscreen
  alternative still fails the pre-existing transformer leg on final bytes (runs
  49729274858/49731602094) -> `blocked(no headless inventory-click proof route)` stands.
  Part 2b (Alt-wheel EVENT drive): `mouse_scrolling` is present, but the only wheel route is
  `ctl scroll-at` (GUI pixels, `horizon-ctl-commands.md:99`), the in-leg probe stays inert
  (`tools/e2e.sh:5839-5845`) -> `blocked(no gameplay-scroll ctl route)` stands. The rows behind:
  the creative-flight attribute is absent from 26.3's attribute registry (only
  `minecraft:flying_speed`), sweep row movement stays
  `blocked(EntityRef::teleport_to does not place general rows)`
  (`place_teleport_in_level`: `Target::General(_) => {}`), and deviations 40 (no face on
  `can_place_item`, no capability take hook), 41 (static `ModEnergyBuffer`, no energy admission
  hook), 43 (no nested-container, mod-slot contents or fuel-remainder surface) and 45 (no
  potion-effects read) plus cross-dimension tesla (parked-level writes in-place only) all stand
  pin-blocked. No product change: 0.1.42 stays, package 507,207 B sha `4dfa9d0e…`; the standing
  hosted run 49734147168 (head `491fc709`) is the unchanged-bytes proof.

  Visual: headless (audit-close slice, no in-game run: the harness launches --headless and exports no frame), no frames, no visual claim
  CI: backend=github (standing run 49734147168 on test/github-actions-extended_industrialization is the unchanged-bytes proof; no new dispatch in this audit-close slice); single backend: no other backend tried

- **Slice 45 — the robot auto feeder's nested container extraction** (`0.1.43`, pin `7ec3f5b`):
  deviation 43's nested part, finished by adoption: the predecessor session was interrupted by
  the 2026-12-18 harness cancellation with the work unrecorded (manifest bumped, notes untouched,
  its queued run never picked up), so this slice re-derived, completed, hosted-verified and
  recorded it. Gate first (`topup-0.1.43/gate.log`): licence/dispatch gates 0/0, registry main
  head 0.1.42 and no open PR (0.1.43 unused), upstream semantics from `FINDINGS.md:608`
  (`RobotAutoFeederItem.inventoryTick` extracts from the inventory, then Curios mod slots, then
  nested `ItemHandler.ITEM` containers; the tin can returns to the origin handler, else the
  inventory, else a drop), and the pin surfaces re-derived: `ITEM_ITEMS` answers for a stack's
  `item_container` slots (only for items a mod declares) or its `bundle_contents`
  (`item_place.rs:348`), `ResourceHandler` has size/resource/insert/extract (`resource.rs:489-535`),
  `ItemPlace::PlayerSlot` + `capability` reach them, and `HostTransaction::transaction` journals
  the moves. Landed: the pure `feeder_first_source` (any loose stack first, then the first nested
  row in read order; unit test
  `feeder_source_order_is_inventory_then_nested`), the glue `feeder_nested_rows` over every
  inventory stack's `ITEM_ITEMS` handler, and the nested branch (extract one in a transaction,
  feed, then the tin can into the origin handler, else the inventory). Blocked: Curios mod-slot
  contents (`blocked(no mod-slot contents surface in this package)`) and vanilla container items
  such as a shulker box (`blocked(no ITEM_ITEMS handler for vanilla items)` — the pin's
  `native_hooks/item_container.rs` says "vanilla's items have none"; only bundles are provable
  here). Proved in game hosted (run 50277909592): a bundle holding 2 canned food feeds the
  hunger-10 player to 12 for exactly 2,560 FE with the bundle parsing `[tin_can, canned_food x1]`
  and no loose canned food or tin can in the inventory. `SELFTEST=nestedfeeder` flips the bundle
  fed assertion (the hosted inverted leg is the generic `SELFTEST=1`, failing at the LV panel
  `EXIT:1` as before). Ladder: fmt 0, clippy 0, 257 unit tests, package built twice
  byte-identical (509,045 B, sha256
  `677e932dae776071d72da46a36bb17afbdd4fda04bcf24fc92445dda5cb203f7`), check/fits 0, e2e `PASS`
  `EXIT:0`. Red leg kept: the first full attempt on these bytes (run 50274370723) failed at the
  pre-existing loot-table leg (the canning-machine break recorded no drops) and the identical
  bytes passed on the retry 50277909592 with the same package sha256 — recorded as a harness
  flake, no product change between them.
  Visual: headless (the harness launches --headless only and exports no frame; --offscreen fails this harness's earlier legs on final bytes), no frames, no visual claim
  CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full run=50277909592 runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

- **Slice 46 — the steam chainsaw's burnt-fuel crafting remainder** (`0.1.44`, pin `7ec3f5b`):
  deviation 43's remainder row. Gate first (`topup-0.1.44/gate.log`): licence/dispatch gates 0/0,
  registry main head 0.1.43 and no open PR (0.1.44 unused), upstream semantics from
  `SteamChainsawItem.java:318-337` (`consumeFuel` decrements the stored fuel and reinserts
  `burnt.getCraftingRemainingItem()` through
  `ContainerItem.ItemHandler.insertItem(0, …, false, true, true)`), MI 2.5.12's handler
  (`canInsert || ignoreFilter`; blank-or-same under `ignoreLock`; capacity the remainder's own max
  stack; the overflow answer ignored), and the pin surfaces re-derived
  (`Host::item_crafting_remainder` a Metadata read, `item_key`/`max_stack_size`/`item_burn_time`,
  `ItemStack::new`). Landed: the pure `SteamChainsaw::insert_remainder` and `take_fuel`, the glue
  `steam_remainder_of` resolving the burnt fuel's remainder and refreshing the cached burn to the
  remainder's, and the `steamtake <count>` command as the containing-item slot's extract (the GUI
  click the command replaces). Proved in game hosted (run 50297083771, re-run on the README-carrying bytes as run 50303263289): a fresh saw strips a log on
  a lava bucket's burn and parses back `fuel minecraft:bucket x1 (burn 0)`, a coal insert over the
  bucket is refused parsed, `steamtake` empties it, and 2 coal then insert parsed.
  `SELFTEST=steamremainder` inverts the bucket assertion (the hosted inverted leg failed at it,
  `EXIT:1`). Ladder: fmt 0, clippy 0, 258 unit tests, package built twice byte-identical
  (510,502 B, sha256
  `236aa99b0f826e283f0abfa36f80b1a6e1353b8e681807cd8b8e285cee7a2c41`), check/fits 0, e2e `PASS`
  `EXIT:0`.
  Visual: headless (the harness launches --headless only and exports no frame; --offscreen fails this harness's earlier legs on final bytes), no frames, no visual claim
  CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full run=50303263289 runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

- **Slice 57 - the farmer's tilling task** (`0.1.55`, pin `7ec3f5b`): deviation 28's remaining
  task. Gate first (`topup-0.1.55/gate.log`): licence-gate exit 0 (`MIT status=ported ->
  dispatchable`), dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never
  an Add`), registry `main` head 0.1.54 with no open `submit/extended_industrialization-*` PR
  (0.1.55 unused), delivered package 534,132 B sha256 `ba717b54…e98d` (manifest 0.1.54), and the
  licence-cache jar's census (`TillingFarmerTask`, `FarmerTaskType`, `FarmerComponent`). Upstream
  `Swedz/Extended-Industrialization` at `f028c60c` (tag `1.16.5-1.21.1`) re-read as source
  analysis only: `TillingFarmerTask.run` returns early unless the GUI `tilling` toggle is on and
  `hasWater` (a 50 mB `consumeWater` SIMULATE - it spends no water), then walks `blockMap.tiles()`
  and for a `BlockTags.DIRT` tile asks vanilla's hoe transform (`getToolModifiedState(fake
  diamond hoe, HOE_TILL, true)`, air above required) and sets it, ending after
  `operations.operate()` reaches TILLING's max 1; `FarmerComponent` saves the boolean `tilling`
  and computes `hasWater` once a tick; TILLING is first in `FarmerTaskType`'s order at interval
  (1, 1) on both tiers. No Java code was copied.
  Landed: the pure `farmer_till_result` (the 26.3 hoe transformer's rules -
  `turns_into_farmland` with air above -> farmland, coarse dirt with air above -> dirt, rooted
  dirt -> dirt, behind the dirt-tag gate), `FarmerTill`/`FarmerTillCell`,
  `FarmerTier::tilling_interval`, the `tilling` field on `Farmer` (saved under upstream's
  `tilling` key; `farmertill <pos> on|off` is its surface), the `till` task before hydrating,
  `FarmerTick.tilled`, the readout's `tilling on|off` field, and the ports' `tillable_tile`
  (tag reads through `Host::block_in_tag`) / `set_tile_block`.
  TDD red (run 50656130930, branch `9eabe65`): fmt `EXIT:0`, unit `EXIT:101` - 280 passed,
  exactly the new test failed
  (`the_tilling_task_turns_a_dirt_tile_into_farmland_and_the_hydrating_task_waters_it`, at the
  `tick.tilled` assertion), the e2e job skipped by the `needs: ladder` gate. (The first red
  attempt 50655279349 failed fmt only; fixed by hand - no host toolchain.)
  A first green attempt (run 50658569841, branch `9a64c87`) had the ladder green (281 tests,
  clippy 0, package 537,323 B `c67e222c…` twice identical) but its new e2e phase failed: the
  harness filled the disc with sand, a falling block, so the floating disc collapsed before the
  shape match; the phase now uses netherrack (an explicit `farmer_dirt` tag member that does not
  fall). Proved in game hosted (run 50662551291, branch `a8ad174`, push-triggered so
  `SELFTEST_NAME` was the default 1; GitHub-hosted ubuntu-24.04): ladder green (fmt 0, **281
  unit tests**, clippy 0 warnings), package built twice byte-identical **537,323 B** sha256
  `c67e222caa83d5326949794e95fed8cce281110786329faf0943ab6c0e48a9e5`, check/fits `EXIT:0`,
  `SHOT_GATE=PASS frames=9`; in game a formed electric farmer over a netherrack disc with one
  dirt tile read `tilling off` fresh, `farmertill … on` answered `Farmer tilling set to on.`,
  and after ten paid ticks it parsed `tilling on, water 450 mB`, `10880/32000 FE` at
  `process 33/1200` (32,000 - 640 x 33) with its tile `minecraft:farmland[moisture=7]` - the till
  spent no water and the hydrating task watered the new farmland for exactly 50 mB; the
  toggle-off twin parsed `tilling off, water 500 mB`, `3200/32000 FE` at `process 35/1200` with
  its tile `minecraft:dirt`, and the water-less toggle-on twin parsed `tilling on, water 0 mB`,
  `0/32000 FE` at `process 30/1200` with its tile `minecraft:dirt` (the `hasWater` gate).
  Default e2e `PASS` + `EXIT:0`; the inverted `SELFTEST=1` leg failed at the LV panel assertion
  with `EXIT:1` (the generic inversion - a named `SELFTEST=till` dispatch was not available:
  GitHub's queue backlog was at cap, so dispatch admission refused and the push-triggered run
  is the evidence). The nine vision frames were read-open and agreed with their parsed scenes
  (verdict + sha256 in
  `ports/_shared/evidence/extended_industrialization/shots-50662551291/read-open-verdict.txt`,
  the PNGs deleted after the verdict).

- **Slice 55 - the farmer's planting mode** (`0.1.53`, pin `7ec3f5b`): deviation 30's second
  half. Gate first (`topup-0.1.53/gate.log`): licence-gate exit 0 (`MIT status=ported ->
  dispatchable`), dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never
  an Add`), registry `main` head 0.1.51 with PR #3316 open carrying 0.1.52 (0.1.53 unused),
  delivered package 528,941 B sha256 `fac874…f7d48` (manifest 0.1.52), and the licence-cache
  jar's census (`PlantingMode`, `PlantingFarmerTask`, `FarmerBlockMap`, `FarmerTile`,
  `FarmerComponentPlantableStacks`, `PlantableConfigurableItemStack`, the `farmer_plantable`
  tag). Upstream `Swedz/Extended-Industrialization` at `f028c60c` (tag `1.16.5-1.21.1`) re-read
  as source analysis only: `PlantingMode` (AS_NEEDED answers index -1, ALTERNATING_LINES
  `line % plantables.size()`, QUADRANTS `quadrant % plantables.size()`; only AS_NEEDED drops
  empty stacks), `PlantingFarmerTask.run` (per tile the mode's index picks the one type,
  AS_NEEDED tries every type in order, one operation a run), `FarmerBlockMap.fromOffsets`
  (`line = Math.abs(dirtPos.getX() - minX)` with `minX` from the **template** offsets, the
  quadrant around the controller's back position), `ElectricFarmerBlockEntity` (default
  ALTERNATING_LINES, canChoose true), `SteamFarmerBlockEntity` (AS_NEEDED, canChoose false)
  and `FarmerComponent.readNbt` (the saved `planting_mode` name, an unknown one falling back
  to the tier default). No Java code was copied.
  Landed: the pure `PlantingMode` (AsNeeded/AlternatingLines, `word`/`from_word`/`index`),
  `FarmerTier::default_planting_mode`/`can_choose_planting`, `Farmer::planting_mode` with the
  mode-aware `plant()` (`FarmerTileCell { pos, line }` through `FarmerPorts::empty_tiles`, the
  line from the new `farmer_tile_line`), the glue's `empty_tiles` line computation, the saved
  `planting_mode` name read/written by `farmer_planting`/`store_farmer_planting`, the readout
  field `planting <mode>` and the `farmerplanting <pos> <as_needed|alternating_lines>` harness
  command (the steam farmer refused, upstream's `canChoosePlantingMode` false).
  TDD red (run 50625372866, branch `410d5ab`): fmt `EXIT:0`, unit `EXIT:101` - 275 passed,
  exactly the three new mode tests failed (`alternating_lines_plants_the_type_its_line_selects`,
  `as_needed_falls_back_to_the_next_plantable_where_alternating_does_not`,
  `a_line_type_that_cannot_stand_leaves_its_tile_empty`), the e2e job skipped by the
  `needs: ladder` gate.
  Proved in game hosted (run 50628523620, branch `d7e22e6`, dispatched manually with
  `gh workflow run -f selftest_name=plantingmode`): ladder green (fmt 0, **278 unit tests**,
  clippy 0 warnings), package built twice byte-identical **532,696 B** sha256
  `a434b782673cf2d00350d17d48217cb576a3273ecda2c2d7e9eec8fa5c30029d`, check/fits `EXIT:0`,
  `SHOT_GATE=PASS frames=8`; in game on a formed electric farmer (default readout `planting
  alternating_lines`) an oak sapling in slot 0 and sugar cane (water beside its soil) in slot 1
  on two empty tiles in different lines planted `minecraft:oak_sapling` on the even line and
  `minecraft:sugar_cane` on the odd line with both inputs spent one each; after `farmerplanting
  … as_needed` the same tiles planted the sapling on both and the cane stayed in its input;
  with one type the first tile planted on one interval while the second stayed empty; the
  steam farmer read `planting as_needed` and refused a change. Default e2e `PASS` +
  `EXIT:0`; the named `SELFTEST=plantingmode` inverted leg failed at `FAIL: SELFTEST: the even
  line planted its own oak sapling, so the assertion is alive (selftest: must fail)` with
  `EXIT:1`. The eight vision frames were read-open and agreed with their parsed scenes
  (verdict + sha256 in
  `ports/_shared/evidence/extended_industrialization/shots-50628523620/read-open-verdict.txt`,
  the PNGs deleted after the verdict). Hosted runs fixed by hand from their logs before this
  green (no host toolchain): 50622216604 and 50623973658 rustfmt-only; 50624864832 a name
  collision (`farmer_line` already names the info-line formatter - the pure rule is
  `farmer_tile_line`); 50625919412 one bench assertion after the take stopped removing its
  entry; 50626540288 the e2e's fill/setblock ran before the teleport, so the chunks were not
  loaded (`That position is not loaded`) - the tp now comes first.

- **Slice 43 - the travelling saber sweep entity** (`0.1.41`, pin `7ec3f5b`):
  deviation 42's sweep part. Gate first (`sweep12-0.1.41/gate.log`): the
  deferred verdict quoted (general entity declaration plus the general
  spawn present new versus `11cd443`), upstream constants re-derived
  (`NanoSaberSweepEntity.java:70` velocity 3 a tick, `:140-148` block clip
  plus expanded-bbox hit rule, `:164-219` 200-tick discard and the
  nano-sweep source, `ElectricToolItem.java:876-895` spawn point, motion
  and power, `:911-920` 8192 EU and the 20-tick cooldown), the landed
  instant cone cited (4.5 blocks, quantum power `Integer.MAX_VALUE`),
  pin surfaces per part (declaration, spawn with velocity, tick, clip,
  damage, discard) — every part expressible, with row movement called
  out unproven. Landed: the `nano_saber_sweep` general entity (Misc,
  1.5 by 6/16, tracking 4, interval 10, saving) spawns from the saber use
  branch at the upstream spawn point with the look velocity, and its Part
  ticks the upstream segment clip (a block hit discards before that
  segment's hits), expanded-bbox living hits under the
  `nano_saber_sweep` and `nano_saber_sweep_beheading` damage types
  (direct the sweep, causing the owner), and the 200-tick discard; the
  instant cone is removed. Measured pin gap: `teleport_to` does not
  place general rows at this pin and the engine tick dispatches only, so
  across two hosted runs the 3-block hit landed and the 10-block target
  was missed — travel is therefore computed in Part state (origin plus
  velocity times ticks) and the row stays at its spawn point until
  discarded, recorded `blocked(EntityRef::teleport_to does not place
  general rows)` for row movement in deviation 42. Proved hosted
  (run 49685963913): the 10-block golem fell parsed 100.0 -> 85.0 where
  the instant 4.5-block form misses (off-axis control stayed 100.0), the
  wall shot fired for its 81920 FE with the target kept at 100.0 and the
  same shot landing 100.0 -> 85.0 once the wall was removed, the quantum
  travelling sweep one-shot its 10-block golem, and the nano shot spent
  163840 -> 81920 FE with the immediate second use refused by the
  cooldown. `SELFTEST=sweep` guards the 10-block assert in the harness;
  the workflow inverted leg failed as required (`EXIT:1`).

- **Slice 12 — the large furnace family** (`0.1.11`, pin `11cd443`): four batching
  multiblock controllers (`extended_industrialization:{large_steam_furnace,large_electric_furnace,large_steam_macerator,large_electric_macerator}`,
  the jar's `EIMachines.java:145-210` — the brief named three; the jar's fourth, the steam
  macerator, is carried too) over three-layer 3×3 shapes (fire-clay bricks under bronze
  plated bricks on the steam furnace; heatproof casing around a coil layer — cupronickel or
  kanthal — on the electric furnace; plated-brick layers on the macerators), five casing/coil
  blocks in this package's namespace. Matched fresh in the runtime rule (the farmers'
  discipline), the tick multiplies the recipe's inputs and outputs by the batch the inputs
  and output room allow (caps 8 steam / 16 electric macerator / 16–32 by coil) at 75% of
  the EU: the furnace family is MI's smelting conversion (2 EU × cooking time, 67 rows
  regenerated from the prepared 26.3 smelting recipes), the macerators carry the jar's 13
  plain deterministic vanilla rows (2 EU × 100, one × 800). Proved in game (see the slice
  12 ladder): each documented shape forms (parsed `formed yes`), one batch cycle spends its
  store to 0 with the multiplied products out through the container capability, and a steam
  furnace missing one fire-clay block smelts nothing until the block goes in.

- **Slice 13 — the processing array** (`0.1.12`, pin `11cd443`): one electric multiplied
  multiblock controller (`extended_industrialization:processing_array`, the jar's
  `EIMachines.java:140-143`) over the jar's four registered shapes (depths 3, 5, 7, 9 —
  26 / 44 / 62 / 80 members: clean stainless casing, a pipe casing down the centre column,
  glass at the middle row's sides), two casing blocks in this package's namespace. Matched
  fresh in the runtime rule (the farmers' discipline); slot 4 of the controller's container
  takes a stack of whole electric crafting machine items — the placed machine's recipe type
  runs, the batch capped by the placed count clamped to the shape's cap (8 / 16 / 32 / 64),
  at `processingArrayEU` 1.0 (the full multiplied total). Accepted families are the electric
  tiers this port registers — canning machine, composter, brewery (bending machine and alloy
  smelter are gated: not ported in this package, deviation 34). Proved in game: the small
  shape forms (parsed `formed yes`, shape 0), one canning machine in the slot fills one
  glass bottle from 350 mB of water for exactly 2,000 FE (store parsed 2000 → 0, batch 1,
  the product out through the container capability), and a mis-shaped control missing one
  casing corner spends and runs nothing until the block goes in.
  `SELFTEST=processing_array` inverts the product assertion (`EXIT:1`); the farmer,
  large-furnace, waste, composter, brewery, extractor, honey and distilled legs stay green
  in the same run.

- **Slice 11 — the farmers** (`0.1.10`, pin `11cd443`): the first multiblock family, two
  controller blocks (`extended_industrialization:{steam,electric}_farmer`, the jar's
  `EIMachines.java:130-137`) over a casing tower and dirt disc (smallest shape: four layers,
  26 base blocks, 9 pipe blocks, a 52-tile dirt disc), four casing blocks in this package's
  namespace (`bronze_plated_bricks`, `bronze_machine_casing_pipe`, `steel_machine_casing`,
  `steel_machine_casing_pipe` — upstream's are MI's, which this package cannot own). Formed,
  the steam farmer pays 32 mB of steam a tick and harvests every 40 ticks (1,280 mB a cycle);
  the electric farmer pays 64 EU a tick and harvests and plants every 5 (320 EU a cycle).
  Proved in game: both documented shapes form (parsed `formed yes` controller state), one
  cycle spends its store to 0 for a two-high cactus column's two drops in the output slots
  (taken out through the container capability), the electric farmer plants a cactus from its
  inputs on a second cycle, and a steam farmer missing its centre pipe block does not form,
  spends nothing and harvests nothing until the block goes in. `SELFTEST=farmer` inverts the
  electric harvest (`EXIT:1`); the waste/composter/brewery legs stay green in the same run.

- **Slice 10 — the waste collectors** (`0.1.9`, pin `11cd443`): three blocks,
  `extended_industrialization:{bronze,steel,electric}_waste_collector` (the jar's three tiers,
  `EIMachines.java:335-365`, on slice 6–7's fluid-harvesting framework): a steam input tank and a
  manure output tank on bronze (8 buckets) and steel (16), the manure tank alone (32 buckets)
  behind slice 6's LV buffer on electric, no item slots, and `extended_industrialization:manure`
  (already declared tank-only in slice 8) as the only output. The source is not a faced block:
  `WasteCollectorBehavior` counts `Animal` entities in the column over the machine (`range` 0,
  capped at one), and every 300 paid ticks — bronze 1 mB of steam a tick, steel 2, electric
  4 EU — harvests that tier's multiplier × 500 mB of manure (500 / 1,000 / 2,000 mB). Proved in
  game on all three tiers: exactly one cycle's store spent to 0 (12,000 FE / 600 mB / 300 mB
  parsed) for the exact manure out through the fluid capability; a source-less powered electric
  control and a steam-less steel control with an animal over it spend and harvest nothing.
  `SELFTEST=waste` inverts the electric harvest (`EXIT:1`); the composter/brewery/honey/
  distilled/extractor legs stay green in the same run.

- **Slice 9 — the brewery** (`0.1.8`, pin `11cd443`): two blocks,
  `extended_industrialization:{steel,electric}_brewery` (the jar's two tiers,
  `EIMachines.java:282-296`): three item inputs, three item outputs, a 32-bucket
  blazing-essence input tank and no fluid output, with `extended_industrialization:blazing_essence`
  declared tank-only. The steel tier pays its EU out of a locked steam slot ahead of the recipe
  tank (4,000 mB at a fixed 4 EU/t); the electric tier is the LV buffer and tick of slice 1
  (base 8, ceiling 32). Its recipes are all runtime-generated, as the jar holds them
  (`BreweryMachineRecipeType.generate`): four of a base potion + one reagent + exactly 1 mB of
  blazing essence → four of the brewed potion, 4 EU × 100, carried for the 279 vanilla brewing
  recipes at 26.3 by `tools/gen_brewery_recipes.py`. Proved in game: on electric 4 water bottles
  + 1 nether wart + 1 mB of essence give 4 awkward potions in slot 3 for exactly 400 EU (essence
  parsed 10 → 9); on steel a steam-less control runs nothing and 400 mB of steam buys the same
  brew (parsed 400 → 0). `SELFTEST=brewery` inverts the slot-3 assertion (`EXIT:1`); the
  composter/honey/distilled/extractor legs stay green in the same run.

- **Slice 8 — the composter** (`0.1.7`, pin `11cd443`): three blocks,
  `extended_industrialization:{bronze,steel,electric}_composter` (the jar's three tiers,
  `EIMachines.java:268-280`): two item input slots, two item output slots, a 16-bucket manure
  input tank and a 16-bucket composted-manure output tank, with `extended_industrialization:manure`
  and `…:composted_manure` declared tank-only. The steam tiers pay their EU out of a locked steam
  slot ahead of the recipe tanks (2,000 mB bronze at a fixed 2 EU/t, 4,000 mB steel at 4 EU/t;
  1 mB of steam is 1 EU); the electric tier is the LV buffer and tick of slice 1 (base 8, ceiling
  32). Two recipe families, as the jar holds them: the one manager row (1 bone meal + 1 mulch +
  150 mB manure → 200 mB composted manure, 4 EU × 100, no item output — eu 4, so bronze, whose
  ceiling is 2, cannot start it) and the generated family (a compostable item at upstream's
  `max(1, floor((8/chance)/2))` amount → 2 bone meal, 2 EU × 100), carried for the 122 vanilla
  compostables at 26.3 by `tools/gen_composter_recipes.py`. Proved in game: on electric the
  manager row spends exactly 400 EU for 200 mB out (150 mB manure, the bone meal and the mulch
  consumed, the composted manure leaving tank 1 through the fluid capability) and 4 pumpkin
  pies give 2 bone meal in slot 2; on bronze a steam-less control runs nothing and 200 mB of
  steam pays for the generated run (parsed 200 → 0); on steel the manager row spends exactly
  400 mB of steam for 200 mB out of tank 2. `SELFTEST=composter` inverts the manager-output
  assertion (`EXIT:1`); the honey/distilled/extractor legs stay green in the same run.

- **Slice 7 — the steel honey extractor** (`0.1.6`, pin `11cd443`): one block,
  `extended_industrialization:steel_honey_extractor` (the jar's `steel` fluid-harvesting
  machine): a 16,000 mB steam **input** tank locked to `extended_industrialization:steam` and a
  16,000 mB honey output tank, no FE buffer and no item slots. Its rule is the same generated
  one as slice 6's (`HoneyExtractorBehavior.STEEL` + `FluidHarvestingMachineBlockEntity.tick`
  with the steam consumer): with a beehive block entity in the facing direction it pays
  **2 mB of steam a tick** (`euCost` 2 EU, and 1 mB of steam is 1 EU), and every 100 paid ticks
  takes one `honey_level` off the hive for `1 × 1000 / 5 = 200` mB of honey — the level taken
  only when the whole 200 mB fits, slice 6's defect fix carried over. Proved in game: a hive at
  level 3 with exactly 200 mB of steam gives 200 mB of honey with the steam tank parsed
  200 → 0 mB and the hive block reading `honey_level=2`; the honey leaves tank 1 through the
  fluid capability; a steam-less control facing a hive harvests nothing and takes no level.
  The steel phase runs before the electric one, so the extended `SELFTEST=extractor` inverts
  on the steel harvest itself (`EXIT:1`).

- **Slice 5 — honey canning** (`0.1.4`, pin `11cd443`): `extended_industrialization:honey` is
  declared as a tank-only fluid exactly as steam and distilled water are. The jar's two honey
  canning rows join the pure runtime table (250 mB a way, 2 EU × 100): filling a glass bottle
  into a honey bottle and emptying a honey bottle back into a glass bottle and 250 mB. The
  `/extended_industrialization fluid` command takes a `honey` spelling (the canning machine
  accepts water or honey; panels and boilers still refuse it), filling through the fluid
  capability first and otherwise through the entity's saved `fluids` compound, as for distilled
  water. Proved in game on a second canning machine (the first machine's tank holds plain
  water): 1,000 mB of honey in, one glass bottle + 250 mB → one honey bottle with both
  consumed, then emptying returns the glass bottle and 250 mB to tank 1; the water pair and
  both distilled-water phases run green in the same leg. `SELFTEST=honey` inverts the
  honey-bottle assertion (`EXIT:1`).

- **Slice 6 — the electric honey extractor** (`0.1.5`, pin `11cd443`): one block,
  `extended_industrialization:electric_honey_extractor` (the jar's `electric` fluid-harvesting
  machine): a 32,000 FE insert-only buffer, one 32,000 mB tank locked to honey output, no item
  slots. Its rule is upstream's runtime-generated one (`HoneyExtractorBehavior.ELECTRIC` +
  `FluidHarvestingMachineBlockEntity.tick`): with a beehive block entity in the facing direction
  it pays 4 EU a tick, and every 100 paid ticks takes one `honey_level` off the hive for
  `2 × 1000 / 5 = 400` mB of `extended_industrialization:honey`. The facing comes from the block's
  own `facing` state (the block rides the vanilla `furnace` template, which is what gives it one);
  the level is read and written with `block_property`/`set_block_property`, the block entity
  staying. Proved in game: a hive at level 3 with exactly 400 EU in the buffer gives 400 mB and
  drops to level 2 (read off the hive block itself), the honey leaves through the fluid
  capability; a hive-less control facing stone spends nothing. `SELFTEST=extractor` inverts it
  (`EXIT:1`). The steel (steam) twin followed in slice 7.

- **Slice 4 — distilled water** (`0.1.3`, pin `11cd443`): `extended_industrialization:distilled_water`
  is declared as a tank-only fluid exactly as steam was. The `/extended_industrialization fluid`
  command takes a fluid argument (`water` | `distilled_water`): plain water still fills through
  the fluid capability; distilled water fills through the capability where the pin accepts a
  declared mod fluid and otherwise through the entity's saved `fluids` compound (the route
  `industrialforegoing` proves), respecting the fluid already held and the room left. A panel on
  distilled water makes 1.5× (480 FE/t for LV) and wears its cell every other tick; a boiler on
  distilled water makes steam and never advances calcification. Both behaviours were already
  unit-tested; slice 4 declares the fluid and proves both in game.

- **Slice 3 — the bronze and steel solar boilers** (`0.1.2`): two blocks,
  `extended_industrialization:{bronze,steel}_solar_boiler`, each a fuel-less boiler: an 8- or
  16-bucket water tank, an 8- or 16-bucket steam tank (holding the package's declared
  `extended_industrialization:steam`), a rate of 4 or 8 mB of steam a tick at the day's sunlight
  efficiency, 16 mB of steam per mB of water, and the calcification component (three hours clean,
  three more down to 33 %, an axe resets it). Its output leaves through the fluid capability.
- **Slice 1 — the electric canning machine** (`0.1.0`): one block,
  `extended_industrialization:electric_canning_machine`: a 32,000 FE buffer, two item input slots,
  two item output slots, two 16,000 mB tanks and Modern Industrialization's LV `CrafterComponent`
  tick, over the jar's two **water** canning recipes.
- **Slice 2 — the LV/MV/HV solar panels** (`0.1.1`): three blocks,
  `extended_industrialization:{lv,mv,hv}_solar_panel`, each a generator: one item slot for a
  **photovoltaic cell** of its own tier, a 32-bucket distilled-water tank, a buffer of
  `tier * 100` EU, an extract-only energy capability on every face but the top, and the jar's
  day/sky check and sunlight parabola over the cell's own rate. The three cell items
  (`{lv,mv,hv}_photovoltaic_cell`) carry a `photovoltaic_cell` data component and wear on the stack.

Everything else in the mod is a planned gap (below).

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

## What slice 2 is (the solar panels)

`extended_industrialization:{lv,mv,hv}_solar_panel`, three blocks, each with a block entity type of
its own (`…_solar_panel_block_entity`) whose Part carries the tier:

- a **buffer of `tier.getEu() * 100` EU** (`new EnergyComponent(this, () -> tier.getEu() * 100)`),
  which is **32,000 FE** for LV (the same buffer as the canning machine), 128,000 for MV and 512,000
  for HV at this mod's 1 EU = 10 FE. It is **extract-only** (`buildExtractable`) and offers **every
  face but the top** (`direction != Direction.UP ? extractable : null`): `max_insert 0`,
  `max_extract = capacity`, `extract_faces = [down, north, south, west, east]`;
- **one item input slot** (`List.of(ConfigurableItemStack.standardInputSlot())`) for the cell, and
  **one 32-bucket tank** locked to distilled water (`ConfigurableFluidStack.lockedInputSlot(32 *
  BUCKET_VOLUME, EIFluids.DISTILLED_WATER)`), an input only;
- the **`photovoltaic_cell` component** (`component/PhotovoltaicCell.java`): `tier`,
  `eu_per_tick`, `lifetime_ticks`, `minimum_efficiency`. The jar's three cells are
  **LV 32 EU/t**, **MV 128 EU/t**, **HV 512 EU/t**, each **12,000 ticks** (10 minutes of sunlight)
  and a 0 floor (`EIItems.java:105-107`). A panel uses **only its own tier's cell**
  (`photovoltaicCellTest`: `cell.tier() == tier`);
- the **rate**: `(long) (cell.eu_per_tick() * efficiency * (distilledWater ? 1.5 : 1))` EU a tick, in
  FE, so **320 FE/t** for an LV panel at full sun, 1,280 for MV and 5,120 for HV, and 1.5× with
  distilled water. The jar truncates that float to a long; so does this port;
- the **day and sky check** (`SolarSunlightComponent`): `dayTime % 24000` in **0..=12000** is day,
  efficiency is **1 from 1,500 to 10,500** and the parabola
  `-t² / 15750000 + 2t / 2625` outside it (0 at both ends), and the panel needs
  **`canSeeSky(pos.above())`**, **no rain** and **no thunder** (`level.can_see_sky`,
  `level_is_raining`, `level_is_thundering` at this pin). At zero efficiency the panel does not tick
  at all — no energy and no wear;
- the **wear**: one tick per generating tick without distilled water, one every other tick with it
  (`!usedDistilledWater || tick % 2 == 0`), written as a `solar_ticks` component **on the stack**, so
  a cell carries its wear between panels; at `lifetime_ticks` the cell leaves the slot (upstream
  zeroes the slot, so it is destroyed, not dropped);
- `/extended_industrialization info <x> <y> <z>` answers for a panel too (buffer, cell and its wear,
  the water, the time, the sky, the weather and the rate), plus `drain <amount> <pos> <face>` — a
  **capability client** like `fluid`, so it fails if the block publishes no energy on that face.

## What slice 3 is (the solar boilers)

`extended_industrialization:{bronze,steel}_solar_boiler`, two blocks (upstream
`SolarBoilerMachineBlockEntity`, `EIMachines.java:301-306`), each with a block-entity type of its
own whose Part carries the tier:

- **two tanks of `FluidType.BUCKET_VOLUME * (bronze ? 8 : 16)`**, i.e. 8,000 mB on the bronze
  boiler and 16,000 on the steel one: the first is the water input, the second the steam output
  (`standardInputSlot(capacity)` then `lockedOutputSlot(capacity, MIFluids.STEAM)`);
- **the rule (`SteamProductionComponent.tryMakeSteam` and `SolarSunlightComponent`)**: in usable
  sunlight with water, the tick asks for `(long) (maxEuProduction * getEfficiency(true))` mB of
  steam — `maxEuProduction` is **4** (bronze) or **8** (steel), `getEfficiency(true)` is the sun's
  efficiency times the calcification's — inserts what the tank takes, and spends water at
  **1 mB per 16 mB of steam**, keeping the fractional remainder in the saved `steamBuffer` map, as
  upstream does. 1 mB of steam is 1 EU in Modern Industrialization, which is why the tier's "EU a
  tick" is the tank's millibuckets a tick here;
- **the calcification component** (`SolarBoilerCalcificationComponent`): one tick per tick **on
  plain water** for 3 hours (`216,000`) with full efficiency, then a straight line down over the
  next 3 hours to `MINIMUM_EFFICIENCY` **0.33**; distilled water never advances it. An **axe**
  right-click (`use_item_on`, `ItemTags.AXES`) resets it to zero;
- `/extended_industrialization info <x> <y> <z>` answers for a boiler (water, steam and the tank's
  size, the sun, the rate, the calcification and its efficiency, active), plus `fluiddrain
  <amount> <pos> <face>` — a **capability client** like `drain`, which extracts the steam tank
  through the declared fluid capability — and `calcify <ticks> <pos>`, the harness control that
  sets the three-hour curve in one command so the axe's reset can be asked about in game.

**The steam decision.** Upstream's boiler fills `MIFluids.STEAM`. The campaign's
`modern_industrialization` port **does not register a steam fluid** (it models steam as an FE
buffer: `SteamHelper.consumeSteamEu`, 1 mB = 1 EU, in its notes), and a package may only declare a
fluid in **its own** namespace, so `modern_industrialization:steam` cannot be named by this
package. The pin **does** have a tank-only fluid declaration — `FluidsRegistrar::declare_fluid`
(and `declare_world_fluid`), present at `0b14f8a` too, already used by the campaign's
`industrialforegoing` port — so the boiler declares `extended_industrialization:steam` and fills a
tank that holds it, the capability resolves it and a pipe can drain it. This is a **deviation in
the fluid id**, not a blocked half: the mechanic (sun → steam, 16:1 water, tank, drain,
calcification) is shipped and proven in game. It also **corrects the 0.1.1 note** that said a
tank-only fluid could not be registered; the distilled-water half of slice 2 is expressible and is
the next slice's first candidate (below).

## What slice 6 is (the electric honey extractor)

`extended_industrialization:electric_honey_extractor`, upstream tag `1.16.5-1.21.1`
(`EIMachines.java`, `ElectricFluidHarvestingMachineBlockEntity` +
`HoneyExtractorBehavior.ELECTRIC` + `FluidHarvestingMachineBlockEntity.tick`):

- a **32,000 FE buffer** (`new EnergyComponent(this, 3200)`, insertable on LV cables only —
  `buildInsertable((tier) -> tier == CableTier.LV)`), so any face fills it and nothing drains it;
- **one 32,000 mB tank**, `ConfigurableFluidStack.lockedOutputSlot(32 * BUCKET_VOLUME, honey)`:
  output only, no fill, and **no item slots at all** (`MIInventory` over empty item stacks);
- **the rule**: a `BeehiveBlockEntity` in the block the machine faces (`orientation`'s facing
  direction) makes `canOperate` true; then each tick consumes `euCost` = **4 EU** (the behaviour's
  `consumeEu`), and every **100** paid ticks `operate()` runs: a `honey_level` above 0 is dropped
  by one and `min(multiplier 2 × 1000 / 5, remaining space)` = **400 mB** of honey goes into the
  tank. `pumpingTicks` is saved upstream; so is it here. A level-0 hive is pumped for the full
  100 ticks and gives nothing (`canOperate` asks only for a hive), and pumping ticks are kept
  while unpowered.
- the **redstone control** upstream wraps the tick in (`RedstoneControlComponent`, no module by
  default) is ported since slice 49: a fitted module gates the whole tick by its polarity at the
  neighbour signal, and the saved module word rides `exRs` (the `extractorrs` command is its
  harness surface). Its fluid auto-extract is still left to the fluid capability, which is the
  automation path.

Every input the rule names is carryable at `11cd443` (checked before writing code): the honey
fluid is this package's own declared tank-only fluid (slice 5); the neighbour test is a block
read (`level.block` + `level.block_property(host, pos, "honey_level")`) and the write is
`host.set_block_property(pos, "honey_level", …)`, whose contract keeps the block entity; the
facing is the block's own `facing` property, which the `minecraft:furnace` template supplies
(the canning machine's `iron_block` template has none, so the extractor's block data rides the
furnace template at the jar's hardness 4.0 / resistance 6.0). No `blocked(<symbol>)` was needed.

## What slice 7 is (the steel honey extractor)

`extended_industrialization:steel_honey_extractor`, upstream tag `1.16.5-1.21.1`
(`EIMachines.java:310-320`, `SteamFluidHarvestingMachineBlockEntity` +
`HoneyExtractorBehavior.STEEL` + `FluidHarvestingMachineBlockEntity.tick`), verified against
the jar's own classes and data in `extended-industrialization-1.16.5-1.21.1.jar`:

- **no energy buffer at all**: the steam consumer (`EuConsumerBehavior.steam`) pays the
  `euCost` **2** out of the input tank in mB of steam — `tick()` consumes `euCost` through the
  behaviour's `consumeEu`, and for a steam machine that draw is 2 mB a tick from the locked
  steam input slot (1 mB of steam is 1 EU in MI, the boiler's convention). The electric twin's
  32,000 FE buffer therefore does not exist here;
- **two 16,000 mB tanks** (`16 * FluidType.BUCKET_VOLUME`, the builder's `capacity`):
  `lockedInputSlot(capacity, MIFluids.STEAM)` then `lockedOutputSlot(capacity, honey)` — here
  `extended_industrialization:steam` (slice 3's declaration) and `…:honey` (slice 5's), and
  **no item slots**;
- **the rule**: a `BeehiveBlockEntity` in the facing direction makes `canOperate` true; each
  tick consumes 2 EU of steam, and every **100** paid ticks `operate()` runs: a `honey_level`
  above 0 is dropped by one and `min(multiplier 1 × 1000 / 5, remaining space)` = **200 mB**
  of honey goes into the tank. The level is taken only when the whole 200 mB fits (slice 6's
  full-tank defect fix, kept); a level-0 hive is pumped for the full 100 ticks and gives
  nothing; a steam-less machine banks no pumping ticks but keeps the ones already banked
  (`pumpingTicks` is saved, as upstream saves it).

The electric twin's parameters, for the comparison: `euCost` **4 EU of FE** a tick behind a
32,000 FE buffer (`new EnergyComponent(this, 3200)`), multiplier **2** → 400 mB, one 32,000 mB
honey tank. The steel machine is exactly half the EU draw, half the harvest and half the tank,
paid in steam instead of FE. Every input is carryable at `11cd443` for slice 6's recorded
reasons plus slice 3's steam declaration; no `blocked(<symbol>)` was needed. The
`/extended_industrialization fluid … steam` spelling fills tank 0 (the canning machine, panels
and boilers refuse it), and `fluiddrain` reads tank 1 for this machine.

**Framework note for composter/brewery.** Slice 6 built a fluid-harvesting framework — facing
read, hive neighbour test, `set_block_property` level write, capability tanks, a pure
pumping-ticks rule — and slice 7 proved it generalises across the EU source: the same
`FluidHarvestingMachineBlockEntity.tick` shape with a different consumer (FE buffer vs steam
tank) and a different generated behaviour parameter (multiplier 2 vs 1). The waste collectors
share this exact machine class (`SteamFluidHarvestingMachineBlockEntity` bronze/steel and the
electric twin, `EIMachines.java:335-365`), so they are the framework's next direct reuse; the
composter and brewery are recipe machines on the canning machine's `CrafterComponent` tick
with their own declared fluids (manure/composted manure, blazing essence), behind the
`blocked(mod-fluid-tank)` coverage row.

## What slice 8 is (the composter)

`extended_industrialization:{bronze,steel,electric}_composter`, upstream tag `1.16.5-1.21.1`
(`EIMachines.java:268-280`, `ComposterMachineRecipeType`, jar data
`recipe/composter/fertilizer/composted_manure.json`), verified against the jar and the tag
source (see `FINDINGS.md` slice 8):

- **three tiers on one tick**: the canning machine's `CrafterComponent` tick at each tier's own
  numbers — bronze steam at a fixed 2 EU/t (ceiling 2, so the eu-4 manager row never starts
  there), steel steam at a fixed 4 EU/t, electric LV (base 8, ceiling 32, 32,000 FE buffer,
  overclock ticks as slice 1). The steam is paid from a locked slot **ahead** of the recipe
  tanks, as MI's `buildComponent` orders it: tank 0 steam (2,000 / 4,000 mB), tank 1 manure in
  (16,000 mB), tank 2 composted manure out (16,000 mB); the electric machine's tanks 0/1 are the
  recipe pair and its store is the FE buffer. Two item inputs, two item outputs, every face.
- **the manager recipe** (the jar's only composter data row): 1 `minecraft:bone_meal` + 1
  `extended_industrialization:mulch` + 150 mB `…:manure` → 200 mB `…:composted_manure`, 4 EU ×
  100 ticks, no item output; both fluids declared tank-only here (slice 3/5's route), and the
  `mulch` item carried (stick template, the jar's texture) so the row can run at all.
- **the generated family**: upstream generates one recipe per compostable item in the whole
  registry — `max(1, floor((8 / chance) / 2))` of the item → 2 bone meal, 2 EU × 100, no fluids
  (`ComposterMachineRecipeType.generate`). At 26.3 the chance is the item's
  `minecraft:compostable` component (low 30% → 13, low_medium 50% → 8, medium 65% → 6,
  medium_high 85% → 4, always_add_one 100% → 4), so the port carries the 122 vanilla rows as a
  regenerable table (`tools/gen_composter_recipes.py`, `--check` green against the prepared
  resources); items other mods make compostable are the recorded deviation below.

Every input is carryable at `11cd443` (checked before writing code): both fluids are this
package's own `declare_fluid` tank-only fluids filled through the capability (the saved-`fluids`
fallback where the capability refuses a mod fluid, now per target tank); the tick is slice 1's
`CrafterComponent` at a tier's numbers with the energy source abstracted (FE buffer on electric,
steam mB out of tank 0 on the steam tiers, slice 7's steam consumer generalised). No
`blocked(<symbol>)` was needed.

## What slice 9 is (the brewery)

`extended_industrialization:{steel,electric}_brewery`, upstream tag `1.16.5-1.21.1`
(`EIMachines.java:282-296`, `BreweryMachineRecipeType`, jar data
`recipe/machines/brewery/{craft,assembler}/*.json` for the blocks themselves, its guide
`assets/.../guide/machines/brewery.md`), verified against the jar and the tag source (see
`FINDINGS.md` slice 9):

- **two tiers on one tick**: the composter-proven `CrafterComponent` tick at each tier's own
  numbers — steel steam at a fixed 4 EU/t, electric LV (base 8, ceiling 32, 32,000 FE buffer,
  overclock ticks as slice 1). The steam is paid from a locked slot **ahead** of the recipe
  tank, as MI's `buildComponent` orders it: tank 0 steam (4,000 mB), tank 1 blazing essence in
  (32,000 mB); the electric machine's tank 0 is the essence input and its store is the FE
  buffer. Three item inputs, three item outputs, every face; no fluid output.
- **the generated family is the whole recipe set**: the jar carries **no** brewery data
  recipes (only the blocks' own craft/assembler rows, which name MI components this campaign's
  MI port does not register). Upstream generates one recipe per vanilla brewing mix/container
  change and per modded brewing recipe: 4 of the base potion (item + its `potion_contents`) +
  1 reagent + **1 mB** of blazing essence → 4 of the brewed potion, **4 EU × 100**, no fluid
  out (`BreweryMachineRecipeType.generate:68-80`; its guide: exactly 1 mB and exactly 4 potions
  a brew). At 26.3 the vanilla graph is data-driven, so the port carries all **279** rows of
  `data/minecraft/recipe/brewing/*.json` in the prepared resources as a regenerable table
  (`tools/gen_brewery_recipes.py`, `--check` green); modded brewing recipes are the recorded
  deviation below.
- **slot capacity**: the generated recipe takes four potions, and vanilla potions stack to 1,
  so the recipe machines' slots hold a full stack (64) whatever the item's own limit — the
  brewery's four potions sit in one input slot and its four outputs in slot 3. A stack put
  above its item's limit carries a `minecraft:max_stack_size` patch to 64, because the pin's
  block-entity writeback rejects `count > max_stack_size` outright (see deviation 25).

Every input is carryable at `11cd443` (checked before writing code): the essence is this
package's own `declare_fluid` tank-only fluid filled through the capability (the
saved-`fluids` fallback where the capability refuses a mod fluid, now per target tank); the
tick is slice 8's at the steel/electric numbers with the energy source abstracted. No
`blocked(<symbol>)` was needed.

## What slice 10 is (the waste collectors)

`extended_industrialization:{bronze,steel,electric}_waste_collector`, upstream tag
`1.16.5-1.21.1` (`EIMachines.java:335-365`, `WasteCollectorBehavior.java`,
`SteamFluidHarvestingMachineBlockEntity` / `ElectricFluidHarvestingMachineBlockEntity` +
`FluidHarvestingMachineBlockEntity.tick`; verified against the tag source at commit
`f028c60c` and the jar's own blockstates/models/loot/recipes — see `FINDINGS.md` slice 10):

- **three tiers on the slice 6–7 framework**: bronze steam (`euCost` 1, both tanks 8 buckets),
  steel steam (`euCost` 2, both tanks 16 buckets) and electric LV (`euCost` 4 EU of FE behind
  slice 6's 32,000 FE insert-only buffer, one 32-bucket manure tank). The steam tiers build
  `lockedInputSlot(capacity, steam)` ahead of `lockedOutputSlot(capacity, manure)`; the electric
  tier's one locked slot gives manure only. No item slots on any tier.
- **the source is an animal over the machine, not a faced block** (the brief's "facing the
  source" pointer corrected by the artefact): `canOperate()` counts `Animal` entities in
  `countAnimalsInArea`'s box — `range` 0 on every tier, so the machine's own column from
  `y+1` to the top of `maxY + 3` — capped at `MAX_ANIMALS` **1**, however many animals stand
  there. Each tick with an animal counted consumes the tier's `euCost` (steam mB out of tank 0
  on bronze/steel, FE out of the buffer on electric), `pumpingTicks` banks, and every **300**
  paid ticks (`15 * 20`, every tier) `operate()` puts `min(multiplier × MANURE_PER_ANIMAL
  (500) × animals, remaining space)` of manure in the output tank: **500 / 1,000 / 2,000 mB**
  for bronze / steel / electric (multipliers 1 / 2 / 4). An animal-less machine banks nothing;
  pumping ticks already banked are kept while unpowered, as upstream saves them.
- **the manure feeds slice 8**: `extended_industrialization:manure` was already declared
  tank-only there, so no new fluid declaration was needed; the collectors' output is the
  composter's input through the same capability.

Every input is carryable at `11cd443` (checked before writing code): the animal count is a
level entity query filtered to the pin's animal kind (`entity_type_is_animal`, `instanceof
Animal` upstream), the tanks and buffer are slice 6–7's declarations, and the tick is the
framework's with the waste behaviour's parameters. No `blocked(<symbol>)` was needed. Two
glue defects the game legs found are recorded under the 0.1.9 ladder: `fluiddrain` did not
recognise a waste collector at all (its machine list omitted the new blocks), and the steel
leg's fixed `wait 6` after killing the control cow raced the dying animal still counting for
a few ticks (8 banked pumping ticks once the steam landed — a harness defect, fixed by
polling the readout until `animals 0`).

## What slice 11 is (the farmers)

`extended_industrialization:{steam,electric}_farmer`, upstream tag `1.16.5-1.21.1`
(`EIMachines.java:130-137`, `FarmerBlockEntity` + `FarmerShapeMatcher` +
`FarmerComponent`, `SteamFarmerBlockEntity` / `ElectricFarmerBlockEntity`; verified against
the tag source at commit `f028c60c` and the jar's blockstates/models/loot/guide — see
`FINDINGS.md` slice 11):

- **the shape** (`ShapeWrapper.complete`): for size index `i`, a tower `i + 4` layers tall of
  3×3 (template x −1..1, z 0..2, controller at the top layer's front-centre): base casing on
  the top, second and bottom layers, pipe casing (hatch positions upstream) between them with
  the centre filled, and a dirt disc at the second layer of every tile with
  `x² + z² < (4.5 + 2i)²` truncated, outside the tower's 3×3 — 52 tiles at size 0, 128 / 212 /
  340 at the larger sizes. Steam registers sizes 0–1 on bronze plated bricks and bronze pipe
  casing (hatch casing `BRONZE_PIPE`); electric sizes 0–3 on steel machine casing and steel
  pipe casing, its pipe layers also allowing energy hatches. The matcher rotates template
  positions by MI's `ShapeMatcher.toWorldPos` for the controller's facing. This port matches
  the shape fresh every tick in its own runtime rule (the brief's sanctioned surface) and
  builds both tiers at the smallest shape (deviation 27).
- **the tick** (`FarmerBlockEntity.tick` + `FarmerComponent.tick`): only with the shape valid
  does it draw EU — steam 32 mB a tick out of its fluid inputs (`SteamHelper.consumeSteamEu`),
  electric 64 EU out of its energy hatches — and only a paid tick advances `processTick`
  (wrapping at 1,200). Tasks then run on their intervals in upstream's order: tilling (off by
  default; its GUI toggle is not ported), hydrating, fertilizing (electric only), harvesting,
  planting. Harvesting: steam 1 operation every 40 ticks, electric unbounded every 5; planting
  1 operation every 10 (steam) / 5 (electric); hydrating 1 operation every tick. The port runs
  hydrating, harvesting and planting (deviation 28); a crop is harvested only when every
  non-voidable drop fits the outputs on simulation,
  voidable drops (the jar's `farmer_voidable` tag) are discarded when they do not fit.
- **harvestables ported**: the tall crops of the jar's `farmer_simple_tall_crop_size` data map
  (cactus, sugar cane; a column taller than one block, capped at the map's scan height), drops
  rolled per block through the pin's block-drops read; and the bush crops at maximum age
  (wheat/carrots/potatoes age 7, beetroot/nether wart/sweet berry bush age 3, cocoa age 2),
  the same loot roll upstream's `LootTableHarvestableBehavior` makes. Trees and growing plants
  (kelp columns) are not ported (deviation 29). Planting takes the jar's `farmer_plantable`
  tag's block items (cactus, sugar cane with water beside its soil, bamboo, fungi on their
  nylium, the saplings) onto empty disc tiles whose soil sustains them.
- **controller surface**: upstream's item/fluid/energy hatches sit in the pipe layer; this
  port declares the equivalent slots and tanks on the controller (2 inputs, 2 outputs; steam
  ahead of water at 16 buckets a tank on steam, water alone on electric; one LV 32,000 FE
  buffer on electric) — deviation 27. The casing blocks are this package's own
  (`extended_industrialization:bronze_plated_bricks` etc.) for slice 3's steam-fluid reason:
  a package may only own its namespace, and upstream's casings are MI's.
- **redstone control (slice 51, `0.1.49`)**: upstream's `ElectricFarmerBlockEntity` registers a
  `RedstoneControlComponent` (default ignore) and overrides `isEnabled()` with
  `redstoneControl.doAllowNormalOperation(this)`, so a fitted module gates the whole paid tick
  by its polarity at the live neighbour signal (no module always allows, a low-signal module
  only with no signal, a high one only with one). The saved module word rides `fmRs`,
  `farmerrs <pos> <mode>` is its harness surface and the electric info line prints
  `redstone <mode> signal <high|low> allowed <yes|no>` (MI's module item is not carried). The
  steam twin has no module upstream (`FarmerBlockEntity.isEnabled()` is true); its
  enchantment module and upgrades remain not ported.

Every input is carryable at `11cd443` (checked before writing code): the shape is a pure
runtime rule over block reads (the level's block ids), crops are read by id and `age`
property, drops roll through `level.block_drops`, harvested blocks leave with
`level.set_block(air)` and planted ones go in with `level.set_block` of the item's block
state, and the tanks/slots/buffer are slices 1–10's declarations on the controller block. No
`blocked(<symbol>)` was needed; the hatch blocks, the GUI shape/task selection, tilling,
fertilizing, trees and growing plants are recorded deviations below, not absent pin
surfaces (hydrating left that list in slice 52, above).

## What slice 12 is (the large furnace family)

`extended_industrialization:{large_steam_furnace,large_electric_furnace,large_steam_macerator,large_electric_macerator}`,
upstream tag `1.16.5-1.21.1` (`EIMachines.java:145-210`, `EIConfig.java` BatchingMachines,
`LargeElectricFurnaceBlockEntity.java`, the multiplied classes in tesseract-neoforge;
verified against the jar's blockstates/models/loot/data-map and the guide — see
`FINDINGS.md` slice 12):

- **the shapes** (MI `ShapeTemplate`, template x −1..1, z 0..2, controller `(0,0,0)` removed):
  the steam furnace is fire-clay bricks at `y=-1` (hatch-flagged) under bronze plated bricks
  at `y=0` (controller layer, hollow centre) and `y=1`; the electric furnace is heatproof
  casing at `y=0` and `y=2` (hatch-flagged) around its coil layer at `y=1` (hollow), in two
  registered tiers — cupronickel (batch 16) and kanthal (batch 32), both at 75% EU; the
  macerators are three roofed plated-brick layers (ends full with hatch flags, middle
  hollow), bronze on steam and steel on electric. This port matches the shapes fresh every
  tick in its runtime rule (the farmers' discipline) and takes casing blocks at every
  position, hatch positions included (deviation 31); the matched index is the electric
  furnace's coil tier.
- **the batch tick** (`MultipliedCrafterComponent`): the multiplier is the recipe's inputs
  present divided by one run's amount, capped by the largest batch whose outputs fit, and
  by the shape's cap (8 steam furnace / steam macerator, 16 electric macerator, 16 or 32
  electric furnace by coil — the `EIConfig` defaults). One run then takes that many inputs
  at once and gives that many outputs at the end, for `(long)(totalEu × multiplier × 0.75)`
  EU in all; the per-tick rate passes base, recipe and ceiling through the same transform
  (`getRecipeMaxEu`). The steam tiers pay mB of steam out of the controller's locked slot
  (bronze base/ceiling 2 EU — no steel-upgrade hatch exists here, deviation 31); the
  electric tiers are slice 1's LV buffer and tick (base 8, ceiling 32). An unformed machine
  spends nothing and decays its efficiency ticks, as upstream's NOT_MATCHED state does.
- **the recipes**: the furnace family is `MIMachineRecipeTypes.FURNACE` — its own machine
  recipes (none in the jar) plus every vanilla smelting recipe converted at 2 EU × the
  cooking time; the 67 plain-item rows at 26.3 are regenerated from the prepared resources
  by `tools/gen_furnace_recipes.py` (`--check` green), tag-ingredient rows excluded. The
  macerators run `MIMachineRecipeTypes.MACERATOR`: the 13 plain deterministic rows of the
  MI jar's `vanilla_recipes/macerator/` set (2 EU × 100; ancient debris × 800), carried as
  a table; the tag-input rows and MI's material rows are not carried (deviation 32).

Every input is carryable at `11cd443` (checked before writing code): the shape is a pure
runtime rule over block reads; the container, the steam tank and the LV buffer are slices
1–11's declarations on the controller block. No `blocked(<symbol>)` was needed; the hatch
blocks, the steam steel-upgrade, overclock catalysts/upgrades/redstone/overdrive and the
GUI shape selection are recorded deviations below, not absent pin surfaces.

## What slice 13 is (the processing array)

`extended_industrialization:processing_array`, upstream tag `1.16.5-1.21.1`
(`EIMachines.java:140-143`, `ProcessingArrayBlockEntity` +
`ProcessingArrayMachineComponent` / `ProcessingArrayMachineSlot`, `EIConfig.java`;
verified against the jar's blockstate/model/loot table, its two front overlays, the
craft/assembler recipes and the empty-by-default `processing_array_blacklist` item tag —
see `FINDINGS.md` slice 13):

- **the shapes**: the jar registers **four** templates, not two (the brief's pointer
  corrected by the artefact): depths 3, 5, 7, 9 (`x` −1..1, `y` −1..1, `z` 0..depth−1,
  controller `(0,0,0)` removed; 26 / 44 / 62 / 80 members). The centre column
  (`x==0 && y==0`) is stainless casing **pipe**, the middle-row sides (`x!=0 && y==0`) a
  glass block (the common `glass_blocks` tag, `minecraft:glass` as fallback), everything
  else clean stainless steel machine casing. This port matches the shapes fresh every tick
  in its runtime rule (the farmers' discipline) and takes the matched index's machine cap
  (8 / 16 / 32 / 64); the casing blocks are this package's own
  (`clean_stainless_steel_machine_casing`, `stainless_steel_machine_casing_pipe` —
  upstream's are MI's, as slices 11–12).
- **the machine slot** (deviation 33): upstream's slot is a GUI slot holding a **stack of
  machine items** whose recipe type the array runs (`getRecipeType()` is the placed
  machine's; `getMaxMultiplier()` is the placed count, capped in practice by the shape's
  slot max). Here it is slot 4 of the controller's container, beside the two recipe
  inputs (0, 1) and two outputs (2, 3) — in place of the shape's hatch blocks (front layer
  `ENERGY_INPUT`, top row `ITEM_INPUT + FLUID_INPUT`, bottom row
  `ITEM_OUTPUT + FLUID_OUTPUT`), which this port likewise carries on the controller: the
  pair of 16,000 mB tanks (recipe input, recipe output) and one LV 32,000 FE insert-only
  buffer (`MachineTier.LV`, base 8 EU/t, ceiling 32). A non-machine stack in slot 4 (and
  an empty slot) runs nothing.
- **the tick** (slice 12's multiplied tick, generalised over families): the multiplier is
  `calculateMultiplier` over the placed family's recipe lists at
  `max = min(shape cap, placed count)`; the run's EU is the recipe total × multiplier ×
  `processingArrayEU` (**1.0** by default, so the full multiplied total), and the per-tick
  base/recipe/ceiling transform the same way. Start takes multiplier × inputs, finish
  puts multiplier × outputs; an unformed or machineless array spends nothing.
- **the accepted families**: upstream accepts a `BlockItem` whose block is a
  `MachineBlock` with an `ElectricCraftingMachineBlockEntity`, not in the blacklist tag
  (empty by default — no data file in the jar). Of EI's single-block crafting families
  that is the **electric** tier of bending machine, alloy smelter, canning machine,
  composter and brewery; this port registers the electric canning machine, electric
  composter and electric brewery, and those three families run (deviation 34 for the
  other two).

Every input is carryable at `11cd443` (checked before writing code): the shape is a pure
runtime rule over block reads; the machine stack is a container slot read by item id and
count; the tanks, recipe slots and buffer are slices 1–12's declarations on the controller
block. No `blocked(<symbol>)` was needed; the hatch blocks, GUI shape/machine selection,
upgrades/redstone/overdrive and the bending/alloy families are recorded deviations/gates
below, not absent pin surfaces.

## What slice 14 is (the electric beacon)

`extended_industrialization:electric_beacon`, upstream tag `1.16.5-1.21.1`
(`EIMachines.java:216-225`, `ElectricBeaconMachineBlockEntity` +
`ElectricBeaconShapeMatcher`, `BeaconBeamComponent`, `BeaconEffectComponent`; verified
against the jar's blockstate/model/loot/guide — see `FINDINGS.md` slice 14):

- **the shapes**: the jar registers **four** pyramid templates (the brief's
  "single-family block" pointer corrected by the artefact): for index `i`, `size = i+1`
  metal layers of `(2l+3)^2` blocks centred on the controller's column over a steel
  casing base layer — 34 / 83 / 164 / 285 members. The centre column of the metal
  layers is pipe casing; every other metal position takes a `beacon_base_blocks` metal
  (iron, gold, emerald, diamond, netherite). This port matches the shapes fresh every
  tick in its runtime rule (the farmers' discipline), smallest first; the casing blocks
  are slice 11's own (`steel_machine_casing`, `steel_machine_casing_pipe` — upstream's
  are MI's). The square centred pyramid reads the same under MI's facing rotation, so
  the rule matches world offsets directly.
- **the tick** (`ElectricBeaconMachineBlockEntity.tick`): with the shape valid and the
  beam clear to the sky, the potion is consumed **before** EU is asked for (one potion
  in, one glass bottle out; effects filtered of instant/blacklist — the jar's blacklist
  tag ships no file, so it is empty — 1..3 effects, run length half the shortest), then
  **256 EU a tick per effect** is drawn from the buffer (a partial payment is drained
  and the tick counts unpaid, the remaining ticks frozen). Every 80 paid ticks each
  effect lands on the players in the inflated box (range 30/50/70/90 by layers) for
  `(9 + 2·layers)·20` ticks, ambient and visible.
- **the surface**: upstream's `ITEM_INPUT`/`ITEM_OUTPUT`/`ENERGY_INPUT` hatches sit in
  the casing layer; this port declares the equivalent on the controller (deviation 35):
  one potion input slot, one bottle output slot, one LV 32,000 FE insert-only buffer,
  no tanks (upstream has none either). The beam's sky test is the pin's `can_see_sky`
  read one above the controller (deviation 36). One LV buffer holds 12 paid ticks at
  256 EU/t — less than the 80-tick application interval upstream's hatch array covers —
  so an in-game application cycle is a full buffer spent to 0 across the boundary, not
  one 80-tick cycle (`80 × 256` EU); the per-tick cost itself is exact and unit-tested.

Every input is carryable at `11cd443` (checked before writing code): the shape is a pure
runtime rule over block reads; the potion is read off the input stack's
`potion_contents.potion` against the generated vanilla table; applying an effect is
`LivingRef::add_effect` (`ActiveEffect`, ambient/visible/icon) to the players the level's
entity query finds in the range box; the beam is a sky read. No `blocked(<symbol>)` was
needed; the hatch blocks, beam renderer/tints, GUI, redstone control, sounds, the
fully-netherite advancement and the item rarity are recorded deviations below, not
absent pin surfaces.

## What slice 15 is (the machine chainer)

`extended_industrialization:machine_chainer` + `…:machine_chainer_relay`, upstream tag
`1.16.5-1.21.1` (`EIMachines.java:372`, `EIBlocks.java:49`, `EIConfig.java:17-34`,
`MachineChainerMachineBlockEntity.java` + the `chainer` component package; verified
against the jar's blockstates/models/loot/overlays/guide — see `FINDINGS.md` slice 15).
The brief's pointer ("run one cycle's FE through the chained machine") assumed the
chainer has a cycle of its own; the artefact re-derives it: the chainer is a **link**,
not a machine with a recipe. Mechanically:

- **the line** (`ChainerLinks.invalidate`): positions 1..=`machineChainerMaxConnections`
  (config default **64**) along the chainer's facing direction (any direction upstream,
  up/down included; here the furnace template's four horizontal facings — deviation 38).
  Relays (`#machine_chainer/relay`) pass with no handler and count as connections; MI
  machines join with whatever handlers they expose; the first other block ends the chain
  quietly. A neighbouring chainer facing along or against the line, or whose chain
  reaches back to this chainer's origin, fails at its position and clears everything.
  This port matches the scan fresh every tick in its runtime rule (the farmers'
  discipline), over this package's own machine blocks (upstream's MI barrels/tanks tag
  is not registered here — deviation 38).
- **the energy handler** (`ChainerEnergyHandler`): per call, at most
  `cableTier.getMaxTransfer() × machineChainerMaxTransferMultiplier` — LV here, so
  256 EU × 3 = **768 EU = 7,680 FE** a tick — distributed into the linked machines'
  buffers, tier-matched (LV: every electric machine this port registers is LV). Upstream
  has no store: a cable's insert goes straight through. Here the declared 32,000 FE
  transit store (one LV buffer) holds what the tick forwards in the same capped amounts
  — deviation 38.
- **items and fluids**: upstream's combined handler exposes every linked machine's slots
  and tanks at the chainer. That half is `blocked(no proxy container/tank handler
  registration)`: at `11cd443` `block_container`/`block_fluids` declare a block's **own**
  block entity's slots and tanks, and `surface.json` has no way to register a handler
  that proxies other block entities' storage. The relay (a plain block, no BE) and the
  rest of the chain are unaffected.

Every input the ported half names is carryable at `11cd443` (checked before writing
code): the scan is a pure runtime rule over block reads; the forwarding goes through
the declared energy capability (`amount`/`capacity`/`insert` in a transaction, as
`drain` uses it); the facing is the block's own state. No `blocked(<symbol>)` was
needed for the energy leg; the item/fluid aggregation above is the one blocked part.

## What slice 16 is (the tesla family)

`extended_industrialization:{tesla_coil,tesla_tower,tesla_receiver,{lv,mv,hv,ev}_tesla_receiver_hatch}`,
upstream tag `1.16.5-1.21.1` (`EIMachines.java:212,399-415`, `EIConfig.java:66-71`,
`TeslaCoilMachineBlockEntity`, `TeslaTowerBlockEntity` + `TeslaTowerShapes`,
`TeslaReceiverMachineBlockEntity`, `TeslaReceiverHatchBlockEntity`, the
`network/` package; verified against the jar's blockstates/models/loot, the
overlay textures, the guide and the `tesla_tower_tier` data map — see
`FINDINGS.md` slice 16):

- **the transmitters**: the coil is LV by default (upstream its voltage
  follows the casing hull in its GUI slot, an MI item this package does not
  register — deviation 39), buffer `30 * 20 * eu` EU = **192,000 FE**,
  insert-only, range **32** (`EIConfig.teslaCoilRange`), passive drain
  `eu / 16` = **2 EU/t (20 FE/t)**, transfer the cable max transfer
  `eu * 8` = **256 EU/t (2,560 FE/t)**. The tower is the jar's five-tier
  multiblock: 17 layers, **212 members** (23 clean-stainless casing at the
  energy-hatch positions, 16 stainless pipe, 129 polished silver casing, 44
  winding blocks), the controller removed at the template origin, decoded
  through `LayeredBuilder` in the runtime rule and matched fresh every tick
  (the farmers' discipline); the winding tier sets transfer/drain/range
  (copper 1,536 EU / 64 EU / 32 … superconductor 6,144,000,000 EU / 16,384 EU
  / 512), and ranges are measured from the top-load source (3 behind the
  facing direction, 14 up). All five windings generate; the copper shape is
  built in game (the farmers' smallest-shape discipline).
- **the receivers**: the single-block receiver (LV here, same casing-slot
  deviation) and the four declared hatches (LV/MV/HV/EV), each its tier's
  `30 * 20 * eu` EU buffer (192,000 / 768,000 / 6,144,000 / 49,152,000 FE).
  A receiver may take energy only at exactly its cable tier and only within
  the transmitter's range on every axis (`TeslaReceiverComponent` voltage
  first, then `TeslaReceiver`'s per-axis test); the transmitter's tick pays
  the drain first (a partial payment is lost, upstream-style) and only a
  full payment transmits, fairly over the same-tier in-range receivers
  (`TransferHelper.distributeLong`'s smallest-room-first fair share; the GUI
  priority -16..16 buckets are not ported).
- **linking**: upstream a receiver joins a transmitter's network only when
  the calibrator names that transmitter's key on it. Here the link **is**
  the range-and-voltage rule (deviation 39): the calibrator item, the
  handheld receiver, the player receiver and the interdimensional upgrade
  are gated on the same unwritable held-stack component.

Every input the ported half names is carryable at `11cd443` (checked before
writing code): the tick scan is a pure runtime rule over block reads and
capability inserts (the chainer's surface), the shape is the farmers' fresh
match, and the buffers are declared capabilities read back through `info` and
drained through the capability. The lethal coil, particle generator, arc
renderer, singing coil, casing hulls, upgrade slot and superconductor hatch
are the gated/deviation parts below, not absent pin surfaces for the ported
leg.

## What slice 17 is (the large configurable chest)

`extended_industrialization:large_configurable_chest`, upstream tag `1.16.5-1.21.1`
(`EIMachines.java:394-397`, `LargeConfigurableChestMachineBlockEntity.java`; verified
against the jar's blockstate/model/loot/crate texture and the tag source — see
`FINDINGS.md` slice 17). The brief's pointer described a per-face routed chest
(input face → storage → output face, a closed face refusing, an unconfigured chest
storing nothing); the artefact is different, and the artefact governed this slice
(the campaign's standing rule): MI's configurable chest at twice the slots, one
pool of 54 `standardIOSlot(true)` stacks — player-insertable, pipe-insertable and
pipe-extractable on **every face alike** (`registerItemApi` ignores the direction),
each slot's pipe insert/extract toggles and adjusted capacity saved with it, and
one output face with an auto-extract toggle for the push tick. Mechanically:

- **the pool** (`LargeConfigurableChestMachineBlockEntity.java:32-41`): 54 slots in
  a 9x6 GUI grid (`SlotPositions` 9,6 at (8,30), background height 180+54), no
  tanks, no buffer (`registerItemApi` only). Here: a 54-slot container, every face
  reaching every slot as both input and output (the static declaration), the menu
  left undeclared (deviation 40).
- **the per-slot config** (`AbstractConfigurableStack` + `ConfigurableItemStack`):
  `pipesInsert`/`pipesExtract` (both on fresh) and `adjCap` (64 fresh, clamped
  0..=64), saved per slot. Here: saved in the block entity's compound
  (`chestBits{i}`/`chestCap{i}`), the insert toggle and capacity enforced through
  `can_place_item` (`MIStorage.insert`'s filter), the extract toggle enforced by
  the port's own tick. The player-lock half is gated (deviation 40).
- **the orientation** (`OrientationComponent.Params(true, true, false)`): facing,
  one output face (default north, upstream set from the placer's view; the
  sneak-wrench sets it to the clicked face) and the `extractItems` toggle. When
  the toggle is on the tick pushes every pipe-extractable stack into the output
  neighbour (`autoExtractItems`, whole inventory, target not full). Here: saved
  (`chestOut`/`chestExtract`), driven by the `chestout` harness command in place
  of the wrench and GUI toggle.

Every input the ported half names is carryable at `11cd443` (checked before writing
code): the container is a static `ModContainer`, the insert refusal is the pin's
`can_place_item` part hook, the push is an `ITEMS` capability insert in a
transaction (the chainer/enderio precedent), and the configuration is saved NBT.
The per-face modes, the capability extract gate and lock-by-item are the blocked
parts below, not absent pin surfaces for the ported leg.

## What slice 19 is (the nano suit and electric tools)

`extended_industrialization:{electric_chainsaw,electric_mining_drill,nano_saber,nano_quantum_saber,ultimate_laser_drill}` and the nine nano suit pieces, upstream tag `1.16.5-1.21.1` (`EIItems.java:72-85`, `ElectricToolItem.java`, `ElectricArmorItem.java`, `item/nanosuit/NanoSuitArmorItem.java` + `ability/*`, `EIArmorMaterials.java`; verified against the jar's item models/textures/lang/recipes — see `FINDINGS.md` slice 19 and `nanosuit-0.1.18/census.log`). Mechanically:

- **the tools** (`ElectricToolItem.Type`): one `ITEM_ENERGY` buffer each at the jar capacity (`60*20*CableTier.getMaxTransfer()` EU: drill/chainsaw/saber 9,830,400 EU = 98,304,000 FE, ultimate 78,643,200 EU = 786,432,000 FE; the quantum saber registers no capability upstream, capacity 0), kept in the stack's `minecraft:custom_data horizon_energy` key (the mininggadgets/powah shape). Every use costs 2048 EU = 20,480 FE: a mined block, a landed hit, a strip/flatten/shear; a 3x3 area mine 6144 EU once; a saber sweep 8192 EU. `hasEnergy` needs a full use stored (the quantum saber always); flat, `getDestroySpeed` is 0 and drops are not correct — here `player_break_speed` writes 0 and `block_drops` clears the drops. Charged and correct (the pin's `is_correct_tool_for_drops` over the content tool rules) the speed is the setting (default 10, clamp 1..10) x10, quartered in 3x3; charged and wrong it is 1. Modes cycle on sneak+use (drill silk->fortune, chainsaw/ultimate silk->fortune+looting, saber looting->beheading) and a charged tool's enchantment reads gain the mode's at max level (`get_enchantment_level` + `enchanted_block_loot`).
- **the suit** (`NanoSuitArmorItem` + `ElectricArmorItem`): capabilities at the jar capacities (default `60*20*MV-max` = 1,228,800 EU = 12,288,000 FE; the gravichestplate's MI override 16,777,216 EU = 167,772,160 FE; quantum pieces declared at 0). Defence is content: NANO/GRAVICHESTPLATE 6 armor / 3 toughness / 0.1 knockback resistance a piece, quantum the jar's empty defence map (0/0/0.1). Below the 1024 EU damage cost a piece is inert — `item_attribute_modifier` clears its modifiers, upstream's flat clear — and at or above it a hit pays 1024 EU (`armor_hurt`). Abilities tick in `player_tick_post` on the worn pieces: night vision 4 EU/t (infinite effect added while providing, removed when not), speed +0.4 and step +1 multiplied-base modifiers through the attribute hook (2 EU/t each), flight through `PlayerAbilities.may_fly` (gravichestplate draining 1024 EU/t while actually flying, quantum flight free) — the creative-flight attribute the jar modifies does not exist in 26.3's registry (deviation 42).
- **the toggles**: activated (3x3 on tools, ability on/off on pieces; tool default off, suit default on), mode and speed setting ride in the same custom_data compound. Upstream sets them by sneak-use (mode — ported in `use_item`), inventory secondary-click (3x3/ability) and a client key packet (speed) — the last two have no pin surface (`blocked(no inventory-click hook)`, `blocked(no client-to-server key action)`) and ride the `toolset` harness command (the chestslot/transformer precedent).

Every input the ported half names is carryable at `11cd443` (checked before writing code, census log): the buffers are declared `ITEM_ENERGY` handlers over the stack's own data (held writes through the slot write the mininggadgets handler proves), mining is `player_break_speed` + `player_destroyed_block` (+ `PlayerRef::destroy_block` for the 3x3 plane, guarded), drops/modes/modifiers are the listen hooks above, and worn reads are `LivingRef::equipment` in the player tick. The travelling sweep entity, MI quantum attributes and dye/rainbow/decorations are the blocked/deviation parts below (deviation 42); the steam chainsaw and robot feeder follow as slice 20.

## What slice 20 is (the steam chainsaw and robot auto feeder)

`extended_industrialization:{steam_chainsaw,robot_auto_feeder,canned_food,tin_can}`, upstream tag `1.16.5-1.21.1` (`EIItems.java:71,87-89`, `SteamChainsawItem.java`, `RobotAutoFeederItem.java`; verified against the jar's item models/textures/lang/recipes and the `curios:shoulders` tag — see `FINDINGS.md` slice 20 and `steamfeeder-0.1.19/census.log`). The brief's pointers ("steam fill through the fluid capability", "robot interaction surface") are corrected by the artefact: there is no steam tank and no robot. Mechanically:

- **the steam chainsaw** (`SteamChainsawItem`): a water charge of `FULL_WATER` **18,000** on the stack (filled by using the saw aimed at still or flowing water; at water 0 the carried tick tops it up from a water-container stack in the inventory holding at least 1,000 mB — upstream never drains that source, and this port extracts the 1,000 mB it fills, the recorded defect fix) and a **fuel store** inside it (one burnable item kind at a time, up to that item's max stack, burn times from the pin's `item_burn_time`). `canUse` is water aboard and (burning, or a stored fuel that would light). The first mine/hit/strip/shear while the fire is out consumes one fuel item and lights its full burn (`useFuel`); while burning it spends **5 burn ticks and 5 water a tick**. Digging while usable is the diamond rate (8) on a correct block, 1 otherwise, 0 unusable; attack damage +7 only while usable; stripping keeps the log's axis. Silk touch is on by default, toggled by sneak+use, and reads as a level-1 silk touch enchantment whenever on. All state rides in the stack's `custom_data` (`ei_steam_*` keys, the fuel's burn ticks cached at insert so the host-less hooks can judge usability).
- **the robot auto feeder** (`RobotAutoFeederItem`): an `ITEM_ENERGY` buffer of `LV maxTransfer × 256` = **65,536 EU = 655,360 FE**. Every 20 game ticks, a carrier at food level **18 or below** holding at least **256 EU** and a canned food in the main inventory is fed one canned food directly (nutrition 2, saturation modifier 0.3 — no eating animation, as upstream), pays exactly 256 EU, and gets the food's tin can back (upstream returns it to the originating container, else the inventory, else a drop; creative carriers get none). Upstream also extracts from Curios mod-slot contents and nested item-handler containers (backpacks); neither is ported (deviation 43) — the main-inventory path is.

Every input the ported half names is carryable at `11cd443` (checked before writing code, census log): the world fill is a server look-ray sample of `level_fluid_state` from the eye position and rotation (the client raycast is client-only); the bucket top-up reads and drains through the stack's `ITEM_FLUIDS` capability; strip/shear/hurt/mine triggers are slice 19's Part methods; break speed, flat drops, silk enchantment and attribute clearing extend slice 19's hooks; the carried ticks are the `inventory_tick` item Part; the feeder's trigger and eat are `player_food` + `player_feed` over `player_inventory_slots`. The fuel GUI click is `blocked(no inventory-click transfer hook)` and rides the `steamfuel` harness command (the `toolset` precedent).

## What slice 21 is (the tesla calibrator and lethal coil)

`extended_industrialization:{tesla_calibrator,lethal_tesla_coil}` plus the linking rule
slice 16 deferred, upstream tag `1.16.5-1.21.1` (`EIItems.java:92`,
`TeslaCalibratorItem.java:36-114`, `EIMachines.java:417-428`,
`LethalTeslaCoilMachineBlockEntity.java`, `LethalTeslaCoilComponent.java`,
`EIConfig.java:77-99`, the jar's `damage_type/tesla.json` — see `FINDINGS.md` slice 21 and
`teslacalibrator-0.1.20/census.log`). The slice-16 gate is re-derived, not inherited:
`UseOnEvent.stack` is `&ItemStack`, but the inventory slot behind the hand is writable from
the use hooks (`hand_place`/`set_held_stack`, slices 19-20 in game), and a content
datapack `damage_type` file registers into the pin's damage catalog (probed in game). So:

- **the calibrator** (`TeslaCalibratorItem`): sneak-use a transmitter (coil or tower)
  writes its network key (`{dimension}@{x},{y},{z}` — the transmitter block's position,
  dimension included) onto the held stack's `custom_data ei_tesla_selected` through its
  inventory slot; plain use on a receiver (single block or any hatch) saves that key on
  the receiver's block entity (`tesla_link`); sneak-use air clears it. Because one click
  reaches both the pin's `use_on` and `use_item`, the clear skips a selection made this
  tick (`ei_tesla_selected_at`) — upstream's consuming `onItemUseFirst`, measured in game
  (the first leg selected and cleared in one click). The hover line names the selection.
- **the link rule**: a receiver feeds only from the transmitter its saved key names —
  link first, then voltage, then per-axis range (upstream's check order). The transmitter
  scan reads each receiver's saved key fresh; the receiver readout resolves its one
  linked transmitter (a key for another dimension, or that block gone, reads `no_link`).
  Fresh receivers are therefore inert until calibrated — slice 16's range-only link is
  superseded (this section and deviation 39).
- **the lethal coil** (`LethalTeslaCoilComponent` at LV): a 192,000 FE insert-only buffer;
  every 20th affordable tick pays 40 FE (eu/8) and hurts every living entity in the ±2 box
  around its centre for 2.0 (eu/16) from `extended_industrialization:tesla`. Players are
  hurt only with its toggle on (default off; the `lethalplayers` harness command is the
  toggle — upstream's configuration panel). The counter is saved on the block entity
  (upstream's is transient), and the hurt carries no fake-player source; the placer
  exclusion, enchantment-module surcharge and kill advancement are not ported (deviation 39).

Every input the ported half names is carryable at `11cd443` (checked before writing code,
gate log): the selection write-back and the receiver merge are slices 19-20's and the
chest's routes, the tick scan is slice 16's, the hurt is `EntityRef::hurt` against the
content-registered damage type. The handheld/player receivers, the offhand placement
link, the interdimensional upgrade and the lethal extras are in deviation 39.

## What slice 22 is (the tesla handheld receiver and player receivers)

`extended_industrialization:tesla_handheld_receiver` plus the mobile player
receivers it creates, upstream tag `1.16.5-1.21.1` (`EIItems.java:93`,
`TeslaHandheldReceiverItem.java:29-62`, `PlayerTeslaReceiver.java:14-92`,
`TeslaNetworkReceiversPlayerMixin.java`, `TeslaReceiver.java:35-53`,
`TeslaNetwork.java:95-176`, tesseract `ChargeInventoryHelper.java:22-36` and
`TransferHelper.java:568-602` — see `FINDINGS.md` slice 22 and
`teslahandheld-0.1.21/census.log`). The slice-21 gate is re-derived, not
inherited, and both correction points matter: selection is **plain** use (no
sneak, upstream's `onItemUseFirst`), and the carrier's inventory charge is
**sequential** fill, not a fair split:

- **the handheld** (`TeslaHandheldReceiverItem`): use on a transmitter (coil
  or tower) writes its network key onto the held stack's `custom_data
  ei_tesla_selected` through its inventory slot (slice 21's route; the
  hover line names the selection), sneak-use air clears it (same-tick guard
  as the calibrator). No energy capability, as upstream.
- **the carrier** (`PlayerTeslaReceiver` + the player-tick mixin): any
  carried handheld naming a network makes its player a mobile receiver of
  that network — one per (player, key). Here the transmitter tick scans
  fresh: `server_players()` in the tick's level, block position from the
  entity position, linked when a carried handheld names the tick's network.
  **No voltage check** (`getCableTier` throws upstream; the inherited check
  is dimension then per-axis range) — dimension by the same-level scan,
  range from the transmitter source, applied in the tick filter upstream's
  `cleanBucket` applies at receive time.
- **the charge**: the player receiver joins the tick's one fair-share pass
  (upstream priority 0, `distributeLong` sorted by simulated room — its
  inventory's total room), and inside the carrier `ChargeInventoryHelper`
  fills armor, then main inventory, then offhand **sequentially** (each item
  up to what remains) through `ITEM_ENERGY` capability inserts at
  `ItemPlace::PlayerSlot` numbers (0..35 main, 100..103 armor, -106
  offhand) — the `toolcharge` route generalized. The readout's fed count
  includes carriers.

Every input is carryable at `11cd443` (checked before writing code, census
log) except the modslot contents: upstream also charges `EIModSlot`
(Curios shoulders) contents, and
`blocked(no mod-slot contents surface in this package)` — no Curios slot type
is registered here (deviation 39, as updated). The offhand placement link
and the interdimensional upgrade remain as recorded in deviation 39.

## What slice 23 is (the canning machine's generated families)

The gate first (`canning-0.1.22/census-verdicts.log`), re-derived from the jar,
the upstream tag `1.16.5-1.21.1` at `f028c60c`, this package's registrations
(77 ids: 53 blocks, 24 standalone items; six tank-only fluids; no bucket item)
and the prepared vanilla 26.3 resources (44 foods with nutrition > 0, five
fluid entries). Upstream's generator (`CanningMachineRecipeType.java:34-151`,
behind the `runtimeGeneratedRecipes.canningMachine` config, default true)
makes two families at 2 EU x 100:

- **canned food**: one row per registry food outside the jar's
  `generated_recipes_blacklist/canning_food` tag (`canned_food` itself and
  `minecraft:ominous_bottle`): `ceil(nutrition/2)` tin cans + 1 food ->
  that many canned food, plus the food's `usingConvertsTo`/crafting-remainder
  item when it has one (at 26.3 the `minecraft:use_remainder` component: the
  four stews/soups give a bowl, the honey bottle a glass bottle).
- **buckets**: one fill+empty pair per unique fluid source outside the
  (empty in the jar) `canning_buckets` blacklist: 1000 mB <-> the fluid's
  bucket item, the empty side its crafting remainder (`minecraft:bucket`
  upstream's fallback).

Carried (49 rows, `tools/gen_canning_recipes.py`, `--check` green): the 44
vanilla foods, EI's mulch (registered here; upstream nutrition 2,
`EIItems.java:100` — the stand-in carries no food component, deviation 23),
and the water/lava bucket pairs. The rows land in the same `RECIPES` table,
so the processing array's canning family runs them too, as upstream's array
runs the placed machine's whole recipe type.

Blocked per row (deviation 44): the nine EI fluids' bucket pairs and this
package's steam pair (`blocked(<fluid>_bucket)` — the bucket items are EI's
upstream but no package registers them here; four of the fluids are not even
declared here), the crystallized-honey canned row
(`blocked(extended_industrialization:crystallized_honey)`), other mods' foods
and fluids as a class, and the steel (steam) canning tier
`EIMachines.java:254` registers beside the electric one.

## What slice 24 is (the steel canning machine)

`extended_industrialization:steel_canning_machine`, upstream tag `1.16.5-1.21.1`
(`EIMachines.java:254-266`: the `canning_machine` builder's `.steel().electric()` on
`SteamMode.BOTH`, two item inputs, two item outputs, two 16-bucket fluid tanks; the jar's
steel blockstate, model (steel casing), loot table and craft/assembler recipes), gated
first (`steamtier-0.1.23/gate.log`):

- **the steam-tier shape** (the composter/brewery precedent, slices 8–9): MI's
  `MachineTier.STEEL` — base and ceiling both 4 EU a tick, paid in mB of steam at
  1 mB = 1 EU from a locked steam slot of 4 buckets ahead of the recipe fluid inputs
  (`FINDINGS.md` slices 8/9, from MI's `MachineTier.java` and
  `SingleBlockCraftingMachines.buildComponent`). Tanks in saved order: steam 4,000 mB
  (tank 0, input only), recipe input 16,000 mB (tank 1), recipe output 16,000 mB
  (tank 2). Two item inputs, two item outputs, every face. No FE buffer is declared.
- **the recipes**: the shared `RECIPES` table — the jar's water and honey pairs and
  slice 23's generated canned-food and bucket rows, all at 2 EU x 100, under the steel
  ceiling of 4, so every carried row runs on this tier as upstream's machine runs its
  whole recipe type. The water filling run is the in-game proof (200 EU = 200 mB of
  steam at 4 EU/t = 50 ticks).
- **the surface**: `info` reads `steam N/4000 mB of extended_industrialization:steam,
  in: ..., out: ..., slots [...]` with `N EU/t`; the `fluid` command fills steam into
  tank 0 and water/honey into tank 1 (through the capability first, the saved-`fluids`
  route where it refuses the mod fluid, as for the steel composter); `fluiddrain`
  reads tank 2; `energy` refuses (no buffer). Every pin surface was gated before
  writing code (`block_fluids`, `declare_fluid`, `BlockEntityPart` and
  `block_container` in the `11cd443` SDK vocab) — no `blocked(<symbol>)` was needed.

Deviation 44's steel-tier clause is closed by this slice; its bucket-item rows stand.

## What slice 25 is (the EI honey bucket pair)

Gate first (`buckets-0.1.24/gate.log`), jar-first from `EIFluids.java:44-56`
(tag `1.16.5-1.21.1` at `f028c60c`): each of the nine EI fluid holders
registers a liquid block and a bucket item (`create()` includes
`holder.block()` and `holder.bucketItem()`, EIFluids.java:73-74; honey alone
carries the explicit bucket tag at :46), and the jar ships the nine bucket
item models, textures and lang keys. The pin surface for a bucket item on a
fluid this package declares is `FluidsRegistrar::declare_world_fluid`
(tank-only `declare_fluid` has no bucket): with `WorldFluid.bucket` true the
pin synthesises the fluid's liquid block (`minecraft:water` template, no
block item), its `flowing_<path>` form and the `<fluid>_bucket` item
(`minecraft:water_bucket` template, `minecraft:bucket` remainder) — the
pin's own `world_fluid_tests` and this campaign's `theurgy` sal-ammoniac
bucket prove the route in game at this pin. Per-fluid verdicts (gate log):
honey, distilled water, manure, composted manure, phosphoric acid,
potassium chloride, potassium hydroxide and npk fertilizer are expressible
by that surface (the last four fluids are not declared here yet);
blazing essence (upstream `isGas` true, EIFluids.java:56) and this package's
steam (MI's steam bucket is in the MI jar) are mechanically expressible too,
with the recorded caveat that `WorldFluid` has no gas form, so either would
flow as a liquid. No part is `blocked(<symbol>)`.

Implemented (minimal subset): honey switches from `declare_fluid` to
`declare_world_fluid("honey", WorldFluid::default())`
(`world_bucket_fluids()` in support), bringing
`extended_industrialization:honey_bucket`; the generated honey fill+empty
bucket pair (1,000 mB, 2 EU x 100) joins the shared `RECIPES` table
(`tools/gen_canning_recipes.py`, 51 generated rows), so the electric
machine, the steel tier and the processing array all run it as upstream's
shared recipe type does. The jar's honey block/bucket lang keys are carried;
no bucket assets are needed (the synthesized item rides the water-bucket
template, as theurgy's does), and the bucket's in-world pour/pickup is the
pin world-fluid bucket's own behaviour, not re-proved here — the proved leg
is the canning pair. The harness `fluid` command now also accepts distilled
water into the electric canning machine's tank (upstream's tank is generic),
which is the wrong-fluid control's fluid. Deviation 44's honey row is
closed; its other bucket rows are reworded from blocked to expressible-but-
deferred (see deviation 44).
The tesla same-click clear guard widened here (calibrator and handheld: a clear within
one tick of the select is the selecting click reaching `use_item` at this pin, not a
genuine sneak-use-air clear) is a pin-delivery race fix, measured in the ladder's red
legs; a genuine clear clicked later still clears (the slice 21/22 legs stay green).

## What slice 26 is (the EI distilled water bucket pair)

Gate first (`bucketfluids-0.1.25/gate.log`), jar-first from `EIFluids.java:55`
(tag `1.16.5-1.21.1` at `f028c60c`; the jar re-read this slice): distilled
water's holder registers a liquid block and a bucket item like honey's, and
the jar ships its bucket model, texture and lang keys (`Distilled Water
Bucket`, block `Distilled Water`). Per-fluid pin verdicts from the gate log:
distilled water, manure, composted manure, phosphoric acid, potassium
chloride, potassium hydroxide and npk fertilizer are expressible by
`declare_world_fluid` (the same surface slice 25 proved for honey);
blazing essence (upstream `isGas` true, EIFluids.java:56) and this package's
steam carry the explicit gas-caveat decision: **excluded this slice,
`blocked(WorldFluid.gas)`** — the bucket item is mechanically expressible,
but `WorldFluid` (tick_delay, drop_off, slope_find_distance,
source_conversion, bucket) has no gas form, so either inclusion now would
fake a gas as a flowing liquid block. No other part is blocked.

Implemented (minimal subset): distilled water switches from `declare_fluid`
to `declare_world_fluid("distilled_water", WorldFluid::default())`
(`world_bucket_fluids()` in support, now `["distilled_water", "honey"]`),
bringing `extended_industrialization:distilled_water_bucket`; the generated
distilled-water fill+empty bucket pair (1,000 mB, 2 EU x 100) joins the
shared `RECIPES` table (`tools/gen_canning_recipes.py`, 53 generated rows),
so the electric machine, the steel tier and the processing array all run it
as upstream's shared recipe type does. The jar's distilled-water block/bucket
lang keys are carried; no bucket assets are needed (the synthesized item
rides the water-bucket template, as honey's does), and the bucket's in-world
pour/pickup is the pin world-fluid bucket's own behaviour, not re-proved
here — the proved leg is the canning pair. Two harness consequences, upstream
tank being generic: the electric canning machine's `fluid` command now also
accepts manure (the bucket legs' wrong-fluid control fluid, since distilled
water carries its pair now; no manure bucket row is carried), and the honey
leg's wrong-fluid control moved from distilled water to manure. Deviation
44's distilled-water row is closed; manure, composted manure and the four
acid/fertilizer rows stay expressible-deferred, and blazing essence/steam
stay `blocked(WorldFluid.gas)` (see deviation 44).

## What slice 27 is (the EI manure and acid/fertilizer bucket pairs)

Gate first (`manureacids-0.1.26/gate.log`), jar-first from
`EIFluids.java:49-54` (tag `1.16.5-1.21.1` at `f028c60c`; the jar re-read
this slice — bucket model, texture and lang for all six fluids, and no steam
bucket in the EI jar): manure, composted manure, phosphoric acid, potassium
chloride, potassium hydroxide and npk fertilizer are all non-gas liquids
upstream whose holders register a liquid block and a bucket item, and the
pin's `declare_world_fluid` (fields tick_delay, drop_off,
slope_find_distance, source_conversion, bucket — default true; no gas field)
brings exactly that. Per-fluid verdicts: the six above **expressible**;
blazing essence (upstream `isGas` true, `EIFluids.java:56`) and this
package's steam stay **excluded, `blocked(WorldFluid.gas)`** — re-grepped
this slice, still no gas form in `WorldFluid`, so either inclusion would
fake a gas as a flowing liquid block. No other part is blocked.

Implemented: manure and composted manure switch from `declare_fluid` to
`declare_world_fluid(..., WorldFluid::default())` and the four
acid/fertilizer fluids are declared the same way (`world_bucket_fluids()` in
support, now the eight non-gas fluids), bringing each one's
`extended_industrialization:<fluid>_bucket`; the six generated fill+empty
bucket pairs (1,000 mB, 2 EU x 100) join the shared `RECIPES` table
(`tools/gen_canning_recipes.py`, 65 generated rows), so the electric
machine, the steel tier and the processing array all run them as upstream's
shared recipe type does. The jar's block/bucket lang keys for the six fluids
are carried; no bucket assets are needed (the synthesized items ride the
water-bucket template, as honey's and distilled water's do), and the
buckets' in-world pour/pickup is the pin world-fluid bucket's own behaviour,
not re-proved here — the proved leg is the manure canning pair (fill, exact
spend, empty back, and the 999 mB insufficient control), with the other five
pairs on the identical generated shape, unit-tested
(`a_manure_bucket_run_takes_1000_mb_and_the_bucket`,
`the_table_holds_the_generated_vanilla_bucket_rows`). Two harness
consequences: the honey and distilled legs' wrong-fluid controls move from
manure (now paired) to blazing essence (still pairless), and the machine
`fluid` command accepts the four acid/fertilizer names. Deviation 44's
manure, composted-manure and acid/fertilizer rows are closed; only
blazing essence and steam remain `blocked(WorldFluid.gas)`.

## What slice 28 is (the crystallized honey food item)

Gate first (`crystallizedhoney-0.1.27/gate.log`), jar-first from
`EIItems.java:102` (upstream tag `1.16.5-1.21.1`, re-read this slice from the
public source; the jar re-read for its model, texture, lang and the two MI
recipes): a plain `Item` with `FoodProperties` nutrition 3, saturation
modifier 0.3 and `fast()`, and no `usingConvertsTo` remainder (contrast
`CANNED_FOOD` directly above it, which converts to the tin can). The jar's
`generated_recipes_blacklist/canning_food` tag lists only `canned_food` and
`minecraft:ominous_bottle`, so upstream's generated row for this food is
tin cans x ceil(3/2) = 2 + 1 crystallized honey -> 2 canned food, no
remainder output, 2 EU x 100. Pin surfaces per part (all expressible):
content item registration (`data/<ns>/horizon/item/<name>.json`, template +
`components` patch in `horizon-mod-package/src/content.rs`, the canned-food
precedent), the `minecraft:food`/`minecraft:consumable` components on the
apple template, the item definition + generated model assets, the jar
texture (byte-identical, as mulch/canned/tin-can here), lang, creative tab,
and the port's `EXTRA_FOODS` generator extension point. `blazing_essence`
and `steam` stay `blocked(WorldFluid.gas)` (no gas form in `WorldFluid`,
deviations 39-43 unchanged).

Implemented (minimal subset): the item is registered with food nutrition 3
and saturation 1.8 (3 x 0.3 x 2) and the fast consumable the canned-food
precedent carries, no use remainder, jar model/texture/lang and a creative
tab entry; `tools/gen_canning_recipes.py` gains the crystallized-honey row
beside mulch (66 generated rows), so the electric machine, the steel tier
and the processing array run it. The item's MI production routes (blast
furnace: 250 mB of `c:honey` -> 3 crystallized honey; macerator: 1 -> 3
sugar) are deferred coverage, not faked: this package carries no MI
blast-furnace or macerator recipe surface for EI rows, and the creative tab
is the entry point. Deviation 44's crystallized row is closed.

## What slice 29 is (the tesla interdimensional upgrade)

Gate first (`teslaupgrade-0.1.28/gate.log`), jar-first from `EIItems.java:95`,
`TeslaTowerUpgradeComponent.java:22-45`, `TeslaTowerBlockEntity.java` (the
component registration, its `onUse` in `useItemOn`, and `onUpgradeUpdate`),
`EIModularSlotPanelSlots.TESLA_TOWER_UPGRADE` (the GUI checker's
upgrade-only predicate), `TeslaTransmitterComponent.isInterdimensional`,
`TeslaReceiverComponent.checkReceiveFrom` (voltage first) and
`TeslaReceiver.checkReceiveFrom` (the interdimensional shortcut returns
SUCCESS before the dimension and range tests), re-read this slice from the
tag `1.16.5-1.21.1` source and the jar (model, 891 B texture, lang, the MI
assembler recipe): the upgrade is a plain stacksTo-1 EPIC item; the tower
holds exactly one stack ("tesla_tower_upgrade_stack") in a GUI slot whose
checker admits only the upgrade; right-clicking the tower with one in hand
copies one into the slot and consumes the hand copy while the slot is empty
(an occupied slot passes the click); while the slot holds the upgrade the
network is interdimensional. The slice-16/21 verdict
`blocked(no tower upgrade-slot surface)` mistook this port's then-current
tower declaration (energy only) for a pin limit: the controller-container
surface slices 11-14 proved (farmers, processing array, beacon — a static
`ModContainer` on the multiblock controller, slots read in the BE tick)
carries the slot, `BlockPart::use_item_on` plus
`BlockEntityRef::set_item_slot` in a transaction carries the consumption,
and `LevelRef::block_entities` (loaded chunks, 64-chunk boxes) carries the
receiver find once range no longer bounds it. Per-part gate verdicts stand
in the gate log; the two parts that stay gated/deferred are the slot's
item-id admission filter (`blocked(no item-id resolution in can_place_item)`
— any stack may enter the slot, only the upgrade counts) and cross-dimension
reception (the transmitter tick scans its own level; `Levels::list_levels`
exists upstream of a probe). Implemented (minimal subset): the item
registered on the stick template (max_stack_size 1, rarity epic, jar
generated model and byte-identical texture, lang, creative tab); the
tower's one-slot container on the controller (`declare_tesla_tower`,
`TowerPart` reads slot 0 fresh); `TowerBlock`'s right-click consumption
(upstream's onUse: empty slot only, one copy from the hand, the hand slot
cleared through its inventory slot when the last copy goes); the
interdimensional flag through `tesla_check` / `tesla_player_check` /
the transmitter tick (voltage still first for block receivers, no voltage
for carriers, as upstream); the interdimensional scan by block-entity
enumeration in chunk-aligned 128x128 tiles over ±512 blocks and the full
level height (the recorded scan bound, deviation 39). The MI assembler
recipe for the item is not carried, as every MI-component recipe here.
Proved in game (see the slice 29 bullet): the far linked receiver inert at
`too_far` without the upgrade, the consumption parsed from the hand, and one
upgraded cycle split exactly. `SELFTEST=teslaupgrade` inverts (`EXIT:1`).

## What slice 30 is (the tesla offhand placement link)

Gate first (`offhandlink-0.1.29/gate.log`), jar-first from
`TeslaCalibratorItem.java:36-57` (tag `1.16.5-1.21.1`, commit `f028c60c`,
re-read this slice; jar sha256 `cd64b296…518e`, 2,254,555 B): upstream's
link at placement is a global `BlockEvent.EntityPlaceEvent` handler at
LOWEST priority — the placing entity is a player, the player's offhand
stack carries the `selected_tesla_network` component (no check of which
item carries it: `TeslaCalibratorItem` writes it on sneak-select at :74
and `TeslaHandheldReceiverItem` at :43), and the placed block entity is a
`TeslaReceiver` (the receiver machine BE and the receiver hatch BE both
implement it as delegates), so the receiver takes the offhand key
(`setNetwork` + sync) with the link-success message. Per-part pin
verdicts (fresh greps in the gate log): the placement notice is
`ItemPart::on_block_placed_by` (server, listen, item scope, keyed by the
placed stack's item id in the SDK dispatch; the event carries the
pre-shrink stack, the placer, the primary position and the final state,
and its doc records that writes made there are not overwritten by the
placement's stack-data application); the offhand read is slice 21's
hand-slot route (`hand_place(player, Hand::Off)` over `ItemPlace`,
proven by the calibrator select/link legs); the receiver test is the
runtime's `tesla_receiver_tier` (receiver LV and the LV/MV/HV/EV hatches
here — the superconductor hatch's block entity is not declared in this
package, deviation 39); the link write is the calibrator use's exact
`merge_data` patch of `tesla_link`. Implemented (minimal subset): one
new placed-by Part (`ReceiverPlacedItem`) attached to the receiver item
and each declared hatch item; the pure rule `tesla_offhand_link` (unit
test `an_offhand_selection_links_a_placed_receiver_only`); no content
change. The hatch replace-swap interaction's own offhand read
(`TeslaReceiverHatchBlockEntity.tryReplaceHatch:248,287-295`) is a
use-on swap of an existing hatch, not a fresh placement, and stays
deferred with deviation 39. Proved in game (see the slice 30 bullet):
the empty-offhand placement control and the offhand-calibrator placement
by hand, parsed readouts in both directions. `SELFTEST=teslaoffhand`
inverts (`EXIT:1`).

## What the cross-dimension gate found (no bump)

Gate first (`crossdim-0.1.29/gate.log`), jar-first from
`TeslaReceiver.java:28-53` and `TeslaReceiverComponent.checkReceiveFrom`
(tag `1.16.5-1.21.1` at `f028c60c`, jar sha256 `cd64b296…18e` re-verified
this slice): voltage first, then the interdimensional shortcut skips the
dimension and range tests, and `TeslaNetwork.receive` calls
`receiver.receiveEnergy` directly on receivers in any dimension. Per-part
pin verdicts at `11cd443` (fresh greps): enumerating the open levels
(`Levels::list_levels`) is expressible; scanning a parked level
(`LevelRef::block_entities` "reads the level in place or parked") and
reading its receivers' tier/link/stored FE (parked BE reads) are
expressible — slice 29's own-level-scan limit is narrowed to the write
half. The FE credit is `blocked(LevelRef::capability)` (the vocab refuses
a level not in place and the game's energy buffers act only there) and
`blocked(BlockEntityRef::merge_data)` (every BE storage write funnels
through the in-place gate and returns Stale parked). A receiver-side
pull and a console `execute in` data merge were considered and rejected
in the gate log (parked tower decrement; mid-tick world swap outside the
command contract). No code changed and no version bumped: the 0.1.29
package is unchanged and re-verified on the full ladder (236 tests,
clippy, fmt, generators, build x2 identical, check/fits, dialect,
verify-package, launcher build, and the default + `SELFTEST=teslaoffhand`
in-game legs). Deviation 39 updated; deviations 40-43 unchanged.

## What slice 31 is (the tesla hatch replace-swap)

Gate first (`hatchswap-0.1.30/gate.log`), jar-first from
`TeslaReceiverHatchBlockEntity.tryReplaceHatch:248-307` (tag `1.16.5-1.21.1`,
commit `f028c60c`, re-read this slice; jar sha256 `cd64b296…518e`, 2,254,555 B):
the swap fires from the hatch block entity's `useItemOn` (after the aesthetic
component, not ported) when the held item in the clicking hand is a hatch
BlockItem of a different cable tier. Server-side it saves the old block entity
(`saveWithoutMetadata` — every component: MI `EnergyComponent`'s stored EU and
`TeslaReceiverComponent`'s `network_key`/`priority`), replaces the block,
drops the old hatch item at the clicked-face neighbour in survival, loads the
saved data onto the new hatch (MI clamps the EU to the new capacity on read;
the receiver component ignores the upgrading flag and always restores the
saved key), and then — main hand only — overwrites the key when the offhand
stack carries a selection (presence only, no item-id check). The receiver
machine's block entity has no swap (its `useItemOn` ends at the aesthetic
component). Per-part pin verdicts (fresh greps in the gate log): the trigger
was gated as `BlockPart::use_item_on` on the hatch blocks and is carried
instead by the global `use_item_on_block` hook at the ItemBeforeBlock phase
(measured: a held BlockItem's vanilla placement consumes the click before
either part is asked, while that phase precedes placement; the
laserbridges route), reading `click.stack`/`click.hand`/`click.pos`/`click.hit.face`; the old
buffer and link read off the block entity's saved compound (slice 21's
route); the replacement is `block_state_id` + `LevelRef::set_block` (the
farmer's plant/remove route) onto the new tier's own declared block-entity
type; the carry writes through `merge_data` (slice 30's exact route); the
offhand selection reads through slice 21's hand-slot route gated on
`Hand::Main`; the drop is `spawn_item_with_motion` at the face neighbour and
the hand decrement the tower-upgrade route, both gated on the player's
`instabuild` ability to mirror upstream's creative-safe drop/consume. One
recorded brief correction (the gate log carries it): the brief's empty-offhand
`no_link` expectation holds only for an unlinked hatch — a linked hatch's key
is carried by the load even with an empty offhand, which is upstream's rule
and what the pure `tesla_hatch_swap` implements. Implemented (minimal subset
in shape, general over the declared tiers): the crate's
`use_item_on_block` hook at the ItemBeforeBlock phase (measured at the pin:
neither the block part nor the item part is reached for a held hatch-item
click — vanilla placement consumes it first — while that phase precedes
placement) and the pure rule; no content change. Swapping into the superconductor tier is
`blocked(ModEnergyBuffer capacity i32 overflow)` (no block entity declared
there, deviation 39). Not ported: the break sound and the priority/aesthetic
carry (no such state in this port, deviation 39). Proved in game (see the
slice 31 bullet): the electrum-tower rig, the offhand overwrite read as
`link success` on the MV tier with the buffer exact, and the empty-offhand
unlinked control inert under power. `SELFTEST=hatchswap` inverts (`EXIT:1`).

## What slice 32 is (the mojangtables gate)

Gate first (`mojangtables-0.1.31/gate.log`), per family at `11cd443`, against the
reviewer's item-4 ruling (MOD-POLICY §3: game data is read at runtime from the
player's files, not shipped). The inventory re-grepped at 0.1.30: canning markers
2565–3922 (86 rows), compost 4420–5031 (122), brewery 5613–7312 (279), furnace
7946–8550 (67), beacon potions 10024–10398 (46 potions). Per-family verdicts, each
cited in the gate log:

- **canning — expressible.** A canned-food row derives from the input food's
  `minecraft:food` component (`Host::item_default_component`: nutrition, then
  `ceil(nutrition/2)` tin cans) and its remainder (`Host::item_crafting_remainder`,
  the pin's one merged remainder). A bucket fill derives from the tank fluid's
  bucket item (`Host::fluid_bucket`); a bucket empty from the filled bucket's stem
  candidate confirmed by that same reverse read (the betteradvancedtooltips
  precedent). The jar blacklist stays EI's own two ids (`CANNED_FOOD_BLACKLIST`,
  the jar tag file — mod data, not Mojang data), and the mulch row stays jar data
  beside the jar's four rows because this package's mulch carries no food component
  (deviation 23). Steam and blazing essence name no bucket, so their rows never
  form — the old `blocked(WorldFluid.gas)` verdict reproduced by derivation.
- **composter — expressible.** `Host::item_compost_chance` resolves each input
  item's chance (the dedicated read, not the raw provider-named component); the
  amount is upstream's `max(1, floor((8/chance)/2))` over it. Any item any loaded
  pack makes compostable now composts here, closing deviation 21.
- **brewery — expressible.** `Host::recipes_of_type("minecraft:brewing")` returns
  the brewing files in force as json snapshots (the pin's loader pushes them with
  `parsed_by_game = false`; there is no brewing `RecipeRule` and no `RecipeInput`
  variant, so they match in mod memory from their json, the documented route).
  The glue caches them (refresh every 40 reads, the actuallyadditions precedent)
  and parses input item+potion, reagent and output item+potion. Datapack-added
  brewing files flow through, closing deviation 24 as stated for datapack files.
- **furnace — expressible.** `Host::recipes_of_type("minecraft:smelting")` returns
  typed snapshots (ingredients with tags expanded, first result, cooking time);
  the glue caches them and matches with `Ingredient::test`, so the three
  tag-ingredient rows the generator excluded now run (deviation 32 amended). MI's
  conversion (2 EU a tick) stays this mod's own rule (`SMELTING_EU`).
- **beacon — blocked.** No surface resolves a named potion's effects at this pin:
  `surface.json` names only brew/splash events, `Host::registry_entry` returns a
  name with no payload, datapack handles read only mod-declared registries, the
  prepared resources carry no potion files, and the pin's potion table is internal
  code. `blocked(no potion-effects read in Host)` — deviation 45.

Mechanics of the migration: the pure runtime gained owned candidate types
(`CanningCandidate`, `CompostCandidate`, `BreweryCandidate`, `BatchCandidate`) the
glue resolves per START from host reads and re-derives by candidate id at PROCESS
(the six `generated:...` id codecs are pure runtime functions, unit-tested). A
candidate run saves its id under the glue's own `genRecipe` key beside the jar
`activeRecipe`; on reload the glue restores it and re-derives the row — a row a
datapack removed resets the run, as upstream resets `usedEnergy` for a lost
recipe. The five generator scripts are deleted with the tables (they regenerated
shipped Mojang data); `gen_casing.py` stays. Two recorded carry-overs: the
processing array's generated-family half is deferred for canning/composter
(its candidate search keeps jar/manager rows; the brewery half is carried at
slice 35; deviation 46 as amended), and the macerator table stays as disclosed MI
jar data (deviation 47).

## What slice 33 is (the lethal coil placer exclusion)

Gate first (`lethalplacer-0.1.32/gate.log`), jar-first from tag
`1.16.5-1.21.1` at `f028c60c` (re-read this slice): MI's
`MachineBlockEntity` registers `PlacedByComponent` (`placedBy.onPlaced(placer)`
sets `placerId` to the player's UUID, null otherwise), which saves the string
key `placer` (`PlacedByComponent.writeNbt/readNbt`). The lethal component's
`canDamageEntity` hurts a player only when its `damagesPlayers` toggle is on
and the player's UUID is not `machine.placedBy.placerId`; non-players hurt
either way, and with no placer recorded every player hurts under the toggle.
The same `placerId` also feeds the fake-player damage source
(`EIDamageTypes.teslaFakePlayer`: `FakePlayerFactory.get(level,
GameProfile(placerId, "Tesla"))`) and the kill-advancement owner lookup.
Per-part pin verdicts at `11cd443` (fresh greps in the gate log): the
placement notice is `ItemPart::on_block_placed_by` (server, listen, item
scope; `placer: Option<PlayerRef>`, `PlayerRef::uuid() -> u128` — slice 30's
surface); the saved-field write is slice 30's `merge_data` string patch and
the read is the lethal tick's existing saved-compound read (`lethal_placer_of`
over `be_str`); the hurt discrimination joins `server_players()` (entity ->
UUID, slice 22's route in the same BE-tick context) to the saved placer UUID
under the pure `lethal_can_hurt` rule. Implemented (minimal subset): one
placed-by Part (`LethalPlacedItem`) on the lethal coil item writing the
canonical UUID string under `placer` (runtime `LETHAL_PLACER_KEY`), the tick
passing the parsed placer UUID into `lethal_hurt`, and a `placer recorded|none`
readout field; unit tests `the_lethal_coil_excludes_its_placer_only_with_the_toggle_on`
and `the_lethal_placer_uuid_string_round_trips`. Gate verdicts for the rest of
deviation 39's lethal half: the fake-player source has a pin surface
(`PlayersServerHost::fake_player(level, uuid, name)` with `entity_hurt`
direct/causing) but is **deferred** — this slice's brief caps the work at the
exclusion, and a bare fake without its enchantment-module held item (no module
state here) or kill pairing is not the same-slice natural subset; the
enchantment-module surcharge is `blocked(no enchantment-module state on the
lethal coil in this package)` (no module slot/state is declared on the coil);
the kill advancement has its trigger surface (`player_trigger_criterion`) and
now its placer prerequisite, and is likewise deferred. Proved in game (see the
slice 33 bullet): the hand-placed placer spared over three hits with the cow
falling 10.0 -> 8.0 -> 6.0 -> 4.0 at exactly 40 FE a hit, parsed at both ends,
and the setblock differential hurt. `SELFTEST=lethal` inverts the placer leg.

## What slice 34 is (the smalllists runtime reads)

Gate first (`smalllists-0.1.33/gate.log`), per list, jar-first from the
licence-cache jar (sha256 `cd64b296…518e`, re-read this slice) and the
prepared 26.3 tag files:

- **`is_farmer_dirt`** (was `src/runtime.rs:2467`, 16 ids): upstream it is not
  code at all — the jar's own data tag
  `data/extended_industrialization/tags/block/farmer_dirt.json` (soul_sand,
  netherrack, `#minecraft:dirt`, `#c:sands`, `#neoforge:villager_farmlands`,
  `#minecraft:nylium`, required-false modded farmlands), consumed by
  `FarmerBlockEntity.ShapeWrapper.complete:288-307,225-230` as the `DIRT`
  member accepting tag blocks or a water fluid state; the jar's guide states
  the disc takes any block with that tag. **Expressible**: the tag ships as
  `data/extended_industrialization/tags/block/farmer_dirt.json` in the 26.3
  dialect (`#c:sands` successor `#minecraft:sand`, which also admits
  suspicious sand — the upstream-faithful gain; `#minecraft:grass_blocks`,
  `#minecraft:mud`, `#minecraft:soul_fire_base_blocks` and explicit farmland
  and water keep the previous list's exact membership) and the glue answers
  membership with `Host::block_in_tag` over the world's merged tags, so
  datapack and mod additions to the tag count exactly as upstream. The pure
  rules take that answer as a parameter (`farmer_shape_matches`'s `is_dirt`
  predicate, `farmer_can_plant`'s `soil_is_dirt`).
- **`stripped_id`** (was `src/runtime.rs:8941`, 23 pairs): upstream delegates
  to vanilla's AxeItem strip map (`ElectricToolItem.java` cutter lines in
  FINDINGS slice 19; the steam saw the same). **Expressible** without a table:
  `minecraft:logs` or `minecraft:bamboo_blocks` membership (runtime tag read)
  plus the `stripped_`-prefixed twin resolving in the registry
  (`Host::block_key`) — the pure rule `tool_strip_result` names the twin only.
  Already-stripped blocks name no twin, and a tagged log with no twin in the
  registry strips nothing, exactly as the table answered.
- **`flattened_id`** (was `src/runtime.rs:9163`, 5 ids): upstream delegates to
  vanilla's ShovelItem flatten map. **Expressible**: the 26.3
  `minecraft:turns_into_dirt_path` tag is vanilla's own flatten membership,
  read at run time, with `minecraft:dirt_path`'s registry existence confirming
  the result (`tool_flatten_result`). The tag also lists plain dirt, which
  vanilla's shovel does not flatten; that one id is excluded in the pure rule,
  and the in-game dirt control parses it inert.

No part is gated: no `blocked(<symbol>)` row comes from these three lists, and
the shipped `src/` greps clean for all three names (the functions are gone,
not renamed). Unit tests: `strip_and_flatten_follow_the_runtime_tag_and_registry_answers`,
`farmer_planting_follows_the_glues_dirt_answer`, and the farmer shape test now
drives both predicate answers (grass tile matching and breaking the shape).

## Hooks declared (SDK, API 0.2)

| Hook (API) | Where | What it does |
|---|---|---|
| `block_entity` (15) | `Machine::block_entity` | The block gets a block entity (type `…:electric_canning_machine_block_entity`). |
| `block_entity_ticks` (15) | `Machine::block_entity_ticks` | It ticks on the server. |
| `block_entity_container` (16) | `Registrar::block_container` | Two input slots, two output slots. |
| `block_entity_fluids` (54) | `Registrar::block_fluids` | The two 16,000 mB tanks. |
| `block_entity_energy` (142) | `Registrar::block_energy` | The 32,000 FE buffer (slice 1), the tier's buffer on each panel (slice 2). |
| `block_entity_tick` (17) | `Machine::block_entity_tick`, `support::PanelPart` | One tick of the machine / of a panel. |
| `register_commands` (8) | `register_commands` | `/extended_industrialization info\|energy\|fluid\|drain`. |
| `perform_command` (8) | `run_mod_command` | The command bodies. |
| `component_types` (74) | `Mod::component_types` | `extended_industrialization:photovoltaic_cell` and `…:solar_ticks`, the two data component types the cell items set in their content files. |
| `block_use_item_on` (`use_item_on`, v1) | `BoilerBlock::use_item_on` | A boiler's axe right-click: resets its calcification and consumes the click. |
| `block_entity_fluids` (54) | `declare_boiler` | The boiler's two tier-sized tanks (slice 3). |
| `FluidsRegistrar::declare_fluid` (registration, not a hook) | `declare` | `extended_industrialization:steam` (the boilers' output) and the other declared tank-only fluids in this namespace (manure, composted manure, blazing essence); distilled water (slice 4) and honey (slice 5) began here and moved to world fluids in slices 26/25. |
| `FluidsRegistrar::declare_world_fluid` (registration, not a hook) | `declare`, `world_bucket_fluids` | `extended_industrialization:honey` as a world fluid (slice 25), `…:distilled_water` (slice 26), and manure, composted manure and the four acid/fertilizer fluids (slice 27): the pin brings each one's liquid block, flowing form and `…:<fluid>_bucket` item; steam and blazing essence stay tank-only. |
| `block_entity_fluids` (54) | `declare_extractor` | The extractor's one 32,000 mB honey tank, output only (slice 6). |
| `block_entity_energy` (142) | `declare_extractor` | The extractor's 32,000 FE insert-only buffer (slice 6). |
| `block_entity_tick` (17) | `ExtractorPart::block_entity_tick` | One pumping tick: pay 4 EU with a hive in front, harvest at 100 (slice 6). |
| `block_entity_fluids` (54) | `declare_steel_extractor` | The steel extractor's two 16,000 mB tanks: steam input, honey output (slice 7). |
| `block_entity_tick` (17) | `SteelExtractorPart::block_entity_tick` | One pumping tick: pay 2 mB of steam with a hive in front, harvest at 100 (slice 7). No energy capability is declared for this block. |
| `FluidsRegistrar::declare_fluid` (registration, not a hook) | `declare` | `extended_industrialization:manure` and `…:composted_manure` (slice 8), the composter's tank-only fluids, alongside steam, distilled water and honey. |
| `block_entity_fluids` (54) | `declare_composter` | The composter tiers' tanks: steam slot + 16-bucket manure input + 16-bucket composted-manure output on bronze/steel; the recipe pair on electric (slice 8). |
| `block_entity_container` (16) | `declare_composter` | The composter's two input and two output slots (slice 8). |
| `block_entity_energy` (142) | `declare_composter` | The electric composter's 32,000 FE insert-only buffer; the steam tiers declare none (slice 8). |
| `block_entity_tick` (17) | `ComposterPart::block_entity_tick` | One `CrafterComponent` tick at the tier's rate: FE on electric, mB of steam out of tank 0 on bronze/steel (slice 8). |
| `FluidsRegistrar::declare_fluid` (registration, not a hook) | `declare` | `extended_industrialization:blazing_essence` (slice 9), the brewery's tank-only fluid, alongside steam, distilled water, honey, manure and composted manure. |
| `block_entity_fluids` (54) | `declare_brewery` | The brewery tiers' tanks: steam slot + 32-bucket blazing-essence input on steel; the essence tank alone on electric; no fluid output (slice 9). |
| `block_entity_container` (16) | `declare_brewery` | The brewery's three input and three output slots (slice 9). |
| `block_entity_energy` (142) | `declare_brewery` | The electric brewery's 32,000 FE insert-only buffer; the steel tier declares none (slice 9). |
| `block_entity_tick` (17) | `BreweryPart::block_entity_tick` | One `CrafterComponent` tick at the tier's rate: FE on electric, mB of steam out of tank 0 on steel (slice 9). |
| `block_entity_fluids` (54) | `declare_steel_canning` | The steel canning machine's tanks: locked 4,000 mB steam input (tank 0), 16-bucket recipe input (tank 1), 16-bucket recipe output (tank 2); no energy buffer is declared (slice 24). |
| `block_entity_container` (16) | `declare_steel_canning` | The steel canning machine's two input and two output slots (slice 24). |
| `block_entity_tick` (17) | `SteelCanningPart::block_entity_tick` | One `CrafterComponent` tick at the steel tier's fixed 4 EU/t, paid in mB of steam out of tank 0 (slice 24). |
| `block_entity_fluids` (54) | `declare_waste_collector` | The waste tiers' tanks: locked steam input + manure output (8 buckets bronze, 16 steel); the 32-bucket manure tank alone on electric. No fluid declaration needed — `manure` is slice 8's (slice 10). |
| `block_entity_energy` (142) | `declare_waste_collector` | The electric collector's 32,000 FE insert-only buffer; the steam tiers declare none (slice 10). |
| `block_entity_tick` (17) | `WastePart::block_entity_tick` | One pumping tick: pay the tier's euCost with an animal over the machine, harvest at 300 (slice 10). |
| `block_entity_container` (16) | `declare_farmer` | The farmers' two input and two output slots on the controller (slice 11). |
| `block_entity_fluids` (54) | `declare_farmer` | The farmers' tanks: locked steam input ahead of water on steam (16 buckets each), the water tank alone on electric; inputs only (slice 11). |
| `block_entity_energy` (142) | `declare_farmer` | The electric farmer's 32,000 FE insert-only buffer; the steam tier declares none (slice 11). |
| `block_entity_tick` (17) | `FarmerPart::block_entity_tick` | One farmer tick: match the shape fresh, pay the tier's EU, run harvesting/planting on their intervals (slice 11). |
| `block_entity_container` (16) | `declare_batch` | The batch machines' two input and two output slots on the controller (slice 12). |
| `block_entity_fluids` (54) | `declare_batch` | The steam tiers' one locked steam input tank (16 buckets); the electric tiers declare none (slice 12). |
| `block_entity_energy` (142) | `declare_batch` | The electric tiers' LV 32,000 FE insert-only buffer; the steam tiers declare none (slice 12). |
| `block_entity_tick` (17) | `BatchPart::block_entity_tick` | One multiplied tick: match the shape fresh (the index picks the coil tier), then the batch run at the transformed total (slice 12). |
| `block_entity_container` (16) | `declare_array` | The processing array's two recipe inputs, two outputs and machine slot 4 on the controller (slice 13). |
| `block_entity_fluids` (54) | `declare_array` | The array's 16,000 mB recipe-input and recipe-output tanks (slice 13). |
| `block_entity_energy` (142) | `declare_array` | The array's LV 32,000 FE insert-only buffer (slice 13). |
| `block_entity_tick` (17) | `ArrayPart::block_entity_tick` | One array tick: match the shape fresh, read the placed machine from slot 4, then the multiplied run at `processingArrayEU` 1.0 (slice 13). |
| `block_entity_container` (16) | `declare_beacon` | The beacon's potion input slot and bottle output slot on the controller (slice 14). |
| `block_entity_energy` (142) | `declare_beacon` | The beacon's LV 32,000 FE insert-only buffer (slice 14). |
| `block_entity_tick` (17) | `BeaconPart::block_entity_tick` | One beacon tick: match the pyramid fresh, read the sky for the beam, consume the potion, pay 256 EU per effect, apply every 80 (slice 14). |
| `block_entity_energy` (142) | `declare_chainer` | The chainer's 32,000 FE transit store, insert/extract capped per call at 7,680 FE (3x LV transfer) on every face (slice 15). No container and no tanks are declared. |
| `block_entity_tick` (17) | `ChainerPart::block_entity_tick` | One chainer tick: scan the facing line fresh (relays pass, ≤64), forward the store's capped share into each linked electric machine's buffer through the energy capability (slice 15). |
| `block_entity_energy` (142) | `declare_tesla_coil` | The coil's 192,000 FE insert-only buffer (600 * LV eu); no container, no tanks (slice 16). |
| `block_entity_tick` (17) | `CoilPart::block_entity_tick` | One coil tick: pay 20 FE drain, then transmit up to 2,560 FE fairly over the same-tier receivers in the 32-cube (slice 16). |
| `block_entity_energy` (142) | `declare_tesla_tower` | The tower controller's declared 192,000 FE insert-only buffer in place of the shape's energy hatches (deviation 39) (slice 16). |
| `block_entity_container` (16) | `declare_tesla_tower` | The tower's one upgrade slot on the controller (slice 29; deviation 39 for the admission filter). |
| `on_block_placed_by` (item Part) | `ReceiverPlacedItem` on the receiver and hatch items | A hand placement with a selected network in the placer's offhand writes that key onto the fresh receiver block entity (slice 30). |
| `use_item_on` (block Part) | `TowerBlock` | Right-click with the interdimensional upgrade consumes one copy from the hand into the empty upgrade slot (slice 29). |
| `use_item_on_block` (global hook, ItemBeforeBlock phase) | `Mod::use_item_on_block` + `hatch_swap_click` (swap gated to hatches) | Right-click a hatch with another tier's hatch item swaps the block in place, carrying the clamped buffer and the saved key (overwritten by a main-hand click's offhand selection); the old item drops and the held item decrements in survival (slice 31). |
| `block_entity_tick` (17) | `TowerPart::block_entity_tick` | One tower tick: match the 212-block shape fresh, then drain/transmit at the matched winding tier's limits from the top-load source (slice 16). |
| `block_entity_energy` (142) | `declare_tesla_receiver` / `declare_tesla_hatch` | The receiver's 192,000 FE in/out buffer and each hatch's tier buffer (600 * tier eu FE, insert-only); the superconductor hatch is not declared (i32 capacity overflow, deviation 39) (slice 16). |
| `block_entity_tick` (17) | `ReceiverPart::block_entity_tick` | A receiver/hatch tick: no state change (the declared capability is the automation path; upstream's active flag and output-face auto-output are not ported) (slice 16). |
| `block_entity_energy` (142) | `declare_lethal_coil` | The lethal coil's 192,000 FE insert-only buffer (slice 21). |
| `block_entity_tick` (17) | `LethalPart::block_entity_tick` | One lethal tick: the paid-tick rule (40 FE and a 2.0 tesla hit every 20 affordable ticks in the ±2 box; players only with the toggle on) (slice 21). |
| `use_on` / `use_item` / `tooltip` (item Part) | `CalibratorItem` | Sneak-use a transmitter selects its network key onto the stack, plain use on a receiver saves the key on it, sneak-use air clears (later ticks only), the hover line names the selection (slice 21). |
| `use_on` / `use_item` / `tooltip` (item Part) | `HandheldItem` | Plain use on a transmitter selects its network key onto the stack (no sneak, upstream's `onItemUseFirst`), sneak-use air clears (later ticks only), the hover line names the selection; the carrier scan/charge rides the transmitter tick (slice 22). |
| `block_entity_container` (16) | `declare_chest` | The chest's 54 slots, every face reaching every slot as input and output (slice 17). No tanks and no energy buffer are declared (upstream registers the item API alone). |
| `block_entity_tick` (17) | `ChestPart::block_entity_tick` | One chest tick: size the 54 slots once, then, with auto-extract on, push every pipe-extractable slot's stack into the output neighbour through its item capability (slice 17). |
| `can_place_item` (v1) | `ChestPart::can_place_item` | The per-slot insert gate upstream's `MIStorage` applies: `pipesInsert` off, or a slot already holding its adjusted capacity, refuses the capability/hopper insert (slice 17). |
| `item_energy` (capability) | `declare_electric` | Each electric tool's and suit piece's `ITEM_ENERGY` buffer at the jar capacity (quantum saber none, quantum pieces 0), kept in the stack's `custom_data horizon_energy` (slice 19). |
| `use_item` / `use_on` / `hurt_enemy` / `item_interact_mob` (item Part) | `ElectricItem` | Sneak mode cycle and saber sweep, axe strip / shovel flatten for 2048 EU, the hit cost, and sheep shearing by NBT (slice 19). |
| `player_break_speed` (cancel) | `electric_break_speed` | A held tool's dig speed: 0 flat, setting x10 charged-correct (quartered in 3x3), 1 charged-wrong (slice 19). |
| `player_destroyed_block` (listen) | `electric_destroyed_block` | The per-block mine cost (area price once in 3x3, the plane broken under a guard) (slice 19). |
| `block_drops` (cancel) | `electric_block_drops` | A flat tool's break drops nothing and awards no experience (slice 19). |
| `get_enchantment_level` / `enchanted_block_loot` (listen) | `electric_enchantment_level` / `electric_enchanted_loot` | A charged tool's mode enchantments at max level (slice 19). |
| `item_attribute_modifier` (listen) | `electric_attribute_modifiers` | Flat tools/pieces grant no modifiers; charged speed/step pieces take their ability modifiers (slice 19). |
| `armor_hurt` (cancel) | `electric_armor_hurt` | A charged worn piece pays its 1024 EU damage cost per hit (slice 19). |
| `player_tick_post` (listen) | `worn_suit_tick` | Worn abilities: night vision on/off, speed/step/flight drains, flight granted through abilities (slice 19). |
| `item_bar` / `tooltip` (item Part, client) | `ElectricItem` | The red charge bar and FE/mode tooltip lines (slice 19). |
| `use_item` / `use_on` / `hurt_enemy` / `item_interact_mob` / `inventory_tick` / `tooltip` (item Part) | `SteamItem` | Sneak silk toggle and look-ray water fill, log stripping, the fuel-lighting hit/shear, and the 5-a-tick burn/water drain with bucket auto-fill (slice 20). |
| `item_energy` (capability) | `declare_steamfeeder` | The robot auto feeder's 655,360 FE buffer (slice 20). The steam chainsaw declares none, as upstream. |
| `inventory_tick` / `item_bar` / `tooltip` (item Part) | `FeederItem` | The 20-tick feed (hunger ≤ 18, one canned food, 256 EU, tin can back), the red charge bar and FE tooltip (slice 20). |
| `player_break_speed` / `player_destroyed_block` / `block_drops` / `get_enchantment_level` / `item_attribute_modifier` (extended) | `electric_break_speed` & friends | The steam chainsaw's usable-gated dig (8 correct / 1 / 0), its mine-lighting, flat no-drops, silk-on enchantment and flat attribute clearing (slice 20, sharing slice 19's hooks). |

**Every hook/registration call above is stamped at `11cd443`; no unstamped hook, no guessed API.** Every capability is a
real one: the e2e reaches the slots with vanilla's `/item replace block … container.N`, the tank
with a command that inserts **through `LEVEL.capability(…, FLUIDS, …)`**, the buffer is what
`native_energy_insert`/`native_move_energy` fill, and a panel's buffer is **drained through
`LEVEL.capability(…, ENERGY, …)`** on the side the drain command names.

## Commands (readout + harness controls)

```
/extended_industrialization info <x> <y> <z>
extended_industrialization:electric_canning_machine at 0,100,0: 30000/32000 FE (3000 EU), in: 650 mB of minecraft:water, out: empty, slots [0=empty, 1=empty, 2=minecraft:potion(minecraft:water) x1, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=249
extended_industrialization:lv_solar_panel at 4,100,0: 17920/32000 FE (1792 EU), cell extended_industrialization:lv_photovoltaic_cell (lv) 11944/12000 left, 32 EU/t, match yes, water empty, sunlight 6140 sky yes no rain, no storm, rate 320 FE/t, t=634
/extended_industrialization energy <amount> <x> <y> <z>   (operator level 2)
Energy set to 32000 FE.
/extended_industrialization fluid <amount> <x> <y> <z> <water|distilled_water|honey>   (operator level 2, fills tank 0 through the fluid capability; a declared mod fluid falls back to the saved-fluids compound where the capability refuses it)
Inserted 1000 mB of minecraft:water into tank 0.
Inserted 4000 mB of extended_industrialization:distilled_water into tank 0.
Inserted 1000 mB of extended_industrialization:honey into tank 0.
/extended_industrialization drain <amount> <x> <y> <z> <face>   (operator level 2, drains through the energy capability)
Extracted 5000 FE.
That block has no energy on its up face; nothing was extracted.
/extended_industrialization fluiddrain <amount> <x> <y> <z> <face>   (operator level 2, the fluid capability)
Extracted 320 mB of extended_industrialization:steam from tank 1.
/extended_industrialization calcify <ticks> <x> <y> <z>   (operator level 2, the harness control)
Calcification set to 324000 ticks.
/extended_industrialization chestslot <slot> <x> <y> <z> <open|insert|extract|closed|cap:N>   (operator level 2, the chest's per-slot harness surface)
Chest slot 0 set to closed.
/extended_industrialization chestout <x> <y> <z> <face> <on|off>   (operator level 2, the output face + auto-extract toggle)
Chest output set to east, extract yes.
/extended_industrialization itemput <amount> <x> <y> <z> <face> <item>   (operator level 2, inserts through the ITEMS capability)
Inserted 5 of minecraft:cobblestone through the west face.
/extended_industrialization itemtake <amount> <x> <y> <z> <face> <item>   (operator level 2, extracts through the ITEMS capability)
/extended_industrialization tool   (the held electric tool's readout: FE/capacity, mode, speed, area toggle)
/extended_industrialization toolcharge <amount>   (operator level 2, sets the held item's FE through its ITEM_ENERGY capability)
Tool energy set to 40960 FE.
/extended_industrialization toolset <mode|speed|area|on> <value>   (operator level 2, the held tool's mode/speed/toggles — upstream's sneak-use, key packet and inventory click)
/extended_industrialization suit   (every worn piece: FE/capacity, ability, toggle, parsed protection, then may_fly)
/extended_industrialization suitcharge <head|chest|legs|feet> <amount>   (operator level 2, sets a worn piece's FE through its ITEM_ENERGY capability)
Suit head energy set to 40960 FE.
/extended_industrialization steam   (the held steam chainsaw's readout: water, burn ticks, fuel store, silk state, usable)
/extended_industrialization steamfill <amount>   (operator level 2, the harness water control; the gameplay fill is use-on-water)
/extended_industrialization steamfuel <item> <count>   (operator level 2, inserts burnable fuel into the held chainsaw — upstream's inventory-click container insert)
/extended_industrialization feeder   (the carried robot auto feeder's readout: FE, the player's food level)
/extended_industrialization feedercharge <amount>   (operator level 2, sets the carried feeder's FE through its ITEM_ENERGY capability)
/extended_industrialization setfood <level>   (operator level 2, the harness hunger control the feeder reads)
/extended_industrialization lethalplayers <x> <y> <z> <on|off>   (operator level 2, the lethal coil's damages-players toggle — upstream's configuration panel)
Extracted 5 of minecraft:cobblestone through the west face.
```

A boiler's own readout, from the slice-3 run:

```
extended_industrialization:bronze_solar_boiler at 4,100,1: water 3998 mB of minecraft:water, steam 32/8000 mB of extended_industrialization:steam, sunlight 6077 sky yes no rain, no storm, rate 4 mB/t, calcification 0% (efficiency 100%), active yes, t=1277
extended_industrialization:bronze_solar_boiler at 4,100,1: … rate 2 mB/t, calcification 50% (efficiency 66%), active yes, t=1494
```

`t=` is the world game time, so a read can tell a fresh reply from a stale one. `energy`, `fluid`,
`drain`, `fluiddrain`, `calcify`, `chestslot`, `chestout`, `itemput` and `itemtake` are harness
controls, not upstream gameplay (upstream has a GUI instead); `fluid`, `drain`, `fluiddrain`,
`itemput` and `itemtake` are deliberately **capability clients**, so they fail if the block does
not publish that capability on the named side. `chestslot`/`chestout` are the GUI-less surface
for the chest's per-slot toggles and output toggle (upstream's slot-config buttons and
sneak-wrench); `itemput`'s item word takes a bare name or a full id (`cobblestone` is
`minecraft:cobblestone`). `calcify` exists because the real
curve takes six hours; the reset it is paired with (the axe) is the gameplay path.

## Content (`.hmod`)

`assets/` and `data/` carry the four blocks (the canning machine and the three panels), the three
photovoltaic cell items, a creative tab, the blockstates, the port-authored block models, the item
models and 26.3 item definitions, the lang keys, the 26.3 self-drop loot tables (the **singular
typed** condition), the `mineable/pickaxe` and `needs_stone_tool` tags, and the textures: the
canning machine's four overlays and the three panels' `overlay_top`/`overlay_side` pairs plus the
three `*_photovoltaic_cell` item textures, all the jar's own (MIT, byte-identical), and four
port-authored casing plates (LV/MV/HV for the panels, LV for the machine —
[`tools/gen_casing.py`](tools/gen_casing.py), `--check` reproduces all four).

Slice 3 adds the two boilers: their blockstates, port-authored models (the jar's `machine` loader
composites MI casings this package cannot name, so each is a plain cube with the jar's `front` and
`top` overlays as thin outer quads), item models and definitions, block data (iron-block template,
hardness 4.0, resistance 6.0, the right tool), the two **26.3-shaped self-drop loot tables**,
creative-tab entries and tags, and the jar's own five overlay files
(`machines/solar_boiler/overlay_{front,front_active,top,top_active}.png` and the active front's
`.mcmeta`, **1,962 B, byte-identical** — MIT). Two new casing plates, `bricked_bronze` and
`bricked_steel`, are port-authored and regenerable with
[`tools/gen_casing.py`](tools/gen_casing.py) `--check` (five plates now, all match).

Slice 2 adds `data/extended_industrialization/horizon/item/{lv,mv,hv}_photovoltaic_cell.json`: the
`minecraft:stick` template at one per stack, with the registered
`extended_industrialization:photovoltaic_cell` component carrying the jar's numbers and
`…:solar_ticks` at 0. The panel and cell **recipes are not carried**: they name MI's
`analog_circuit`, `basic_machine_hull`, `motor`, `tin_cable`, `fluid_pipes`, `rubber_sheet` and
`c:plates/silver`, none of which this campaign's MI port registers, so a carried recipe would drop
at load. Blocks and cells are obtainable from the creative tab.

Slice 6 adds the extractor: its block data on the `minecraft:furnace` template (hardness 4.0,
resistance 6.0, right tool — the template is what carries the `facing` property the rule reads),
blockstate, a port-authored block model (the LV casing cube with the jar's `honey_extractor`
front/side overlays as thin outer quads; the jar's own `overlay_front{,_active}` and
`overlay_side{,_active}` textures, **1,083 B, byte-identical** — MIT), item model and definition,
the 26.3-shaped self-drop loot table, creative-tab entry, lang keys, and the block's entry in the
`mineable/pickaxe` and `needs_stone_tool` tags. Its craft/assembler recipes are **not carried**:
they name `modern_industrialization:analog_circuit`, `basic_machine_hull`, `pump`, `tin_rotor`,
`tin_cable` and `c:glass_blocks`, none of which this campaign's MI port registers.

Slice 7 adds the steel extractor the same way: furnace-template block data, blockstate, a
port-authored block model (a new **steel casing plate** — sixth palette in
[`tools/gen_casing.py`](tools/gen_casing.py), `--check` reproduces all six — with the same jar
`honey_extractor` overlays), item model and definition, the 26.3-shaped self-drop loot table,
creative-tab entry, lang keys, and both tag entries. Its craft/assembler recipes are **not
carried**: they name `modern_industrialization:steel_machine_casing`, `fluid_pipes`,
`c:rods/bronze`, `steel_tank` and `bronze_rotor`, none of which this campaign's MI port registers.

Slice 8 adds the three composters the same way: iron-block-template block data, blockstates,
port-authored block models (tier casing cubes — a new **bronze casing plate**, seventh palette in
[`tools/gen_casing.py`](tools/gen_casing.py), `--check` reproduces all seven — with the jar's
`composter` front and top overlays as thin outer quads; the jar's four overlay files and the
top-active `.mcmeta`, **2,466 B, byte-identical** — MIT), item models and definitions, the
26.3-shaped self-drop loot tables, creative-tab entries, lang keys, and both tag entries. It also
adds the `mulch` item (stick template, the jar's item texture byte-identical). The composters'
craft/assembler/packer/unpacker recipes are **not carried**: they name
`modern_industrialization:bronze_machine_casing`, `copper_gear`, `bronze_barrel`,
`modern_industrialization:fluid_pipes`, `analog_circuit`, `basic_machine_hull`, `motor`, `pump`,
`tin_cable` and `steel_upgrade`, none of which this campaign's MI port registers; the mixer
recipe for mulch names `modern_industrialization:wood_pulp`, likewise not carried.

Slice 9 adds the two breweries the same way: iron-block-template block data, blockstates,
port-authored block models (tier casing cubes — steel and LV plates — with the jar's
`brewery` front and side overlays as thin outer quads; the jar's four overlay files,
**1,008 B, byte-identical** — MIT), item models and definitions, the 26.3-shaped self-drop
loot tables, creative-tab entries, lang keys, and both tag entries. The breweries' craft and
assembler recipes are **not carried**: they name `modern_industrialization:pump`,
`analog_circuit`, `tin_rotor`, `basic_machine_hull`, `steel_machine_casing`, `steel_tank`,
`bronze_rotor` and `modern_industrialization:fluid_pipes`, none of which this campaign's MI
port registers. The blast-furnace blazing-essence recipe (1 blaze powder → 20 mB essence) is
likewise not carried: it is an MI blast-furnace recipe, and the essence enters here through
the tank capability like every other declared fluid.

Slice 10 adds the three waste collectors the same way: iron-block-template block data,
blockstates, port-authored block models (tier casing cubes with the jar's `waste_collector`
top overlay as a thin outer quad on the up face; the jar's two overlay files, **604 B,
byte-identical** — MIT), item models and definitions, the 26.3-shaped self-drop loot tables,
creative-tab entries, lang keys, and both tag entries. The collectors' craft/assembler/
packer/unpacker recipes are **not carried**: they name `modern_industrialization:fluid_pipes`,
`copper_rotor`, `bronze_machine_casing`, `pump`, `tin_rotor`, `basic_machine_hull`, `tin_cable`
and `steel_upgrade`, none of which this campaign's MI port registers.

Slice 11 adds the two farmers and their four casing blocks the same way: furnace-template
controller block data (so `facing` names the shape's rotation), iron-block-template casings,
port-authored block models (bricked-bronze / steel casing cubes with the jar's `farmer` front
and top overlays as thin outer quads; the jar's four overlay files, **1,418 B,
byte-identical** — MIT), blockstates, item models and definitions, the 26.3-shaped self-drop
loot tables, creative-tab entries, lang keys, and both tag entries. The farmers' and casings'
craft/assembler recipes are **not carried**: they name MI components (`robot_arm`,
`large_motor`, `large_pump`, `analog_circuit`, `motor`, `steel_combine`,
`bronze_machine_casing_pipe`, `steel_plate`, `c:glass_blocks`-kin), none of which this
campaign's MI port registers; the creative tab is the entry point. The `farmer_dirt`,
`farmer_plantable` and `farmer_voidable` tag sets are mirrored as runtime tables
(`is_farmer_dirt`, `farmer_plantable`, `farmer_voidable`) rather than carried as data tags,
because the tick reads membership through the runtime, not the data pack (deviation 27).
**Superseded for `farmer_dirt` at 0.1.33 (slice 34):** that tag now ships as the data file
`data/extended_industrialization/tags/block/farmer_dirt.json` and membership reads through
`block_in_tag` at run time; `farmer_plantable`/`farmer_voidable` stay mirrored tables (EI's own
tag data, outside slice 34's three-list scope).

Slice 12 adds the four batch controllers and their five casing/coil blocks the same way:
furnace-template controller block data (so `facing` names the shape's rotation),
iron-block-template casings and coils, port-authored block models (casing cubes with the
jar's `large_furnace` / `large_macerator` front overlays as thin outer quads; the jar's
overlay files, **1,872 B, byte-identical** — MIT), blockstates, item models and
definitions, the 26.3-shaped self-drop loot tables, creative-tab entries, lang keys, and
both tag entries. The casing/coil textures are the MI jar's own (CC0 assets: fire clay
bricks 215 B, heatproof casing 630 B, the two coil sides 901 / 825 B) with EI's steel
plated bricks (7,322 B, MIT); the coil cubes use the side texture on every face. The
controllers' and casings' craft/assembler recipes are **not carried**: they name MI
components, none of which this campaign's MI port registers; the creative tab is the
entry point.

Slice 13 adds the processing array and its two casing blocks the same way: furnace-template
controller block data (so `facing` names the shape's rotation), iron-block-template casings,
port-authored block models (casing cubes with the jar's `processing_array` front overlay as
thin outer quads; the jar's two overlay files, **648 B, byte-identical** — MIT), blockstates,
item models and definitions, the 26.3-shaped self-drop loot tables, creative-tab entries,
lang keys, and both tag entries. The casing textures are the MI jar's own (clean stainless
steel machine casing 836 B, stainless steel machine casing pipe 879 B — hashes verified
against `Modern-Industrialization-2.5.12.jar`); the coil-free casing cubes use them on every
face. The array's and casings' craft/assembler recipes are **not carried**: they name MI
components (`robot_arm`, `digital_circuit`, `assembler`, `clean_stainless_steel_machine_casing`
in MI's namespace), none of which this campaign's MI port registers; the creative tab is the
entry point.

Slice 14 adds the electric beacon the same way: furnace-template controller block data at
light 15 with occlusion off (upstream's `lightLevel 15` / `noOcclusion`; the shape is
centred and square, so no facing is read), a port-authored block model recreating the jar's
three elements (glass shell referencing the vanilla glass texture, the steel base on this
package's steel casing texture, the inner cube on the jar's own `electric_beacon` texture —
**302 B, byte-identical** — MIT), blockstate, item model and definition, the 26.3-shaped
self-drop loot table (the jar's carries the 1.21.1 plural condition, repaired as every
earlier table here), creative-tab entry, lang keys, and both tag entries. Its craft and
assembler recipes are **not carried**: they name MI components (`advanced_machine_casing`,
`pump`, `steel_large_plate`, `c:plates/emerald`), none of which this campaign's MI port
registers; the creative tab is the entry point.

Slice 15 adds the machine chainer and its relay the same way: furnace-template chainer
block data (so `facing` names the chain's direction), iron-block-template relay (a plain
block upstream, no BE here either), port-authored block models (LV casing cubes with the
jar's own overlays as thin outer quads — the chainer's front and four arrow overlays and
the relay's side texture, **1,462 B, byte-identical** — MIT), blockstates, item models
and definitions, the 26.3-shaped self-drop loot tables (the jar's carry the 1.21.1 plural
condition, repaired as every earlier table here), creative-tab entries, lang keys, and
both tag entries. The chainer's and relay's craft/assembler recipes are **not carried**:
they name MI components (`advanced_machine_hull`, `large_motor`, `large_pump`, 64x pipes
and electrum cable; iron plates, cupronickel coil, fluid/item pipes), none of which this
campaign's MI port registers; the creative tab is the entry point.

Slice 16 adds the tesla coil, tower, receiver and four receiver hatches, the
five winding blocks and the polished silver casing the same way: furnace-template
tower block data (so `facing` names the shape's rotation and top-load source),
iron-block-template coil/receiver/hatches/windings/casing, port-authored block
models (tier casing cubes with the jar's own front/top/side overlays as thin
outer quads for the coil, receiver and hatches; clean-stainless cube with the
jar's front overlay for the tower; `cube_column` windings on the jar's own
end/side textures; the jar's polished-silver texture cube — overlays, winding
and polished textures **MIT, byte-identical** from the jar; an eighth generated
casing plate, `ev_machine_casing`, for the EV hatch), blockstates, item models
and definitions, the 26.3-shaped self-drop loot tables (the jar's carry the
1.21.1 plural condition, repaired as every earlier table here), creative-tab
entries, lang keys, and both tag entries. The tesla blocks' craft/assembler
recipes are **not carried**: they name MI components (`advanced_machine_hull`,
`pump`, `tin_cable`, `electrum_cable`, stainless casing in MI's namespace),
none of which this campaign's MI port registers; the creative tab is the entry
point.

Slice 17 adds the large configurable chest the same way: iron-block-template block
data, blockstate, a plain `cube_all` block model on the jar's own `large_steel_crate`
texture (**996 B, byte-identical** — MIT; upstream's model is MI's machine loader
over that casing, which 26.3 does not have), item model and definition, the 26.3-shaped
self-drop loot table (the jar's carries the 1.21.1 plural condition, repaired as every
earlier table here), creative-tab entry, lang keys, and both tag entries. The chest's
craft and packer recipes are **not carried**: they name
`modern_industrialization:configurable_chest` and `modern_industrialization:conveyor`,
none of which this campaign's MI port registers; the creative tab is the entry point.

Slice 19 adds the fourteen electric items the same way: tool templates (iron
pickaxe/axe/sword) with the jar's tool rules as the content `minecraft:tool`
(pickaxe/shovel/axe mineable sets correct, cobweb for axe/sword types, the
diamond-incorrect tag refused first), attack damage modifiers at the jar's
`Type.damage()-1` (7/9/14/19) and `!minecraft:max_damage` +
`!minecraft:enchantable` removals (upstream tools never wear and cannot be
enchanted); diamond armour templates with `attribute_modifiers` overridden to
the jar materials (6/3/0.1, quantum's empty defence map as 0/0/0.1), the
repair and enchantable components removed (upstream's repair supplier throws,
enchantability 0), and durability riding the diamond template (deviation 42).
Item models are plain handheld/generated over the jar's own item textures
(**9,081 B, byte-identical** — MIT), with the jar's overlay (and quantum
overlay) as further layers; the emissive layer loader upstream composites is
not carried. Lang keys for all fourteen names, creative-tab entries. The
tools' and suit's craft/assembler recipes are **not carried**: they name MI
components (aluminum cable, stainless drill head, large/advanced motors,
carbon plates, silicon battery, polyethylene/nylon assembler fluids), none of
which this campaign's MI port registers; the creative tab is the entry point.

Slice 20 adds the four remaining jar items the same way: the steam chainsaw on the
iron-axe template with the jar's +7 attack modifier, diamond-rate tool rules and
`!max_damage`/`!enchantable` removals (its usability gating rides the attribute and
break-speed hooks, deviation 43); the robot auto feeder as a stack-1 stick-template
stand-in for upstream's energy item (its FE buffer is the declared `ITEM_ENERGY`
capability); canned food on the apple template with the jar's food (nutrition 2,
saturation 1.2 = 2 × 0.3 × 2, fast 0.4 s consume, `use_remainder` tin can); and the
plain tin can. Item models are plain handheld/generated over the jar's own item
textures (**2,072 B, byte-identical** — MIT). Lang keys for all four names,
creative-tab entries. Their craft recipes are **not carried**: they name MI
components (copper gears, iron large plates, curved bronze plates, motor, robot
arm, redstone battery), none of which this campaign's MI port registers; the
creative tab is the entry point.

## Parity coverage (ruling 2026-11-20)

| Family in the jar | Status |
|---|---|
| canning machine, **water** fill (`…/filling/minecraft/water_bottle`) | **tested** — e2e phase "the jar's filling recipe runs": 1 glass bottle + 350 mB → 1 `minecraft:potion(minecraft:water)`, bottle and 350 mB consumed, 200 EU spent |
| canning machine, **water** empty (`…/emptying/minecraft/water_bottle`) | **tested** — e2e phase "the emptying recipe runs": 1 water bottle → 1 glass bottle + 350 mB in tank 1, the bottle consumed |
| canning machine, **honey** fill (`…/filling/minecraft/honey_bottle`: 1 glass bottle + 250 mB `c:honey` → 1 honey bottle, 2 EU × 100) | **tested** (slice 5, `0.1.4` at `11cd443`) — `extended_industrialization:honey` declared tank-only; on a second machine `fluid 1000 … honey` fills tank 0 and the run finishes into `minecraft:honey_bottle x1` with the glass bottle and 250 mB consumed (1,000 → 750 mB parsed). `SELFTEST=honey` flips it (`EXIT:1`). The rule stays unit-tested (`the_table_holds_the_jars_two_honey_recipes`, `honey_filling_takes_the_bottle_and_250_mb_and_gives_a_honey_bottle`, `a_honey_bottle_is_not_a_glass_bottle_and_honey_is_not_water`) |
| canning machine, **honey** empty (`…/emptying/minecraft/honey_bottle`: 1 honey bottle → 1 glass bottle + 250 mB `extended_industrialization:honey`, 2 EU × 100) | **tested** (slice 5) — the honey bottle is consumed and tank 1 reads 250 mB of honey with the glass bottle in output slot 2. Unit-tested (`honey_emptying_gives_250_mb_and_a_glass_bottle`) |
| canning machine, generated canned-food recipes (every food) | **tested** (slice 23, `0.1.22`) — the 44 vanilla foods and the mulch, regenerated by `tools/gen_canning_recipes.py`; in game 2 tin cans + 1 apple -> 2 canned food for exactly 2,000 FE with both inputs consumed and a glass-bottle wrong-container control inert (`SELFTEST=canned` inverts, `EXIT:1`); the table, counts and remainders are unit-tested (`the_table_holds_the_generated_canned_food_rows`, `a_canned_food_run_takes_the_tin_cans_and_the_food`). **Runtime-resolved at 0.1.31** (slice 32, mojangtables gate): the rows derive per input from the food component and remainder at run time (unit-tested `the_canned_candidate_rules_follow_upstreams_generator`, `a_canned_food_run_takes_the_tin_cans_and_the_food` over the candidate the glue derives); the in-game leg parses the same 2,000 FE / 2 canned food outcome. Blacklisted upstream (`canned_food`, `ominous_bottle`) generate no row; the crystallized-honey row is **tested** (slice 28, `0.1.27`) — see the next row |
| crystallized honey item + its canned row (`EIItems.java:102`: plain food, nutrition 3, no remainder) | **tested** (slice 28, `0.1.27` at `11cd443`) — gated first (`crystallizedhoney-0.1.27/gate.log`); registered as an apple-template content item with `minecraft:food` nutrition 3 / saturation 1.8 and the fast consumable, jar generated model/texture/lang and creative tab entry. In game on the electric canning machine: the glass-bottle wrong-container control is inert parsed (slots and 2,000 FE unchanged, `active none`), then 2 tin cans + 1 crystallized honey are taken at the run start and fill to 2 canned food in slot 2 with both inputs consumed parsed and exactly 2,000 FE spent; the slot accepts prove registration (an unknown id fails `item replace`). `SELFTEST=crystallizedhoney` inverts (`EXIT:1`). Unit-tested (`the_table_holds_the_generated_canned_food_rows`, `a_crystallized_honey_run_takes_two_tin_cans_and_the_honey` incl. its wrong-container half). Its MI production routes (blast furnace honey -> 3; macerator -> 3 sugar) are **not carried** (minimal subset; no MI blast/macerator surface in this package) |
| canning machine, generated bucket recipes (every bucket) | **tested** for the carried pairs — the vanilla water/lava pairs (slice 23, unit-tested) the EI honey pair (slice 25: in game 1 empty bucket + parsed 1,000 mB of honey fills to `extended_industrialization:honey_bucket` (1,000 -> 0 mB, 2,000 FE spent exact) and empties back to the bucket and 1,000 mB in tank 1, with a blazing-essence wrong-fluid control inert (a manure control until slice 27 paired manure; `SELFTEST=bucket` inverts, `EXIT:1`; unit `a_honey_bucket_run_takes_1000_mb_and_the_bucket`, `the_table_holds_the_generated_vanilla_bucket_rows`) and the EI distilled water pair (slice 26: in game 1 empty bucket + parsed 1,000 mB of distilled water fills to `extended_industrialization:distilled_water_bucket` (1,000 -> 0 mB, 2,000 FE spent exact) and empties back to the bucket and 1,000 mB in tank 1, with a blazing-essence wrong-fluid control inert; `SELFTEST=bucketfluids` inverts, `EXIT:1`; unit `a_distilled_water_bucket_run_takes_1000_mb_and_the_bucket`) and the EI manure pair (slice 27: in game 1 empty bucket + parsed 1,000 mB of manure fills to `extended_industrialization:manure_bucket` (1,000 -> 0 mB, 2,000 FE spent exact) and empties back to the bucket and 1,000 mB in tank 1, with a 999 mB insufficient-amount control inert parsed; `SELFTEST=manureacids` inverts, `EXIT:1`; unit `a_manure_bucket_run_takes_1000_mb_and_the_bucket`). The composted-manure and four acid/fertilizer pairs are carried on the identical generated shape (unit rows in `the_table_holds_the_generated_vanilla_bucket_rows`; their in-world pour/pickup rides the pin's world-fluid buckets, not re-proved). The steam and blazing essence pairs are `blocked(WorldFluid.gas)` (no gas form; deviation 44) |
| canning machine, **steel (steam) tier** (the jar's `EIMachines.java:254` `.steel()` machine over the shared recipe table) | **tested** (slice 24, `0.1.23`) — the steam slot reads 4,000 mB; the steam-less control runs nothing (parsed steam 0 unchanged, glass bottle and 350 mB of water untouched, `active none`); with exactly 200 mB of steam filled the filling run spends all 200 mB (parsed 200 -> 0) for one water bottle in output slot 2 with the bottle and water consumed (`SELFTEST=steelcanning` inverts, `EXIT:1`); the tier numbers and both runs are unit-tested (`the_steel_canning_tier_is_the_jars_steel_numbers`, `a_steamless_steel_canning_machine_runs_nothing`, `the_steel_canning_machine_fills_a_water_bottle_paying_200_mb_of_steam`, `the_steel_canning_machine_declares_its_tanks`) The generated **bucket** row runs on the steel tier too (no bump, `0.1.45` at `7ec3f5b`, 2026-12-19): in game 1,000 mB of honey + 1 empty bucket filled `extended_industrialization:honey_bucket x1` for exactly 200 mB of steam (parsed 200 -> 0, honey 1,000 -> 0, bucket consumed) while the steam-less control stayed inert (`active none`, steam 0, honey and bucket unchanged); the named `SELFTEST=steelbucket` inverted leg failed at the fill assertion (`(selftest: must fail)`, `EXIT:1`) The **emptying** row's in-game proof (no bump, `0.1.45` at `7ec3f5b`, 2026-12-19): the steam-less control kept the honey bucket and left the output tank empty (`active none`, steam 0), then with exactly 200 mB of steam the machine gave `minecraft:bucket x1` into output slot 2 and `out: 1000 mB of extended_industrialization:honey` (steam parsed 200 -> 0, out 0 -> 1,000, the honey bucket consumed); the named `SELFTEST=steelbucketempty` inverted leg failed at the emptied-tank assertion (`EXIT:1`) |
| the canning machine block | **tested** — placed, read back; the break drops one of its own item (loot); an unmodded game answers `Unknown block type` |
| the machine's four slots | **tested** — `/item replace block … container.N` fills slot 0 and 1 and clears slot 2; the info line reads every slot back |
| the machine's two tanks | **tested** — the fluid control inserts through the capability (1000 mB read back), and the two runs move 350 mB out of tank 0 and 350 mB into tank 1 |
| the machine's buffer | **tested** — no FE runs nothing (control), 32,000 FE set, 200 EU spent per run (32,000 → 30,000 → 28,000 FE) |
| `/extended_industrialization info\|energy\|fluid` | **tested** — every reply is parsed, not merely present |
| **solar panels LV/MV/HV** (three blocks) | **tested** — placed at `4..7,100,0` and read back; each breaks into its own item (26.3 loot); the MV and HV panels read `128000`/`512000` FE and `1280`/`5120` FE/t |
| **a panel's generation in the sun** | **tested** — with an LV cell and noon: `rate 320 FE/t`, the buffer `2240 → 17920 FE` over 40 ticks, and the two readouts' `t=` differ (`585` → `634`) |
| **a panel in the dark: covered sky, night, rain/storm** | **tested** — a block at `y+1` turns `sky yes` into `sky no` and the buffer stands still for 40 ticks; at midnight (`sunlight 18011`) it stands still too; the rain/storm halves are **unit-tested** (`a_covered_sky_rain_and_thunder_all_stop_the_sun`) because the harness cannot force weather at a position |
| **the panel's buffer leaving through the capability** | **tested** — `drain` takes 5,000 FE out on `down` and the info line loses exactly that; `up` answers "no energy on its up face"; an unknown face is refused |
| **the photovoltaic cell component (three items)** | **tested** — each cell is given and read from the inventory; the panel's readout names the cell, its tier, its remaining ticks and its `EU/t` from the component, and `match no` for another tier's cell; an unknown cell id is refused |
| **the cell's wear and breakage** | **tested** — the readout's `…/12000 left` falls by one per generating tick (and stands still when the panel does not run); the break itself is **unit-tested** (`a_cell_breaks_when_its_lifetime_is_spent`), because 12,000 ticks is ten minutes in game |
| **a cell of another tier is not used** | **tested** — an MV cell in an LV panel reads `match no`, `rate 0` and leaves the buffer at 0 after 40 ticks |
| **the distilled-water half** (1.5× rate, half wear) | **tested** (slice 4, `0.1.3` at `11cd443`) — the fluid is declared (`declared_fluids` = `steam`, `distilled_water`) and the `fluid` command takes a fluid argument. In game: a dry LV panel wears its cell ~1 tick/tick at 320 FE/t; after `fluid 4000 … distilled_water` the same panel reads `rate 480 FE/t`, its buffer rises at the 1.5× rate, distilled water is spent, and the cell wears about half the dry count over the same window. `SELFTEST=distilled` flips the rise assertion (`EXIT:1`). The rule stays unit-tested (`distilled_water_raises_the_rate_and_halves_the_wear`, `one_millibucket_of_distilled_water_is_the_watered_tick`, `the_fluid_argument_names_only_the_two_water_types`, `filling_a_tank_with_distilled_water_respects_fluid_and_room`) |
| **solar boilers (bronze and steel)** | **tested** — both placed and read back; the steel boiler's tanks read 16,000 mB and its rate 8 mB/t, the bronze 8,000 and 4; each breaks into its own item (26.3 loot), and an unmodded game answers `Unknown block type` for both |
| **a boiler's water and steam tanks** | **tested** — `fluid 4000` fills the input **through the fluid capability** (3,998 mB read back a tick later) and `fluiddrain` empties the output through the same capability (`Extracted 320 mB of extended_industrialization:steam from tank 1.`, then ≤ 100 mB of new steam) |
| **a boiler's steam in the sun** | **tested** — at noon the bronze boiler reads `rate 4 mB/t` and its steam rises `64 → 260 mB` across two readouts at distinct `t=` (`1285 → 1334`), with the water falling 3,996 → 3,983 (`16 mB of steam per mB of water`) |
| **the boiler's dry counterfactual** | **tested** — a fresh boiler with no water reads `active no` and makes 0 mB over 40 ticks; filling it starts it |
| **the boiler's sky rule** | **tested** — a block at `y+1` turns `sky yes` into `sky no`, the rate to 0 and freezes the steam for 40 ticks; removing it starts the boiler again |
| **the calcification component and the axe** | **tested** — `calcify 324000` reads `calcification 50% (efficiency 66%)` and halves the rate to 2 mB/t; a **stick** click leaves 50% (the differential), an **iron axe** click resets it to 0% and the rate to 4. The six-hour curve itself is unit-tested (`the_calcification_curve_starts_after_three_hours_and_floors_at_a_third`) |
| **a boiler's state across a relaunch** | **tested** — steam 812 mB, water 3,929 mB and 50% calcification are identical before and after save + quit + relaunch |
| **distilled water in a boiler** | **tested** (slice 4) — a fresh bronze boiler filled with 4,000 mB of distilled water makes steam at 4 mB/t and reads `calcification 0%` after 40 ticks. The curve moves 1% per 2,160 ticks, so both boilers are then set just below the 50.5% rounding edge: after 60 ticks the plain-water boiler reads 51% and the distilled one stays 50% (its ticks never count). The rule stays unit-tested (`distilled_water_does_not_calcify_the_boiler`) |
| **the boilers' three recipes** (bronze craft, steel craft, steel upgrade) | **not carried** — they name `modern_industrialization:fire_clay_bricks`, `bronze_boiler`, `steel_boiler`, `steel_upgrade`, `c:plates/silver` and `c:glass_blocks`, none of which this campaign's MI port registers; the creative tab is the entry point, as for slices 1–2 |
| **the solar panel's auto-output and redstone control** | **tested** (slice 48, `0.1.46`) — in game the LV panel pushed exactly its 320 FE/t into its north neighbour across 37 ticks (11,840 FE parsed, no drain command); a low-signal module with a redstone block beside it read `redstone low signal high allowed no`, froze the machine (23,680 -> 23,680) and the cell's wear, and resumed at 320 FE/t when the block left (+9,280 across 29 ticks); a covered sky froze both (0 -> 0); an MV panel holding 128,000 FE pushed nothing into an LV neighbour; unit-tested (`a_panel_auto_output_moves_only_what_fits`, `the_panel_config_round_trips_its_saved_words`) |
| bending machine, alloy smelter (data recipes) | **not ported (gate re-derived, bendingalloy slice, pin `11cd443`)** — all 37 jar material rows (22 bending at 2 EU x 50/100/200/400 by hardness, 15 alloy at 4 EU x 200/1800) are `blocked(<item>)`: every bending output is a `modern_industrialization:<material>_curved_plate`/`_ring` over unregistered `c:plates/*`/`c:rods/*` inputs, every alloy output a `modern_industrialization:<alloy>_ingot` (brass `create:brass_ingot`) over unregistered dust/ingot/nugget/storage-block tags, and the one EI output (silver curved plate) is `blocked(c:plates/silver)`. The five machine blocks (bronze/steel/electric bending, steel/electric alloy smelter) are surface-expressible but `blocked(no carryable row over registered materials)` — see deviation 34 |
| **the electric honey extractor** (the block) | **tested** (slice 6, `0.1.5` at `11cd443`) — placed facing east beside a `minecraft:beehive[honey_level=3]`; the readout sees `hive 3`; breaking it with a stone pickaxe drops its own item (26.3 loot, `drops:{…electric_honey_extractor:1}`), and an unmodded game answers `Unknown block` for it |
| **the extractor's generated rule** (100 ticks × 4 EU → one level → 400 mB) | **tested** (slice 6) — with exactly 4,000 FE in the buffer the run ends at `honey 400/32000 mB`, `0/32000 FE`, the hive block itself reading `honey_level=2`; the 400 mB then leaves tank 0 through the fluid capability (`Extracted 400 mB of extended_industrialization:honey from tank 0.`). Unit-tested (`the_extractor_pumps_100_ticks_then_takes_one_honey_level`, `the_extractor_spends_nothing_without_a_hive_in_front`, `the_extractor_pumps_a_dry_hive_but_takes_nothing_from_it`, `a_full_tank_keeps_the_honey_level`, `the_extractor_holds_its_pumping_ticks_while_unpowered`, `the_hive_sits_in_the_facing_direction_only`) |
| **the extractor's hive-less control** | **tested** — a fully powered extractor facing plain stone reads `hive none`, banks 0 pumping ticks, holds 32,000 FE and harvests 0 mB after 40 ticks |
| **the extractor's tank and buffer** | **tested** — the tank is declared output-only (32,000 mB; `the_extractors_tank_is_32_buckets_of_honey_and_only_gives`), the buffer insert-only at 32,000 FE; `energy 4000` sets it through the command and the harvest spends exactly that |
| **the extractor's redstone control** (the `RedstoneControlComponent` wrapping its tick) | **tested** (slice 49, `0.1.47` at `7ec3f5b`) — in game a low-signal module fitted by `extractorrs` with a redstone block beside the extractor read `redstone low signal high allowed no`, and 120 ticks banked `pumping 0/100`, held `4000/32000 FE` and took no honey level (the hive block still `honey_level=3`, tank `0/32000 mB`); when the block left the pump resumed to its harvest (`honey 400/32000 mB`, `0/32000 FE`, hive `honey_level=2`, `redstone low signal low allowed yes`); a no-module twin beside the same block read `redstone none signal high allowed yes` and harvested 400 mB (the differential). Unit-tested (`the_extractor_redstone_module_gates_its_pump`); the saved word round-trips `exRs` through the readout and the `extractorrs` command |
| **the extractor's fluid auto-extract** (`MIInventory.autoExtractFluids`: the output tank into the neighbour on the output face every tick, outside the redstone gate) | **tested** (slice 53, `0.1.51` at `7ec3f5b`) — in game a powered extractor facing a level-3 hive with a canning machine on its north output face read `output north` after `extractorout` and its harvested 400 mB left with no drain command: the extractor parsed `honey 0/32000 mB` (hive `honey_level=2`) and the neighbour `in: 400 mB of extended_industrialization:honey`, while a same-harvest extractor with no neighbour parsed `honey 400/32000 mB` (the differential). Unit-tested (`the_auto_extract_moves_exactly_what_the_neighbour_takes`, `the_tank_keeps_its_fluid_until_the_push_empties_it`); the saved word round-trips `exOut` through the readout and the `extractorout` command |
| **the steel honey extractor** (the block) | **tested** (slice 7, `0.1.6` at `11cd443`) — placed facing east; the steam-less control at `-4,100,2` faces a `minecraft:beehive[honey_level=3]`; breaking the harvest machine with a stone pickaxe drops its own item (26.3 loot, `drops:{…steel_honey_extractor:1}`, 35 ticks), and an unmodded game answers `Unknown block type` for it |
| **the steel extractor's generated rule** (100 ticks × 2 mB steam → one level → 200 mB) | **tested** (slice 7) — with exactly 200 mB of steam in tank 0 the run ends at `steam 0/16000 mB`, `honey 200/16000 mB`, the hive block itself reading `honey_level=2` (parsed delta 200 → 0 mB); the honey leaves tank 1 through the fluid capability (`Extracted 200 mB of extended_industrialization:honey from tank 1.`). Unit-tested (`the_steel_extractor_pumps_100_ticks_then_takes_one_honey_level`, `the_steel_extractor_spends_nothing_without_steam`, `the_steel_extractor_spends_nothing_without_a_hive_in_front`, `the_steel_extractor_pumps_a_dry_hive_but_takes_nothing_from_it`, `a_full_honey_tank_keeps_the_honey_level`, `the_steel_extractor_uses_the_jars_numbers`) |
| **the steel extractor's steam-less control** | **tested** — facing a level-3 hive with no steam it reads `steam 0/16000 mB`, `pumping 0/100`, `hive 3` after 40 ticks, harvests 0 mB and the hive block still reads `honey_level=3`; `fluid … water` on it is refused ("holds … steam only") |
| **the steel extractor's tanks** | **tested** — declared 16,000 mB input + 16,000 mB output (`the_steel_extractors_tanks_are_16_buckets_of_steam_in_and_honey_out`); the steam fills through the fluid capability in tank 0 and the honey drains through it from tank 1; there is no energy buffer to fill |
| **the composter's manager recipe** (`recipe/composter/fertilizer/composted_manure`: 1 bone meal + 1 mulch + 150 mB manure → 200 mB composted manure, 4 EU × 100, no item output) | **tested** (slice 8, `0.1.7` at `11cd443`) — `manure`/`composted_manure` declared tank-only; on the electric tier exactly 400 EU buys 200 mB out with the manure, bone meal and mulch consumed and the fluid leaving tank 1 through the capability; on steel exactly 400 mB of steam buys the same 200 mB out of tank 2. Unit-tested (`the_manager_recipe_is_the_jars_composted_manure_row`, `the_electric_composter_makes_composted_manure_for_400_eu`, `the_steel_composter_makes_composted_manure_paying_steam`, `the_bronze_composter_cannot_run_the_eu4_manager_recipe` — bronze's ceiling is 2 EU/t) |
| **the composter's generated recipes** (per compostable item: upstream's amount → 2 bone meal, 2 EU × 100) | **tested** (slice 8) — the 122 vanilla compostables at 26.3 are carried as a regenerable table (`tools/gen_composter_recipes.py --check`); in game 4 pumpkin pies (100% chance → amount 4) give 2 bone meal in slot 2 on electric, and on bronze the same run paid in steam (200 mB parsed 200 → 0) after a steam-less control ran nothing for 40 ticks. Unit-tested (`the_generated_amount_follows_the_upstream_formula`, `the_generated_recipe_makes_bone_meal_on_the_bronze_composter`, `a_composter_without_energy_or_inputs_runs_nothing`). Items other mods make compostable are **not carried** (deviation 21) **Superseded at 0.1.31**: the chance resolves per input at run time, so items other packs make compostable compost here (deviation 21 as amended; unit-tested `compost_candidate_amount` + `the_generated_recipe_makes_bone_meal_on_the_bronze_composter` over the derived candidate) |
| **the composter blocks (bronze/steel/electric)** | **tested** (slice 8) — all three placed and read back; each breaks into its own item (26.3 loot, 35 ticks), and an unmodded game answers `Unknown block type` for all three. The bronze steam slot reads 2,000 mB, the steel 4,000 mB (unit-tested `the_composter_tiers_are_the_jars_three_with_their_rates`, `the_composter_tiers_declare_their_tanks`) |
| **the brewery's generated recipes** (upstream's whole set: 4 base potions + 1 reagent + 1 mB blazing essence → 4 brewed potions, 4 EU × 100) | **tested** (slice 9, `0.1.8` at `11cd443`) — `blazing_essence` declared tank-only; the 279 vanilla brewing rows at 26.3 are carried as a regenerable table (`tools/gen_brewery_recipes.py --check`). In game, on electric: 4 water bottles + 1 nether wart spend exactly 400 EU and exactly 1 mB of essence (parsed 10 → 9) for 4 awkward potions in slot 3; on steel a steam-less control runs nothing and 400 mB of steam (parsed 400 → 0) buys the same brew. Unit-tested (`the_generated_brewery_table_holds_the_vanilla_brewing_graph`, `the_electric_brewery_brews_four_awkward_potions_for_400_eu`, `the_steel_brewery_brews_paying_steam`, `a_steam_less_steel_brewery_runs_nothing`, `a_brewery_without_essence_or_the_right_potion_runs_nothing`). Modded brewing recipes are **not carried** (deviation 24) **Superseded at 0.1.31**: the rows read at run time from the brewing recipes in force (deviation 24 as amended; unit-tested `the_brewery_candidate_comes_from_the_brewing_recipes_in_force` + the electric/steel brew runs over the derived candidate, same parsed 400 EU / 1 mB outcomes) |
| **the brewery blocks (steel/electric)** | **tested** (slice 9) — both placed and read back; each breaks into its own item (26.3 loot, 35 ticks), and an unmodded game answers `Unknown block type` for both. The steel steam slot reads 4,000 mB and the essence tanks 32,000 mB (unit-tested `the_brewery_tiers_are_the_jars_two_with_their_rates`, `the_brewery_tiers_declare_their_tanks`) |
| the brewery's own craft/assembler recipes and the blast-furnace essence recipe | **not carried** — they name MI components (`pump`, `analog_circuit`, `tin_rotor`, `basic_machine_hull`, `steel_machine_casing`, `steel_tank`, `bronze_rotor`, `fluid_pipes`) and the MI blast furnace, none of which this campaign's MI port registers; the creative tab is the entry point |
| **the waste collectors' generated rule** (300 paid ticks with an animal over the machine → multiplier × 500 mB of manure) | **tested** (slice 10, `0.1.9` at `11cd443`) — all three tiers in game: electric spends exactly 12,000 FE for 2,000 mB, steel exactly 600 mB of steam for 1,000 mB (parsed 600 → 0), bronze exactly 300 mB of steam for 500 mB; each tier's manure leaves through the fluid capability (`Extracted … from tank 0/1`). Unit-tested (`the_waste_tiers_are_the_jars_three_with_their_numbers`, `the_waste_area_is_the_column_above_the_machine`, `the_electric_waste_collector_pumps_300_ticks_then_gives_2000_mb`, `the_steel_waste_collector_pumps_300_ticks_paying_steam`, `the_bronze_waste_collector_pays_1_mb_a_tick_for_500_mb`, `the_waste_harvest_is_capped_by_the_tank_room`) |
| **the waste collectors' source-less / steam-less controls** | **tested** (slice 10) — a powered electric collector with no animal over it holds 12,000 FE, banks 0 pumping ticks and harvests 0 mB after 40 ticks; a steam-less steel collector with a cow over it reads `steam 0/16000`, `pumping 0/300`, `animals 1` and harvests nothing. Unit-tested (`the_electric_waste_collector_spends_nothing_without_an_animal`, `the_electric_waste_collector_harvests_nothing_without_fe`, `the_steam_waste_collectors_spend_nothing_without_steam_or_an_animal`) |
| **the waste collector blocks (bronze/steel/electric)** | **tested** (slice 10) — all three placed and read back; each breaks into its own item (26.3 loot, 35 ticks), and an unmodded game answers `Unknown block type` for all three. Tank sizes read 8,000 / 16,000 / 32,000 mB (unit-tested `the_waste_collectors_declare_their_tanks`) |
| **the electric waste collector's redstone control** (the `RedstoneControlComponent` wrapping its tick) | **tested** (slice 50, `0.1.48` at `7ec3f5b`) — in game a low-signal module fitted by `wastecollectorrs` with a redstone block beside a powered collector and a cow over it read `redstone low signal high allowed no` and 320 ticks banked `pumping 0/300`, kept 12,000 FE and harvested no manure (`manure 0/32000 mB`, `animals 1`); when the block left the pump resumed and 300 paid ticks gave `manure 2000/32000 mB` with `0/32000 FE`; a no-module twin beside the same block read `redstone none signal high allowed yes` and harvested 2,000 mB for exactly 12,000 FE (the differential); the unpowered control stayed inert. Unit-tested (`the_waste_collector_redstone_module_gates_its_pump`) |
| **the waste collectors' fluid auto-extract** (`MIInventory.autoExtractFluids`: the manure tank into the neighbour on the output face every tick) | **tested** (slice 53, `0.1.51` at `7ec3f5b`) — in game the electric collector with a cow over it read `output north` after `wastecollectorout` and its harvested 2,000 mB of manure left with no drain command: the collector parsed `manure 0/32000 mB` and the neighbour `in: 2000 mB of extended_industrialization:manure`, while a no-neighbour twin parsed `manure 2000/32000 mB` (the differential). The steel twin's 1,000 mB harvest also left its tank (it entered the steel brewery standing on the old default north face, which is why that phase now points the collector south first). Unit-tested as the extractor's two rules |
| the waste collectors' own craft/assembler/packer/unpacker recipes | **not carried** — they name MI components (`fluid_pipes`, `copper_rotor`, `bronze_machine_casing`, `pump`, `tin_rotor`, `basic_machine_hull`, `tin_cable`, `steel_upgrade`), none of which this campaign's MI port registers; the creative tab is the entry point |
| **the farmers' shape** (`FarmerShapeMatcher` / `ShapeWrapper`: base layers, pipe layers, dirt disc; steam sizes 0–1, electric 0–3) | **tested** (slice 11, `0.1.10` at `11cd443`) — the pure rule generates every size (26 base + 9·(size+1) pipe blocks; discs of 52/128/212/340 tiles) and matches a built shape block-for-block; in game both tiers' smallest shapes form (controller readout `formed yes, shape 0`) facing south, and the steam farmer missing its centre pipe block reads `formed no`. **The larger shapes tested** (slice 62, `0.1.60` at `7ec3f5b`): the matched index is read off the built tower (the smallest template that completes, as the processing array reads its active shape) instead of a GUI selection, so in game the size-1 electric tower reads `formed yes, shape 1` and plants its sapling on the disc tile at template `(5, -1, 3)` (x² + z² = 29, beyond the size-0 radius 20 and inside size 1's 42) while the size-0 twin's same offset stays `minecraft:air` and the twin plants only inside its own disc. Unit-tested (`the_farmer_shapes_are_the_jars_tower_over_a_dirt_disc`, `the_farmer_template_rotates_as_mi_s_shape_matcher_does`, `a_complete_farmer_shape_matches_and_a_wrong_block_breaks_it`, `a_larger_farmer_shape_is_matched_by_its_tower_and_works_tiles_beyond_the_smallest_disc`). **The steam tier's larger shape tested in game** (slice 63, evidence-only at `0.1.60`): the steam size-1 tower (five layers: base, base, pipe, pipe, base) reads `formed yes, shape 1` and plants its sugar cane on the far tile at template `(5, -1, 3)` (x² + z² = 34, beyond size 0's 20 and inside size 1's 42; the slice-62 sentence's 29 is a mislabel, its membership conclusion unchanged) with slot 0 spent, while the size-0 steam twin reads `shape 0`, plants only its inside tile and the same offset stays `minecraft:air`; `SELFTEST=shapes2` inverts the far-tile assertion (`EXIT:1`). Hatch blocks in the pipe layer are **not ported** (deviation 27) |
| **the farmers' harvesting cycle** (tall crops of the jar's data map; bush crops at max age) | **tested** (slice 11) — in game a two-high sugar cane column is harvested for 2 sugar cane in slot 2 with the store spent to 0 (electric 3,200 FE parsed, steam 1,280 mB parsed), the column gone (`minecraft:air` read back) and the product taken out through the container capability; unit-tested (`the_steam_farmer_spends_1280_mb_of_steam_to_harvest_one_cactus_column`, `the_electric_farmer_spends_320_eu_in_5_ticks_and_harvests_every_column`, `the_harvestable_kinds_are_the_jars_data_map_and_the_bush_crops`, `a_farmer_with_full_outputs_harvests_nothing_but_still_spends`, `a_voidable_drop_is_discarded_when_the_outputs_are_full`). **Growing plants tested** (slice 58, `0.1.56` at `7ec3f5b`): in game a formed electric farmer over a water-covered disc took a two-block kelp column whole - both blocks read back `minecraft:water` (the fluid's block, not air) and slot 2 parsed `minecraft:kelp x2` (one drop per block) for `32000 - 640` per process tick - while a one-block kelp control stayed `minecraft:kelp` and an unpowered farmer harvested nothing; unit-tested (`the_growing_plant_family_is_the_upward_growing_plants`, `a_growing_plant_column_is_harvested_top_down_only_when_two_or_more`). **Trees tested** (slice 59, `0.1.57` at `7ec3f5b`): in game a formed electric farmer over a dirt disc took two trees whole - a sapling tile under a three-log trunk and a grown four-log trunk with a five-leaf canopy at the cell - reading both origin cells and the canopy back as `minecraft:air` while a one-log control stayed `minecraft:oak_sapling`/`minecraft:oak_log`; the drops were slot 2 `minecraft:oak_log x7` (3 + 4, one loot roll per block) and slot 3 `minecraft:oak_sapling x1`, an unpowered farmer harvested nothing, and the logs left through the container capability; unit-tested (`the_tree_family_is_a_sapling_or_a_log`, `a_tree_is_a_two_log_trunk_and_its_reachable_canopy_taken_top_down`, `the_tree_canopy_gather_is_capped`) |
| **the farmers' planting** (`farmer_plantable` entries onto empty disc tiles, the item's block planted) | **tested** (slice 11 block items; the seed family slice 60, `0.1.58` at `7ec3f5b`) - in game the electric farmer plants an oak sapling from its input slot onto its first empty tile for another 320 EU (`minecraft:oak_sapling` read back at the tile, the input spent); the seed half: vanilla wheat placed on a farmland disc tile stands and the soil stays farmland (the control), two dirt tiles refuse `minecraft:wheat_seeds` with both seeds kept (the differential), then the same tile as farmland plants `minecraft:wheat` at `age=0` and exactly one of two seeds leaves the input. Unit-tested (`the_farmer_plants_on_its_planting_interval_from_its_inputs`, `a_seed_plants_its_crop_block_on_crop_sustaining_soil`). **The remaining tag members tested** (slice 61, `0.1.59` at `7ec3f5b`): on a fresh formed electric farmer with one carved disc cell, netherrack refused sweet berries and azalea (the cell stayed air, both inputs kept), poplar and azalea planted on dirt and spent one each, kelp planted in a water cell over dirt and was refused in an air cell, and sweet berries planted `minecraft:sweet_berry_bush` on dirt and spent one of two. Unit-tested (`the_remaining_tag_plantables_follow_their_own_sustain_rules`). `#c:seeds`/`#c:crops` members with no 26.3 provider stay **not ported** (deviation 30) |
| **the farmers' planting mode** (`PlantingMode`: `ALTERNATING_LINES` is the electric default, `AS_NEEDED` the steam default and the only steam mode, `QUADRANTS` selectable on the electric twin; a tile's line is `|world x - the template disc's minimum x|` and its quadrant is `FarmerBlockMap.quadrant` around the block behind the controller) | **tested** (slice 55, `0.1.53` at `7ec3f5b`) — in game on a formed electric farmer (readout default `planting alternating_lines`) with an oak sapling in slot 0 and sugar cane (water beside its soil) in slot 1, two empty tiles in different lines planted the even line's sapling and the odd line's cane with both inputs spent one each; after `farmerplanting … as_needed` the same two tiles planted the sapling on both and the cane stayed in its input (the first-suitable order), and with one type the first tile planted on one interval while the second stayed empty. The steam farmer reads `planting as_needed` and refuses a change. **`QUADRANTS` tested** (slice 56, `0.1.54` at `7ec3f5b`): two tiles in the same line but quadrants 2 and 3 both planted the birch sapling under alternating_lines (the line's type, the differential) and, after `farmerplanting … quadrants` (readout `planting quadrants`), the quadrant-2 tile planted the oak sapling and the quadrant-3 tile the birch sapling. Unit-tested (`the_planting_modes_default_per_tier_and_parse_their_words`, `alternating_lines_plants_the_type_its_line_selects`, `as_needed_tries_every_plantable_on_each_tile`, `a_line_type_that_cannot_stand_leaves_its_tile_empty`, `farmer_lines_are_columns_from_the_discs_left_edge`, `quadrants_plant_the_type_their_quadrant_selects`). The GUI mode selector stays not ported (deviation 30) |
| **the farmers' mis-shaped / unpowered controls** | **tested** (slice 11) — in game the steam farmer missing one pipe block spends no steam, banks no process ticks and harvests nothing over 45 ticks with 1,280 mB in its tank, then forms and harvests once completed; unit-tested (`an_unformed_or_unpowered_farmer_spends_nothing_and_advances_nothing`) |
| **the electric farmer's redstone control** (`ElectricFarmerBlockEntity`'s `RedstoneControlComponent` wrapping its tick) | **tested** (slice 51, `0.1.49` at `7ec3f5b`) — in game two fresh farmers stood far from every machine: the low-signal module fitted by `farmerrs` beside a redstone block read `redstone low signal high allowed no`, and 40 ticks banked `process 0/1200`, kept `3200/32000 FE` and harvested nothing (the sugar cane column still standing, slot 2 empty); when the block left the 5-tick interval harvested 2 sugar cane for exactly 320 EU (`3200/32000 FE` → `0/32000 FE`, `process 5/1200`); a no-module twin beside the same block read `redstone none signal high allowed yes` and harvested for exactly 320 EU (the differential). Unit-tested (`the_farmer_redstone_module_gates_its_tick`); the saved word round-trips `fmRs` through the readout and the `farmerrs` command |
| **the farmers' hydrating task** (`HydratingFarmerTask`: a farmland tile below moisture 7 is set to 7, paying 50 mB of water a tile out of the water input, on the every-tick interval, one operation a run) | **tested** (slice 52, `0.1.50` at `7ec3f5b`) — in game a formed electric farmer with a farmland disc tile at moisture 0 and 500 mB of water read the tile back at `moisture=7` after a paid tick, its info line parsed `water 450 mB of minecraft:water` and its FE parsed `32000 - 640` per process tick (64 EU a paid tick); a water-less twin beside it paid the same ticks and left its farmland at `moisture=0` (the differential). Unit-tested (`the_hydrating_task_waters_a_dry_farmland_tile_for_50_mb`); the named `SELFTEST=hydrate` inverted leg failed at the watered assertion (`EXIT:1`) |
| **the farmers' fertilizing task** (`FertilizingFarmerTask`: a potency fluid scanned out of the fluid inputs, one charge, a grow on its tick rate, bone meal then bounded random ticks on one growing crop) | **tested** (slice 54, `0.1.52` at `7ec3f5b`) — in game a formed electric farmer with a wheat tile at age 0 and 500 mB of npk fertilizer in its second tank grew the tile to `age=3` on its tenth paid tick (parsed `fertilizer 470 mB` = 500 - 30, `process 10/1200`, FE 6,400 -> 0), while a fertilizer-less twin paid the same 10 ticks and left `age=0` (the differential). Unit-tested (`the_farmer_fertilizer_potencies_are_the_jars_data_map`, `the_fertilizing_task_charges_one_potency_and_grows_on_its_rate`) |
| **the electric farmer's enchantment module** (`EnchantmentModuleComponent`: the looting module at the LV fallback, level 1 for 32 EU a tick; the harvest tool it enchants and the per-stack looting bonus) | **tested** (slice 54) for the looting module — in game `farmerenchant` fitted it (readout `enchant extended_industrialization:looting_module level 1 +32 EU`), one paid tick cost exactly 96 EU (960 FE) where the plain twin spent 64 (640), and eight two-block sugar cane harvests gave `2 3 4 3 3 3 3 3` (24 drops) while the module-less twin gave exactly 2 a column (`2 2 2 2 2 2 2 2`, 16). Unit-tested (`the_farmer_module_surcharges_the_tick_and_raises_the_harvest_drops`). The **silk touch module** (the jar tag's other member) is `blocked(extended_industrialization:silk_touch_module not registered in this package)` |
| **the farmers' tilling task** (`TillingFarmerTask`: first in the task order, only with its saved `tilling` toggle on and 50 mB of water present (a simulate check — it spends no water), the first dirt-tag tile a diamond hoe would change is set to the hoe's 26.3 result, one operation a run) | **tested** (slice 57, `0.1.55` at `7ec3f5b`) — in game a formed electric farmer over a sand disc with one dirt tile, toggled by `farmertill … on` (readout `tilling on`) and fed 500 mB of water, read its tile as `minecraft:farmland[moisture=7]` with `water 450 mB` (the till spent nothing; the hydrating task watered the new farmland for its 50 mB) and FE `32000 - 640` per process tick; a toggle-off twin kept its dirt tile and its 500 mB, and a water-less toggle-on twin kept its dirt tile (the `hasWater` gate). Unit-tested (`the_tilling_task_turns_a_dirt_tile_into_farmland_and_the_hydrating_task_waters_it`, `farmer_till_follows_the_26_3_hoe_rules`); the named `SELFTEST=till` inverted leg failed at the farmland assertion (`EXIT:1`). The trample/moisture-loss listeners the toggle also turns on upstream are carried since slice 64 (`0.1.61`, the row below). |
| **the farmers' trample and moisture listeners** (`FarmerComponent`'s `FarmlandTrampleEvent` cancellation and `FarmlandLoseMoistureEvent` handler: both act only with the saved tilling toggle on and the position on the farmer's disc; the moisture loss cancels only while 50 mB of water is available and pays it) | **tested** (slice 64, `0.1.61` at `7ec3f5b`) - in game three formed electric farmers over netherrack discs with one farmland tile each: a two-block fall onto A's tile (tilling on, 4,000 mB) left it `minecraft:farmland[moisture=7]` while B (tilling off) was trampled to `minecraft:dirt` (the differential); after a random-tick drying window A still read `farmland[moisture=7]` with its water down 4,000 -> 3,350 in whole 50 mB steps while C (tilling on, no water) read `minecraft:dirt` (the second differential); a forced `setblock ... moisture=0` was restored by A for exactly 50 mB (3,350 -> 3,300) while C kept no water and its tile `moisture=0`. Unit-tested (`a_disc_cancels_trample_only_with_tilling_on`, `a_moisture_loss_queues_water_only_when_the_disc_can_pay`, `a_stale_disc_is_dropped_after_its_ttl`, `a_queued_debit_waits_for_water_and_survives_a_refresh`). Two pin-forced shapes (deviation 28): the listeners see the disc through the `DiscCache` the farmer's tick publishes, and the moisture spend is a one-tick deferral |
| the farmers' GUI shape/task selection, upgrades, auto-extract | **not ported** — deviations 27–30 (the toggles are GUI-only; the planting-mode *rule* is carried since slice 55 with `farmerplanting` as its surface, but the GUI selector is not) |
| **the farmer blocks (steam/electric) and the four casing blocks** | **tested** (slice 11) — both controllers placed, formed and broken into their own items (26.3 loot); the casings are content blocks read back by the shape matcher. An unmodded game answers `Unknown block type` for both farmers |
| the farmers' own craft/assembler recipes | **not carried** — they name MI components (`robot_arm`, `steel_machine_casing`, `large_motor`, `large_pump`, `analog_circuit`, `motor`, `steel_combine`, `bronze_machine_casing_pipe`), none of which this campaign's MI port registers; the creative tab is the entry point |
| **the large furnaces' shapes** (`ShapeTemplate` layers: fire-clay/bronze, heatproof/coil, plated bricks roofed) | **tested** (slice 12, `0.1.11` at `11cd443`) — the pure rule generates every registered shape (25 members each) and matches a built shape per facing; in game all four documented shapes form (controller readout `formed yes`, the electric furnace at shape 0 on cupronickel then shape 1 on kanthal), and the steam furnace missing one fire-clay block reads `formed no`. Unit-tested (`the_batch_shapes_are_the_jars_three_layers`). Hatch blocks in the flagged layers are **not ported** (deviation 31) |
| **the furnaces' batch cycles** (MI smelting conversion, 2 EU × cooking time; multiplier × 75%) | **tested** (slice 12) — in game the steam furnace smelts a batch of 8 cobblestone for exactly 2,400 mB of steam (parsed 2400 → 0, batch 8) with the products out through the container capability, the electric furnace smelts 6 cobblestone for exactly 18,000 FE on cupronickel and 8 for exactly 24,000 FE on kanthal; the 67 rows are regenerated from the prepared 26.3 smelting recipes (`tools/gen_furnace_recipes.py --check`). Unit-tested (`the_steam_furnace_batches_eight_cobblestone_for_2400_mb_of_steam`, `the_batch_multiplier_is_capped_by_inputs_and_output_room`, `the_electric_furnace_kanthal_tier_batches_thirty_two`). Tag-ingredient smelting rows are **not carried** (deviation 32) **Amended at 0.1.31**: smelting resolves at run time through the game's ingredient test, so tag-ingredient rows run too (deviation 32 as amended); the sampled steam/electric furnace legs parse the same spends and products as the table did |
| **the macerators' batch cycles** (MI macerator rows, 2 EU × 100 / × 800) | **tested** (slice 12) — in game the electric macerator macerates 16 stone → 16 cobblestone for exactly 24,000 FE (batch 16) and the steam macerator 8 stone for exactly 1,200 mB of steam (batch 8), products out through the container capability. Unit-tested (`the_electric_macerator_batches_sixteen_stone_for_2400_eu`). The 13 plain deterministic vanilla rows are carried; tag-input and MI-material rows are **not carried** (deviation 32) |
| **the batch machines' mis-shaped / unpowered controls** | **tested** (slice 12) — in game the steam furnace missing one fire-clay block spends no steam and smelts nothing over 45 ticks with 2,400 mB in its tank, then smelts its batch once completed; unit-tested (`a_misshaped_or_unpowered_batch_machine_spends_nothing`) |
| **the batch blocks (four controllers) and the five casing/coil blocks** | **tested** (slice 12) — all four controllers placed, formed and broken into their own items (26.3 loot); the casings and coils are content blocks read back by the shape matcher. An unmodded game answers `Unknown block type` for all four controllers |
| **the processing array's shapes** (four registered templates, depths 3/5/7/9: casing, centre pipe column, glass middle-row sides; machine caps 8/16/32/64) | **tested** (slice 13, `0.1.12` at `11cd443`) — the pure rule generates every registered shape (26/44/62/80 members) and matches a built shape per facing, glass variants counting; in game the documented small shape forms (controller readout `formed yes`, shape 0). Unit-tested (`the_array_shapes_are_the_jars_four_sizes`, `an_array_shape_matches_block_for_block_and_glass_variants_count`). Hatch blocks in the flagged layers are **not ported** (deviation 33) |
| **the array running the canning family** (placed machine's recipe type; `processingArrayEU` 1.0) | **tested** (slice 13) — in game one electric canning machine in slot 4 fills one glass bottle from 350 mB of water for exactly 2,000 FE (parsed FE 2000 → 0, batch 1, slot 2 = `minecraft:potion(minecraft:water) x1`, the product taken out through the container capability); unit-tested at batch 8 too (`the_array_batches_canning_eight_machines_for_eight_times_the_eu`, `one_machine_in_the_arrays_slot_caps_the_batch_at_one`). The **generated canned-food row** runs in the array too (slice 47, `0.1.45` at `7ec3f5b`): in game 2 tin cans + 1 apple turned into 2 canned food for exactly 2,000 FE (parsed FE 2000 → 0, batch 1, `active generated:canned_food\|minecraft:apple`) while the empty-slot control with the same inputs parsed inert (FE 2000 and both stacks intact, nothing taken); unit-tested (`the_array_cans_a_generated_food_row_for_one_batch`). The generated **bucket** rows (fluid in and out through the array's tanks) run in the array too (no bump, `0.1.45` at `7ec3f5b`, 2026-12-19): in game 1,000 mB of honey + 1 empty bucket filled the honey bucket for exactly 2,000 FE (parsed FE 2000 → 0, tank 1,000 → 0, bucket consumed, batch 1, `active generated:bucket_fill\|extended_industrialization:honey`), the honey bucket emptied back to a bucket and 1,000 mB in the output tank (parsed `out: 1000 mB of extended_industrialization:honey`), and the water-without-bucket control parsed inert (tank 1,000 mB and FE 2,000 unchanged, `active none`); the named `SELFTEST=arraybucket` inverted leg failed at the fill assertion (`EXIT:1`) |
| **the array running the composter family** | **tested** for the generated row (slice 47, `0.1.45` at `7ec3f5b`) — in game 4 pumpkin pies were composted into 2 bone meal for exactly 2,000 FE (parsed FE 2000 → 0, batch 1, `active generated:compost\|minecraft:pumpkin_pie`) with the empty-slot control with the same inputs parsed inert; unit-tested (`the_array_composts_a_generated_row_for_one_batch`, `the_array_runs_a_composter_batch_on_the_same_surface`). The manager row in the array stays unit-tested |
| **the array running the brewery family** (generated rows resolve at run time; placed count caps the batch; `processingArrayEU` 1.0) | **tested** (slice 35, `0.1.34` at `7ec3f5b`) — in game one electric brewery in slot 4 brews 4 awkward potions from 4 water bottles, 1 nether wart and exactly 1 mB of blazing essence for exactly 4,000 FE (parsed FE 4000 → 0, batch 1, slot 2 = `minecraft:potion(minecraft:awkward) x4`, `active generated:brewing|minecraft:brewing/potion_water_nether_wart`), the empty-slot control with the same inputs parsed inert (FE 4000 and essence 1 intact, nothing taken); unit-tested (`the_array_brews_four_awkward_potions_for_one_placed_brewery`, `the_array_batches_two_breweries_for_twice_the_eu`). Supersedes slice 13's unit-only row. The generated canning/composter rows in the array are carried since slice 47 (the rows above) |
| **the array's acceptance gate** (which machine blocks its slot takes) | **tested** (slice 13) — the electric canning machine, electric composter and electric brewery are accepted (`the_array_accepts_the_electric_crafting_machines_this_port_registers`, which also refuses steam tiers, panels, boilers, farmers, batch controllers and unknown ids); the bending machine and alloy smelter families are **gated** — not ported in this package (their items are MI's), so the gate returns no family for them (deviation 34). The jar's default blacklist tag is empty (no data file), so no blacklist blocks acceptance here |
| **the array's mis-shaped / machineless controls** | **tested** (slice 13) — in game the array missing one top casing corner spends no FE, takes no inputs and runs nothing over 45 ticks with a canning machine in its slot, then forms and batches once completed (parsed `formed yes`); unit-tested (`a_misshaped_or_machineless_array_spends_nothing`) |
| **the processing array block and its two casing blocks** | **tested** (slice 13) — the controller is placed, formed and broken into its own item (26.3 loot; the placed canning machine spills from slot 4 as the engine spills container slots, deviation 9's shape); the casings are content blocks read back by the shape matcher. An unmodded game answers `Unknown block type` for the array |
| **the electric beacon's shapes** (four registered pyramids: metal layers + pipe centre column over a steel casing base; 34/83/164/285 members) | **tested** (slice 14, `0.1.13` at `11cd443`) — the pure rule generates every registered shape and matches a built shape block-for-block (gold counting as a beacon metal); in game the documented small shape forms (controller readout `formed yes`, shape 0). Unit-tested (`the_beacon_shapes_are_the_jars_pyramid`, `a_complete_beacon_shape_matches_and_a_wrong_block_breaks_it`). Hatch blocks in the casing layer are **not ported** (deviation 35) |
| **the beacon's potion cycle** (consume potion → glass bottle out; 256 EU/t per effect; effects applied every 80 ticks for `(9 + 2·layers)·20`) | **tested** (slice 14) — in game the applying fill's 32,000 FE spends to 0 with `minecraft:speed` applied to the player in range (read back through `ctl effects`: parsed FE 32000 → 0, slot 1 = `minecraft:glass_bottle x1`, the swiftness potion consumed); unit-tested at the exact per-tick cost too (`a_powered_beacon_consumes_one_potion_and_pays_256_eu_per_effect` — 2,560 FE for one paid tick, the effect landing on the boundary tick — and `the_beacon_refuses_water_and_instant_potions_and_charges_per_effect` — turtle master at 512 EU/t for 200 ticks). The 46-row vanilla potion table is regenerated from the pin's potion registry (`tools/gen_beacon_potions.py --check`); modded potions are **not carried** (deviation 37) **Superseded at 0.1.31**: the table and its generator are deleted and the family is gated — a potion in the slot is refused whole (deviation 45); the slice-14 applying leg is now the gated-refusal leg (`SELFTEST=beacon` inverts it, `EXIT:1`) |
| **the beacon's controls** (mis-shaped, beam-blocked, unpowered, out-of-range) | **tested** (slice 14) — in game: missing one metal block spends and takes nothing (`formed no` over 45 ticks at 32,000 FE); a stone in the beam column reads `beam no`, spends nothing and never looks at the potion; unpowered (beam clear, 0 FE) loads the 1,800-tick run upstream's tick order produces but spends, applies and counts down nothing; a player 40 blocks out (range 30) gets nothing across a full application boundary while the beacon keeps paying. Unit-tested (`an_unpowered_beacon_takes_the_potion_but_spends_and_applies_nothing`, `a_blocked_or_unformed_beacon_takes_spends_and_applies_nothing`) |
| **the electric beacon block** | **tested** (slice 14) — placed, formed and broken into its own item (26.3 loot); the casings are content blocks read back by the shape matcher. An unmodded game answers `Unknown block type` for the beacon. Its beam renderer, tinted sections, GUI and the fully-netherite advancement trigger are **not ported** (deviation 36) |
| **the machine chainer's line** (≤64-run scan: relays pass, machines join, first other block ends it, parallel/cyclic chainer fails all) | **tested** (slice 15, `0.1.14` at `11cd443`) — the pure rule scans a built line block-for-block (relays counted, targets named) and fails a bent cycle at the right chainer; in game a stone in the line reads `links 0` with the store held, and the relay in the line reads `links 2, relays 1, targets [72,100,18]`. Unit-tested (`a_chainer_scans_a_straight_line_through_relays_to_a_machine`, `a_chainer_stops_at_the_first_unlinkable_block_and_at_64`, `a_parallel_chainer_and_a_cycle_fail_everything`) |
| **the chainer's energy forwarding** (3x LV cable transfer a tick into the linked machines' buffers) | **tested** (slice 15) — in game exactly one canning cycle's 2,000 FE in the chainer's store forwards through relay + target: the chained canning machine's store spends back to 0 with the filled bottle in slot 2 read back through `ctl` info (parsed chainer FE 2000 -> 0, bottle and 350 mB consumed, product out through the target's container). Unit-tested (`one_cycle_of_fe_moves_through_the_chained_machine_to_zero`, `the_forwarding_is_capped_per_tick_and_bounded_by_each_targets_room` — 7,680 FE a tick, then per-target room) |
| **the chainer's controls** (unlinked, linked-unpowered, failed chain) | **tested** (slice 15) — in game: a stone first in the line holds the full 2,000 FE for 45 ticks and the target (bottle + 350 mB in place) takes nothing; the relay linked with an empty store moves nothing in 45 ticks. Unit-tested (`an_unlinked_unpowered_or_failed_chainer_moves_nothing`) |
| **the chainer's combined item/fluid handlers** (every linked machine's slots/tanks exposed at the chainer) | **blocked(no proxy container/tank handler registration)** — `block_container`/`block_fluids` declare only the block's own BE storage at `11cd443`; no registration proxies other BEs' slots/tanks (deviation 38) |
| **the machine chainer and relay blocks** | **tested** (slice 15) — placed, read back (`facing=east`), and broken into their own items (26.3 loot, 35 ticks each); an unmodded game answers `Unknown block type` for both |
| **the large configurable chest's pool** (54 `standardIOSlot(true)` slots, open both ways on every face) | **tested** (slice 17, `0.1.16` at `11cd443`) — a fresh chest reads `filled 0/54, output north, extract no`, slot 53 is the pool's last slot, and the container declares all 54 slots as inputs and outputs on all six faces. Unit-tested (`the_chest_is_54_slots_open_both_ways_by_default`, `the_chest_declares_54_slots_open_on_every_face`) |
| **a west-face push through the item capability** | **tested** (slice 17) — `itemput 5 … west cobblestone` answers `Inserted 5 of minecraft:cobblestone through the west face.` and the readout shows slot 0 = `minecraft:cobblestone x5`, filled 1/54. The brief's input-face → storage → output routing does not exist upstream (one pool, no routing); the push/storage half of its assertion is this leg, the output half is the nest below |
| **the tick's auto-extract to the configured output face** | **tested** (slice 17) — with extract off the east neighbour stays `filled 0/54` over 20 ticks and slot 0 keeps its stack; after `chestout … east on` the tick empties the source (`filled 0/54`, slot 0 empty) into the target's slot 0 (`minecraft:cobblestone x5`), and the stack leaves again through `itemtake` (`Extracted 5 … through the west face.`). Unit-tested (`chest_extractable_slots_skip_closed_and_empty_ones`, `chest_modes_close_a_slot_to_pipes_each_way`) |
| **a slot configured closed; an all-closed chest** | **tested** (slice 17) — `chestslot 0 … closed` then a west-face push of 3 answers `Inserted 3 …` with slot 0 still empty and the stack in slot 1 (`insert_closed [0]` read back), i.e. the capability refused the closed slot through `can_place_item`; all 54 slots closed, the same push answers `Inserted 0 …` and the chest reads `filled 0/54`. Unit-tested (`chest_admission_stops_at_the_slots_adjusted_capacity` — cap refusal included) |
| **the chest's saved configuration** | **tested** (slice 17) — unit-tested round-trip (`the_chest_config_round_trip_through_its_saved_form`, `the_chest_config_round_trip_through_the_saved_compound`); in game the east output, extract toggle and closed-slot list are read back from the saved compound by `info` across the leg |
| **the large configurable chest block** | **tested** (slice 17) — placed, read back (`filled 0/54` … `insert_closed […]`), and broken into its own item (26.3 loot); an unmodded game answers `Unknown block type` for it |
| **per-face input/output/closed modes** (the brief's west-in/east-out pointer) | **blocked(no per-face container admission hook)** — upstream has no per-face slot modes at all (`registerItemApi` ignores direction; the one directional state is the output face), and at `7ec3f5b` (re-verified slice 40) `ModContainer` faces are static at registration while `can_place_item` carries no face, so no face could be closed even as a deviation (deviation 40) |
| **the per-slot extract gate on the capability/hopper path** | **blocked(no can-take/extract admission hook)** — `surface.json` has no take/extract admission hook (re-verified slice 40 at `7ec3f5b`: the sole `can_take` hit is an unrelated BookView field) and `outputs` is static, so a hopper or pipe can still pull a configured-closed slot; the port's own auto-extract tick honours the toggle (deviation 40) |
| **locking a slot to one item** (`playerLocked`/`lockedInstance`), the GUI slot panel, the 9x6 menu and the sneak-wrench | the item lock is **tested** (slice 40, `0.1.38` at `7ec3f5b`): a slot locked to cobblestone (readout `locks [0=minecraft:cobblestone]`) admits cobblestone x5, refuses stone (falls to slot 1, locked slot stays empty), and admits stone into slot 0 again once cleared — the incoming item id resolves host-free via `item_key_id` in `can_place_item`. Unit-tested (`a_chest_slot_lock_admits_only_its_item`). The GUI/menu/wrench are **not ported** (no menu is declared; `chestslot`/`chestout`/`chestlock` are the command surface, deviation 4's shape); the player lock (interaction refusal) stays **blocked(no verified locked-interaction surface in this package)** (deviation 40) |
| **the universal transformer's buffer and capacity** (one store of `200 * max(from,to)` EU, LV/LV default) | **tested** (slice 18, `0.1.17` at `11cd443`) — a fresh transformer reads `0/64000 FE (0 EU), from lv to lv, output north, step-down`; set LV->MV it reads `0/256000 FE … from lv to mv, output west, step-up`. Unit-tested (`transformer_defaults_are_lv_to_lv_out_north`, `transformer_capacity_is_200_times_the_higher_tier`, `transformer_status_reports_the_dynamic_capacity`, `the_transformer_declares_the_ev_ceiling_both_ways`). The declared buffer is the static EV/EV ceiling (16,384,000 FE); the dynamic capacity rides in the saved config (deviation 41) |
| **the equal-tier tick** (step-down/equal branch: every face but the output, TO-tier neighbours only) | **tested** (slice 18) — 25,600 FE pushed through the energy capability (`Inserted 25600 FE through the south face.`) drains on the tick to exactly 25,600 FE in the west LV receiver (source parsed back to 0), with the east MV hatch (wrong tier) and the north receiver on the output face (LV, wrong face) both parsed at 0. Unit-tested (`transformer_output_faces_follow_the_step_direction`, `transformer_accepts_only_the_to_tier`) |
| **the step-up tick** (LV->MV: the output face only) | **tested** (slice 18) — 25,600 FE in drains to exactly 25,600 FE in the west MV hatch on the configured output face, with the east MV hatch (right tier, wrong face) and the north LV receiver (wrong tier) both parsed at 0; a superconductor pairing is refused (`Superconductor transformer pairs overflow the declared FE buffer; nothing was changed.`) |
| **the universal transformer block** | **tested** (slice 18) — placed, read back (`info` store/tiers/output/routing), configured through the `transformer` command and broken into its own item (26.3 loot); an unmodded game answers `Unknown block type` for it |
| **the from-tier admission on capability insert; the casing GUI slots/drops; the redstone gate; the item drain/charge use** | the redstone gate is **tested** (slice 41, `0.1.39` at `7ec3f5b`): mode high with no signal holds the filled buffer (6400 FE held, both receivers 0), a redstone block above opens it onto the east face only (6400 east, 0 west, buffer spent), readout `redstone high` — unit-tested (`a_redstone_gate_allows_by_its_signal_polarity`). Source-tier admission stays **blocked(no energy insert admission hook)** at `7ec3f5b` (re-verified slice 41), so any FE source fills any face (deviation 41); the casing slots stay blocked (MI tier hulls are not registrable in this namespace — `transformer`/`transformerrs` are the harness surface); the item exchange is **blocked(held-stack energy insert does not persist in use_item_on)** — drain direction persisted by both write routes in probes, charge direction by neither (slot write Ok with the applied stack carrying 1500 FE, held tool reads 0 after), so it was reverted rather than ship FE destruction (deviation 41) |
| **superconductor transformer pairings** | **blocked(ModEnergyBuffer capacity i32 overflow)** — `200 * 128,000,000` EU is 2.56e11 FE against an i32 declared capacity, the SV hatch's gate (deviation 41); the tick never auto-feeds a neighbour presenting no tier (foreign blocks), recorded with it |
| **electric tools: charge, mine, exact cost** (drill/chainsaw/saber/ultimate + quantum saber) | **tested** (slice 19, `0.1.18` at `11cd443`) — e2e: `toolcharge 40960` fills the held drill through its `ITEM_ENERGY` capability (read back `40960/98304000 FE`), one diamond ore mined with the diamond out spends exactly 20,480 FE (40960 -> 20480 parsed), a drained-flat drill's break drops nothing and spends nothing. Unit-tested (`tool_table_carries_the_jars_capacities_and_damage`, `charge_acceptance_clamps_to_the_buffer_room`, `uncharged_tool_refuses_and_pays_exact_costs`, `break_speed_is_zero_flat_and_setting_times_ten_charged`) |
| **electric tools: strip, hit, modes, 3x3, sweep** | **tested** (slice 19) — in game the charged chainsaw strips `oak_log` -> `stripped_oak_log` for exactly 20,480 FE and one landed hit spends the same; mode enchantments, the 3x3 area price/plane and the saber sweep are unit-tested (`tool_modes_cycle_and_carry_the_jars_enchantments`, `tool_mine_charge` area cases in `uncharged_tool_refuses_and_pays_exact_costs`) with the sweep travelling as the declared `nano_saber_sweep` general entity since slice 43 (upstream spawn point, velocity 3 a tick, segment clip, expanded-bbox hits, nano-sweep damage types, 200-tick discard; row travel computed in Part state because `teleport_to` does not place general rows at this pin), quantum sweep power `Integer.MAX_VALUE` carried (deviation 42). **Amended at 0.1.33**: strip and flatten resolve at run time (logs/bamboo tags + registry twin; turns_into_dirt_path + dirt_path existence), in game the charged drill flattens `grass_block` -> `dirt_path` for exactly 20,480 FE with plain dirt inert, and the steam saw's lit strips parse the same stripped block (slice 34). **Amended at 0.1.42 (slice 44)**: the wheel speed toggle landed through the `mouse_scrolling` hook sending the `speedstep` command (server clamp 1..10, `wheel_speed_step_clamps_to_the_jars_bounds`); in game the scroll-at probe stayed inert parsed while the speed stepped 5 -> 4 -> 5 clamped at 10 beside the inert toolset control. The wheel EVENT drive stays `blocked(no gameplay-scroll ctl route)` and the inventory secondary-click toggles stay `blocked(no headless inventory-click proof route)` (2a audit-closed, its code reverted whole) |
| **nano suit: equip, protection, abilities** (9 pieces) | **tested** (slice 19) — in game the nano helmet equipped and charged through its capability (`suitcharge head 40960`) grants `minecraft:night_vision` (read through `ctl effects`) while draining 40 FE/t, reads `protection 6 armor`, and flat grants nothing (`protection none flat`, effect gone). Unit-tested (`suit_table_carries_the_jars_capacities_defence_and_abilities`, `suit_thresholds_and_tick_costs_match_the_jar`) |
| **quantum suit/saber extras** (MI quantum attribute, infinite saber damage, creative-flight attribute) | **tested** (slice 42, `0.1.40` at `7ec3f5b`) — EI-namespaced `quantum_armor`/`infinite_damage` attributes declared (MI's ids unregistrable here), pieces grant +1 and the damage hook cancels rolled pieces/4 (suitless fall parsed 20.0 -> 11.0, full quantum set stayed parsed 20.0), the quantum saber's hit and sweep amounts are `Integer.MAX_VALUE` (golem 100.0 -> 0.0 by hit and by sweep, nano control 85.0); unit-tested (`quantum_armor_prevents_a_rolled_share_of_hits`, `infinite_damage_replaces_the_amount_only_for_the_quantum_saber`); pieces still ship the jar's empty defence map (0). **blocked(no creative-flight attribute)** for the modifier route — flight is driven through `PlayerAbilities.may_fly` in the tick instead (deviation 42) |
| **steam chainsaw: water fill** (use aimed at water → 18,000 mB; dry/stone aims fill nothing) | **tested** (slice 20, `0.1.19` at `11cd443`) — e2e: a fresh saw reads `water 0/18000`, a dry use on a log strips nothing and a stone aim fills nothing, then the water-block aim fills it to a parsed 18,000 mB. Unit-tested (`steam_chainsaw_fill_fuel_and_burn_match_the_jar`) |
| **steam chainsaw: fuel, strip and burn drain** (one fuel lights it; 5 water + 5 burn a tick; no second fuel while lit) | **tested** (slice 20) — in game two coal inserted (`steamfuel`) light on the first strip (`oak_log` → `stripped_oak_log`, store parsed x2 → x1, burn a positive multiple of 5, water fallen from 18,000 by 5s), the second strip while burning consumes none, and over a 20-tick window water and burn fall by exactly the same amount (50–250). Unit-tested in the same test (trigger only from out, tick clamps, relight from store) |
| **steam chainsaw: bucket auto-fill** (dry saw tops up from a water container in the inventory) | **tested** (slice 20) — in game at water 0 with a water bucket carried the saw reads back ≥17,000 mB and the bucket is emptied to a plain bucket (the drained-source fix for upstream's undrained `tryFillWater`, deviation 43) |
| **steam chainsaw: dig, drops, silk, shear, hits** | **unit-tested** (slice 20) — `steam_break_speed` (8 correct / 1 / 0 unusable), the flat no-drops and attribute clearing and silk-on enchantment ride slice 19's hooks on the stack's own state; the strip leg proves the usable dig in game. Shear and hit fuel-lighting share the strip's `use_fuel` rule |
| **robot auto feeder: feed cycle** (hunger ≤ 18, ≥256 EU, one canned food, tin can back) | **tested** (slice 20) — in game at food level 10 with 2,560 FE charged and 3 canned food carried, one feed window takes the level to 12 (parsed `ctl state` food), the feeder reads 0 FE (exactly 256 EU spent), canned food 3 → 2 and one tin can back in the inventory. Unit-tested (`robot_feeder_numbers_match_the_jar` — capacity 655,360 FE, cost 2,560 FE, trigger 18) |
| **robot auto feeder: controls** (no food, full, flat) | **tested** (slice 20) — in game: hunger 10 with no canned food holds 10 and 2,560 FE over 45 ticks; food level 20 with food and charge spends and eats nothing; hunger 10 flat (0 FE) eats nothing |
| **feeder nested extraction + Curios shoulders slot** (bundle contents, container contents, mod-slot contents) | **bundle route tested** (slice 45) — in game: a bundle holding 2 canned food feeds the hunger-10 player to 12 for exactly 2,560 FE and parses back `[tin_can, canned_food x1]` with no loose canned food or tin can; `blocked(no ITEM_ITEMS handler for vanilla items)` for `minecraft:container` (the pin says "vanilla's items have none") and `blocked(no mod-slot contents surface in this package)` for Curios; the main-inventory extraction upstream also performs is ported (deviation 43) |
| **steam chainsaw GUI fuel/water click; fuel crafting remainder** | **blocked(no inventory-click transfer hook)** for the click insert (`container_click` is cancel-only, `item_stacked_on_other` contract=cancel — harness `steamfuel` instead); the crafting remainder on a consumed fuel is **tested** (slice 46, `0.1.44` at `7ec3f5b`): upstream's `consumeFuel` reinserts it through the containing-item slot with ignoreFilter/ignoreLock, so a burnt lava bucket leaves `minecraft:bucket x1` in the store (parsed), the store then refuses coal, and `steamtake` extracts the bucket so coal inserts again; `SELFTEST=steamremainder` inverts the bucket assertion. Unit-tested (`a_burnt_fuel_leaves_its_crafting_remainder_in_the_store`) |
| **the tesla tower's shape** (five winding tiers of the 212-block, 17-layer template) | **tested** (slice 16, `0.1.15` at `11cd443`) — the pure rule decodes every registered tier (212 members: 23 S, 16 P, 129 T, 44 winding) and matches a built shape block-for-block; in game the copper shape forms (parsed `formed yes`, shape 0) and missing one silver block reads `formed no`. Unit-tested (`the_tower_shape_is_the_jars_212_blocks_over_17_layers`). The shape's energy-hatch blocks are **not ported** (deviation 39) |
| **the tower/receiver cycle** (drain 640 FE, then 15,360 FE over the range cube at the same voltage) | **tested** (slice 16) — in game one cycle spends a 16,000 FE fill to 0 with the LV receiver reading back exactly 15,360 FE through `info` and drained through the capability. Unit-tested (`a_linked_in_range_receiver_gains_the_exact_fe`, `tesla_distribution_shares_fairly_after_the_smallest_room`) |
| **the coil cycle** (drain 20 FE, transfer 2,560 FE/t, range 32) | **tested** (slice 16) — in game a 2,580 FE fill spends to 0 with its receiver reading back its 1,280 FE fair share beside the LV hatch. Unit-tested with the tower cycle |
| **the tesla controls** (unpowered, mis-shaped, wrong voltage, out of range) | **tested** (slice 16) — in game: an unpowered tower fed nothing over 20 ticks; a tower missing one silver block held its 16,000 FE whole; the MV hatch beside the LV tower read `link mismatching_voltage` and took 0 FE across the powered cycle; the LV receiver 37 blocks past the range read `link no_link` and took 0 FE. Unit-tested (`out_of_range_wrong_tier_and_unpowered_receivers_gain_nothing`, `tesla_check_reads_voltage_first_then_range`) |
| **the coil, tower, receiver (LV) and hatch (LV/MV/HV/EV) blocks, five windings, polished silver casing** | **tested** (slice 16) — placed, read back (`info` buffers/limits/links) and broken into their own items (26.3 loot); an unmodded game answers `Unknown block type` for all thirteen. Hatch buffers read 192,000 / 768,000 / 6,144,000 / 49,152,000 FE (unit-tested `the_tesla_blocks_declare_their_buffers`) |
| **tesla linking (calibrator selection)** | **tested** (slice 21, `0.1.20` at `11cd443`) — the slice-16 gate read only the read-only use-event field; the inventory slot behind the hand is writable from the use hooks (slices 19-20), so sneak-use selects the tower's key onto the held calibrator, plain use saves it on the receiver, and the parsed `info` link flips `no_link` to `success` with slice 16's exact FE cycle (tower 16,000 to 0, receiver 0 to 15,360) while the unlinked powered control stays inert. Unit-tested (`tesla_network_keys_name_their_transmitter`, `an_unlinked_receiver_gains_nothing`). The offhand placement link is **tested** (slice 30, `0.1.29` at `11cd443`): a receiver hand-placed with the selected calibrator in the offhand reads `link success` on its first readout and takes its exact FE share of a powered cycle, while the empty-offhand control stays `no_link` at 0 FE under power (gate `offhandlink-0.1.29/gate.log`; unit-tested `an_offhand_selection_links_a_placed_receiver_only`). The hatch replace-swap is **tested** (slice 31, `0.1.30` at `11cd443`): gate `hatchswap-0.1.30/gate.log` (every part expressible over the declared tiers); a linked LV hatch swapped by hand to MV with the electrum-selected calibrator in the offhand reads `link success` on the MV tier at its exact carried 12,345 FE (the offhand key overwrote the carried copper key), while an unlinked LV hatch swapped with a selection-free offhand reads `no_link` at its exact carried 6,789 FE inert under one powered electrum cycle (2,560 drain + 61,440 FE to the swapped hatch, parsed); swapping into the superconductor hatch is **blocked(ModEnergyBuffer capacity i32 overflow)**. Unit-tested (`a_hatch_swap_carries_buffer_and_link_and_takes_the_offhand_key`) |
| **handheld + player receivers** | **tested** (slice 22, `0.1.21` at `11cd443`) — plain use on the copper tower selects its key onto the handheld stack (tower readout then feeds the carrier, `receivers 1` parsed); one tower cycle parsed exact (tower 16,000 → 0 paying the 640 drain, the carrier's flat drill 0 → 15,360 FE through its `ITEM_ENERGY` capability, the still-unlinked block receiver 0); a cleared selection and an out-of-range carrier (37 blocks past the source) stayed flat under power (drill 0 FE, tower below its fill by drain alone) with no voltage check (an MV tower feeds a carrier — unit-tested). Unit-tested (`the_handheld_receiver_is_the_jars_item`, `a_carriers_inventory_charges_sequentially_not_fairly`, `a_linked_carrier_takes_its_fair_share_of_one_tower_cycle`, `an_unlinked_or_out_of_range_carrier_gains_nothing`, `a_carrier_has_no_voltage_check`). The modslot-contents part is **blocked(no mod-slot contents surface in this package)** (deviation 39) |
| **interdimensional upgrade** | **tested** (slice 29, `0.1.28` at `11cd443`) — gated first (`teslaupgrade-0.1.28/gate.log`): the slice-16/21 `blocked(no tower upgrade-slot surface)` verdict is overturned (the controller-container surface carries the slot); the item is registered (stick template, max_stack_size 1, rarity epic, jar model/texture byte-identical 891 B), right-click on a formed copper tower consumes one copy from the hand into the empty slot (parsed inventory 1 -> 0, readout `upgrade extended_industrialization:tesla_interdimensional_upgrade x1`), and the linked far receiver past the copper range reads `too_far` inert through a powered cycle without it (near receiver takes the whole 15,360 FE) then `success` with it, taking its exact 7,680 FE fair share of one upgraded cycle beside the near receiver (tower 16,000 -> 0 paying the 640 drain). `SELFTEST=teslaupgrade` inverts (`EXIT:1`). Unit-tested (`an_interdimensional_tower_skips_range_but_voltage_still_gates`, `an_upgraded_tower_transmits_to_an_out_of_range_receiver`, `the_upgrade_slot_takes_the_upgrade_only_into_an_empty_slot`, `the_tesla_blocks_declare_their_buffers`). The slot's item-id admission filter is `blocked(no item-id resolution in can_place_item)` (any stack may enter; only the upgrade counts) and cross-dimension reception is **blocked(LevelRef::capability)** and **blocked(BlockEntityRef::merge_data)** (gate `crossdim-0.1.29/gate.log`: the parked-level scan/read is expressible, both FE writes are in-place-only; deviation 39) |
| **the superconductor receiver hatch** | **blocked(ModEnergyBuffer capacity i32 overflow)** — its `30 * 20 * 128,000,000` EU buffer is 7.68e11 FE, past the declared i32 capacity (deviation 39); the superconductor tower tier likewise saturates its FE rates at i32 in the runtime constructor, unit-recorded in `the_tesla_numbers_are_the_jars` |
| **the lethal tesla coil** (damage box, eu/8 a hit every 20 ticks) | **tested** (slice 21) — the `tesla` damage type registers from this package's content datapack file (probed: `/damage` applied 1.0, cow 10.0 to 9.0, matching the generic control) and the LV coil hurts its in-box cow 10.0 to 8.0 to 6.0 at exactly 40 FE a hit, unpowered and out-of-box controls untouched, the block dropping itself; the player keeps 20.0 with the toggle off and drops to 18.0 with it on. Unit-tested (`the_lethal_coil_pays_40_fe_and_hurts_every_20_paid_ticks`, `the_lethal_coil_freezes_its_counter_while_unpowered`). The placer exclusion is **tested** (slice 33, `0.1.32`): a hand placement records the placer (readout `placer recorded`), and with the toggle on the placer keeps parsed 20.0 health over three paid hits (120 FE) while the in-box cow falls 10.0 -> 8.0 -> 6.0 -> 4.0 at exactly 40 FE a hit; the setblock differential (readout `placer none`) hurts the same player 20.0 -> 18.0 as a non-placer, with out-of-box and unpowered controls inert. Unit-tested (`the_lethal_coil_excludes_its_placer_only_with_the_toggle_on`, `the_lethal_placer_uuid_string_round_trips`). The fake-player source is **tested** (slice 36, `0.1.35` at `7ec3f5b`): with a placer recorded, the hurt's direct and causing entity is the fake player `Tesla` built from that UUID (readout `fake Tesla <placer uuid>`, parsed exact against the coil block entity's saved `placer` string), the in-box cow dies at exactly 40 FE a hit and the placer keeps parsed 20.0; with no placer recorded the readout is `fake none` and the setblock differential hurts the player 20.0 -> 18.0. Unit-tested (`lethal_fake_player`). The kill advancement is **tested** (slice 37, `0.1.36` at `7ec3f5b`): when the hurt kills and a placer is recorded and online, the criterion `extended_industrialization:killed_by_lethal_tesla_coil` fires on the real placer and its entity predicate is evaluated against the killed entity (readout `killcrit passed|mismatch|none` persisted on the coil) — a wither kill passes and grants the shipped kill-wither advancement (completed in game), a cow kill fires but mismatches, a placerless kill credits nobody. Unit-tested (`a_lethal_kill_only_matches_the_criterions_entity_type`, `the_kill_criterion_readout_names_each_test_outcome`). The enchantment-module surcharge is **tested** (slice 38, `0.1.37` at `7ec3f5b`): the looting module (the tag's one member) fits the coil's new one-slot container by hand use (readout `module extended_industrialization:looting_module`, mirrored onto the BE for the tick), and at the coil's fixed LV tier the datamap fallback surcharges each hit by 32 EU = 320 FE — **360 FE a hit** parsed exact (1800 -> 1440 on hit 1, readout `at 360 FE`), the kill still crediting fake `Tesla <placer uuid>` with killcrit mismatch and the placer kept at 20.0; a module-less hand coil is the plain 40 FE control. Unit-tested (`a_fitted_looting_module_surcharges_the_lethal_tick`, `a_surcharged_coil_only_hurts_when_it_can_pay_the_whole_cost`). Applying the module's enchantments to the fake's held diamond sword (upstream `EIDamageTypes:48-54`) is **blocked(fake_player online-UUID refusal)** since the slice 39 audit (2026-12-15): the pin's `fake_player` returns None for the placer's UUID while the placer is online, so no fake exists to hold the sword in the provable case (the enchantments component write route itself is verified in the slice 39 gate); consequently, when the placer is online the hurt also carries no causing entity in practice — the `fake Tesla <placer uuid>` readout names the recorded placer, and the kill criterion still fires on the real placer (deviation 39) |
| **the tesla particle generator + arc/beam renderer, singing coil, casing hulls, receiver priority GUI** | **not ported** — client-only rendering/sound (the particle generator's whole behaviour) or GUI surfaces with no server state here (deviation 39) |
| nano suit, electric tools | **not ported** — item/armour components and a client renderer |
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

**The three panels' loot tables carry the same 1.21.1 shape** (`bonus_rolls: 0.0` beside the plural
`conditions`), so they are repaired the same way and the e2e breaks each of them with a stone
pickaxe, asserting its own item in `drops`.

**The two boilers' tables carry it too** (`data/extended_industrialization/loot_table/blocks/
{bronze,steel}_solar_boiler.json`, same `bonus_rolls` + plural array), repaired the same way; the
e2e breaks both and asserts each drops its own item. `ports/tools/check_261_dialect.py` reports
**6** recipe/loot files, every one in the 26.3 dialect, and every `requires_tool` block has a
mineable tag.

**The steam chainsaw's auto-fill never drains its water source.** `tryFillWater`
(`SteamChainsawItem.java:425-448`) fills the saw to 18,000 mB whenever a carried stack's
fluid handler totals at least 1,000 mB of water, and takes nothing from it — so one water
bucket in the inventory is an endless supply, refilling every time the charge burns dry.
The port extracts the 1,000 mB it fills (the bucket handler empties to a plain bucket) and
the e2e proves the drained bucket. Worth an upstream report at the next pack bump.

**The extractor eats a honey level a full tank never pays for.** `HoneyExtractorBehavior.operate()`
drops the hive's `honey_level` by one **before** measuring the tank's remaining space
(`min(multiplier × 1000 / 5, fluidStack.getRemainingSpace())`), so a full (or nearly full) tank
collects little or nothing while the level is already gone. The port fixes it minimally: the
level is taken only when the whole 400 mB fits, so a full tank costs the pumping ticks upstream
charges anyway but never the hive's honey (`a_full_tank_keeps_the_honey_level`). A user notices
only in the case upstream loses honey. Worth an upstream report at the next pack bump.

## Deviations and gaps (slices 1–3)

1. **No crafting recipe** for the machine, the panels or the cells (see Content); the creative tab
   is the entry point.
2. **4 of the jar's 4 canning data recipes** (slice 5 added the honey pair). The machine's
   runtime-generated families are carried for the rows over registered items (slice 23:
   45 canned-food rows and the water/lava bucket pairs); the blocked remainder is
   deviation 44.
3. **No data-driven machine recipe type.** The pin offers no machine-recipe registry (the recipe
   *kind* API is for the crafting table), so the two canning recipes are a `const` table in
   [`src/runtime.rs`](src/runtime.rs) with each row's jar path in a comment.
4. **No menu/GUI** on any block. The containers and the command are the interfaces.
5. **No block entity write from another entity's tick.** A panel writes only its own payload.
6. **The panels have no `active` state, light, particles or orientation**; their model is a plain
   cube with the jar's top and side overlays.
7. **The panels do not push their FE out** (`EnergyHelper.autoOutput`) and have **no redstone
   control**; the extract capability is the automation path and they always run.
8. **Distilled water is declared** (slice 4). Filling it through the pin's tank capability is
   attempted first; where the capability refuses a mod fluid, the `fluid` command writes the
   entity's saved `fluids` compound instead — the same compound the panel/boiler ticks and the
   capability read back, so the tank is real either way. A cell that outlives its panel keeps
   its wear on the stack.
9. **Breaking a panel spills its cell** as a second drop (`drops` shows both the block and the
   cell): the engine spills a mod container's slots, where upstream's machine would carry its
   inventory in the item's components. Recorded, not fixed; the canning machine's awkward potion
   drops the same way.
10. **A panel's buffer, like the machine's, is not carried on the item** when broken.
11. **Recipes are not re-read on `/reload`** — there is nothing to re-read while the canning table
    is a `const`.
12. **The rest of the mod**: every family in the coverage table above.
13. **The boilers' steam is `extended_industrialization:steam`**, not upstream's
    `modern_industrialization:steam`: the parent port has no steam fluid and another mod's namespace
    cannot be declared. The tank, the capability and the drain are real; only the id differs.
14. **The boilers do not push steam out** (`MachineInventoryComponent.autoExtractFluids` every
    direction); the fluid capability is the automation path, as the panels' energy capability is.
15. **The axe takes no damage** when it scrapes a boiler: the click's stack is read-only in
    `use_item_on`, so the port cannot wear it. The reset itself is proven in game.
16. **No GUI, no `active` model state, no orientation** on the boilers: the readout and the tanks are
    the interface.

17. **The extractor's redstone control (slice 49, `0.1.47`) and its fluid auto-extract (slice 53,
    `0.1.51`) are ported**: a fitted module gates the whole harvesting tick as
    `RedstoneControlComponent.doAllowNormalOperation` does (no module always runs, a low-signal
    module only with no neighbour signal, a high-signal one only with one), and the saved module
    word reads and writes `exRs` (the `extractorrs` command is its harness surface, like
    `panelrs`). Every tick, outside the redstone gate, `MIInventory.autoExtractFluids` pushes the
    honey output tank into the fluid handler of the neighbour on the saved output face - upstream's
    `outputDirection`, a face separate from the hive-facing `facingDirection` - saved as `exOut`
    (north by default; the `extractorout` command stands in for MI's wrench). Both extractors share
    it; the steel twin pushes its honey output tank only, never its steam input. The `extractFluids`
    GUI toggle is not carried (no GUI): the push always runs, as the panel's auto-output does.
18. **The extractor's model is not directional**: the port-authored cube carries the front overlay
    on its north face and the side overlay on its east face, while the machine's working direction
    is its `facing` state. The behaviour follows `facing`; only the picture does not rotate.
19. **No crafting recipes** for the extractor (see Content): the creative tab is the entry point.
20. **The waste collectors are ported** (slice 10, `0.1.9`): the bronze/steel/electric twins
    sharing the steel extractor's machine class (`SteamFluidHarvestingMachineBlockEntity`,
    manure out) on slice 6–7's fluid-harvesting framework — see deviation 26 for what is left.
21. **The composter's generated family covered vanilla compostables only** (slice 8), as
    first shipped. **Superseded at 0.1.31 (slice 32, mojangtables gate):** the chance is now
    resolved per input item at run time (`Host::item_compost_chance`), so any item any
    loaded pack makes compostable composts here — upstream's registry-wide generation,
    through the pin's resolved read instead of a shipped 122-row table.
22. **The composter's model is not directional and has no `active` state** (casing cube, jar
    front and top overlays as thin quads, as the other machines here); upstream's `active`
    front/top variants are carried as textures but not shown.
23. **No crafting recipes for the composters or the mulch** (see Content); the creative tab is
    the entry point, and the mulch item is a stick-template stand-in without upstream's food
    component (it exists so the manager recipe can take it).
24. **The brewery's generated family covered vanilla brewing recipes only** (slice 9), as
    first shipped. **Superseded at 0.1.31 (slice 32, mojangtables gate):** the rows now read
    at run time from the brewing recipes in force (`Host::recipes_of_type`), so a brewing
    file any loaded datapack adds brews here too. A modded brewing *code* recipe with no
    datapack file still has no file to read — at this pin brewing recipes are files, so the
    remaining gap is only as wide as that.
25. **The recipe machines' slots hold a full stack (64), and a stack put above its item's own
    limit carries a `max_stack_size` patch to 64.** Vanilla potions stack to 1, so a
    vanilla-capped slot could never hold the brewery's four-potion input (four potions and a
    reagent across three input slots), and the pin's block-entity writeback rejects a tick
    snapshot holding `count > max_stack_size` outright — measured in game: without the patch
    the finishing tick was rejected every tick and the machine froze at 392/400 EU. The patch
    rides on the brewed stack (a player who takes it can stack those potions to 64); placing
    a 4-stack of potions by hand still needs a data/command path at this pin, because
    `/item replace … 4` refuses ("can only stack up to 1") and container inserts cap at the
    item's limit — the tick itself reads any count.
26. **The waste collectors: the electric twin's redstone control (slice 50, `0.1.48`) and the three tiers' fluid auto-extract (slice 53, `0.1.51`) are ported; their `active` model state is not** (deviation 17's shape for the harvesting framework): upstream's electric twin wraps its consumer in a `RedstoneControlComponent` (default ignore) and both twins auto-extract fluids in the output direction; a fitted module now gates the electric twin's whole tick (no module always runs, a low-signal module only with no neighbour signal, a high one only with one), its word saved under `wsRs` (the `wastecollectorrs` command is the harness surface, like `extractorrs`), and every tier pushes its manure output tank into the neighbour on the saved output face (`wsOut`, north by default; `wastecollectorout` is the wrench surface), a pipe no longer being the only way out. The model is a plain tier casing cube with the jar's top overlay; upstream's `active` top variant is carried as a texture but not shown. No crafting recipes (see Content); the creative tab is the entry point.
27. **The farmers declare their slots and tanks on the controller, not on hatches in the
    shape** (slice 11): upstream's item-input, item-output, fluid-input (and electric,
    energy-input) hatches are separate blocks matched into the pipe layer
    (`HatchTypes` in `ShapeWrapper.complete`), each with its own inventory and tank size.
    No hatch block exists in this port, so the pipe layer must be pipe casing blocks and the
    controller carries the equivalent surface (2 inputs, 2 outputs, steam/water tanks, one
    LV buffer) — the shape a player builds differs by those hatch blocks, and what a pipe or
    hopper connects to is the controller. The casing blocks are this package's own
    (`extended_industrialization:bronze_plated_bricks`, `…:bronze_machine_casing_pipe`,
    `…:steel_machine_casing`, `…:steel_machine_casing_pipe`): upstream's are MI's
    (`modern_industrialization:…`), and a package may only own its namespace, as with the
    steam fluid (deviation 13). The shape index was fixed at the smallest (0) on both tiers
    until slice 62 (`0.1.60`): upstream cycles shapes in its GUI `ShapeSelection` (not
    ported, deviation 4's shape), and since then the runtime matches the built tower against
    the registered templates smallest-first and the matched index drives the disc, line and
    quadrant geometry (the processing array's discipline, deviation 33); the runtime
    generates every registered size.
28. **The farmers' tilling task is ported since slice 57 (`0.1.55`)**; **hydrating since slice
    52 (`0.1.50`)** and **fertilizing since slice 54 (`0.1.52`)**:
    `TillingFarmerTask` runs first in the task order: only with the saved `tilling` toggle on
    (upstream's GUI checkbox; `farmertill <pos> on|off` is its harness surface here) and 50 mB of
    water present (a `consumeWater` simulate check — the task itself spends **no** water, contrary
    to a first reading of "paying per tile like hydrating"; the artefact governs), it walks the
    disc tiles and sets the first dirt-tag tile a diamond hoe would change to the hoe's 26.3
    result (dirt/grass path → farmland at moisture 0 when air is above, coarse dirt → dirt, rooted
    dirt → dirt), one operation a run. Proved in game (slice 57): the tilled tile read
    `moisture=7` after the hydrating task watered it for 50 mB, with the toggle-off and water-less
    twins keeping their dirt. `FarmlandTrampleEvent` cancellation and the
    `FarmlandLoseMoistureEvent` handler are carried since slice 64 (`0.1.61`): both act only with
    the tilling toggle on and the position on the farmer's disc (`FarmerComponent`'s two
    listeners), the trample one cancelling outright and the moisture one cancelling only while
    50 mB of water is available and then spending it. Two pin-forced shapes are recorded there:
    the listeners see the disc through a cache the farmer's tick publishes (the trample event is
    given no level at all, the moisture event only a read-only one -
    `ports/_shared/evidence/extended_industrialization-topup-0.1.60c/gate.md`), and the moisture
    spend is a one-tick deferral (the listener queues 50 mB and the next farmer tick pays it from
    its water input), where upstream pays inside the event.
    `HydratingFarmerTask` waters a farmland tile below
    moisture 7 to 7, paying 50 mB of water a tile out of the water input
    (`FarmerComponent.consumeWater`) on the every-tick interval (one operation a run),
    proven in game on the electric farmer (the tile read `moisture=7`, the info line
    `water 500 -> 450 mB`, FE `32000 - 640` per process tick; a water-less twin stayed dry
    at moisture 0). `FertilizingFarmerTask` scans the fluid inputs for a fertilizer (the
    jar's potency data map: npk 30 mB a charge and a grow every 10 process ticks,
    composted manure 150/25, manure 300/25), bone-meals one growing crop per charge (else
    random-ticks it up to `farmerFertilizerMaxRandomTicks` 80), and saves its tick rate and
    charges; electric only. A charge is taken only when the whole potency amount is present
    (a partial tank is not drained for nothing). Proved in game: the wheat tile grew on the 10th paid tick with
    the info line parsing `fertilizer 470 mB` (500 - 30), while a fertilizer-less twin
    paid the same ticks and left its wheat at age 0. Tilling is off by default upstream
    (`tilling` starts false); the `farmertill` command is its toggle's surface here (the GUI
    checkbox is not carried). The farmer ticks its
    harvesting and planting tasks on upstream's process intervals and task order, and spends
    its EU on every paid tick whether or not a task fires, as upstream does. A crop whose
    drops do not fit is left standing, but its loot roll is not cached as upstream caches it
    (`HarvestingFarmerTask.cachedDrops`): the next interval re-rolls, which is observable
    only in the world's random sequence.
29. **Tree harvesting is ported since slice 59 (`0.1.57`), detected from block reads**;
    **growing-plant harvesting since slice 58 (`0.1.56`)**: upstream's `TreeHarvestable`
    matches a tile whose tree it recorded earlier from a `TreeGrowthEvent` (the blocks above
    the origin, sorted top-down, saved under `trees` and dropped after the harvest; the
    origin must stand on a dirt tile of the farmer's map). The pin has no tree-growth event
    (`surface.json` carries no growth event; the sapling's grow is engine-internal), so the
    port detects the tree itself: the tile's crop cell is a `minecraft:saplings`-tag block
    (the farmer's own sapling, taken with the tree) or a `minecraft:logs`-tag trunk (a tree
    that has already replaced its origin), a trunk of 2+ logs stands above it (walked at
    most 32 up), and the canopy is every `minecraft:leaves`-tag block reachable from the
    trunk (breadth-first, capped at 256 blocks). A single log over a sapling is no tree.
    The blocks are sorted top-down (upstream's reverse y order), then x and z, so the drop
    rolls are deterministic; upstream's saved `trees` map has no counterpart because there
    is nothing to save - the tree is re-read each interval. The harvest then rolls each
    block's loot on its own and leaves each block as its fluid's block, as every family does.
    `GrowingPlantHarvestable` (upward-growing plant columns) is carried: any
    `GrowingPlantBlock` with `growthDirection == UP` (the 26.3 census from the prepared
    root's `block-behaviours.json`: kelp, kelp_plant, twisting_vines,
    twisting_vines_plant), scanned `y = 0..=26` up from the tile's crop cell, taken whole
    only at 2+ blocks (top-down), each block's loot rolled on its own, and each harvested
    block left as its fluid's block (`createLegacyBlock`: water under kelp, air for a plant
    in air). The farmer's model has no `active` front/top variant
    (the jar's active overlay textures are carried but not shown). The electric farmer's
    redstone control **is ported since slice 51 (`0.1.49`)**: a fitted module gates the whole
    tick (deviation 17/26's shape; saved under `fmRs`, the `farmerrs` command is the harness
    surface), and its **enchantment module since slice 54 (`0.1.52`)**: the looting module
    (the one farmer-tag member this package registers) fits through `farmerenchant`, adds
    its LV fallback 32 EU to every paid tick and enchants the harvest tool with looting +
    fortune at level 1, whose looting bonus rolls 0..level per drop stack. The silk touch
    module (the tag's other member) is `blocked(extended_industrialization:silk_touch_module
    not registered in this package)`. Its upgrades are not ported.
30. **Planting carries block items and the crop seed family** (slice 11; seeds slice 60):
    upstream's `StandardFarmerPlantable` also requires a `BlockItem`, but its tag admits seeds
    and crops carried as items (carrots, potatoes, wheat excluded by the tag's own remove list)
    whose placement is special-plantable territory (`SpecialFarmerPlantable`); this port plants
    the block items of the tag (cactus, sugar cane, bamboo, fungi, saplings) and, since
    `0.1.58`, the `#minecraft:villager_plantable_seeds` crop items (wheat_seeds, potato,
    carrot, beetroot_seeds, torchflower_seeds - pitcher_pod left out because
    `PitcherCropBlock` is a double plant and the farmer writes one cell - each resolved to
    the block it names through `Host::item_block` and required to stand on farmland, the one
    block the 26.3 `supports_crops` tag holds). **The planting mode is carried
    since slice 55 (`0.1.53`)**: `ALTERNATING_LINES` (the electric farmer's default) plants a
    tile only the type its line selects (`line % plantables.size()`, the line being
    `|world x - the template disc's minimum x|` as upstream's `FarmerTile.line` computes it),
    and `AS_NEEDED` (the steam farmer's fixed mode; the electric one can switch) keeps the
    first-suitable-tile order. `QUADRANTS` is carried since slice 56 (`0.1.54`): a tile plants
    `plantables[quadrant % size]` over `FarmerBlockMap.quadrant` around the block behind the
    controller (the exact upstream if-chain; the centre block itself has no quadrant, as upstream
    throws there, and no disc tile can stand on it), with `farmer_tile_quadrant` as the pure rule.
    A saved mode name the port does not know loads as the tier default. A locked-but-empty
    input slot is not carried (no locked slots here), so upstream's `includeEmptyStacks`
    nuance for alternating lines has no observable member.
    **Since slice 61 (`0.1.59`) the remaining tag members are planted**: sweet berries, the
    azalea/flowering-azalea/poplar saplings and kelp, each gated by its own 26.3 survival
    rule read from the world's tags through `FarmerGround` (`VegetationBlock.mayPlaceOn`
    for the vegetation plants, `AzaleaBlock`'s for the azaleas, `GrowingPlantBlock`'s
    water-and-support rule for kelp). `#c:seeds`/`#c:crops` members with no 26.3 provider
    stay unported.

31. **The batch machines declare their slots, tank and buffer on the controller, not on
    hatches in the shape** (slice 12): upstream's item-input, item-output and fluid/energy
    hatches sit in the flagged layers (`HatchFlags` in `EIMachines.java:145-210`), each with
    its own inventory, tank or buffer, and the steam tiers' steel upgrade hatch raises their
    base EU from 2 to 4. No hatch block exists in this port, so the flagged layers must be
    casing/coil blocks and the controller carries the equivalent surface (2 inputs, 2
    outputs; one locked 16-bucket steam slot on the steam tiers; one LV 32,000 FE buffer
    on the electric tiers) — the shape a player builds differs by those hatch blocks, and
    a steam tier always runs at the bronze rate. The casing/coil blocks are this package's
    own (`fire_clay_bricks`, `heatproof_machine_casing`, `cupronickel_coil`,
    `kanthal_coil`, `steel_plated_bricks`): upstream's are MI's (the steel plated bricks
    are EI's own upstream, carried here in this namespace), and a package may only own its
    namespace, as with the steam fluid (deviation 13). The electric furnace's active coil
    tier is whichever registered shape matches, not a GUI selection (deviation 4's shape);
    its upgrades, redstone control, overdrive and the steam tiers' overclock catalysts are
    likewise not ported, so EU costs are the flat transformed rates.
32. **The batch recipe tables cover the plain deterministic rows only** (slice 12): the
    furnace's tag-ingredient smelting rows (the three nugget rows) are not carried, as the
    pure runtime cannot enumerate a tag; the macerators carry the MI jar's 13 plain
    vanilla rows, so the tag-input rows (`c:dusts/lapis`, `minecraft:wool`) and every
    MI-material row (ores → crushed/dust, ingot → dust, the dust chains) do nothing here —
    those items are the parent port's registry, not this package's. The batch sizes are
    upstream's config defaults (8/8/16, coil tiers 16/32, EU 75%); the config file itself
    is not read. **Amended at 0.1.31 (slice 32):** the furnace half of this row is closed —
    smelting recipes now resolve at run time with the game's own ingredient test, tags
    included, so the three nugget rows run; the macerator half stands (deviation 47).
33. **The processing array declares its slots, tanks and buffer on the controller, not on
    hatches in the shape** (slice 13): upstream's energy-input (front layer), item/fluid-input
    (top row) and item/fluid-output (bottom row) hatches sit in the flagged casing positions
    (`HatchFlags` in `ProcessingArrayBlockEntity`'s static builder), each with its own
    inventory, tank or buffer, and its machine slot is a GUI slot. No hatch block exists in
    this port, so the flagged layers must be casing blocks and the controller carries the
    equivalent surface (2 recipe inputs, 2 outputs, the machine stack in slot 4; one locked
    pair of 16-bucket recipe tanks; one LV 32,000 FE buffer) — the shape a player builds
    differs by those hatch blocks, and a pipe or hopper connects to the controller. The
    casing blocks are this package's own (`clean_stainless_steel_machine_casing`,
    `stainless_steel_machine_casing_pipe`): upstream's are MI's. The active shape is
    whichever registered template matches (the smallest first), not upstream's GUI
    `ShapeSelection` (which also refuses a shrink below the placed count; here the placed
    count is clamped to the matched shape's cap instead); the runtime generates every
    registered size. Upgrades, the redstone control and overdrive are likewise not ported.
34. **The array's accepted families are the ones this port registers** (slice 13): upstream's
    slot accepts the electric tier of every `ElectricCraftingMachineBlockEntity` family —
    bending machine, alloy smelter, canning machine, composter, brewery. This package
    registers only the electric canning machine, electric composter and electric brewery,
    so those three families run in the array and the bending machine and alloy smelter are
    gated (`ArrayFamily::from_machine_id` answers `None` for them, as for every other
    block): their recipes name MI plates/items this campaign's MI port does not register,
    and the families themselves are not ported at all. The composter and brewery families
    are proved at the runtime level only (coverage table); the in-game array leg carries
    the canning family. **Re-derived at the bendingalloy gate (pin `11cd443`, no bump):**
    the jar census (`bendingalloy-0.1.22/census-verdicts.log`, 37 material rows) finds
    zero carryable rows over the materials this package registers (77 ids: 53 blocks,
    24 standalone items; no plate, rod, curved plate, ring, ingot, dust, nugget or
    storage-block material item). Every bending row outputs a
    `modern_industrialization:<material>_curved_plate` or `..._ring`
    (`blocked(<that item>)`, inputs `c:plates/<material>` / `c:rods/<material>` likewise
    unregistered here), and every alloy row outputs a
    `modern_industrialization:<alloy>_ingot` (`blocked(<that item>)`; the brass rows
    `blocked(create:brass_ingot)`). The sole EI-namespace output, silver bending to
    `extended_industrialization:silver_curved_plate` (2 EU x 50), is
    `blocked(c:plates/silver)` — its input is MI's silver plate, which this package does
    not register, and the output item itself is not registered here either, so there is
    no input path to carry. The machine surfaces themselves (bronze/steel steam and
    electric LV tiers, 1-in/1-out bending, 2-in/1-out alloy smelter) are expressible on
    the canning/composter precedents, but with no carryable row they would be inert
    shells, so all five machine parts stand
    `blocked(no carryable row over registered materials)` and the array gate still
    answers `None` for both electric tiers. Inventing EI-namespace stand-ins for MI
    plates/rods/ingots was rejected, as in deviation 32: casing-block stand-ins exist so
    multiblock shapes can be built in this namespace, but material parts are the parent
    port's registry, not this package's to mint. Slice 23's generated canning rows
    (deviation 44) run in the array through the same `RECIPES` table the canning
    family already used; the bending/alloy verdicts above are unchanged.

35. **The beacon declares its slots and buffer on the controller, not on hatches in the
    shape** (slice 14): upstream's item-input, item-output and energy-input hatches sit in
    the casing layer (`HatchTypes` in the static builder), each hatch carrying its own
    inventory or buffer. No hatch block exists in this port, so the bottom layer must be
    casing blocks (this package's `steel_machine_casing`, slice 11's) and the controller
    carries the equivalent surface (one potion input, one bottle output, one LV 32,000 FE
    buffer) — the shape a player builds differs by those hatch blocks, and a pipe or
    hopper connects to the controller. The active shape is whichever registered pyramid
    matches, smallest first, not upstream's GUI `ShapeSelection`. The block's item rarity
    (RARE upstream) is not set. One LV buffer is also less energy than upstream's hatch
    array: 12 paid ticks at 256 EU/t against the 80-tick application interval, so the
    e2e proves an application cycle as a full buffer spent to 0 (the per-tick cost is
    exact and unit-tested).
36. **The beacon's beam is a sky read, with no renderer** (slice 14): upstream scans the
    column above the controller to the WORLD_SURFACE heightmap and tints the beam through
    coloured blocks (`BeaconBeamComponent`), rendering sections client-side, with beacon
    ambient/activate sounds. This port reads `can_see_sky` one above the controller —
    an opaque block anywhere in the column blocks in both, and glass passes in both — so
    a light-dampening canopy (leaves) that upstream's light-block test and the sky read
    disagree on is the recorded difference, and the tinted sections, renderer and sounds
    are not ported. The redstone control (default ignore), the GUI effects view and the
    fully-netherite advancement trigger are likewise not ported.
37. **The beacon's potion table covered vanilla potions only** (slice 14), as first
    shipped. **Superseded at 0.1.31 (slice 32, mojangtables gate):** the table is gone and
    the family is gated — see deviation 45. The saved-effects half of the original note
    also changed: saved effect ids now reload through an intern cache instead of being
    dropped when no shipped table names them.
38. **The chainer forwards energy only, from a declared transit store** (slice 15):
    upstream has no buffer (a cable insert goes straight through the handler, capped
    per call; extraction only on the output face), no slots or tanks, and its item/fluid
    handlers aggregate the linked machines' storage. Here: (a) the 32,000 FE store is a
    deviation in shape only — inserts land in it through the declared capability and the
    tick forwards the same 7,680 FE cap into the targets' buffers through theirs, and
    the capability is capped per call on both directions and open on every face (the
    static declaration cannot key insert/extract on the facing output direction);
    (b) the combined item/fluid handlers are
    `blocked(no proxy container/tank handler registration)` — the pin's container/tank
    declarations describe only the block's own BE, so a hopper or pipe at the chainer
    reaches nothing this slice; (c) the chain's direction is the block's `facing` state
    on the furnace template, so up/down chains (upstream orientations) are not
    expressible and a linkable chain bends only through other chainers' facings, which
    the scan does follow; (d) upstream's tagged barrels/tanks
    (`#machine_chainer/linkable`) and any foreign mod's machines are not linkable here —
    only this package's machine blocks join a chain; (e) the links are rescanned every
    tick (upstream rebuilds on neighbour-notify and every 200 ticks, and saves the
    count/fail position; here both are recomputed fresh, as the farmers' shapes are);
    (f) the redstone control (default ignore), casing selection (the chainer's tier is
    LV here), auto-extract toggles, the client's highlight renderer and the
    linked-many-chainers advancement are not ported. The chainer's and relay's own
    recipes are not carried (see Content); the creative tab is the entry point.


39. **The tesla link is the calibrator's saved key; the handheld carrier is
    a mobile receiver with no voltage check, its modslot contents stay
    gated, the tower upgrade slot shipped in slice 29, and the lethal
    coil's fake player is not ported** (slice 16, rewritten slices 21-22 and
    29): upstream a receiver
    joins exactly one transmitter's network when the calibrator writes that
    transmitter's key onto it (and the handheld receiver selects a network
    onto itself, making its carrier a mobile receiver; a tower upgrade slot
    makes the network interdimensional). Slice 16 shipped the acceptance rule
    alone (range and voltage) on the reading that `UseOnEvent.stack` is
    `&ItemStack` at `11cd443` — true of the field, but slices 19-20 proved in
    game that the inventory slot behind the hand is writable from the use
    hooks, so slice 21 persists the selection there (`ei_tesla_selected`
    custom_data) and saves the key on the receiver. A receiver now feeds only
    from its keyed transmitter (link, then voltage, then range), and a fresh
    receiver is inert until calibrated. Slice 22 ships the handheld family
    on the same routes: plain use selects the network onto the held stack,
    the transmitter tick scans carriers fresh (upstream's player-tick
    registration), and a carrier feeds with **no voltage check** (its tier
    accessor throws upstream), link then range, charged sequentially
    through its armor-main-offhand energy items in the tick's unified fair
    share. What stays gated or deferred: charging energy items in Curios
    modslot contents is `blocked(no mod-slot contents surface in this
    package)` — no Curios slot type is registered here (slice 20's feeder
    precedent), and body/saddle slots are not carrier slots upstream
    either; the offhand placement link shipped in slice 30 (`0.1.29`, gate
    `offhandlink-0.1.29/gate.log`): the receiver and hatch items carry a
    placed-by Part (`ItemPart::on_block_placed_by`, server, keyed by the
    placed stack's item) that writes the offhand selection's key onto the
    fresh block entity at placement — upstream's condition is the
    selection component's presence on the offhand stack (no item-id
    check), so a handheld receiver in the offhand links too; the hatch
    replace-swap interaction shipped in slice 31 (`0.1.30`, gate
    `hatchswap-0.1.30/gate.log`): its own offhand read
    (`TeslaReceiverHatchBlockEntity.tryReplaceHatch:248-307`) is a use-on
    swap of an existing hatch, not a fresh placement — the new block entity
    loads the old saved data (buffer clamped to the new capacity, saved key
    carried) and a main-hand click's offhand selection overwrites the key;
    swapping into the superconductor hatch stays
    `blocked(ModEnergyBuffer capacity i32 overflow)` (no block entity is
    declared there); the interdimensional upgrade shipped in slice 29
    (`0.1.28`, gate `teslaupgrade-0.1.28/gate.log`): the tower controller
    declares the one-slot upgrade container, right-click consumes the held
    upgrade into an empty slot, and while the slot holds it the network
    skips the range test after the voltage check. Its remaining gated parts:
    the slot's item-id admission filter is
    `blocked(no item-id resolution in can_place_item)` (any stack may enter
    the slot through the capability; only the upgrade item counts, so a junk
    stack merely sits inert), and cross-dimension reception is gated
    (`crossdim-0.1.29/gate.log`, re-derived at `11cd443`): the scan half is
    expressible — `Levels::list_levels` enumerates the open levels and
    `LevelRef::block_entities` plus the block/BE reads work on parked
    levels, so a transmitter tick could FIND a linked receiver in another
    loaded dimension and read its tier, link key and stored FE — but both
    FE-write surfaces refuse a parked level:
    `blocked(LevelRef::capability)` (the energy capability answers None
    "for a level not in place", and the game's energy buffers act only on
    the level in place) and `blocked(BlockEntityRef::merge_data)` (every
    BE storage write — merge/replace data, data/item slots, setChanged —
    returns Stale when the entity's level is not in place). A receiver-side
    pull on its own tick is not a substitute (the tower is then parked for
    the decrement, and only the tower tick sees the whole fed set for the
    fair share), and a console `execute in ... data merge` would swap
    worlds mid-BE-tick outside the command contract. The receiver readout
    has the matching port-side gap (its saved-key filter keys on the
    host's current dimension word), moot until the write opens. The lethal coil (slice 21)
    registers its `tesla` damage type from the content datapack file
    (probed in game) and hurts through `EntityRef::hurt` with no causing
    entity: the placer exclusion shipped in slice 33 (`0.1.32`, gate
    `lethalplacer-0.1.32/gate.log` — the placed-by Part records MI's saved
    `placer` UUID string at placement and the hurt loop spares exactly that
    UUID with the toggle on, readout `placer recorded|none`); the fake-player
    source shipped in slice 36 (`0.1.35`, gate `fakeplayer-0.1.35/gate.log`:
    with a placer recorded the hurt's direct and causing entity is the fake
    player `Tesla` built from that UUID — `lethal_fake_player`, readout
    `fake Tesla <placer uuid>` — and with no placer recorded the hurt still
    carries no source entity); the kill advancement shipped in slice 37
    (`0.1.36`, gate `killadvancement-0.1.36/gate.log`: on a lethal kill the
    criterion fires on the real placer through `player_trigger_criterion`,
    the entity predicate is evaluated against the killed entity, and the
    verdict persists as readout `killcrit passed|mismatch|none` — the
    kill-wither advancement ships parentless with a stone background, its
    upstream parents being MI/EI trees this package does not carry); the
    enchantment-module surcharge shipped in slice 38 (`0.1.37`, gate
    `enchantmodule-0.1.37/gate.log`: the looting module fits the coil's
    one-slot container by hand use, mirrored onto the BE as
    `enchantment_module` for the tick, and surcharges each hit by the LV
    datamap fallback 32 EU = 320 FE — 360 FE total, readout `module <id>`
    and `at 360 FE`); applying the module's enchantments to the fake's
    held sword is `blocked(fake_player online-UUID refusal)` since the
    slice 39 audit (2026-12-15: the pin refuses a connectionless fake
    carrying an online player's UUID, so while the placer is online no
    fake exists and the hurt carries no causing entity — the readout
    still names the placer), and its paid-tick counter is saved on the block
    entity where upstream's is transient. Further shape deviations in this
    slice: (a) the tower
    declares one LV 192,000 FE insert-only buffer on the controller in place
    of the shape's energy hatches (the farmers'/beacon discipline), and its
    voltage is the matched winding tier's paired cable tier rather than the
    hatches' — so a copper tower is an LV transmitter whatever neighbours it;
    (b) the coil and receiver voltages are fixed LV: upstream they follow the
    casing hull item in the GUI slot (`CasingComponent`), an MI item this
    package does not/cannot register (its own namespace only, as deviation
    27), so no MV+ coil/receiver exists here — tier matching is proved
    against the hatch tiers instead; (c) the receiver declares insert **and**
    extract on every face (upstream inserts internally and extracts on the
    output face only — a static declaration cannot key on facing, deviation
    38's shape), and neither receiver nor hatch auto-outputs (the capability
    is the path, as for the panels); (d) the transmitter scan is a fresh
    ±range block-read cube every tick — an interdimensional tower instead
    enumerates loaded block entities in chunk-aligned tiles over ±512
    blocks (slice 29; upstream keeps a server-side network cache over every
    loaded receiver, so the bound is this scan's), the fair share is
    computed in room order without upstream's shuffle, and priority buckets,
    the singing-coil note (1 EU drain, no transmission), the redstone
    control, casing selection, aesthetic colours and the arc/beam renderer
    with its sounds are not ported (the particle generator is that renderer
    alone); (e) the superconductor hatch is
    `blocked(ModEnergyBuffer capacity i32 overflow)` — `600 * 128,000,000` EU
    is 7.68e11 FE against an i32 declared capacity — and the superconductor
    tower tier's transfer saturates to i32::MAX FE in the runtime (its shape
    and EU table are still generated and unit-tested); (f) the lethal coil shipped in
    slice 21: its `tesla` damage type registers from the content datapack file (no
    registrar surface exists — probed in game instead, cow 10.0 to 9.0 against the
    generic control), its hits carried no fake-player causing entity until slice 36
    (`0.1.35`: a recorded placer names the `Tesla` fake player as direct and causing
    entity), and the placer
    exclusion of its toggle half shipped in slice 33 (`0.1.32`: placed-by recording
    of the `placer` UUID string, toggle-on hurt sparing exactly that player,
    setblock placements recording nobody). The tesla blocks'
    own recipes are not carried (see Content); the creative tab is the entry point.

40. **The chest has no per-face modes and no capability extract gate; its
    slot lock shipped in slice 40; its GUI, menu and wrench are command
    surfaces** (slice 17, lock corrected slice 40): upstream's
    chest is one 54-slot pool whose item handler ignores direction
    (`registerItemApi`), whose per-slot config is `pipesInsert`/`pipesExtract` +
    `adjCap` (+ the player lock), and whose only directional state is the single
    output face with its auto-extract toggle. Three parts of that config have no
    pin surface: per-face input/output/closed modes are
    `blocked(no per-face container admission hook)` — `ModContainer` faces are a
    static registration and `can_place_item`'s event (`pos`/`entity`/`slot`/
    `stack`) carries no face, so a face cannot be closed even as a deviation
    (and upstream has no such modes to be faithful to); the extract toggle on the
    external capability/hopper path is
    `blocked(no can-take/extract admission hook)` — there is no take-side hook in
    `surface.json` and `outputs` is static, so a hopper can still pull a
    closed slot, while the port's own auto-extract tick does honour it; and
    lock-by-item shipped in slice 40 (`0.1.38`, gate
    `chestmodes-0.1.38/gate.log`): at `7ec3f5b` the incoming stack's item
    id resolves host-free through `mod_api::__private::item_key_id`, so
    `can_place_item` refuses any item but the slot's saved locked id
    (per-slot `chestLock{index}` strings, `chestlock` harness command,
    `locks [...]` readout) — slice 17's no-host reason no longer holds.
    What ships: the static 54-slot
    all-faces container, the insert toggle + adjusted-capacity refusal through
    `can_place_item` (a partial fill that crosses the cap in one insert is
    refused only once the slot is already at it — the hook judges the incoming
    stack, not the final total), the saved output face and extract toggle, and
    the tick push. The 9x6 GUI menu, the sneak-wrench output/facing setting and
    the slot-config buttons are not ported (`chestslot`/`chestout`/`itemput`/
    `itemtake` are the harness surface, deviation 4's shape); the output face
    defaults to north (upstream sets it from the placer's view on placement, and
    `onPlaced` has no port surface here); breaking the chest spills its slots
    as the engine spills any container (deviation 9's shape). The chest's own
    craft/packer recipes are not carried (see Content); the creative tab is the
    entry point.

41. **The transformer conserves EU — tiers gate, they do not scale; its
    capacity and face split are static declarations, its casing slots a
    command** (slice 18): upstream holds one buffer of
    `200 * max(from.eu, to.eu)` EU behind an insertable gated on the FROM
    cable tier and an extractable gated on the TO tier (plus redstone),
    routes by step direction (step-up: output face extractable, the rest
    insertable; otherwise the reverse), and its tick pushes the store to
    TO-tier neighbours (output face only when stepping up, every other
    face otherwise) with no per-tick cap. EU in is EU out, so at this
    port's 10 FE/EU the moved FE matches exactly on both stores — the
    brief's conversion-ratio pointer corrected by the artefact (see
    FINDINGS slice 18). What the pin cannot say: the capacity is dynamic
    in the saved tiers but `ModEnergyBuffer` is a static registration, so
    the declaration takes the EV/EV ceiling (16,384,000 FE, both ways,
    every face) and the info line reports the dynamic capacity — a
    capability fill past the dynamic cap is stored until the tick clamps
    its reading to it (`blocked(no dynamic capacity in ModEnergyBuffer)`);
    the insert/extract face split follows output direction × step
    direction, which static faces cannot key on, so the buffer answers
    both ways on every face while the tick still routes by them
    (`blocked(no dynamic face routing in ModEnergyBuffer)`, the chainer
    precedent); and no energy-side admission hook exists in
    `BlockEntityPart`, so the FROM-tier gate on inserts is unenforceable
    (`blocked(no energy insert admission hook)`) — any FE source fills
    any face, while the TO-tier gate lives in the tick. A neighbour's
    cable tier has no Horizon surface (no cables are ported): the tick
    reads the neighbour block's own tier (tesla receivers/hatches by id,
    this package's electric machines LV — deviation 39's proxy), so a
    foreign energy block presenting no tier is never auto-fed, and a
    transformer never feeds another transformer. The casing GUI slots
    hold MI hull items this package cannot register in its namespace, so
    the tiers are a harness command (`transformer <pos> <from> <to>
    <face>`, saved as tier words where upstream saves the stacks), the
    casing drops on break are not ported with them, the output face
    defaults north (upstream sets it from the placer's view; `onPlaced`
    has no port surface here); the redstone gate shipped in slice 41
    (`0.1.39`, gate `transformer-0.1.39/gate.log`: saved mode
    none|low|high gates the tick's extract side against the live neighbor
    signal — `level_has_neighbor_signal` — the capability-side pull
    refusal staying `blocked(no energy extract admission hook)` with the
    static faces); and the right-click item drain/charge exchange is
    `blocked(held-stack energy insert does not persist in use_item_on)`
    since the slice 41 probes (2026-12-15: drain direction persists by
    both the capability and inventory-slot routes, charge direction by
    neither — slot write returns Ok with the applied stack carrying the
    energy yet the held tool reads 0 after; shipping it would destroy
    FE, so the exchange was reverted whole). Superconductor pairings are
    `blocked(ModEnergyBuffer capacity i32 overflow)` — `200 * 128,000,000`
    EU overflows the declared i32 FE capacity, the SV hatch's gate — and
    the command refuses the tier with that message. The transformer's own
    craft/assembler recipes are not carried (MI components); the creative
    tab is the entry point.

42. **Electric items keep their FE on the stack; flight rides abilities, the
    sweep's travelling entity is carried with computed travel, and the quantum attributes are
    this package's own-namespace equivalents** (slice 19, amended slices 42-43):
    upstream's tools and suit pieces
    hold energy in MI's `ENERGY` component behind GrandPower's
    `ISimpleEnergyItem`; here each declares the pin's `ITEM_ENERGY`
    capability over the stack's own `minecraft:custom_data horizon_energy`
    int (the mininggadgets/powah shape in this campaign), with the mode,
    speed setting and activated toggle as sibling keys in the same
    compound. Held writes go through the inventory slot (a hand exchange
    is a no-op in the pin's transaction, the mininggadgets lesson); worn
    writes go through `set_equipment`. What the pin cannot say: the
    gravichestplate and quantum chestplate grant flight by modifying
    NeoForge's creative-flight attribute, which is not in 26.3's attribute
    registry (`blocked(no creative-flight attribute)`) — the tick grants
    `PlayerAbilities.may_fly` while a flight piece provides (and drains
    the gravichestplate's 1024 EU/t only while actually flying, as
    upstream's tick does); the saber's sweep travels as a custom
    `NanoSaberSweepEntity` upstream — carried since slice 43 as a declared
    general entity (`declare_general_entity`, `LevelRef::spawn_entity`)
    ticking in `general_entity_tick` with the upstream segment clip,
    expanded-bbox hits, nano-sweep damage types and 200-tick discard, the
    instant cone removed (the 8192 EU cost and 20-tick cooldown are
    upstream's, and the quantum sweep's power is `Integer.MAX_VALUE` as
    upstream's). Row movement stays `blocked(EntityRef::teleport_to does
    not place general rows)`: at this pin the general tick dispatches
    only and teleport placement for a general row is empty (measured in
    game on runs 49666576541 and 49676702698: 3-block hit, 10-block miss),
    so travel is computed in the Part's state (origin plus velocity
    times ticks) and the row stays at its spawn point until discarded;
    the 3x3 and ability toggles are inventory
    secondary-clicks and the speed setting an Alt-wheel client packet
    upstream. Slice 44 re-gated both: the speed setting lands as the
    `mouse_scrolling` hook (Alt bit, adjustable main-hand tool, bounds)
    sending the `speedstep up|down` chat command with the server's 1..10
    clamp (pure rule `wheel_speed_step_clamps_to_the_jars_bounds`),
    while the wheel EVENT drive headless stays `blocked(no
    gameplay-scroll ctl route)` (scroll-at targets GUI pixels; the in-leg
    probe stayed inert), the toggle proved through the command the wheel
    sends; the inventory click is audit-closed `blocked(no headless
    inventory-click proof route)` (headless click-slot answers
    no-renderer, and the offscreen launch fails this harness's earlier
    legs on final bytes; 2a's code is reverted whole) and the `toolset`
    harness command remains the 3x3/ability surface, as `chestslot` was
    the chest GUI's; MI's `QUANTUM_ARMOR` and `INFINITE_DAMAGE`
    attributes belong to MI's namespace and the registrar refuses foreign
    attribute declarations, so this package declares its own
    `extended_industrialization:quantum_armor` / `:infinite_damage`
    equivalents (slice 42): quantum pieces grant +1 each and the damage
    hook rolls pieces/4 to cancel (full set always), and the quantum
    saber grants only the infinite modifier with hit and sweep amounts
    set to `Integer.MAX_VALUE`. Quantum pieces still ship the jar's empty
    defence map (0) as their content defence. Suit durability rides the diamond templates (upstream's
    `ArmorItem` type durability is not reproduced per piece), dye/rainbow
    components, wing/meow decorations and their renderers are not ported,
    and the tools'/suit's craft/assembler recipes are not carried (MI
    components); the creative tab is the entry point. The steam chainsaw
    (steam, not FE) and the robot auto feeder are separate families,
    recorded in the census, not this slice.

43. **The steam chainsaw and feeder keep their stack state in custom_data;
    the fuel click, nested extraction, Curios slot and fuel remainder are
    gated or absent** (slice 20): upstream's chainsaw holds its water in MI's
    `WATER` component, its fire in `STEAM_DRILL_FUEL`, its stored fuel in an
    item-containing component and its silk toggle in `SILK_TOUCH`; here all
    of it rides the stack's `minecraft:custom_data` under `ei_steam_*` keys
    (the fuel's burn ticks cached at insert, so the host-less break-speed,
    drops, enchantment and attribute hooks judge usability from the stack
    alone). The world fill samples fluid states along the server look ray
    (the pin's raycast is client-only), the bucket top-up drains its source
    (the upstream-defect fix above), and the dig/drops/silk/attribute gates
    reuse slice 19's hooks on that state. What the pin cannot say: inserting
    fuel (or clicking a water container onto the saw) by inventory click is
    `blocked(no inventory-click transfer hook)` — `container_click` is
    cancel-only and does not hear drags, and `item_stacked_on_other` is
    contract=cancel — so `steamfuel` is the insert surface, as `toolset` was
    the toggles'. The feeder's nested extraction from container items and
    its Curios mod-slot contents (upstream's `EIModSlot` contents and
    `Capabilities.ItemHandler.ITEM` scan, with the tin can returning to the
    origin handler) are part-ported (slice 45, `0.1.43`): the
    bundle-contents route is carried and proved in game (a bundle holding
    two canned food feeds for exactly 2,560 FE and the tin can returns to
    the bundle), while Curios mod-slot contents stay
    `blocked(no mod-slot contents surface in this package)` and a vanilla
    container item (a shulker box's `minecraft:container`) stays
    `blocked(no ITEM_ITEMS handler for vanilla items)` — the pin answers
    `ITEM_ITEMS` only for items a mod declares
    (`native_hooks/item_container.rs`: "vanilla's items have none"), and
    this package declares none. The feeder still ticks from the main
    inventory exactly as upstream's `inventoryTick` also does. A consumed
    fuel's crafting remainder is **carried** (slice 46, `0.1.44`): upstream
    reinserts it into the tool's containing-item slot through
    `ContainerItem.ItemHandler` with `ignoreFilter`/`ignoreLock`, so the port
    bypasses the burnable filter and lock, admits it only into a blank-or-same
    slot up to its own max stack and drops the overflow as upstream does; a
    burnt lava bucket leaves its bucket, and the `steamtake` command is the
    slot's extract (the GUI click the command replaces). The chainsaw's
    custom tooltip component (the water bar) is rendered as tooltip lines
    instead, and the chainsaw's and feeder's craft recipes are not carried
    (MI components); the creative tab is the entry point.

44. **The canning machine's generated families cover this game's registries only**
    (slice 23): upstream generates over the whole NeoForge item/fluid registries, so a
    food or fluid another mod registers generates a row there and nothing here — the
    composter's deviation 21 shape. The enumerated rows in this package's own
    namespace (`canning-0.1.22/census-verdicts.log`, re-gated in
    `buckets-0.1.24/gate.log`, `bucketfluids-0.1.25/gate.log`,
    `crystallizedhoney-0.1.27/gate.log`): the canned row for
    `extended_industrialization:crystallized_honey` is **carried** (slice 28,
    `0.1.27` — the upstream food `EIItems.java:102`, nutrition 3, is now
    registered here, so its generated row runs: 2 tin cans + 1 honey -> 2
    canned food, proved in game; its MI blast-furnace/macerator production
    routes are deferred coverage). The bucket fill+empty pairs:
    **honey is carried** (slice 25, `0.1.24` — honey is declared as a world
    fluid, which brings `extended_industrialization:honey_bucket`, proved in
    game fill and empty) and **distilled water is carried** (slice 26, `0.1.25` —
    distilled water is declared as a world fluid, which brings
    `extended_industrialization:distilled_water_bucket`, proved in game fill
    and empty). **Manure, composted manure and the four acid/fertilizer
    fluids are carried** (slice 27, `0.1.26` — all six are declared as world
    fluids (`manureacids-0.1.26/gate.log`, re-verified per fluid at `11cd443`:
    `declare_world_fluid` with `bucket` default true brings each one's liquid
    block, flowing form and `<fluid>_bucket`), so their generated fill+empty
    pairs join the shared canning table; the manure pair is proved in game
    (999 mB insufficient control inert parsed, 1,000 mB fill exact and empty
    back; `SELFTEST=manureacids` inverts), the other five pairs on the
    identical generated shape, unit-tested. Two fluids carry the decided gas caveat:
    blazing essence is a gas upstream (`isGas` true) and MI steam is likewise
    gas-like, and the pin's `WorldFluid` has no gas form, so their pairs are
    `blocked(WorldFluid.gas)` — excluded deliberately in slice 26 rather than
    faked as flowing liquids; their tank-only declarations are unchanged.
    The mulch canned row rides the registered mulch item (deviation 23: no food
    component here, upstream nutrition 2). The steel (steam) canning tier
    (`EIMachines.java:254`, `.steel().electric()`) was likewise unregistered at
    slice 23; slice 24 (`0.1.23`) registers it and it carries the same generated
    rows (the shared `RECIPES` table), proved in game on the water filling run.

45. **The beacon's potion family is gated: no shipped table, no runtime read**
    (slice 32, mojangtables gate): at `11cd443` nothing in `Host` resolves a named
    potion's effects — `surface.json` offers brew/splash events only,
    `Host::registry_entry` returns a name without payload, datapack handles read
    only registries a mod declared, the prepared resources carry no potion files,
    and the pin's potion effects live in an internal code table. So the 46-row
    vanilla table (and its generator) is deleted, and a potion in the beacon's
    input slot is refused whole: not consumed, no glass bottle out, no FE spent,
    no effect applied, and the info line records `blocked no potion-effects read`
    (`blocked(no potion-effects read in Host)`). A run loaded before the gate (its
    effects saved by id) still pays per effect, applies on the 80-tick boundaries
    and counts down — that half needs no table, only the saved ids, which now
    reload through an intern cache. Revisit when the pin gains a potion-effects
    read; the assertion then is slice 14's, unchanged: the applying fill spends
    to 0 with `minecraft:speed` read back on the player in range.
46. **The processing array's generated families are carried** (slices 32,
    35, 47): the array's candidate search reads the jar rows (canning) and the
    manager row (composter) from shipped data first, then the runtime-generated
    canning and composter rows through the ports (slice 47), in each family's
    own order as the single machines list them; the brewery family
    batch-resolves its runtime candidate through the placed machine's recipe
    type (slice 32's `minecraft:brewing` route). `ArrayRecipeRef` carries every
    runtime candidate by name through the multiplied stages (item/fluid
    multipliers, FE at `processingArrayEU` 1.0), capped by the placed count
    exactly as upstream's `getMaxMultiplier()`. Candidate runs anywhere persist their `generated:...`
    id under the glue's `genRecipe` key and re-derive the row from the game's
    data each tick; a row a datapack removes mid-run resets the run
    (`usedEnergy` discarded), as upstream resets a lost recipe. The
    brewery/smelting caches refresh every 40 resolution reads, so a `/reload`
    flows in without a restart.
47. **The macerator table stays shipped, disclosed** (slice 32): `MACERATOR_RECIPES`
    (13 rows) is MI's own `vanilla_recipes/macerator/` data copied from the MI jar —
    mod data, not Mojang vanilla data, and not one of the reviewer's five tables.
    No player's game carries it without MI, so no runtime read can replace it; it
    ships as-is and is flagged here for the reviewer/orchestrator rather than
    silently kept or silently gated. Gating it would take the macerator family
    (steam and electric) down with it, which no review comment has asked for.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Changelog

- **0.1.61 (slice 64, pin `7ec3f5b`)**: the farmers' trample and moisture listeners (deviation 28's remaining half; the coverage row is new). Gate (`topup-0.1.61/gate.md`): licence-gate exit 0 (`MIT status=ported -> dispatchable`), dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never an Add`), GitHub-mirror registry `main` head 0.1.60 with no open `submit/extended_industrialization-*` PR (0.1.61 unused), delivered package at the gate 545,188 B sha256 `d7d9d97f…111f6` (manifest 0.1.60). Upstream `FarmerComponent` at `f028c60c` re-read as source analysis only: its `FarmlandTrampleEvent` listener cancels only when `tilling && blockMap.containsDirtAt(pos)`, and its `FarmlandLoseMoistureEvent` handler cancels only while `consumeWater(SIMULATE, 50)` succeeds and then spends the 50 mB. Pin surfaces (`surface.json`): `farmland_trample` (`hooks[276]`, a `LoopContext` with no level at all) and `moisture_change` (`hooks[465]`, a read-only `LevelHost`: no block-entity write). Landed: `FarmerDisc`/`DiscCache` in `runtime.rs` (a farmer's dimension, disc tiles, tilling, water, a queued debit that survives a refresh, TTL pruning, `cancels_trample`, `cancels_moisture_loss`, `pay_pending`), the glue's `FARMER_DISCS` static with `trample_guard`/`moisture_guard`, the farmer tick publishing its disc and paying the queued 50 mB, `lib.rs`'s two hooks, the e2e trample phase (three formed farmers: the trample differential, the random-tick drying window, the forced restore) with its `farmer-trample.png` scene, and the `SELFTEST=trample` doc line. TDD red (run 51028041448, head `bfb6c20c`): fmt `EXIT:0`, unit `EXIT:101` - 293 tests, 289 passed, exactly the four DiscCache tests failed, the e2e job skipped by the `needs: ladder` gate. An intermediate hosted run 51029249388 (`3cdb0cf1`) was ladder-green with the same 550,526 B package but its e2e failed at `FAIL: the restore did not cost exactly 50 mB (water 3450 -> 3450)` (the drying window had drained the buffer), so the harness now refills energy before the restore. Proved in game hosted (run 51035274889, push at `c5432ce3`): ladder green (fmt 0, **293 unit tests**, clippy 0 warnings), package built twice byte-identical **550,526 B** sha256 `e218696ad2d310c1b09db4370b867c4b0e0154de9bb719c6d0fb3c444c8fb1b0`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=16`; in game `trampled tiles: tilling-on minecraft:farmland[moisture=7] / tilling-off minecraft:dirt` (the trample differential), after the random-tick drying window A still read `farmland[moisture=7]` with its water down 4,000 -> 3,350 in whole 50 mB steps while the water-less C read `minecraft:dirt`, and a forced `setblock … moisture=0` was restored by A for exactly 50 mB (`restore: water 3350 -> 3300`) while C kept 0 water and its `moisture=0` tile; default e2e `PASS` + `EXIT:0`; the push run's inverted leg is the generic `SELFTEST=1` LV-panel failure with `EXIT:1` (a push run has no `selftest_name` input). Sixteen frames read-open (verdict + sha256 in `shots-51035274889/read-open-verdict.txt`, the PNGs deleted).
- **0.1.60 (slice 62, pin `7ec3f5b`)**: the farmer's larger shapes (the shape coverage row's gap; the coverage row is amended). Gate first (`topup-0.1.60/gate.md`): licence-gate exit 0 (`MIT status=ported -> dispatchable`), dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never an Add`), GitHub-mirror registry `main` head 0.1.55 with PR #3456 open carrying 0.1.56-0.1.59 (0.1.60 unused), delivered package 544,069 B sha256 `eb1ae69c…23ee` (the 0.1.59 package). The respawn left the manifest at 0.1.60 with the slice-62 text and no 0.1.60 evidence; inspected, the test branch `83da25c` carried the same bytes and its run 50858260445 was green, so 0.1.60 was continued rather than reset. Upstream `Swedz/Extended-Industrialization` at `f028c60c` re-read as source analysis only: the four electric templates (heights 4-7) and two steam ones (4, 5) are matched by `ShapeWrapper.complete`, and the GUI `ShapeSelection` picks which one the machine uses. With no GUI here the built tower decides, as the processing array reads its active shape (deviation 33). Landed: `farmer_matched_shape` (the first registered template that completes, smallest first) and the glue's `farmer_formed` returning that index, so the farmer's disc, line and quadrant geometry come from the matched shape instead of a fixed 0. TDD red (run 50853846597, branch `1d8618c`): fmt `EXIT:0`, unit `EXIT:101` - 288 passed, exactly `a_larger_farmer_shape_is_matched_by_its_tower_and_works_tiles_beyond_the_smallest_disc` failed, the e2e job skipped by the `needs: ladder` gate. The first green run (50858260445, `83da25c`) proved the parsed assertions but every vision frame showed the death screen: the shapes phase built its scene in survival and the air fill dropped the player from y=105 (the death was saved into the world). The harness now builds that scene in creative and respawns before frame capture. Final green (run 50931774152, branch `2bd1ebd`, dispatched with `selftest_name=shapes` after `ROUTE_ADMISSION reason=queue-backlog-bypassed` with `GHSLICE_ADMISSION_BYPASS=1`): ladder green (fmt 0, **289 unit tests**, clippy 0 warnings), package built twice byte-identical **545,188 B** sha256 `d7d9d97f58158146227d9a75896191d60529f8db32a5ba08b6e26f7efee111f6`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=14`; in game the size-1 electric farmer read `formed yes, shape 1` and planted its sapling at 605,104,197 (template (5,-1,3): x²+z² = 29, beyond size 0's 20 and inside size 1's 42) with slot 0 spent, while the size-0 twin read `shape 0`, planted only its inside tile and the same offset stayed `minecraft:air`; default e2e `PASS` + `EXIT:0`; the named inverted `SELFTEST=shapes` leg failed at `FAIL: SELFTEST: the size-1 farmer planted the disc tile beyond the size-0 radius, so the assertion is alive (selftest: must fail)` with `EXIT:1`. Fourteen frames read-open (verdict + sha256 in `ports/_shared/evidence/extended_industrialization/shots-50931774152/`, the PNGs deleted).

- **0.1.59 (slice 61, pin `7ec3f5b`)**: the farmer's remaining tag plantables (deviation 30's tail; the coverage row is amended). Gate first (`topup-0.1.59/gate.md`): licence-gate exit 0 (`MIT status=ported -> dispatchable`), dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never an Add`), GitHub-mirror registry `main` head 0.1.55 with PR #3456 open carrying 0.1.56/0.1.57 (0.1.59 unused), delivered package 542,595 B sha256 `a02660c9…e0e572` (manifest 0.1.58), and the licence-cache jar (`cd64b296…518e`) `farmer_plantable` tag (`values [kelp, crimson_fungus, warped_fungus, sweet_berries, #c:seeds, #c:crops, #minecraft:villager_plantable_seeds, #minecraft:saplings]`, `remove [beetroot, wheat]`). Upstream `Swedz/Extended-Industrialization` at `f028c60c` re-read as source analysis only: `StandardFarmerPlantable.matches` takes a `BlockItem` in the tag whose block is not a DOWN growing plant, and `FarmerPlantable.canPlace` asks the soil's `canSustainPlant` and, when default, `cropState.canSurvive(level, crop.pos())` - so each plant's own 26.3 survival rule is the gate. The pin's census: `VegetationBlock` -> `#minecraft:supports_vegetation` (`#substrate_overworld` + farmland), `AzaleaBlock` -> `#minecraft:supports_azalea` (vegetation + clay), `GrowingPlantBlock` -> face-sturdy support or the family below, refusing `cannot_support_kelp` (`horizon-world/src/level/survive.rs:203,387,425,480`; `horizon-prepare/src/survival.rs:19,73-74`). Landed: the `FarmerGround` facts struct, the five items in `farmer_plantable`, and `farmer_can_plant`'s per-item arms (vegetation tag for sweet berries and poplar, azalea tag for both azaleas, water cell + `farmer_dirt` support that is not water or magma for kelp), with the glue reading `supports_vegetation`/`supports_azalea`/the cell's water through `Host::block_in_tag` and `LevelRef::block`. TDD red (run 50783746210, branch `137ece8`): fmt `EXIT:0`, unit `EXIT:101` - 287 passed, exactly the new test failed (`the_remaining_tag_plantables_follow_their_own_sustain_rules`), the e2e job skipped by the `needs: ladder` gate (the first red 50781858714 was fmt-only: four rustfmt layout diffs in the new test). Green took three hosted runs, each fixed by hand from its mirrored log (no host toolchain): 50786499613 ladder green with the package deployed but the e2e failed after the new phase passed - the phase's far tp unloaded the chunk the next phase fills into, so the phase moved to the end of the main leg; 50816113937 green but its new frame showed no bush - the scene's `setblock` ran before the tp loaded the chunk and the short age-0 bush was hidden by the pit's near wall, so the tp now runs first and the camera stands four blocks up; 50831139925 the final green. Proved in game hosted (run 50831139925, branch `f496b49b`): ladder green (fmt 0, **288 unit tests**, clippy 0 warnings), package built twice byte-identical **544,069 B** sha256 `eb1ae69cdad9ad835c9d937c8d0fdeb50d7cab37df7cb93532bbaf7bdb2c23ee`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=13`; in game on a fresh formed electric farmer with one carved cell: sweet berries over netherrack and azalea over netherrack stayed `minecraft:air` with slot 0 `x2` (the differential, netherrack being a `farmer_dirt` member in no vegetation tag), a poplar sapling and an azalea planted on dirt with slot 0 `x1`, kelp in a water cell over dirt planted `minecraft:kelp` with slot 0 `x1` and was refused in an air cell (`x2`), and sweet berries planted `minecraft:sweet_berry_bush` on dirt with slot 0 `x1`; default e2e `PASS` + `EXIT:0`; the inverted `SELFTEST=1` leg failed at the LV panel with `EXIT:1` (the generic inversion, as in slices 57-60 - no named dispatch was made). Thirteen frames were read-open (verdict + sha256 in `ports/_shared/evidence/extended_industrialization/shots-50831139925/`, the PNGs deleted). The brief's farmland differential is superseded by the pin: farmland is in `supports_vegetation`, so sweet berries stand on it too (unit-pinned).

- **0.1.58 (slice 60, pin `7ec3f5b`)**: the farmer's seed planting (deviation 30's remaining half; the coverage row is amended). Gate first (`topup-0.1.58/gate.md`): licence-gate exit 0 (`MIT status=ported -> dispatchable`), dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never an Add`), GitHub-mirror registry `main` head 0.1.55 with PR #3456 open carrying 0.1.56 (0.1.58 unused; the GitLab upstream entry reads an older 0.1.2 with no open merge request, the known stale mirror), delivered package 541,580 B sha256 `27c18549…30a86d` (manifest 0.1.57), and the licence-cache jar's `farmer_plantable` tag (`values [kelp, crimson_fungus, warped_fungus, sweet_berries, #c:seeds, #c:crops, #minecraft:villager_plantable_seeds, #minecraft:saplings]`, `remove [beetroot, wheat]`) with `StandardFarmerPlantable`/`SpecialFarmerPlantable`. Pin surface: `Host::item_block` exists (`horizon-mod-vocab/src/host/block_states.rs:56`, Metadata) and the game implements it (`native_block_states.rs:346`), its own regression asserting `wheat_seeds -> wheat` (`:505`); the prepared 26.3 tables carry every binding (wheat_seeds -> wheat, carrot -> carrots, potato -> potatoes, beetroot_seeds -> beetroots, torchflower_seeds -> torchflower_crop, pitcher_pod -> pitcher_crop) and the tags the rule needs (`supports_crops` = farmland; `villager_plantable_seeds` = those six). Landed: `farmer_plantable` admits the five one-block crop items (pitcher_pod left out: `PitcherCropBlock` is a double plant and the farmer writes one cell), `farmer_can_plant` requires farmland for them, and the glue's `try_plant` resolves any plantable through `item_key -> Host::item_block -> block_state_default` instead of reading the item id itself as a block (the block-item identity path unchanged: a sapling's block is itself). TDD red (run 50713709340, branch `ab59835`): fmt `EXIT:0`, unit `EXIT:101` - 286 passed, exactly the new test failed (`a_seed_plants_its_crop_block_on_crop_sustaining_soil`), the e2e job skipped by the `needs: ladder` gate. Green took seven hosted runs, six fixed by hand from their mirrored logs (no host toolchain) and the seventh green: 50715195632 the e2e's seed phase planted nothing - the harness had put a stone above the farmland, and the engine's `Rule::Farmland` turns farmland to dirt under a solid block; 50721736712 fmt-only on the probe; 50723249239 the probe proved `item_block` resolves wheat[age=0] in game and the empty tiles were real, but no empty tile stood over farmland; 50732352858 the same, listed per tile; 50739227681's vanilla wheat control read the soil as dirt under the stone cover; 50749519729 the plant succeeded and only the age parse failed (`minecraft:wheat[age=0]` read where `age=0` was compared). The harness now proves a dirt-only differential first, then a vanilla wheat control on farmland (the soil stays farmland under wheat), then converts the tile to farmland and asserts the mod's plant. Proved in game hosted (run 50761984105, branch `10b69b56`): ladder green (fmt 0, **287 unit tests**, clippy 0 warnings), package built twice byte-identical **542,595 B** sha256 `a02660c9c78ed12b10c5b3428f241ed5f4c35f650a13709b0d22f8b50da0e572`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=12`; in game the control wheat stood on the farmland (soil read `minecraft:farmland`), two dirt tiles refused `minecraft:wheat_seeds` (both cells `minecraft:air`, slot 0 still `x2`), and once the tile was farmland the seed planted `minecraft:wheat` parsed `minecraft:wheat[age=0]` with slot 0 `minecraft:wheat_seeds x1`; default e2e `PASS` + `EXIT:0`; the inverted `SELFTEST=1` leg failed at the LV panel (`FAIL: SELFTEST: the LV panel's buffer rose from 2240 to 17920 FE in the sun, so the assertion is alive (selftest, must fail)`) with `EXIT:1` (the generic inversion; no named dispatch was made). Twelve frames were read-open (verdict + sha256 in `ports/_shared/evidence/extended_industrialization/shots-50761984105/read-open-verdict.txt`, the PNGs deleted).

- **0.1.57 (slice 59, pin `7ec3f5b`)**: the farmers' tree harvesting (deviation 29's last harvest family; the coverage row is amended). Gate first (`topup-0.1.57/gate.log`): licence-gate exit 0 (`MIT status=ported -> dispatchable`), dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never an Add`), registry `main` head 0.1.55 with PR #3456 open carrying 0.1.56 (0.1.57 unused), delivered package 538,996 B sha256 `2d5499e0…bb2da` (manifest 0.1.56), and the licence-cache jar `extended-industrialization-1.16.5-1.21.1.jar` (2,254,555 B, sha256 `cd64b296…518e`) carrying `TreeHarvestable`/`FarmerTree`/`FarmerListener`/`HarvestableBehaviorHolder`. Upstream `Swedz/Extended-Industrialization` at `f028c60c` (tag `1.16.5-1.21.1`) re-read as source analysis only: `TreeHarvestable.matches` is `trees.containsKey(context.pos())`, `isFullyGrown` always true, `getBlocks` the recorded list, `harvested` drops the entry; `onTreeGrow` requires `blockMap.containsDirtAt(origin.below())`, removes blocks below the origin, sorts reverse y and saves under `trees` (NBT long arrays). No Java code was copied. Pin surfaces per part: the growth event has no pin counterpart, so the tree is detected from block reads (the jar's own saved-list has nothing to save). Landed: `FarmerHarvestKind::Tree`, the tag reads `farmer_harvestable(block_id, age, is_sapling, is_log)` (a `minecraft:saplings` or `minecraft:logs` origin), `farmer_tree_blocks` (a 2+ log trunk, the reachable `minecraft:leaves` canopy, 32-up trunk walk, 256-block cap, sorted top-down then x/z), and the glue's tree arm reading the world's merged tags. TDD red (run 50690023134, branch `7758ebd`): fmt `EXIT:0`, unit `EXIT:101` - 286 tests, 284 passed, exactly the two new tree tests failed (`a_tree_is_a_two_log_trunk_and_its_reachable_canopy_taken_top_down`, `the_tree_canopy_gather_is_capped`), the e2e job skipped by the `needs: ladder` gate. (Earlier reds fixed by hand from their hosted logs, no host toolchain: 50688225344 compile error `E0106` missing lifetime specifier in the test block map; 50690520572 fmt-only import wrap.) Proved in game hosted (run 50698593567, branch `c63f064`): ladder green (fmt 0, **286 unit tests**, clippy 0 warnings), package built twice byte-identical **541,580 B** sha256 `27c18549ee889db41b5904f4d85f120a181382f39d77ada174594bfbbb30a86d`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=11`; in game the formed electric farmer over a dirt disc read `formed yes`, a sapling tile under a three-log trunk and a grown four-log trunk with a five-leaf canopy stood at their cells, 40 unpowered ticks kept `process 0/1200` with every tile standing, and one paid interval took both trees - the origin cells and the canopy read `minecraft:air`, slot 2 parsed `minecraft:oak_log x7` (3 + 4, one loot roll per block) and slot 3 `minecraft:oak_sapling x1` - while the one-log control stayed `minecraft:oak_sapling`/`minecraft:oak_log`, FE read `32000 - 640` per process tick, and the logs left through the container on the take; default e2e `PASS` + `EXIT:0`; the inverted `SELFTEST=1` leg failed at the LV panel with `EXIT:1` (the generic inversion, as in slices 57-58 - no named dispatch was made). Eleven frames were read-open (verdict + sha256 in `ports/_shared/evidence/extended_industrialization/shots-50698593567/read-open-verdict.txt`, the PNGs deleted).

- **0.1.56 (slice 58, pin `7ec3f5b`)**: the farmer's growing-plant harvest (deviation 29's harvest family; the coverage row is amended). Gate first (`topup-0.1.56/gate.log`): licence-gate exit 0 (`MIT status=ported -> dispatchable`), dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never an Add`), registry `main` head 0.1.54 with PR #3427 open carrying 0.1.55 (0.1.56 unused), delivered package 537,323 B sha256 `c67e222c…a9e5` (manifest 0.1.55), and the licence-cache jar's census (`GrowingPlantHarvestable`). Upstream `Swedz/Extended-Industrialization` at `f028c60c` (tag `1.16.5-1.21.1`) re-read as source analysis only: `GrowingPlantHarvestable.isValidBlock` accepts any `GrowingPlantBlock` with `growthDirection == UP`, `isFullyGrown` is always true, `getBlocks` scans `y = 0..=26` collecting the mixed family until the first non-member and returns it reversed (top-down) only at 2+ blocks, `HarvestingFarmerTask.harvestBlocks` replaces each block with `level.getFluidState(pos).createLegacyBlock()`, and `LootTableHarvestableBehavior.getDrops` rolls each block's loot on its own. No Java code was copied. The 26.3 UP census comes from the prepared root's `block-behaviours.json` (`growthDirection`: kelp, kelp_plant, twisting_vines, twisting_vines_plant UP; weeping and cave vines DOWN). Landed: `FarmerHarvestKind::GrowingPlant`, `farmer_growing_plant`, `farmer_growing_column` (cap 26, top-down, 2+), the glue's `mature_crop` arm, and `remove_block` leaving the fluid's block (water under kelp) instead of air. TDD red (run 50673407626, branch `3127db9`): fmt `EXIT:0`, unit `EXIT:101` - 283 tests, 281 passed, exactly the two new tests failed (`the_growing_plant_family_is_the_upward_growing_plants`, `a_growing_plant_column_is_harvested_top_down_only_when_two_or_more`), the e2e job skipped by the `needs: ladder` gate. (Earlier reds fixed by hand from their hosted logs, no host toolchain: 50670192676 fmt-only import wrap; 50671325761 compile error `Vec::new()` inference; 50672459196 compile error `remove_block` `BlockState`/`BlockStateId`.) A first in-game attempt (run 50675725175, ladder green, package 538,996 B `2d5499e0…`) failed its new phase: the column was built head-at-bottom, and the game's own updates flipped it to the natural body-below/head-above shape, so the phase now builds that shape. Proved in game hosted (run 50680276658, branch `cbe0dec`): ladder green (fmt 0, **283 unit tests**, clippy 0 warnings), package built twice byte-identical **538,996 B** sha256 `2d5499e0bec48516c1b13bb85eebbb1c89ceebe5fb875cd657e471a41c5bb2da`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=10`; in game the formed electric farmer over a water-covered disc read `formed yes`, the two-block column stood (`kelp_plant`/`kelp`) beside the one-block control (`kelp`), 40 unpowered ticks kept `process 0/1200` and an empty slot 2 with the column standing, and one paid interval then parsed the column `minecraft:water`/`minecraft:water` with the control still `minecraft:kelp` and slot 2 `minecraft:kelp x2`, FE `32000 - 640` per process tick, the product leaving through the container on the take; default e2e `PASS` + `EXIT:0`; the inverted `SELFTEST=1` leg failed at the LV panel with `EXIT:1` (the generic inversion, as in slice 57 - no named dispatch was made). Ten frames were read-open (verdict + sha256 in `ports/_shared/evidence/extended_industrialization/shots-50680276658/read-open-verdict.txt`, the PNGs deleted).

- **0.1.55 (slice 57, pin `7ec3f5b`)**: the farmer's tilling task (deviation 28's remaining task; the coverage row is amended). Gate first (`topup-0.1.55/gate.log`): licence/dispatch gates 0/0 (`OURS on main`: an Update, never an Add), registry `main` head 0.1.54 with no open PR for the id (0.1.55 unused), delivered package 534,132 B sha256 `ba717b54…e98d` (manifest 0.1.54). Upstream `TillingFarmerTask`/`FarmerComponent`/`FarmerTaskType` re-read at `f028c60c`: tilling runs first, needs its saved toggle plus a 50 mB water simulate check (it spends nothing), applies the vanilla hoe transform to the first dirt-tag tile and stops at one operation. Landed: the pure `farmer_till_result`, `FarmerTill`/`FarmerTillCell`, `Farmer::tilling` (saved `tilling`), `FarmerTier::tilling_interval`, the `till` task before hydrating, the `tilling on|off` readout and `farmertill`. TDD red (run 50656130930, `9eabe65`): fmt 0, unit `EXIT:101` - 280 passed, exactly the new test failed; the first red 50655279349 was fmt-only. The first green attempt (50658569841, `9a64c87`) was ladder-green but its e2e phase failed on a sand disc (sand falls; now netherrack). Proved hosted (run 50662551291, `a8ad174`): ladder green (fmt 0, **281 tests**, clippy 0), package twice identical **537,323 B** sha256 `c67e222caa83d5326949794e95fed8cce281110786329faf0943ab6c0e48a9e5`, check/fits 0, `SHOT_GATE=PASS frames=9`; in game the toggled farmer parsed `tilling on, water 450 mB` with its tile `farmland[moisture=7]` (the till free, the hydrate 50 mB), the toggle-off twin `tilling off, water 500 mB` with its tile `dirt`, and the water-less twin `tilling on, water 0 mB` with its tile `dirt`; default e2e `PASS` `EXIT:0`, the inverted `SELFTEST=1` leg `FAIL` `EXIT:1`. Nine frames read-open (verdict in `shots-50662551291/read-open-verdict.txt`, PNGs deleted).

- **0.1.54 (slice 56, pin `7ec3f5b`)**: the farmer's `QUADRANTS` planting mode (deviation 30's last mode; the coverage row is amended). Gate first (`topup-0.1.54/gate.log`): licence-gate exit 0 (`MIT status=ported -> dispatchable`), dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never an Add`), registry `main` head 0.1.53 with no open `submit/extended_industrialization-*` PR (0.1.54 unused), delivered package 532,696 B sha256 `a434b782…c30029d` (manifest 0.1.53), and the licence-cache jar's census (`PlantingMode`, `FarmerBlockMap`, `FarmerTile`, `PlantingFarmerTask`, the `farmer_plantable` tag). Upstream `Swedz/Extended-Industrialization` at `f028c60c` (tag `1.16.5-1.21.1`) re-read as source analysis only: `PlantingMode.QUADRANTS` is `block.quadrant() % plantables.size()`, `FarmerBlockMap.fromOffsets` centres the quadrant on `controllerPos.relative(controllerDirection.getOpposite())` and assigns 0 for x > c and z <= c, then 1 (x >= c, z > c), 2 (x < c, z >= c), 3 (x <= c, z < c), throwing at the centre itself, and `FarmerTile` carries `(dirt, crop, line, quadrant)`. No Java code was copied. Landed: the `PlantingMode::Quadrants` variant (`word`/`from_word`, `ALL` now three), `farmer_quadrant_centre` and `farmer_tile_quadrant` (the exact if-chain, `None` at the centre upstream throws on), `FarmerTileCell.quadrant`, `PlantingMode::index(line, quadrant, plantables)` and the glue's quadrant computation in `empty_tiles`; the `farmerplanting` command takes `quadrants`, and the steam farmer still refuses a mode change. TDD red (run 50635348932, branch `61b2339`): fmt `EXIT:0`, unit `EXIT:101` - 277 passed, exactly the planting-mode test failed on its new `from_word("quadrants")` assertion, the e2e job skipped by the `needs: ladder` gate. Proved in game hosted (run 50644403130, branch `5c806fe`, dispatched manually with `gh workflow run -f selftest_name=quadrants`; the earlier run 50637174623 on `f19debb` proved the same code before the README edit, package 534,049 B sha256 `866b85a5…5757e8`, and the final README-carrying bytes re-ran whole): ladder green (fmt 0, **279 unit tests**, clippy 0 warnings), package built twice byte-identical **534,132 B** sha256 `ba717b5409cf679f8be509a3531070342e1d82acaf1ba2a8c34e2c12a5f7e98d`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=8`; in game on the formed electric farmer two tiles in one line but different quadrants both planted `minecraft:birch_sapling` under alternating_lines (the line's type, the differential), then after `farmerplanting … quadrants` (read back `planting quadrants`) the quadrant-2 tile planted `minecraft:oak_sapling` and the quadrant-3 tile `minecraft:birch_sapling`; default e2e `PASS` + `EXIT:0`; the named `SELFTEST=quadrants` inverted leg failed at `FAIL: SELFTEST: the quadrant-2 tile planted its own oak sapling, so the assertion is alive (selftest: must fail)` with `EXIT:1`. The eight vision frames of the final run were read-open and agreed with their parsed scenes (verdict + sha256 in `ports/_shared/evidence/extended_industrialization/shots-50644403130/read-open-verdict.txt`, the PNGs deleted after the verdict).

- **0.1.53 (slice 55, pin `7ec3f5b`)**: the farmer's planting mode (deviation 30's second half; the coverage row is new). Gate first (`topup-0.1.53/gate.log`): licence/dispatch gates 0/0, registry `main` head 0.1.51 with PR #3316 open carrying 0.1.52, delivered package 528,941 B sha256 `fac874…` (manifest 0.1.52). Upstream `PlantingMode` re-read: ALTERNATING_LINES (`line % plantables.size()`) is the electric default, AS_NEEDED the steam default and the only steam mode, QUADRANTS not carried; `FarmerTile.line = |world x - the template disc's minimum x|`. Landed: the pure `PlantingMode` and `Farmer::planting_mode`, `FarmerTileCell` lines through the ports, the saved `planting_mode`, the `planting <mode>` readout field and the `farmerplanting` command. Red run 50625372866 (275 passed, the three new mode tests failed, e2e skipped); green run 50628523620 (`d7e22e6`, manual `-f selftest_name=plantingmode`): 278 tests, clippy 0, package 532,696 B sha256 `a434b782…c30029d` twice identical, check/fits 0, `SHOT_GATE=PASS frames=8`, e2e `PASS` `EXIT:0`, the named inverted leg `EXIT:1` at the even-line assertion. Eight frames read-open (verdict in `shots-50628523620/read-open-verdict.txt`, PNGs deleted).

- **0.1.52 (slice 54, pin `7ec3f5b`)**: the electric farmer's fertilizing task and its enchantment module (deviation 28's fertilizing half, deviation 29's enchantment half; both coverage rows are new). Gate first (`topup-0.1.52/gate.log`): licence-gate exit 0 (`MIT status=ported -> dispatchable`), dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never an Add`), registry `main` head 0.1.51 with no open `submit/extended_industrialization-*` PR (0.1.52 unused), delivered package 522,766 B sha256 `fc8a4bef…f0c6` (manifest 0.1.51), and the licence-cache jar's census (`FertilizingFarmerTask`, `EnchantmentModuleComponent`, the fertilizer-potency and enchantment-module data maps, the farmer module tag). Upstream source at `f028c60c` re-read: `FertilizingFarmerTask` scans the fluid inputs for a `FertilizerPotency` (npk 30 mB a charge and tick rate 10; composted manure 150/25; manure 300/25), consumes one charge, and on `processTick % tick_rate == 0` bone-meals a random growing crop (else random-ticks it up to `farmerFertilizerMaxRandomTicks` 80), saving `fertilizer_tick_rate`/`fertilizer_ticks`; `ElectricFarmerBlockEntity.getEuCost` adds `enchantmentModule.getAdditionalEuCost(highestCableTier)`; `HarvestingContext.enchantedItem` builds a diamond axe carrying the module's enchantments, the loot roll takes it as TOOL, and `LootTableHarvestableBehavior.applyBonusToDrops` (#374) adds `nextInt(0, looting + 1)` to every drop stack. Pin surfaces: `LevelRef::bone_meal` (`BoneMealItem.growCrop` as a dispenser), `LevelRef::block_random_tick`, `LevelRef::block_drops` with a tool, `LevelRef::with_random`, `ItemResource::with_component`. Landed: the `FertilizerPotency` table, the electric farmer's second input tank (water then fertilizer), the charge/grow rule in the electric task order between hydrating and harvesting, the `FarmerModule` table (looting module: level 1, 32 EU, looting + fortune), the EU surcharge, the enchanted harvest tool and the per-stack looting bonus, the saved `enchantment_module`/`fertilizer_ticks`/`fertilizer_tick_rate` keys, the readout's `fertilizer <n> mB of <fluid>` and `enchant <module> level <n> +<eu> EU` fields, and the `farmerenchant <pos> <module|none>` harness command (a bare name resolves in this package's namespace; upstream's GUI slot and module item are not carried). TDD red (run 50605076162, branch `286ad6c`): fmt `EXIT:0`, unit `EXIT:101` - 268 passed, exactly the three new tests failed, the e2e job skipped by the `needs: ladder` gate. Green took four hosted runs, each fixed by hand from its log (no host toolchain): 50607369542 rustfmt-only; 50607957234 one new test failed (a 29 mB partial charge was drained before its full amount was checked - the charge is now taken only when the whole potency amount is present); 50609558375 the e2e failed at the wheat-age parse (`age=3]` read from the bracketed state string); 50611921904 the e2e failed because `farmerenchant` took only a full item id (the bare `looting_module` word now resolves in this package's namespace). Proved in game hosted (run 50613899458, branch `b12415f`, dispatched manually with `gh workflow run -f selftest_name=fertilize`): ladder green (fmt 0, **272 tests**, clippy 0 warnings), package built twice byte-identical **528,941 B** sha256 `fac874f48d1fbb752fadbc3c375a22c9c4a98ca7a3970e5d7ce1217721ef7d48`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=7`; in game the wheat tile grew to `age=3` on its 10th paid tick with `fertilizer 470 mB` parsed while the fertilizer-less twin paid the same ticks and stayed `age=0`; the module fitted by `farmerenchant` read `enchant extended_industrialization:looting_module level 1 +32 EU`, one 960-FE tick took the buffer to 0 and one process tick on (the 96 EU surcharge, against the plain twin's 640 FE tick), and eight two-block sugar cane harvests gave `2 3 4 3 3 3 3 3` (24 drops) while the module-less twin gave exactly 2 a column (`2 2 2 2 2 2 2 2`, 16); default e2e `PASS` + `EXIT:0`; the named `SELFTEST=fertilize` inverted leg failed at `FAIL: SELFTEST: the fertilized wheat grew to age 4 on one npk charge, so the assertion is alive (selftest: must fail)` with `EXIT:1`. The seven vision frames were read-open and agreed with their parsed scenes (verdict + sha256 in `ports/_shared/evidence/extended_industrialization/shots-50613899458/visual-verdict.txt`, the PNGs deleted after the verdict).

- **0.1.51 (slice 53, pin `7ec3f5b`)**: the extractors' and waste collectors' fluid auto-extract (deviations 17 and 26's fluid half; both coverage rows are new). Gate first (`topup-0.1.51/gate.log`): licence-gate exit 0 (`MIT status=ported -> dispatchable`) and dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never an Add`); the GitHub-mirror registry `main` head was 0.1.49 with PR #3232 open carrying 0.1.50, so 0.1.51 is the next unused (PR #3232 merged while the slice ran; the re-read main head is 0.1.50 with no open PR, no collision); the delivered package at gate was 520,609 B sha256 `a3d182fcaa3f863017629eed5ed7f2fed92e5b26ee9c1f28c169219e9e1b9b4f` (manifest 0.1.50). Upstream source (checked-out clone `f028c60c`) re-read: `FluidHarvestingMachineBlockEntity.tick` runs `if(orientation.extractFluids) getInventory().autoExtractFluids(level, worldPosition, orientation.outputDirection)` outside its harvesting/redstone gate, and MI's `MIInventory.autoExtractFluids` asks the neighbour's `Capabilities.FluidHandler.BLOCK` on `direction.getOpposite()` and calls `TransferHelper.tryFluidTransfer(target, source, Integer.MAX_VALUE, true)`; `OrientationComponent` keeps `outputDirection` separate from the hive-facing `facingDirection` (north until wrenched), and the harvesting machines register `OrientationComponent.Params(true, false, true)` - no output face at all, and the GUI extract toggle (default off) would null-dereference if turned on - so the port saves a real output face and always pushes. Landed: pure `auto_extract_moved`/`tank_after_push`; a shared `push_tank_into_neighbour` (the neighbour's fluid capability insert in a transaction, the tank keeping the rest); the extractor, steel extractor and all three waste collectors push their output tank every tick (extractor tank 0, steel honey tank 1, waste manure tank) reading `exOut`/`wsOut`; the readouts print `output <face>`; `extractorout`/`wastecollectorout` are the harness surfaces (MI's wrench is not carried). TDD red (run 50595559280, branch `bd7e04d`): fmt `EXIT:0`, unit `EXIT:101` - 266 passed, exactly the two new tests failed (`the_auto_extract_moves_exactly_what_the_neighbour_takes`, `the_tank_keeps_its_fluid_until_the_push_empties_it`), the e2e job skipped by the `needs: ladder` gate (two earlier reds: a rustfmt-only diff 50594557888 and a compile error 50595090861 in the new `output_face` helper; both fixed by hand, no host toolchain). Proved in game hosted (run 50597622554, branch `9a23f5d`, dispatched manually with `gh workflow run -f selftest_name=extractorauto`; the route probe read `ROUTE_BACKEND=github`): ladder green (fmt 0, **268 tests**, clippy 0 warnings), package built twice byte-identical **522,766 B** sha256 `fc8a4bef489af339140edff56b18311ea9be96ed43bb80385524e6654817f0c6`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=6`; in game the extractor pushed its harvested 400 mB into the canning machine north of it (extractor `honey 0/32000 mB`, hive 2; neighbour `in: 400 mB of extended_industrialization:honey`) while the no-neighbour twin kept `honey 400/32000 mB`, and the electric waste collector pushed its 2,000 mB (`manure 0/32000 mB`; neighbour `in: 2000 mB of extended_industrialization:manure`) while its no-neighbour twin kept `manure 2000/32000 mB`; default e2e `PASS` + `EXIT:0`; the named `SELFTEST=extractorauto` inverted leg failed at `FAIL: SELFTEST: the extractor auto-extracted its honey into its neighbour, so the assertion is alive (selftest: must fail)` with `EXIT:1`. A first green attempt (50596030307, ladder green, same package bytes) failed the e2e in the older steel waste-collector phase: its default north output face met the steel brewery at `1,100,5`, so the new push moved the 1,000 mB there - that phase now sets `wastecollectorout … south` before harvesting. The six vision frames were read-open and agreed with their parsed scenes (verdict + sha256 in `ports/_shared/evidence/extended_industrialization/topup-0.1.51/read-open-verdict.txt`, the PNGs deleted after the verdict).

- **0.1.50 (slice 52, pin `7ec3f5b`)**: the farmers' hydrating task (deviation 28's hydrating half; the coverage row is new). Gate first: licence-gate exit 0 (`MIT status=ported -> dispatchable`) and dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never an Add`); the GitHub-mirror registry `main` head is 0.1.48 with PR #3210 open carrying 0.1.49 (merged while the slice ran: main then read 0.1.49 with no open PR), so 0.1.50 is the next unused; delivered package 518,700 B sha256 `fb44a57d…ff8` (manifest 0.1.49); the licence-cache jar `extended-industrialization-1.16.5-1.21.1.jar` (2,254,555 B on disk, 1,654 entries, sha256 `cd64b296…518e`) carries `HydratingFarmerTask`/`FarmerComponent`, and the upstream source at `f028c60c` was read: `FarmerComponent.tick` runs its tasks in `FarmerTaskType` order (hydrating second, before harvesting and planting), `hasWater` is a 50 mB simulate read of the fluid inputs, and `HydratingFarmerTask.run` sets a `FarmBlock`'s `moisture` to 7 (`setBlock(level, newState, 2)`) paying `FarmerComponent.consumeWater` per tile, capped at HYDRATING's one operation. `Farmer` gains `hydrate` (run on the every-tick interval before harvest), `FarmerPorts` gains the water read/take and the farmland find/write, and the steam tier hydrates out of its water tank behind the steam slot. TDD red (run 50587387288, branch `d9ada5d`, after the rustfmt-only red 50586782375): fmt `EXIT:0`, unit `EXIT:101` - 265 passed, exactly the one new test failed (`the_hydrating_task_waters_a_dry_farmland_tile_for_50_mb`, "the first paid tick hydrated a tile"), the e2e job skipped by the `needs: ladder` gate. A first green attempt (50588651129) failed on a rustfmt-only diff (the `set_block` chain width); fixed by hand and re-prepared (no host toolchain). Proved in game hosted (run 50589074407, branch `ae2a620`, dispatched with `gh workflow run -f selftest_name=hydrate`): ladder green (fmt 0, **266 tests**, clippy 0 warnings), package built twice byte-identical **520,609 B** sha256 `a3d182fcaa3f863017629eed5ed7f2fed92e5b26ee9c1f28c169219e9e1b9b4f`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=5`; in game a formed electric farmer with a farmland disc tile at moisture 0 and 500 mB of water read the tile `minecraft:farmland[moisture=7]` with `water 450 mB of minecraft:water` and `18560/32000 FE, process 21/1200` (FE = 32000 - 640 x 21: the paid tick still costs 64 EU), while a water-less twin read `10880/32000 FE, process 23/1200`, no water, and `minecraft:farmland[moisture=0]` (the differential); default e2e `PASS` + `EXIT:0`; the named `SELFTEST=hydrate` inverted leg failed at `FAIL: SELFTEST: the hydrating farmer set its farmland to moisture 7 for 50 mB of water on a paid tick, so the assertion is alive (selftest: must fail)` with `EXIT:1`. The vision frame `farmer-hydrating.png` (sha256 `8c44c03f…a839`) was read-open: the hydrated farmland tile at the disc under the player, the tower behind it (verdict in `ports/_shared/evidence/extended_industrialization/shots-50589074407/read-open-verdict.txt`, the PNG deleted after the verdict).

- **0.1.49 (slice 51, pin `7ec3f5b`)**: the electric farmer's redstone control (deviation 29's redstone half; the coverage row is new). Gate first (`topup-0.1.49/gate.log`): licence/dispatch gates 0/0 (`OURS on main`: an Update, never an Add), GitHub-mirror registry `main` head 0.1.48 (2026-12-20) with no open PR for the id (0.1.49 unused; the GitLab upstream entry reads an older 0.1.2 with no open MR), delivered package 517,433 B sha256 `2c69bd97…4b59`, manifest 0.1.48, and the licence-cache jar `extended-industrialization-1.16.5-1.21.1.jar` (3,667,619 B, 1,654 files, sha256 `cd64b296…518e`) carrying `FarmerBlockEntity`/`ElectricFarmerBlockEntity`/`FarmerComponent` (FINDINGS slice 11 re-read). Upstream's `ElectricFarmerBlockEntity` registers a `RedstoneControlComponent` and its `isEnabled()` is `redstoneControl.doAllowNormalOperation(this)`, while `FarmerBlockEntity.tick` runs only when `isEnabled() && isShapeValid()` (`FarmerBlockEntity.java:176-197`, `ElectricFarmerBlockEntity.java:54-73,154,166`); the steam twin has no module (`FarmerBlockEntity.isEnabled()` is true). `Farmer` gains the shared `RedstoneControl` (`with_redstone`) and its tick takes the live `has_signal`, gating the electric tier only; the module word is saved under `fmRs`, the electric readout gains `redstone <mode> signal <high|low> allowed <yes|no>`, and `farmerrs <pos> <mode>` is its harness surface (MI's module item is not carried; the steam farmer is refused, as it has no module upstream). TDD red (run 50580509401, branch `6755254`, after the rustfmt-only red 50580105727): fmt `EXIT:0`, unit `EXIT:101` - 264 passed, exactly the one new test failed (`the_farmer_redstone_module_gates_its_tick`, "a disallowed tick pays nothing"), the e2e job skipped by the `needs: ladder` gate. Proved in game hosted (run 50581324204, branch `22c2fba`, dispatched manually with `gh workflow run -f selftest_name=farmerrs`): ladder green (fmt 0, **265 tests**, clippy 0 warnings), package built twice byte-identical **518,700 B** sha256 `fb44a57dcdf029f07de6455313ea1bb4072f8c2bc44e363b7fd152b5dafbdff8`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=4`; in game a low-signal module fitted by `farmerrs` with a redstone block above the controller read `redstone low signal high allowed no` and 40 ticks kept `process 0/1200` and `3200/32000 FE`, with the sugar cane column still standing and slot 2 empty; when the block left the 5-tick interval harvested 2 sugar cane for exactly 320 EU (`0/32000 FE`, `process 5/1200`); a no-module twin beside the same block read `redstone none signal high allowed yes` and harvested 2 sugar cane for exactly 320 EU (the differential); default e2e `PASS` + `EXIT:0`; the named `SELFTEST=farmerrs` inverted leg failed at `FAIL: SELFTEST: the blocked farmer banked 0 process ticks, so the assertion is alive (selftest: must fail)` with `EXIT:1`.

- **0.1.48 (slice 50, pin `7ec3f5b`)**: the electric waste collector's redstone control (deviation 26's redstone half; the coverage row is new). Gate first (`topup-0.1.48/gate.log`): licence/dispatch gates 0/0 (`OURS on main`: an Update, never an Add), registry `main` head 0.1.46 with PR #3162 open carrying 0.1.47 (so 0.1.48 is the next unused), delivered package 516,423 B sha256 `8ba419c2…21ae`, manifest 0.1.47, and the licence-cache jar `extended-industrialization-1.16.5-1.21.1.jar` (3,667,619 B, 1,654 files) carrying `ElectricFluidHarvestingMachineBlockEntity`/`WasteCollectorBehavior`/`FluidHarvestingMachineBlockEntity` (FINDINGS slice 10 re-read). Upstream wraps the electric twin's whole harvesting tick in `RedstoneControlComponent` (`doAllowNormalOperation`: no module always allows, a low-signal module only with no neighbor signal, a high one only with one), so `WasteCollector` gains the shared `RedstoneControl` (`with_redstone`) and its tick takes the live `has_signal`; the module word is saved under `wsRs`, the electric readout gains `redstone <mode> signal <high|low> allowed <yes|no>`, and `wastecollectorrs <pos> <mode>` is its harness surface (MI's module item is not carried; the steam tiers have no module upstream and the command refuses them). TDD red (run 50571317040, branch `011cf43`, after the rustfmt-only red 50570948333): fmt `EXIT:0`, unit `EXIT:101` - 263 passed, exactly the one new test failed (`the_waste_collector_redstone_module_gates_its_pump`, "a disallowed tick pays nothing"), the e2e job skipped by the `needs: ladder` gate. Proved in game hosted (run 50574719942, branch `be7f40a`): a first e2e attempt (50572109500) passed the whole new phase but failed later in the loot-table phase because the new phase's cleanup removed the electric waste collector that phase breaks - fixed by leaving the collectors standing. Final run: ladder green (fmt 0, **264 tests**, clippy 0 warnings), package built twice byte-identical **517,433 B** sha256 `2c69bd97…4b59`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=3`; in game the gated collector beside a redstone block read `redstone low signal high allowed no` with `pumping 0/300`, `manure 0/32000 mB`, `animals 1` and 12,000/32,000 FE unchanged over 320 ticks, the no-module twin beside the same block read `redstone none signal high allowed yes` and harvested 2,000 mB for exactly 12,000 FE (the differential), and with the block removed the pump resumed (`manure 2000/32000 mB`, `0/32000 FE`, `redstone low signal low allowed yes`); the unpowered control banked nothing over 40 more ticks; default e2e `PASS` + `EXIT:0`; the named `SELFTEST=wastecollectorrs` inverted leg failed at `FAIL: SELFTEST: the blocked waste collector banked 0 pumping ticks, so the assertion is alive (selftest: must fail)` with `EXIT:1`. The bronze/steel twins stay ungated (upstream wraps only the electric twin).
- **0.1.47 (slice 49, pin `7ec3f5b`)**: the electric honey extractor's redstone control (deviation 17's redstone half; the coverage row is new). Gate first (`topup-0.1.47/gate.log`): licence/dispatch gates 0/0 (`OURS on main`: an Update, never an Add), registry `main` head 0.1.46 (2026-12-19, the delivered package's own version) with no open PR for the id on the GitHub mirror (0.1.47 unused), delivered package 515,328 B sha256 `08d16b5d…2138`, manifest 0.1.46. Upstream wraps the whole harvesting tick in `RedstoneControlComponent` (`doAllowNormalOperation`: no module always allows, a low-signal module only with no neighbor signal, a high one only with one), so `Extractor` gains the shared `RedstoneControl` (`with_redstone`) and its tick takes the live `has_signal`; the module word is saved under `exRs`, the readout gains `redstone <mode> signal <high|low> allowed <yes|no>`, and `extractorrs <pos> <mode>` is its harness surface (MI's module item is not carried). TDD red (run 50565000756, branch `aa72a4d`): fmt `EXIT:0`, unit `EXIT:101` — 262 passed, exactly the one new test failed (`the_extractor_redstone_module_gates_its_pump`, "a disallowed tick pays nothing"), the e2e job skipped by the `needs: ladder` gate. A first green attempt (50565733442) failed on a rustfmt-only diff (the new assert's call width); fixed by hand and re-prepared (no host toolchain). Proved in game hosted (run 50566258916, branch `3e6121b`): ladder green (fmt 0, **263 tests**, clippy 0 warnings), package built twice byte-identical **516,423 B** sha256 `8ba419c2…21ae`, check/fits `EXIT:0`, `SHOT_GATE=PASS frames=2`; in game a low-signal module fitted by `extractorrs` with a redstone block beside a powered extractor facing a level-3 hive read `redstone low signal high allowed no` and 120 ticks banked `pumping 0/100`, kept 4,000 FE and took no honey level (hive block still `honey_level=3`, tank 0); with the block removed the pump resumed to its harvest (`honey 400/32000 mB`, `0/32000 FE`, hive `honey_level=2`); a no-module twin beside the same block read `redstone none signal high allowed yes` and harvested (the differential); default e2e `PASS` + `EXIT:0`; the named `SELFTEST=extractorrs` inverted leg failed at `FAIL: SELFTEST: the blocked extractor banked 0 pumping ticks, so the assertion is alive (selftest: must fail)` with `EXIT:1`. The steel twin and the other harvesting machines stay ungated (deviations 26, 27).
- **0.1.46 (slice 48, pin `7ec3f5b`)**: the solar panels' auto-output and redstone control (the coverage row closes: both were not ported). Gate first (`topup-0.1.46/gate.log`): licence/dispatch gates 0/0 (`OURS on main`: an Update, never an Add), registry `main` head 0.1.45 (PR #2924 merged 2026-12-19T17:41Z) with no open PR for the id (0.1.46 unused), delivered package 512,110 B sha256 `29f3312c…`, manifest 0.1.45, the jar census (`SolarPanelMachineBlockEntity`, `SolarGeneratorComponent`, `SolarSunlightComponent` and `PhotovoltaicCell` present in the licence-cache jar `cd64b296…518e`) and the upstream semantics re-derived from the tag source: the tick runs `generator.tick()` only when `getEnergyEfficiency() > 0 && redstoneControl.doAllowNormalOperation(this)` (the module's `requiresLowSignal != hasRedstoneHighSignal`, no module always allows) and then always runs `EnergyHelper.autoOutput(this, orientation, tier, extractable)` into `orientation.outputDirection` (north before a placer, down when placed), gated on the destination storage's `canConnect(panelTier)`. Pin surfaces per part: `LevelRef::has_neighbor_signal`, the neighbour's energy capability insert in a transaction (the transformer's route) and `BlockEntityRef::merge_data` for the saved config. TDD red (run 50536162449, after a rustfmt-only red 50535631901): exactly the two new tests failed (`a_panel_auto_output_moves_only_what_fits`, `the_panel_config_round_trips_its_saved_words`), 260 passed, `EXIT:101`, the e2e job skipped by the `needs: ladder` gate. Landed: `RedstoneControl` (the shared polarity type, renamed from `TransformerRedstone`), `PanelSaved`/`PanelConfig` (saved `pnOut`/`pnRs`), `panel_auto_output`, the tick's redstone gate and auto-output push, the readout's `output <face>, redstone <mode> signal <high|low> allowed <yes|no>` fields and the `panelrs`/`panelout` harness commands (the module and wrench surfaces; MI's module item and wrench are not carried here). Proved in game hosted (run 50543199295, branch head `75b9b96`): the LV panel read `output north, redstone none signal low allowed yes, rate 320 FE/t` and pushed 11,840 FE into its north neighbour across exactly 37 ticks (`parsed 7360 -> 19200`, no `drain` command); with a low-signal module fitted and a redstone block beside it the panel read `redstone low signal high allowed no` with the sunlight rate still 320 FE/t, the machine stayed 23,680 -> 23,680 over 20 ticks and the cell's wear froze (11,920 left); with the block removed it resumed at exactly 320 FE/t (+9,280 across 29 ticks); a covered sky (`sky no`, rate 0) left the zeroed machine 0 -> 0; and an MV panel holding 128,000 FE pushed nothing into an LV machine beside it. The vision frame was captured offscreen in the same e2e run and read-open (verdict in `ports/_shared/evidence/extended_industrialization/shots-50543199295/read-open-verdict.txt`, the PNG deleted after the verdict). Ladder: fmt 0, clippy 0, **262 unit tests**, package built twice byte-identical **515,328 B** sha256 `08d16b5d386f4fc636f133af4c6485b1858d4d9c74736679082b00ace7312138`, check/fits 0 at the full pin, e2e `PASS` `EXIT:0`, the inverted `SELFTEST=solaroutput` leg `FAIL` `EXIT:1` (`the LV panel auto-output 11840 FE to its neighbour, so the assertion is alive`).

> Changelog entries before 0.1.46 and the per-slice verification logs that followed them were lost when `notes.md` was truncated by mistake during the 0.1.52 slice (2026-12-20). The slice details remain in `var/migration/slice-extended_industrialization-*.md` and in `ports/_shared/evidence/extended_industrialization-*/`.

## Slice 54 verification (0.1.52, pin `7ec3f5b`)

The record lines of the newest slice (the changelog entry above carries its detail); kept here so
the machine-read gates see the newest lines last.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices
Visual: screenshots read-open 7 frame(s), sha256 1ce1ff2beaa7aa4e4ae0c2bac54f903fcf7974e803fc6fa9fda053e1d2cacb83,a828aad27628c5fb2e2ddcf221ef5aae052969819fced8de9bb79da990976e64,017dc73ab8f47e8dc445b8a07a024c16c1c084fdeb890734eabfd2c0b16fb271,e3efcbd9595dd935f5564dd02b099525874aeae4ffd04ad28f8cb6031a2f0a8f,98acf1cd9ab5f7be430ee638ee430d3023fcdc06c6b06146b50ce4eb3fea2500,ad193aca6d00e0b3e17768fcd29030ad602bf8ddbb65fa80fa6348951cfa65dd,d90be8330ca99316988b57d94c45df395e30e31b07e48656c5fc36a536f59b54, verdict recorded, PNGs deleted
CI: backend=github (route probe `ROUTE_BACKEND=github ROUTE_RUNNER_LABEL=ubuntu-24.04` from `gh-slice.sh route`; run 50613899458 on test/github-actions-extended_industrialization at b12415f, dispatched manually with `gh workflow run -f selftest_name=fertilize`, so no ROUTE_DECISION line; GitHub-hosted ubuntu-24.04, the backend the probe chose); single backend: no other backend tried

## Slice 55 verification (0.1.53, pin `7ec3f5b`)

The record lines of the newest slice (the changelog entry above carries its detail); kept here so
the machine-read gates see the newest lines last.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices
Visual: screenshots read-open 8 frame(s), sha256 81dc2ef82367876b31e242929a95a1fac142e88726777ed1c7f1abaa1b9ef436,95d8472a86c8bf1c7eba91487eecc2608d18e72903b9159ae2a73d439ea67ca8,ea25a5d121e40573ed0effaa0c76c9f23cd3e29a0212dc3ddf71725c94229c37,b8e8272f48ed6e99d28916646b191967383344a9295945e587a748e143be1d55,8784b9b63862e311f8888251c657104ecb57150322db195a5e71098dd1812a59,2a67b6be736b951b7ada9279375e9dfb6a2b2b76b8169c27c4f49407cfcbfb71,5b9b27b0766dab89614e2f3b88464c6e189a05a0ee9158c0d26637f109733187,50560863d06586037ede81730fc287c88ab740e8a9293e3d27ca8a746a1107ec, verdict recorded, PNGs deleted
CI: backend=github (route probe `ROUTE_BACKEND=github ROUTE_RUNNER_LABEL=ubuntu-24.04` from `gh-slice.sh route --kind full`; run 50628523620 on test/github-actions-extended_industrialization at d7e22e6, dispatched manually with `gh workflow run -f selftest_name=plantingmode`, so no ROUTE_DECISION line; GitHub-hosted ubuntu-24.04, the backend the probe chose); single backend: no other backend tried

## Slice 56 verification (0.1.54, pin `7ec3f5b`)

The record lines of the newest slice (the changelog entry above carries its detail); kept here so
the machine-read gates see the newest lines last.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices
Visual: screenshots read-open 8 frame(s), sha256 0e1da0dbb9e28c75e58baeb8cfd3c5fb66a73aae0c3d6aa8dcf90bf5519917f3,0179247573376e9a1b0c80ebb2a9e62999fe405ae3e9fddf8b3681a5984e494e,d7e1627e434515c4678d8f6f50f4af33b7be28440b15f718de5f5ce4183a5bf7,c6168f365756fbb202f98e06a13bc39943466b922b441b48524a401694105a61,914d8504e91733623b0f8a45c4969308fb3aa117326cad6df0244ee4fe000d30,be1c7efc912d405fcae50c2202498f8aca9368d7faaa634417efdb27f8a58b67,87521d96b0ad17b5d92239351d61f77744da37f4e66dc834928ff9f8ccec59c1,da335ac73c2868e3dfbfc0d44cd11e4e3a2ff1a38636ead2cadb9698c68e83b8, verdict recorded, PNGs deleted
CI: backend=github (route probe `ROUTE_BACKEND=github ROUTE_RUNNER_LABEL=ubuntu-24.04` from `gh-slice.sh route --kind full`; run 50644403130 on test/github-actions-extended_industrialization at 5c806fe, dispatched manually with `gh workflow run -f selftest_name=quadrants`, so no ROUTE_DECISION line; GitHub-hosted ubuntu-24.04, the backend the probe chose); single backend: no other backend tried

## Slice 57 verification (0.1.55, pin `7ec3f5b`)

The record lines of the newest slice (the changelog entry above carries its detail); kept here so
the machine-read gates see the newest lines last.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices
Visual: screenshots read-open 9 frame(s), sha256 d7c3b4056067a64294e9ce18cac2236a57367e27a7edc9b9b3ea81b02eb01cd3,bbc8e005e70b489a7acc840a6ac80a36b2abe9b02d08e1de12d52dc739b30aa7,d095ef007c5076d7a384578491147ddcab19152cb55106956b6f41c9d463a679,b58e5223226f11d23671188e58968909786916a0c0ca59b902cf82bbbf7bc1b3,d81ad0ece53c51fd13b1151b037469aafbbe126f13c1390fb8a818c5af258d2f,c985333ee5cb59b9ff41f74d7e5014eedcaee96104da9eb469ac0eeeddc2e183,e0250ee9ae257b3e9725bd9a79bd67c6510035a9088cc86daa154e54476c8701,55e67e49698f66aaa9e53f32293d362eade80a0065c427b86ace5160479e02f3,6ddae221cb0abf08f8b7f2a90ceacf6ab270d71c52348c73d6c2ca58cba2c668, verdict recorded, PNGs deleted
CI: backend=github (the dispatch attempt printed `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` and was then refused at the queue-backlog cap - `ROUTE_ADMISSION backend=github allowed=no reason=queue-backlog (running 17/20 queued 21 >= 20)`; the evidenced run 50662551291 is the push-triggered run of the same branch on GitHub-hosted ubuntu-24.04, so no second ROUTE_DECISION line exists); single backend: no other backend tried

## Slice 58 verification (0.1.56, pin `7ec3f5b`)

The record lines of the newest slice (the changelog entry above carries its detail); kept here so
the machine-read gates see the newest lines last.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices
Visual: screenshots read-open 10 frame(s), sha256 407b415274c7d0ca481599777970ea9d0564d53307dd7f0d104577ad2a6c7a15,a01fdfa4e4158a72cdf429c248d1d3c5f4e3f3d30a85bb65dc7be87a68936073,1c49ccd1ee8efc15d96762b078d9793db1956b6646bc7c31e30d58b62fa0fe58,fdb186caff9aadb7fdc3569b617601145b9d9b61c2ed50d9c55a1f725052962a,ab1d13cf491fca1f141a2f666ea82738d1868643e210558b4192598d14a9da61,e303cd2966df76ef4f7d681e0359c344005ce855e23cbdadd5265daba34972a4,00b15a72c0586bd100ddfbc311fba46fdea2cd13c583ac80bc73ed6718680b5e,8b0f380bbd6e664d28887adc9945b9d46596c9e712669e4155375f628dd07aec,0e61484ff3d1525e8168ff41e5dbe5ddbe79ad5ea6c9aa2274079f9dced4fbf0,107088c94968067b0a9391b7bc739e2ec84c67411491c0a05b69e04a50289bf7, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 from this slice's dispatch attempt, then refused at the queue-backlog cap - ROUTE_ADMISSION backend=github allowed=no reason=queue-backlog; the evidenced run 50680276658 is the push-triggered run of test/github-actions-extended_industrialization at cbe0dec on GitHub-hosted ubuntu-24.04); single backend: no other backend tried

## Slice 59 verification (0.1.57, pin `7ec3f5b`)

The record lines of the newest slice (the changelog entry above carries its detail); kept here so
the machine-read gates see the newest lines last.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices
Visual: screenshots read-open 11 frame(s), sha256 2d91dd62138230e8a37eb02cf2d65ed14149956e57d4c45b7edcc4c33f02a4ea,486d152547d3309932705e69f48c477a663ebd7118d4a7694b182b5793bda8a1,3db7bc00978453fadcbd3378e107eb1d25e0b5078a66fc4681cddd1fc0080b4c,08b6f0b58593f201a2b5d66484a4919ed7cff4f5419355e8daacae2496424968,57613ffc8f181e5681b7e57facaca9bb50ec6baf8b0184621ac894f3da1da0df,ce0524281417bafa6dd8b7388d785f985f28784143f44371f82954903697c1ee,18d3589db4344de849f05b64733ae38b0e7c3f74fd34b2f0923ff9ce5e915fc2,384b44bc081f7994d9950e7bd2da26464c8d57b73a627b317b2c64271a7b4174,34a3e2c8d60fb1c765ebfd1b14f06c588e475319c88fed3b46a4e9c7f1db134f,cbcb22512a3dd3c1e86dba37f4b1fb72f57a45411d4573c242d0852bdc50071a,3b0102e4da8647e58e037ae34c9936e813737149bb1de7dbe4cdbef73d743c25, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 from this slice's dispatch attempt, refused at ROUTE_ADMISSION reason=circuit-open: queue-stalled backend=github run=50682698219; the evidenced run 50698593567 is the push-triggered run of test/github-actions-extended_industrialization at c63f064 on GitHub-hosted ubuntu-24.04); single backend: no other backend tried

## Slice 60 verification (0.1.58, pin `7ec3f5b`)

The record lines of the newest slice (the changelog entry above carries its detail); kept here so
the machine-read gates see the newest lines last.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices
Visual: screenshots read-open 12 frame(s), sha256 dd401d6d8cefab1f9681a25ee0e997ef322066ec9545ce0f588188b4f2af3dca,671f97a842cb00c3f01948f0a740b96bb951d4cfb04de89936dbce2400c3cd74,baea4f360b94e1792e8c584d6de82fb1b1951d2029d9a3197bffdd7b7dd88588,ecc13033ab9a2a78dabbf6ace4c576a9766eefd31be5c35f1845212aa2b7dea7,618e97473a26b9b98a8c59369e52bf111e0a89ce83a0ae155d3e8fadac200004,cd64ef9acf7a42cfe54024ebd9cba1177bf9e8874094ec91bdb6ee34bd8a596f,36ad34e9c6a20448e0b558452a3e4a2c6a8657c50dfe3bfbc0394f41238904ce,738df5c0ecea129e8310365275d8b1f45ad952e06305f53bb1cf80d098b218b4,6df1189ab5c929cb834b51f94ac3be9d763b1608849110ea385e40259c295473,c3b1d4e568c0abbbb133c9d3171c510a332c65050aca0f43834f7193d3d6b6f3,72fb84eda8104773e48c536b8727ecf9bd3db5c670b0719119e2f193de61564e,427683e2198fa6b797c5c84ffc21250f093def5f200d5e5e251b70015e3b395c, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 from this slice's dispatch attempt, refused at ROUTE_ADMISSION reason=queue-backlog; the evidenced run 50761984105 is the push-triggered run of test/github-actions-extended_industrialization at 10b69b56 on GitHub-hosted ubuntu-24.04); single backend: no other backend tried

## Slice 61 verification (0.1.59, pin `7ec3f5b`)

The record lines of the newest slice (the changelog entry above carries its detail); kept here so
the machine-read gates see the newest lines last.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 13 frame(s), sha256 08333ca757399a34908176196d86d3b0de50ff939e8ea416258c6e0f333f7882,b63c084570bfc37b00e9bda46982c100556feb79c966bd60e7d0b04d3e87fa7d,ff594e405e373ace637aee67e6862bc1cf0252ff3b62a94f1316da2bd2300b8c,7cceae95f9782bb4de056ab011ccbe49bc140be811fe291c4a0f4aaad841a107,01fc350a371b7e4597fcc874bb57d15a57161bdb838ce485b3b9a4789f0b92a1,7808799db8f43ddf5f581a692868ae6f041cfbee5ca8df9545123ef475e8bb75,28d63162b34f0b57a79bdafcd122f9bb68f8d53e6b0a6d7b94608c3fa7fdd72d,9545d23e3994c6195140a89717c64a6dce8f43897825c9f665d7e37fb756b7ae,d307ba348fa1a737fcca2d546605b1972e1622feb9593cf96471ec07215ce8fe,d01405d7eab09e8ea40e97952ab34b8e5c4cd3548a18e84f8d54f62b13434fed,4a93f7a0f060009e32393e20b201fb69a0a7cec8869962d66bb3aad1e72a20a5,080763a97ec3942849b049a207c4f0833ec013e1d25329f44671470e5a25eaf1,1685908bc05926212dd05505c79793124d0953b5af2bc7325e4e29a5ac08642d, verdict recorded, PNGs deleted

CI: backend=github (route probe ROUTE_BACKEND=github ROUTE_RUNNER_LABEL=ubuntu-24.04 from gh-slice.sh route extended_industrialization --kind full --dry-run; the evidenced run 50831139925 is the push-triggered run of test/github-actions-extended_industrialization on GitHub-hosted ubuntu-24.04); single backend: no other backend tried

## Slice 62 verification (0.1.60, pin `7ec3f5b`)

The record lines of the newest slice (the changelog entry above carries its detail); kept here so
the machine-read gates see the newest lines last.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices
Visual: screenshots read-open 14 frame(s), sha256 cfa04b120570e10e27a4098d0377430dc03a374ac80509b737d449ca0c19938f,6b57bb15835ffcd6cb39c7e7f0182d5f7e60a09f292a9ae0146c8d041c6a088d,6e936dc7f2d206003c23cbc9a90e2b8135b181e37fa96a9bba34e31f78f662d6,e1f75c0d0a7e946028b0d2f2f432906ce72e0f9b53e18123af85fc0548912557,01d8b9aa130ed2f3a932abdfd3928475bc7bb7a5373b9783ce1f384e7c57ac25,493c4b543064ed0aeff0b5ebe1c745aa8cdef6a8ed75bfa9f610602a52f6bf6c,4b2d6ef9a8bc0237dc4b458b81439f575132191622cf5e7b4d796dafc8ec93f1,231379a24b3c16cb687884c90e9b9a6c92d8e598da1e6627796dda69c7078be7,c7a7d30ec00af1a19e324bb53cf327af43ed158bdfd65f00ecbecac9e6af49ac,33780c284bc7844c280b627d4320108aeabd856d67b8f4835203e7f6aa718b6d,47bdb98df8954d0642e39cc6e4ab797238643c03d71235ba1a64d64a6458ab8d,599b9b1a839289877d85f5be278e0bdb61d2936e73a7270568438e6fa06828ce,cd2df445646cd9d90eb072c59c8faeef128dc2d3215c7e62fe953935851c2e83,4c45d2c2fc22d200bf3451ad35691f0202bf7b21461d0c01a71dcd68216340f7, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; run 50931774152 on test/github-actions-extended_industrialization at 2bd1ebd, dispatched with selftest_name=shapes after ROUTE_ADMISSION reason=queue-backlog-bypassed with GHSLICE_ADMISSION_BYPASS=1); single backend: no other backend tried

## Slice 63 verification (0.1.60 evidence-only, pin `7ec3f5b`)

The steam farmer's larger shape in game (the shape coverage row's remaining gap: slice 62 proved
the size-1 tower on the electric farmer only). **No product change**: the shape rule is generic
over the tier since slice 62 (`farmer_matched_shape` + the glue's `farmer_formed`), so the
delivered package stays **0.1.60, 545,188 B sha256
`d7d9d97f58158146227d9a75896191d60529f8db32a5ba08b6e26f7efee111f6`** - an evidence-only slice,
not a version (the 2026-11-21 ruling). `tools/e2e.sh` carries the new phase and its vision scene
only (the harness is not part of the shipped package).

Gate (`topup-0.1.60b/gate.md`): licence-gate exit 0 (`MIT status=ported -> dispatchable`),
dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never an Add`); GitHub
mirror `main` head 0.1.55, PR #3456 OPEN carrying 0.1.56-0.1.59 (0.1.60 queued for append,
unused on the PR).

TDD note: no new unit test was added, because no runtime rule is new - slice 62's
`a_larger_farmer_shape_is_matched_by_its_tower_and_works_tiles_beyond_the_smallest_disc` already
asserts the steam tier's shape-1 match, so a red ladder run cannot be produced honestly here.
The fail-capability proof for the new in-game assertion is the named inversion `SELFTEST=shapes2`
(below), and the default leg is the `ubuntu-24.04` differential.

Proved in game hosted (run **50956435759**, branch `5df1f5c`, dispatched manually
`gh workflow run -f selftest_name=shapes2`; the earlier push-triggered twin 50947685156 carried
the same default-leg bytes but only the generic inversion, so it is superseded): ladder green
(fmt 0, **289 unit tests**, clippy 0 warnings), package built twice byte-identical **545,188 B**
sha256 `d7d9d97f…111f6` (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=7ec3f5b…`,
`SHOT_GATE=PASS frames=15`; in game the steam size-1 tower read `formed yes, shape 1`, the far
tile `685,104,237` (template `(5, -1, 3)`) read `minecraft:sugar_cane` with slot 0 `empty`, while
the size-0 steam twin read `shape 0`, planted its inside tile (`minecraft:sugar_cane`) and the
same offset stayed `minecraft:air`; default e2e `PASS` + `EXIT:0`; the named inverted
`SELFTEST=shapes2` leg failed at `FAIL: SELFTEST: the steam size-1 farmer planted the far disc
tile beyond the size-0 radius, so the assertion is alive (selftest: must fail)` with `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices
Visual: screenshots read-open 15 frame(s), sha256 86b01ac27e40398c970e0d5df9ba246831059cb4ae509f94d68e64d2f39b080f,c52945094d816e4a06e7857f67e67b737d6790e459b0dd772c93a3d3f2f0e674,04b9d5d62c6cb0515a4af55cc56936f5f3da46d6668658cbc8a56092be0d1a80,92796e984f21f6a7a70156009d29e24a455668b9d0177b17087ecbe6bd064ecf,1fcb86b28f9d06887bd898e6ccafd81c8cd97fda589382b61236a86df7387bdd,3c4882bf7b4077978f410b01f9dfa2a8880d0142b17b7aeb2eef72a0a1c06f84,d417643edcd9273883a49e248431f0a85596f85ca9764bee7890e9ca4edc3ea0,e26f9b45bb72da8200462cba58695427140ba273dadfec0c0b32564b383e0ad7,074d70df27b255ba32ccd87287f6c343bff9d7fb2ecad334a767e7107336ff4b,dde08c791a6decd888fc15598cad7705af4a43a41d1ac4a5555ed8598b1cd1c9,c4863bf27f3fd5af76b479f4bc9fadf40b7cfc0b74c933f45ef1e2bd28c48dba,ea97eab5f843db4b4604b5fb965908458b81afcaa5240d8350dca479ba07581d,e260b7d36ebd198cc1c155439e4aa1bbc0f04af681dab7a50c89eb1e8e68b905,1e9a16806934b9fcbd6f5686b2a65d7238cad01599931bb01b12b16880d285e6,91b8cd2e849fb22be83e2c314a2e4d9f59c700408bf129a307bd55a5e61a2f33, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 on the push-triggered default-leg run 50947685156 after ROUTE_ADMISSION reason=queue-backlog-bypassed with GHSLICE_ADMISSION_BYPASS=1; the final shapes2 run 50956435759 at 5df1f5c was a manual gh workflow run on GitHub-hosted ubuntu-24.04, so it has no ROUTE_DECISION line of its own); single backend: no other backend tried

## Top-up re-gate 3 verification (0.1.60 evidence-only, pin `7ec3f5b`, 2026-12-22)

The notes-tail Next slice re-gated against the unchanged pin (evidence
`ports/_shared/evidence/extended_industrialization-topup-0.1.60c/gate.md`). The brief's named
family (the steam farmer's larger shape in game) is already delivered as slice 63, so this
respawn re-gated the current Next slice rather than repeating that in-game leg.

- `farmland_trample`: **present** - `hooks[276]` (`BlockEvent.FarmlandTrampleEvent`
  counterpart), `Hooks::farmland_trample(&dyn LoopContext, &mut FarmlandTrampleEvent) -> Flow`,
  event fields `entity, pos, state, distance, cancelled`. The cancel is expressible from the
  event alone; the disc/tilling lookup is not readable inside it (`LoopContext` at
  `phase.rs:959-978` has no level access), so it comes from mod-memory state cached by the
  farmer's own tick (a recorded deviation, no blocked symbol).
- `moisture_change`: **present** - `hooks[465]` (`MoistureChangeEvent` counterpart),
  `Hooks::moisture_change(&dyn LevelHost, &mut MoistureChangeEvent) -> Flow`, event fields
  `dimension, pos, from, to, cancelled`. Cancel is expressible; the 50 mB water spend is not
  (`LevelHost` at `world/types.rs:1578-1683` is read-only: no block-entity write and no
  `pos -> BlockEntityRef`; `Host::block_entity` and `BlockEntityRef::merge_data` need
  `ServerHost`), so it is `blocked(in-event water spend)` and the faithful route is a deferred
  debit on the farmer's next tick (documented one-tick deferral).
- `grep -rnE 'moisture_change|farmland_trample' ports/extended_industrialization/src/`: 0 hits
  (neither hook is used yet, as the coverage row says).
- Registry at the gate: `main` head 0.1.60, no open `submit/extended_industrialization-*` PR
  (#3456 merged 2026-12-22T02:11:21Z); package unchanged 545,188 B `d7d9d97f…111f6`,
  manifest 0.1.60.

No product change: 0.1.60 stays; no hosted run was dispatched (no new bytes, no new in-game
leg) and the standing hosted run 50956435759 is the unchanged-bytes proof.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/none (no Rust change)
Visual: headless (evidence-only pin re-gate: no in-game leg ran, no product change - the delivered bytes are unchanged and the standing hosted run 50956435759 is their proof), no frames, no visual claim
CI: backend=github (standing run 50956435759 on test/github-actions-extended_industrialization is the unchanged-bytes proof; no new dispatch in this evidence-only re-gate, so no fresh ROUTE_DECISION line); single backend: no other backend tried

## Next slice

**The farmers' trample and moisture listener** (deviation 28's remaining half: the tilling toggle
also turns on upstream's `FarmlandTrampleEvent` cancellation and its `FarmlandLoseMoistureEvent`
handler that spends 50 mB of water to keep disc farmland from drying). Re-gated at `7ec3f5b`
(re-gate 3): both hooks are present (`farmland_trample` and `moisture_change`); the trample
lookup rides a disc cache maintained by the farmer tick, and the moisture spend is a deferred
debit on that tick (the hooks are read-only - the exact 50 mB cannot be spent inside the event).
In-game assertion: with a formed farmer, its tilling toggle on and a hydrated disc farmland tile,
jumping onto the tile leaves it `minecraft:farmland[moisture=7]` (read back with `ctl block`)
while a control without the toggle turns it to `minecraft:dirt`; then force moisture loss
(`setblock` the tile to `moisture=0`) and assert the farmer restores it to 7 while its water tank
falls by exactly 50 mB, with a water-less twin leaving it at 0. `SELFTEST=trample` inverts the
trample assertion.

## Slice 64 verification (0.1.61, pin `7ec3f5b`)

The farmers' trample and moisture listeners (deviation 28's remaining half; the coverage row is
new). **Product change**: the two `FarmerComponent` listeners are carried, so the package is
**0.1.61, 550,526 B sha256
`e218696ad2d310c1b09db4370b867c4b0e0154de9bb719c6d0fb3c444c8fb1b0`**.

Gate (`topup-0.1.61/gate.md`): licence-gate exit 0 (`MIT status=ported -> dispatchable`),
dispatch-gate exit 0 (`OURS on main (status=ported): publish an Update, never an Add`); GitHub-mirror
registry `main` head 0.1.60 with no open `submit/extended_industrialization-*` PR (0.1.61 unused).

TDD red (run **51028041448**, head `bfb6c20c`): fmt `EXIT:0`; unit `EXIT:101` - **293 tests, 289
passed, exactly the four new DiscCache tests failed**
(`a_disc_cancels_trample_only_with_tilling_on`,
`a_moisture_loss_queues_water_only_when_the_disc_can_pay`,
`a_stale_disc_is_dropped_after_its_ttl`,
`a_queued_debit_waits_for_water_and_survives_a_refresh`); the e2e job skipped by the
`needs: ladder` gate.

Proved in game hosted (run **51035274889**, push at `c5432ce3`; an earlier ladder-green run
51029249388 at `3cdb0cf1` failed its e2e at `FAIL: the restore did not cost exactly 50 mB (water
3450 -> 3450)` because the drying window had drained the buffer - the harness now refills energy
before the restore): ladder green (fmt 0, **293 unit tests**, clippy 0 warnings), package built
twice byte-identical **550,526 B** sha256
`e218696ad2d310c1b09db4370b867c4b0e0154de9bb719c6d0fb3c444c8fb1b0` (`BUILD_CMP=identical`),
`CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=7ec3f5b46c2…`, `SHOT_GATE=PASS frames=16`; in game
`trampled tiles: tilling-on minecraft:farmland[moisture=7] / tilling-off minecraft:dirt` (the
trample differential), after the random-tick drying window A still read
`minecraft:farmland[moisture=7]` with its water down 4,000 -> 3,350 in whole 50 mB steps while the
water-less C read `minecraft:dirt`, and a forced `setblock … moisture=0` was restored by A for
exactly 50 mB (`restore: water 3350 -> 3300`) while C kept 0 water and its `moisture=0` tile; default
e2e `PASS` + `EXIT:0`.

The inverted leg: the push run 51035274889 has no `selftest_name` input, so its `SELFTEST=1` leg is
the generic LV-panel inversion (`FAIL: SELFTEST: the LV panel's buffer rose from 2240 to 17920 FE
in the sun, so the assertion is alive (selftest, must fail)` + `EXIT:1`).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices
Visual: screenshots read-open 16 frame(s), sha256 5fb86a9fcd239f563a37dade2dcb28ad492a9d98e2222c82939bdba4420a5b9e,05cd08168225e9fc1a1bbffb0aa5b56b7617c26a2e727d86ac1890afc1e354f5,e6f9160b5ae8de318f2d863130dfb0e35a2efeaa073f51d439d17b86afd0680e,f6809e9cfcc9e81c8341a0089f664d24eb38620d483d0b32b9e0e1a0faa46396,be03631abb59f2aba94b689fbbdb1cd31f9df421097596b7b96f7565eab1321d,e10531bbdafd3c2785685d11413d6d15d6029a014c1a3aa9046223c249ab6146,e65172e57b4372b76acc86db6297cb4f01a1279f3834d2d23e0e7f4499d1d827,ea799721c73396ce0e3fc2632c22b23c5edd6d7fdea387953234e2d0e5bcf071,c1aca60effc74055d4c5d6fe8b2c0488039fea14dd41be850e49c3b67dd32d89,987418175814faeb7e4ce424f7ee90884b7f273e293c2ff3862c1805cd5359ed,6ab31f694e5abb67812819b69a8caf8c7e3d707b722f0de1d4a4c4036e30d0fa,0bfff18abd37a773670b99f8f92c416ae4627dcada54371a05936b42de9a1737,8f4e582dd2e0837037bc7a3afea8a0add0a72262e3fa13075988dd919e16554f,11166588d89989edbfd82b3d201a742e2eeb03c67803565d70bebba41ad50fea,e359e708a70fa13f48c468d9d4b683e78b3c2b58616c5bec736cddfae023e121,4bebea7671c63dc93d584fe7241816e05a4dc8d9599b014743de7e61a047812d, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full run=51035274889 runner_label=ubuntu-24.04 from the mirrored route-decision.txt; the evidenced run is the push-triggered run of test/github-actions-extended_industrialization on GitHub-hosted ubuntu-24.04); single backend: no other backend tried

## Next slice

**The farmers' output auto-extract** (the coverage row's remaining `not ported` farmer family beside
the GUI selection and upgrades: a formed farmer pushes its output slots into an adjacent container
on its output face, as the extractors and waste collectors already do since slice 53). In-game
assertion: a formed electric farmer with a full output slot and a chest on its output face empties
the slot into the chest on its tick (chest slot 0 read back with `ctl`), while a no-neighbour twin
keeps its product; the port needs a real output face first (the farmers declare none today), so the
brief must name the saved-face surface and a `farmerout <pos> <face>` harness command, and
`SELFTEST=farmerout` inverts the push assertion.

