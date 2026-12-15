# Extended Industrialization → Horizon, slices 1–31 plus the bending/alloy gate (the canning machine, the solar panels, the solar boilers, distilled water, honey canning, the electric honey extractor, the steel honey extractor, the composter, the brewery, the waste collectors, the farmers, the large furnace family, the processing array, the electric beacon, the machine chainer, the tesla family, the large configurable chest, the universal transformer, the nano suit and electric tools, the steam chainsaw and robot auto feeder, the tesla calibrator and lethal coil, the tesla handheld and player receivers, the bending machine and alloy smelter gate, the canning machine's generated families, the steel canning machine, the honey bucket pair, the distilled water bucket pair, the manure and acid bucket pairs, the crystallized honey item, the tesla interdimensional upgrade, the tesla offhand placement link, the cross-dimension tesla gate, the tesla hatch replace-swap, the mojangtables gate, the lethal coil placer exclusion, the processing array's generated brewery batch)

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
- the **redstone control** upstream wraps the tick (`RedstoneControlComponent`, default ignore)
  is not ported, as for the panels: the extractor runs whenever powered. Its fluid auto-extract
  is likewise left to the fluid capability, which is the automation path.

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
  1 operation every 10 (steam) / 5 (electric). The port runs harvesting and planting (deviation
  28); a crop is harvested only when every non-voidable drop fits the outputs on simulation,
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

Every input is carryable at `11cd443` (checked before writing code): the shape is a pure
runtime rule over block reads (the level's block ids), crops are read by id and `age`
property, drops roll through `level.block_drops`, harvested blocks leave with
`level.set_block(air)` and planted ones go in with `level.set_block` of the item's block
state, and the tanks/slots/buffer are slices 1–10's declarations on the controller block. No
`blocked(<symbol>)` was needed; the hatch blocks, the GUI shape/task selection, tilling,
hydrating, fertilizing, trees and growing plants are recorded deviations below, not absent
pin surfaces.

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
| canning machine, **steel (steam) tier** (the jar's `EIMachines.java:254` `.steel()` machine over the shared recipe table) | **tested** (slice 24, `0.1.23`) — the steam slot reads 4,000 mB; the steam-less control runs nothing (parsed steam 0 unchanged, glass bottle and 350 mB of water untouched, `active none`); with exactly 200 mB of steam filled the filling run spends all 200 mB (parsed 200 -> 0) for one water bottle in output slot 2 with the bottle and water consumed (`SELFTEST=steelcanning` inverts, `EXIT:1`); the tier numbers and both runs are unit-tested (`the_steel_canning_tier_is_the_jars_steel_numbers`, `a_steamless_steel_canning_machine_runs_nothing`, `the_steel_canning_machine_fills_a_water_bottle_paying_200_mb_of_steam`, `the_steel_canning_machine_declares_its_tanks`) |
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
| **the solar panel's auto-output and redstone control** | **not ported** — upstream pushes FE to neighbours (`EnergyHelper.autoOutput`) and reads a redstone control component; this slice publishes the extract capability instead (the automation path) and runs regardless of a signal (upstream's default is ignore) |
| bending machine, alloy smelter (data recipes) | **not ported (gate re-derived, bendingalloy slice, pin `11cd443`)** — all 37 jar material rows (22 bending at 2 EU x 50/100/200/400 by hardness, 15 alloy at 4 EU x 200/1800) are `blocked(<item>)`: every bending output is a `modern_industrialization:<material>_curved_plate`/`_ring` over unregistered `c:plates/*`/`c:rods/*` inputs, every alloy output a `modern_industrialization:<alloy>_ingot` (brass `create:brass_ingot`) over unregistered dust/ingot/nugget/storage-block tags, and the one EI output (silver curved plate) is `blocked(c:plates/silver)`. The five machine blocks (bronze/steel/electric bending, steel/electric alloy smelter) are surface-expressible but `blocked(no carryable row over registered materials)` — see deviation 34 |
| **the electric honey extractor** (the block) | **tested** (slice 6, `0.1.5` at `11cd443`) — placed facing east beside a `minecraft:beehive[honey_level=3]`; the readout sees `hive 3`; breaking it with a stone pickaxe drops its own item (26.3 loot, `drops:{…electric_honey_extractor:1}`), and an unmodded game answers `Unknown block` for it |
| **the extractor's generated rule** (100 ticks × 4 EU → one level → 400 mB) | **tested** (slice 6) — with exactly 4,000 FE in the buffer the run ends at `honey 400/32000 mB`, `0/32000 FE`, the hive block itself reading `honey_level=2`; the 400 mB then leaves tank 0 through the fluid capability (`Extracted 400 mB of extended_industrialization:honey from tank 0.`). Unit-tested (`the_extractor_pumps_100_ticks_then_takes_one_honey_level`, `the_extractor_spends_nothing_without_a_hive_in_front`, `the_extractor_pumps_a_dry_hive_but_takes_nothing_from_it`, `a_full_tank_keeps_the_honey_level`, `the_extractor_holds_its_pumping_ticks_while_unpowered`, `the_hive_sits_in_the_facing_direction_only`) |
| **the extractor's hive-less control** | **tested** — a fully powered extractor facing plain stone reads `hive none`, banks 0 pumping ticks, holds 32,000 FE and harvests 0 mB after 40 ticks |
| **the extractor's tank and buffer** | **tested** — the tank is declared output-only (32,000 mB; `the_extractors_tank_is_32_buckets_of_honey_and_only_gives`), the buffer insert-only at 32,000 FE; `energy 4000` sets it through the command and the harvest spends exactly that |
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
| the waste collectors' own craft/assembler/packer/unpacker recipes | **not carried** — they name MI components (`fluid_pipes`, `copper_rotor`, `bronze_machine_casing`, `pump`, `tin_rotor`, `basic_machine_hull`, `tin_cable`, `steel_upgrade`), none of which this campaign's MI port registers; the creative tab is the entry point |
| **the farmers' shape** (`FarmerShapeMatcher` / `ShapeWrapper`: base layers, pipe layers, dirt disc; steam sizes 0–1, electric 0–3) | **tested** (slice 11, `0.1.10` at `11cd443`) — the pure rule generates every size (26 base + 9·(size+1) pipe blocks; discs of 52/128/212/340 tiles) and matches a built shape block-for-block; in game both tiers' smallest shapes form (controller readout `formed yes`) facing south, and the steam farmer missing its centre pipe block reads `formed no`. Unit-tested (`the_farmer_shapes_are_the_jars_tower_over_a_dirt_disc`, `the_farmer_template_rotates_as_mi_s_shape_matcher_does`, `a_complete_farmer_shape_matches_and_a_wrong_block_breaks_it`). Hatch blocks in the pipe layer are **not ported** (deviation 27) |
| **the farmers' harvesting cycle** (tall crops of the jar's data map; bush crops at max age) | **tested** (slice 11) — in game a two-high sugar cane column is harvested for 2 sugar cane in slot 2 with the store spent to 0 (electric 3,200 FE parsed, steam 1,280 mB parsed), the column gone (`minecraft:air` read back) and the product taken out through the container capability; unit-tested (`the_steam_farmer_spends_1280_mb_of_steam_to_harvest_one_cactus_column`, `the_electric_farmer_spends_320_eu_in_5_ticks_and_harvests_every_column`, `the_harvestable_kinds_are_the_jars_data_map_and_the_bush_crops`, `a_farmer_with_full_outputs_harvests_nothing_but_still_spends`, `a_voidable_drop_is_discarded_when_the_outputs_are_full`). Trees and growing plants are **not ported** (deviation 29) |
| **the farmers' planting** (`farmer_plantable` block items onto empty disc tiles) | **tested** (slice 11) — in game the electric farmer plants an oak sapling from its input slot onto its first empty tile for another 320 EU (`minecraft:oak_sapling` read back at the tile, the input spent); unit-tested (`the_farmer_plants_on_its_planting_interval_from_its_inputs`). Non-block-item plantables (seeds and crops carried as items) are **not ported** (deviation 30) |
| **the farmers' mis-shaped / unpowered controls** | **tested** (slice 11) — in game the steam farmer missing one pipe block spends no steam, banks no process ticks and harvests nothing over 45 ticks with 1,280 mB in its tank, then forms and harvests once completed; unit-tested (`an_unformed_or_unpowered_farmer_spends_nothing_and_advances_nothing`) |
| the farmers' tilling, hydrating and fertilizing tasks, GUI shape/task/planting-mode selection, redstone control, enchantment module, upgrades, auto-extract | **not ported** — deviations 27–28 (tilling defaults off upstream; the toggles are GUI-only) |
| **the farmer blocks (steam/electric) and the four casing blocks** | **tested** (slice 11) — both controllers placed, formed and broken into their own items (26.3 loot); the casings are content blocks read back by the shape matcher. An unmodded game answers `Unknown block type` for both farmers |
| the farmers' own craft/assembler recipes | **not carried** — they name MI components (`robot_arm`, `steel_machine_casing`, `large_motor`, `large_pump`, `analog_circuit`, `motor`, `steel_combine`, `bronze_machine_casing_pipe`), none of which this campaign's MI port registers; the creative tab is the entry point |
| **the large furnaces' shapes** (`ShapeTemplate` layers: fire-clay/bronze, heatproof/coil, plated bricks roofed) | **tested** (slice 12, `0.1.11` at `11cd443`) — the pure rule generates every registered shape (25 members each) and matches a built shape per facing; in game all four documented shapes form (controller readout `formed yes`, the electric furnace at shape 0 on cupronickel then shape 1 on kanthal), and the steam furnace missing one fire-clay block reads `formed no`. Unit-tested (`the_batch_shapes_are_the_jars_three_layers`). Hatch blocks in the flagged layers are **not ported** (deviation 31) |
| **the furnaces' batch cycles** (MI smelting conversion, 2 EU × cooking time; multiplier × 75%) | **tested** (slice 12) — in game the steam furnace smelts a batch of 8 cobblestone for exactly 2,400 mB of steam (parsed 2400 → 0, batch 8) with the products out through the container capability, the electric furnace smelts 6 cobblestone for exactly 18,000 FE on cupronickel and 8 for exactly 24,000 FE on kanthal; the 67 rows are regenerated from the prepared 26.3 smelting recipes (`tools/gen_furnace_recipes.py --check`). Unit-tested (`the_steam_furnace_batches_eight_cobblestone_for_2400_mb_of_steam`, `the_batch_multiplier_is_capped_by_inputs_and_output_room`, `the_electric_furnace_kanthal_tier_batches_thirty_two`). Tag-ingredient smelting rows are **not carried** (deviation 32) **Amended at 0.1.31**: smelting resolves at run time through the game's ingredient test, so tag-ingredient rows run too (deviation 32 as amended); the sampled steam/electric furnace legs parse the same spends and products as the table did |
| **the macerators' batch cycles** (MI macerator rows, 2 EU × 100 / × 800) | **tested** (slice 12) — in game the electric macerator macerates 16 stone → 16 cobblestone for exactly 24,000 FE (batch 16) and the steam macerator 8 stone for exactly 1,200 mB of steam (batch 8), products out through the container capability. Unit-tested (`the_electric_macerator_batches_sixteen_stone_for_2400_eu`). The 13 plain deterministic vanilla rows are carried; tag-input and MI-material rows are **not carried** (deviation 32) |
| **the batch machines' mis-shaped / unpowered controls** | **tested** (slice 12) — in game the steam furnace missing one fire-clay block spends no steam and smelts nothing over 45 ticks with 2,400 mB in its tank, then smelts its batch once completed; unit-tested (`a_misshaped_or_unpowered_batch_machine_spends_nothing`) |
| **the batch blocks (four controllers) and the five casing/coil blocks** | **tested** (slice 12) — all four controllers placed, formed and broken into their own items (26.3 loot); the casings and coils are content blocks read back by the shape matcher. An unmodded game answers `Unknown block type` for all four controllers |
| **the processing array's shapes** (four registered templates, depths 3/5/7/9: casing, centre pipe column, glass middle-row sides; machine caps 8/16/32/64) | **tested** (slice 13, `0.1.12` at `11cd443`) — the pure rule generates every registered shape (26/44/62/80 members) and matches a built shape per facing, glass variants counting; in game the documented small shape forms (controller readout `formed yes`, shape 0). Unit-tested (`the_array_shapes_are_the_jars_four_sizes`, `an_array_shape_matches_block_for_block_and_glass_variants_count`). Hatch blocks in the flagged layers are **not ported** (deviation 33) |
| **the array running the canning family** (placed machine's recipe type; `processingArrayEU` 1.0) | **tested** (slice 13) — in game one electric canning machine in slot 4 fills one glass bottle from 350 mB of water for exactly 2,000 FE (parsed FE 2000 → 0, batch 1, slot 2 = `minecraft:potion(minecraft:water) x1`, the product taken out through the container capability); unit-tested at batch 8 too (`the_array_batches_canning_eight_machines_for_eight_times_the_eu`, `one_machine_in_the_arrays_slot_caps_the_batch_at_one`) |
| **the array running the composter family** | **unit-tested** (slice 13) — the runtime runs a composter batch on the array's surface (`the_array_runs_a_composter_batch_on_the_same_surface`); no in-game array leg carries it (the in-game leg proves the canning family) |
| **the array running the brewery family** (generated rows resolve at run time; placed count caps the batch; `processingArrayEU` 1.0) | **tested** (slice 35, `0.1.34` at `7ec3f5b`) — in game one electric brewery in slot 4 brews 4 awkward potions from 4 water bottles, 1 nether wart and exactly 1 mB of blazing essence for exactly 4,000 FE (parsed FE 4000 → 0, batch 1, slot 2 = `minecraft:potion(minecraft:awkward) x4`, `active generated:brewing|minecraft:brewing/potion_water_nether_wart`), the empty-slot control with the same inputs parsed inert (FE 4000 and essence 1 intact, nothing taken); unit-tested (`the_array_brews_four_awkward_potions_for_one_placed_brewery`, `the_array_batches_two_breweries_for_twice_the_eu`). Supersedes slice 13's unit-only row. The generated canning/composter rows in the array remain deferred (deviation 46 as amended) |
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
| **per-face input/output/closed modes** (the brief's west-in/east-out pointer) | **blocked(no per-face container admission hook)** — upstream has no per-face slot modes at all (`registerItemApi` ignores direction; the one directional state is the output face), and at `11cd443` `ModContainer` faces are static at registration while `can_place_item` carries no face, so no face could be closed even as a deviation (deviation 40) |
| **the per-slot extract gate on the capability/hopper path** | **blocked(no can-take/extract admission hook)** — `surface.json` has no take/extract admission hook and `outputs` is static, so a hopper or pipe can still pull a configured-closed slot; the port's own auto-extract tick honours the toggle (deviation 40) |
| **locking a slot to one item** (`playerLocked`/`lockedInstance`), the GUI slot panel, the 9x6 menu and the sneak-wrench | **blocked(no item-id resolution in can_place_item)** for the lock — the hook's event carries no host and `ItemKey` is opaque, so an incoming stack cannot be compared with a locked item id; the GUI/menu/wrench are **not ported** (no menu is declared; `chestslot`/`chestout` are the command surface, deviation 4's shape) |
| **the universal transformer's buffer and capacity** (one store of `200 * max(from,to)` EU, LV/LV default) | **tested** (slice 18, `0.1.17` at `11cd443`) — a fresh transformer reads `0/64000 FE (0 EU), from lv to lv, output north, step-down`; set LV->MV it reads `0/256000 FE … from lv to mv, output west, step-up`. Unit-tested (`transformer_defaults_are_lv_to_lv_out_north`, `transformer_capacity_is_200_times_the_higher_tier`, `transformer_status_reports_the_dynamic_capacity`, `the_transformer_declares_the_ev_ceiling_both_ways`). The declared buffer is the static EV/EV ceiling (16,384,000 FE); the dynamic capacity rides in the saved config (deviation 41) |
| **the equal-tier tick** (step-down/equal branch: every face but the output, TO-tier neighbours only) | **tested** (slice 18) — 25,600 FE pushed through the energy capability (`Inserted 25600 FE through the south face.`) drains on the tick to exactly 25,600 FE in the west LV receiver (source parsed back to 0), with the east MV hatch (wrong tier) and the north receiver on the output face (LV, wrong face) both parsed at 0. Unit-tested (`transformer_output_faces_follow_the_step_direction`, `transformer_accepts_only_the_to_tier`) |
| **the step-up tick** (LV->MV: the output face only) | **tested** (slice 18) — 25,600 FE in drains to exactly 25,600 FE in the west MV hatch on the configured output face, with the east MV hatch (right tier, wrong face) and the north LV receiver (wrong tier) both parsed at 0; a superconductor pairing is refused (`Superconductor transformer pairs overflow the declared FE buffer; nothing was changed.`) |
| **the universal transformer block** | **tested** (slice 18) — placed, read back (`info` store/tiers/output/routing), configured through the `transformer` command and broken into its own item (26.3 loot); an unmodded game answers `Unknown block type` for it |
| **the from-tier admission on capability insert; the casing GUI slots/drops; the redstone gate; the item drain/charge use** | **blocked(no energy insert admission hook)** for source-tier admission — `BlockEntityPart` has no energy-side admission hook at `11cd443`, so any FE source fills any face (deviation 41); the casing slots, their hull items and drops, the redstone control and the right-click item exchange are **not ported** (`transformer`/`energypush` are the harness surface) |
| **superconductor transformer pairings** | **blocked(ModEnergyBuffer capacity i32 overflow)** — `200 * 128,000,000` EU is 2.56e11 FE against an i32 declared capacity, the SV hatch's gate (deviation 41); the tick never auto-feeds a neighbour presenting no tier (foreign blocks), recorded with it |
| **electric tools: charge, mine, exact cost** (drill/chainsaw/saber/ultimate + quantum saber) | **tested** (slice 19, `0.1.18` at `11cd443`) — e2e: `toolcharge 40960` fills the held drill through its `ITEM_ENERGY` capability (read back `40960/98304000 FE`), one diamond ore mined with the diamond out spends exactly 20,480 FE (40960 -> 20480 parsed), a drained-flat drill's break drops nothing and spends nothing. Unit-tested (`tool_table_carries_the_jars_capacities_and_damage`, `charge_acceptance_clamps_to_the_buffer_room`, `uncharged_tool_refuses_and_pays_exact_costs`, `break_speed_is_zero_flat_and_setting_times_ten_charged`) |
| **electric tools: strip, hit, modes, 3x3, sweep** | **tested** (slice 19) — in game the charged chainsaw strips `oak_log` -> `stripped_oak_log` for exactly 20,480 FE and one landed hit spends the same; mode enchantments, the 3x3 area price/plane and the saber sweep are unit-tested (`tool_modes_cycle_and_carry_the_jars_enchantments`, `tool_mine_charge` area cases in `uncharged_tool_refuses_and_pays_exact_costs`) with the sweep's travelling entity **blocked(no custom sweep entity type registration in package)** — instant-arc form ported (deviation 42). **Amended at 0.1.33**: strip and flatten resolve at run time (logs/bamboo tags + registry twin; turns_into_dirt_path + dirt_path existence), in game the charged drill flattens `grass_block` -> `dirt_path` for exactly 20,480 FE with plain dirt inert, and the steam saw's lit strips parse the same stripped block (slice 34) |
| **nano suit: equip, protection, abilities** (9 pieces) | **tested** (slice 19) — in game the nano helmet equipped and charged through its capability (`suitcharge head 40960`) grants `minecraft:night_vision` (read through `ctl effects`) while draining 40 FE/t, reads `protection 6 armor`, and flat grants nothing (`protection none flat`, effect gone). Unit-tested (`suit_table_carries_the_jars_capacities_defence_and_abilities`, `suit_thresholds_and_tick_costs_match_the_jar`) |
| **quantum suit/saber extras** (MI quantum attribute, infinite saber damage, creative-flight attribute) | **blocked(MIRegistries quantum attributes are MI's)** for invulnerability and infinite damage — quantum pieces ship the jar's empty defence map (0) and the saber its type damage (deviation 42); **blocked(no creative-flight attribute)** for the modifier route — flight is driven through `PlayerAbilities.may_fly` in the tick instead |
| **steam chainsaw: water fill** (use aimed at water → 18,000 mB; dry/stone aims fill nothing) | **tested** (slice 20, `0.1.19` at `11cd443`) — e2e: a fresh saw reads `water 0/18000`, a dry use on a log strips nothing and a stone aim fills nothing, then the water-block aim fills it to a parsed 18,000 mB. Unit-tested (`steam_chainsaw_fill_fuel_and_burn_match_the_jar`) |
| **steam chainsaw: fuel, strip and burn drain** (one fuel lights it; 5 water + 5 burn a tick; no second fuel while lit) | **tested** (slice 20) — in game two coal inserted (`steamfuel`) light on the first strip (`oak_log` → `stripped_oak_log`, store parsed x2 → x1, burn a positive multiple of 5, water fallen from 18,000 by 5s), the second strip while burning consumes none, and over a 20-tick window water and burn fall by exactly the same amount (50–250). Unit-tested in the same test (trigger only from out, tick clamps, relight from store) |
| **steam chainsaw: bucket auto-fill** (dry saw tops up from a water container in the inventory) | **tested** (slice 20) — in game at water 0 with a water bucket carried the saw reads back ≥17,000 mB and the bucket is emptied to a plain bucket (the drained-source fix for upstream's undrained `tryFillWater`, deviation 43) |
| **steam chainsaw: dig, drops, silk, shear, hits** | **unit-tested** (slice 20) — `steam_break_speed` (8 correct / 1 / 0 unusable), the flat no-drops and attribute clearing and silk-on enchantment ride slice 19's hooks on the stack's own state; the strip leg proves the usable dig in game. Shear and hit fuel-lighting share the strip's `use_fuel` rule |
| **robot auto feeder: feed cycle** (hunger ≤ 18, ≥256 EU, one canned food, tin can back) | **tested** (slice 20) — in game at food level 10 with 2,560 FE charged and 3 canned food carried, one feed window takes the level to 12 (parsed `ctl state` food), the feeder reads 0 FE (exactly 256 EU spent), canned food 3 → 2 and one tin can back in the inventory. Unit-tested (`robot_feeder_numbers_match_the_jar` — capacity 655,360 FE, cost 2,560 FE, trigger 18) |
| **robot auto feeder: controls** (no food, full, flat) | **tested** (slice 20) — in game: hunger 10 with no canned food holds 10 and 2,560 FE over 45 ticks; food level 20 with food and charge spends and eats nothing; hunger 10 flat (0 FE) eats nothing |
| **feeder nested extraction + Curios shoulders slot** (backpack/bundle contents, mod-slot contents) | **not ported** — expressible in principle (`ITEM_ITEMS` answers for `item_container`/`bundle_contents` stacks) but no container item exists in this package to prove it against, and no Curios slot type is registered here; the main-inventory extraction upstream also performs is ported (deviation 43) |
| **steam chainsaw GUI fuel/water click; fuel crafting remainder** | **blocked(no inventory-click transfer hook)** for the click insert (`container_click` is cancel-only, `item_stacked_on_other` contract=cancel — harness `steamfuel` instead); the crafting remainder on a consumed fuel (a lava bucket's bucket, reinserted upstream) is **not ported** though `item_crafting_remainder` exists at the pin (deviation 43) |
| **the tesla tower's shape** (five winding tiers of the 212-block, 17-layer template) | **tested** (slice 16, `0.1.15` at `11cd443`) — the pure rule decodes every registered tier (212 members: 23 S, 16 P, 129 T, 44 winding) and matches a built shape block-for-block; in game the copper shape forms (parsed `formed yes`, shape 0) and missing one silver block reads `formed no`. Unit-tested (`the_tower_shape_is_the_jars_212_blocks_over_17_layers`). The shape's energy-hatch blocks are **not ported** (deviation 39) |
| **the tower/receiver cycle** (drain 640 FE, then 15,360 FE over the range cube at the same voltage) | **tested** (slice 16) — in game one cycle spends a 16,000 FE fill to 0 with the LV receiver reading back exactly 15,360 FE through `info` and drained through the capability. Unit-tested (`a_linked_in_range_receiver_gains_the_exact_fe`, `tesla_distribution_shares_fairly_after_the_smallest_room`) |
| **the coil cycle** (drain 20 FE, transfer 2,560 FE/t, range 32) | **tested** (slice 16) — in game a 2,580 FE fill spends to 0 with its receiver reading back its 1,280 FE fair share beside the LV hatch. Unit-tested with the tower cycle |
| **the tesla controls** (unpowered, mis-shaped, wrong voltage, out of range) | **tested** (slice 16) — in game: an unpowered tower fed nothing over 20 ticks; a tower missing one silver block held its 16,000 FE whole; the MV hatch beside the LV tower read `link mismatching_voltage` and took 0 FE across the powered cycle; the LV receiver 37 blocks past the range read `link no_link` and took 0 FE. Unit-tested (`out_of_range_wrong_tier_and_unpowered_receivers_gain_nothing`, `tesla_check_reads_voltage_first_then_range`) |
| **the coil, tower, receiver (LV) and hatch (LV/MV/HV/EV) blocks, five windings, polished silver casing** | **tested** (slice 16) — placed, read back (`info` buffers/limits/links) and broken into their own items (26.3 loot); an unmodded game answers `Unknown block type` for all thirteen. Hatch buffers read 192,000 / 768,000 / 6,144,000 / 49,152,000 FE (unit-tested `the_tesla_blocks_declare_their_buffers`) |
| **tesla linking (calibrator selection)** | **tested** (slice 21, `0.1.20` at `11cd443`) — the slice-16 gate read only the read-only use-event field; the inventory slot behind the hand is writable from the use hooks (slices 19-20), so sneak-use selects the tower's key onto the held calibrator, plain use saves it on the receiver, and the parsed `info` link flips `no_link` to `success` with slice 16's exact FE cycle (tower 16,000 to 0, receiver 0 to 15,360) while the unlinked powered control stays inert. Unit-tested (`tesla_network_keys_name_their_transmitter`, `an_unlinked_receiver_gains_nothing`). The offhand placement link is **tested** (slice 30, `0.1.29` at `11cd443`): a receiver hand-placed with the selected calibrator in the offhand reads `link success` on its first readout and takes its exact FE share of a powered cycle, while the empty-offhand control stays `no_link` at 0 FE under power (gate `offhandlink-0.1.29/gate.log`; unit-tested `an_offhand_selection_links_a_placed_receiver_only`). The hatch replace-swap is **tested** (slice 31, `0.1.30` at `11cd443`): gate `hatchswap-0.1.30/gate.log` (every part expressible over the declared tiers); a linked LV hatch swapped by hand to MV with the electrum-selected calibrator in the offhand reads `link success` on the MV tier at its exact carried 12,345 FE (the offhand key overwrote the carried copper key), while an unlinked LV hatch swapped with a selection-free offhand reads `no_link` at its exact carried 6,789 FE inert under one powered electrum cycle (2,560 drain + 61,440 FE to the swapped hatch, parsed); swapping into the superconductor hatch is **blocked(ModEnergyBuffer capacity i32 overflow)**. Unit-tested (`a_hatch_swap_carries_buffer_and_link_and_takes_the_offhand_key`) |
| **handheld + player receivers** | **tested** (slice 22, `0.1.21` at `11cd443`) — plain use on the copper tower selects its key onto the handheld stack (tower readout then feeds the carrier, `receivers 1` parsed); one tower cycle parsed exact (tower 16,000 → 0 paying the 640 drain, the carrier's flat drill 0 → 15,360 FE through its `ITEM_ENERGY` capability, the still-unlinked block receiver 0); a cleared selection and an out-of-range carrier (37 blocks past the source) stayed flat under power (drill 0 FE, tower below its fill by drain alone) with no voltage check (an MV tower feeds a carrier — unit-tested). Unit-tested (`the_handheld_receiver_is_the_jars_item`, `a_carriers_inventory_charges_sequentially_not_fairly`, `a_linked_carrier_takes_its_fair_share_of_one_tower_cycle`, `an_unlinked_or_out_of_range_carrier_gains_nothing`, `a_carrier_has_no_voltage_check`). The modslot-contents part is **blocked(no mod-slot contents surface in this package)** (deviation 39) |
| **interdimensional upgrade** | **tested** (slice 29, `0.1.28` at `11cd443`) — gated first (`teslaupgrade-0.1.28/gate.log`): the slice-16/21 `blocked(no tower upgrade-slot surface)` verdict is overturned (the controller-container surface carries the slot); the item is registered (stick template, max_stack_size 1, rarity epic, jar model/texture byte-identical 891 B), right-click on a formed copper tower consumes one copy from the hand into the empty slot (parsed inventory 1 -> 0, readout `upgrade extended_industrialization:tesla_interdimensional_upgrade x1`), and the linked far receiver past the copper range reads `too_far` inert through a powered cycle without it (near receiver takes the whole 15,360 FE) then `success` with it, taking its exact 7,680 FE fair share of one upgraded cycle beside the near receiver (tower 16,000 -> 0 paying the 640 drain). `SELFTEST=teslaupgrade` inverts (`EXIT:1`). Unit-tested (`an_interdimensional_tower_skips_range_but_voltage_still_gates`, `an_upgraded_tower_transmits_to_an_out_of_range_receiver`, `the_upgrade_slot_takes_the_upgrade_only_into_an_empty_slot`, `the_tesla_blocks_declare_their_buffers`). The slot's item-id admission filter is `blocked(no item-id resolution in can_place_item)` (any stack may enter; only the upgrade counts) and cross-dimension reception is **blocked(LevelRef::capability)** and **blocked(BlockEntityRef::merge_data)** (gate `crossdim-0.1.29/gate.log`: the parked-level scan/read is expressible, both FE writes are in-place-only; deviation 39) |
| **the superconductor receiver hatch** | **blocked(ModEnergyBuffer capacity i32 overflow)** — its `30 * 20 * 128,000,000` EU buffer is 7.68e11 FE, past the declared i32 capacity (deviation 39); the superconductor tower tier likewise saturates its FE rates at i32 in the runtime constructor, unit-recorded in `the_tesla_numbers_are_the_jars` |
| **the lethal tesla coil** (damage box, eu/8 a hit every 20 ticks) | **tested** (slice 21) — the `tesla` damage type registers from this package's content datapack file (probed: `/damage` applied 1.0, cow 10.0 to 9.0, matching the generic control) and the LV coil hurts its in-box cow 10.0 to 8.0 to 6.0 at exactly 40 FE a hit, unpowered and out-of-box controls untouched, the block dropping itself; the player keeps 20.0 with the toggle off and drops to 18.0 with it on. Unit-tested (`the_lethal_coil_pays_40_fe_and_hurts_every_20_paid_ticks`, `the_lethal_coil_freezes_its_counter_while_unpowered`). The placer exclusion is **tested** (slice 33, `0.1.32`): a hand placement records the placer (readout `placer recorded`), and with the toggle on the placer keeps parsed 20.0 health over three paid hits (120 FE) while the in-box cow falls 10.0 -> 8.0 -> 6.0 -> 4.0 at exactly 40 FE a hit; the setblock differential (readout `placer none`) hurts the same player 20.0 -> 18.0 as a non-placer, with out-of-box and unpowered controls inert. Unit-tested (`the_lethal_coil_excludes_its_placer_only_with_the_toggle_on`, `the_lethal_placer_uuid_string_round_trips`). The fake-player source is **tested** (slice 36, `0.1.35` at `7ec3f5b`): with a placer recorded, the hurt's direct and causing entity is the fake player `Tesla` built from that UUID (readout `fake Tesla <placer uuid>`, parsed exact against the coil block entity's saved `placer` string), the in-box cow dies at exactly 40 FE a hit and the placer keeps parsed 20.0; with no placer recorded the readout is `fake none` and the setblock differential hurts the player 20.0 -> 18.0. Unit-tested (`lethal_fake_player`). The kill advancement is **tested** (slice 37, `0.1.36` at `7ec3f5b`): when the hurt kills and a placer is recorded and online, the criterion `extended_industrialization:killed_by_lethal_tesla_coil` fires on the real placer and its entity predicate is evaluated against the killed entity (readout `killcrit passed|mismatch|none` persisted on the coil) — a wither kill passes and grants the shipped kill-wither advancement (completed in game), a cow kill fires but mismatches, a placerless kill credits nobody. Unit-tested (`a_lethal_kill_only_matches_the_criterions_entity_type`, `the_kill_criterion_readout_names_each_test_outcome`). The enchantment-module surcharge is **tested** (slice 38, `0.1.37` at `7ec3f5b`): the looting module (the tag's one member) fits the coil's new one-slot container by hand use (readout `module extended_industrialization:looting_module`, mirrored onto the BE for the tick), and at the coil's fixed LV tier the datamap fallback surcharges each hit by 32 EU = 320 FE — **360 FE a hit** parsed exact (1800 -> 1440 on hit 1, readout `at 360 FE`), the kill still crediting fake `Tesla <placer uuid>` with killcrit mismatch and the placer kept at 20.0; a module-less hand coil is the plain 40 FE control. Unit-tested (`a_fitted_looting_module_surcharges_the_lethal_tick`, `a_surcharged_coil_only_hurts_when_it_can_pay_the_whole_cost`). Applying the module's enchantments to the fake's held diamond sword (upstream `EIDamageTypes:48-54`, a loot-effect surface) is **deferred** — the fake keeps the empty hand of upstream's no-module case (deviation 39) |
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

17. **The extractor has no redstone control and no fluid auto-extract** (upstream's
    `RedstoneControlComponent`, default ignore, and `autoExtractFluids` in the facing direction):
    it runs whenever a hive is in front and powered, and a pipe drains its tank through the fluid
    capability instead.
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
26. **The waste collectors have no redstone control, no fluid auto-extract and no `active`
    model state** (deviation 17's shape for the harvesting framework): upstream's electric
    twin wraps its consumer in a `RedstoneControlComponent` (default ignore) and both twins
    auto-extract fluids in the facing direction; the port runs whenever an animal stands over
    a powered collector, and a pipe drains the manure tank through the fluid capability
    instead. The model is a plain tier casing cube with the jar's top overlay; upstream's
    `active` top variant is carried as a texture but not shown. No crafting recipes (see
    Content); the creative tab is the entry point.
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
    steam fluid (deviation 13). The shape index is fixed at the smallest (0) on both tiers:
    upstream cycles shapes, tilling and planting modes in its GUI `ShapeSelection`, which is
    not ported (deviation 4's shape); the runtime generates every registered size.
28. **The farmers' tilling, hydrating and fertilizing tasks are not ported** (slice 11):
    tilling is off by default upstream (`tilling` starts false) and only its GUI toggle turns
    it on, so nothing observable is lost by its absence until that toggle exists; hydrating
    (farmland moisture, paid 50 mB a hydrate from the fluid inputs) and fertilizing
    (electric-only, fluid fertilizer) need the same GUI/task surface. The farmer ticks its
    harvesting and planting tasks on upstream's process intervals and task order, and spends
    its EU on every paid tick whether or not a task fires, as upstream does. A crop whose
    drops do not fit is left standing, but its loot roll is not cached as upstream caches it
    (`HarvestingFarmerTask.cachedDrops`): the next interval re-rolls, which is observable
    only in the world's random sequence.
29. **Tree and growing-plant harvesting are not ported** (slice 11): upstream's
    `TreeHarvestable` (whole trees) and `GrowingPlantHarvestable` (kelp and vine columns in
    water) are outside this slice's tall/bush crop families; a sapling tile is planted but a
    grown tree is left standing. The farmer's model has no `active` front/top variant
    (the jar's active overlay textures are carried but not shown), and the electric farmer's
    redstone control, enchantment module and upgrades are not ported (deviations 17/26's
    shape), so its EU cost is the flat 64 with no module surcharge.
30. **Planting covers block items only** (slice 11): upstream's `StandardFarmerPlantable`
    also requires a `BlockItem`, but its tag admits seeds and crops carried as items
    (carrots, potatoes, wheat excluded by the tag's own remove list) whose placement is
    special-plantable territory (`SpecialFarmerPlantable`); this port plants the block items
    of the tag (cactus, sugar cane, bamboo, fungi, saplings) and always in upstream's
    first-suitable-tile order — the electric farmer's default `ALTERNATING_LINES` mode
    coincides with that order for a single plantable type but not for several.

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
    held sword stays deferred (the fake keeps upstream's no-module empty
    hand), and its paid-tick counter is saved on the block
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

40. **The chest has no per-face modes, no capability extract gate and no slot
    lock; its GUI, menu and wrench are command surfaces** (slice 17): upstream's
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
    lock-by-item is `blocked(no item-id resolution in can_place_item)` — the hook
    receives no host and `ItemKey` is an opaque slot, so an incoming stack can
    never be compared with a locked item id. What ships: the static 54-slot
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
    has no port surface here), the redstone gate on the extractable side
    is not ported (every slice's precedent), and the right-click item
    drain/charge exchange is not ported (no held-stack energy exchange
    precedent in this port). Superconductor pairings are
    `blocked(ModEnergyBuffer capacity i32 overflow)` — `200 * 128,000,000`
    EU overflows the declared i32 FE capacity, the SV hatch's gate — and
    the command refuses the tier with that message. The transformer's own
    craft/assembler recipes are not carried (MI components); the creative
    tab is the entry point.

42. **Electric items keep their FE on the stack; flight rides abilities, the
    sweep has no travelling entity, and MI's quantum attributes are not
    this package's to grant** (slice 19): upstream's tools and suit pieces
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
    `NanoSaberSweepEntity`, for which no entity type can be registered
    here (`blocked(no custom sweep entity type registration in package)`)
    — the ported sweep is instantaneous: living targets in the facing cone
    within 4.5 blocks take the hit at once (the 8192 EU cost and cooldown
    are upstream's); the 3x3 and ability toggles are inventory
    secondary-clicks and the speed setting a client key packet upstream
    (`blocked(no inventory-click hook)`,
    `blocked(no client-to-server key action)`) — the `toolset` harness
    command is their surface, as `chestslot` was the chest GUI's; MI's
    `QUANTUM_ARMOR` and `INFINITE_DAMAGE` attributes belong to MI's
    namespace (`blocked(MIRegistries attributes are MI's)`), so quantum
    pieces ship the jar's empty defence map and the quantum saber its
    type damage of 14, and quantum invulnerability/infinite damage are
    not ported. Suit durability rides the diamond templates (upstream's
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
    origin handler) are not ported: `ITEM_ITEMS` answers for
    `item_container`/`bundle_contents` stacks in principle, but no container
    item exists in this package to prove a nested leg against, and no Curios
    shoulders slot type is registered here — the feeder ticks from the main
    inventory exactly as upstream's `inventoryTick` also does. A consumed
    fuel's crafting remainder (a lava bucket's empty bucket, which upstream
    reinserts into the tool) is not ported though `item_crafting_remainder`
    exists at the pin; remainder fuels lose the remainder. The chainsaw's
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
46. **The processing array's generated canning/composter families are deferred;
    the brewery family is carried** (slices 32, 35): the array's candidate search
    reads the jar rows (canning) and the manager row (composter) from shipped
    data, so a generated canned/compost row does not run in the array
    (`blocked(no batch candidate resolution)` for those generated halves; the
    single-machine families carry them). The brewery family batch-resolves its
    runtime candidate through the placed machine's recipe type (slice 32's
    `minecraft:brewing` route): `ArrayRecipeRef` carries the candidate by name
    through the multiplied stages (item/fluid multipliers, FE at
    `processingArrayEU` 1.0), capped by the placed count exactly as upstream's
    `getMaxMultiplier()`. Candidate runs anywhere persist their `generated:...`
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

## Next slice

The remaining jar families, jar-first from tag `1.16.5-1.21.1` at `f028c60c`:
the bending machine and alloy smelter families are gated closed (deviation 34
re-derived: zero of the jar's 37 rows run over materials this package
registers, each `blocked(<item>)` — revisit only if the parent MI port
registers its plates/rods/ingots in a namespace this game loads alongside),
and the canning machine's generated families are carried for the registered
rows (slice 23, deviation 44), the steel (steam) canning tier is carried
(slice 24), the honey bucket pair is carried (slice 25, deviation 44's
honey row closed), and the distilled water bucket pair is carried (slice 26,
`0.1.25`, deviation 44's distilled-water row closed), and the manure,
composted-manure and four acid/fertilizer bucket pairs are carried (slice 27,
`0.1.26`, deviation 44's remaining non-gas rows closed; gate
`manureacids-0.1.26/gate.log`), so every EI bucket pair this pin can express
is carried; `blazing_essence` and `steam` stay excluded
`blocked(WorldFluid.gas)` until the pin gains a gas form (slice 26's explicit
decision, re-grepped in slice 27's gate: `WorldFluid` still has no gas field).
The crystallized-honey canned row is carried (slice 28, `0.1.27`, deviation
44's crystallized row closed; gate `crystallizedhoney-0.1.27/gate.log`), so
every EI generated-canning row over this package's own registrations now
runs. The interdimensional upgrade is carried (slice 29, `0.1.28`, deviation
39's slot gate overturned at `11cd443`; gate `teslaupgrade-0.1.28/gate.log`).
The offhand placement link is carried (slice 30, `0.1.29`, deviation 39's
deferred part closed at `11cd443`; gate `offhandlink-0.1.29/gate.log`).
Cross-dimension tesla reception is gated closed (gate
`crossdim-0.1.29/gate.log`): the parked-level scan/read is expressible
(`Levels::list_levels`, `LevelRef::block_entities` on parked levels), but
the FE credit is `blocked(LevelRef::capability)` /
`blocked(BlockEntityRef::merge_data)` — both writes are in-place-only at
`11cd443`. Revisit only when the pin gains a parked-level write (a
capability or BE write that reaches a level not in place); then the
assertion is the gated one: a receiver linked to the tower and placed in
another dimension reads `link success` and takes its exact FE share of a
powered cycle (parsed FE before/after at both ends), while the same
receiver unlinked stays inert. The hatch replace-swap offhand read is
carried (slice 31, `0.1.30`, deviation 39's remaining expressible part
closed; gate `hatchswap-0.1.30/gate.log`). The mojangtables gate is carried (slice 32, `0.1.31`, gate
`mojangtables-0.1.31/gate.log`): the five embedded vanilla tables are gone from
the shipped source, four families resolve their rows from the player's game data
at run time, and the beacon family stands `blocked(no potion-effects read in
Host)` (deviation 45) — revisit its applying leg the moment the pin gains a
potion-effects read (the assertion is slice 14's: the applying fill spends to 0
with `minecraft:speed` read back in range). The lethal coil's placer
exclusion is carried (slice 33, `0.1.32`, deviation 39's placer part closed at
`11cd443`; gate `lethalplacer-0.1.32/gate.log`): a hand placement records the
placer UUID and the toggle-on hurt spares exactly that player, proved with the
cow falling 10.0 -> 8.0 -> 6.0 -> 4.0 at exactly 40 FE a hit while the placer
keeps parsed 20.0. The smalllists runtime reads are carried (slice 34, `0.1.33`, gate
`smalllists-0.1.33/gate.log`): the farmer disc, the tool strip and the tool flatten all
resolve from the player's game data at run time and the shipped source greps clean for the
three list names. The array's generated brewery batch is carried (slice 35,
`0.1.34`, gate `arraybatch-0.1.34/gate.log`; deviation 46 as amended — a placed
brewery in the array brews 4 awkward potions for exactly 4,000 FE, parsed).
Behind that, the gated parts of shipped families when their gates open: the
lethal coil's fake-player source is carried (slice 36, `0.1.35`, gate
`fakeplayer-0.1.35/gate.log` — a kill in the box credits the fake player
`Tesla` named for the recorded placer UUID, parsed exact against the saved
`placer` string, while the placer keeps 20.0), then the chest's per-face modes, capability extract gate and
lock-by-item (deviation 40), the transformer's casing slots, redstone gate,
item exchange and dynamic capacity/face routing (deviation 41), the nano
suite's sweep entity, inventory-click/key toggles, creative-flight attribute
and MI quantum attributes (deviation 42), and slice 20's nested feeder
extraction, Curios shoulders slot and fuel crafting remainder (deviation
43), plus the lethal coil's fake-held enchanted sword (the module
surcharge itself is carried, slice 38; applying looting/fortune to the
fake Tesla's diamond sword is the remaining sub-part, deviation 39).

## Changelog

- **0.1.37 (slice 38, pin `7ec3f5b`)**: the lethal tesla coil enchantment module and EU surcharge (deviation 39's surcharge remainder). Gate first (`enchantmodule-0.1.37/gate.log`): upstream pays tier energy cost plus the fitted module's additional EU cost and hands the fake an enchanted diamond sword; this package registered neither the looting module item nor any slot. The looting module now registers (upstream model and texture carried verbatim), the coil declares a one-slot module container, hand use fits a tagged module into the empty slot, and at the coil's fixed LV tier the datamap fallback surcharges each hit by 320 FE - 360 FE a hit in total, readout module and at 360 FE. A criterion fire refused at the kill tick pends on the coil and retries bounded. Proved in game: fitted hits spend exactly 360 FE with the kill still credited to fake Tesla named for the placer and killcrit mismatch after the cow, placer kept at 20.0; the module-less control pays the plain 40 FE a hit; SELFTEST=enchantmodule inverts (EXIT:1, naming the observed 360 FE spend). Applying the enchantments to the fake's held sword stays deferred (the fake keeps the empty hand of upstream's no-module case). 491,481 B, sha256 d03eb6d1927dbf3dcd51df6e290070c0a7df78492e76c971f48f2db43112c8f5. 247 unit tests.
- **0.1.36 (slice 37, pin `7ec3f5b`)**: the lethal tesla coil kill advancement (deviation 39's last lethal remainder besides the enchantment-module surcharge). Gate first (`killadvancement-0.1.36/gate.log`, adopted at the 2026-12-14 pause and resumed from its STOPPED.md): upstream fires the kill criterion on the real placer when the hurt kills; at this pin the criterion trigger fires on a live player through the pin surface and the criterion entity conditions reach the mod test, so it is expressible. When the coil hurt kills and a placer is recorded and online, the criterion fires on that placer, the entity predicate is evaluated against the killed entity, and the verdict persists on the coil as readout killcrit passed, mismatch or none; the kill-wither advancement ships parentless with a stone background. Proved in game: a cow kill fires and mismatches (wither predicate refuses), a wither kill passes and the game completes the advancement, a placerless setblock kill credits nobody, all at exactly 40 FE a hit with the placer kept at 20.0; SELFTEST=killadvancement inverts (EXIT:1, naming the observed killcrit passed). The enchantment-module surcharge stays blocked (no enchantment-module state on the lethal coil in this package). 486,646 B, sha256 4027bfc3d74e3a32eea5dd39a4714f8d6d6b5c46fa57ead5eda896595a133471. 244 unit tests.
- **0.1.35 (slice 36, pin `7ec3f5b`)**: the lethal tesla coil fake-player damage source (deviation 39 remainder left by slice 33). Gate first (`fakeplayer-0.1.35/gate.log`): upstream builds the fake player named Tesla from the placer UUID and both the direct and causing entity of the tesla source are that fake player; at this pin the fake-player construction, the hurt with direct and causing entities and the readout parse are all expressible. With a placer recorded the hurt now hands that fake player as direct and causing entity (readout `fake Tesla <placer uuid>`); with no placer recorded the hurt still carries no source entity, so the setblock differential still hurts the player 20.0 -> 18.0. Proved in game on the adopted predecessor run (`e2e-0.1.35-default.log` PASS): the kill credits Tesla named for the recorded placer UUID parsed exact against the saved placer string, the cow dies at exactly 40 FE a hit and the placer keeps 20.0, with out-of-box and unpowered controls inert; `SELFTEST=fakeplayer` inverts on the final bytes (EXIT:1, naming the observed credit). The enchantment-module surcharge stays blocked (no enchantment-module state on the lethal coil in this package) and the kill advancement trigger stays deferred. Finished by adoption of the predecessor slice that died after the default PASS: logs re-verified, package sha256 unchanged at 483,618 B, sha256 60df0697bf4efe6015eaabbafd22a9ea9f8365d20dded1a868b71b3618824b87. 242 unit tests.
- **0.1.34 (slice 35, pin `7ec3f5b`)**: re-cut at Horizon `7ec3f5b` first
  (manifest flipped by `repin-port.sh --apply`; runtime 240 green at the new
  pin, no signature-break adaptations; recut package 480,922 B sha256
  `2ee3e7a5…55c1bd`, check/fits at the full pin, recut e2e PASS on recut
  bytes), then the processing array's generated brewery batch (deviation 46,
  brewery half). Gate first (`arraybatch-0.1.34/gate.log`): upstream batch
  semantics and pin surfaces cited per part, every part expressible.
  `ArrayRecipeRef` carries the runtime-resolved brewery candidate by name
  through the multiplied stages; the placed count caps the batch
  (`getMaxMultiplier`), the run persists under `genRecipe` and re-derives by
  id each tick. Proved in game: the empty-slot control with brewery inputs
  and 4,000 FE present is parsed inert, and one placed electric brewery
  brews 4 awkward potions in slot 2 for exactly 4,000 FE (parsed 4000 → 0,
  batch 1) with every input consumed; `SELFTEST=arraybatch` inverts
  (`EXIT:1`). The generated canning/composter halves stay deferred
  (deviation 46 as amended). 241 unit tests.
- **0.1.33 (slice 34, pin `11cd443`)**: the smalllists runtime reads (PR #1930
  item 4 remainder). The three embedded vanilla-derived lists leave the shipped
  code: the farmer disc reads the shipped `farmer_dirt` tag through
  `block_in_tag` at run time, the strip result resolves from the
  logs/bamboo_blocks tags plus the stripped twin's registry existence, and the
  flatten result from `turns_into_dirt_path` plus `dirt_path`'s existence
  (plain dirt excluded). Gate `smalllists-0.1.33/gate.log`; unit-tested
  (`strip_and_flatten_follow_the_runtime_tag_and_registry_answers`,
  `farmer_planting_follows_the_glues_dirt_answer`); in game the disc tile swap
  parses formed yes/no/yes, the strip legs parse the same blocks at the same
  costs, and the drill flatten parses dirt_path at exactly 20,480 FE with dirt
  inert. The 0.1.31 and 0.1.32 registry records on PR #1930 still name the
  unfixed lists; the orchestrator drops them after this bump.

- **0.1.32 (slice 33, pin `11cd443`)**: the lethal coil placer exclusion
  (deviation 39's placer part). Gate first (`lethalplacer-0.1.32/gate.log`):
  upstream MI records the placer's UUID as the saved `placer` string and the
  lethal component hurts players only with its toggle on and never that
  placer. At this pin the slice-30 placed-by notice writes that UUID onto the
  fresh coil block entity, the tick reads it back, and the hurt loop spares
  exactly that UUID under the toggle (pure `lethal_can_hurt`); the readout
  gains `placer recorded|none`. Proved in game: the hand-placed placer keeps
  parsed 20.0 health over three paid hits while the in-box cow falls
  10.0 -> 8.0 -> 6.0 -> 4.0 at exactly 40 FE a hit (120 FE), out-of-box and
  unpowered controls inert, and the setblock-placed differential hurts the
  same player 20.0 -> 18.0; `SELFTEST=lethal` inverts (`EXIT:1`). The
  fake-player source, enchantment surcharge and kill advancement stay
  deviation 39 (gate verdicts in the slice 33 section). Finished at `11cd443`
  as briefed: the campaign pin moved to `7ec3f5b` mid-slice and in-flight
  `11cd443` slices finish as briefed; the `SELFTEST=lethal` leg re-ran on the
  already-built `11cd443` launcher game after the launcher refused the old
  pin's env (see the slice 33 ladder).
- **0.1.31 (slice 32, pin `11cd443`)**: the mojangtables gate (PR #1930 item 4).
  Gate first (`mojangtables-0.1.31/gate.log`): the five embedded vanilla 26.3
  tables (canning 86 rows, compost 122, brewery 279, furnace 67, beacon potions
  46) leave the shipped `src/runtime.rs`; four families resolve from the player's
  game data at run time (canned food and buckets from food components and fluid
  bucket reads, compost from resolved composting chances, brewery from the
  `minecraft:brewing` recipes in force, furnace from the typed smelting recipes
  in force — tag rows included), and the beacon family is gated
  `blocked(no potion-effects read in Host)`: a potion in its slot is refused
  whole (not consumed, nothing spent or applied, readout records the refusal)
  while a previously loaded run still counts down. The five generator scripts
  are deleted with the tables; the macerator table stays as disclosed MI data
  (deviation 47) and the array's generated families are deferred (deviation 46).
  Proved in game: each migrated family's sampled run parses identical to its
  table-driven values with wrong-input controls inert, the beacon refuses
  exactly as recorded, and `SELFTEST=beacon` inverts (`EXIT:1`); the hatch-swap,
  offhand-link, tesla-upgrade, crystallized, manure, distilled, honey,
  steel-canning and canned legs stay green in the same run. Entry surgery for
  the orchestrator: drop the pre-fix versions (0.1.24–0.1.30) on PR #1930 and
  keep this fixed version above the published 0.1.2.

- **0.1.30 (slice 31, pin `11cd443`)**: the tesla hatch replace-swap.
  Gate first (`hatchswap-0.1.30/gate.log`): the jar's tryReplaceHatch
  (TeslaReceiverHatchBlockEntity.java:248-307 — a held hatch item of a
  different tier swaps the block in place; the new block entity loads the
  old saved data with the buffer clamped to the new capacity and the
  saved key carried, the old item drops at the clicked-face neighbour in
  survival, and a main-hand click whose offhand carries a selection
  overwrites the key) and the pin's per-part surfaces (BlockPart
  use_item_on on the hatch, block_state_id + set_block replacement, the
  merge_data carry write, the slice-21 offhand hand-slot read) — every
  part expressible over the declared tiers. One new block Part
  use_item_on_block hook rides the LV/MV/HV/EV hatch clicks; the pure rule
  tesla_hatch_swap carries the clamp and overwrite maths. Proved in game:
  a copper-linked LV hatch charged to 12345 FE swapped by hand to MV with
  the electrum-selected calibrator in the offhand reads link success to
  the electrum tower at exactly 12345/768000 FE on the MV tier; an
  unlinked LV hatch swapped with a selection-free offhand reads no_link
  at its exact carried 6789 FE and stays inert through one powered
  electrum cycle (tower 64000 to 0 paying the 2560 drain, the swapped
  hatch taking its exact 61440 FE share); SELFTEST=hatchswap inverts
  (EXIT:1). Deviation 39 updated (the replace-swap carries; swapping
  into the superconductor hatch stays blocked on the i32 capacity
  overflow); deviations 40-43 unchanged. Cross-dimension reception was
  not retried: its parked-write blocks stand.
- **0.1.29 (slice 30, pin `11cd443`)**: the tesla offhand placement link.
  Gate first (`offhandlink-0.1.29/gate.log`): the jar's global
  EntityPlaceEvent handler (TeslaCalibratorItem.java:36-57 — player
  placement, offhand selection component present, placed block entity a
  tesla receiver, key written at once; the receiver machine and the
  hatch BEs both implement it) and the pin's per-part surfaces
  (`ItemPart::on_block_placed_by` keyed by the placed stack's item, the
  offhand slot read through slice 21's route, the merge_data link write)
  — every part expressible. One placed-by Part now rides the receiver
  item and each declared hatch item: a hand placement with a selected
  calibrator (or handheld receiver) in the offhand writes that key onto
  the fresh block entity, so the first readout already reads linked.
  Proved in game: the empty-offhand control placement reads no_link on
  its first readout and stays no_link at 0 FE under tower power; the
  offhand-calibrator placement reads link success on its first readout,
  counts in the tower fed set (receivers 3 parsed) and takes its exact
  5120 FE third of one powered cycle; SELFTEST=teslaoffhand inverts
  (EXIT:1). Deviation 39 updated (the placement link carries; the hatch
  replace-swap offhand read, the slot admission filter and
  cross-dimension reception stay deferred); deviations 40-43 unchanged.
- **0.1.28 (slice 29, pin `11cd443`)**: the tesla interdimensional upgrade.
  Gate first (`teslaupgrade-0.1.28/gate.log`): the jar's upgrade item
  (EIItems.java:95, stacksTo 1, EPIC), the tower's one-stack upgrade slot
  and its right-click consumption (TeslaTowerUpgradeComponent), and the
  receiver checks (voltage first, then the interdimensional shortcut past
  dimension and range) — and the pin surfaces per part (content item,
  controller container, block-part use_item_on with set_item_slot,
  block-entity enumeration). The slice-16/21 verdict
  blocked(no tower upgrade-slot surface) is overturned: the tower
  controller declares the upgrade slot, the held upgrade is consumed into
  it by right-click, and while it holds the upgrade the network skips the
  range test (scan by block-entity enumeration over loaded chunks within
  512 blocks). The item is registered on the stick template (max_stack_size
  1, rarity epic, jar generated model and byte-identical texture, lang,
  creative tab); its MI assembler recipe is not carried. Proved in game:
  the linked far receiver past the copper range reads too_far inert through
  a powered cycle without the upgrade (near receiver takes all 15,360 FE),
  the right-click consumes the upgrade from the hand (parsed 1 -> 0, slot
  readout x1, receivers 2), and one upgraded cycle splits exactly (tower
  16,000 -> 0 paying the 640 drain, far and near receivers 0 -> 7,680 FE
  each); SELFTEST=teslaupgrade inverts (EXIT:1). Deviation 39 updated (the
  slot admission filter stays blocked(no item-id resolution in
  can_place_item); cross-dimension reception deferred); deviations 40-43
  unchanged. The lethal coil's unpowered control is now asserted over two
  windows (counter frozen at 0 FE) after a measured race at ticks 38 with
  40 FE banked.
- **0.1.27 (slice 28, pin `11cd443`)**: the crystallized honey food item and
  its generated canned-food row. Gate first (`crystallizedhoney-0.1.27/gate.log`):
  the jar's `EIItems.java:102` (plain item, food nutrition 3, saturation
  modifier 0.3, fast, no remainder) and the pin's content-item template +
  components surface against the canned-food precedent — every part
  expressible. The item is registered on the apple template with
  `minecraft:food` (nutrition 3, saturation 1.8) and the fast consumable,
  the jar's generated model and byte-identical texture, lang and a creative
  tab entry; its generated row (2 tin cans + 1 crystallized honey ->
  2 canned food, 2 EU x 100, no remainder; 66 generated rows) joins the
  shared canning table. Deviation 44's crystallized row is closed; its MI
  blast-furnace/macerator production routes are deferred coverage.
  `blazing_essence` and `steam` stay `blocked(WorldFluid.gas)`. Proved in
  game: the glass-bottle wrong-container control inert parsed, then 2 tin
  cans + 1 crystallized honey fill to 2 canned food with both inputs
  consumed and exactly 2,000 FE spent; `SELFTEST=crystallizedhoney`
  inverts (`EXIT:1`).
- **0.1.26 (slice 27, pin `11cd443`)**: the EI manure and acid bucket pairs.
  Gate first per fluid (`manureacids-0.1.26/gate.log`): the jar's bucket items
  (`EIFluids.java:49-54`, holders register block + bucket item) and the pin's
  `declare_world_fluid` surface re-verified — all six non-gas remaining fluids
  expressible. Manure and composted manure switch to world fluids and
  phosphoric acid, potassium chloride, potassium hydroxide and npk fertilizer
  are declared as world fluids, bringing their liquid blocks and filled bucket
  items, and their six generated fill+empty pairs (1,000 mB, 2 EU x 100; 65
  generated rows) join the shared canning table. `blazing_essence` and `steam`
  stay excluded `blocked(WorldFluid.gas)` (no gas form in `WorldFluid`,
  re-grepped this slice); blazing essence is now the honey and distilled legs'
  wrong-fluid control fluid. Proved in game: the 999 mB manure
  insufficient-amount control inert parsed (bucket, 999 mB and 2,000 FE
  unchanged), 1 empty bucket + 1,000 mB of manure fills to the manure bucket
  (parsed 1,000 -> 0 mB, 2,000 FE spent exact) and empties back to the bucket
  and 1,000 mB in tank 1; `SELFTEST=manureacids` inverts (`EXIT:1`).
- **0.1.25 (slice 26, pin `11cd443`)**: the EI distilled water bucket pair. Gate
  first per fluid (`bucketfluids-0.1.25/gate.log`): the jar's nine bucket items
  (`EIFluids.java:44-56`, holders register block + bucket item) and the pin's
  `declare_world_fluid` surface (bucket item, liquid block and flowing form
  per fluid) — every non-gas remaining fluid expressible, none blocked except
  the decided gas caveat. Minimal subset: distilled water switches to a world
  fluid, bringing `extended_industrialization:distilled_water_bucket`, and its
  generated fill+empty pair (1,000 mB, 2 EU x 100; 53 generated rows) joins the
  shared canning table. `blazing_essence` and `steam` are excluded
  `blocked(WorldFluid.gas)` (no gas form in `WorldFluid`); manure,
  composted manure and the four acid/fertilizer pairs are deferred as
  expressible (deviation 44). Proved in game: the manure wrong-fluid control
  inert (parsed bucket, 1,000 mB and 2,000 FE unchanged), 1 empty bucket +
  1,000 mB of distilled water fills to the distilled water bucket (parsed
  1,000 -> 0 mB, 2,000 FE spent exact) and empties back to the bucket and
  1,000 mB in tank 1; the honey leg's wrong-fluid control moved to manure.
  `SELFTEST=bucketfluids` inverts (`EXIT:1`); the honey, steel-tier,
  canned-food and every earlier leg stay green.
- **0.1.24 (slice 25, pin `11cd443`)**: the EI honey bucket pair. Gate first
  (`buckets-0.1.24/gate.log`): the jar's nine bucket items
  (`EIFluids.java:44-56`, holders register block + bucket item) and the pin's
  `declare_world_fluid` surface (bucket item, liquid block and flowing form
  per fluid; theurgy's sal-ammoniac bucket proves it in game at this pin) —
  every deviation-44 fluid expressible, none blocked. Minimal subset: honey
  switches to a world fluid, bringing `extended_industrialization:honey_bucket`,
  and its generated fill+empty pair (1,000 mB, 2 EU x 100; 51 generated rows)
  joins the shared canning table. The other EI fluids' pairs and the steam
  pair are deferred as expressible (deviation 44; steam and blazing essence
  with the no-gas-form caveat). Proved in game: the distilled-water
  wrong-fluid control inert (parsed bucket, 1,000 mB and 2,000 FE unchanged),
  1 empty bucket + 1,000 mB of honey fills to the honey bucket (parsed
  1,000 -> 0 mB, 2,000 FE spent exact) and empties back to the bucket and
  1,000 mB in tank 1. `SELFTEST=bucket` inverts (`EXIT:1`); the steel-tier,
  canned-food and every earlier leg stay green.
- **0.1.23 (slice 24, pin `11cd443`)**: the steel (steam) canning machine.
  Gate first (`steamtier-0.1.23/gate.log`): the jar's steel tier
  (`EIMachines.java:254-266`, `.steel().electric()`, steel-casing model and loot)
  and every pin surface (fluids, container, block-entity tick) expressible —
  no blocked part. MI's steel tier on the composter/brewery shape: a locked
  4,000 mB steam slot ahead of the 16-bucket recipe tanks, no FE buffer, the
  shared recipe table at a fixed 4 EU/t paid in steam (`SteelCanning` in the
  runtime, `SteelCanningPart` in support; `info`/`fluid`/`fluiddrain` routed,
  `energy` refused). Proved in game: the steam-less control runs nothing
  (parsed steam unchanged, bottle and 350 mB of water untouched), and exactly
  200 mB of steam buys one water bottle (parsed 200 -> 0, both inputs
  consumed). `SELFTEST=steelcanning` inverts (`EXIT:1`); the canned-food and
  every earlier leg stay green. Also fixed in this slice: the tesla
  handheld/calibrator same-click clear race (guard widened by one tick).
- **0.1.22 (slice 23, pin `11cd443`)**: the canning machine's generated families.
  Gate first (`canning-0.1.22/census-verdicts.log`): 49 generated rows carry over
  items this package or vanilla 26.3 registers — 45 canned-food rows (44 vanilla
  foods plus the mulch; tin cans x ceil(nutrition/2) + 1 food -> that many canned
  food, the stew/soups' bowl and the honey bottle's glass bottle coming back,
  2 EU x 100) and the water/lava bucket fill+empty pairs (1000 mB, 2 EU x 100),
  regenerated by tools/gen_canning_recipes.py. Blocked: the EI fluids' bucket
  pairs and the steam pair (`blocked(extended_industrialization:<fluid>_bucket)`,
  no bucket item registered here), the crystallized-honey row
  (`blocked(extended_industrialization:crystallized_honey)`), other mods' foods
  and fluids, and the steel canning tier (deviation 44). Proved in game:
  2 tin cans + 1 apple -> 2 canned food for exactly 2,000 FE spent with both
  inputs consumed, a glass-bottle wrong-container control inert.
  `SELFTEST=canned` inverts the canned assertion (`EXIT:1`); every earlier leg
  stays green in the same run.
- **0.1.21 (slice 22, pin `11cd443`)**: the tesla handheld receiver and the
  player receivers. The handheld receiver (`tesla_handheld_receiver`)
  selects a transmitter's network key onto its stack by plain use (the
  slot-write route slice 21 proved, no sneak), sneak-use air clears it, and
  its carrier becomes a mobile receiver of that network in the transmitter
  tick: no voltage check, link then per-axis range, one unified fair share
  with the block receivers, and inside the carrier a sequential
  armor-main-offhand fill through each item's energy capability. Blocked:
  the modslot (Curios) contents part
  (`blocked(no mod-slot contents surface in this package)`); the offhand
  placement link and the interdimensional upgrade stand as deviation 39
  records; craft recipes not carried (MI components). Proved in game:
  selection flips the parsed tower readout to feed the carrier, one copper
  cycle parsed exact (tower 16,000 to 0 paying 640 drain, the carrier's
  flat drill 0 to 15,360 FE, the unlinked block receiver 0), a cleared
  selection and an out-of-range carrier flat under power.
  `SELFTEST=teslahandheld` inverts the carrier cycle (`EXIT:1`); every
  earlier leg stays green in the same run.
- **0.1.20 (slice 21, pin `11cd443`)**: the tesla calibrator and the lethal
  coil, and the linking rule slice 16 deferred. The calibrator
  (`tesla_calibrator`) selects a transmitter's network key onto its stack by
  sneak-use and saves it on a receiver by plain use (written through the
  inventory slot and the receiver's block entity — the routes slices 19-20
  and the chest proved, where slice 16 read only the read-only use-event
  field); a receiver now feeds only from its keyed transmitter (link, then
  voltage, then range) and a fresh receiver is inert until calibrated. The
  lethal coil (LV, 192,000 FE) hurts every living entity in its ±2 box for
  2.0 from the package's own `tesla` damage type (registered from the
  content datapack file, probed in game) every 20 paid ticks for 40 FE,
  players behind the default-off toggle. Blocked/deviation: the handheld
  and player receivers and the offhand placement link (expressible,
  deferred), the interdimensional upgrade
  (`blocked(no tower upgrade-slot surface)`), and the lethal coil's
  fake-player source, placer exclusion, enchantment-module surcharge and
  kill advancement (deviation 39); craft recipes not carried (MI
  components). Proved in game: unlinked receivers inert under power
  (`no_link`, 0 FE), the calibrator flipping the parsed `info` link to
  `success` with slice 16's exact FE cycles (tower 16,000 to 0 paying 640
  drain, receiver 0 to 15,360; coil fair shares), and the lethal cow falling
  10.0 to 8.0 to 6.0 at exactly 40 FE a hit with unpowered and out-of-box
  controls untouched and the player 20.0 kept (toggle off) to 18.0 (on).
  `SELFTEST=tesla` and `SELFTEST=lethal` invert their legs (`EXIT:1`);
  every earlier leg stays green in the same run.
- **0.1.19 (slice 20, pin `11cd443`)**: the steam chainsaw and robot auto
  feeder — the chainsaw holding an 18,000 mB water charge and fuel items on
  the stack (aimed-at-water fill, one fuel item lights it, 5 water and 5 burn
  ticks a tick while lit, log stripping, bucket auto-fill that drains its
  bucket — the jar leaves the source full), and the feeder (655,360 FE)
  feeding a hunger-≤18 carrier one canned food every 20 ticks for exactly
  256 EU with the tin can back, plus the canned food and tin can items.
  Behind the `steam`/`steamfill`/`steamfuel`/`feeder`/`feedercharge`/
  `setfood` harness commands. Blocked/deviation: the fuel GUI click
  (`blocked(no inventory-click transfer hook)`), nested-container feeder
  extraction, the Curios shoulders slot and the fuel crafting remainder
  (deviation 43); craft recipes not carried (MI components). Proved in game:
  dry controls inert, the water aim fills to a parsed 18,000 mB, two coal
  light on the first strip (exactly one consumed, none on the second while
  burning) with water and burn falling together, the bucket top-up empties
  its bucket, and the feeder takes hunger 10 to 12 for exactly 2,560 FE
  (one canned food eaten, tin can back) with its no-food, full and flat
  controls inert. `SELFTEST=steamfeeder` inverts the one-coal assertion
  (`EXIT:1`); every earlier leg stays green in the same run.
- **0.1.18 (slice 19, pin `11cd443`)**: the nano suit and electric tools — the
  electric mining drill, electric chainsaw, nano saber, quantum nano saber and
  ultimate laser drill (item energy buffers of 98,304,000 FE, the ultimate's
  786,432,000 FE, at 2048 EU a use: a mined block, a landed hit, a strip, with
  the 3x3 area at 6144 EU once and the saber sweep at 8192 EU; flat tools dig
  at speed 0 and drop nothing, charged-correct at setting x10) and the nine
  nano suit pieces (12,288,000 FE, the gravichestplate's 167,772,160 FE,
  quantum pieces at the jar's empty defence map; a flat piece grants no
  protection at all, a charged one 6 armor and its ability — night vision,
  speed, step, flight through abilities). Behind the `tool`/`toolcharge`/
  `toolset`/`suit`/`suitcharge` harness commands. Blocked/deviation: the
  travelling sweep entity, the inventory-click and key-packet toggles, the
  creative-flight attribute route, and MI's quantum attributes (deviation 42);
  craft/assembler recipes not carried (MI components). Proved in game: the
  drill charged through the capability mines diamond ore for exactly 20,480 FE
  spent with the diamond out and the flat drill drops nothing, the chainsaw
  strips for the same cost, one landed hit spends the same, and the worn
  charged helmet grants night vision while draining 40 FE a tick (flat: none).
  `SELFTEST=nanosuit` inverts the drill assertion (`EXIT:1`); every earlier
  leg stays green in the same run.
- **0.1.17 (slice 18, pin `11cd443`)**: the universal transformer — one buffer
  of `200 * max(from,to)` EU (64,000 FE LV/LV, 256,000 FE LV/MV; declared at
  the static EV/EV ceiling, deviation 41) whose tiers gate acceptance rather
  than scale the FE: EU in is EU out, step-up feeds only the output face and
  step-down/equal every other face, and the tick delivers only to TO-tier
  neighbours. Set through the `transformer` command (from/to tiers + output
  face saved), filled through the energy capability (`energypush`). Blocked:
  source-tier admission (`blocked(no energy insert admission hook)`),
  dynamic capacity/face routing in the static declaration, casing
  slots/drops, the redstone gate and item exchange (deviation 41), and
  superconductor pairings (`blocked(ModEnergyBuffer capacity i32 overflow)`);
  the brief's conversion-ratio pointer corrected by the artefact (conserved
  EU, tier gating). Proved in game: 25,600 FE filled through the capability
  drains exactly to the LV receiver west in LV/LV (MV hatch east and the
  north output-face receiver at 0), and exactly to the MV hatch on the west
  output face in LV->MV step-up (east MV hatch and north LV receiver at 0),
  with an SV pairing refused. `SELFTEST=transformer` inverts the equal-tier
  assertion (`EXIT:1`); the chest, tesla, chainer, beacon, processing-array,
  farmer, large-furnace, waste, composter, brewery, extractor, honey and
  distilled legs stay green in the same run.
- **0.1.16 (slice 17, pin `11cd443`)**: the large configurable chest — one 54-slot
  pool (`large_configurable_chest`) open both ways on every face, each slot's pipe
  insert/extract toggles and adjusted capacity saved per slot (the insert side
  enforced through `can_place_item`, the extract side by the auto-extract tick),
  and a tick that pushes the pipe-extractable stacks into the neighbour on its
  configured output face when auto-extract is on. Behind the `chestslot`/
  `chestout`/`itemput`/`itemtake` harness commands (no GUI, no menu). Blocked:
  per-face modes (`blocked(no per-face container admission hook)`), the
  capability extract gate (`blocked(no can-take/extract admission hook)`) and
  lock-by-item (`blocked(no item-id resolution in can_place_item)`) — deviation
  40; the brief's per-face routing pointer corrected by the artefact. Proved
  in game: 5 cobblestone pushed through the west face land in slot 0, nothing
  moves while auto-extract is off, a closed slot refuses the capability insert
  (slot 0 empty, stack in slot 1) and an all-closed chest stores nothing, then
  output east + extract on empties slot 0 into the east neighbour's slot 0 on
  the tick and the stack leaves again through the item capability.
  `SELFTEST=chest` inverts the moved assertion (`EXIT:1`); the tesla, chainer,
  beacon, processing-array, farmer, large-furnace, waste, composter, brewery,
  extractor, honey and distilled legs stay green in the same run.
- **0.1.15 (slice 16, pin `11cd443`)**: the tesla family — the tesla coil
  (LV, 192,000 FE buffer, 20 FE/t drain, 2,560 FE/t transfer, range 32), the
  tesla tower multiblock (212 blocks over 17 layers in five winding tiers —
  clean-stainless base, pipe centre, polished silver ball — matched fresh,
  transmitting from its top-load source at the winding tier's
  drain/transfer/range: copper 640 FE/t, 15,360 FE/t, 32), the tesla receiver
  and the LV/MV/HV/EV receiver hatches (each `600 * eu` EU in FE), five
  winding blocks and the polished silver casing. Linking is the
  range-and-voltage rule (the calibrator family is
  `blocked(no writable held-stack component in use hooks)`, the
  superconductor hatch `blocked(ModEnergyBuffer capacity i32 overflow)`, the
  lethal coil `blocked(no damage-type registration)` — deviation 39). Proved
  in game: the copper tower forms (parsed `formed yes`, shape 0), a
  mis-shaped tower holds its 16,000 FE fill and an unpowered one feeds
  nothing, one cycle spends the fill to 0 (640 drain + 15,360 sent) with the
  receiver reading back exactly 15,360 FE through `info` and drained through
  the capability while the wrong-voltage MV hatch and the far receiver stay
  inert, and the coil pays 20 FE and transmits 2,560 FE (1,280 FE fair share
  to its receiver). `SELFTEST=tesla` inverts the tower cycle (`EXIT:1`); the
  beacon, chainer, processing-array, farmer, large-furnace, waste, composter,
  brewery, extractor, honey and distilled legs stay green in the same run.
- **0.1.14 (slice 15, pin `11cd443`)**: the machine chainer and its relay — a
  straight-line link machine (up to 64 connections: relays pass as filler, this
  package's machines join, the first other block ends the chain, a parallel or cyclic
  neighbouring chainer fails everything) whose energy handler forwards FE into each
  linked electric machine's buffer capped at 3x the LV cable transfer (768 EU a tick)
  from a declared 32,000 FE transit store, plus the plain machine chainer relay block.
  The combined item/fluid handlers are `blocked(no proxy container/tank handler
  registration)` (deviation 38). Proved in game: a stone in the line holds the store
  at 2,000 FE with the target untouched, the relay linked with an empty store moves
  nothing, and exactly one canning cycle's 2,000 FE forwards through the chain to
  fill the chained machine's bottle with both stores parsed spent to 0 (product out
  through the target's container). `SELFTEST=chainer` inverts the filled-bottle
  assertion (`EXIT:1`); the beacon, processing-array, farmer, large-furnace, waste,
  composter, brewery, extractor, honey and distilled legs stay green in the same run.
- **0.1.13 (slice 14, pin `11cd443`)**: the electric beacon — a pyramid multiblock
  controller (`electric_beacon`) over the jar's four registered shapes (34/83/164/285
  members: beacon-base metal layers with a pipe-casing centre column over a steel casing
  base) matched fresh in the runtime rule, reusing slice 11's casing blocks, and the
  potion tick: one input slot and one bottle output slot on the controller with an LV
  32,000 FE buffer, a potion consumed for its effects (instant effects skipped, at most
  three, run length half the shortest effect — the 46-row vanilla table regenerated from
  the pin's potion registry by `tools/gen_beacon_potions.py`) at 256 EU a tick per
  effect, applied to the players in range (30/50/70/90 by layers) every 80 paid ticks.
  Proved in game: the small shape forms (parsed `formed yes`), the mis-shaped,
  beam-blocked, unpowered and out-of-range controls spend or apply nothing as upstream's
  tick defines, and the applying fill's 32,000 FE spends to 0 with `minecraft:speed`
  applied to the player in range (read back through `ctl effects`, the emptied bottle out
  through the container). `SELFTEST=beacon` inverts the applied effect (`EXIT:1`); the
  processing-array, farmer, large-furnace, waste, composter, brewery, extractor, honey
  and distilled legs stay green in the same run.
- **0.1.12 (slice 13, pin `11cd443`)**: the processing array — an electric multiplied
  multiblock controller (`processing_array`) over the jar's four registered shapes
  (depths 3/5/7/9, 26–80 members: clean stainless casing, centre pipe column, glass
  middle-row sides) matched fresh in the runtime rule, two casing blocks in this package's
  namespace, and a machine slot (slot 4) taking whole electric crafting machine items:
  the placed machine's recipe type runs (canning, composter, brewery — the electric
  families this port registers), the batch capped by the placed count clamped to the
  shape's cap (8/16/32/64) at `processingArrayEU` 1.0. Proved in game: the small shape
  forms (parsed `formed yes`), one canning machine fills one glass bottle from 350 mB of
  water for exactly 2,000 FE (parsed FE 2000 → 0, batch 1) with the product out through
  the container capability, and a mis-shaped control missing one casing corner spends and
  runs nothing until completed. `SELFTEST=processing_array` inverts the product assertion
  (`EXIT:1`); the farmer, large-furnace, waste, composter, brewery, extractor, honey and
  distilled legs stay green in the same run.
- **0.1.11 (slice 12, pin `11cd443`)**: the large furnace family — four batching
  multiblock controllers (`large_steam_furnace`, `large_electric_furnace`,
  `large_steam_macerator`, `large_electric_macerator`) over three-layer 3×3 shapes
  matched fresh in the runtime rule (fire-clay/bronze plated layers, heatproof casing
  around a cupronickel or kanthal coil layer, roofed plated-brick layers; 25 members a
  shape), five casing/coil blocks in this package's namespace, and the multiplied tick
  (batch multiplier from inputs present and output room, caps 8/16/16/32 by tier, EU
  at 75% of the recipe's total). The furnace recipes are MI's smelting conversion (67
  rows regenerated from the prepared 26.3 smelting recipes at 2 EU × cooking time);
  the macerators carry the 13 plain deterministic vanilla rows. Proved in game: all
  four shapes form (parsed `formed yes`), one batch cycle spends its store to 0
  (steam 2,400 → 0 mB for 8 stone; FE 18,000 → 0 for 6 stone on cupronickel and
  24,000 → 0 for 8 on kanthal; FE 24,000 → 0 for 16 cobblestone; steam 1,200 → 0 for
  8 cobblestone) with products out through the container capability, and a steam
  furnace missing one fire-clay block smelts nothing until completed.
  `SELFTEST=large_furnace` inverts the steam-furnace batch (`EXIT:1`); the farmer,
  waste, composter, brewery, extractor, honey and distilled legs stay green in the
  same run.
- **0.1.10 (slice 11, pin `11cd443`)**: the farmers in their steam and electric tiers
  (`extended_industrialization:{steam,electric}_farmer`) — the first multiblock family: a
  3×3 casing tower over a dirt disc matched fresh in the runtime rule (smallest shape built:
  26 base blocks, 9 pipe blocks, 52 dirt tiles; all registered sizes generated and
  unit-tested), four casing blocks in this package's namespace, and the tier ticks (steam
  32 mB a tick harvesting every 40, electric 64 EU a tick harvesting and planting every 5)
  over tall-crop and bush-crop harvesting (drops rolled per block through the pin's
  block-drops read) and block-item planting. Proved in game: both documented shapes form
  (parsed `formed yes`), one cycle spends its store to 0 (parsed FE 3,200 → 0, steam
  1,280 → 0 mB) for 2 sugar cane out through the container capability, the electric farmer
  plants a sapling from its inputs on a second cycle, and a steam farmer missing its centre
  pipe block spends and harvests nothing until completed. `SELFTEST=farmer` inverts the
  electric harvest (`EXIT:1`); the waste, composter, brewery, extractor, honey and distilled
  legs stay green in the same run.
- **0.1.9 (slice 10, pin `11cd443`)**: the waste collectors in their three tiers
  (`extended_industrialization:{bronze,steel,electric}_waste_collector`) on slice 6–7's
  fluid-harvesting framework — a locked steam input ahead of the manure output on bronze
  (8 buckets, 1 mB a tick) and steel (16 buckets, 2 mB a tick), the 32-bucket manure tank
  alone behind the LV buffer on electric (4 EU a tick = 40 FE a tick, 12,000 FE a 300-tick
  cycle), no item slots. The source is an animal standing over the machine (one counted,
  however many stand there); every 300 paid ticks harvests 500 / 1,000 / 2,000 mB of
  `extended_industrialization:manure` (slice 8's declared fluid, the composter's input).
  Proved in game on all three tiers: exactly one cycle's store spent to 0 (parsed FE
  12,000 → 0, steam 600 → 0, steam 300 → 0) for the exact manure out through the fluid
  capability; a source-less powered electric control and a steam-less steel control with an
  animal over it spend and harvest nothing. `SELFTEST=waste` inverts the electric harvest
  (`EXIT:1`); the composter, brewery, extractor, honey and distilled legs stay green in the
  same run.
- **0.1.8 (slice 9, pin `11cd443`)**: the brewery in its two tiers
  (`extended_industrialization:{steel,electric}_brewery`) — three item inputs, three item
  outputs, a 32-bucket blazing-essence input tank, the steel tier paying EU out of a locked
  steam slot ahead of the recipe tank (4,000 mB at 4 EU/t), the electric tier on slice 1's LV
  buffer and tick. `extended_industrialization:blazing_essence` is declared tank-only; the
  jar holds no brewery data recipes, so the whole set is upstream's generated family (4 base
  potions + 1 reagent + 1 mB essence → 4 brewed potions, 4 EU × 100; 279 vanilla rows at 26.3
  regenerated from the prepared resources by `tools/gen_brewery_recipes.py`). Proved in game:
  electric for exactly 400 EU and 1 mB of essence (4 awkward potions in slot 3), steel for
  exactly 400 mB of steam after a steam-less control ran nothing. `SELFTEST=brewery` inverts
  the slot-3 assertion (`EXIT:1`); the composter, extractor, honey and distilled legs stay
  green in the same run.
- **0.1.7 (slice 8, pin `11cd443`)**: the composter in its three tiers
  (`extended_industrialization:{bronze,steel,electric}_composter`) — two item inputs, two item
  outputs, 16-bucket manure-in and composted-manure-out tanks, the steam tiers paying EU out of
  a locked steam slot ahead of the recipe tanks (bronze 2,000 mB at 2 EU/t, steel 4,000 mB at
  4 EU/t), the electric tier on slice 1's LV buffer and tick. `extended_industrialization:manure`
  and `…:composted_manure` are declared tank-only; the jar's one manager recipe (bone meal +
  mulch + 150 mB manure → 200 mB composted manure, 4 EU × 100) and its generated family (every
  vanilla compostable at upstream's amount → 2 bone meal, 2 EU × 100; 122 rows regenerated from
  the prepared resources by `tools/gen_composter_recipes.py`) both run. Proved in game: electric
  manager for exactly 400 EU (200 mB out of tank 1 through the capability), bronze generated for
  exactly 200 mB of steam after a steam-less control ran nothing, steel manager for exactly
  400 mB of steam (200 mB out of tank 2); 4 pumpkin pies → 2 bone meal in slot 2.
  `SELFTEST=composter` inverts the manager-output assertion (`EXIT:1`); the extractor, honey and
  distilled legs stay green in the same run.
- **0.1.6 (slice 7, pin `11cd443`)**: `extended_industrialization:steel_honey_extractor` — the
  steam twin of slice 6's electric extractor: a 16,000 mB steam input tank and a 16,000 mB honey
  output tank, no FE buffer, no item slots, on the `minecraft:furnace` template so its `facing`
  state names the hive it works. The runtime rule (upstream's generated one): 2 mB of steam a
  tick with a hive in front, and every 100 paid ticks one `honey_level` for 200 mB of honey —
  the level taken only when the whole amount fits (slice 6's fix kept). Proved in game: level
  3 → 2 read off the hive block, the steam tank parsed 200 → 0 mB for 200 mB of honey, the
  honey out through the fluid capability from tank 1; a steam-less control facing a hive
  harvests and takes nothing. The steel phase runs before the electric one, so the extended
  `SELFTEST=extractor` inverts on the steel harvest (`EXIT:1`); the electric extractor, both
  honey-canning legs and both distilled phases stay green in the same run.
- **0.1.5 (slice 6, pin `11cd443`)**: `extended_industrialization:electric_honey_extractor` — a
  32,000 FE insert-only buffer, one 32,000 mB honey tank (output only), no item slots, on the
  `minecraft:furnace` template so its `facing` state names the hive it works. The runtime rule
  (upstream's generated one): 4 EU a tick with a beehive in front, and every 100 paid ticks one
  `honey_level` for 400 mB of honey — the level taken only when the whole amount fits (the
  full-tank defect above). Proved in game: level 3 → 2 read off the hive block, 400 mB in the
  tank for exactly 400 EU spent, the honey out through the fluid capability; a hive-less powered
  control spends and harvests nothing. `SELFTEST=extractor` inverts the harvest (`EXIT:1`).
- **0.1.4 (slice 5, pin `11cd443`)**: `extended_industrialization:honey` declared (`declare_fluid`)
  alongside steam and distilled water; the jar's two honey canning rows join the pure runtime
  table (glass bottle + 250 mB honey → honey bottle; honey bottle → glass bottle + 250 mB, both
  2 EU × 100); `/extended_industrialization fluid` takes a `honey` spelling (canning machine
  only; panels and boilers refuse it). Proved in game on a second canning machine: 1,000 mB of
  honey filled through the command, one glass bottle + 250 mB → one honey bottle with both
  consumed (1,000 → 750 mB), emptying returns the glass bottle and 250 mB to tank 1; the water
  pair and both distilled-water phases still run green in the same leg. `SELFTEST=honey` inverts
  the honey-bottle assertion (`EXIT:1`).
- **0.1.3 (slice 4, pin `11cd443`)**: re-cut to Horizon `11cd4438…` + mixins `e59da909…`.
  `extended_industrialization:distilled_water` declared (`declare_fluid`) alongside steam;
  `/extended_industrialization fluid <amount> <pos> <fluid>` takes `water` or
  `distilled_water` (each machine refuses the other's water type), filling through the fluid
  capability first and through the saved `fluids` compound where the capability refuses a mod
  fluid. Proved in game: an LV panel on distilled water reads `rate 480 FE/t`, rises at 1.5×,
  spends distilled water and wears its cell 27 ticks against the dry panel's 50 over the same
  window; a bronze boiler on distilled water makes steam at `calcification 0%` after 40 ticks
  and does not advance across the 50.5% rounding edge (50%) where the plain-water boiler beside
  it crosses to 51%. `SELFTEST=distilled` inverts the 1.5× rise assertion (`EXIT:1`).

## Verification

Pin **`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`**, mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**; SDK `ports/_shared/sdk/0a875da/` (fetched into the
port's `.horizon/sdk`, `build.commit` = the pin). Every build, test and game leg ran through
`ports/tools/build-slot.sh` (never a bare `cargo`/`horizon.py` build; `CARGO_INCREMENTAL=0`; no
`--target-dir`), and the game is the launcher's build of this package
(`native-0a875da-b2fb5f3bcd58`, `native-mods.json` pin = the campaign pin). The second `fits` run is
the one exception to the remote runner: the second machine's GitHub API answers 403, so `--build
0b14f8a` ran with `BUILD_LOCAL=1` through the same slot.

### Ladder — 0.1.37 (the lethal coil enchantment module, pin `7ec3f5b`)

Gate first (`enchantmodule-0.1.37/gate.log`): upstream surcharge path
cited (`LethalTeslaCoilMachineBlockEntity` cost supplier +
`EnchantmentModuleComponent`, `EIDamageTypes.teslaFakePlayer:44-56`,
tag = [looting_module], datamap LV fallback 32 EU / level 1); this
package today had no item, no slot, no state (grep verdicts in the gate);
pin surfaces per part (item carry-over, `block_container` + tower-insert
precedent, `registry_entry_in_tag` admission, runtime surcharge table).
Verdict: minimal module+surcharge subset expressible; the fake's
enchanted sword deferred by proof scope. Queue at dispatch: local 5/5
running, 13 waiting — compile steps forwarded first (`BUILD_LOCAL`
unset); launcher/e2e scoped-local only after their logged forwarded
failures of those exact legs (exit 7 / remote missing horizon-ctl), with
the pin-built override. Two in-game findings fixed along the way: the
tick reads the BE's mirrored module string, not the slot (a BE is out of
the world during its own tick, `e2e-0.1.37-default-red-cowread.log`);
a criterion fire refused at the kill tick pends and retries bounded
(`killcrit_pending`, cap 100). Harness order note: the module legs run
before the killadvancement wither leg, because once the advancement is
granted in a run the pin legitimately never calls the criterion test
again (`e2e-0.1.37-default-red-postgrant.log`). Legs `--headless`; no
screenshot, every claim a parsed readout.

| Step | Result |
|---|---|
| TDD RED | forwarded filtered test, exit 101 (`sdk-test-red.log`: module fns/consts missing, `step` arity); pending-helper red exit 101 (`sdk-test-red2.log`) |
| unit | forwarded, **247 passed** (was 244: +2 surcharge tests, +1 pending test), 0 failed (`sdk-test-fresh2.log`) |
| clippy / fmt | clippy exit 0 forwarded (`sdk-clippy3.log`); fmt-check exit 0 (`sdk-fmt4.log` lineage, fixes through scoped-local fmt slots) |
| generators | `gen_casing.py --check` exit 0 forwarded (`sdk-generators.log`) |
| package build x2 + check/fits | byte-identical, **491,481 B**, sha256 `d03eb6d1927dbf3dcd51df6e290070c0a7df78492e76c971f48f2db43112c8f5`; check/fits exit 0 at the full pin (`sdk-build-check-fits-final2.log`) |
| dialect / verify | 54 files 26.3 dialect (`sdk-dialect-final2.log`); verify-package 1/1 exit 0 (`sdk-verify-package-final2.log`) |
| launcher build | forwarded exit 7 (`launcher-build-forwarded.log`); scoped-local pin-built override exit 0, `native-7ec3f5b-8cc99e2a84a8` (`launcher-build-final3.log`; one transient export refusal at `launcher-build-final2.log` exit 10, succeeded on retry) |
| in-game | **PASS** + `EXIT:0` (`e2e-0.1.37-default.log`, package line pins the sha256 above): fitted coil fresh readout `module extended_industrialization:looting_module` at `at 360 FE`; hit 1 parsed exact 1800 -> 1440 FE (360 spent, cow 10.0 -> 8.0, placer 20.0, log:1083); kill over five 360 hits with fake Tesla credit kept and `killcrit mismatch` after the cow (log:1092); module-less control plain 40 FE a hit (`at 40 FE`, 200 FE over five hits, killcrit mismatch, log:1113); then the killadvancement legs in the same run (cow mismatch log:1139, wither passed log:1153, differential none log:1174) and the fakeplayer, smalllists, arraybatch, mojangtables and tesla legs green, ending PASS + EXIT:0. Red legs kept: `-red-cowread` (tick slot read), `-red-killcrit`/`-red-stalegame` (refused fire), `-red-postgrant`/`-red-helper`/`-red-glob`/`-red-select`/`-red-wither` (harness order/helpers/wither freeze) |
| counterfactual | forwarded attempt logged (`selftest-forwarded-attempt.log`); scoped-local `SELFTEST=enchantmodule` → `FAIL: SELFTEST: the fitted module surcharged the first hit by exactly 360 FE (1800 -> 1440, cow 8.0), so the surcharge assertion is alive` + `EXIT:1` (`e2e-0.1.37-selftest-enchantmodule.log:1163-1165`) |

### Ladder — 0.1.36 (the lethal coil kill advancement, pin `7ec3f5b`)

Resumed after the 2026-12-14 campaign pause from
`killadvancement-0.1.36/STOPPED.md`: the gate and the two red tests were
adopted; the red run was executed forwarded (exit 101, `sdk-test-red.log`),
then implemented. Queue states seen: local slots saturated at dispatch
(5/5, 16 waiting in the pre-pause check; 4/5, 0 waiting at resume), so every
compile step ran forwarded first (`BUILD_LOCAL` unset, bare `cargo` via
PATH); scoped-local only for the launcher builds and e2e legs after their
logged forwarded failures (launcher exit 7, e2e remote missing horizon-ctl),
with the pin-built launcher override. Two in-game defects were found and
fixed during the proof legs, both in this slice's new code/data: a
just-killed entity still reads as living in the hurt tick, so death is
health None-or-zero, not `living` absence (`e2e-0.1.36-default-red-deathdetect.log`,
probe run `e2e-0.1.36-default-red-none.log`); and a parentless shown
advancement root without a background is rejected by the pin's advancement
parser, so the shipped kill-wither advancement carries the vanilla stone
background (`e2e-0.1.36-default-red-nobackground.log`). The legs are
`--headless`; no screenshot exists and every claim is a parsed readout.

| Step | Result |
|---|---|
| gate (adopted) | per-part citations (`killadvancement-0.1.36/gate.log`): upstream award path `:133-142`, trigger id, entity-predicate semantics; pin `player_trigger_criterion` + conditions-as-test-input + recorder readback — **expressible**, surcharge stays `blocked(no enchantment-module state on the lethal coil in this package)` |
| TDD RED | forwarded filtered test, exit 101 (`sdk-test-red.log`: `LETHAL_KILL_TRIGGER_ID`, `lethal_kill_criterion_matches`, `lethal_killcrit_state` not found) |
| unit | forwarded, **244 passed** (was 242: +2 kill-criterion tests), 0 failed (`sdk-test-fresh2.log`) |
| clippy / fmt | clippy exit 0 forwarded (`sdk-clippy3.log`; first pass flagged three collapsible forms in the new code, `sdk-clippy.log`); fmt-check exit 0 forwarded (`sdk-fmt4.log`, fix applied through a scoped-local fmt slot) |
| generators | `gen_casing.py --check` exit 0 forwarded (`sdk-generators.log`) |
| package build x2 + check/fits | builds byte-identical, **486,646 B**, sha256 `4027bfc3d74e3a32eea5dd39a4714f8d6d6b5c46fa57ead5eda896595a133471`; check/fits exit 0 at the full pin (`sdk-build-check-fits-final2.log`) |
| dialect / verify | 54 recipe/loot files in the 26.3 dialect (`sdk-dialect-final2.log`); verify-package 1/1 exit 0 (`sdk-verify-package-final2.log`) |
| launcher build | forwarded exit 7 (remote lacks the 7ec nightly/MC install, `launcher-build-forwarded.log`); scoped-local pin-built override exit 0 (`launcher-build-final2.log`, `HORIZON_LAUNCHER_OVERRIDE` set, `native-7ec3f5b-0f21883d09da` the final game; intermediate probe builds `launcher-build-probe.log`) |
| in-game | **PASS** + `EXIT:0` (`e2e-0.1.36-default.log`, package line pins the sha256 above): fresh hand coil readout `placer recorded, fake Tesla <uuid>, killcrit none` (log:1068); cow killed at exactly 40 FE a hit (5 hits, 200 FE) → `cow killcrit mismatch parsed exact` (log:1083, placer 20.0 kept); wither brought to 2 HP (`Applied 298.0 damage`, log:1088) and killed in the box → `wither killcrit passed parsed exact` (log:1117, placer 20.0; the same leg in `e2e-0.1.36-default-red-floor2.log` shows the game's completion chat `Player… has completed the challenge [advancements.extended_industrialization.lethal_tesla_coil_kill_wither.title]`); setblock differential (placer none, fake none, killcrit none fresh) cow killed at 40 FE a hit → `differential killcrit none parsed exact` (log:1138, player hurt to 11.0 as a non-placer over the five hits); fakeplayer (log:1058), placer exclusion + differential (log:1039), smalllists, arraybatch, mojangtables and tesla legs green in the same run, ending PASS + EXIT:0 |
| counterfactual | forwarded attempt logged (`selftest-forwarded-attempt.log`, remote infra fail), then scoped-local: `SELFTEST=killadvancement` → `FAIL: SELFTEST: the wither kill fired the criterion on the placer and it passed (killcrit … killcrit passed …), so the criterion assertion is alive` + `EXIT:1` (`e2e-0.1.36-selftest-killadvancement.log:1196-1198`) |

### Ladder — 0.1.35 (the lethal coil fake-player source, pin `7ec3f5b`)

Finished by adoption. The predecessor slice died (provider denied) after the
default PASS; its evidence in `fakeplayer-0.1.35/` was re-read claim by claim
(package sha256 re-measured on disk, every exit line checked) and adopted.
Adopted without rerun: gate `gate.log` (EXPRESSIBLE), TDD-red
(`sdk-test-red.log`, exit 101, `lethal_fake_player` not found), unit
(`sdk-test-fresh.log`, 242 passed, was 241), clippy (`sdk-clippy.log`,
CLIPPY_EXIT:0), fmt (first check `sdk-fmt.log` FMT_EXIT:1 on this slice's
spots, fixed, `sdk-fmt2.log` FMT_EXIT:0), generators
(`sdk-generators.log`, GEN_EXIT:0), package build twice byte-identical plus
check and fits (`sdk-build-check-fits.log`, BUILD1_EXIT:0, BUILD2_EXIT:0,
CHECK_EXIT:0, FITS_EXIT:0, 483,618 B, sha256
`60df0697bf4efe6015eaabbafd22a9ea9f8365d20dded1a868b71b3618824b87`), dialect
(`sdk-dialect.log`, 54 recipe/loot files in the 26.3 dialect), verify-package
(`sdk-verify-package.log`, 1/1 package(s) verified; its `tests 76 passed`
line is that tool's own sdk-test.log artefact read, the fresh unit run above
is the 242), launcher build (`launcher-build-forwarded.log` exit 7 remote
lacks the nightly/MC install, then the pin-built override scoped-local
`launcher-build-0.1.35.log` LAUNCHER_EXIT:0, native-7ec3f5b-505833823689)
and the default in-game leg (`e2e-0.1.35-default.log` PASS + EXIT:0, package
line pins the sha256 above). Redone by this finish: the missing
`SELFTEST=fakeplayer` counterfactual on the final bytes, this notes finish
and the fresh gates. Queue state at adoption: local slots saturated (5/5
running, 11-12 waiting), no orphan extended_industrialization lease; no
compile step was rerun, so placement needed no new decision. The legs are
`--headless`; no screenshot exists and every claim is a parsed readout.

| Step | Result |
|---|---|
| in-game (adopted default) | **PASS** + `EXIT:0` (`e2e-0.1.35-default.log`): hand-placed coil readout `placer recorded, fake Tesla 9377b6f7-558e-3e46-92cf-d0ff00ef78d8` (log:1006); three paid hits parsed exact (cow 10.0 -> 8.0 -> 6.0 -> 4.0 at exactly 40 FE a hit, placer 20.0 kept, log:1018-1030, out-of-box cow 10.0 and unpowered window inert); setblock differential readout `placer none, fake none` hurts the same player 20.0 -> 18.0 (cow 4.0 -> 2.0, coil 40 -> 0 FE, log:1033-1037); fake-credit leg: cow gone at 40 -> 0 FE with placer 20.0 kept (log:1053), saved placer data `9377b6f7-558e-3e46-92cf-d0ff00ef78d8` (log:1054), `fake-player credit parsed exact (fake Tesla 9377b6f7-558e-3e46-92cf-d0ff00ef78d8 == saved placer, cow died 40 -> 0 FE spent, placer 20.0 kept)` (log:1055-1056); tesla, mojangtables, smalllists and arraybatch legs green in the same run |
| counterfactual (redone here) | forwarded attempt first (`selftest-forwarded-attempt.log`: forwarded to the remote runner, EXPORT_BUILD_EXIT:7, remote missing horizon-ctl, infra fail only), then scoped-local with `HORIZON_LAUNCHER_OVERRIDE` set to the pin-built launcher and the launcher env exported: `FAIL: SELFTEST: the lethal coil credited fake Tesla 0a07724c-77f8-3c44-89ae-28c9cd0f4138 (the recorded placer 0a07724c-77f8-3c44-89ae-28c9cd0f4138) as its cow died for exactly 40 FE, so the credit assertion is alive` + `EXIT:1` (`e2e-0.1.35-selftest-fakeplayer.log`, lines 1137-1139; package line 13 pins sha256 `60df0697...4b87`; the placer hits and the setblock differential parsed exact earlier in the same run, lines 1025 and 1038). A first scoped-local invocation exited 127 before launch on a wrong relative script path (`selftest-local-attempt1-127.log`); the rerun from the port directory is the leg above. The slot wrapper printed a post-release `e2e: command not found` (exit 127) after releasing the slot at exit 1; the leg's own EXIT:1 lines are the evidence. No product defect was exposed, so no source changed in this finish |

### Ladder — 0.1.34 (the array brewery batch, pin `7ec3f5b`)

Re-cut first at `7ec3f5b` (repin adoption landed beforehand): manifest pin
flipped by `repin-port.sh --apply` (`repin-apply.log`), runtime 240 green at
the new pin with no signature-break adaptations (`sdk-test-recut.log`), recut
package built twice identical with check/fits at the full pin
(`sdk-build-check-fits-recut.log`, `sdk-fits-recut2.log`: 480,922 B, sha256
`2ee3e7a5…55c1bd`), and the recut e2e PASS on recut bytes
(`e2e-0.1.33-recut-default.log`, package line pins that sha). Compile steps
forwarded first (`BUILD_LOCAL` unset) throughout — the local queue was
saturated (5/5 running, 17–19 waiting at every check). The launcher game
builds used the pin-built launcher override
(`HORIZON_LAUNCHER_OVERRIDE=ports/_shared/bin/launcher-pinbuilt-7ec3f5b/horizon-launcher`,
release 0.2.109 bypassed, logged in both launcher logs): the forwarded
launcher build failed fresh with exit 7 (remote lacks the 7ec nightly/MC
install, `launcher-build-forwarded.log`), the first scoped-local attempt
exited 127 on a wrong relative path in my invocation (`launcher-build.log`,
corrected in the override retry), and the override builds are exit 0
(`native-7ec3f5b-dc4651200bf6` recut, `native-7ec3f5b-1a71286d83dc` 0.1.34).
The e2e legs are scoped-local launcher-path slots (the script names absolute
launcher-game paths the runner keeps local; the forwarded e2e cannot carry
the local GAME/CTL).

| Step | Command | Result |
|---|---|---|
| gate (first) | upstream array/brewery citations + pin per-part greps at `7ec3f5b` (`arraybatch-0.1.34/gate.log`) | all parts **expressible**: placed-machine recipe type, count-capped multiplier, EU percent 1.0, generated brewery row (4+1+1 mB → 4, 4 EU x 100), slice-32 brewing candidates, array FE buffer |
| the slice's tests (RED) | `cargo test --offline the_array_b` through the forwarded slot with the two batch tests and no implementation | **2 failed**, exit 101 (`sdk-test-red.log`: "the brewery batch started", "the two-brewery batch finished") |
| tests | `cargo test --offline` through the forwarded slot (`BUILD_LOCAL` unset) | **241 passed** (was 240: −1 deferred test, +2 batch tests), 0 failed (`sdk-test-fresh.log`) |
| lints + format | `cargo clippy --all-targets --offline -- -D warnings`, `cargo fmt --check` through forwarded slots (`BUILD_LOCAL` unset) | clippy exit 0, 0 warnings (`sdk-clippy.log`); fmt-check exit 0 (`sdk-fmt.log`; first check `sdk-fmt-first.log` flagged only this slice's three spots, fixed to the rustfmt output) |
| generators | `tools/gen_casing.py --check` through the forwarded slot (step probe) | exit 0, 8 textures match (`sdk-generators.log`) |
| package | `cargo horizon-mod build` through the forwarded slot (`BUILD_LOCAL` unset), twice, second build `cmp` against the first | **482,663 B**, SHA-256 `1fc85d4a340332a26a39ffd5adb21b6ef7235a50295714a3e121ec00e90c46c1`, `LADDER:builds-identical` (`sdk-build-check-fits.log`) |
| check + fits | `cargo horizon-mod check` and `fits … --build 7ec3f5b46c…` in the same forwarded slot run | exit 0: `extended_industrialization 0.1.34 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)`, 482,663 bytes at the sha256 above; `7ec3f5b made for` (`sdk-build-check-fits.log`) |
| dialect | `python3 ports/tools/check_261_dialect.py ports/extended_industrialization/extended_industrialization.hmod` | **54** recipe/loot files, every one in the 26.3 dialect (`sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1 package(s) verified**, exit 0 (`sdk-verify-package.log`) |
| launcher build | forwarded first: exit 7 (remote nightly/MC absent); scoped-local pin-built override | exit 0, `native-7ec3f5b-1a71286d83dc` with `0.1.34` (`launcher-build-0.1.34.log`; recut game `launcher-build-override.log`) |
| in-game | launcher game through `build-slot.sh e2e` (scoped-local slot, launcher env exported) | **PASS** + `EXIT:0` (`e2e-0.1.34-default.log`, package line pins the sha256 above): empty-slot control parsed inert (FE 4000 intact, essence 1 intact, inputs intact, `active none`, log:652), placed brewery started `active generated:brewing|minecraft:brewing/potion_water_nether_wart` (log:656) and brewed 4 awkward potions in slot 2 for exactly 4,000 FE (parsed 4000 → 0, batch 1, log:657-659) with inputs consumed; the mojangtables (canning/compost/brewery standalone/furnace/beacon-refusal), lethal-placer (placer recorded, cow at 40 FE a hit, placer kept; setblock differential), tesla and smalllists legs stay green in the same run |
| counterfactual | `SELFTEST=arraybatch tools/e2e.sh` (scoped-local slot, launcher env) | `FAIL: SELFTEST: the processing array brewed minecraft:potion(minecraft:awkward) x4 for exactly 4000 FE, so the assertion is alive` + `EXIT:1` (`e2e-0.1.34-selftest-arraybatch.log`) |

One `InvalidStack` block-entity writeback rejection appears once in the
selftest log's fail dump at the count-modify tick of the array leg (the x4
water stack before the machine widens it); it has no parsed effect — both
legs assert the same exact readouts. The legs are `--headless`; no
screenshot exists and every claim is a parsed `ctl`/`info` readout.

### Ladder — 0.1.33 (the smalllists runtime reads, pin `11cd443`)

Finished at `11cd443` as briefed (PR-consistent fix for open PR #1930; the
campaign pin moved to `7ec3f5b` mid-campaign and in-flight `11cd443` slices
finish as briefed, frozen-evidence launcher-copy precedent of slices 32–33:
the frozen `launcher-game-11cd443.sh` copy lives in this port's `tools/` and
in the slice evidence dir, shared tooling untouched). Every compile step ran
forwarded first (`BUILD_LOCAL` unset); the scoped-local steps are the launcher
build and the e2e legs, each after its logged forwarded failure of that exact
step (shared launcher script forwarded: exit 5 pin refusal
`launcher-build-forwarded-shared.log`; frozen copy forwarded: exit 5 remote
SDK-index refusal `launcher-build-forwarded.log`; forwarded e2e: EXIT:1
missing horizon-ctl on the remote `e2e-0.1.33-forwarded-attempt.log`).

| Step | Command | Result |
|---|---|---|
| gate (first) | per-list upstream source + consumption sites + pin runtime-read greps at `11cd443` (`smalllists-0.1.33/gate.log`) | all three **expressible**: farmer dirt via the shipped EI `farmer_dirt` tag + `block_in_tag`; strip via `minecraft:logs`/`bamboo_blocks` + registry twin; flatten via `minecraft:turns_into_dirt_path` + `dirt_path` existence (dirt excluded) |
| the slice's tests (RED) | `cargo test --offline` through the forwarded slot with the new rule tests and no implementation | compile failed, exit 101, 22 errors (`smalllists-0.1.33/sdk-test-red.log`) |
| tests | `cargo test --offline` through the forwarded slot (`BUILD_LOCAL` unset), fresh after fmt | **240 passed** (was 239), 0 failed (`sdk-test-fresh.log`) |
| lints + format | `cargo clippy --all-targets --offline -- -D warnings`, `cargo fmt --check` through forwarded slots (`BUILD_LOCAL` unset) | clippy exit 0, 0 warnings (`sdk-clippy.log`); fmt-check exit 0 after layout fixes (`sdk-fmt.log` first check showed only this slice's spots, `sdk-fmt3.log` clean) |
| generators + shipped-source grep | `tools/gen_casing.py --check` through the forwarded slot (step probe); grep of shipped `src/` for the three list names | gen exit 0 (`sdk-generators.log`); grep **0 hits**, exit 1 (`shipped-src-grep.log`, empty) — the names are gone, the package copy greps clean too |
| package | `cargo horizon-mod build` through the forwarded slot (`BUILD_LOCAL` unset), twice, second build `cmp` against the delivered copy | **480,827 B**, SHA-256 `43c89d3fd9137444837b2957b83944e8c015c7df601c10aecc9f76bdbc1f7843`, `LADDER:builds-identical` (`sdk-build.log`, `sdk-check-fits.log`) |
| check + fits | `cargo horizon-mod check` and `fits … --build 11cd4438…` through the forwarded slot (`BUILD_LOCAL` unset, `HORIZON_SDK_BASE=…/sdk/11cd443/channel`) | exit 0: `extended_industrialization 0.1.33 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 480,827 bytes at the sha256 above; `11cd443  made for` (`sdk-check-fits.log`) |
| dialect | `python3 ports/tools/check_261_dialect.py ports/extended_industrialization/extended_industrialization.hmod` | **54** recipe/loot files, every one in the 26.3 dialect (`sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1 package(s) verified**, exit 0 (`sdk-verify-package.log`) |
| launcher build | forwarded first: shared script exit 5 (pin flip), frozen copy exit 5 (remote SDK index holds the 7ec3f5b index); scoped-local frozen copy for that exact step | exit 0, `native-11cd443-69c8b4f8e0c3` with `0.1.33` (`launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` (forwarded first: EXIT:1 missing horizon-ctl, `e2e-0.1.33-forwarded-attempt.log`; scoped-local launcher-path slot with the frozen copy's env exports) | **PASS** + `EXIT:0` (`e2e-0.1.33-default.log`, package line pins the sha256 above); farmer disc tile parsed exact (grass_block `formed yes`, stone `formed no`, dirt `formed yes`), chainsaw strip `oak_log -> stripped_oak_log` at exactly 20,480 FE spent, lit steam saw strips parsed, drill flatten `grass_block -> dirt_path` for exactly 20,480 FE with plain dirt inert, and the mojangtables (canning/compost/brewery/furnace/beacon-refusal), lethal-placer (placer recorded, cow 10.0 -> 8.0 -> 6.0 -> 4.0 at 40 FE a hit, placer 20.0 kept; setblock differential player 20.0 -> 18.0) and tesla legs stay green in the same run |
| counterfactual | `SELFTEST=smalllists tools/e2e.sh` (scoped-local slot, launcher env) | `FAIL: SELFTEST: the charged drill flattened grass_block to dirt_path for exactly 20480 FE spent, so the assertion is alive` + `EXIT:1` (`e2e-0.1.33-selftest-smalllists.log`) |

Red harness leg (disclosed): the first default run failed at the new farmer
fixture — a sand disc tile fell out of the floating disc (gravity), reading
`formed no`; the fixture now swaps to grass_block. That first run's log was
overwritten by the rerun redirect (the FAIL line is quoted in the slice
report). The legs are `--headless`; no screenshot exists and every claim is a
parsed `ctl`/`info` readout.

### Ladder — 0.1.31 (the mojangtables gate, pin `11cd443`)

Adopted-and-reverified finish (provider-outage respawn, 2026-12-14): the gate, the
runtime migration, the launcher build and both e2e legs are the predecessor's
artifacts on disk; the light ladder steps below were re-run fresh (forwarded,
`BUILD_LOCAL` unset) against the unchanged tree and rebuilt the identical package
bytes, so the adopted launcher/e2e legs ran this exact sha256.

| Step | Command | Result |
|---|---|---|
| gate (first) | five-table inventory + per-family SDK runtime-read greps at `11cd443` (`mojangtables-0.1.31/gate.log`) | canning, compost, brewery and furnace **expressible** (`item_default_component`/`item_crafting_remainder`/`fluid_bucket`, `item_compost_chance`, `recipes_of_type("minecraft:brewing")` json snapshots, `recipes_of_type("minecraft:smelting")` typed); beacon **blocked(no potion-effects read in Host)** — gated refusal (deviations 45–47) |
| the slice's tests (RED) | `cargo test --offline` through forwarded slots with the candidate-rule tests (predecessor) | exit 101 iterations: 233 passed / 4 failed (`mojangtables-0.1.31/sdk-test3.log`), then 236 passed / 1 failed (`sdk-test4.log`) |
| tests | `cargo test --offline` through the forwarded slot (`BUILD_LOCAL` unset), fresh on respawn | **237 passed**, 0 failed (`sdk-test-fresh.log`; predecessor `sdk-test.log` the same) |
| lints + format | `cargo clippy --all-targets --offline -- -D warnings` and `cargo fmt --check` through forwarded slots (`BUILD_LOCAL` unset), fresh on respawn | clippy exit 0, 0 warnings (`sdk-clippy-fresh.log`); fmt-check exit 0 (`sdk-fmt-fresh.log`) |
| generators + shipped-source grep | the five Mojang-table generators are deleted with the tables; remaining `tools/gen_casing.py --check`; grep of shipped `src/` for the five table names | gen_casing exit 0, 8 textures match (`sdk-generators-fresh.log`); grep **0 hits** (`shipped-src-grep-fresh.log`, predecessor `shipped-src-grep.log` the same; only the disclosed macerator table and jar/manager rows remain) |
| package | `cargo horizon-mod build` through the forwarded slot (`BUILD_LOCAL` unset), twice, fresh on respawn | **477,804 B**, SHA-256 `55c0ca8a46d5a9722ee84ccce226489526e319cb8a5620212e81ab73f2163c07`, `LADDER:builds-identical` (`sdk-build-fresh.log`; predecessor `sdk-build.log` identical bytes) |
| check + fits | `cargo horizon-mod check` and `fits … --build 11cd4438…` through the forwarded slot (`BUILD_LOCAL` unset, fresh on respawn) | exit 0: `extended_industrialization 0.1.31 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 477,804 bytes at the sha256 above; `11cd443  made for` (`sdk-check-fits-fresh.log`) |
| dialect | `python3 ports/tools/check_261_dialect.py ports/extended_industrialization/extended_industrialization.hmod` (fresh) | **54** recipe/loot files, every one in the 26.3 dialect (`sdk-dialect-fresh.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` (fresh) | **1/1 package(s) verified**, exit 0 (`sdk-verify-package-fresh.log`; it cites the pre-existing top-level `sdk-test.log` 76-count by its exact-path preference — the fresh 237-count run is `sdk-test-fresh.log`) |
| launcher build | forwarded first: `ports/tools/launcher-game.sh build extended_industrialization` failed EXIT:10 on the remote (ALSA/libudev dev files absent, `launcher-build-forwarded.log`); scoped-local slot for that exact step only | exit 0, `native-11cd443-ee3a8bddd1bc` (`launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` (scoped-local slot with the launcher env's `GAME`/`CTL` paths, as in 0.1.3–0.1.30; the package line in the log pins the sha256 above) — predecessor leg, adopted after the fresh rebuild reproduced the identical bytes | **PASS** + `EXIT:0` (`e2e-0.1.31-default.log`); migrated families parse identical to their table values (canned: 2 tin cans + 1 apple -> 2 canned food for exactly 2,000 FE; compost: 4 pumpkin pies -> 2 bone meal; brewery: 4 water bottles + 1 nether wart + 1 mB essence -> 4 awkward potions, active `generated:brewing|minecraft:brewing/potion_water_nether_wart`; furnace: generated smelting batches exact) with wrong-input/steam-less controls inert, the beacon refuses parsed exact (FE 32000 intact, swiftness kept, `blocked no potion-effects read`), and the hatch-swap, offhand-link, tesla-upgrade, crystallized, manure, distilled, honey, steel-canning and canned legs stay green in the same run |
| counterfactual | `SELFTEST=beacon tools/e2e.sh` (scoped-local slot, as above) — predecessor leg, adopted | `FAIL: SELFTEST: the gated refusal recorded itself with FE intact and the potion refused, so the assertion is alive` + `EXIT:1` (`e2e-0.1.31-selftest-beacon.log`) |

Red legs kept (harness defects, the port green throughout in the final run):
`e2e-0.1.31-default-redprefix.log`, `e2e-0.1.31-default-redbrewery.log` (the harness
brewery id string: the expected active recipe is
`minecraft:brewing/potion_water_nether_wart`, matching the runtime-resolved recipe
id) and `e2e-0.1.31-default-redlethal.log`, each FAIL + `EXIT:1`. The in-game legs
are `--headless`; no screenshot exists and every claim is a parsed `ctl`/`info`
readout.

### Ladder — 0.1.32 (the lethal coil placer exclusion, pin `11cd443`)

Finished at `11cd443` as briefed: the campaign pin moved to `7ec3f5b` mid-slice
(2026-12-14) and in-flight `11cd443` slices finish as briefed. Every compile
step below ran forwarded first (`BUILD_LOCAL` unset); the only scoped-local
steps are the launcher build/e2e legs, each after its logged forwarded failure
(launcher build EXIT:10 ALSA/libudev on the remote; forwarded e2e EXIT:1
missing horizon-ctl on the remote). The `SELFTEST=lethal` leg re-ran on the
already-built `11cd443` launcher game with the exact env exports the launcher
build printed, after the launcher refused the old pin's env post-repin
(`e2e-0.1.32-pinmove-attempt.log` keeps that refusal).

| Step | Command | Result |
|---|---|---|
| gate (first) | upstream placer semantics (MI `PlacedByComponent`, `LethalTeslaCoilComponent.canDamageEntity`, `EIDamageTypes.teslaFakePlayer`) + per-part pin greps at `11cd443` (`lethalplacer-0.1.32/gate.log`) | placer recording, BE saved-field and hurt discrimination **expressible** (placed-by notice + `PlayerRef::uuid`, `merge_data` string patch, `server_players()` entity->UUID join); fake-player surface exists but deferred by scope; surcharge `blocked(no enchantment-module state on the lethal coil in this package)`; kill advancement deferred |
| the slice's tests (RED) | `cargo test --offline` through the forwarded slot with the placer-rule tests and no implementation | compile failed, exit 101, 15 errors (`lethal_can_hurt`/`LETHAL_PLACER_KEY`/uuid codecs absent) (`lethalplacer-0.1.32/sdk-test-red.log`) |
| tests | `cargo test --offline` through the forwarded slot (`BUILD_LOCAL` unset), fresh after fmt | **239 passed** (was 237), 0 failed (`sdk-test-fresh.log`) |
| lints + format | `cargo clippy --all-targets --offline -- -D warnings` and `cargo fmt --check` through forwarded slots (`BUILD_LOCAL` unset) | clippy exit 0, 0 warnings (`sdk-clippy.log`); fmt-check exit 0 (`sdk-fmt2.log`; first check `sdk-fmt.log` showed only this slice's four spots, fixed to rustfmt layout) |
| generators | `tools/gen_casing.py --check` through the forwarded slot (`BUILD_LOCAL` unset, step probe) | exit 0, 8 textures match (`sdk-generators.log`) |
| package | `cargo horizon-mod build` through the forwarded slot (`BUILD_LOCAL` unset), twice in one lease, built file copied to the port root | **479,411 B**, SHA-256 `afd4e89d89a5eb27c2c375d9b080ef6699ada9e0370fdda4f51a83560b256b8f`, `LADDER:builds-identical` (`sdk-build.log`) |
| check + fits | `cargo horizon-mod check` and `fits … --build 11cd4438…` through the forwarded slot (`BUILD_LOCAL` unset, `HORIZON_SDK_BASE=…/sdk/11cd443/channel`) | exit 0: `extended_industrialization 0.1.32 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 479,411 bytes at the sha256 above; `11cd443  made for` (`sdk-check-fits.log`) |
| dialect | `python3 ports/tools/check_261_dialect.py ports/extended_industrialization/extended_industrialization.hmod` | **54** recipe/loot files, every one in the 26.3 dialect (`sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1 package(s) verified**, exit 0 (`sdk-verify-package.log`; it cites the pre-existing top-level `sdk-test.log`/`sdk-clippy.log` by its exact-path preference — the fresh 239-test and clippy runs are `sdk-test-fresh.log`/`sdk-clippy.log` in this slice's evidence dir) |
| launcher build | forwarded first (`BUILD_LOCAL` unset): exit 10, remote lacks ALSA/libudev dev files (`launcher-build-forwarded.log`); scoped-local slot for that exact step only | exit 0, `native-11cd443-2f603399f557` with `0.1.32` (`launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` (forwarded first: EXIT:1 missing horizon-ctl on the remote, `e2e-0.1.32-forwarded-attempt.log`; scoped-local launcher-path slot for that exact step) | **PASS** + `EXIT:0` (`e2e-0.1.32-default.log`, package line pins the sha256 above); placer rig parsed exact (hand coil `placer recorded`, toggle on: cow 10.0 -> 8.0 -> 6.0 -> 4.0 at 120 -> 80 -> 40 -> 0 FE, placer 20.0 kept over three hits; out-of-box cow 10.0, unpowered cow/ticks frozen; setblock differential `placer none`: player 20.0 -> 18.0, cow 4.0 -> 2.0 at 40 FE), and the mojangtables legs (canning/compost/brewery/furnace/beacon-refusal) and tesla legs stay green in the same run |
| counterfactual | `SELFTEST=lethal tools/e2e.sh` (scoped-local slot on the built `11cd443` game, manual launcher exports after the pin move) | `FAIL: SELFTEST: with the toggle on the placer kept parsed 20.0 health while the cow fell 10.0 -> 8.0 for exactly 40 FE, so the placer assertion is alive` + `EXIT:1` (`e2e-0.1.32-selftest-lethal.log`) |

Red harness leg kept: `e2e-0.1.32-default-reddiff.log` — the first differential
form (120 FE) raced its cow read (a second paid hit landed first, cow 0.0);
the rig now spends exactly 40 FE there so one hit can ever land. The legs are
`--headless`; no screenshot exists and every claim is a parsed `ctl`/`info`
readout.

### Ladder — 0.1.15 (the tesla family, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the tesla runtime tests and no implementation | compile failed (tesla API absent; a second red iteration, a test borrow, exit 101) (`tesla-0.1.15/sdk-test-red.log`) |
| tests + lints + format | `cargo fmt --check && cargo test --offline && cargo clippy --all-targets --offline -- -D warnings` in one forwarded slot run (fmt fixes applied through a scoped local slot, `BUILD_LOCAL=1`; every compile forwarded with it unset) | **181 passed** (was 173), 0 failed, clippy exit 0, `FMT_CHECK_EXIT:0` (`tesla-0.1.15/sdk-ladder.log`) |
| generated tables | `tools/gen_beacon_potions.py --check`, `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_furnace_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (46 beacon potions; 279 brewery; 122 compost; 67 furnace; eight casing plates) (`tesla-0.1.15/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the slot (forwarded; `BUILD_LOCAL` unset), twice | **336,896 B**, SHA-256 `f2cec4bc6916e9e5ef53c4966493338b09834823583e171f2a4bbf42565052cd`, 412 entries, no packed `Cargo.lock`; the two builds `cmp` identical (`tesla-0.1.15/sdk-build.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.15 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 336,896 B (`tesla-0.1.15/sdk-check-fits.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **50** recipe/loot files, every one in the 26.3 dialect (`tesla-0.1.15/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1**, exit 0 (`tesla-0.1.15/sdk-verify-package.log`; re-run fresh on respawn, still 1/1 and the same sha256) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | exit 0, `native-11cd443-a1c9d574a184` (`tesla-0.1.15/launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped launcher-path slot: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths, as in 0.1.3-0.1.14; every compile step above forwarded with `BUILD_LOCAL` unset) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`tesla-0.1.15/e2e-0.1.15-default.log`); the beacon, chainer, processing-array, farmer, large-furnace, waste, composter, brewery, extractor, honey-canning and distilled legs stay green in the same run, and the unmodded control answers `Unknown block type` for all thirteen tesla blocks |
| counterfactual | `SELFTEST=tesla tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the copper tower paid 640 FE of drain and transmitted exactly 15360 FE to the linked receiver, spending to 0, so the assertion is alive` + `EXIT:1` (`tesla-0.1.15/e2e-0.1.15-selftest-tesla.log`) |

The tesla lines quoted from `e2e-0.1.15-default.log`:

```
  tower info: …:tesla_tower at 90,100,20: 0/192000 FE (0 EU), formed yes, shape 0, winding extended_industrialization:copper_tesla_winding, lv, range 32, drain 640 FE/t, transfer 15360 FE/t, receivers 1, …
  receiver info: …:tesla_receiver at 90,100,34: 0/192000 FE (0 EU), lv, link success, transmitter 90,100,20, …
  mv hatch info: …:mv_tesla_receiver_hatch at 86,100,34: 0/768000 FE (0 EU), mv, link mismatching_voltage, transmitter 90,100,20, …
  far receiver info: …:tesla_receiver at 90,100,60: 0/192000 FE (0 EU), lv, link no_link, transmitter -, …
  mis-shaped tower after 20 ticks: …:tesla_tower at 90,100,20: 16000/192000 FE (1600 EU), formed no, shape -, winding -, …
  tower after one cycle: …:tesla_tower at 90,100,20: 0/192000 FE (0 EU), formed yes, shape 0, …
  receiver after one cycle: …:tesla_receiver at 90,100,34: 15360/192000 FE (1536 EU), lv, link success, transmitter 90,100,20, …
  one cycle parsed exact (tower 16000 -> 0, receiver 0 -> 15360 FE, wrong-tier and far receivers inert)
  drain: Extracted 15360 FE.
  coil receiver after one cycle: …:tesla_receiver at 135,100,30: 1280/192000 FE (128 EU), lv, link success, transmitter 135,100,20, …
  the coil paid 20 FE of drain and transmitted its 2560 FE/t limit (1,280 FE to its receiver)
```

One red leg, a harness-order defect, kept (the port was green throughout):
`e2e-0.1.15-default-red-order.log` (FAIL + `EXIT:1`) read the receiver after two
transmissions (30,720 FE) instead of one cycle's 15,360 FE; the harness read was
fixed and the final run parses exact. The leg is headless; no screenshot exists,
and every claim is a parsed `ctl`/`info` readout.

### Ladder — 0.1.19 (the steam chainsaw and robot auto feeder, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the forwarded slot with the steam/feeder runtime tests and no implementation | compile failed, exit 101, 28 errors (`SteamChainsaw`/`feeder_should_feed` not found) (`steamfeeder-0.1.19/sdk-test-red.log`) |
| tests + lints + format | `cargo fmt --check`, `cargo test --offline`, `cargo clippy --all-targets --offline -- -D warnings` through forwarded slots (fmt fixes applied with a scoped local `cargo fmt` in the port dir, `BUILD_LOCAL=1`; every compile forwarded with it unset) | **210 passed** (was 208), 0 failed, clippy exit 0, fmt-check exit 0 (`steamfeeder-0.1.19/sdk-test.log`, `sdk-clippy.log`, `sdk-fmt.log`) |
| generated tables | `tools/gen_beacon_potions.py --check`, `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_furnace_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (46 beacon potions; 279 brewery; 122 compost; 67 furnace; eight casing plates) (`steamfeeder-0.1.19/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the slot (forwarded; `BUILD_LOCAL` unset), twice | **432,419 B**, SHA-256 `e5a2c5d913d2741c9da9c8e90acaf3b5aece014a08017d108b6f00adc26ab6d8`, 516 entries, no packed `Cargo.lock`; the two builds `cmp` identical (`steamfeeder-0.1.19/sdk-build5.log`, `sdk-build6.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.19 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 432,419 B (`steamfeeder-0.1.19/sdk-check-fits.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **52** recipe/loot files, every one in the 26.3 dialect (`steamfeeder-0.1.19/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1**, exit 0 (`steamfeeder-0.1.19/sdk-verify-package.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` through a scoped local slot (`BUILD_LOCAL=1`, the launcher-path leg; every compile step above forwarded with it unset) | exit 0, `native-11cd443-e680ba0269b8` (`steamfeeder-0.1.19/launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped launcher-path slot, as in 0.1.3-0.1.18) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`steamfeeder-0.1.19/e2e-0.1.19-default.log`); the nano suit, transformer, chest, tesla, chainer, beacon, processing-array, farmer, large-furnace, waste, composter, brewery, extractor, honey and distilled legs stay green in the same run |
| counterfactual | `SELFTEST=steamfeeder tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the first strip lit exactly one coal (x2 -> x1), so the assertion is alive` + `EXIT:1` (`steamfeeder-0.1.19/e2e-0.1.19-selftest-steamfeeder.log`) |

The steamfeeder lines quoted from `e2e-0.1.19-default.log`:

```
  steam saw fresh: steam_chainsaw held: water 0/18000 mB (0%), burn 0/0 ticks, fuel none (burn 0), silk on, usable no, t=8852
  dry steam saw use on oak_log: block(186,100,20) = minecraft:oak_log
  steam saw after the water aim: steam_chainsaw held: water 18000/18000 mB (100%), …
  steam chainsaw filled to 18000 mB from the water block (dry controls inert)
  steamfuel: Steam fuel inserted 2 of minecraft:coal; store minecraft:coal x2.
  steam saw after the strip: … water 17930/18000 mB (99%), burn 1530/1600 ticks, fuel minecraft:coal x1 (burn 1600), …
  first strip consumed exactly one coal (x2 -> x1), burn 1530 ticks, water 17930 mB
  second strip while burning consumed no fuel (store still x1)
  steam saw drain window: water 17715 -> 17570, burn 1315 -> 1170 …
  burning saw spent water and burn ticks together (145 of each over the window)
  steam saw after the bucket top-up: … water 17865/18000 mB (99%), burn 935/1600 ticks, …
  dry saw auto-filled from the bucket and the bucket emptied (the drained-source fix)
  feeder no-food control: food 10 (robot_auto_feeder in slot 0: 2560/655360 FE, food level 10, …)
  feeder fed: food 12 (robot_auto_feeder in slot 0: 0/655360 FE, food level 12, …), canned 2, tin_can 1
  feeder fed once: food 10 -> 12, exactly 2560 FE spent, one canned food eaten, tin can back
  full player: feeder inert, charge and canned food held
  flat feeder: hungry player unfed, canned food held
```

Three defects the first legs found, each measured before fixing: the dry
saw stripped a log for free (`e2e-0.1.19-default-red-dry.log`) — our Part
refused, but the iron-axe content template's vanilla strip fired anyway;
upstream's item is a plain `Item`, so the dry saw now swallows the click on
a strippable block (deviation 43). The readout helper pinned the oldest
chat line (`ctl messages` is newest-first, so `tail -1` never freshened;
`e2e-0.1.19-default-red-readout.log`, `…-red-readout2.log`; probes
`probe-messages.log`). And the world fill never fired aimed via
`look-at-block`, which sets the crosshair but not the player's yaw/pitch
the server scan reads (`probe-fill4.log`: `ctl turn` to east fills to
18,000); the leg turns explicitly and stands off the dry-control log whose
top surface put the eye a row above the water cell
(`e2e-0.1.19-default-red-fill.log`, `…-red-fill2.log`). The leg is
`--headless`; no screenshot was taken and every claim is a parsed `ctl`
readout.

### Ladder — 0.1.23 (the steel canning machine, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| gate (first) | jar census + upstream tag `1.16.5-1.21.1` at `f028c60c` (`EIMachines.java:254-266`) + pin `11cd443` SDK vocab greps (`steamtier-0.1.23/gate.log`) | steel tier expressible per part (content, BE Part tick, tanks 4,000/16,000/16,000, container, no buffer, shared recipes); steam-tier numbers 4 EU/t and the 4-bucket locked slot from MI `MachineTier.STEEL` via the slice 8/9 derivation; no `blocked(<symbol>)` |
| the slice's tests (RED) | `cargo test --offline steel_canning` through the forwarded slot (`BUILD_LOCAL` unset) with the steel tests and no implementation | exit 101, 20 errors (`SteelCanning` and the tier constants missing) (`steamtier-0.1.23/sdk-test-red.log`) |
| tests + lints + format | `cargo fmt --check`, `cargo clippy --all-targets --offline -- -D warnings`, `cargo test --offline` through forwarded slots (`BUILD_LOCAL` unset; after the guard fix below, clippy and tests re-run green — `sdk-clippy2.log`, `sdk-test2.log`) | **227 passed** (was 223: 3 runtime + 1 support declaration test), 0 failed, clippy clean, fmt clean |
| generated tables | the five `tools/gen_*.py --check` generators from the port dir | all exit 0 (49 canning rows; 122 compost; 279 brewery; 46 beacon potions; 67 furnace) (`steamtier-0.1.23/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the forwarded slot, twice in one lease (`BUILD_LOCAL` unset), the built file copied to the port root | **462,786 B**, SHA-256 `1a201c9f0fd4b6aab90f404e2757ecb4249673eb028fa37a2bf6da037ff40c00`, `LADDER:builds-identical` (`steamtier-0.1.23/sdk-build-check3.log`; `sdk-build-check.log` hashed the stale 0.1.22 root file and is superseded by `sdk-build-check2.log`, then the guard fix's `sdk-build-check3.log`) |
| check + fits | `cargo horizon-mod check` and `fits … --build 11cd4438…` through the forwarded slot (`BUILD_LOCAL` unset) | exit 0: `extended_industrialization 0.1.23 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 462,786 bytes at the sha256 above; `11cd443  made for` (`steamtier-0.1.23/sdk-check-fits2.log`) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **54** recipe/loot files, every one in the 26.3 dialect (`steamtier-0.1.23/sdk-dialect2.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1 package(s) verified**, exit 0 (`steamtier-0.1.23/sdk-verify-package2.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` through a scoped local slot (`BUILD_LOCAL=1`, the launcher-path leg only; every compile step above forwarded with it unset) | exit 0, `native-11cd443-6112d2d137eb` with `0.1.23` (`steamtier-0.1.23/launcher-build2.log`; the pre-guard-fix build is `launcher-build.log`, superseded) |
| in-game | launcher env exported (`launcher-game.sh env`), then `../tools/build-slot.sh e2e --job EI-steamtier --port ports/extended_industrialization -- tools/e2e.sh` **from the port dir** with `BUILD_LOCAL=1` (scoped launcher-path slot: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths) | **PASS** + `EXIT:0` (`steamtier-0.1.23/e2e-0.1.23-default.log`); the steel leg is proved (quotes below) and the canned-food and every earlier leg stay green in the same run, with the unmodded control in the same run |
| counterfactual | `SELFTEST=steelcanning tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the steel canning run gave minecraft:potion(minecraft:water) x1, so the assertion is alive` + `EXIT:1` (`steamtier-0.1.23/e2e-0.1.23-selftest-steeltier.log`) |

The steel lines quoted from `e2e-0.1.23-default.log`:

```
  fresh steel canning machine: extended_industrialization:steel_canning_machine at 3,100,0: steam 0/4000 mB of extended_industrialization:steam, in: empty, out: empty, slots [0=empty, 1=empty, 2=empty, 3=empty], progress 0/1000, 0 EU/t, efficiency 0/0, active none, t=705
  steam-less steel canning machine after 40 ticks: extended_industrialization:steel_canning_machine at 3,100,0: steam 0/4000 mB of extended_industrialization:steam, in: 350 mB of minecraft:water, out: empty, slots [0=minecraft:glass_bottle x1, 1=empty, 2=empty, 3=empty], progress 0/1000, 0 EU/t, efficiency 0/0, active none, t=763
  steel canning machine after the steam fill: extended_industrialization:steel_canning_machine at 3,100,0: steam 200/4000 mB of extended_industrialization:steam, in: 350 mB of minecraft:water, out: empty, slots [0=empty, 1=empty, 2=empty, 3=empty], progress 0/1000, 0 EU/t, efficiency 0/0, active none, t=785
  after the steel canning run: extended_industrialization:steel_canning_machine at 3,100,0: steam 0/4000 mB of extended_industrialization:steam, in: empty, out: empty, slots [0=empty, 1=empty, 2=minecraft:potion(minecraft:water) x1, 3=empty], progress 0/1000, 0 EU/t, efficiency 0/0, active none, t=876
  one glass bottle + 350 mB of water -> one water bottle, exactly 200 mB of steam spent (parsed 200 -> 0)
```

Red legs, measured before fixing and kept in `steamtier-0.1.23/`:

- `e2e-0.1.23-default-red-steamrace.log` (FAIL + `EXIT:1`): with the glass
  bottle in place, the run started on the steam fill itself, so the parsed
  before-value read 168/4000 mB (32 mB already spent, progress 160/1000). The
  runtime is untouched; the harness now takes the bottle out before the fill
  and puts it back after the parsed 200 read, assertion unchanged
  (200 -> 0 parsed, one water bottle out — see the quotes above).
- `e2e-0.1.23-default-red-handheldrace.log` (FAIL + `EXIT:1`): the steel leg
  passed, then the slice-22 tesla handheld leg failed — `Tesla handheld
  receiver selected network …` printed and immediately `Tesla handheld
  receiver selection cleared.`, so the tower read 0 receivers. Root cause
  (systematic debugging): the same sneaked click that selects on the tower
  also reaches the handheld's sneaked `use_item` clear hook; the 0.1.21 guard
  only suppressed a clear in the select's own tick, and this slice's added
  ticks shifted the phase so the clear arrived a tick later and passed the
  guard. A plain (unsneaked) interact selects nothing here (no message at
  all), so the harness sneak stands; the fix is in the runtime guard, widened
  to one tick after the select for both the handheld and the calibrator
  (`now - 1`), which is what upstream's consuming select means at this pin.
  A genuine later clear still clears (slices 21/22 legs green in the final
  run). This changed the package bytes, so the ladder above (build 3, check,
  launcher build 2, and the final default leg) is the guard-fixed package.

The leg is `--headless`; no screenshot was taken and every claim is a parsed
`ctl`/`info` readout, stated here instead of a visual check.

### Ladder — 0.1.27 (the crystallized honey food item, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| gate (first) | jar re-read (item model/texture/lang, blacklist tag, the two MI recipes) + upstream `EIItems.java:102` re-read + pin `11cd443` item surfaces grepped fresh (content item template/components, food/consumable precedent, `WorldFluid` no-gas re-check) (`crystallizedhoney-0.1.27/gate.log`) | every part of the minimal subset expressible (item registration, food component nutrition 3, assets, lang/creative tab, generated row); MI production routes deferred coverage; blazing essence and steam stay `blocked(WorldFluid.gas)` |
| the slice's tests (RED) | `cargo test --offline crystallized` and `--offline the_table_holds` through forwarded slots (`BUILD_LOCAL` unset) with the crystallized tests and no implementation | exit 101, 3 failed (`a_crystallized_honey_run_takes_two_tin_cans_and_the_honey`, `the_table_holds_the_generated_canned_food_rows`, `the_table_holds_the_jars_two_water_recipes` count) (`crystallizedhoney-0.1.27/sdk-test-red.log`) |
| tests + lints + format | `cargo test --offline`, `cargo clippy --offline --all-targets -- -D warnings`, `cargo fmt --check` through forwarded slots (`BUILD_LOCAL` unset) | **232 passed** (was 231), 0 failed, clippy clean, fmt clean after fixing two new test lines to the fmt output and re-checking (`sdk-test.log`, `sdk-clippy.log`, `sdk-fmt.log`, `sdk-fmt2.log`) |
| generated tables | the five `tools/gen_*.py --check` generators | all exit 0 (66 canning rows; 122 compost; 279 brewery; 46 beacon potions; 67 furnace) (`crystallizedhoney-0.1.27/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the forwarded slot, twice in one lease (`BUILD_LOCAL` unset), the built file copied to the port root | **467,386 B**, SHA-256 `991143aa255585ecaa851d74aa3564b96051d7c00f28229de1de0ec1e64ec505`, 548 entries, no packed `Cargo.lock`, `LADDER:builds-identical` (`crystallizedhoney-0.1.27/sdk-build-check2.log`) |
| check + fits | `cargo horizon-mod check` and `fits … --build 11cd4438…` through the forwarded slot (`BUILD_LOCAL` unset, `HORIZON_SDK_BASE` exported) | exit 0: `extended_industrialization 0.1.27 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 467,386 bytes at the sha256 above; `11cd443  made for` (`crystallizedhoney-0.1.27/sdk-check-fits.log`) |
| dialect | `python3 ports/tools/check_261_dialect.py ports/extended_industrialization/extended_industrialization.hmod` | **54** recipe/loot files, every one in the 26.3 dialect (`crystallizedhoney-0.1.27/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1 package(s) verified**, exit 0 (`crystallizedhoney-0.1.27/sdk-verify-package.log`) |
| launcher build | forwarded first (`BUILD_LOCAL` unset): exit 10, the remote runner lacks ALSA/libudev dev files (`launcher-build-forwarded2.log`; a first attempt with a port-relative path failed exit 127, also logged); then `launcher-game.sh build extended_industrialization` through a scoped local slot (`BUILD_LOCAL=1`, that exact step only) | exit 0, `native-11cd443-e4f4bbc23b4d` with `0.1.27` (`launcher-build.log`) |
| in-game | launcher env exported, forwarded e2e first: exit 1, no horizon-ctl resolved on the remote (`forwarded-e2e-attempt.log`); then `BUILD_LOCAL=1 ../tools/build-slot.sh e2e --job EI-crystallizedhoney --port ports/extended_industrialization -- tools/e2e.sh` **from the port dir** (that exact step only) | **PASS** + `EXIT:0` (`e2e-0.1.27-default.log`); the crystallized leg is proved (quotes below), the manure, distilled, honey, steel-tier, canned-food and every earlier leg stay green in the same run, with the unmodded control in the same run |
| counterfactual | forwarded first: exit 1 on the same missing-ctl resolution (`forwarded-selftest-attempt.log`); then `SELFTEST=crystallizedhoney tools/e2e.sh` scoped local as above | `FAIL: SELFTEST: the crystallized-honey row gave extended_industrialization:canned_food x2, so the assertion is alive` + `EXIT:1` (`e2e-0.1.27-selftest-crystallizedhoney.log`) |

The crystallized lines quoted from `e2e-0.1.27-default.log`:

```
  item replace container.1 <- extended_industrialization:crystallized_honey: {"chat":["Replaced 1 slot(s) at 10, 100, 0 with [Crystallized Honey]"],"ok":true}
  crystallized wrong-container control after 40 ticks: extended_industrialization:electric_canning_machine at 10,100,0: 2000/32000 FE (200 EU), in: empty, out: empty, slots [0=minecraft:glass_bottle x2, 1=extended_industrialization:crystallized_honey x1, 2=empty, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/0, active none, t=807
  crystallized-honey run started: extended_industrialization:electric_canning_machine at 10,100,0: 1200/32000 FE (120 EU), in: empty, out: empty, slots [0=empty, 1=empty, 2=empty, 3=empty], progress 400/1000, 80 FE/t, efficiency 0/72, active extended_industrialization:canning_machine/generated/canned_food/extended_industrialization/crystallized_honey, t=824
  after the crystallized-honey run: extended_industrialization:electric_canning_machine at 10,100,0: 0/32000 FE (0 EU), in: empty, out: empty, slots [0=empty, 1=empty, 2=extended_industrialization:canned_food x2, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=873
  2 tin cans + 1 crystallized honey -> 2 canned food, both consumed, exactly 2,000 FE spent
```

The leg is `--headless`; no screenshot was taken and every claim is a parsed
`ctl`/`info` readout, stated here instead of a visual check. The item's
in-game eating was not exercised (the proved leg is its registration plus
the generated canning row).

### Ladder — 0.1.26 (the EI manure and acid bucket pairs, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| gate (first) | jar re-read (bucket model/texture/lang for the six fluids; no EI steam bucket) + pin `11cd443` surfaces re-grepped fresh (`declare_world_fluid`, `WorldFluid` fields — still no gas form) (`manureacids-0.1.26/gate.log`) | manure, composted manure, phosphoric acid, potassium chloride, potassium hydroxide and npk fertilizer expressible by `declare_world_fluid` — all six implemented; blazing essence and steam excluded `blocked(WorldFluid.gas)` (re-grepped decision) |
| the slice's tests (RED) | `cargo test --offline bucket` through the forwarded slot (`BUILD_LOCAL` unset) with the manure/acid tests and no implementation | exit 101, 3 failed (`a_manure_bucket_run_takes_1000_mb_and_the_bucket`, `the_table_holds_the_generated_vanilla_bucket_rows`, `honey_and_distilled_water_are_the_world_fluids_with_buckets`) (`manureacids-0.1.26/sdk-test-red.log`) |
| tests + lints + format | `cargo test --offline`, `cargo clippy --all-targets --offline -- -D warnings`, `cargo fmt --check` through forwarded slots (`BUILD_LOCAL` unset) | **231 passed** (was 230), 0 failed, clippy clean, fmt clean (one new test line fixed to the fmt output and re-checked clean) (`sdk-test.log`, `sdk-clippy.log`, `sdk-fmt.log`; re-run after the harness-whitelist fix: `sdk-test2.log`, `sdk-clippy2.log`) |
| generated tables | the five `tools/gen_*.py --check` generators from the port dir | all exit 0 (65 canning rows; 122 compost; 279 brewery; 46 beacon potions; 67 furnace) (`manureacids-0.1.26/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the forwarded slot, twice in one lease (`BUILD_LOCAL` unset), the built file copied to the port root | **465,594 B**, SHA-256 `26b4784eff13c3f4db83ab965962b7b3c9d33d7fe250624b4fe2756e3df8e04e`, 544 entries, no packed `Cargo.lock`, `LADDER:builds-identical` (`manureacids-0.1.26/sdk-build-check2.log`; the first build pair at 465,407 B was superseded by the harness-whitelist fix below) |
| check + fits | `cargo horizon-mod check` and `fits … --build 11cd4438…` through the forwarded slot (`BUILD_LOCAL` unset, `HORIZON_SDK_BASE` exported) | exit 0: `extended_industrialization 0.1.26 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 465,594 bytes at the sha256 above; `11cd443  made for` (`manureacids-0.1.26/sdk-check-fits.log`) |
| dialect | `python3 ports/tools/check_261_dialect.py ports/extended_industrialization/extended_industrialization.hmod` | **54** recipe/loot files, every one in the 26.3 dialect (`manureacids-0.1.26/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1 package(s) verified**, exit 0 (`manureacids-0.1.26/sdk-verify-package.log`) |
| launcher build | forwarded first (`BUILD_LOCAL` unset): exit 10, the remote runner lacks ALSA/libudev dev files (`launcher-build-forwarded.log`); then `ports/tools/launcher-game.sh build extended_industrialization` through a scoped local slot (`BUILD_LOCAL=1`, that exact step only) | exit 0, `native-11cd443-bc036c6ea71e` with `0.1.26` (`launcher-build.log`) |
| in-game (RED) | launcher env exported, forwarded e2e first: exit 1, no horizon-ctl resolved on the remote (`forwarded-e2e-attempt.log`); then `BUILD_LOCAL=1 ../tools/build-slot.sh e2e --job EI-manureacids --port ports/extended_industrialization -- tools/e2e.sh` from the port dir | **FAIL** + `EXIT:1`: the honey leg's blazing-essence wrong-fluid control was refused by the canning machine harness whitelist (water/honey/distilled/manure only), so its tank never took the fluid (`e2e-0.1.26-default-red-blazing.log`). Fix: the whitelist now accepts every declared bucket fluid (upstream's tank is generic); the package was rebuilt above. |
| in-game | same invocation, scoped local (that exact step only) | **PASS** + `EXIT:0` (`e2e-0.1.26-default.log`); the manure leg is proved (quotes below), the distilled, honey, steel-tier, canned-food and every earlier leg stay green in the same run, with the unmodded control in the same run |
| counterfactual | forwarded first: exit 1 on the same missing-ctl resolution (`forwarded-selftest-attempt.log`); then `SELFTEST=manureacids tools/e2e.sh` scoped local as above | `FAIL: SELFTEST: the manure bucket filling run gave extended_industrialization:manure_bucket x1, so the assertion is alive` + `EXIT:1` (`e2e-0.1.26-selftest-manureacids.log`) |

The manure lines quoted from `e2e-0.1.26-default.log`:

```
  manure insufficient-amount control after 40 ticks: extended_industrialization:electric_canning_machine at 8,100,0: 2000/32000 FE (200 EU), in: 999 mB of extended_industrialization:manure, out: empty, slots [0=minecraft:bucket x1, 1=empty, 2=empty, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/0, active none, t=1372
  manure bucket machine after the manure fill: extended_industrialization:electric_canning_machine at 9,100,0: 0/32000 FE (0 EU), in: 1000 mB of extended_industrialization:manure, out: empty, slots [0=empty, 1=empty, 2=empty, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/0, active none, t=1397
  after the manure bucket filling run: extended_industrialization:electric_canning_machine at 9,100,0: 0/32000 FE (0 EU), in: empty, out: empty, slots [0=empty, 1=empty, 2=extended_industrialization:manure_bucket x1, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=1449
  after the manure bucket emptying run: extended_industrialization:electric_canning_machine at 9,100,0: 0/32000 FE (0 EU), in: empty, out: 1000 mB of extended_industrialization:manure, slots [0=empty, 1=empty, 2=minecraft:bucket x1, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=1508
```

The leg is `--headless`; no screenshot was taken and every claim is a parsed
`ctl`/`info` readout, stated here instead of a visual check. The manure
bucket's in-world pour/pickup (the pin world-fluid bucket placing and
collecting the liquid block) was not exercised this slice.

### Ladder — 0.1.25 (the EI distilled water bucket pair, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| gate (first) | jar re-read (nine bucket item models/lang keys, `EIFluids.java:44-56` holders register block + bucket item) + pin `11cd443` surfaces read fresh (`declare_world_fluid`, `WorldFluid` fields, honey slice-25 precedent) (`bucketfluids-0.1.25/gate.log`) | every non-gas remaining fluid expressible by `declare_world_fluid` (distilled water implemented as the minimal subset; manure, composted manure and the four acid/fertilizer fluids expressible, deferred); blazing essence and steam excluded `blocked(WorldFluid.gas)` by explicit decision (no gas form, would flow as liquids) |
| the slice's tests (RED) | `cargo test --offline bucket` through the forwarded slot (`BUILD_LOCAL` unset) with the distilled bucket tests and no implementation | exit 101, 3 failed (`a_distilled_water_bucket_run_takes_1000_mb_and_the_bucket`, `the_table_holds_the_generated_vanilla_bucket_rows`, `honey_and_distilled_water_are_the_world_fluids_with_buckets`) (`bucketfluids-0.1.25/sdk-test-red.log`) |
| tests + lints + format | `cargo test --offline`, `cargo clippy --all-targets --offline -- -D warnings`, `cargo fmt --check` through forwarded slots (`BUILD_LOCAL` unset) | **230 passed** (was 229), 0 failed, clippy clean, fmt clean (the first fmt check flagged two new test lines; fixed and re-run clean) (`sdk-test.log`, `sdk-clippy.log`, `sdk-fmt.log`) |
| generated tables | the five `tools/gen_*.py --check` generators from the port dir | all exit 0 (53 canning rows; 122 compost; 279 brewery; 46 beacon potions; 67 furnace) (`bucketfluids-0.1.25/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the forwarded slot, twice in one lease (`BUILD_LOCAL` unset), the built file copied to the port root | **464,030 B**, SHA-256 `a4fcf148fd95eb83ebc607f0db02bd8e67819a711f58308f7ec64022cc005bb9`, 544 entries, no packed `Cargo.lock`, `LADDER:builds-identical` (`bucketfluids-0.1.25/sdk-build-check.log`) |
| check + fits | `cargo horizon-mod check` and `fits … --build 11cd4438…` through the forwarded slot (`BUILD_LOCAL` unset, `HORIZON_SDK_BASE` exported) | exit 0: `extended_industrialization 0.1.25 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 464,030 bytes at the sha256 above; `11cd443  made for` (`bucketfluids-0.1.25/sdk-check-fits.log`) |
| dialect | `python3 ports/tools/check_261_dialect.py ports/extended_industrialization/extended_industrialization.hmod` | **54** recipe/loot files, every one in the 26.3 dialect (`bucketfluids-0.1.25/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1 package(s) verified**, exit 0 (`bucketfluids-0.1.25/sdk-verify-package.log`) |
| launcher build | forwarded first (`BUILD_LOCAL` unset): exit 10, the remote runner lacks ALSA/libudev dev files (`launcher-build-forwarded.log`); then `ports/tools/launcher-game.sh build extended_industrialization` through a scoped local slot (`BUILD_LOCAL=1`, that exact step only) | exit 0, `native-11cd443-950013c0adb3` with `0.1.25` (`bucketfluids-0.1.25/launcher-build.log`) |
| in-game | launcher env exported, forwarded e2e first: exit 1, no horizon-ctl resolved for the launcher paths on the remote (`forwarded-e2e-attempt.log`); then `BUILD_LOCAL=1 ../tools/build-slot.sh e2e --job EI-bucketfluids --port ports/extended_industrialization -- tools/e2e.sh` **from the port dir** (that exact step only) | **PASS** + `EXIT:0` (`bucketfluids-0.1.25/e2e-0.1.25-default.log`); the distilled bucket leg is proved (quotes below), the honey, steel-tier, canned-food and every earlier leg stay green in the same run, with the unmodded control in the same run |
| counterfactual | forwarded first: exit 1 on the same missing-ctl resolution (`forwarded-selftest-attempt.log`); then `SELFTEST=bucketfluids tools/e2e.sh` scoped local as above | `FAIL: SELFTEST: the distilled water bucket filling run gave extended_industrialization:distilled_water_bucket x1, so the assertion is alive` + `EXIT:1` (`bucketfluids-0.1.25/e2e-0.1.25-selftest-bucketfluids.log`) |

The distilled lines quoted from `e2e-0.1.25-default.log`:

```
  distilled wrong-fluid bucket control after 40 ticks: extended_industrialization:electric_canning_machine at 6,100,0: 2000/32000 FE (200 EU), in: 1000 mB of extended_industrialization:manure, out: empty, slots [0=minecraft:bucket x1, 1=empty, 2=empty, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/0, active none, t=1165
  distilled bucket machine after the distilled fill: extended_industrialization:electric_canning_machine at 7,100,0: 0/32000 FE (0 EU), in: 1000 mB of extended_industrialization:distilled_water, out: empty, slots [0=empty, 1=empty, 2=empty, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/0, active none, t=1189
  after the distilled bucket filling run: extended_industrialization:electric_canning_machine at 7,100,0: 0/32000 FE (0 EU), in: empty, out: empty, slots [0=empty, 1=empty, 2=extended_industrialization:distilled_water_bucket x1, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=1241
  after the distilled bucket emptying run: extended_industrialization:electric_canning_machine at 7,100,0: 0/32000 FE (0 EU), in: empty, out: 1000 mB of extended_industrialization:distilled_water, slots [0=empty, 1=empty, 2=minecraft:bucket x1, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=1299
```

The leg is `--headless`; no screenshot was taken and every claim is a parsed
`ctl`/`info` readout, stated here instead of a visual check. The distilled
bucket's in-world pour/pickup (the pin world-fluid bucket placing and
collecting the liquid block) was not exercised this slice.

### Ladder — 0.1.24 (the EI honey bucket pair, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| gate (first) | jar census + upstream tag `1.16.5-1.21.1` at `f028c60c` (`EIFluids.java:44-56`, holders register block + bucket item :73-74) + MI jar steam bucket + pin `11cd443` surfaces (`declare_world_fluid`, `WorldFluid.bucket`, `FluidLook::world_block/world_bucket`, pin `world_fluid_tests`, theurgy precedent) (`buckets-0.1.24/gate.log`) | bucket item for a declared fluid expressible for every deviation-44 fluid (honey implemented as the minimal subset; the rest expressible, deferred; blazing essence and steam with the no-gas-form caveat); no `blocked(<symbol>)` |
| the slice's tests (RED) | `cargo test --offline bucket` through the forwarded slot (`BUILD_LOCAL` unset) with the honey bucket tests and no implementation | exit 101, 2 failed (`a_honey_bucket_run_takes_1000_mb_and_the_bucket`, `the_table_holds_the_generated_vanilla_bucket_rows`) (`buckets-0.1.24/sdk-test-red.log`) |
| tests + lints + format | `cargo fmt --check`, `cargo clippy --all-targets --offline -- -D warnings`, `cargo test --offline` through forwarded slots (`BUILD_LOCAL` unset) | **229 passed** (was 227: +1 runtime run test, +1 support world-fluid test; the generated-rows count assertion moved 49 -> 51 rows), 0 failed, clippy clean, fmt clean (`sdk-test.log`, `sdk-clippy.log`, `sdk-fmt.log`) |
| generated tables | the five `tools/gen_*.py --check` generators from the port dir | all exit 0 (51 canning rows; 122 compost; 279 brewery; 46 beacon potions; 67 furnace) (`buckets-0.1.24/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the forwarded slot, twice in one lease (`BUILD_LOCAL` unset), the built file copied to the port root | **463,534 B**, SHA-256 `f1b1b754808bfc662ee4fbe75cdb02cc51ee5f49db94ccb24a0acfe56ff1eca4`, `LADDER:builds-identical` (`buckets-0.1.24/sdk-build-check.log`) |
| check + fits | `cargo horizon-mod check` and `fits … --build 11cd4438…` through the forwarded slot (`BUILD_LOCAL` unset, `HORIZON_SDK_BASE` exported) | exit 0: `extended_industrialization 0.1.24 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 463,534 bytes at the sha256 above; `11cd443  made for` (`buckets-0.1.24/sdk-check-fits.log`) |
| dialect | `python3 ports/tools/check_261_dialect.py ports/extended_industrialization/extended_industrialization.hmod` | **54** recipe/loot files, every one in the 26.3 dialect (`buckets-0.1.24/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1 package(s) verified**, exit 0 (`buckets-0.1.24/sdk-verify-package.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` through a scoped local slot (`BUILD_LOCAL=1`, the launcher-path leg only; every compile step above forwarded with it unset) | exit 0, `native-11cd443-618830f49215` with `0.1.24` (`buckets-0.1.24/launcher-build.log`) |
| in-game | launcher env exported (`launcher-game.sh env`), then `../tools/build-slot.sh e2e --job EI-buckets --port ports/extended_industrialization -- tools/e2e.sh` **from the port dir** with `BUILD_LOCAL=1` (scoped launcher-path slot, as slices 14-24) | **PASS** + `EXIT:0` (`buckets-0.1.24/e2e-0.1.24-default.log`); the bucket leg is proved (quotes below) and the steel-tier, canned-food and every earlier leg stay green in the same run, with the unmodded control in the same run |
| counterfactual | `SELFTEST=bucket tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the honey bucket filling run gave extended_industrialization:honey_bucket x1, so the assertion is alive` + `EXIT:1` (`buckets-0.1.24/e2e-0.1.24-selftest-bucket.log`) |

The bucket lines quoted from `e2e-0.1.24-default.log`:

```
  wrong-fluid bucket control after 40 ticks: extended_industrialization:electric_canning_machine at 5,100,0: 2000/32000 FE (200 EU), in: 1000 mB of extended_industrialization:distilled_water, out: empty, slots [0=minecraft:bucket x1, 1=empty, 2=empty, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/0, active none, t=959
  bucket machine after the honey fill: extended_industrialization:electric_canning_machine at 4,100,0: 0/32000 FE (0 EU), in: 1000 mB of extended_industrialization:honey, out: empty, slots [0=empty, 1=empty, 2=empty, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/0, active none, t=984
  after the honey bucket filling run: extended_industrialization:electric_canning_machine at 4,100,0: 0/32000 FE (0 EU), in: empty, out: empty, slots [0=empty, 1=empty, 2=extended_industrialization:honey_bucket x1, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=1037
  after the honey bucket emptying run: extended_industrialization:electric_canning_machine at 4,100,0: 0/32000 FE (0 EU), in: empty, out: 1000 mB of extended_industrialization:honey, slots [0=empty, 1=empty, 2=minecraft:bucket x1, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=1096
```

The leg is `--headless`; no screenshot was taken and every claim is a parsed
`ctl`/`info` readout, stated here instead of a visual check. The honey
bucket's in-world pour/pickup (the pin world-fluid bucket placing and
collecting the liquid block) was not exercised this slice.

### Ladder — 0.1.22 (the canning machine's generated families, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| census (gate first) | jar + upstream tag `1.16.5-1.21.1` generation rule re-derived over this package's registrations and the prepared vanilla 26.3 items/fluids (`canning-0.1.22/census-verdicts.log`, with `census-raw.log`/`census-rows.log`/`census-package.log`) | carry 45 canned-food rows (44 vanilla foods + the mulch) and the water/lava bucket fill+empty pairs (49 rows); `blocked(extended_industrialization:crystallized_honey)`, the nine EI fluids' and the steam bucket pairs `blocked(extended_industrialization:<fluid>_bucket)`, other mods' foods/fluids as a class, and the steel canning tier (deviation 44) |
| the slice's tests (RED) | `cargo test --offline` through the forwarded slot with the generated-row tests and no implementation | 219 passed, **4 failed** (`a_canned_food_run_takes_the_tin_cans_and_the_food`, `a_bucket_filling_run_takes_1000_mb_and_the_bucket`, `the_table_holds_the_generated_canned_food_rows`, `the_table_holds_the_generated_vanilla_bucket_rows`) (`canning-0.1.22/sdk-test-red.log`) |
| tests + lints + format | `cargo fmt --check`, `cargo clippy --all-targets --offline -- -D warnings`, `cargo test --offline` in one forwarded slot lease (`BUILD_LOCAL` unset) | **223 passed** (was 219), 0 failed, clippy clean, `LADDER:fmt-ok`/`LADDER:clippy-ok`/`LADDER:test-ok` (`canning-0.1.22/sdk-ladder.log`) |
| generated tables | `tools/gen_canning_recipes.py --check` with the composter, brewery, beacon-potion and furnace generators (from the port dir) | all exit 0 (49 canning rows; 122 compost; 279 brewery; 46 beacon potions; 67 furnace) (`canning-0.1.22/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the forwarded slot, twice in one lease (`BUILD_LOCAL` unset) | **456,258 B**, SHA-256 `203aeaabde05f27e5f06e9f07f6053e7ca68eea4ac3f2556e2f8298aee1cb503`, `LADDER:builds-identical` (`canning-0.1.22/sdk-build-check.log`) |
| check | `cargo horizon-mod check extended_industrialization.hmod` (same log) | exit 0 for the check itself: `extended_industrialization 0.1.22 (native-mod, format native-1/11cd4438/…, for 26.3)`, 456,258 bytes at the sha256 above |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, `LADDER:fits-ok`, exit 0 (`canning-0.1.22/sdk-fits.log`; the fits attempt inside `sdk-build-check.log` without `--build` failed on the remote channel path and is superseded by this log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **53** recipe/loot files, every one in the 26.3 dialect (`canning-0.1.22/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1 package(s) verified**, exit 0 (`canning-0.1.22/sdk-verify-package.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` through a scoped local slot (`BUILD_LOCAL=1`, the launcher-path leg; every compile step above forwarded with it unset) | exit 0, `native-11cd443-643e2a7b172f` (`canning-0.1.22/launcher-build.log`) |
| in-game | launcher env exported (`launcher-game.sh env`), then `../tools/build-slot.sh e2e --job EI-canning --port ports/extended_industrialization -- tools/e2e.sh` **from the port dir** with `BUILD_LOCAL=1` (scoped launcher-path slot, as in 0.1.3–0.1.21: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths) | **PASS** + `EXIT:0` (`canning-0.1.22/e2e-0.1.22-default.log`); the generated canned-food row is proved (quotes below), and the tesla handheld, calibrator and lethal legs and every earlier leg stay green in the same run, with the unmodded control (`CONTROL_GAME` from the launcher env) in the same run |
| counterfactual | `SELFTEST=canned tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the canned-food row gave extended_industrialization:canned_food x2, so the assertion is alive` + `EXIT:1` (`canning-0.1.22/e2e-0.1.22-selftest-canned.log`) |

The canned lines quoted from `e2e-0.1.22-default.log`:

```
  wrong-container control after 40 ticks: … at 2,100,0: 2000/32000 FE (200 EU), …, slots [0=minecraft:glass_bottle x2, 1=minecraft:apple x1, 2=empty, 3=empty], …, active none, …
  canned-food run started: … at 2,100,0: 1200/32000 FE (120 EU), …, slots [0=empty, 1=empty, 2=empty, 3=empty], …, active extended_industrialization:canning_machine/generated/canned_food/minecraft/apple, …
  after the canned-food run: … at 2,100,0: 0/32000 FE (0 EU), …, slots [0=empty, 1=empty, 2=extended_industrialization:canned_food x2, 3=empty], …
  2 tin cans + 1 apple -> 2 canned food, both consumed, exactly 2,000 FE spent
```

Red legs, all measured before fixing and kept: the first e2e attempt of the
previous agent exited 127 from the campaign root (relative `tools/e2e.sh`
beside the wrong cwd — stated in the respawn brief, not re-kept as a log);
`e2e-0.1.22-default-red-env.log` — the launcher env was not exported, so the
script stopped at `missing GAME` (fixed by exporting
`launcher-game.sh env` before the slot call); and
`e2e-0.1.22-default-red-feederrace.log` — the canned leg passed in that run,
but the slice-20 feeder's full-player control then failed: the harness
charged the feeder (2,560 FE) while the player's food was still 12, a feeder
tick spent it before `setfood 20` landed, and the readout read
`food 20` with `0/655360 FE`. The runtime rule is unchanged
(`feeder_should_feed(20, …)` is false, unit-tested); the harness now sets
food 20 **before** charging, with the assertion unchanged (charge and the
two canned food held for 45 ticks at food 20). This is a harness-only
change: the package bytes and sha256 above are unchanged. The leg is
`--headless`; no screenshot was taken and every claim is a parsed
`ctl`/`info` readout.

### Ladder — 0.1.21 (the tesla handheld and player receivers, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the forwarded slot with the five handheld/player tests and no implementation | compile failed, exit 101, 17 errors (`TESLA_HANDHELD_RECEIVER_ID`/`TeslaPlayerTarget`/`tesla_player_charge`/`tesla_player_check` absent) (`teslahandheld-0.1.21/sdk-test-red.log`) |
| tests + lints + format | `cargo fmt --check`, `cargo clippy --all-targets --offline -- -D warnings`, `cargo test --offline` in one forwarded slot lease (fmt fixes applied with a scoped local `cargo fmt`, the slot fmt-apply having run at the campaign root and been redone in the port dir; every compile forwarded with `BUILD_LOCAL` unset) | **219 passed** (was 214), 0 failed, clippy exit 0, fmt-check exit 0 (`teslahandheld-0.1.21/sdk-ladder.log`) |
| generated tables | `tools/gen_beacon_potions.py --check`, `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_furnace_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (46 beacon potions; 279 brewery; 122 compost; 67 furnace; eight casing plates) (`teslahandheld-0.1.21/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the forwarded slot, twice in one lease with `check`/`fits` | **453,504 B**, SHA-256 `5d21bd141bafd58f233a3bb80a7055fa4f4579548c0afcea7788ea569cc49d31`, 538 entries, no packed `Cargo.lock`; the two builds `cmp` identical (`teslahandheld-0.1.21/sdk-build-check.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.21 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 453,504 B (same log) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **53** recipe/loot files, every one in the 26.3 dialect (`teslahandheld-0.1.21/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1**, exit 0 (`teslahandheld-0.1.21/sdk-verify-package.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` through a scoped local slot (`BUILD_LOCAL=1`, the launcher-path leg; every compile step above forwarded with it unset) | exit 0, `native-11cd443-750572eec0df` (`teslahandheld-0.1.21/launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped launcher-path slot, as in 0.1.3-0.1.20) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`teslahandheld-0.1.21/e2e-0.1.21-default.log`); the calibrator, lethal, steamfeeder, nano suit, transformer, chest, tesla, chainer, beacon, processing-array, farmer, large-furnace, waste, composter, brewery, extractor, honey and distilled legs stay green in the same run |
| counterfactual | `SELFTEST=teslahandheld tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the carrier took the tower's whole 15360 FE fair share into its flat drill, spending the tower store to 0, so the assertion is alive` + `EXIT:1` (`teslahandheld-0.1.21/e2e-0.1.21-selftest-teslahandheld.log`) |

The handheld lines quoted from `e2e-0.1.21-default.log`:

```
  tower with its carrier selected: …:tesla_tower at 90,100,20: 0/192000 FE (0 EU), formed yes, shape 0, …, receivers 1, …
  drill held after the carrier cycle: …:electric_mining_drill held: 15360/98304000 FE (1536 EU), …
  block receiver after the carrier cycle: …:tesla_receiver at 90,100,34: 0/192000 FE (0 EU), lv, link no_link, transmitter -, …
  one handheld cycle parsed exact (tower 16000 -> 0, carrier's drill 0 -> 15360 FE)
  the unlinked carrier stayed flat (drill 0 FE, tower below its 16000 fill by drain alone)
  the out-of-range carrier stayed flat (drill 0 FE, tower below its 16000 fill by drain alone)
```

Red legs, all measured before fixing and kept: `e2e-0.1.21-default-red-select.log`
and `-red-select2.log` — plain and `--sneak` interacts from the spot above
the tower base did not dispatch the use (fixed with the calibrator's proven
key-shift-down + interact sequence at the same spot; the `probe-aim.log` and
`probe-select.log` runs on a coil then showed plain dispatch working on an
unoccluded block, and `…-red-helper.log` — the poll loop called `tool_fe_of`
before its definition executed (the cycle itself parsed exact in that log:
drill 15360, tower spent), fixed by defining the parser beside the tesla
parsers; `…-red-drain.log` — the drain-only controls asserted the tower's
remainder after one tick, but the tower pays its drain every tick (fixed to
drill-flat plus drain-paid). The leg is `--headless`; no screenshot was
taken; every claim is a parsed `ctl`/`info` readout.

### Ladder — 0.1.20 (the tesla calibrator and lethal coil, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the forwarded slot with the calibrator link tests and no implementation | compile failed, exit 101, 14 errors (`tesla_network_key`/`TESLA_CALIBRATOR_ID`/link field absent) (`teslacalibrator-0.1.20/sdk-test-red.log`); the lethal tests likewise, 12 errors (`sdk-test-red-lethal.log`) |
| tests + lints + format | `cargo fmt --check`, `cargo test --offline`, `cargo clippy --all-targets --offline -- -D warnings` through forwarded slots (fmt fixes applied with scoped local `cargo fmt` slots, `BUILD_LOCAL=1`; every compile forwarded with it unset) | **214 passed** (was 210), 0 failed, clippy exit 0, fmt-check exit 0 (`teslacalibrator-0.1.20/sdk-test.log`, `sdk-clippy.log`, `sdk-fmt.log`) |
| generated tables | `tools/gen_beacon_potions.py --check`, `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_furnace_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (46 beacon potions; 279 brewery; 122 compost; 67 furnace; eight casing plates) (`teslacalibrator-0.1.20/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the forwarded slot, twice | **447,621 B**, SHA-256 `ce40f9f1ccd5ec9427354ba127fbb9f0ea41b0138028f17ec6ae0d197a4cfe78`, 535 entries, no packed `Cargo.lock`; the two builds `cmp` identical (`teslacalibrator-0.1.20/sdk-build.log`, `sdk-build2.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.20 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 447,621 B (`teslacalibrator-0.1.20/sdk-check-fits.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **53** recipe/loot files, every one in the 26.3 dialect (`teslacalibrator-0.1.20/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1**, exit 0 (`teslacalibrator-0.1.20/sdk-verify-package.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` through a scoped local slot (`BUILD_LOCAL=1`, the launcher-path leg; every compile step above forwarded with it unset) | exit 0, `native-11cd443-add2fcc5b639` (`teslacalibrator-0.1.20/launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped launcher-path slot, as in 0.1.3-0.1.19) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`teslacalibrator-0.1.20/e2e-0.1.20-default.log`); the steamfeeder, nano suit, transformer, chest, chainer, beacon, processing-array, farmer, large-furnace, waste, composter, brewery, extractor, honey and distilled legs stay green in the same run |
| counterfactuals | `SELFTEST=tesla tools/e2e.sh` and `SELFTEST=lethal tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the copper tower paid 640 FE of drain and transmitted exactly 15360 FE to the linked receiver, spending to 0, so the assertion is alive` + `EXIT:1` (`e2e-0.1.20-selftest-tesla.log`); `FAIL: SELFTEST: the lethal coil's first hit took exactly 2.0 health for exactly 40 FE, so the assertion is alive` + `EXIT:1` (`e2e-0.1.20-selftest-lethal.log`) |

The calibrator and lethal lines quoted from `e2e-0.1.20-default.log`:

```
  tower before any calibrator link: …:tesla_tower at 90,100,20: 0/192000 FE (0 EU), formed yes, shape 0, winding extended_industrialization:copper_tesla_winding, lv, range 32, drain 640 FE/t, transfer 15360 FE/t, receivers 0, …
  receiver before the link: …:tesla_receiver at 90,100,34: 0/192000 FE (0 EU), lv, link no_link, transmitter -, …
  receiver after the powered unlinked wait: …:tesla_receiver at 90,100,34: 0/192000 FE (0 EU), lv, link no_link, transmitter -, …
  the unlinked control stayed inert under power (receiver 0 FE, link no_link)
  tower with its receivers: …:tesla_tower at 90,100,20: 0/192000 FE (0 EU), formed yes, shape 0, …, receivers 1, …
  receiver info: …:tesla_receiver at 90,100,34: 0/192000 FE (0 EU), lv, link success, transmitter 90,100,20, …
  mv hatch info: …:mv_tesla_receiver_hatch at 86,100,34: 0/768000 FE (0 EU), mv, link mismatching_voltage, transmitter 90,100,20, …
  one cycle parsed exact (tower 16000 -> 0, receiver 0 -> 15360 FE, wrong-tier and far receivers inert)
  the coil paid 20 FE of drain and transmitted its 2560 FE/t limit (1,280 FE to its receiver)
  lethal coil fresh: …:lethal_tesla_coil at 240,100,20: 0/192000 FE (0 EU), lv, damage 2 every 20 ticks at 40 FE, players no, ticks 0, range 2, …
  first hit parsed exact (cow 10.0 -> 8.0, coil 120 -> 80 FE)
  second hit parsed exact (cow 8.0 -> 6.0, coil 80 -> 40 FE)
  unpowered control inert (cow still 6.0)
  out-of-box control untouched (10.0)
  player toggle parsed exact (off: 20.0 kept, on: 20.0 -> 18.0)
  break lethal_tesla_coil: {…, "drops":{"extended_industrialization:lethal_tesla_coil":1}, …}
```

Red legs, all measured before fixing and kept: `e2e-0.1.20-default-red-link.log` —
`ctl interact --sneak` does not set the shift-key input state the use hooks read, so the
select never fired (fixed with `ctl key shift down/up` around the interact);
`e2e-0.1.20-default-red-clear.log` — one click reaches both `use_on` and `use_item`, so
the sneak-clear undid the selection in the same tick (fixed with the
`ei_tesla_selected_at` same-tick guard); `e2e-0.1.20-default-probe1.log` — the damage
probe's `@e[...]` selector matched no entity (cow wandered; fixed with NoAI cows and a
player-relative selector, green in `e2e-0.1.20-default-probe2.log`: tesla type applied
10.0 to 9.0, matching the generic control);
`e2e-0.1.20-default-red-lethal.log` — fixed waits read the coil after the second hit had
already paid (fixed with poll loops on the parsed energy/health);
`e2e-0.1.20-default-red-lethal-player.log` and `…-player2.log` — a creative player is
invulnerable (survival for the toggle section) and the break held the calibrator, not the
pickaxe replaced into hotbar.0 (selected explicitly). The leg is `--headless`; no
screenshot was taken; every claim is a parsed `ctl`/`info` readout.

### Ladder — 0.1.18 (the nano suit and electric tools, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the eight tool/suit runtime tests and no implementation | compile failed, exit 101, 108 errors (`tool_of`/`suit_of`/`stripped_id` not found) (`nanosuit-0.1.18/sdk-test-red.log`) |
| tests + lints + format | `cargo fmt --check`, `cargo test --offline`, `cargo clippy --all-targets --offline -- -D warnings` through forwarded slots (fmt fixes applied through a scoped local slot, `BUILD_LOCAL=1`; every compile forwarded with it unset) | **208 passed** (was 199), 0 failed, clippy exit 0, fmt-check exit 0 (`nanosuit-0.1.18/sdk-ladder.log`, `sdk-clippy.log`, `sdk-fmt.log`) |
| generated tables | `tools/gen_beacon_potions.py --check`, `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_furnace_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (46 beacon potions; 279 brewery; 122 compost; 67 furnace; eight casing plates) (`nanosuit-0.1.18/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the slot (forwarded; `BUILD_LOCAL` unset), twice | **415,769 B**, SHA-256 `4eb30f695150a32e6a50f1a123ea2b42f0bbb4bc573a49e7950c25141c271182`, 500 entries, no packed `Cargo.lock`; the two builds `cmp` identical (`nanosuit-0.1.18/sdk-build.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.18 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 415,769 B (`nanosuit-0.1.18/sdk-check-fits.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **52** recipe/loot files, every one in the 26.3 dialect (`nanosuit-0.1.18/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1**, exit 0 (`nanosuit-0.1.18/sdk-verify-package.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` through a scoped local slot (`BUILD_LOCAL=1`, the launcher-path leg; every compile step above forwarded with it unset) | exit 0, `native-11cd443-689be74ed19d` (`nanosuit-0.1.18/launcher-build.log`; first attempt refused while another native build ran, as slice 16 recorded) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped launcher-path slot, as in 0.1.3-0.1.17) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`nanosuit-0.1.18/e2e-0.1.18-default.log`); the transformer, chest, tesla, chainer, beacon, processing-array, farmer, large-furnace, waste, composter, brewery, extractor, honey and distilled legs stay green in the same run, and the unmodded control answers `Unknown block type` for the transformer |
| counterfactual | `SELFTEST=nanosuit tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the charged drill mined for exactly 20480 FE spent, so the assertion is alive` + `EXIT:1` (`nanosuit-0.1.18/e2e-0.1.18-selftest-nanosuit.log`) |

The nanosuit lines quoted from `e2e-0.1.18-default.log`:

```
  drill held charged: …:electric_mining_drill held: 40960/98304000 FE (4096 EU), mode silk_touch, speed 10, area off, t=8449
  toolset: Tool mode set to fortune.
  break diamond_ore with the charged drill: {"block":"minecraft:air",…,"drops":{"minecraft:diamond":1},…,"held":{"components":"{\"minecraft:custom_data\":{ei_mode:\"fortune\",horizon_energy:20480}}",…},…}
  drill held after the mine: … held: 20480/98304000 FE (2048 EU), mode fortune, speed 10, area off, t=8498
  charged drill mined diamond ore for exactly 20480 FE spent (40960 -> 20480), diamond dropped
  break diamond_ore with the flat drill (10s): {"block":"minecraft:diamond_ore","error":"timed out before the block broke",…}
  flat drill mined inert: ore unbroken at speed 0, 0 FE spent
  chainsaw use on oak_log: block(176,100,20) = minecraft:stripped_oak_log
  charged chainsaw stripped oak_log for exactly 20480 FE spent
  attack the cow with the charged drill: {"alive":true,"health":2.0,"health_before":10.0,"hit":true,…}
  one landed hit spent exactly 20480 FE (61440 -> 40960)
  player effects (charged nano helmet worn): {"effects":{"active":[{"amplifier":0,"duration":2147483610,"id":"night_vision"}],…},…}
  suit worn charged: head: …:nano_helmet 39360/12288000 FE, ability night_vision, on yes, protection 6 armor; …
  worn charged helmet granted night vision and drained (40960 -> 39360 FE)
  suit worn flat: head: …:nano_helmet 0/12288000 FE, ability night_vision, on yes, protection none flat; …
  flat worn helmet granted nothing and read protection none flat
```

Three harness defects the first legs found, all in `tools/e2e.sh` (not the port):
a creative break drops nothing whatever the tool, so the mine legs run in
survival (`e2e-0.1.18-default-red-creative.log`: FE spent exactly, drops `{}`);
the drill's default silk-touch mode drops the ore block itself, so the leg
sets fortune through `toolset` first (`e2e-0.1.18-default-red-silk.log`); and
the hurt/flat reads first matched stale chat lines, so they grep unique
amounts (`61440 -> 40960`, `protection none flat`) — plus the leg clears the
inventory and restores creative at its end so the loot section's
empty-hand `select 1` invariant holds (`e2e-0.1.18-default-red-loot.log`).
The leg is `--headless`; no screenshot oracle exists for this port, and every
claim is a parsed `ctl` readout.

### Ladder — 0.1.17 (the universal transformer, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the transformer runtime tests, the declaration/NBT tests and no implementation | compile failed, exit 101, 36 errors (`TransformerConfig`/`transformer_battery`/`TRANSFORMER_ID` not found) (`transformer-0.1.17/sdk-test-red.log`) |
| tests + lints + format | `cargo fmt --check && cargo test --offline && cargo clippy --all-targets --offline -- -D warnings` through forwarded slots (fmt fixes applied through scoped local slots, `BUILD_LOCAL=1`; every compile forwarded with it unset) | **199 passed** (was 190), 0 failed, clippy exit 0, `FMT_CHECK_EXIT:0` (`transformer-0.1.17/sdk-ladder.log`; the first compile iteration's host-borrow error in the tick was fixed by scoping the neighbour read before the insert) |
| generated tables | `tools/gen_beacon_potions.py --check`, `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_furnace_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (46 beacon potions; 279 brewery; 122 compost; 67 furnace; eight casing plates) (`transformer-0.1.17/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the slot (forwarded; `BUILD_LOCAL` unset), twice | **358,349 B**, SHA-256 `55645da7cdd37ed773a2ca68a3a5e8acabae0792cd55fe36381084317b5bc788`, 427 entries, no packed `Cargo.lock`; the two builds `cmp` identical (`transformer-0.1.17/sdk-build.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.17 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 358,349 B (`transformer-0.1.17/sdk-check-fits.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **52** recipe/loot files, every one in the 26.3 dialect (`transformer-0.1.17/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1**, exit 0 (`transformer-0.1.17/sdk-verify-package.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` through a scoped local slot (`BUILD_LOCAL=1`, the launcher-path leg; every compile step above forwarded with it unset) | exit 0, `native-11cd443-5b06307e32fd` (`transformer-0.1.17/launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped launcher-path slot, as in 0.1.3-0.1.16) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`transformer-0.1.17/e2e-0.1.17-default.log`); the chest, tesla, chainer, beacon, processing-array, farmer, large-furnace, waste, composter, brewery, extractor, honey-canning and distilled legs stay green in the same run, and the unmodded control answers `Unknown block type` for the transformer |
| counterfactual | `SELFTEST=transformer tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the LV transformer drained 25600 FE into the west LV receiver, so the assertion is alive` + `EXIT:1` (`transformer-0.1.17/e2e-0.1.17-selftest-transformer.log`) |

The transformer lines quoted from `e2e-0.1.17-default.log`:

```
  transformer A info: …:universal_transformer at 157,100,20: 0/64000 FE (0 EU), from lv to lv, output north, step-down, t=8307
  energypush: Inserted 25600 FE through the south face.
  transformer A after the ticks: …: 0/64000 FE (0 EU), …
  west LV receiver: …:tesla_receiver at 156,100,20: 25600/192000 FE (2560 EU), lv, …
  east MV hatch: …:mv_tesla_receiver_hatch at 158,100,20: 0/768000 FE (0 EU), mv, …
  north LV receiver (output face): …:tesla_receiver at 157,100,19: 0/192000 FE (0 EU), lv, …
  LV->LV exact: 25600 FE in through the capability, 25600 FE out west, 0 east (wrong tier), 0 north (output face)
  transformer sv refusal: Superconductor transformer pairs overflow the declared FE buffer; nothing was changed.
  transformer: Transformer set to lv -> mv, output west.
  transformer B info: …:universal_transformer at 161,100,20: 0/256000 FE (0 EU), from lv to mv, output west, step-up, t=8373
  west MV hatch (output face): …:mv_tesla_receiver_hatch at 160,100,20: 25600/768000 FE (2560 EU), mv, …
  east MV hatch (right tier, wrong face): …: 0/768000 FE (0 EU), mv, …
  LV->MV exact: 25600 FE in, 25600 FE out the west output face, 0 east (wrong face), 0 north (wrong tier)
  break universal_transformer at 157,100,20: {"block":"minecraft:air",…,"drops":{"extended_industrialization:universal_transformer":1},…}
```

The leg is headless; no screenshot was taken; every claim is a parsed
`ctl`/`info` readout. No red e2e leg was needed: the first default run
passed whole.

### Ladder — 0.1.16 (the large configurable chest, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the chest runtime tests, the chest declaration/NBT tests and no implementation | compile failed, exit 101, 63 errors (`ChestConfig`/`chest_container`/`CHEST_SLOTS` not found) (`chest-0.1.16/sdk-test-red.log`) |
| tests + lints + format | `cargo fmt --check && cargo test --offline && cargo clippy --all-targets --offline -- -D warnings` in one forwarded slot run (fmt fixes applied through scoped local slots, `BUILD_LOCAL=1`; every compile forwarded with it unset) | **190 passed** (was 181), 0 failed, clippy exit 0, `FMT_CHECK_EXIT:0` (`chest-0.1.16/sdk-ladder.log`; the first compile iterations are `sdk-test1.log`/`sdk-test2.log`, the clippy range-loop fix `sdk-ladder.log`'s predecessor run) |
| generated tables | `tools/gen_beacon_potions.py --check`, `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_furnace_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (46 beacon potions; 279 brewery; 122 compost; 67 furnace; eight casing plates) (`chest-0.1.16/sdk-generators.log`) |
| package | `cargo horizon-mod build` through the slot (forwarded; `BUILD_LOCAL` unset), twice | **349,224 B**, SHA-256 `412291bcebc33a06204b43f1e1d812a33c9fb4c5f5bba6cbb66e6424ca4cd474`, 419 entries, no packed `Cargo.lock`; the two builds `cmp` identical (`chest-0.1.16/sdk-build.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.16 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, 349,224 B (`chest-0.1.16/sdk-check-fits.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **51** recipe/loot files, every one in the 26.3 dialect (`chest-0.1.16/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1**, exit 0 (`chest-0.1.16/sdk-verify-package.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` through a scoped local slot (`BUILD_LOCAL=1`, the launcher-path leg; every compile step above forwarded with it unset) | exit 0, `native-11cd443-a973f76711fb` (`chest-0.1.16/launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped launcher-path slot, as in 0.1.3-0.1.15) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`chest-0.1.16/e2e-0.1.16-default.log`); the tesla, chainer, beacon, processing-array, farmer, large-furnace, waste, composter, brewery, extractor, honey-canning and distilled legs stay green in the same run, and the unmodded control answers `Unknown block type` for the chest |
| counterfactual | `SELFTEST=chest tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the configured east output auto-extracted 5 cobblestone from slot 0 into the neighbour's slot 0, so the assertion is alive` + `EXIT:1` (`chest-0.1.16/e2e-0.1.16-selftest-chest.log`) |

The chest lines quoted from `e2e-0.1.16-default.log`:

```
  chest info: …:large_configurable_chest at 145,100,20: filled 0/54, output north, extract no, insert_closed [], slots [0=empty, …, 53=empty], t=8146
  itemput: Inserted 5 of minecraft:cobblestone through the west face.
  source chest after the push: … filled 1/54, …, slots [0=minecraft:cobblestone x5, 1=empty, …], …
  target chest while extract is off: … filled 0/54, …
  the closed slot refused the capability insert (slot 0 empty, stack in slot 1)
  itemput into the all-closed chest: Inserted 0 of minecraft:cobblestone through the west face.
  chestout: Chest output set to east, extract yes.
  source chest after the east pushes: … filled 0/54, output east, extract yes, …, slots [0=empty, …], …
  target chest after the east pushes: … filled 1/54, …, slots [0=minecraft:cobblestone x5, …], …
  input -> storage -> output parsed exact (west push slot 0 x5, east tick emptied it, target slot 0 x5)
  itemtake: Extracted 5 of minecraft:cobblestone through the west face.
  break large_configurable_chest at 145,100,20: {"block":"minecraft:air",…,"drops":{"extended_industrialization:large_configurable_chest":1},…}
```

Five red legs, all harness defects, kept (the port was green throughout the
last four): an invocation error (`e2e-0.1.16-default-cwd-error.log`, `EXIT:127`)
ran `tools/e2e.sh` relative to the campaign root instead of
`bash ports/<mod>/tools/e2e.sh` (slice 13's known shape); the slot-53 parse
(`…-red-slot53.log`, FAIL + `EXIT:1`) — the first `chest_slot_of` used a sed
bracket expression this sed rejects, rewritten with bash parameter expansion;
the item-word parse (`…-red-itemword.log`) — the `<item:word>` argument parser
stops at `:` (`Expected whitespace to end one argument`), so the leg passes the
bare name `cobblestone`, which `itemput` namespaces itself; and two creeper
deaths (`…-red-creeper.log`, `…-red-creeper2.log`) — a spawned creeper killed
the player during the long survival breaks, fixed in the harness by
`gamerule spawn_mobs false` in `arena()` (summoned animals unaffected). The
leg is headless; no screenshot was taken; every claim is a parsed
`ctl`/`info` readout.

### Ladder — 0.1.14 (the machine chainer, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the chainer runtime tests, the chainer declaration test and no implementation | compile failed, exit 101, 80 errors (`Chainer`/`chainer_scan`/`chainer_battery` not found) (`chainer-0.1.14/sdk-test-red.log`) |
| tests + lints + format | `cargo fmt --check && cargo test --offline && cargo clippy --all-targets --offline -- -D warnings` in one forwarded slot run (fmt fixes applied through a scoped local slot, `BUILD_LOCAL=1`, as in 0.1.3-0.1.13; two further fmt/test-shape fixes from the forwarded ladder's own output) | **173 passed** (was 164), 0 failed, clippy exit 0, fmt exit 0 (`chainer-0.1.14/sdk-ladder.log`) |
| generated tables | `tools/gen_beacon_potions.py --check`, `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_furnace_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (46 beacon potions; 279 brewery; 122 compost; 67 furnace; seven casing plates) |
| package | `cargo horizon-mod build` through the slot (forwarded; `BUILD_LOCAL` unset), twice | **278,301 B**, SHA-256 `0632e349...8303`, 313 entries, no packed `Cargo.lock`; the two builds `cmp` identical (`chainer-0.1.14/sdk-build.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.14 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)` (`chainer-0.1.14/sdk-check-fits.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **37** recipe/loot files, every one in the 26.3 dialect, exit 0 (`chainer-0.1.14/sdk-dialect.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1**, exit 0 (`chainer-0.1.14/sdk-verify-package.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | exit 0, `native-11cd443-8a6bbe8f457c` (`chainer-0.1.14/launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths, as in 0.1.3-0.1.13; every compile step above forwarded with `BUILD_LOCAL` unset) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`chainer-0.1.14/e2e-0.1.14-default.log`); the beacon, processing-array, farmer, large-furnace, waste, composter, brewery, extractor, honey-canning and distilled legs stay green in the same run, and the unmodded control answers `Unknown block type` for the chainer and the relay |
| counterfactual | `SELFTEST=chainer tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the chainer forwarded one cycle's FE and the chained machine filled the bottle and spent to 0, so the assertion is alive` + `EXIT:1` (`chainer-0.1.14/e2e-0.1.14-selftest-chainer.log`) |

The chainer lines quoted from `e2e-0.1.14-default.log`:

```
  unlinked chainer after 45 ticks: … 2000/32000 FE (200 EU), facing east, links 0, relays 0, targets [-], fail -, 7680 FE/t, …
  unlinked target after 45 ticks: … 0/32000 FE (0 EU), in: 350 mB of minecraft:water, …, slots [0=minecraft:glass_bottle x1, 1=empty, 2=empty, 3=empty], …
  the unlinked control held its store and the target took nothing
  linked unpowered chainer after 45 ticks: … 0/32000 FE (0 EU), facing east, links 2, relays 1, targets [72,100,18], fail -, …
  linked unpowered target after 45 ticks: … slots [0=minecraft:glass_bottle x1, 1=empty, 2=empty, 3=empty], …
  the linked unpowered control spent and applied nothing
  chainer after the chained cycle: … 0/32000 FE (0 EU), facing east, links 2, relays 1, targets [72,100,18], fail -, …
  chained canning machine after the cycle: … 0/32000 FE (0 EU), in: empty, …, slots [0=empty, 1=empty, 2=minecraft:potion(minecraft:water) x1, 3=empty], …
  one cycle's FE spent to 0 through the chain and the filled bottle read back on the target (parsed chainer FE 2000 -> 0, target FE 0, slot 2 = minecraft:potion(minecraft:water) x1)
  break machine_chainer at 70,100,18: {"block":"minecraft:air",…,"drops":{"extended_industrialization:machine_chainer":1},…,"ticks":35}
  break machine_chainer_relay at 71,100,18: {"block":"minecraft:air",…,"drops":{"extended_industrialization:machine_chainer_relay":1},…,"ticks":35}
```

Two red legs, both harness defects, kept (the port was green throughout): the
first linked run read the target already filled (`e2e-0.1.14-default-red-order.log`,
FAIL + EXIT:1) — the still-charged chainer forwarded its 2,000 FE the moment the
relay linked it, before the harness's `energy 0` landed; the store is now emptied
while still unlinked. The second failed only at the loot break
(`e2e-0.1.14-default-red-tp.log`, FAIL + EXIT:1: the block 13.2 away, out of
reach) — `ctl tp` left the player at the previous site with the chunk unloaded, so
the break uses the vanilla console tp as slices 11-14's far breaks do. One earlier
invocation error (no log kept beyond the slot line) ran the e2e with the launcher
env evaluated from the wrong relative path from inside the port dir, so `CTL`
never reached the script. The leg is `--headless`; no screenshot exists, and every
claim is a parsed `ctl` readout.

### Ladder — 0.1.13 (the electric beacon, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the beacon runtime tests, the beacon declaration test and no implementation | compile failed, exit 101, 54 errors (`Beacon`/`beacon_shape`/`beacon_container` not found) (`beacon-0.1.13/sdk-test-red.log`) |
| tests + lints + format | `cargo fmt --check && cargo test --offline && cargo clippy --all-targets --offline -- -D warnings` in one forwarded slot run (fmt fixes applied through a scoped local slot, `BUILD_LOCAL=1`, as in 0.1.3–0.1.12; the generator learned rustfmt's whole-array expansion so `--check` holds after formatting) | **164 passed** (was 154), 0 failed, clippy exit 0, fmt exit 0 (`beacon-0.1.13/sdk-ladder-final.log`) |
| generated tables | `tools/gen_beacon_potions.py --check`, `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_furnace_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (46 beacon potions; 279 brewery; 122 compost; 67 furnace; seven casing plates) |
| package | `cargo horizon-mod build` through the slot (forwarded; `BUILD_LOCAL` unset), twice | **262,769 B**, SHA-256 `a0ed2633…c079c`, 295 entries, no packed `Cargo.lock`; the two builds `cmp` identical (`beacon-0.1.13/sdk-build-final2.log`; the first attempt, `sdk-build-final.log`, built fine and failed only on a `cp` to a remote `/tmp` path that does not exist there) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.13 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)` (`beacon-0.1.13/sdk-check-fits-final.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **35** recipe/loot files, every one in the 26.3 dialect, exit 0 |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1**, exit 0 |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | exit 0 (`beacon-0.1.13/launcher-build-final.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths, as in 0.1.3–0.1.12; every compile step above forwarded with `BUILD_LOCAL` unset) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`beacon-0.1.13/e2e-0.1.13-default.log`); the processing-array, farmer, large-furnace, waste, composter, brewery, extractor, honey-canning and distilled legs stay green in the same run, and the unmodded control answers `Unknown block type` for the beacon |
| counterfactual | `SELFTEST=beacon tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the beacon applied minecraft:speed to the player and its fill spent to 0, so the assertion is alive` + `EXIT:1` (`beacon-0.1.13/e2e-0.1.13-selftest-beacon.log`) |

Beacon lines quoted from `e2e-0.1.13-default.log`:

```
  mis-shaped beacon after 45 ticks: … 32000/32000 FE (3200 EU), formed no, shape -, beam yes, effects [none], remaining 0/0, …, slots [0=minecraft:potion(minecraft:swiftness) x1, 1=empty], …
  completed electric beacon under a stone: … 0/32000 FE (0 EU), formed yes, shape 0, beam no, …, range 30, …
  powered beam-blocked beacon after 45 ticks: … 32000/32000 FE (3200 EU), formed yes, shape 0, beam no, …, slots [0=minecraft:potion(minecraft:swiftness) x1, 1=empty], …
  unpowered beacon after 45 ticks: … 0/32000 FE (0 EU), formed yes, shape 0, beam yes, effects [minecraft:speed amp0], remaining 1800/1800, 2560 FE/t, range 30, slots [0=empty, 1=minecraft:glass_bottle x1], …
  the unpowered control spent and applied nothing
  player effects: {"effects":{"active":[{"amplifier":0,"duration":200,"id":"speed"}],"thrown":[]},"health":20.0}
  after the powered run: … 0/32000 FE (0 EU), …, effects [minecraft:speed amp0], remaining 1788/1800, …
  the applying fill spent to 0 and minecraft:speed read back on the player (parsed FE 32000 -> 0, slot 1 = minecraft:glass_bottle x1)
  player x after the out-of-range tp: 98.5
  the out-of-range control paid across a boundary and applied nothing
  break electric_beacon at 58,104,14: {"block":"minecraft:air",…,"drops":{"extended_industrialization:electric_beacon":1},…,"ticks":35}
```

Five red legs, all harness defects, kept (the port was green throughout the last
three): the first read the blocked-beam control after the completed shape had already
paid 32,000 FE with a clear beam (`e2e-0.1.13-default-red-beamorder.log`) — the stone
now goes in before the shape completes and the buffer is drained while mis-shaped; two
top-up forms phase-locked off the 80-tick boundary (a fixed period, then a `t=`-stepped
one, `…-red-phase.log` / `…-red-phase2.log`, remaining 1760/1800 both) — the buffer is
now kept filled until a boundary is paid; the applied effect survived a bare
`effect clear` into the out-of-range phase (`…-red-residual.log`, duration 212 → 145) —
the harness now polls until the effect list is empty; `ctl tp` left the player in range
(`…-red-tp.log`, speed re-applied at duration 141) — the console tp slice 11 measured,
with the parsed position asserted; and terrain grass stood in the break sight line
(`…-red-grass.log`). The leg is `--headless`; no screenshot exists, and every claim is a
parsed `ctl` readout.

### Ladder — 0.1.12 (the processing array, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the array runtime tests and no implementation | compile failed, exit 101, 71 errors (`ArrayFamily`/`array_shape`/`ArrayMachine` not found) (`processingarray-0.1.12/sdk-test-red.log`); the glue declaration test red the same way before `declare_array` (4 errors, `sdk-test-red-glue.log`) |
| tests | `build-slot.sh run --step test -- cargo test --offline` | **154 passed** (was 145), 0 failed, exit 0 (`processingarray-0.1.12/sdk-test-final.log`, rerun on the final tree after the respawn: the prior green run predated the clippy collapse fix and the fmt apply) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (`processingarray-0.1.12/sdk-clippy-final-rerun.log`, rerun on the final tree; the first run's `collapsible_if` is `sdk-clippy.log`) |
| format | `cargo fmt --check` (forwarded; fixes applied through a scoped local slot, `BUILD_LOCAL=1`, as in 0.1.3–0.1.11) | exit 0 (`processingarray-0.1.12/sdk-fmt-final.log`, `sdk-fmt-apply.log`) |
| generated tables | `tools/gen_furnace_recipes.py --check`, `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (67 furnace rows; 279 brewery; 122 compost; seven casing plates) (`processingarray-0.1.12/sdk-generators-final.log`) |
| package | `cargo horizon-mod build` through the slot (forwarded; `BUILD_LOCAL` unset), twice by the first agent and once more after the respawn | **248,607 B**, SHA-256 `c1899e18…96fa`, 288 entries, no packed `Cargo.lock`; the respawn build is `cmp`-identical to the delivered `.hmod` at the port root (`processingarray-0.1.12/sdk-build1.log`, `sdk-build2.log`, `sdk-build3-rerun.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.12 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)` (`processingarray-0.1.12/sdk-check-fits-final.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (`processingarray-0.1.12/sdk-fits-final.log`; the first agent's fits attempts failed on a missing file path, `sdk-check-fits.log`, and the leg was rerun after the respawn) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **34** recipe/loot files, every one in the 26.3 dialect, exit 0 (`processingarray-0.1.12/sdk-dialect-final.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1**, exit 0 |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | exit 0, `native-11cd443-5f549462dd28` (`processingarray-0.1.12/launcher-build-final.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths, as in 0.1.3–0.1.11; every compile step above forwarded with `BUILD_LOCAL` unset) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`processingarray-0.1.12/e2e-0.1.12-default-final.log`); the farmer, large-furnace, waste, composter, brewery, extractor, honey-canning and distilled legs stay green in the same run, and the unmodded control answers `Unknown block type` for the array |
| counterfactual | `SELFTEST=processing_array tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the processing array filled one glass bottle from 350 mB of water for exactly 2000 FE, so the assertion is alive` + `EXIT:1` (`processingarray-0.1.12/e2e-0.1.12-selftest-processing_array.log`) |

Array lines quoted from `e2e-0.1.12-default-final.log`:

```
  mis-shaped processing array after 45 ticks: … 2000/32000 FE (200 EU), formed no, shape -, machine extended_industrialization:electric_canning_machine x1, batch 0, in: 350 mB of minecraft:water, …, slots [0=minecraft:glass_bottle x1, …, 4=extended_industrialization:electric_canning_machine x1], …
  the mis-shaped control spent nothing, took nothing and ran nothing
  completed processing array: … 1040/32000 FE (104 EU), formed yes, shape 0, machine extended_industrialization:electric_canning_machine x1, batch 1, …, progress 480/1000, 80 FE/t, …, active extended_industrialization:canning_machine/filling/minecraft/water_bottle, …
  after the processing-array batch: … 0/32000 FE (0 EU), formed yes, shape 0, …, batch 1, …, slots […, 2=minecraft:potion(minecraft:water) x1, …], …
  one batch cycle's FE spent to 0 and 1 water bottle out (parsed FE 2000 -> 0, batch 1, slot 2 = minecraft:potion(minecraft:water) x1)
  processing array after the product was taken out: … slots […, 2=empty, …], …
  break processing_array at 52,104,14: {"block":"minecraft:air",…,"drops":{"extended_industrialization:electric_canning_machine":1,"extended_industrialization:processing_array":1},…,"ticks":35}
```

Two red legs, both harness defects, kept: the first default run read
`formed no` on the completed shape (`processingarray-0.1.12/e2e-0.1.12-default-red-pipe.log`,
FAIL + EXIT:1) — the scenario put the centre pipe casing at the controller's own cell
(52,104,14) instead of the back centre position (52,104,12) the south-facing rotation
maps template `(0,0,2)` to, so the shape legitimately never formed; one `setblock` in
`tools/e2e.sh` fixed it and the rerun is green (the runtime shape rule was unit-green
throughout). One earlier invocation error (`sdk-e2e-cwd-error.log`, EXIT:127) ran
`tools/e2e.sh` from the campaign root instead of the port dir, so the script path did
not resolve; no game leg ran. The leg is `--headless`; no screenshot exists, and every
claim is a parsed `ctl` readout.

### Ladder — 0.1.11 (the large furnace family, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the batch runtime tests and no implementation | compile failed, exit 101, 73 errors (`BatchTier`/`batch_shape`/`BatchMachine` not found) (`largefurnace-0.1.11/sdk-test-red.log`) |
| tests | `build-slot.sh run --step test -- cargo test --offline` | **145 passed** (was 137), 0 failed, exit 0 (`largefurnace-0.1.11/sdk-test-final3.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (after `div_ceil`, `largefurnace-0.1.11/sdk-clippy-final2.log`) |
| format | `cargo fmt --check` (forwarded; fixes applied through scoped local slots, `BUILD_LOCAL=1`, as in 0.1.3–0.1.10) | exit 0 (`largefurnace-0.1.11/sdk-fmt-final2.log`, `sdk-fmt-apply.log`, `sdk-fmt-apply2.log`) |
| generated tables | `tools/gen_furnace_recipes.py --check`, `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (67 furnace rows; 279 brewery; 122 compost; seven casing plates) |
| package | `cargo horizon-mod build` through the slot (forwarded; `BUILD_LOCAL` unset), twice | **228,648 B**, SHA-256 `215e3c31…67f8`, 266 entries, no packed `Cargo.lock`, the two builds `cmp` identical (`largefurnace-0.1.11/sdk-build3.log`, `sdk-build4.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.11 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)` (`largefurnace-0.1.11/sdk-check-fits-final.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **31** recipe/loot files, every one in the 26.3 dialect, exit 0 |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | exit 0, `native-11cd443-f36aeef2742b` (`largefurnace-0.1.11/launcher-build-final.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths, as in 0.1.3–0.1.10; every compile step above forwarded with `BUILD_LOCAL` unset) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`largefurnace-0.1.11/e2e-0.1.11-default-final.log`); the farmer, waste, composter, brewery, extractor, honey-canning and distilled legs stay green in the same run, and the unmodded control answers `Unknown block type` for all four controllers |
| counterfactual | `SELFTEST=large_furnace tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the steam furnace smelted 8 cobblestone for exactly 2400 mB of steam, so the assertion is alive` + `EXIT:1` (`largefurnace-0.1.11/e2e-0.1.11-selftest-large_furnace.log`) |

Batch-machine lines quoted from `e2e-0.1.11-default-final.log`:

```
  mis-shaped steam furnace after 45 ticks: … steam 2400/16000 mB …, formed no, shape -, batch 0, slots [0=minecraft:cobblestone x8, …], …
  completed steam furnace: … formed yes, shape 0, batch 8, …
  one batch cycle's steam spent to 0 and 8 stone out (parsed steam 2400 -> 0, batch 8, slot 2 = minecraft:stone x8)
  after the electric-furnace batch: … 0/32000 FE (0 EU), formed yes, shape 0, batch 6, slots […, 2=minecraft:stone x6, …], …
  one batch cycle's FE spent to 0 and 6 stone out (parsed FE 18000 -> 0, batch 6)
  kanthal electric furnace: … formed yes, shape 1, batch 8, …
  after the kanthal batch: … 0/32000 FE (0 EU), formed yes, shape 1, batch 8, slots […, 2=minecraft:stone x8, …], …
  after the electric-macerator batch: … 0/32000 FE (0 EU), formed yes, shape 0, batch 16, slots […, 2=minecraft:cobblestone x16, …], …
  one batch cycle's FE spent to 0 and 16 cobblestone out (parsed FE 24000 -> 0, batch 16)
  after the steam-macerator batch: … steam 0/16000 mB …, formed yes, shape 0, batch 8, slots […, 2=minecraft:cobblestone x8, …], …
  one batch cycle's steam spent to 0 and 8 cobblestone out (parsed steam 1200 -> 0, batch 8)
  break large_steam_furnace at 34,104,14: {"block":"minecraft:air",…,"drops":{"extended_industrialization:large_steam_furnace":1},…,"ticks":35}
```

One red leg only the game found, kept: the first default run read `batch 0` on the finished
steam furnace (`largefurnace-0.1.11/e2e-0.1.11-default-red-batch0.log`, FAIL + EXIT:1) — the
run itself was exact (steam 2400 → 0, 8 stone out, batch 8 mid-run), but the info readout
round-trips through saved state and `from_saved` zeroed the multiplier once no recipe was
active. It now keeps the last finished run's multiplier for the readout (the next start
always recalculates it), pinned by a round-trip assertion in
`the_steam_furnace_batches_eight_cobblestone_for_2400_mb_of_steam`. The leg is `--headless`;
no screenshot exists, and every claim is a parsed `ctl` readout.

### Ladder — 0.1.10 (the farmers, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the eleven farmer runtime tests and no implementation | compile failed, exit 101, 87 errors (`FarmerTier`/`farmer_shape`/`Farmer` not found) (`farmer-0.1.10/sdk-test-red.log`) |
| tests | `build-slot.sh run --step test -- cargo test --offline` | **137 passed** (was 125), 0 failed, exit 0 (`farmer-0.1.10/sdk-test-final.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (`farmer-0.1.10/sdk-clippy-final.log`) |
| format | `cargo fmt --check` (forwarded; the fmt fixes were applied through a scoped local slot, `BUILD_LOCAL=1`, as in 0.1.3–0.1.9 — the remote runner does not sync formatted sources back) | exit 0 (`farmer-0.1.10/sdk-fmt-final.log`, `sdk-fmt-apply.log`) |
| generated tables | `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (279 brewery rows; 122 compost rows; seven casing plates) |
| package | `cargo horizon-mod build` through the slot (forwarded; `BUILD_LOCAL` unset) | **188,818 B**, SHA-256 `694f2a28d8bdb51c4da99ecc4abb968dffb4e3269ac19ec170c2577a33c19520`, 202 entries, no packed `Cargo.lock` (`farmer-0.1.10/sdk-build-final.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.10 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, `188818 bytes, SHA-256 694f2a28…` (`farmer-0.1.10/sdk-check-fits-final.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **22** recipe/loot files, every one in the 26.3 dialect, exit 0 |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | exit 0, `native-11cd443-df77ae89e452` (`farmer-0.1.10/launcher-build-final.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths, as in 0.1.3–0.1.9; every compile step above forwarded with `BUILD_LOCAL` unset) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`farmer-0.1.10/e2e-0.1.10-default.log`); the waste, composter, brewery, extractor, honey-canning and distilled legs stay green in the same run |
| counterfactual | `SELFTEST=farmer tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the electric farmer harvested 2 sugar cane for exactly 320 EU spent, so the assertion is alive` + `EXIT:1` (`farmer-0.1.10/e2e-0.1.10-selftest-farmer.log`) |

Farmer lines quoted from `e2e-0.1.10-default.log`:

```
  formed electric farmer: … 0/32000 FE (0 EU), formed yes, shape 0, …, process 0/1200, slots [0=empty, 1=empty, 2=empty, 3=empty], …
  after the electric harvest run: … 0/32000 FE (0 EU), formed yes, …, process 5/1200, slots […, 2=minecraft:sugar_cane x2, 3=empty], …
  one cycle's store spent to 0 and 2 sugar cane out (parsed FE 3200 -> 0, slot 2 = minecraft:sugar_cane x2)
  electric farmer after planting: … 0/32000 FE (0 EU), …, process 10/1200, slots [0=empty, …], …
  mis-shaped steam farmer after 45 ticks: … steam 1280/16000 mB of extended_industrialization:steam, formed no, …, process 0/1200, …
  the mis-shaped control spent nothing, banked nothing and harvested nothing
  after the steam harvest run: … steam 0/16000 mB …, formed yes, …, process 40/1200, slots […, 2=minecraft:sugar_cane x2, …], …
  one cycle's steam spent to 0 and 2 sugar cane out (parsed steam 1280 -> 0, slot 2 = minecraft:sugar_cane x2)
  break electric_farmer at 14,104,14: {"block":"minecraft:air",…,"drops":{"extended_industrialization:electric_farmer":1},…,"ticks":35}
```

Four red legs only the game found, all kept: the farmer info line put `formed` before the FE
number, breaking the harness's existing `energy_of` parse (`e2e-0.1.10-default-red-energyformat.log`,
FAIL + EXIT:1 at the fresh-formed read — the port's format now puts the store first, as every
other machine's line does); a cactus column popped off dirt and off sand alike at this pin
(probed in a minimal launcher game, both readings `minecraft:air` within ticks), so the proof
crop is sugar cane beside water; wheat seeds rolled 3 where a fortune-0 reading expected 1
(`…-red-wheatseeds.log`, `3=minecraft:wheat_seeds x3`), so no random-count crop carries the
exact-cycle assertion; and the farmer breaks failed twice with the player 15.3 blocks out of
reach (`…-red-farmerbreak.log`, `…-red-farmerbreak2.log`) — `ctl tp` to the y=104 site left
the player at the waste collectors once that chunk had unloaded, so the breaks now use the
vanilla console tp onto a temporary stone. One further red was the pre-existing distilled
leg's wear-ratio assertion under slot load (`…-red-distilledflake.log`: watered 32, dry 49);
it passed on the rerun unchanged. The leg is `--headless`; no screenshot oracle exists for
this port, and every claim is a parsed `ctl` readout.

### Ladder — 0.1.9 (the waste collectors, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the waste runtime tests, the waste declaration test and no implementation | compile failed, exit 101, 32 errors (`WasteTier`/`waste_tanks` not found) (`waste-0.1.9/sdk-test-red.log`) |
| tests | `build-slot.sh run --step test -- cargo test --offline` | **125 passed** (was 115), 0 failed, exit 0 (`waste-0.1.9/sdk-test-final.log`; the first green run after the glue fix is `sdk-test.log`, same count) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (`waste-0.1.9/sdk-clippy-final.log`) |
| format | `cargo fmt --check` (forwarded; the fmt fixes were applied through a scoped local slot, `BUILD_LOCAL=1`, as in 0.1.3–0.1.8 — the remote runner does not sync formatted sources back) | exit 0 (`waste-0.1.9/sdk-fmt-final.log`, `sdk-fmt-apply.log`) |
| generated tables | `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | all exit 0 (279 brewery rows; 122 compost rows; seven casing plates) |
| package | `cargo horizon-mod build` through the slot (forwarded; `BUILD_LOCAL` unset) | **158,611 B**, SHA-256 `60065c403924a9c17a24cc7b2c3d8e830d37ab13f859dfca14ae82d66d90077e`, no packed `Cargo.lock` (`waste-0.1.9/sdk-build-final.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.9 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, `158611 bytes, SHA-256 60065c40…` (`waste-0.1.9/sdk-check-fits-final.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **16** recipe/loot files, every one in the 26.3 dialect, exit 0 |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | exit 0, `native-11cd443-737b34383d3e` (`waste-0.1.9/launcher-build-final.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths, as in 0.1.3–0.1.8; every compile step above forwarded with `BUILD_LOCAL` unset) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`waste-0.1.9/e2e-0.1.9-default.log`); the composter, brewery, extractor, honey-canning and distilled legs stay green in the same run |
| counterfactual | `SELFTEST=waste tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the electric waste collector harvested 2000 mB of manure for exactly 12000 FE spent, so the assertion is alive` + `EXIT:1` (`waste-0.1.9/e2e-0.1.9-selftest-waste.log`) |

Waste lines quoted from `e2e-0.1.9-default.log`:

```
  source-less electric waste collector after 40 powered ticks: … manure 0/32000 mB …, 12000/32000 FE (1200 EU), pumping 0/300, animals 0, active no, …
  after the electric pumping run: … manure 2000/32000 mB of extended_industrialization:manure, 0/32000 FE (0 EU), pumping 0/300, animals 1, …
  one animal over the electric collector gave 2000 mB of manure for exactly 12000 FE spent (parsed FE 12000 -> 0)
  fluiddrain: Extracted 2000 mB of extended_industrialization:manure from tank 0.
  steam-less steel waste collector after 40 ticks with a cow over it: … steam 0/16000 mB …, pumping 0/300, animals 1, …
  after the steel pumping run: … steam 0/16000 mB …, manure 1000/16000 mB …, pumping 0/300, animals 1, …
  steam tank: 600 -> 0 mB
  fluiddrain: Extracted 1000 mB of extended_industrialization:manure from tank 1.
  after the bronze pumping run: … steam 0/8000 mB …, manure 500/8000 mB …, pumping 0/300, animals 1, …
  one animal over the bronze collector gave 500 mB of manure for exactly 300 mB of steam spent (parsed steam 300 -> 0)
  fluiddrain: Extracted 500 mB of extended_industrialization:manure from tank 1.
  each waste collector's loot table dropped one of its own item
```

Two defects only the game legs found, both fixed here:

1. **`fluiddrain` did not recognise a waste collector** (a port glue defect, first leg
   `waste-0.1.9/e2e-0.1.9-default-red-fluiddrain.log`, `FAIL` + `EXIT:1` at 00:24: the
   harvested 2,000 mB sat in the tank, the store spent to 0, and `fluiddrain` answered "That
   block entity is not one of this mod's machines"). The drain commands' machine lists named
   every earlier machine but not the collectors; both `fluiddrain` (with the tier's manure
   tank index) and `drain` now recognise all three. This is the class-of-mistake lesson of
   the campaign applied in miniature: a new machine must join every command's list, and the
   e2e's capability drain is what proves it.
2. **The steel leg raced the dying control cow** (a harness defect, second leg
   `waste-0.1.9/e2e-0.1.9-default-red2-steelrace.log`): after `kill @e[type=minecraft:cow]`
   and a fixed `wait 6`, the cow still counted as an animal for a few ticks, banked 8 pumping
   ticks once the 600 mB of steam landed (`steam 584/16000, pumping 8/300, animals 1`), and
   the exact-cycle assertion failed. The leg now polls the readout until `animals 0` before
   filling; the port was never at fault. The leg is `--headless`; no screenshot oracle exists
   for this port, and every claim is a parsed `ctl` readout.

### Ladder — 0.1.8 (the brewery, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the six brewery runtime tests, the brewery declaration test and no implementation | compile failed, exit 101, 50 errors (`BreweryTier`/`brewery_tanks` not found) (`brewery-0.1.8/sdk-test-red.log`) |
| tests | `build-slot.sh run --step test -- cargo test --offline` | **115 passed** (was 108), 0 failed, exit 0 (`brewery-0.1.8/sdk-ladder-final.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` (same combined run) | exit 0, 0 warnings |
| format | `cargo fmt --check` (same combined run; the fixes were applied through a scoped local slot, `BUILD_LOCAL=1`, as in 0.1.3–0.1.7 — the remote runner does not sync formatted sources back, and the generator learned rustfmt's wrap rule so `--check` holds after formatting) | exit 0 |
| generated tables | `tools/gen_brewery_recipes.py --check`, `tools/gen_composter_recipes.py --check`, `tools/gen_casing.py --check` | all exit 0 (279 brewery rows; 122 compost rows; seven casing plates) |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | **144,181 B**, SHA-256 `7ac60ef8f93db24eee6b783e185540a067e8796c1f04756bf984163038a568b4`, 142 entries, no packed `Cargo.lock` (`brewery-0.1.8/sdk-build3.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.8 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, `144181 bytes, SHA-256 7ac60ef8…` (`brewery-0.1.8/sdk-check-fits.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (same log) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **13** recipe/loot files, every one in the 26.3 dialect, exit 0 |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | exit 0 (`brewery-0.1.8/launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths, as in 0.1.3–0.1.7; every compile step above forwarded with `BUILD_LOCAL` unset) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`brewery-0.1.8/e2e-0.1.8-default.log`); the composter, extractor, honey-canning and distilled legs stay green in the same run |
| counterfactual | `SELFTEST=brewery tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the brewery brewed minecraft:potion(minecraft:awkward) x4 in slot 3, so the assertion is alive` + `EXIT:1` (`brewery-0.1.8/e2e-0.1.8-selftest-brewery.log`) |

Brewery lines quoted from `e2e-0.1.8-default.log`:

```
  fresh steel brewery: … steam 0/4000 mB of extended_industrialization:steam, in: empty, …, slots [0=empty, 1=empty, 2=empty, 3=empty, 4=empty, 5=empty], …
  fluid blazing_essence: Inserted 10 mB of extended_industrialization:blazing_essence into tank 0.
  before the run: … 0/32000 FE (0 EU), in: 10 mB of extended_industrialization:blazing_essence, slots [0=minecraft:potion(minecraft:water) x4, 1=minecraft:nether_wart x1, …], …
  brewery started: … 2800/32000 FE (280 EU), in: 9 mB of extended_industrialization:blazing_essence, …, active extended_industrialization:brewery/generated/minecraft/potion_water_nether_wart, …
  after the brewing run: … 0/32000 FE (0 EU), in: 9 mB of extended_industrialization:blazing_essence, slots […, 3=minecraft:potion(minecraft:awkward) x4, …], …
  steam-less steel brewery after 40 ticks: … steam 0/4000 mB …, in: 10 mB of extended_industrialization:blazing_essence, slots [0=minecraft:potion(minecraft:water) x4, 1=minecraft:nether_wart x1, …], active none, …
  after the steel brewing run: … steam 0/4000 mB …, in: 9 mB …, slots […, 3=minecraft:potion(minecraft:awkward) x4, …], …
  400 mB of steam + 1 mB of essence brewed 4 awkward potions on steel, parsed steam 400 -> 0
  break electric_brewery at 0,100,5: {"block":"minecraft:air",…,"drops":{"extended_industrialization:electric_brewery":1},…,"ticks":35}
```

Two harness/platform facts the first game legs found, both recorded above (deviations 24–25):
vanilla potions stack to 1, so `/item replace … 4` refuses and the four water bottles are
placed by setting the slot's count through `/data modify` (read back before the run); and the
pin's block-entity writeback rejects a snapshot holding `count > max_stack_size`, which froze
the finishing tick at 392/400 EU until the brewed stack carried a widened
`max_stack_size` component. The leg is `--headless`; no screenshot oracle exists for this
port, and every claim is a parsed `ctl` readout.

### Ladder — 0.1.7 (the composter, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the nine composter tests (eight runtime, one support declaration) and no implementation | compile failed, exit 101, 65 errors (`ComposterTier`/`composter_tanks` not found) (`composter-0.1.7/sdk-test-red.log`) |
| tests | `build-slot.sh run --step test -- cargo test --offline` | **108 passed** (was 99), 0 failed, exit 0 (`composter-0.1.7/sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (`composter-0.1.7/sdk-clippy.log`) |
| format | `cargo fmt --check` | exit 0 (`composter-0.1.7/sdk-fmt.log`; the fmt fixes were applied through a scoped local slot, as in 0.1.3–0.1.6 — the only `BUILD_LOCAL=1` compile-side step this slice, the remote runner not syncing formatted sources back) |
| generated tables | `tools/gen_composter_recipes.py --check`, `tools/gen_casing.py --check` (from the port dir) | both exit 0 (122 generated rows; seven casing plates) |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | **125,488 B**, SHA-256 `430cc041f60086858524963c1d7aaeecb3f4ec02fd364fe8a0dbc5f5a20a7feb`, 126 entries, no packed `Cargo.lock` (`composter-0.1.7/sdk-build.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.7 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, `125488 bytes, SHA-256 430cc041…` (`composter-0.1.7/sdk-check-fits.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (`composter-0.1.7/sdk-fits.log`) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **11** recipe/loot files, every one in the 26.3 dialect, exit 0 |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | exit 0 (`composter-0.1.7/launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths, as in 0.1.3–0.1.6; every compile step above forwarded with `BUILD_LOCAL` unset) and the launcher env's prepared resources | **PASS** + `EXIT:0` (`composter-0.1.7/e2e-0.1.7-default.log`); the electric extractor, both honey-canning legs and both distilled phases run green in the same leg |
| counterfactual | `SELFTEST=composter tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the composter gave 200 mB of composted manure, so the assertion is alive` + `EXIT:1` (`composter-0.1.7/e2e-0.1.7-selftest-composter.log`) |

Composter lines quoted from `e2e-0.1.7-default.log`:

```
  composter started: … 2800/32000 FE (280 EU), in: empty, out: empty, …, active extended_industrialization:composter/fertilizer/composted_manure, t=2772
  after the composting run: … 0/32000 FE (0 EU), in: empty, out: 200 mB of extended_industrialization:composted_manure, slots [0=empty, 1=empty, 2=empty, 3=empty], …, t=2861
  fluiddrain: Extracted 200 mB of extended_industrialization:composted_manure from tank 1.
  after the generated run: … slots [0=empty, 1=empty, 2=minecraft:bone_meal x2, 3=empty], …, t=2945
  steam-less bronze composter after 40 ticks: … steam 0/2000 mB …, slots [0=minecraft:pumpkin_pie x4, …], active none, t=2996
  after the bronze steam run: … steam 0/2000 mB …, slots [0=empty, 1=empty, 2=minecraft:bone_meal x2, 3=empty], …, t=3191
  steel composter started: … steam 360/4000 mB …, active extended_industrialization:composter/fertilizer/composted_manure, t=3224
  after the steel composting run: … steam 0/4000 mB …, out: 200 mB of extended_industrialization:composted_manure, …, t=3414
  fluiddrain: Extracted 200 mB of extended_industrialization:composted_manure from tank 2.
  break electric_composter at 0,100,4: {"block":"minecraft:air",…,"drops":{"extended_industrialization:electric_composter":1},…,"ticks":35}
```

Two harness defects the first game legs found, both in `tools/e2e.sh` (not the port): `in: empty`
carries no millibucket number for `manure_in_of` to parse, so the consumed assertions now accept
the empty tank's own text; and a cake stacks to 1 in vanilla, so the generated-recipe proof uses
pumpkin pies (also 100% chance, amount 4, stacking to 64). The leg is `--headless`; no screenshot
oracle exists for this port, and every claim is a parsed `ctl` readout.

### Ladder — 0.1.6 (the steel honey extractor, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` through the slot with the six steel rule tests, the steel-tank declaration test and no implementation | compile failed, exit 101, 17 errors (`STEEL_EXTRACTOR_*`/`SteamExtractor`/`steel_extractor_tanks` not found) (`steel-extractor-0.1.6/sdk-test-red.log`) |
| tests | `build-slot.sh run --step test -- cargo test --offline` | **99 passed** (was 92), 0 failed, exit 0 (`steel-extractor-0.1.6/sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (`steel-extractor-0.1.6/sdk-clippy.log`) |
| format | `cargo fmt --check` | exit 0 (`steel-extractor-0.1.6/sdk-fmt.log`; the fmt fixes were applied through a scoped local slot, as in 0.1.3) |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | **102,444 B**, SHA-256 `699f15f796f4d6424c06a81348e7259bfd7cf67703ce71b88920919404b05589` (`steel-extractor-0.1.6/sdk-build.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.6 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, `102444 bytes, SHA-256 699f15f7…` (`steel-extractor-0.1.6/sdk-check-fits.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (`steel-extractor-0.1.6/sdk-fits.log`) |
| dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | **8** recipe/loot files, every one in the 26.3 dialect, exit 0 |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | exit 0 (`steel-extractor-0.1.6/launcher-build.log`; two attempts refused while another native build ran, the third succeeded) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths, as in 0.1.3–0.1.5; every compile step above forwarded with `BUILD_LOCAL` unset) | **PASS** + `EXIT:0` (`steel-extractor-0.1.6/e2e-0.1.6-default.log`); the electric extractor, the honey-canning pair and both distilled phases run green in the same leg |
| counterfactual | `SELFTEST=extractor tools/e2e.sh` (scoped local through the slot, as above) | `FAIL: SELFTEST: the steel extractor harvested 200 mB of honey and dropped the hive to level 2, so the assertion is alive` + `EXIT:1` (`steel-extractor-0.1.6/e2e-0.1.6-selftest-extractor.log`) |

Steel extractor lines quoted from `e2e-0.1.6-default.log`:

```
  fluid water on the steel extractor: The steel honey extractor's input tank holds extended_industrialization:steam only; nothing was inserted.
  steam-less steel extractor after 40 ticks facing a hive: … steam 0/16000 mB of extended_industrialization:steam, honey 0/16000 mB of extended_industrialization:honey, pumping 0/100, hive 3, facing east, active no, t=638
  fluid steam: Inserted 200 mB of extended_industrialization:steam into tank 0.
  steel extractor after the steam fill: … steam 200/16000 mB …, honey 0/16000 mB …, pumping 0/100, hive none, facing east, active no, t=664
  after the pumping run: … steam 0/16000 mB of extended_industrialization:steam, honey 200/16000 mB of extended_industrialization:honey, pumping 0/100, hive 2, facing east, active no, t=779
  steam tank: 200 -> 0 mB
  hive honey_level after the harvest: 2
  fluiddrain: Extracted 200 mB of extended_industrialization:honey from tank 1.
  break steel_honey_extractor at -2,100,0: {"block":"minecraft:air",…,"drops":{"extended_industrialization:steel_honey_extractor":1},…,"ticks":35}
```

### Ladder — 0.1.5 (the electric honey extractor, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` with the seven extractor rule tests and the tank/buffer declaration test, no implementation | compile failed, `E0425`/`E0405` ×25 (`EXTRACTOR_*`/`hive_pos`/`extractor_tanks` not found), exit 101 (`extractor-0.1.5/sdk-test-red.log`) |
| tests | `build-slot.sh run --step test -- cargo test --offline` | **92 passed** (was 84), 0 failed, exit 0 (`extractor-0.1.5/sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (`extractor-0.1.5/sdk-clippy.log`) |
| format | `cargo fmt --check` | exit 0 (`extractor-0.1.5/sdk-fmt.log`) |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | **97,378 B**, SHA-256 `8b0c882862044e7caace9938ba5b1613f9ae7419a63f8bf7b0c7c2d412434fc2` (91 entries, no packed `Cargo.lock`; rebuilt after the tag fix below and again for the manifest's slice-6 sentence) (`extractor-0.1.5/sdk-build.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.5 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, `97378 bytes, SHA-256 8b0c8828…` (`extractor-0.1.5/sdk-check-fits.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (`extractor-0.1.5/sdk-fits.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | `native-11cd443-22c96e0b54d7` (`extractor-0.1.5/launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` with `BUILD_LOCAL=1` (scoped: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths, as in 0.1.3/0.1.4) | **PASS** + `EXIT:0` (`extractor-0.1.5/e2e-0.1.5-default.log`); the honey-canning pair and both distilled phases run green in the same leg |
| counterfactual | `SELFTEST=extractor tools/e2e.sh` | `FAIL: SELFTEST: the extractor harvested 400 mB of honey and dropped the hive to level 2, so the assertion is alive` + `EXIT:1` (`extractor-0.1.5/e2e-0.1.5-selftest-extractor.log`) |

Extractor lines quoted from `e2e-0.1.5-default.log`:

```
  control extractor after 40 powered ticks facing stone: … honey 0/32000 mB of extended_industrialization:honey, 32000/32000 FE (3200 EU), pumping 0/100, hive none, facing east, active no, t=669
  hive state: minecraft:beehive[facing=west,honey_level=3]
  fresh extractor: … honey 0/32000 mB …, hive 3, facing east, active no, t=688
  after the pumping run: … honey 400/32000 mB of extended_industrialization:honey, 0/32000 FE (0 EU), pumping 0/100, hive 2, facing east, active no, t=798
  hive honey_level after the harvest: 2
  fluiddrain: Extracted 400 mB of extended_industrialization:honey from tank 0.
  break electric_honey_extractor at 2,100,0: {"block":"minecraft:air",…,"drops":{"extended_industrialization:electric_honey_extractor":1},…,"ticks":35}
```

One harness defect only the first game leg found, fixed in the port's tags (not the harness): the
extractor was missing from `mineable/pickaxe` and `needs_stone_tool`, so a stone pickaxe mined it
in 406 ticks as the wrong tool and `requires_tool` dropped nothing (`drops:{}`); with both tag
entries the same break takes 35 ticks and drops the block. The first leg's log is overwritten by
the green rerun on the rebuilt package; the failure and its cause are recorded here.

### Ladder — 0.1.4 (honey canning, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` with the honey table/filling/emptying/differential tests, the honey declared/fluid-spelling tests and no implementation | compile failed, `E0425` ×21 (`HONEY`/`HONEY_BOTTLE` not found), exit 101 (`honey-0.1.4/sdk-test-red.log`) |
| tests | `build-slot.sh run --step test -- cargo test --offline` | **84 passed** (was 79), 0 failed, exit 0 (`honey-0.1.4/sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (`honey-0.1.4/sdk-clippy.log`) |
| format | `cargo fmt --check` | exit 0 (`honey-0.1.4/sdk-fmt.log`; the remote runner does not sync formatted sources back, so the two fmt fixes were applied locally and re-checked through the slot) |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | **87,994 B**, SHA-256 `40c89c326bd5e28b13b7033837053e53e11e6fe929c669afdf354c9bd9ea426a` (`honey-0.1.4/sdk-build.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.4 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, `87994 bytes, SHA-256 40c89c32…` (`honey-0.1.4/sdk-check-fits.log`) |
| fits | `cargo horizon-mod fits … --build 11cd4438…` (forwarded; `BUILD_LOCAL` unset) | `11cd443  made for`, exit 0 (`honey-0.1.4/sdk-fits.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | `native-11cd443-c020911a6fb6`, `Compiling extended_industrialization (1 of 1)` (`honey-0.1.4/launcher-build.log`) |
| in-game | launcher game through `build-slot.sh e2e` (local slot: the forwarded leg cannot carry the launcher game's local `GAME`/`CTL` paths — slice 4/0.1.3 ran this leg the same way) | **PASS** + `EXIT:0` (`honey-0.1.4/e2e-0.1.4-default.log`) |
| counterfactual | `SELFTEST=honey tools/e2e.sh` | `FAIL: SELFTEST: the honey filling recipe gave minecraft:honey_bottle x1, so the assertion is alive` + `EXIT:1` (`honey-0.1.4/e2e-0.1.4-selftest-honey.log`) |

Honey lines quoted from `e2e-0.1.4-default.log` (second canning machine at `1,100,0`; the first
machine's input tank still holds plain water, so the water pair and both distilled phases prove
slice 5 did not regress them):

```
  fluid honey: Inserted 1000 mB of extended_industrialization:honey into tank 0.
  honey machine after the fill: … in: 1000 mB of extended_industrialization:honey, out: empty, …
  honey filling started: … 31120/32000 FE … in: 750 mB of extended_industrialization:honey … active extended_industrialization:canning_machine/filling/minecraft/honey_bottle …
  after the honey filling run: … 30000/32000 FE … in: 750 mB … slots […, 2=minecraft:honey_bottle x1, …]
  one glass bottle + 250 mB of honey -> one honey bottle, bottle and 250 mB consumed
  after the honey emptying run: … 28000/32000 FE … in: 750 mB … out: 250 mB of extended_industrialization:honey, slots [0=empty, …, 2=minecraft:glass_bottle x1, …]
  one honey bottle -> one glass bottle + 250 mB of honey in tank 1
```

### Ladder — 0.1.3 (distilled water, pin `11cd443`)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` with `distilled_water_is_declared_alongside_steam`, `the_fluid_argument_names_only_the_two_water_types`, `filling_a_tank_with_distilled_water_respects_fluid_and_room` and no implementation | compile failed, `E0425` ×11 (`fluid_arg_of`/`add_to_tank` not found), exit 101 (`repin-11cd443/sdk-test-red.log`) |
| tests | `build-slot.sh run --step test -- cargo test --offline` | **79 passed**, 0 failed, exit 0 (`repin-11cd443/sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (after narrowing the two new helpers to private: `private_interfaces` on `Tank`) (`repin-11cd443/sdk-clippy.log`) |
| format | `cargo fmt --check` (via a local slot, `BUILD_LOCAL=1`) | exit 0 (`repin-11cd443/sdk-fmt.log`) |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | **87,136 B**, SHA-256 `8149751d8e1476a6751db80103f52f5a72bb229a553202ccefe3dacedbec5ec2` (`repin-11cd443/sdk-build.log`) |
| check | `HORIZON_SDK_BASE=…/sdk/11cd443/channel cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.3 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, `87136 bytes, SHA-256 8149751d…` (`repin-11cd443/sdk-check-fits.log`) |
| fits | `BUILD_LOCAL=1 … cargo horizon-mod fits … --build 11cd4438…` (the remote runner's SDK signature check fails) | `11cd443  made for`, exit 0 (`repin-11cd443/sdk-fits.log`) |
| launcher build | `ports/tools/launcher-game.sh build extended_industrialization` | `native-11cd443-dd4402b34475`, `Compiling extended_industrialization (1 of 1)` (`repin-11cd443/launcher-build.log`) |
| in-game | `BUILD_LOCAL=1 build-slot.sh e2e -- tools/e2e.sh` on the launcher-built game | **PASS** + `EXIT:0` (`repin-11cd443/e2e-0.1.3-default.log`) |
| counterfactual | `SELFTEST=distilled tools/e2e.sh` | `FAIL: SELFTEST: the distilled panel's buffer rose from 3840 to 27360 FE, so the assertion is alive` + `EXIT:1` (`repin-11cd443/e2e-0.1.3-selftest-distilled.log`) |

Distilled-water lines quoted from `e2e-0.1.3-default.log`:

```
  dry panel after 40 ticks: … cell … 11649/12000 left … rate 320 FE/t …
  fluid distilled_water: Inserted 4000 mB of extended_industrialization:distilled_water into tank 0.
  watered panel: … water distilled water 3979 mB … rate 480 FE/t …
  the distilled panel rose 5760 -> 31200 FE across t=1321 -> t=1374, wore 27 ticks against the dry 50, and spent 53 mB of distilled water
  distilled boiler after 40 ticks: … water 3985 mB of extended_industrialization:distilled_water … calcification 0% … rate 4 mB/t
  distilled boiler at the edge after 60 ticks: … calcification 50% (efficiency 66%) …
  plain boiler at the edge after 60 ticks:     … calcification 51% (efficiency 66%) …
```

Two harness defects found by the game legs, both fixed in `tools/e2e.sh` (not the port):
the dry-panel baseline asserted a drained buffer of exactly 0 FE while the panel had already
refilled at 320 FE/t between the drain and the readout; `wait_chat` exited silently under
`pipefail` when a reply had not arrived on the first poll (a failed `grep` in its pipeline),
now `|| true` so it polls again; and `fail()` printed its verdict before dumping 80 log lines,
pushing the verdict out of the last lines `check-slice.py` reads — the verdict now follows the
dump. The leg is `--headless`; no screenshot oracle exists for this port, and every claim is a
parsed `ctl` readout.

### Ladder — 0.1.2 (the solar boilers)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` with the sixteen boiler tests and stubbed `tick`/`rate_mb`/calcification | **10 failed; 61 passed** — `left: 0, right: 4` (the rate), `left: [0, 0, 0, 0, 0], right: [1, 0, 0, 0, 1]` (the water), `left: 0, right: 2` (dawn), `panicked at …: 0` (the calcification curve) (`sdk-test-red-slice3.log`) |
| tests | `rm -f Cargo.lock && cargo test --offline` | **76 passed**, 0 failed (`runtime::` 55, `support::` 21) (`sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings, `Checking extended_industrialization v0.1.2` (`sdk-clippy-slice3.log`) |
| format | `cargo fmt --check` | exit 0 |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **85,481 B**, SHA-256 `c0166da1…54cb`, `cmp` **identical**, 81 entries, no packed `Cargo.lock` (`sdk-build-slice3.log`) |
| check | `cargo horizon-mod check …` | exit 0, `extended_industrialization 0.1.2 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, `85481 bytes, SHA-256 c0166da1…` (`sdk-check-slice3.log`) |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, exit 0 (`sdk-fits-slice3.log`, a tautology) |
| fits (different build) | `BUILD_LOCAL=1 cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, exit 0 (`sdk-fits-other-slice3.log`) |
| carried-data dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | `6 recipe/loot file(s), every one in the 26.3 dialect` |
| gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1** |
| launcher build | `launcher-game.sh build extended_industrialization` | `Compiling extended_industrialization (1 of 1)`, `native-0a875da-4034d03fadbd` (`native-build-slice3.log`) |
| in-game | `tools/e2e.sh` on the launcher-built game | **PASS** + `EXIT:0` (`e2e-launcher-slice3.log`; its own control phase also runs) |
| counterfactual (boiler) | `SELFTEST=steam tools/e2e.sh` | `FAIL: SELFTEST: the boiler made 64 -> 264 mB of steam in the sun, so the assertion is alive` + `EXIT:1` (`e2e-launcher-selftest-steam-slice3.log`) |
| counterfactual (solar) | `SELFTEST=1 tools/e2e.sh` | `FAIL: SELFTEST: the LV panel's buffer rose from 2560 to 18880 FE in the sun, so the assertion is alive` + `EXIT:1` (`e2e-launcher-selftest-slice3.log`) |
| control | `GAME=$CONTROL_GAME tools/e2e.sh` (the same Nightly, no package) | `FAIL: expected extended_industrialization:electric_canning_machine at 0,100,0, got 'minecraft:air'` + `EXIT:1` (`e2e-launcher-control-slice3.log`) |
| log audit | `python3 ports/tools/check-e2e-logs.py extended_industrialization-e2e --strict` | `logs=8 ok=8 missing-exit=0 bad-exit=0` |

**Two defects only the game found, both fixed here and worth remembering:**

1. **One Part type cannot be attached as both the block Part and the block-entity Part.** Attaching
   `BoilerPart` with `block_part` (for `use_item_on`) and `block_entity_part` (for the tick) made the
   engine refuse the whole package at load: `Mod parts refused: … BoilerPart is attached to
   extended_industrialization:bronze_solar_boiler twice`. The fix is two types (`BoilerBlock` for the
   block hook, `BoilerPart` for the tick), exactly the `integrateddynamics` Cable/Altar split. `check`
   and `fits` cannot see it.
2. **The 26.3 data set has no `c:` item-tag namespace.** Upstream tests `ItemTags.AXES` (NeoForge's
   `c:axes`), but this pack ships **`minecraft:axes`** only, so the axe reset did nothing until
   `is_axe` accepted both spellings. The e2e's stick-then-axe pair is what proved it (a stick left
   50 %, an iron axe reset to 0 %).

The in-game leg ran against the package `c0166da1…54cb`, 85,481 B, and the launcher's exported
`horizon-native-mods/extended_industrialization/` tree is the port's own sources and content. The
two boiler blocks, both tanks, the steam, the sky rule, the drain, the calcification and the axe are
all asserted by parsed `ctl` replies, never by their absence.

### Ladder — 0.1.1 (the solar panels)

| Step | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` with the fifteen solar tests and a tick that returns `PanelTick::default()` | **11 failed; 35 passed** — `left: 0.0, right: 1.0` (the sun's efficiency), `left: 0, right: 320` (the rate), `left: None, right: Some(1)` (the wear), `left: 0, right: 1` (the phase) (`sdk-test-red.log`) |
| tests | `cargo clean -p extended_industrialization && cargo test --offline` | **55 passed**, 0 failed (`runtime::` 39, `support::` 16), `Compiling extended_industrialization v0.1.1` (`sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings, `Checking extended_industrialization v0.1.1` (`sdk-clippy.log`) |
| format | `cargo fmt --check` | exit 0 (`sdk-fmt.log`) |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **66,675 B**, SHA-256 `62ddf14a…a9e4`, `cmp` **identical**, 62 entries (`LICENSE`, `LICENSE-NOTICE.md`, `README.md` inside), no packed `Cargo.lock` in either (`sdk-build.log`, `sdk-build-second.log`, `package.log`) |
| check | `cargo horizon-mod check extended_industrialization.hmod` | exit 0, `extended_industrialization 0.1.1 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, `66675 bytes, SHA-256 62ddf14a…` (`sdk-check.log`) |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, exit 0 (`sdk-fits.log` — a tautology) |
| fits (different build) | `BUILD_LOCAL=1 cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, exit 0 (`sdk-fits-other.log`) |
| carried-data dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | `4 recipe/loot file(s), every one in the 26.3 dialect (and every requires_tool block has a mineable tag)` |
| gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1** |
| in-game | `tools/e2e.sh` on the launcher-built game | **PASS** + `EXIT:0` (`extended_industrialization-e2e/e2e-launcher.log`) |
| counterfactual (the solar assertion) | `SELFTEST=1 tools/e2e.sh` | `FAIL: SELFTEST: the LV panel's buffer rose from 2240 to 17920 FE in the sun, so the assertion is alive` + `EXIT:1` (`e2e-launcher-selftest.log`) |
| counterfactual (slice 1's) | `SELFTEST=filling tools/e2e.sh` | `FAIL: SELFTEST: the filling recipe gave minecraft:potion(minecraft:water) x1, so the assertion is alive` + `EXIT:1` (`e2e-launcher-selftest-filling.log`) |
| control | `GAME=$CONTROL_GAME tools/e2e.sh` (the same Nightly without the package) | `FAIL: expected extended_industrialization:electric_canning_machine at 0,100,0, got 'minecraft:air'` + `EXIT:1` (`e2e-launcher-control.log`); in-run, the unmodded game also answers `Unknown block type` for both panels and `Unknown item` for an LV cell |
| log audit | `python3 ports/tools/check-e2e-logs.py extended_industrialization-e2e --strict` | `logs=4 ok=4 missing-exit=0 bad-exit=0` |

Every log prints the package's sha256 and size it ran against (`62ddf14a…a9e4`, 66,675 B) and
`sdk-test.log`/`sdk-clippy.log`/`sdk-fmt.log` the three source hashes. The game build's own
`horizon-native-mods/extended_industrialization/` tree was compared with the port's `src/`,
`assets/`, `data/`, `horizon-mod.toml`, `Cargo.toml`, `README.md` and `LICENSE-NOTICE.md`:
**identical**, so the game under test carries the delivered bytes' sources and content.

### Ladder — 0.1.0 (the canning machine, for the record)

| Step | Result |
|---|---|
| runtime tests (RED) | **10 failed; 11 passed** — `left: None, right: Some("…/filling/minecraft/water_bottle")`, `assertion failed: tick.active` |
| tests | **31 passed** (`runtime::` 24, `support::` 7) |
| lints / format | exit 0, 0 warnings / exit 0 |
| package | **37,336 B**, SHA-256 `f5f04d87…949c`, `cmp` identical, 24 entries, no packed `Cargo.lock` |
| check / fits | exit 0 / `0a875da  made for` and `0b14f8a  fits` |
| in-game + control + selftest | `PASS`+`EXIT:0` / `FAIL`+`EXIT:1` / `FAIL`+`EXIT:1` — the three logs are kept under `ports/_shared/evidence/extended_industrialization-e2e/v0.1.0/` |

### The in-game check (quoted from `e2e-launcher.log`, slice 2)

```
  fresh LV panel: extended_industrialization:lv_solar_panel at 4,100,0: 0/32000 FE (0 EU), cell none, water empty (distilled water is not a fluid in this pack), sunlight 6032 sky yes no rain, no storm, rate 0 FE/t, t=523
  with the LV cell: … 2560/32000 FE (256 EU), cell extended_industrialization:lv_photovoltaic_cell (lv) 11992/12000 left, 32 EU/t, match yes, …, rate 320 FE/t, t=589
  after 40 ticks: … 18240/32000 FE (1824 EU), cell … 11943/12000 left, 32 EU/t, match yes, …, rate 320 FE/t, t=638
  the buffer rose 2560 -> 18240 FE across t=589 -> t=638
  under a block: … 20480/32000 FE (2048 EU), cell …, sunlight 6163 sky no no rain, no storm, rate 0 FE/t, t=654
  after 40 ticks under the block: … 20480/32000 FE …, t=704          (the buffer stands still)
  drain down: Extracted 20480 FE.
  uncovered again: … 4160/32000 FE …, sky yes …, rate 320 FE/t, t=746
  at midnight: … sunlight 18010 sky yes no rain, no storm, rate 0 FE/t, t=813
  after 40 ticks at midnight: … 22720/32000 FE …, t=862              (still standing still)
  noon again: … 25600/32000 FE …, rate 320 FE/t, t=878
  drain 5000 down: Extracted 5000 FE.
  drain up: That block has no energy on its up face; nothing was extracted.
  drain sideways: Unknown face 'sideways': down, up, north, south, west or east.
  an MV cell in an LV panel: … cell extended_industrialization:mv_photovoltaic_cell (mv) 12000/12000 left, 128 EU/t, match no, …, rate 0 FE/t, t=990
  MV panel: … 61440/128000 FE (6144 EU), …, rate 1280 FE/t, t=1045
  HV panel: … 286720/512000 FE (28672 EU), …, rate 5120 FE/t, t=1054
  before: … 32000/32000 FE (3200 EU), cell … 11726/12000 left …, t=1071
  after:  … 32000/32000 FE (3200 EU), cell … 11726/12000 left …, t=1174   (across a relaunch)
  inventory counts: {"extended_industrialization:hv_photovoltaic_cell":1,"extended_industrialization:lv_photovoltaic_cell":1,"extended_industrialization:mv_photovoltaic_cell":1}
  unknown cell: {"chat":["Unknown item 'extended_industrialization:no_such_cell'", …]}
  break lv_solar_panel at 4,100,0: {"block":"minecraft:air","block_before":"extended_industrialization:lv_solar_panel","drops":{"extended_industrialization:lv_photovoltaic_cell":1,"extended_industrialization:lv_solar_panel":1}, …}
PASS: the canning machine's two water recipes ran with their ingredients consumed and a non-water potion started no run; the LV panel's buffer rose in the sun, stood still under a covered sky, at midnight and with another tier's cell, its FE left through the energy capability on every face but the top, the MV and HV panels made their own rates, and the machine's buffer, both tanks and slots and the panels' cells survived a relaunch
EXIT:0
```

Differentials in the run: **no cell** makes nothing; **a block above the panel** freezes the buffer
for 40 ticks and taking it away starts the panel again (so the sky, not a dead panel, is the cause);
**midnight** freezes it with the sky still visible; **another tier's cell** reads `match no` and
gives no rate; **the top face** refuses a drain while the other five give it. `SELFTEST=1` flips the
"the buffer rose" assertion and the leg fails at it, so the scenario can fail; `SELFTEST=filling`
does the same for slice 1's assertion. The panel's model was not screenshotted (the leg is
`--headless`, as slice 1's was); every block, item and readout is proven through `horizon-ctl`.

### The in-game check (quoted from `e2e-launcher-slice3.log`, slice 3)

```
  fresh bronze boiler: extended_industrialization:bronze_solar_boiler at 4,100,1: water empty, steam 0/8000 mB of extended_industrialization:steam, sunlight 6331 sky yes no rain, no storm, rate 4 mB/t, calcification 0% (efficiency 100%), active no, t=1186
  fresh steel boiler:  extended_industrialization:steel_solar_boiler at 5,100,1: water empty, steam 0/16000 mB of extended_industrialization:steam, … rate 8 mB/t, calcification 0% (efficiency 100%), active no, t=1194
  dry boiler at noon:  … water empty, steam 0/8000 mB …, rate 4 mB/t, …, active no, t=1240
  after 40 dry ticks:  … steam 0/8000 mB …, active no, t=1290
  after the fill:      … water 3998 mB of minecraft:water, steam 32/8000 mB …, active yes, t=1277
  before:              … water 3996 mB …, steam 64/8000 mB …, rate 4 mB/t, …, active yes, t=1285
  after 40 ticks:      … water 3983 mB …, steam 260/8000 mB …, rate 4 mB/t, …, active yes, t=1334
  the steam rose 64 -> 260 mB across t=1285 -> t=1334, and the water fell 3996 -> 3983
  fluiddrain down:     Extracted 320 mB of extended_industrialization:steam from tank 1.
  after the drain:     … steam 32/8000 mB …, active yes, t=1421
  fluid drain sideways: Unknown face 'sideways': down, up, north, south, west or east.
  under a block:       … steam 88/8000 mB …, sunlight 6181 sky no no rain, no storm, rate 0 mB/t, active no, t=1381
  after 40 ticks under the block: … steam 88/8000 mB …, t=1429          (the tank stands still)
  after 40 ticks uncovered:        … steam 260/8000 mB …, rate 4 mB/t, active yes, t=1471
  half calcified:      … steam 304/8000 mB …, rate 2 mB/t, calcification 50% (efficiency 66%), active yes, t=1494
  after a stick click: … rate 2 mB/t, calcification 50% (efficiency 66%), t=1548
  after the axe:       … rate 4 mB/t, calcification 0% (efficiency 100%), active yes, t=1599
  steel boiler:        … water 3977 mB …, steam 360/16000 mB of extended_industrialization:steam, … rate 8 mB/t, …, t=1651
  before:              … water 3929 mB …, steam 812/8000 mB …, calcification 50% (efficiency 67%), t=1670
  after:               … water 3929 mB …, steam 812/8000 mB …, calcification 50% (efficiency 67%), t=1773   (across a relaunch)
  break bronze_solar_boiler at 4,100,1: {"drops":{"extended_industrialization:bronze_solar_boiler":1}, …}
  break steel_solar_boiler at 5,100,1:  {"drops":{"extended_industrialization:steel_solar_boiler":1}, …}
PASS: … the bronze boiler made steam in the sun (and none dry or covered), its steam left through the declared fluid capability, half calcification halved its rate and an axe scraped it back to zero while a stick did not, the steel boiler made its own rate and tank size, and the machine's buffer, both tanks and slots, the panels' cells and the boilers' steam, water and calcification survived a relaunch
EXIT:0
```

Differentials in the run: **no water** makes nothing (`active no`, 0 mB over 40 ticks); **a block at
`y+1`** freezes the tank and removing it starts the boiler again; **a stick** on a half-calcified
boiler leaves it at 50 % while **an iron axe** resets it and restores the rate; the **steel** boiler
reads its own 16,000 mB tank and 8 mB/t. `SELFTEST=steam` flips the "the steam rose" assertion and
the leg fails at it, so the scenario can fail. The leg is `--headless`; every block, tank and
readout is proven through `horizon-ctl`, and the steam is drained by a capability client, not by the
port's own counter.

## Next slice

**The steam chainsaw and robot auto feeder** — see the `## Next slice`
section after deviation 42 above (the jar's remaining item family, gated
the same way: jar inventory from tag `1.16.5-1.21.1`, per-part pin gate
before coding, one parsed fill/use cycle in game). This tail section is
kept only as the end-of-file marker; the proposal above governs.
