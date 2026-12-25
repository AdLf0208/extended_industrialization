#!/usr/bin/env bash
# In-game check for Extended Industrialization: the electric canning machine (slice 1) and the
# LV/MV/HV solar panels (slice 2).
#
# 0.1.1 is one flat SDK package (mod API 0.2), built by the launcher, so the game carries the package
# itself; there is no `--dev-mod` folder any more.
#
# The arena is built in the Overworld at y=100 (a stone floor, clear air), so every block read is in
# the player's own dimension; a shaft to y=160 is cleared above the panels so the sky is open.
#
# Default run:
#  - the placed block is `extended_industrialization:electric_canning_machine`, and `/item replace
#    block … container.0` reaches its slots, so the container is a real capability;
#  - with no FE the machine runs nothing: a glass bottle stays in its slot for 40 ticks (control);
#  - `extended_industrialization fluid 1000` fills tank 0 **through the fluid capability** and the
#    info line reads it back;
#  - `extended_industrialization energy 32000` fills the buffer and the info line reads it back;
#  - the jar's *filling* recipe runs: 1 glass bottle + 350 mB of water -> 1 water bottle, the bottle
#    and 350 mB consumed (both asserted), in 25 ticks at the LV base rate;
#  - the jar's *emptying* recipe runs: 1 water bottle -> 1 glass bottle + 350 mB into tank 1;
#  - *differential*: a potion that is not a water bottle (`minecraft:awkward`) starts no run, its slot
#    untouched, and its 350 mB is not produced;
#  - the machine keeps its FE, its tanks and its slots across `save` + quit + relaunch;
#  - with CONTROL_GAME set, an unmodded game on the same scratch home knows neither id (`setblock`
#    answers `Unknown block`), so the ids are the package's.
#  - a **solar panel** with no cell makes nothing; with its own tier's cell in the slot it makes the
#    cell's rate at noon; **40 ticks later the buffer is higher** and the two readouts' `t=` differ;
#    a block at `y+1` (the sky covered) makes the buffer stand still; removing it starts it again; at
#    midnight it stands still again; `drain` takes FE out through the energy capability on `down`
#    and is refused on `up`; an MV cell in an LV panel makes nothing; the MV and HV panels make their
#    own rates; each panel drops itself when broken; unknown ids are refused.
#  - a **solar panel's auto-output** pushes its buffer into the block on its output face (north by
#    default) at the cell's rate with no drain command, an **LV neighbour beside an MV panel takes
#    nothing**, and its **redstone control** (a low-signal module set by `panelrs`) blocks the
#    generator on a neighbour signal and resumes when it leaves; a covered sky blocks it the same
#    way; the hosted vision leg captures one frame.
#  - a **solar boiler** with no water makes nothing; once filled through the fluid capability it
#    makes 4 mB of steam a tick at noon (its two readouts at distinct `t=`), the steam leaves through
#    the declared fluid capability, a block at `y+1` stops it and removing the block starts it
#    again; half calcification halves its rate, an axe scrapes it back and a stick does not; the
#    steel boiler has 16,000 mB tanks and 8 mB/t; each boiler keeps its steam, water and
#    calcification across a relaunch and drops itself when broken.
#
# SELFTEST=1 flips the "the LV panel's buffer rose in the sun" assertion (it must FAIL), proving the
# scenario can fail; SELFTEST=steam does the same for the boiler's "the steam rose". SELFTEST=filling
# keeps the slice-1 counterfactual (the filling recipe produced a water bottle, which the flipped
# assertion denies). SELFTEST=distilled flips the distilled panel's "the buffer rose 1.5x" assertion.
# SELFTEST=honey flips the honey filling's "a honey bottle was produced" assertion.
# SELFTEST=canned flips the generated canned-food row's "2 canned food" assertion.
# SELFTEST=crystallizedhoney flips the crystallized honey row's "2 canned food" assertion.
# SELFTEST=steelcanning flips the steel tier's "one water bottle" assertion.
# SELFTEST=steelbucket flips the steel tier's generated honey bucket row assertion.
# SELFTEST=steelbucketempty flips the steel tier's honey bucket emptying assertion (the emptied tank).
# SELFTEST=solaroutput flips the LV panel's auto-output assertion (the FE pushed to its neighbour).
# SELFTEST=hydrate flips the hydrating farmer's "moisture 7" assertion (its farmland left dry).
# SELFTEST=till flips the tilling farmer's "its dirt tile became farmland" assertion.
# SELFTEST=trample flips the tilling farmer's "its farmland survived the trample" assertion.
# SELFTEST=growingplant flips the growing-plant farmer's "the kelp column is gone" assertion.
# SELFTEST=tree flips the tree farmer's "the sapling tile is gone" assertion (the tree left standing).
# SELFTEST=plantingmode flips the alternating-lines farmer's even-line planted type.
# SELFTEST=quadrants flips the quadrants farmer's quadrant-2 planted type.
# SELFTEST=seedplanting flips the seed farmer's "the seed planted minecraft:wheat" assertion.
# SELFTEST=planttopup flips the top-up farmer's "sweet berries planted their bush" assertion.
# SELFTEST=shapes flips the size-1 farmer's "the far disc tile was planted" assertion.
# SELFTEST=shapes2 flips the steam size-1 farmer's "the far disc tile was planted" assertion.
# SELFTEST=farmerout flips the auto-extract farmer's "its output left into the chest" assertion.
#
# Honey bucket (slice 25): honey is registered as a world fluid here
# (EIFluids.java:44-47), which brings extended_industrialization:honey_bucket. A
# wrong-fluid control (1000 mB of blazing essence + one empty bucket, no bucket
# row carried for it: blocked(WorldFluid.gas)) runs nothing; then one empty
# bucket + 1000 mB of honey
# fills to the honey bucket (parsed 1000 -> 0, exactly 2000 FE spent) and the
# honey bucket empties back to the bucket and 1000 mB.
# SELFTEST=bucket flips the filled-bucket assertion.
#
# Distilled-water bucket (slice 26): distilled water is registered as a world
# fluid here (EIFluids.java:55), which brings
# extended_industrialization:distilled_water_bucket. The blazing-essence
# wrong-fluid control runs nothing; then one empty bucket + 1000 mB of distilled water
# fills to the distilled water bucket (parsed 1000 -> 0, exactly 2000 FE
# spent) and it empties back to the bucket and 1000 mB.
# SELFTEST=bucketfluids flips the filled distilled-bucket assertion.
#
# Manure/acid buckets (slice 27): manure and composted manure switch to world
# fluids and the four acid/fertilizer fluids are declared as world fluids,
# bringing their bucket items and generated fill+empty pairs. The manure leg
# proves one empty bucket + 1000 mB of manure fills to the manure bucket
# (parsed 1000 -> 0, exactly 2000 FE spent) and empties back, with a 999 mB
# insufficient-amount control inert parsed. The honey and distilled legs'
# wrong-fluid controls move from manure (now paired) to blazing essence.
# SELFTEST=manureacids flips the filled manure-bucket assertion.
#
# Generated canned food (slice 23): a third canning machine runs the runtime-generated
# canned-food row for an apple — 2 tin cans + 1 apple -> 2 canned food for exactly
# 200 EU — while a glass-bottle wrong-container control spends and takes nothing.
#
# Crystallized honey (slice 28): EIItems.java:102 registers the food (nutrition 3,
# no remainder), so its generated row is 2 tin cans + 1 crystallized honey ->
# 2 canned food for exactly 200 EU, with the same wrong-container control inert.
# The item's registration is proved by the slot accepts above (item replace of an
# unknown id would fail put_slot). SELFTEST=crystallizedhoney flips the produced assertion.
#
# Steel canning machine (slice 24): the steam tier upstream registers beside the electric
# one (EIMachines.java:254) on the composter/brewery steam-tier shape — a locked 4,000 mB
# steam slot ahead of the recipe tanks, the shared RECIPES table at the steel tier's fixed
# 4 EU/t. A steam-less control runs nothing (parsed steam unchanged); with exactly 200 mB
# of steam the filling run spends all 200 mB for one water bottle (bottle and 350 mB of
# water consumed). SELFTEST=steelcanning flips the water-bottle assertion.
#
# Distilled water (slice 4): a panel filled through `fluid … distilled_water` reads 480 FE/t and
# wears its cell about half as fast as the dry panel beside the same sun; a boiler fed distilled
# water makes steam at its full rate, reads 0% calcification after 40 ticks, and does not advance
# across a calcification rounding edge that the plain-water boiler beside it crosses.
#
# Honey (slice 5): a second canning machine's input tank is filled with the declared
# `extended_industrialization:honey` through `fluid … honey`; the jar's filling recipe turns one
# glass bottle + 250 mB of honey into one honey bottle (both consumed), and the emptying recipe
# returns a glass bottle and 250 mB of honey to tank 1. The water pair above it and the distilled
# phases below it still run in the same leg.
#
# Honey extractor (slice 6): an extractor facing plain stone, fully powered, harvests nothing
# and spends nothing (the control); facing a beehive at honey_level 3 with exactly 400 EU in
# its buffer, 100 pumping ticks at 4 EU/t take one level (3 -> 2, read off the hive block) for
# 400 mB of honey in its tank, and the honey leaves through the fluid capability.
# SELFTEST=extractor flips the harvest assertion.
#
# Extractor redstone control (slice 49, deviation 17's redstone half): with a low-signal
# module fitted and a redstone block beside a powered extractor facing a level-3 hive,
# 120 ticks bank no pumping ticks, spend no FE and take no level; the block leaving
# resumes the pump to its harvest. A no-module twin beside the same block is the
# differential (it harvests). SELFTEST=extractorrs flips the blocked assertion.
#
# Steel honey extractor (slice 7): the steam twin, runs first above so the same
# SELFTEST=extractor flips on its harvest: a steam-less control facing a level-3 hive takes
# nothing; with exactly 200 mB of steam, 100 pumping ticks at 2 mB/t take one level (3 -> 2)
# for 200 mB of honey (multiplier 1), and the honey leaves tank 1 through the fluid capability.
#
# Composter (slice 8): the jar's manager recipe (bone meal + mulch + 150 mB manure -> 200 mB
# composted manure) on the electric tier for exactly 400 EU and on steel for exactly 400 mB of
# steam; a generated recipe (4 pumpkin pies -> 2 bone meal) on electric and, paid in steam, on bronze,
# where a steam-less control runs nothing. SELFTEST=composter flips the composted-manure
# assertion.
#
# Brewery (slice 9): upstream's generated vanilla brewing graph — 4 water bottles + 1 nether
# wart + exactly 1 mB of blazing essence -> 4 awkward potions in slot 3, 4 EU x 100 — on the
# electric tier for exactly 400 EU and on steel for exactly 400 mB of steam, where a
# steam-less control runs nothing. SELFTEST=brewery flips the awkward-potion assertion.
#
# Waste collectors (slice 10): an animal standing over the collector is its source (one
# counted, however many stand there); 300 paid ticks — the electric tier's 4 EU/t for exactly
# 12,000 FE, steel's 2 mB of steam a tick for exactly 600 mB, bronze's 1 mB a tick for exactly
# 300 mB — harvest 2,000 / 1,000 / 500 mB of manure into the output tank, out through the
# fluid capability. A powered source-less electric collector and a steam-less steel collector
# with an animal over it spend and harvest nothing. SELFTEST=waste flips the electric harvest.
# The electric twin's redstone module (deviation 26's redstone half): a low-signal module
# with a redstone block beside it blocks the whole tick (no pumping ticks, no FE, no manure)
# and the pump resumes when the block leaves; the no-module twin beside the same block still
# harvests. SELFTEST=wastecollectorrs flips the blocked-pumping assertion.
#
# Fluid auto-extract (this slice, deviations 17 and 26's fluid half): a machine pushes its
# output tank into the fluid handler of the neighbour on its saved output face (exOut/wsOut,
# north by default; extractorout/wastecollectorout are the harness surfaces) every tick,
# outside the redstone gate. A powered extractor facing a hive with a canning machine north of
# it harvests 400 mB and its own tank reads 0 while the neighbour's input tank reads 400 mB;
# a same-harvest extractor with no neighbour keeps its 400 mB (the differential). The electric
# waste collector does the same with its 2,000 mB manure harvest, and its no-neighbour twin
# keeps it. SELFTEST=extractorauto and SELFTEST=wasteauto flip those assertions.
#
# Farmers (slice 11): the first multiblock family — a 3x3 casing tower (four layers at the
# smallest shape) over a dirt disc, controller facing south. Formed, the electric farmer pays
# 64 EU/t and every 5 ticks harvests a two-high sugar cane column (the jar's tall-crop
# data map; water beside its soil so it stands at this pin) into its output slots for
# exactly 320 EU, then plants a sapling from
# its inputs for another 320 EU; the steam farmer pays 32 mB of steam a tick and harvests
# every 40 ticks for exactly 1,280 mB. A steam farmer missing its centre pipe block does not
# form, spends nothing and harvests nothing until the block goes in. SELFTEST=farmer flips
# the electric harvest. (Cactus columns and wheat were probed first and rejected:
# cactus pops off dirt and sand at this pin (`e2e-0.1.10-default-red-cactus.log`) and
# wheat seeds roll 1-4 here (`e2e-0.1.10-default-red-wheatseeds.log`), so the in-game
# tall crop is sugar cane beside water, whose per-block loot is exactly one item.)
#
# Electric farmer planting mode (slice 55, deviation 30's second half): the electric
# farmer's default is ALTERNATING_LINES, so with two plantable types (an oak sapling
# slot 0, sugar cane slot 1 beside water) and two empty tiles in different lines, the
# even-line tile plants the sapling and the odd-line tile the cane with both inputs
# spent; the steam farmer's fixed AS_NEEDED plants the first type on both tiles and
# keeps the second. Cactus cannot be the pair (it pops off dirt and sand at this pin).
# One type on alternating lines still plants the first tile on one interval.
# SELFTEST=plantingmode flips the even-line type.
#
# Electric farmer quadrant mode (slice 56, deviation 30's last mode): QUADRANTS plants
# plantables[quadrant % size] around the block behind the controller (facing south the
# centre is (x, z-1), so x < centre and z >= centre is quadrant 2, x < centre and
# z < centre quadrant 3). The two tiles share one line (same x) but sit in different
# quadrants: under alternating lines both plant the same type (the differential), under
# quadrants the quadrant-2 tile plants the oak sapling and the quadrant-3 tile the birch
# sapling, one from each input. SELFTEST=quadrants flips the quadrant-2 type.
#
# Electric farmer seed planting (this slice, deviation 30's remaining half): a seed item
# plants the crop block its item names (item_block: wheat_seeds -> wheat), not a block
# carrying the seed's own id, and a crop stands on farmland (the 26.3 supports_crops
# tag), not on any farmer_dirt block. A dirt tile refuses the seed (nothing planted, no
# seed spent - the differential); the farmland tile takes it, leaving minecraft:wheat at
# age 0 and one seed less in the input. SELFTEST=seedplanting flips the planted crop.
#
# Electric farmer redstone control (slice 51, deviation 29's redstone half): upstream's
# FarmerBlockEntity.tick runs only when isEnabled() && isShapeValid(), and the electric
# twin's isEnabled() is its RedstoneControlComponent.doAllowNormalOperation. Two fresh
# farmers far from every other machine: A with a low-signal module (farmerrs) and a
# redstone block above its controller banks no process ticks, spends no FE and harvests
# nothing over 40 ticks; when the block leaves it harvests for exactly 320 EU (5 ticks x
# 64 EU) and its process reads 5/1200. B, with no module beside the same block, harvests
# (the differential). SELFTEST=farmerrs flips the blocked assertion.
#
# Electric farmer hydrating (slice 52, deviation 28's hydrating half): HydratingFarmerTask
# sets a farmland disc tile below moisture 7 to 7, paying 50 mB of water out of the water
# input on the every-tick interval (one operation a run). A formed farmer with a farmland
# tile at moisture 0 and 500 mB of water waters it to moisture 7 on a paid tick; its info
# line parses water 450 and FE = 32000 - 640 per process tick (64 EU a paid tick, still
# paid). A water-less twin pays the same ticks and leaves its farmland at moisture 0 (the
# differential). SELFTEST=hydrate flips the watered assertion.
#
# Electric farmer tilling (this slice, deviation 28's tilling half): TillingFarmerTask runs
# first in the task order; with its toggle on (farmertill, upstream's GUI checkbox) and 50 mB
# of water present (a simulate check - it spends no water) it turns the first dirt-tag tile
# a diamond hoe would change into farmland, one operation a run, and the hydrating task then
# waters it to moisture 7 for its 50 mB. A formed farmer over a sand disc with one dirt tile,
# toggled on and fed 500 mB of water, reads its tile as farmland[moisture=7] with water 450;
# a toggle-off twin keeps its dirt tile and its 500 mB (the differential), and a water-less
# toggle-on twin keeps its dirt tile too (the hasWater gate). SELFTEST=till flips the
# farmland assertion.
#
# Electric farmer fertilizing (deviation 28's fertilizing half): FertilizingFarmerTask scans
# the fluid inputs for a fertilizer (the jar's potency data map: npk 30 mB a charge, one
# grow every 10 process ticks) and bone-meals one growing crop per charge. Exactly 6,400 FE
# pays 10 ticks: a wheat tile at age 0 grows while info parses fertilizer 470 (500 - 30),
# and a fertilizer-less twin leaves its wheat at age 0 (the differential).
# SELFTEST=fertilize flips the grown assertion.
#
# Electric farmer enchantment module (deviation 29's enchantment half): the looting module
# is fitted with farmerenchant (upstream's GUI slot), worth level 1 and 32 EU a tick at LV.
# One paid tick then costs 96 EU (960 FE) against the plain twin's 64 (640), and the
# harvest tool it enchants carries looting + fortune, whose per-stack looting bonus raises
# eight two-block sugar cane harvests above the plain twin's exact 2 a column.
# SELFTEST=farmerenchant flips the raised-drops assertion.
#
# Large furnace family (slice 12): the batching multiblocks — a 3x3x3 shape per machine
# (fire-clay / bronze-plated layers on the steam furnace, heatproof casing around a coil
# layer on the electric furnace, plated-brick layers on the macerators), controller facing
# south. Formed, one batch cycle multiplies the recipe's inputs and outputs by the batch
# the inputs and output room allow (caps 8 steam, 16 electric macerator, 16/32 by the
# electric furnace's coil) at 75% of the EU: the steam furnace smelts 8 cobblestone for
# exactly 2,400 mB of steam, the electric furnace 6 for exactly 18,000 FE (then 8 on the
# kanthal tier for 24,000 FE), the electric macerator macerates 16 stone for exactly
# 24,000 FE and the steam macerator 8 stone for exactly 1,200 mB of steam. A steam furnace
# missing one fire-clay block does not form, spends nothing and smelts nothing until the
# block goes in. SELFTEST=large_furnace flips the steam-furnace product assertion.
#
# Processing array (slice 13): the multiplied electric multiblock whose slot takes whole
# machine blocks — the placed machine's block sets the recipe type and its count the batch
# cap (the small shape stacks 8). One electric canning machine in slot 4 fills one glass
# bottle from 350 mB of water for exactly 200 EU (2,000 FE, processingArrayEU 1.0), the
# bottle out through the container; a mis-shaped control (one top casing corner missing)
# does not form, spends nothing and takes nothing until the block goes in.
# SELFTEST=processing_array flips the filled-bottle assertion.
#
# Array brewery batch (slice 35, deviation 46): the same formed array with one
# electric brewery in slot 4 runs the runtime-resolved generated brewing row —
# 4 water bottles + 1 nether wart + exactly 1 mB of blazing essence -> 4 awkward
# potions in slot 2 for exactly 4,000 FE (batch capped at the one placed
# brewery, processingArrayEU 1.0) — while the empty-slot control with the same
# inputs and FE spends and takes nothing. SELFTEST=arraybatch flips the brewed
# assertion.
#
# Array generated canning/composter families (slice 47, deviation 46's deferred
# halves): with one electric canning machine in slot 4, 2 tin cans + 1 apple ->
# 2 canned food for exactly 2,000 FE (batch 1); with one electric composter,
# 4 pumpkin pies -> 2 bone meal for exactly 2,000 FE (batch 1); each empty-slot
# control with the same inputs and FE spends and takes nothing.
# SELFTEST=arraycanning flips the canned assertion; SELFTEST=arraycompost flips
# the composted one.
#
# Array generated canning bucket rows (this slice): with one electric canning
# machine in slot 4, 1,000 mB of honey + 1 empty bucket -> the honey bucket for
# exactly 2,000 FE (batch 1), the honey bucket then empties back to a bucket and
# 1,000 mB in the array's output tank, and water in the input tank with no
# bucket runs nothing. SELFTEST=arraybucket flips the filled-bucket assertion.
#
# Electric beacon (slice 14): the pyramid multiblock — a 3x3 metal layer (pipe casing
# at its centre) over a 5x5 steel-casing base at the smallest shape, controller on top.
# Formed with a clear beam it consumes a potion (the emptied bottle comes back out) and
# pays 256 EU a tick per effect, applying the effect to the players in range (30 at one
# layer) every 80 ticks. One LV buffer holds 12 paid ticks at 256 EU/t — less than the
# 80-tick application interval — so the buffer is kept filled until a boundary is paid,
# then left to spend to 0: the player reads minecraft:speed back through `ctl effects`
# with the applying fill parsed 32000 -> 0. Controls: a missing metal block (no
# shape), a stone over the beam (no beam), no FE at all (the potion is taken upstream's
# way but nothing is spent, applied or counted down), and a player 40 blocks out (the
# beacon pays and applies to nobody). SELFTEST=beacon flips the gated-refusal assertion (mojangtables gate).
#
# Machine chainer (slice 15): a straight-line link to 64 blocks — relays pass
# through with no inventory, machines join the chain, the first other block ends
# it. The chainer runs no cycle of its own and holds no buffer upstream; here
# its declared transit store forwards FE into each linked machine's buffer,
# capped per tick at 3x the LV cable transfer (768 EU = 7,680 FE). One cycle's
# FE (the canning machine's 200 EU = 2,000 FE) placed in the chainer reaches the
# chained canning machine, whose store spends back to 0 as the filled bottle
# comes out. Controls: a stone in the line (unlinked: the store stands and the
# target gets nothing), and the relay linked with an empty store (unpowered:
# nothing arrives). SELFTEST=chainer flips the filled-bottle assertion.
#
# Large configurable chest (slice 17): one pool of 54 pipe-IO slots open on
# every face (upstream has no per-face modes and no input/output routing —
# see notes.md deviation 40), per-slot insert/extract toggles and adjusted
# capacities saved per slot, and an auto-extract tick that pushes the
# pipe-extractable stacks into the neighbour on the configured output face.
# Five cobblestone pushed in through the west face land in slot 0; with the
# toggle still off the neighbouring chest stays empty; configured east with
# extract on, the tick empties slot 0 into the neighbour's slot 0. A slot
# configured closed is refused by the capability (the stack lands in slot
# 1), an all-closed chest stores nothing, and the stacks leave again
# through the item capability. SELFTEST=chest flips the moved assertion.
#
# Universal transformer (slice 18): one buffer of 200 * max(from,to) EU with
# EU conserved — the tiers gate acceptance and face routing, they do not
# scale the FE. Equal LV->LV (output north) filled 25,600 FE through the
# energy capability drains on the tick to the LV receiver west, but not to
# the MV hatch east (wrong tier) nor the LV receiver north (the output
# face). Step-up LV->MV with output west feeds only the west MV hatch —
# the MV hatch east (right tier, wrong face) stays empty. A superconductor
# pairing is refused (its capacity overflows the declared FE buffer).
# SELFTEST=transformer flips the equal-tier moved assertion.
#
# Lethal coil placer exclusion (slice 33): a coil placed BY HAND records the
# placing player (MI PlacedByComponent's saved "placer" UUID); with the
# players toggle on that placer keeps parsed 20.0 health over three paid hits
# while the in-box cow falls 10.0 -> 8.0 -> 6.0 -> 4.0 at exactly 40 FE a hit,
# and a setblock-placed coil (placer none) hurts the same player 20.0 -> 18.0
# as a non-placer. SELFTEST=lethal flips the placer leg.
#
# Lethal coil fake-player credit (slice 36, deviation 39 remainder): with a
# placer recorded, the hurt's direct/causing entity is the fake player
# "Tesla" built from that UUID (EIDamageTypes.teslaFakePlayer); the readout
# records `fake Tesla <uuid>` and the in-box cow dies at exactly 40 FE a hit
# with the placer kept at 20.0. SELFTEST=fakeplayer flips the credit assert.
#
# Lethal coil kill advancement (slice 37, deviation 39 remainder): a kill
# fires extended_industrialization:killed_by_lethal_tesla_coil on the real
# placer; the readout records killcrit passed|mismatch|none (cow mismatch,
# wither passed, placerless none). SELFTEST=killadvancement flips the
# wither passed assert.
#
# Lethal coil enchantment module (slice 38): the looting module fits the
# coil slot by hand use and surcharges each hit by 320 FE at the fixed LV
# tier (360 total vs the plain 40 module-less). SELFTEST=enchantmodule
# flips the 360 FE assert.
#
# Quantum behaviours (slice 42): the suitless fall drops parsed health, the
# full quantum set cancels the same fall at parsed 20.0 (MIArmorEffects'
# pieces/4 roll at the full set); the charged nano saber leaves a 100 hp
# golem at exactly 85.0 parsed where the quantum saber one-shots it by hit
# and by sweep. SELFTEST=quantum flips the quantum-armor assert.
# SELFTEST=sweep flips the travelling sweep's 10-block hit assert (slice 43).
# SELFTEST=toggles flips the wheel-path speedstep assert (slice 44).
#
# Slice 20 adds the steam chainsaw (a dry saw strips and fills from nothing;
# aimed at a water block it fills its 18,000 mB charge; two coal lit on the
# first strip, exactly one consumed, the burning saw spending water and burn
# ticks together at 5 a tick, and a dry saw topping up from a bucket in the
# inventory, which empties) and the robot auto feeder (a hunger-10 player
# with canned food and 2,560 FE is fed one, the tin can back; no-food, full
# and flat controls inert). SELFTEST=steamfeeder flips the one-coal
# assertion; SELFTEST=nestedfeeder flips the bundle-contents feed;
# SELFTEST=steamremainder flips the burnt fuel's crafting-remainder assertion.
#
#   GAME=<launcher-built horizon-client> [CTL=<horizon-ctl>] [CONTROL_GAME=<unmodded game>] \
#       [SELFTEST=1|filling] tools/e2e.sh
set -euo pipefail
export LC_ALL=C

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
# `/tmp` is a 7.5 GB tmpfs; the launcher's `env` exports a scratch root on /home and the campaign's
# rule is to honour it (`E2E_TMP`) rather than default to /tmp.
E2E_TMP=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$E2E_TMP/extended_industrialization-e2e.sock}
SELFTEST=${SELFTEST:-0}
# The hosted workflow exports SHOT_DIR (e2e-shots/); a local run leaves it unset and
# skips the vision leg.
SHOT_DIR=${SHOT_DIR:-}
KEEP=${KEEP:-0}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
CTL=${CTL:-$PORT/target/horizon-cargo/fast/horizon-ctl}
WORLD=ExtendedIndustrializationE2E
CONTROL_WORLD=ExtendedIndustrializationE2EControl
MACHINE=extended_industrialization:electric_canning_machine
# The machine under test, and a second one out of the way for the differential.
X=0
Y=100
Z=0
FAR_X=6

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL (set CTL=)" >&2; exit 1; }
if [ -z "$GAME" ]; then
    echo "missing GAME: this package's game is built by the launcher" >&2
    echo "  ports/tools/launcher-game.sh build extended_industrialization   # then GAME=<that horizon-client>" >&2
    exit 1
fi
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d "$E2E_TMP/extended_industrialization-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
# A native command is reached through player chat (`ctl command` runs the console path and skips
# the mod's `perform_command` hook).
say() { ctl chat "/$1" >/dev/null; }
fail() { ctl logs --lines 80 >&2 || true; echo "FAIL: $*" >&2; exit 1; }

# info X Y Z: the machine's line, after a fresh reply arrives. The reply goes to chat.
info() { # info X Y Z
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E " at $1,$2,$3:" | head -1)
    say "extended_industrialization info $1 $2 $3"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E " at $1,$2,$3:|No block entity there|not one of this mod's machines" | head -1)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-INFO $(jq -c '{chat,action_bar}' <<<"$out")"
}
expect_info() { # expect_info X Y Z SUBSTRING
    local line
    line=$(info "$1" "$2" "$3")
    echo "  info($1,$2,$3): $line"
    case "$line" in
        *"$4"*) ;;
        *) fail "expected /extended_industrialization info to say '$4', got '$line'" ;;
    esac
}
expect_no_info() { # expect_no_info X Y Z SUBSTRING
    local line
    line=$(info "$1" "$2" "$3")
    echo "  info($1,$2,$3): $line"
    case "$line" in
        *"$4"*) fail "expected /extended_industrialization info NOT to say '$4', got '$line'" ;;
    esac
}
# wait_chat SUBSTRING: the newest chat line containing SUBSTRING, after polling a few ticks.
wait_chat() { # wait_chat SUBSTRING
    local out line
    for _ in $(seq 1 20); do
        out=$(ctl messages 20)
        # `|| true`: under pipefail a not-yet-arrived reply makes grep fail, and that must
        # mean "poll again", not exit the script before the reply can arrive.
        line=$(jq -r '.chat[]' <<<"$out" | grep -F "$1" | tail -1) || true
        if [ -n "$line" ]; then
            echo "$line"
            return 0
        fi
        ctl wait 3 >/dev/null
    done
    echo "NO-CHAT $(jq -c '.chat' <<<"$out")"
}

# energy_of LINE: the number before "/32000".
energy_of() { sed -nE 's/.*: ([0-9]+)\/[0-9]+ FE .*/\1/p' <<<"$1"; }
# capacity_of LINE: the number after "/".
capacity_of() { sed -nE 's/.*: [0-9]+\/([0-9]+) FE .*/\1/p' <<<"$1"; }
# rate_of LINE: the panel's FE a tick.
rate_of() { sed -nE 's/.*rate ([0-9]+) FE\/t.*/\1/p' <<<"$1"; }
# cell_of LINE: the cell text, e.g. "extended_industrialization:lv_photovoltaic_cell (lv)
# 12000/12000 left, 32 EU/t, match yes" (`cell ` alone is inside `photovoltaic_cell`, so the
# separator the line uses is the one that is matched).
cell_of() { sed -nE 's/.*, cell (.+), water .*/\1/p' <<<"$1"; }
# tick_of LINE: the world game time the readout carries.
tick_of() { sed -nE 's/.*t=([0-9]+).*/\1/p' <<<"$1"; }
# progress_of LINE: the number before "/1000".
progress_of() { sed -nE 's/.*progress ([0-9]+)\/1000.*/\1/p' <<<"$1"; }
# in_mb LINE: the millibuckets in tank 0, 0 when it is empty.
in_mb() { sed -nE 's/.*in: ([0-9]+) mB of minecraft:water.*/\1/p' <<<"$1"; }
# out_mb LINE: the millibuckets in tank 1, 0 when it is empty.
out_mb() { sed -nE 's/.*out: ([0-9]+) mB of minecraft:water.*/\1/p' <<<"$1"; }
# honey_in_mb LINE: the millibuckets of honey in tank 0.
honey_in_mb() { sed -nE 's/.*in: ([0-9]+) mB of extended_industrialization:honey.*/\1/p' <<<"$1"; }
# honey_out_mb LINE: the millibuckets of honey in tank 1.
honey_out_mb() { sed -nE 's/.*out: ([0-9]+) mB of extended_industrialization:honey.*/\1/p' <<<"$1"; }
# distilled_in_mb LINE: the millibuckets of distilled water in tank 0.
distilled_in_mb() { sed -nE 's/.*in: ([0-9]+) mB of extended_industrialization:distilled_water.*/\1/p' <<<"$1"; }
# distilled_out_mb LINE: the millibuckets of distilled water in tank 1.
distilled_out_mb() { sed -nE 's/.*out: ([0-9]+) mB of extended_industrialization:distilled_water.*/\1/p' <<<"$1"; }
# extractor_honey_of LINE: the millibuckets in an extractor's tank.
extractor_honey_of() { sed -nE 's/.*honey ([0-9]+)\/[0-9]+ mB of extended_industrialization:honey.*/\1/p' <<<"$1"; }
# extractor_fe_of LINE: an extractor's buffer FE.
extractor_fe_of() { sed -nE 's/.* ([0-9]+)\/32000 FE.*/\1/p' <<<"$1"; }
# pumping_of LINE: an extractor's banked pumping ticks.
pumping_of() { sed -nE 's/.*pumping ([0-9]+)\/100.*/\1/p' <<<"$1"; }
# hive_of LINE: an extractor readout's hive level ("none" when no hive is in front).
hive_of() { sed -nE 's/.*hive ([0-9]+|none),.*/\1/p' <<<"$1"; }
# hive_level_of X Y Z: the honey_level property of the block at a position.
hive_level_of() { ctl block "$1" "$2" "$3" | jq -r '.state // empty' | sed -nE 's/.*honey_level=([0-9]).*/\1/p'; }
# harvester_output_of LINE: an extractor's or waste collector's configured output face word.
harvester_output_of() { sed -nE 's/.*output ([a-z]+),.*/\1/p' <<<"$1"; }
# steel_steam_of LINE: the millibuckets in a steel extractor's steam input tank.
steel_steam_of() { sed -nE 's/.*steam ([0-9]+)\/[0-9]+ mB of extended_industrialization:steam.*/\1/p' <<<"$1"; }
# slot_of LINE INDEX: the text of slot INDEX, e.g. "minecraft:glass_bottle x1" or "empty".
slot_of() { sed -nE "s/.*slots \[.*$2=([^],]+).*/\1/p" <<<"$1"; }
# steam_of LINE: the millibuckets in a boiler's output tank.
steam_of() { sed -nE 's/.*steam ([0-9]+)\/[0-9]+ mB of extended_industrialization:steam.*/\1/p' <<<"$1"; }
# water_of LINE: the millibuckets in a boiler's input tank, 0 when it is empty.
water_of() { sed -nE 's/.*water ([0-9]+) mB of minecraft:water.*/\1/p' <<<"$1"; }
# steam_capacity_of LINE: the steam tank's size.
steam_capacity_of() { sed -nE 's/.*steam [0-9]+\/([0-9]+) mB of extended_industrialization:steam.*/\1/p' <<<"$1"; }
# rate_mb_of LINE: a boiler's steam a tick.
rate_mb_of() { sed -nE 's/.*rate ([0-9]+) mB\/t.*/\1/p' <<<"$1"; }
# calcification_of LINE: the calcification percentage the readout prints.
calcification_of() { sed -nE 's/.*calcification ([0-9]+)%.*/\1/p' <<<"$1"; }
# drained_of REPLY: the millibuckets a `fluiddrain` reply says it took.
drained_of() { sed -nE 's/.*Extracted ([0-9]+) mB of .*/\1/p' <<<"$1"; }
# cell_left_of LINE: the ticks a panel's cell has left, from "<n>/12000 left".
cell_left_of() { sed -nE 's/.*cell .* ([0-9]+)\/[0-9]+ left.*/\1/p' <<<"$1"; }
# manure_in_of LINE: the millibuckets of manure in a composter's input tank.
manure_in_of() { sed -nE 's/.*in: ([0-9]+) mB of extended_industrialization:manure.*/\1/p' <<<"$1"; }
# composted_out_of LINE: the millibuckets of composted manure in a composter's output tank.
composted_out_of() { sed -nE 's/.*out: ([0-9]+) mB of extended_industrialization:composted_manure.*/\1/p' <<<"$1"; }
# manure_out_of LINE: the millibuckets of manure in a canning machine's output tank.
manure_out_of() { sed -nE 's/.*out: ([0-9]+) mB of extended_industrialization:manure.*/\1/p' <<<"$1"; }
# essence_in_of LINE: the millibuckets of blazing essence in a brewery's input tank.
essence_in_of() { sed -nE 's/.*in: ([0-9]+) mB of extended_industrialization:blazing_essence.*/\1/p' <<<"$1"; }
# panel_distilled_of LINE: the millibuckets of distilled water in a panel's tank.
panel_distilled_of() { sed -nE 's/.*water distilled water ([0-9]+) mB.*/\1/p' <<<"$1"; }
# panel_output_of LINE: a panel's configured output face word.
panel_output_of() { sed -nE 's/.*output ([a-z]+),.*/\1/p' <<<"$1"; }
# panel_redstone_of LINE: a panel's redstone control mode word.
panel_redstone_of() { sed -nE 's/.*redstone ([a-z]+) signal.*/\1/p' <<<"$1"; }
# panel_signal_of LINE: the live neighbor signal the panel reads ("high"/"low").
panel_signal_of() { sed -nE 's/.*signal (high|low) allowed.*/\1/p' <<<"$1"; }
# panel_allowed_of LINE: whether the redstone control allows the generator now.
panel_allowed_of() { sed -nE 's/.*allowed (yes|no),.*/\1/p' <<<"$1"; }
# distilled_water_of LINE: the millibuckets of distilled water in a boiler's input tank.
distilled_water_of() { sed -nE 's/.*water ([0-9]+) mB of extended_industrialization:distilled_water.*/\1/p' <<<"$1"; }
# waste_manure_of LINE: the millibuckets of manure in a waste collector's output tank.
waste_manure_of() { sed -nE 's/.*manure ([0-9]+)\/[0-9]+ mB of extended_industrialization:manure.*/\1/p' <<<"$1"; }
# waste_pumping_of LINE: a waste collector's banked pumping ticks.
waste_pumping_of() { sed -nE 's/.*pumping ([0-9]+)\/[0-9]+, animals.*/\1/p' <<<"$1"; }
# animals_of LINE: the animals counted over a waste collector.
animals_of() { sed -nE 's/.*animals ([0-9]+),.*/\1/p' <<<"$1"; }
# waste_redstone_of LINE: an electric waste collector's redstone control mode word.
waste_redstone_of() { sed -nE 's/.*redstone ([a-z]+) signal.*/\1/p' <<<"$1"; }
# waste_signal_of LINE: the live neighbor signal the waste collector reads ("high"/"low").
waste_signal_of() { sed -nE 's/.*signal (high|low) allowed.*/\1/p' <<<"$1"; }
# waste_allowed_of LINE: whether the redstone control allows the pump now.
waste_allowed_of() { sed -nE 's/.*allowed (yes|no),.*/\1/p' <<<"$1"; }
# farmer_formed_of LINE: whether a farmer's shape currently matches.
farmer_formed_of() { sed -nE 's/.*formed (yes|no),.*/\1/p' <<<"$1"; }
# farmer_shape_of LINE: the matched farmer shape index ("-" when unformed).
farmer_shape_of() { sed -nE 's/.*shape ([0-9-]+),.*/\1/p' <<<"$1"; }
# farmer_process_of LINE: a farmer's banked process ticks.
farmer_process_of() { sed -nE 's/.*process ([0-9]+)\/1200.*/\1/p' <<<"$1"; }
# farmer_water_of LINE: the millibuckets of water in a farmer's water tank.
farmer_water_of() { sed -nE 's/.*water ([0-9]+) mB of minecraft:water.*/\1/p' <<<"$1"; }
# farmer_redstone_of LINE: an electric farmer's redstone control mode word.
farmer_redstone_of() { sed -nE 's/.*redstone ([a-z]+) signal.*/\1/p' <<<"$1"; }
# farmer_signal_of LINE: the live neighbor signal the farmer reads ("high"/"low").
farmer_signal_of() { sed -nE 's/.*signal (high|low) allowed.*/\1/p' <<<"$1"; }
# farmer_allowed_of LINE: whether the redstone control allows the farmer's tick now.
farmer_allowed_of() { sed -nE 's/.*allowed (yes|no),.*/\1/p' <<<"$1"; }
# farmer_fertilizer_of LINE: the millibuckets in a farmer's fertilizer tank.
farmer_fertilizer_of() { sed -nE 's/.*fertilizer ([0-9]+) mB of .*/\1/p' <<<"$1"; }
# farmer_enchant_of LINE: an electric farmer's enchantment module and level
# ("<module id>:<level>", "none:0" without a module).
farmer_enchant_of() {
    local module level
    module=$(sed -nE 's/.*enchant ([^ ,]+).*/\1/p' <<<"$1")
    level=$(sed -nE 's/.*enchant [^ ,]+ level ([0-9]+).*/\1/p' <<<"$1")
    printf '%s:%s' "$module" "${level:-0}"
}
# farmer_planting_of LINE: a farmer's planting mode word (as_needed|alternating_lines).
farmer_planting_of() { sed -nE 's/.*planting ([a-z_]+),.*/\1/p' <<<"$1"; }
# farmer_tilling_of LINE: a farmer's tilling toggle word (on|off).
farmer_tilling_of() { sed -nE 's/.*tilling (on|off),.*/\1/p' <<<"$1"; }
# batch_shape_of LINE: the matched shape index of a batch machine ("-" when unformed).
batch_shape_of() { sed -nE 's/.*shape ([0-9-]+),.*/\1/p' <<<"$1"; }
# batch_of LINE: the active run's batch multiplier.
batch_of() { sed -nE 's/.*batch ([0-9]+),.*/\1/p' <<<"$1"; }
# beacon_beam_of LINE: whether the beacon's beam column is clear.
beacon_beam_of() { sed -nE 's/.*beam (yes|no),.*/\1/p' <<<"$1"; }
# beacon_remaining_of LINE: the loaded potion run's remaining ticks.
beacon_remaining_of() { sed -nE 's/.*remaining ([0-9]+)\/[0-9]+,.*/\1/p' <<<"$1"; }
# beacon_total_of LINE: the loaded potion run's total ticks.
beacon_total_of() { sed -nE 's/.*remaining [0-9]+\/([0-9]+),.*/\1/p' <<<"$1"; }
# chainer_links_of LINE: how many connections the chainer's chain holds.
chainer_links_of() { sed -nE 's/.*links ([0-9]+),.*/\1/p' <<<"$1"; }
# chainer_relays_of LINE: how many of the chain's links are relays.
chainer_relays_of() { sed -nE 's/.*relays ([0-9]+),.*/\1/p' <<<"$1"; }
# chainer_fail_of LINE: the position that failed the chain ("-" when none).
chainer_fail_of() { sed -nE 's/.*fail ([^,]+),.*/\1/p' <<<"$1"; }
# tesla_link_of LINE: a receiver readout's link state.
tesla_link_of() { sed -nE 's/.*link ([a-z_]+),.*/\1/p' <<<"$1"; }
# tesla_receivers_of LINE: how many receivers a transmitter would feed now.
tesla_receivers_of() { sed -nE 's/.*receivers ([0-9]+),.*/\1/p' <<<"$1"; }
# tool_fe_of LINE: the FE a held electric tool's readout carries (also defined
# at the nano-suit phase; the tesla handheld phase parses it earlier).
tool_fe_of() { sed -nE 's/.*held: ([0-9]+)\/.*/\1/p' <<<"$1"; }
# chest_filled_of LINE: how many of the chest's 54 slots hold something.
chest_filled_of() { sed -nE 's/.*filled ([0-9]+)\/54.*/\1/p' <<<"$1"; }
# chest_output_of LINE: the chest's configured output face word.
chest_output_of() { sed -nE 's/.*output ([a-z]+),.*/\1/p' <<<"$1"; }
# chest_extract_of LINE: yes/no, whether the auto-extract toggle is on.
chest_extract_of() { sed -nE 's/.*extract (yes|no),.*/\1/p' <<<"$1"; }
# transformer_from_of / transformer_to_of LINE: the tier words of a
# transformer's info line.
transformer_from_of() { sed -nE 's/.*from ([a-z]+) to [a-z]+,.*/\1/p' <<<"$1"; }
transformer_to_of() { sed -nE 's/.*, from [a-z]+ to ([a-z]+),.*/\1/p' <<<"$1"; }
# transformer_routing_of LINE: step-up/step-down from the info line.
transformer_routing_of() { sed -nE 's/.*, (step-up|step-down)(, redstone [a-z]+)?, t=.*/\1/p' <<<"$1"; }
# chest_slot_of LINE N: slot N's text from the 54-slot list (split on ", " so
# slot 10 is never mistaken for slot 0).
chest_slot_of() {
    local list=${1##*slots \[}
    list=${list%%]*}
    printf '%s' "$list" | tr ',' '\n' | sed -nE "s/^ ?$2=//p" | head -1
}

# put_slot X Y Z INDEX ITEM [COUNT]: fill one of the machine's slots through the container
# capability, the way vanilla's `/item replace block` reaches any container. The reply is printed so
# a refused capability is visible in the log.
put_slot() { # put_slot X Y Z INDEX ITEM [COUNT]
    local reply
    reply=$(ctl command "item replace block $1 $2 $3 container.$4 with $5 ${6:-1}" 2>&1 || true)
    echo "  item replace container.$4 <- $5: $reply"
    case "$reply" in
        *'"ok":true'*|*"Replaced"*) ;;
        *) fail "the machine's slot $4 is not reachable as a container: $reply" ;;
    esac
}

# put_water_potions X Y Z: four water bottles in slot 0. Vanilla potions stack to 1, so
# `/item replace … 4` refuses ("can only stack up to 1"); place one, then set its count in
# the block entity's items through `/data modify`, which the machine's slots read back (the
# recipe machines' slots hold a full stack, as the brewery's 4-potion runs require).
put_water_potions() { # put_water_potions X Y Z
    put_slot "$1" "$2" "$3" 0 'minecraft:potion[minecraft:potion_contents={potion:"minecraft:water"}]'
    local reply
    reply=$(ctl command "data modify block $1 $2 $3 Items[{Slot:0b}].count set value 4" 2>&1 || true)
    echo "  data modify slot 0 count <- 4: $reply"
    case "$reply" in
        *"Modified block data"*) ;;
        *) fail "the water bottles' count could not be set to 4: $reply" ;;
    esac
    ctl wait 4
}

cleanup() {
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
}
finish() { local rc=$?; cleanup; echo "EXIT:$rc"; return $rc; }
trap finish EXIT
trap 'echo "FAIL: the command at line $LINENO exited $?" >&2' ERR

launch() {
    rm -f "$SOCK"
    cd "$SCRATCH"
    "$CTL" --socket "$SOCK" launch \
        --game "$GAME" --world "$WORLD" --seed 20261105 --creative --headless --wait \
        --resources "$RES" >/dev/null
    ctl wait-ready 120 >/dev/null
    ctl wait 40 >/dev/null
}

arena() {
    ctl tp 0.5 101 3.5 >/dev/null
    ctl wait 20
    ctl command "fill -8 99 -8 24 99 24 minecraft:stone" >/dev/null
    ctl command "fill -8 100 -8 24 110 24 minecraft:air" >/dev/null
    # A shaft to y=160 above the solar panels' column, so `canSeeSky` is true and only the block the
    # sky test places can cover them.
    ctl command "fill 3 100 -1 8 160 1 minecraft:air" >/dev/null
    ctl command "kill @e[type=!player]" >/dev/null
    # No natural mob spawns for the whole run: the survival breaks at the end
    # stand the player still for long stretches, and a creeper killed them
    # twice in slice 17's legs (the `-red-creeper` logs). Summoned animals
    # (the waste collectors' cows) are unaffected.
    ctl command "gamerule spawn_mobs false" >/dev/null
    ctl tp 0.5 100 3.5 >/dev/null
    ctl wait 20
    local y feet floor
    y=$(ctl state | jq -r '.player.position[1] // 0')
    feet=$(ctl block 0 100 3 | jq -r '.name // .block // empty')
    floor=$(ctl block 0 99 3 | jq -r '.name // .block // empty')
    echo "  arena: y=$y floor(0,99,3)=$floor feet(0,100,3)=$feet"
    awk -v y="$y" 'BEGIN { exit !(y >= 99.9) }' || fail "the player is not on the arena floor (y=$y)"
    [ "$feet" = "minecraft:air" ] || fail "the arena volume is not clear ($feet at 0,100,3)"
    [ "$floor" = "minecraft:stone" ] || fail "the arena floor is missing ($floor at 0,99,3)"
}

control() {
    [ -n "$CONTROL_GAME" ] || return 0
    echo "== control: an unmodded game knows neither id =="
    rm -f "$SOCK"
    cd "$SCRATCH"
    "$CTL" --socket "$SOCK" launch \
        --game "$CONTROL_GAME" --world "$CONTROL_WORLD" --seed 20261105 --creative --headless --wait \
        --resources "$RES" >/dev/null
    ctl wait-ready 120 >/dev/null
    ctl wait 20
    local reply id
    for id in "$MACHINE" extended_industrialization:lv_solar_panel \
              extended_industrialization:hv_solar_panel \
              extended_industrialization:bronze_solar_boiler \
              extended_industrialization:steel_solar_boiler \
              extended_industrialization:electric_honey_extractor \
              extended_industrialization:steel_honey_extractor \
              extended_industrialization:bronze_composter \
              extended_industrialization:steel_composter \
              extended_industrialization:electric_composter \
              extended_industrialization:steel_brewery \
              extended_industrialization:electric_brewery \
              extended_industrialization:bronze_waste_collector \
              extended_industrialization:steel_waste_collector \
              extended_industrialization:electric_waste_collector \
              extended_industrialization:steam_farmer \
              extended_industrialization:electric_farmer \
              extended_industrialization:large_steam_furnace \
              extended_industrialization:large_electric_furnace \
              extended_industrialization:large_steam_macerator \
              extended_industrialization:large_electric_macerator \
              extended_industrialization:processing_array \
              extended_industrialization:electric_beacon \
              extended_industrialization:machine_chainer \
              extended_industrialization:machine_chainer_relay \
              extended_industrialization:tesla_tower \
              extended_industrialization:tesla_coil \
              extended_industrialization:tesla_receiver \
              extended_industrialization:lv_tesla_receiver_hatch \
              extended_industrialization:mv_tesla_receiver_hatch \
              extended_industrialization:hv_tesla_receiver_hatch \
              extended_industrialization:ev_tesla_receiver_hatch \
              extended_industrialization:copper_tesla_winding \
              extended_industrialization:electrum_tesla_winding \
              extended_industrialization:aluminum_tesla_winding \
              extended_industrialization:annealed_copper_tesla_winding \
              extended_industrialization:superconductor_tesla_winding \
              extended_industrialization:polished_silver_machine_casing \
              extended_industrialization:large_configurable_chest \
              extended_industrialization:universal_transformer; do
        reply=$(ctl command "setblock 0 100 0 $id" 2>&1 || true)
        echo "  setblock without the package ($id): $reply"
        case "$reply" in
            *"Unknown block"*) ;;
            *) fail "an unmodded game placed $id ($reply)" ;;
        esac
    done
    reply=$(ctl command "give @s extended_industrialization:lv_photovoltaic_cell" 2>&1 || true)
    echo "  give an unknown cell without the package: $reply"
    case "$reply" in
        *Unknown*|*unknown*|*invalid*) ;;
        *) fail "an unmodded game gave an unknown cell ($reply)" ;;
    esac
    ctl quit >/dev/null 2>&1 || true
}

# capture_frames: the vision evidence for this slice, in the same e2e run. The
# default session is --headless (no renderer, no screenshots), so this relaunches
# the saved world --offscreen (renders without a window; the hosted runner has
# Xvfb + lavapipe) and captures the solar panel auto-output scene the phases
# above asserted. A failure here is recorded with its exact reason, never a
# silent skip; the PNG is read-open and deleted by the slice agent afterwards.
capture_frames() {
    [ -n "$SHOT_DIR" ] || return 0
    mkdir -p "$SHOT_DIR"
    echo "== vision: one frame of the solar panel scene (offscreen) =="
    rm -f "$SOCK"
    if ! ( cd "$SCRATCH" && "$CTL" --socket "$SOCK" launch \
            --game "$GAME" --world "$WORLD" --seed 20261105 --creative --offscreen --wait \
            --resources "$RES" >/dev/null ); then
        echo "  OFFSCREEN_FAIL: the offscreen launch exited non-zero; no frame captured"
        return 0
    fi
    ctl wait-ready 120 >/dev/null 2>&1 || true
    # A main leg that ended with the player dead saves that into the world, and
    # the relaunch then draws the death screen over every frame. Respawn first
    # (the scenarios below tp the camera themselves); alive, it refuses and
    # changes nothing.
    ctl respawn >/dev/null 2>&1 || true
    ctl wait 60 >/dev/null
    ctl tp 8.5 100 3.5 >/dev/null 2>&1 || true
    ctl wait 10
    ctl look-at 8.5 100.5 1.5 >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/solar-autooutput.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/solar-autooutput.png ($(stat -c %s "$SHOT_DIR/solar-autooutput.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no frame captured"
    fi
    # The extractor redstone scene: the gated machine beside its hive with a redstone
    # block next to it (the scene the redstone-control phase above asserted). Re-placed
    # because later phases reuse these coordinates.
    ctl command "setblock 2 100 4 extended_industrialization:electric_honey_extractor[facing=east]" >/dev/null 2>&1 || true
    ctl command "setblock 3 100 4 minecraft:beehive[facing=west,honey_level=3]" >/dev/null 2>&1 || true
    ctl command "setblock 2 100 5 minecraft:redstone_block" >/dev/null 2>&1 || true
    ctl tp 0.5 100 6.5 >/dev/null 2>&1 || true
    ctl wait 10
    ctl look-at 2.5 100.5 4.5 >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/extractor-redstone.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/extractor-redstone.png ($(stat -c %s "$SHOT_DIR/extractor-redstone.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no extractor frame captured"
    fi
    # The extractor auto-extract scene: the machine beside its hive with its honey output
    # neighbour (the canning machine) to the north, the scene the auto-extract phase asserted.
    ctl command "setblock 6 100 9 extended_industrialization:electric_canning_machine" >/dev/null 2>&1 || true
    ctl command "setblock 7 100 10 minecraft:beehive[facing=west,honey_level=3]" >/dev/null 2>&1 || true
    ctl command "setblock 6 100 10 extended_industrialization:electric_honey_extractor[facing=east]" >/dev/null 2>&1 || true
    ctl tp 4.5 100 10.5 >/dev/null 2>&1 || true
    ctl wait 10
    ctl look-at 6.5 100.5 9.5 >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/extractor-autoextract.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/extractor-autoextract.png ($(stat -c %s "$SHOT_DIR/extractor-autoextract.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no extractor auto-extract frame captured"
    fi
    # The waste collector redstone scene: the gated electric collector beside its redstone
    # block (the scene the waste redstone phase above asserted).
    ctl command "setblock 0 100 8 extended_industrialization:electric_waste_collector" >/dev/null 2>&1 || true
    ctl command "setblock 0 100 7 minecraft:redstone_block" >/dev/null 2>&1 || true
    ctl tp -1.5 100 8.5 >/dev/null 2>&1 || true
    ctl wait 10
    ctl look-at 0.5 100.5 8.5 >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/waste-redstone.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/waste-redstone.png ($(stat -c %s "$SHOT_DIR/waste-redstone.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no waste collector frame captured"
    fi
    # The farmer redstone scene: the gated farmer tower with its redstone block above the
    # controller (the scene the farmer redstone phase above asserted). The tower, disc and
    # block persist from the main leg at (200,104,200); only the camera moves there (the
    # console tp loads the far chunk, ctl tp would not).
    ctl command "tp @s 200.5 104 203.5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl look-at 200.5 104.5 200.5 >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/farmer-redstone.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-redstone.png ($(stat -c %s "$SHOT_DIR/farmer-redstone.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no farmer frame captured"
    fi
    # The farmer hydrating scene: the water-fed farmer tower with its farmland disc tile
    # (moisture 7) in front of it, the scene the hydrating phase above asserted.
    ctl command "tp @s $((FHA_X + 1)).5 105 $((FHA_Z + 4)).5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl look-at "${FA_TILE_X}.5" 103.5 "${FA_TILE_Z}.5" >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/farmer-hydrating.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-hydrating.png ($(stat -c %s "$SHOT_DIR/farmer-hydrating.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no hydrating farmer frame captured"
    fi
    # The farmer fertilizing scene: the npk-fed farmer tower with its grown wheat tile,
    # the scene the fertilizing phase above asserted.
    ctl command "tp @s $((FEA_X + 1)).5 105 $((FEA_Z + 4)).5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl look-at "${FEA_TILE_X}.5" 104.5 "${FEA_TILE_Z}.5" >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/farmer-fertilizing.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-fertilizing.png ($(stat -c %s "$SHOT_DIR/farmer-fertilizing.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no fertilizing farmer frame captured"
    fi
    # The farmer planting-mode scene: the quadrants farmer with the oak sapling on its
    # quadrant-2 tile and the birch sapling on its quadrant-3 tile (same line), the scene
    # the quadrant phase above asserted.
    ctl command "tp @s $((FPM_X - 5)).5 105 $((FPM_Z + 3)).5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl look-at "$((FPM_X - 3)).5" 104.8 "$((FPM_Z - 2)).5" >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/farmer-planting.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-planting.png ($(stat -c %s "$SHOT_DIR/farmer-planting.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no planting-mode farmer frame captured"
    fi
    # The farmer seed-planting scene: the wheat a seed planted on its farmland tile
    # beside the dirt tile it refused (the scene the seed phase above asserted).
    ctl command "tp @s $((FSF_X + 1)).5 105 $((FSF_Z + 3)).5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl look-at "${FSF_X}.5" 104.2 "${FSF_Z}.5" >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/farmer-seedplanting.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-seedplanting.png ($(stat -c %s "$SHOT_DIR/farmer-seedplanting.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no seed-planting farmer frame captured"
    fi
    # The farmer top-up scene: the sweet berry bush planted on the dirt tile (the scene
    # the top-up phase asserted, its last case). The tp runs first: the console tp loads
    # the far chunk the setblocks then write (the vision leg starts near spawn), and the
    # camera stands four blocks up so the 1x1 pit's near wall does not hide the short
    # age-0 bush.
    ctl command "tp @s $((FTX + 1)).5 104 $((FTZ + 3)).5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl command "setblock $FTX 103 $FTZ minecraft:dirt" >/dev/null 2>&1 || true
    ctl command "setblock $FTX 104 $FTZ minecraft:sweet_berry_bush[age=0]" >/dev/null 2>&1 || true
    ctl wait 10
    TOPUP_SHOT=$(ctl block "$FTX" 104 "$FTZ" | jq -r '.name // .block // empty' 2>/dev/null || true)
    echo "  top-up scene cell: $TOPUP_SHOT"
    # Up four blocks for the last ticks only: the player falls, so a high tp waits no longer
    # than the look and the shot need.
    ctl tp $((FTX + 1)).5 108 $((FTZ + 3)).5 >/dev/null 2>&1 || true
    ctl look-at "${FTX}.5" 104.3 "${FTZ}.5" >/dev/null 2>&1 || true
    ctl wait 2
    if ctl screenshot "$SHOT_DIR/farmer-topplant.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-topplant.png ($(stat -c %s "$SHOT_DIR/farmer-topplant.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no top-up farmer frame captured"
    fi
    # The farmer's larger shape scene: the size-1 tower and the sapling it planted on a
    # disc tile beyond the size-0 radius (the scene the shapes phase asserted).
    ctl command "tp @s $((FS1_X + 5)).5 105 $((FS1_Z + 4)).5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl look-at "$((FS1_X + 5)).5" 104.3 "$((FS1_Z - 3)).5" >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/farmer-shapes.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-shapes.png ($(stat -c %s "$SHOT_DIR/farmer-shapes.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no farmer shape frame captured"
    fi
    # The steam farmer's larger shape scene: the size-1 steam tower and the sugar cane it
    # planted on the far disc tile (the scene the steam shapes phase asserted).
    ctl command "tp @s $((FS2_X + 5)).5 105 $((FS2_Z + 4)).5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl look-at "$((FS2_X + 5)).5" 104.3 "$((FS2_Z - 3)).5" >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/farmer-steam-shapes.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-steam-shapes.png ($(stat -c %s "$SHOT_DIR/farmer-steam-shapes.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no steam farmer shape frame captured"
    fi
    # The farmer tilling scene: the tilled farmland tile (moisture 7) under the
    # toggle-on farmer, the scene the tilling phase above asserted.
    ctl command "tp @s $((FTA_X + 1)).5 105 $((FTA_Z + 4)).5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl look-at "${FTA_X}.5" 103.5 "${FTA_TILE_Z}.5" >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/farmer-tilling.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-tilling.png ($(stat -c %s "$SHOT_DIR/farmer-tilling.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no tilling farmer frame captured"
    fi
    # The farmer trample scene: the tilling farmer's disc tile still farmland (moisture 7)
    # beside the toggle-off twin's trampled dirt tile (the scene the trample phase asserted).
    ctl command "tp @s $((FSTA_X + 1)).5 105 $((FSTA_Z + 4)).5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl look-at "${FSTA_X}.5" 103.5 "${FST_TILE_Z}.5" >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/farmer-trample.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-trample.png ($(stat -c %s "$SHOT_DIR/farmer-trample.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no trample farmer frame captured"
    fi
    # The farmer growing-plant scene: the water tile where the two-high kelp column was
    # harvested beside the standing one-high control (the scene the kelp phase asserted).
    ctl command "tp @s $((FGP_X + 1)).5 108 $((FGP_Z + 6)).5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl look-at "${FGA_X}.5" 104 "${FGA_Z}.5" >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/farmer-growingplant.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-growingplant.png ($(stat -c %s "$SHOT_DIR/farmer-growingplant.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no growing-plant farmer frame captured"
    fi
    # The farmer tree scene: the sapling tile and the grown trunk where the trees were
    # harvested, beside the standing one-log control (the scene the tree phase asserted).
    ctl command "tp @s $((FT_X + 1)).5 108 $((FT_Z + 6)).5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl look-at "${FTA_X}.5" 104.5 "${FTA_Z}.5" >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/farmer-treeharvest.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-treeharvest.png ($(stat -c %s "$SHOT_DIR/farmer-treeharvest.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no tree farmer frame captured"
    fi
    # The farmer output auto-extract scene: the farmer tower with the chest on its south
    # output face (the scene the auto-extract phase above asserted).
    ctl command "tp @s $((FO_X + 1)).5 105 $((FO_Z + 4)).5" >/dev/null 2>&1 || true
    ctl wait 20
    ctl look-at "${FO_X}.5" 104.5 "${FO_CZ}.5" >/dev/null 2>&1 || true
    ctl wait 10
    if ctl screenshot "$SHOT_DIR/farmer-autoextract.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-autoextract.png ($(stat -c %s "$SHOT_DIR/farmer-autoextract.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no farmer auto-extract frame captured"
    fi
    # The farmer's GUI surface: an empty-hand right click opens the mod menu,
    # its widget labels read the saved output face and slot 0's adjusted
    # capacity, and two widget presses round-trip through menu_button_click.
    ctl command "tp @s $((FO_X + 1)).5 105 $((FO_Z + 2)).5" >/dev/null 2>&1 || true
    ctl wait 10
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null 2>&1 || true
    ctl select 1 >/dev/null 2>&1 || true
    ctl look-at block "$FO_X" "$FO_Y" "$FO_Z" >/dev/null 2>&1 || true
    ctl wait 5
    ctl interact "$FO_X" "$FO_Y" "$FO_Z" >/dev/null 2>&1 || true
    ctl wait 15
    ui_labels=$(ctl ui | jq -r '[.widgets[] | .label] | join(" | ")')
    echo "  farmer GUI widgets before: $ui_labels"
    case "$ui_labels" in
        *"Output: east"*"Cap - 8"*) ;;
        *) fail "the farmer GUI did not show its saved output face and slot 0 cap: $ui_labels" ;;
    esac
    cap_id=$(ctl ui | jq -r '[.widgets[] | select(.label == "Cap + 8")] | first | .id // ""')
    [ -n "$cap_id" ] || fail "no Cap + widget on the farmer GUI: $ui_labels"
    ctl click "$cap_id" >/dev/null
    ctl wait 15
    ui_labels=$(ctl ui | jq -r '[.widgets[] | .label] | join(" | ")')
    echo "  farmer GUI widgets after Cap +: $ui_labels"
    case "$ui_labels" in *"Cap - 16"*) ;; *) fail "the Cap + widget did not step the cap to 16: $ui_labels" ;; esac
    gline=$(info "$FO_X" "$FO_Y" "$FO_Z")
    echo "  farmer after the GUI cap step: $gline"
    case "$gline" in *"caps [16, 64, 64, 64]"*) ;; *) fail "the GUI cap step did not save: $gline" ;; esac
    face_id=$(ctl ui | jq -r '[.widgets[] | select(.label == "Output: east")] | first | .id // ""')
    [ -n "$face_id" ] || fail "no Output widget on the farmer GUI: $ui_labels"
    ctl click "$face_id" >/dev/null
    ctl wait 15
    ui_labels=$(ctl ui | jq -r '[.widgets[] | .label] | join(" | ")')
    echo "  farmer GUI widgets after Output: $ui_labels"
    case "$ui_labels" in *"Output: down"*) ;; *) fail "the Output widget did not cycle east -> down: $ui_labels" ;; esac
    gline=$(info "$FO_X" "$FO_Y" "$FO_Z")
    echo "  farmer after the GUI face cycle: $gline"
    [ "$(harvester_output_of "$gline")" = down ] || fail "the GUI face cycle did not save: $gline"
    if ctl screenshot "$SHOT_DIR/farmer-gui.png" >/dev/null 2>&1; then
        echo "  screenshot written: $SHOT_DIR/farmer-gui.png ($(stat -c %s "$SHOT_DIR/farmer-gui.png") bytes)"
    else
        echo "  OFFSCREEN_FAIL: ctl screenshot failed under --offscreen; no farmer GUI frame captured"
    fi
    ctl close >/dev/null 2>&1 || true
    ctl command "setblock 0 100 8 minecraft:air" >/dev/null 2>&1 || true
    ctl command "setblock 0 100 7 minecraft:air" >/dev/null 2>&1 || true
    ctl quit >/dev/null 2>&1 || true
    sleep 2
}

PACKAGE=$PORT/extended_industrialization.hmod
if [ -f "$PACKAGE" ]; then
    echo "package: $PACKAGE, $(stat -c %s "$PACKAGE") bytes, sha256 $(sha256sum "$PACKAGE" | cut -d' ' -f1)"
fi
echo "game: $GAME"

echo "== launch (Overworld arena at y=100, the package's own content and code) =="
launch
arena
# ee172b7 advancement-tree probe: `advancement revoke` on a fresh player
# changes nothing, but it distinguishes "the shipped kill_wither advancement
# loaded into the tree" from "advancementNotFound" (the tree lacks it).
ADV_REVOKE=$(ctl command "advancement revoke @s only extended_industrialization:lethal_tesla_coil_kill_wither" 2>&1 || true)
echo "  advancement-tree probe: $ADV_REVOKE"

echo "== place the machine and read its four capabilities back =="
ctl command "setblock $X $Y $Z $MACHINE" >/dev/null
ctl wait 6
got=$(ctl block "$X" "$Y" "$Z" | jq -r '.name // .block // empty')
echo "  block($X,$Y,$Z) = $got"
[ "$got" = "$MACHINE" ] || fail "expected $MACHINE at $X,$Y,$Z, got '$got'"
line=$(info "$X" "$Y" "$Z")
echo "  fresh: $line"
[ "$(energy_of "$line")" = 0 ] || fail "a fresh machine holds FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "a fresh machine is mid-run: $line"
case "$line" in
    *"in: empty"*"out: empty"*) ;;
    *) fail "a fresh machine's tanks are not empty: $line" ;;
esac
for index in 0 1 2 3; do
    [ "$(slot_of "$line" "$index")" = empty ] || fail "slot $index is not empty on a fresh machine: $line"
done

echo "== control: with no FE the machine takes nothing and runs nothing =="
put_slot "$X" "$Y" "$Z" 0 minecraft:glass_bottle
ctl wait 40
line=$(info "$X" "$Y" "$Z")
echo "  after 40 ticks without FE: $line"
[ "$(energy_of "$line")" = 0 ] || fail "the machine made FE from nothing: $line"
[ "$(progress_of "$line")" = 0 ] || fail "a machine with no FE progressed: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "a machine with no FE has an active recipe: $line" ;;
esac
[ "$(slot_of "$line" 0)" = "minecraft:glass_bottle x1" ] \
    || fail "a machine with no FE took the bottle: $line"
echo "  the bottle stays and nothing runs"

echo "== the water tank fills through the declared fluid capability =="
say "extended_industrialization fluid 1000 $X $Y $Z water"
REPLY=$(wait_chat "Inserted")
echo "  fluid: $REPLY"
case "$REPLY" in
    "Inserted 1000 mB of minecraft:water into tank 0.") ;;
    *) fail "the fluid capability did not take 1000 mB: $REPLY" ;;
esac
line=$(info "$X" "$Y" "$Z")
echo "  after the fill: $line"
[ "$(in_mb "$line")" = 1000 ] || fail "the input tank does not hold 1000 mB: $line"

echo "== the buffer fills and the jar's filling recipe runs =="
say "extended_industrialization energy 32000 $X $Y $Z"
REPLY=$(wait_chat "Energy set to")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 32000 FE." ] || fail "the buffer did not take 32,000 FE: $REPLY"

# The run starts on the next tick: the bottle is taken, the water is spent and the buffer drops.
ctl wait 6
line=$(info "$X" "$Y" "$Z")
echo "  started: $line"
case "$line" in
    *"active extended_industrialization:canning_machine/filling/minecraft/water_bottle"*) ;;
    *) fail "the filling recipe did not start: $line" ;;
esac
[ "$(slot_of "$line" 0)" = empty ] || fail "the glass bottle was not taken at the start: $line"
[ "$(progress_of "$line")" -gt 0 ] || fail "the run has no progress: $line"
[ "$(energy_of "$line")" -lt 32000 ] || fail "the run spent no FE: $line"
[ "$(in_mb "$line")" = 650 ] || fail "the run did not take 350 mB at the start: $line"

# 25 ticks at 8 EU/t with 10 FE an EU; wait longer and read the result.
ctl wait 40
line=$(info "$X" "$Y" "$Z")
echo "  after the filling run: $line"
FILLED=$(slot_of "$line" 2)
echo "  produced: $FILLED"
if [ "$SELFTEST" = filling ]; then
    # The flipped assertion: it says the recipe gave nothing, which the run above disproves.
    [ "$FILLED" = "minecraft:potion(minecraft:water) x0" ] \
        || fail "SELFTEST: the filling recipe gave $FILLED, so the assertion is alive"
fi
case "$FILLED" in
    "minecraft:potion(minecraft:water) x1") ;;
    *) fail "expected a water bottle in output slot 2, got '$FILLED' ($line)" ;;
esac
[ "$(in_mb "$line")" = 650 ] || fail "the run did not spend 350 mB: $line"
[ "$(energy_of "$line")" -lt 32000 ] || fail "the run spent no FE: $line"
echo "  one bottle + 350 mB -> one water bottle, 350 mB consumed, the bottle consumed"

echo "== the jar's emptying recipe runs: one water bottle -> one glass bottle + 350 mB =="
# Take the produced bottle out of the output slot so the machine has room, and feed it back into
# the second input slot: the recipe's own item, through the container capability.
put_slot "$X" "$Y" "$Z" 2 minecraft:air
ctl wait 4
put_slot "$X" "$Y" "$Z" 1 "minecraft:potion[minecraft:potion_contents={potion:\"minecraft:water\"}]"
ctl wait 40
line=$(info "$X" "$Y" "$Z")
echo "  after the emptying run: $line"
[ "$(slot_of "$line" 1)" = empty ] || fail "the water bottle was not consumed: $line"
[ "$(out_mb "$line")" = 350 ] || fail "the run did not give 350 mB: $line"
EMPTIED=$(slot_of "$line" 2)
echo "  produced: $EMPTIED"
case "$EMPTIED" in
    "minecraft:glass_bottle x1") ;;
    *) fail "expected a glass bottle in output slot 2, got '$EMPTIED' ($line)" ;;
esac

echo "== differential: a potion that is not a water bottle starts no run =="
# The input tank still holds 650 mB, so the filling recipe would run if a glass bottle were there;
# an awkward potion is not a bottle and not a water bottle, so neither recipe may take it.
put_slot "$X" "$Y" "$Z" 2 minecraft:air
ctl wait 4
put_slot "$X" "$Y" "$Z" 0 "minecraft:potion[minecraft:potion_contents={potion:\"minecraft:awkward\"}]"
ctl wait 40
line=$(info "$X" "$Y" "$Z")
echo "  after 40 ticks with an awkward potion: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "an awkward potion started a run: $line" ;;
esac
[ "$(slot_of "$line" 0)" = "minecraft:potion(minecraft:awkward) x1" ] \
    || fail "the awkward potion was taken: $line"
[ "$(out_mb "$line")" = 350 ] || fail "an awkward potion produced water: $line"
echo "  the awkward potion is untouched and no water is produced"

echo "== the jar's honey recipes: one glass bottle + 250 mB of honey -> one honey bottle =="
# A second canning machine: the first machine's input tank still holds plain water, and a tank
# takes one fluid at a time, so the honey pair runs on its own machine beside it.
HX=1
ctl command "setblock $HX $Y $Z $MACHINE" >/dev/null
ctl wait 6
got=$(ctl block "$HX" "$Y" "$Z" | jq -r '.name // .block // empty')
echo "  block($HX,$Y,$Z) = $got"
[ "$got" = "$MACHINE" ] || fail "expected $MACHINE at $HX,$Y,$Z, got '$got'"
say "extended_industrialization fluid 1000 $HX $Y $Z honey"
REPLY=$(wait_chat "Inserted 1000 mB of extended_industrialization:honey into tank 0.")
echo "  fluid honey: $REPLY"
[ "$REPLY" = "Inserted 1000 mB of extended_industrialization:honey into tank 0." ] \
    || fail "the declared honey fluid did not fill the input tank: $REPLY"
line=$(info "$HX" "$Y" "$Z")
echo "  honey machine after the fill: $line"
[ "$(honey_in_mb "$line")" = 1000 ] \
    || fail "the honey machine's input tank does not hold 1000 mB of honey: $line"
put_slot "$HX" "$Y" "$Z" 0 minecraft:glass_bottle
say "extended_industrialization energy 32000 $HX $Y $Z"
REPLY=$(wait_chat "Energy set to 32000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 32000 FE." ] \
    || fail "the honey machine's buffer did not take 32,000 FE: $REPLY"
ctl wait 6
line=$(info "$HX" "$Y" "$Z")
echo "  honey filling started: $line"
case "$line" in
    *"active extended_industrialization:canning_machine/filling/minecraft/honey_bottle"*) ;;
    *) fail "the honey filling recipe did not start: $line" ;;
esac
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the glass bottle was not taken at the honey run's start: $line"
[ "$(honey_in_mb "$line")" = 750 ] \
    || fail "the honey run did not take 250 mB at the start: $line"
ctl wait 40
line=$(info "$HX" "$Y" "$Z")
echo "  after the honey filling run: $line"
HONEY_FILLED=$(slot_of "$line" 2)
echo "  produced: $HONEY_FILLED"
if [ "$SELFTEST" = honey ]; then
    # The flipped assertion: it says the honey filling gave nothing, which the run disproves.
    [ "$HONEY_FILLED" = "minecraft:honey_bottle x0" ] \
        || fail "SELFTEST: the honey filling recipe gave $HONEY_FILLED, so the assertion is alive"
fi
case "$HONEY_FILLED" in
    "minecraft:honey_bottle x1") ;;
    *) fail "expected a honey bottle in output slot 2, got '$HONEY_FILLED' ($line)" ;;
esac
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the glass bottle was not consumed by the honey run: $line"
[ "$(honey_in_mb "$line")" = 750 ] || fail "the honey run did not spend 250 mB: $line"
[ "$(energy_of "$line")" -lt 32000 ] || fail "the honey run spent no FE: $line"
echo "  one glass bottle + 250 mB of honey -> one honey bottle, bottle and 250 mB consumed"

echo "== the jar's honey emptying recipe: one honey bottle -> one glass bottle + 250 mB =="
put_slot "$HX" "$Y" "$Z" 2 minecraft:air
ctl wait 4
put_slot "$HX" "$Y" "$Z" 0 minecraft:honey_bottle
ctl wait 40
line=$(info "$HX" "$Y" "$Z")
echo "  after the honey emptying run: $line"
[ "$(slot_of "$line" 0)" = empty ] || fail "the honey bottle was not consumed: $line"
[ "$(honey_out_mb "$line")" = 250 ] \
    || fail "the emptying run did not give 250 mB of honey: $line"
EMPTIED=$(slot_of "$line" 2)
echo "  produced: $EMPTIED"
case "$EMPTIED" in
    "minecraft:glass_bottle x1") ;;
    *) fail "expected a glass bottle in output slot 2, got '$EMPTIED' ($line)" ;;
esac
echo "  one honey bottle -> one glass bottle + 250 mB of honey in tank 1"

echo "== the generated canned-food row: 2 tin cans + 1 apple -> 2 canned food =="
# A third canning machine (the first holds water, the second honey): the runtime-generated
# canned-food family upstream builds per food (CanningMachineRecipeType) — an apple's
# nutrition 4 takes ceil(4/2) = 2 tin cans for 2 canned food at 2 EU x 100. The
# wrong-container control (glass bottles where the tin cans belong) spends nothing.
CANX=2
ctl command "setblock $CANX $Y $Z $MACHINE" >/dev/null
ctl wait 6
got=$(ctl block "$CANX" "$Y" "$Z" | jq -r '.name // .block // empty')
echo "  block($CANX,$Y,$Z) = $got"
[ "$got" = "$MACHINE" ] || fail "expected $MACHINE at $CANX,$Y,$Z, got '$got'"
put_slot "$CANX" "$Y" "$Z" 0 minecraft:glass_bottle 2
put_slot "$CANX" "$Y" "$Z" 1 minecraft:apple
say "extended_industrialization energy 2000 $CANX $Y $Z"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 2000 FE." ] \
    || fail "the canned machine's buffer did not take 2,000 FE: $REPLY"
ctl wait 40
line=$(info "$CANX" "$Y" "$Z")
echo "  wrong-container control after 40 ticks: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "a wrong-container control started a run: $line" ;;
esac
[ "$(energy_of "$line")" = 2000 ] \
    || fail "the wrong-container control spent FE: $line"
[ "$(slot_of "$line" 0)" = "minecraft:glass_bottle x2" ] \
    || fail "the wrong-container control took a glass bottle: $line"
[ "$(slot_of "$line" 1)" = "minecraft:apple x1" ] \
    || fail "the wrong-container control took the apple: $line"
echo "  the wrong containers are untouched and nothing is spent"

put_slot "$CANX" "$Y" "$Z" 0 extended_industrialization:tin_can 2
ctl wait 6
line=$(info "$CANX" "$Y" "$Z")
echo "  canned-food run started: $line"
case "$line" in
    *"active generated:canned_food|minecraft:apple"*) ;;
    *) fail "the generated canned-food recipe did not start: $line" ;;
esac
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the tin cans were not taken at the run's start: $line"
[ "$(slot_of "$line" 1)" = empty ] \
    || fail "the apple was not taken at the run's start: $line"
ctl wait 40
line=$(info "$CANX" "$Y" "$Z")
echo "  after the canned-food run: $line"
CANNED=$(slot_of "$line" 2)
echo "  produced: $CANNED"
if [ "$SELFTEST" = canned ]; then
    # The flipped assertion: it says the generated row gave nothing, which the run disproves.
    [ "$CANNED" = "extended_industrialization:canned_food x0" ] \
        || fail "SELFTEST: the canned-food row gave $CANNED, so the assertion is alive"
fi
case "$CANNED" in
    "extended_industrialization:canned_food x2") ;;
    *) fail "expected 2 canned food in output slot 2, got '$CANNED' ($line)" ;;
esac
[ "$(energy_of "$line")" = 0 ] \
    || fail "the canned-food run did not spend exactly its 200 EU (2,000 FE): $line"
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the tin cans were not consumed by the canned run: $line"
[ "$(slot_of "$line" 1)" = empty ] \
    || fail "the apple was not consumed by the canned run: $line"
echo "  2 tin cans + 1 apple -> 2 canned food, both consumed, exactly 2,000 FE spent"

echo "== the generated crystallized-honey row: 2 tin cans + 1 crystallized honey -> 2 canned food =="
# EIItems.java:102: crystallized honey is a food of nutrition 3 with no remainder, so
# ceil(3/2) = 2 tin cans + 1 honey -> 2 canned food at 2 EU x 100. The wrong-container
# control (glass bottles where the tin cans belong) spends and takes nothing.
CRYX=10
ctl command "setblock $CRYX $Y $Z $MACHINE" >/dev/null
ctl wait 6
got=$(ctl block "$CRYX" "$Y" "$Z" | jq -r '.name // .block // empty')
echo "  block($CRYX,$Y,$Z) = $got"
[ "$got" = "$MACHINE" ] || fail "expected $MACHINE at $CRYX,$Y,$Z, got '$got'"
put_slot "$CRYX" "$Y" "$Z" 0 minecraft:glass_bottle 2
put_slot "$CRYX" "$Y" "$Z" 1 extended_industrialization:crystallized_honey
say "extended_industrialization energy 2000 $CRYX $Y $Z"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 2000 FE." ] \
    || fail "the crystallized machine's buffer did not take 2,000 FE: $REPLY"
ctl wait 40
line=$(info "$CRYX" "$Y" "$Z")
echo "  crystallized wrong-container control after 40 ticks: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "a crystallized wrong-container control started a run: $line" ;;
esac
[ "$(energy_of "$line")" = 2000 ] \
    || fail "the crystallized wrong-container control spent FE: $line"
[ "$(slot_of "$line" 0)" = "minecraft:glass_bottle x2" ] \
    || fail "the crystallized wrong-container control took a glass bottle: $line"
[ "$(slot_of "$line" 1)" = "extended_industrialization:crystallized_honey x1" ] \
    || fail "the crystallized wrong-container control took the honey: $line"
echo "  the wrong containers are untouched and nothing is spent"

put_slot "$CRYX" "$Y" "$Z" 0 extended_industrialization:tin_can 2
ctl wait 6
line=$(info "$CRYX" "$Y" "$Z")
echo "  crystallized-honey run started: $line"
case "$line" in
    *"active generated:canned_food|extended_industrialization:crystallized_honey"*) ;;
    *) fail "the generated crystallized-honey recipe did not start: $line" ;;
esac
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the tin cans were not taken at the run's start: $line"
[ "$(slot_of "$line" 1)" = empty ] \
    || fail "the crystallized honey was not taken at the run's start: $line"
ctl wait 40
line=$(info "$CRYX" "$Y" "$Z")
echo "  after the crystallized-honey run: $line"
CRYCANNED=$(slot_of "$line" 2)
echo "  produced: $CRYCANNED"
if [ "$SELFTEST" = crystallizedhoney ]; then
    [ "$CRYCANNED" = "extended_industrialization:canned_food x0" ] \
        || fail "SELFTEST: the crystallized-honey row gave $CRYCANNED, so the assertion is alive"
fi
case "$CRYCANNED" in
    "extended_industrialization:canned_food x2") ;;
    *) fail "expected 2 canned food in output slot 2, got '$CRYCANNED' ($line)" ;;
esac
[ "$(energy_of "$line")" = 0 ] \
    || fail "the crystallized-honey run did not spend exactly its 200 EU (2,000 FE): $line"
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the tin cans were not consumed by the crystallized-honey run: $line"
[ "$(slot_of "$line" 1)" = empty ] \
    || fail "the crystallized honey was not consumed by the crystallized-honey run: $line"
echo "  2 tin cans + 1 crystallized honey -> 2 canned food, both consumed, exactly 2,000 FE spent"

echo "== the steel (steam) canning machine: steam-less inert, 200 mB of steam fills one water bottle =="
# The steel tier upstream registers beside the electric one (EIMachines.java:254,
# .steel().electric()): a locked 4,000 mB steam slot ahead of the 16-bucket recipe tanks,
# paying the shared RECIPES table's EU in steam at the steel tier's fixed 4 EU/t (1 mB = 1 EU).
STEELCANNING=extended_industrialization:steel_canning_machine
STEELX=3
ctl command "setblock $STEELX $Y $Z $STEELCANNING" >/dev/null
ctl wait 6
got=$(ctl block "$STEELX" "$Y" "$Z" | jq -r '.name // .block // empty')
echo "  block($STEELX,$Y,$Z) = $got"
[ "$got" = "$STEELCANNING" ] || fail "expected $STEELCANNING at $STEELX,$Y,$Z, got '$got'"
line=$(info "$STEELX" "$Y" "$Z")
echo "  fresh steel canning machine: $line"
[ "$(steam_capacity_of "$line")" = 4000 ] \
    || fail "the steel canning machine's steam slot is not 4,000 mB: $line"
put_slot "$STEELX" "$Y" "$Z" 0 minecraft:glass_bottle
say "extended_industrialization fluid 350 $STEELX $Y $Z water"
REPLY=$(wait_chat "Inserted 350 mB of minecraft:water into tank 1.")
echo "  fluid water: $REPLY"
[ "$REPLY" = "Inserted 350 mB of minecraft:water into tank 1." ] \
    || fail "the steel canning machine's recipe tank did not take 350 mB of water: $REPLY"
ctl wait 40
line=$(info "$STEELX" "$Y" "$Z")
echo "  steam-less steel canning machine after 40 ticks: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "the steam-less steel canning machine started a run: $line" ;;
esac
[ "$(steam_of "$line")" = 0 ] \
    || fail "the steam-less steel canning machine holds steam: $line"
[ "$(in_mb "$line")" = 350 ] \
    || fail "the steam-less steel canning machine took water: $line"
[ "$(slot_of "$line" 0)" = "minecraft:glass_bottle x1" ] \
    || fail "the steam-less steel canning machine took the glass bottle: $line"
echo "  the steam-less control ran nothing: steam, water and glass bottle unchanged"

# Take the glass bottle back out before filling steam, so the run cannot start on the fill
# itself and the parsed before-value is exactly 200 mB (filled with the bottle in, the
# readout already reads the ticks spent). The bottle goes back in right after the read.
put_slot "$STEELX" "$Y" "$Z" 0 minecraft:air
ctl wait 4
say "extended_industrialization fluid 200 $STEELX $Y $Z steam"
REPLY=$(wait_chat "Inserted 200 mB of extended_industrialization:steam into tank 0.")
echo "  fluid steam: $REPLY"
[ "$REPLY" = "Inserted 200 mB of extended_industrialization:steam into tank 0." ] \
    || fail "the steel canning machine's steam slot did not take 200 mB of steam: $REPLY"
line=$(info "$STEELX" "$Y" "$Z")
echo "  steel canning machine after the steam fill: $line"
STEAM_BEFORE=$(steam_of "$line")
[ "$STEAM_BEFORE" = 200 ] || fail "the steel canning machine's steam slot does not hold 200 mB: $line"
put_slot "$STEELX" "$Y" "$Z" 0 minecraft:glass_bottle
ctl wait 80
line=$(info "$STEELX" "$Y" "$Z")
echo "  after the steel canning run: $line"
STEEL_FILLED=$(slot_of "$line" 2)
echo "  produced: $STEEL_FILLED"
if [ "$SELFTEST" = steelcanning ]; then
    [ "$STEEL_FILLED" = "minecraft:potion(minecraft:water) x0" ] \
        || fail "SELFTEST: the steel canning run gave $STEEL_FILLED, so the assertion is alive"
fi
case "$STEEL_FILLED" in
    "minecraft:potion(minecraft:water) x1") ;;
    *) fail "expected one water bottle in output slot 2, got '$STEEL_FILLED' ($line)" ;;
esac
[ "$(steam_of "$line")" = 0 ] \
    || fail "the steel canning run did not spend exactly its 200 mB of steam (before $STEAM_BEFORE): $line"
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the glass bottle was not consumed by the steel run: $line"
[ "$(in_mb "$line")" = "" ] \
    || fail "the steel run did not take its 350 mB of water: $line"
echo "  one glass bottle + 350 mB of water -> one water bottle, exactly 200 mB of steam spent (parsed 200 -> 0)"

echo "== the steel canning machine's generated bucket row: steam-less inert, 200 mB of steam fills the honey bucket =="
# The same shared canning table runs the generated bucket rows on the steel tier:
# honey is a world fluid here (slice 25), so extended_industrialization:honey_bucket
# has a fill row (1000 mB + one empty bucket, 2 EU x 100 = 200 EU, paid in steam at
# the steel tier's fixed 4 EU/t = 200 mB of steam). The steam-less control runs first
# on the same machine (its steam is 0 after the water run): honey and the bucket stay.
put_slot "$STEELX" "$Y" "$Z" 2 minecraft:air
ctl wait 4
say "extended_industrialization fluid 1000 $STEELX $Y $Z honey"
REPLY=$(wait_chat "Inserted 1000 mB of extended_industrialization:honey into tank 1.")
echo "  fluid honey: $REPLY"
[ "$REPLY" = "Inserted 1000 mB of extended_industrialization:honey into tank 1." ] \
    || fail "the steel canning machine's recipe tank did not take 1000 mB of honey: $REPLY"
put_slot "$STEELX" "$Y" "$Z" 0 minecraft:bucket
ctl wait 40
line=$(info "$STEELX" "$Y" "$Z")
echo "  steam-less steel bucket control after 40 ticks: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "the steam-less steel bucket control started a run: $line" ;;
esac
[ "$(steam_of "$line")" = 0 ] \
    || fail "the steam-less steel bucket control holds steam: $line"
[ "$(honey_in_mb "$line")" = 1000 ] \
    || fail "the steam-less steel bucket control took honey: $line"
[ "$(slot_of "$line" 0)" = "minecraft:bucket x1" ] \
    || fail "the steam-less steel bucket control took the bucket: $line"
echo "  the steam-less control ran nothing: steam, honey and bucket unchanged (parsed)"

# Take the bucket back out before filling steam (the water run's discipline), so the
# parsed before-value is exactly 200 mB; the bucket goes back in right after the read.
put_slot "$STEELX" "$Y" "$Z" 0 minecraft:air
ctl wait 4
say "extended_industrialization fluid 200 $STEELX $Y $Z steam"
REPLY=$(wait_chat "Inserted 200 mB of extended_industrialization:steam into tank 0.")
echo "  fluid steam: $REPLY"
[ "$REPLY" = "Inserted 200 mB of extended_industrialization:steam into tank 0." ] \
    || fail "the steel canning machine's steam slot did not take 200 mB of steam: $REPLY"
line=$(info "$STEELX" "$Y" "$Z")
echo "  steel canning machine after the bucket steam fill: $line"
STEEL_BUCKET_STEAM_BEFORE=$(steam_of "$line")
[ "$STEEL_BUCKET_STEAM_BEFORE" = 200 ] \
    || fail "the steel canning machine's steam slot does not hold 200 mB before the bucket run: $line"
put_slot "$STEELX" "$Y" "$Z" 0 minecraft:bucket
ctl wait 80
line=$(info "$STEELX" "$Y" "$Z")
echo "  after the steel honey bucket run: $line"
STEEL_BUCKET_FILLED=$(slot_of "$line" 2)
echo "  produced: $STEEL_BUCKET_FILLED"
if [ "$SELFTEST" = steelbucket ]; then
    [ "$STEEL_BUCKET_FILLED" = "extended_industrialization:honey_bucket x0" ] \
        || fail "SELFTEST: the steel honey bucket run gave $STEEL_BUCKET_FILLED, so the assertion is alive (selftest: must fail)"
fi
case "$STEEL_BUCKET_FILLED" in
    "extended_industrialization:honey_bucket x1") ;;
    *) fail "expected the honey bucket in output slot 2, got '$STEEL_BUCKET_FILLED' ($line)" ;;
esac
[ "$(steam_of "$line")" = 0 ] \
    || fail "the steel bucket run did not spend exactly its 200 mB of steam (before $STEEL_BUCKET_STEAM_BEFORE): $line"
[ "$(honey_in_mb "$line")" = "" ] \
    || fail "the steel bucket run did not take its 1000 mB of honey: $line"
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the empty bucket was not consumed by the steel run: $line"
echo "  one empty bucket + 1000 mB of honey -> the honey bucket, exactly 200 mB of steam spent (parsed 200 -> 0, honey 1000 -> 0)"

echo "== the steel canning machine's bucket emptying row: steam-less inert, 200 mB of steam empties the honey bucket =="
# The generated pair's mirror on the steel tier: one honey bucket -> one empty
# bucket + 1000 mB into the recipe output tank (tank 2), 2 EU x 100 = 200 EU,
# paid in steam at the steel tier's fixed 4 EU/t = 200 mB. No in-game leg
# covered the steel tier's fluid-output stage before (the water-bottle run
# proves only item output). The steam-less control runs first on the same
# machine (steam is 0 after the fill run): the honey bucket stays and the
# output tank stays empty.
put_slot "$STEELX" "$Y" "$Z" 2 minecraft:air
ctl wait 4
put_slot "$STEELX" "$Y" "$Z" 0 extended_industrialization:honey_bucket
ctl wait 40
line=$(info "$STEELX" "$Y" "$Z")
echo "  steam-less steel emptying control after 40 ticks: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "the steam-less steel emptying control started a run: $line" ;;
esac
[ "$(steam_of "$line")" = 0 ] \
    || fail "the steam-less steel emptying control holds steam: $line"
[ "$(slot_of "$line" 0)" = "extended_industrialization:honey_bucket x1" ] \
    || fail "the steam-less steel emptying control took the honey bucket: $line"
[ "$(honey_out_mb "$line")" = "" ] \
    || fail "the steam-less steel emptying control filled the output tank: $line"
echo "  the steam-less control ran nothing: steam, honey bucket and output tank unchanged (parsed)"

# Take the honey bucket back out before filling steam (the fill legs'
# discipline), so the parsed before-value is exactly 200 mB.
put_slot "$STEELX" "$Y" "$Z" 0 minecraft:air
ctl wait 4
say "extended_industrialization fluid 200 $STEELX $Y $Z steam"
REPLY=$(wait_chat "Inserted 200 mB of extended_industrialization:steam into tank 0.")
echo "  fluid steam: $REPLY"
[ "$REPLY" = "Inserted 200 mB of extended_industrialization:steam into tank 0." ] \
    || fail "the steel canning machine's steam slot did not take 200 mB of steam for the emptying run: $REPLY"
line=$(info "$STEELX" "$Y" "$Z")
echo "  steel canning machine before the emptying run: $line"
STEEL_EMPTY_STEAM_BEFORE=$(steam_of "$line")
[ "$STEEL_EMPTY_STEAM_BEFORE" = 200 ] \
    || fail "the steel canning machine's steam slot does not hold 200 mB before the emptying run: $line"
put_slot "$STEELX" "$Y" "$Z" 0 extended_industrialization:honey_bucket
ctl wait 80
line=$(info "$STEELX" "$Y" "$Z")
echo "  after the steel honey bucket emptying run: $line"
STEEL_EMPTIED=$(slot_of "$line" 2)
STEEL_EMPTIED_MB=$(honey_out_mb "$line")
echo "  produced: $STEEL_EMPTIED, output tank: ${STEEL_EMPTIED_MB:-0} mB"
if [ "$SELFTEST" = steelbucketempty ]; then
    [ -z "$STEEL_EMPTIED_MB" ] \
        || fail "SELFTEST: the steel emptying run gave $STEEL_EMPTIED_MB mB, so the assertion is alive (selftest: must fail)"
fi
case "$STEEL_EMPTIED" in
    "minecraft:bucket x1") ;;
    *) fail "expected an empty bucket in output slot 2, got '$STEEL_EMPTIED' ($line)" ;;
esac
[ "$STEEL_EMPTIED_MB" = 1000 ] \
    || fail "the steel emptying run did not give 1000 mB of honey: $line"
[ "$(steam_of "$line")" = 0 ] \
    || fail "the steel emptying run did not spend exactly its 200 mB of steam (before $STEEL_EMPTY_STEAM_BEFORE): $line"
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the honey bucket was not consumed by the steel emptying run: $line"
echo "  one honey bucket -> one empty bucket + 1000 mB of honey in tank 2, exactly 200 mB of steam spent (parsed 200 -> 0, out 0 -> 1000)"

echo "== the EI honey bucket pair: one empty bucket + 1000 mB of honey -> the honey bucket =="
# Slice 25: honey is registered as a world fluid, which brings
# extended_industrialization:honey_bucket; the generated honey bucket pair
# (1000 mB, 2 EU x 100) joins the shared canning table. Wrong-fluid control first,
# on its own machine: blazing essence has no bucket row carried (blocked
# WorldFluid.gas), so an empty bucket over it must run nothing.
BUCKCTRLX=5
ctl command "setblock $BUCKCTRLX $Y $Z $MACHINE" >/dev/null
ctl wait 6
got=$(ctl block "$BUCKCTRLX" "$Y" "$Z" | jq -r '.name // .block // empty')
echo "  block($BUCKCTRLX,$Y,$Z) = $got"
[ "$got" = "$MACHINE" ] || fail "expected $MACHINE at $BUCKCTRLX,$Y,$Z, got '$got'"
say "extended_industrialization fluid 1000 $BUCKCTRLX $Y $Z blazing_essence"
REPLY=$(wait_chat "Inserted 1000 mB of extended_industrialization:blazing_essence into tank 0.")
echo "  fluid blazing essence: $REPLY"
[ "$REPLY" = "Inserted 1000 mB of extended_industrialization:blazing_essence into tank 0." ] \
    || fail "the wrong-fluid control's tank did not take 1000 mB of blazing essence: $REPLY"
put_slot "$BUCKCTRLX" "$Y" "$Z" 0 minecraft:bucket
say "extended_industrialization energy 2000 $BUCKCTRLX $Y $Z"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 2000 FE." ] \
    || fail "the wrong-fluid control's buffer did not take 2,000 FE: $REPLY"
ctl wait 40
line=$(info "$BUCKCTRLX" "$Y" "$Z")
echo "  wrong-fluid bucket control after 40 ticks: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "the wrong-fluid bucket control started a run: $line" ;;
esac
[ "$(energy_of "$line")" = 2000 ] \
    || fail "the wrong-fluid bucket control spent FE: $line"
[ "$(slot_of "$line" 0)" = "minecraft:bucket x1" ] \
    || fail "the wrong-fluid bucket control took the bucket: $line"
[ "$(essence_in_of "$line")" = 1000 ] \
    || fail "the wrong-fluid bucket control took blazing essence: $line"
echo "  the wrong fluid is inert: bucket, 1000 mB of blazing essence and 2000 FE unchanged (parsed)"

BUCKETX=4
ctl command "setblock $BUCKETX $Y $Z $MACHINE" >/dev/null
ctl wait 6
got=$(ctl block "$BUCKETX" "$Y" "$Z" | jq -r '.name // .block // empty')
echo "  block($BUCKETX,$Y,$Z) = $got"
[ "$got" = "$MACHINE" ] || fail "expected $MACHINE at $BUCKETX,$Y,$Z, got '$got'"
say "extended_industrialization fluid 1000 $BUCKETX $Y $Z honey"
REPLY=$(wait_chat "Inserted 1000 mB of extended_industrialization:honey into tank 0.")
echo "  fluid honey: $REPLY"
[ "$REPLY" = "Inserted 1000 mB of extended_industrialization:honey into tank 0." ] \
    || fail "the bucket machine's input tank did not take 1000 mB of honey: $REPLY"
line=$(info "$BUCKETX" "$Y" "$Z")
echo "  bucket machine after the honey fill: $line"
[ "$(honey_in_mb "$line")" = 1000 ] \
    || fail "the bucket machine's input tank does not hold 1000 mB of honey: $line"
put_slot "$BUCKETX" "$Y" "$Z" 0 minecraft:bucket
say "extended_industrialization energy 2000 $BUCKETX $Y $Z"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 2000 FE." ] \
    || fail "the bucket machine's buffer did not take 2,000 FE: $REPLY"
ctl wait 40
line=$(info "$BUCKETX" "$Y" "$Z")
echo "  after the honey bucket filling run: $line"
BUCKET_FILLED=$(slot_of "$line" 2)
echo "  produced: $BUCKET_FILLED"
if [ "$SELFTEST" = bucket ]; then
    [ "$BUCKET_FILLED" = "extended_industrialization:honey_bucket x0" ] \
        || fail "SELFTEST: the honey bucket filling run gave $BUCKET_FILLED, so the assertion is alive"
fi
case "$BUCKET_FILLED" in
    "extended_industrialization:honey_bucket x1") ;;
    *) fail "expected the honey bucket in output slot 2, got '$BUCKET_FILLED' ($line)" ;;
esac
[ "$(honey_in_mb "$line")" = "" ] \
    || fail "the honey bucket run did not spend exactly its 1000 mB (parsed 1000 -> $(honey_in_mb "$line")): $line"
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the empty bucket was not consumed by the filling run: $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the honey bucket run did not spend exactly its 200 EU (2,000 FE): $line"
echo "  one empty bucket + 1000 mB of honey -> the honey bucket, 1000 mB and 2000 FE spent exact (parsed 1000 -> 0)"

echo "== the honey bucket emptying run: the honey bucket -> one empty bucket + 1000 mB =="
put_slot "$BUCKETX" "$Y" "$Z" 2 minecraft:air
ctl wait 4
put_slot "$BUCKETX" "$Y" "$Z" 0 extended_industrialization:honey_bucket
say "extended_industrialization energy 2000 $BUCKETX $Y $Z"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 2000 FE." ] \
    || fail "the bucket machine's buffer did not take 2,000 FE for the emptying run: $REPLY"
ctl wait 40
line=$(info "$BUCKETX" "$Y" "$Z")
echo "  after the honey bucket emptying run: $line"
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the honey bucket was not consumed by the emptying run: $line"
[ "$(honey_out_mb "$line")" = 1000 ] \
    || fail "the emptying run did not give 1000 mB of honey: $line"
EMPTIED=$(slot_of "$line" 2)
echo "  produced: $EMPTIED"
case "$EMPTIED" in
    "minecraft:bucket x1") ;;
    *) fail "expected an empty bucket in output slot 2, got '$EMPTIED' ($line)" ;;
esac
[ "$(energy_of "$line")" = 0 ] \
    || fail "the honey bucket emptying run did not spend exactly its 200 EU (2,000 FE): $line"
echo "  the honey bucket -> one empty bucket + 1000 mB of honey in tank 1 (parsed), 2000 FE spent exact"

echo "== the EI distilled water bucket pair: one empty bucket + 1000 mB of distilled water -> the distilled bucket =="
# Slice 26: distilled water is registered as a world fluid, which brings
# extended_industrialization:distilled_water_bucket; the generated distilled
# bucket pair (1000 mB, 2 EU x 100) joins the shared canning table.
# Wrong-fluid control first, on its own machine: blazing essence has no
# bucket row carried (blocked WorldFluid.gas), so an empty bucket over it
# must run nothing.
DBUCKCTRLX=6
ctl command "setblock $DBUCKCTRLX $Y $Z $MACHINE" >/dev/null
ctl wait 6
got=$(ctl block "$DBUCKCTRLX" "$Y" "$Z" | jq -r '.name // .block // empty')
echo "  block($DBUCKCTRLX,$Y,$Z) = $got"
[ "$got" = "$MACHINE" ] || fail "expected $MACHINE at $DBUCKCTRLX,$Y,$Z, got '$got'"
say "extended_industrialization fluid 1000 $DBUCKCTRLX $Y $Z blazing_essence"
REPLY=$(wait_chat "Inserted 1000 mB of extended_industrialization:blazing_essence into tank 0.")
echo "  fluid blazing essence: $REPLY"
[ "$REPLY" = "Inserted 1000 mB of extended_industrialization:blazing_essence into tank 0." ] \
    || fail "the distilled wrong-fluid control's tank did not take 1000 mB of blazing essence: $REPLY"
put_slot "$DBUCKCTRLX" "$Y" "$Z" 0 minecraft:bucket
say "extended_industrialization energy 2000 $DBUCKCTRLX $Y $Z"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 2000 FE." ] \
    || fail "the distilled wrong-fluid control's buffer did not take 2,000 FE: $REPLY"
ctl wait 40
line=$(info "$DBUCKCTRLX" "$Y" "$Z")
echo "  distilled wrong-fluid bucket control after 40 ticks: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "the distilled wrong-fluid bucket control started a run: $line" ;;
esac
[ "$(energy_of "$line")" = 2000 ] \
    || fail "the distilled wrong-fluid bucket control spent FE: $line"
[ "$(slot_of "$line" 0)" = "minecraft:bucket x1" ] \
    || fail "the distilled wrong-fluid bucket control took the bucket: $line"
[ "$(essence_in_of "$line")" = 1000 ] \
    || fail "the distilled wrong-fluid bucket control took blazing essence: $line"
echo "  the wrong fluid is inert: bucket, 1000 mB of blazing essence and 2000 FE unchanged (parsed)"

DBUCKETX=7
ctl command "setblock $DBUCKETX $Y $Z $MACHINE" >/dev/null
ctl wait 6
got=$(ctl block "$DBUCKETX" "$Y" "$Z" | jq -r '.name // .block // empty')
echo "  block($DBUCKETX,$Y,$Z) = $got"
[ "$got" = "$MACHINE" ] || fail "expected $MACHINE at $DBUCKETX,$Y,$Z, got '$got'"
say "extended_industrialization fluid 1000 $DBUCKETX $Y $Z distilled_water"
REPLY=$(wait_chat "Inserted 1000 mB of extended_industrialization:distilled_water into tank 0.")
echo "  fluid distilled water: $REPLY"
[ "$REPLY" = "Inserted 1000 mB of extended_industrialization:distilled_water into tank 0." ] \
    || fail "the distilled bucket machine's input tank did not take 1000 mB of distilled water: $REPLY"
line=$(info "$DBUCKETX" "$Y" "$Z")
echo "  distilled bucket machine after the distilled fill: $line"
[ "$(distilled_in_mb "$line")" = 1000 ] \
    || fail "the distilled bucket machine's input tank does not hold 1000 mB of distilled water: $line"
put_slot "$DBUCKETX" "$Y" "$Z" 0 minecraft:bucket
say "extended_industrialization energy 2000 $DBUCKETX $Y $Z"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 2000 FE." ] \
    || fail "the distilled bucket machine's buffer did not take 2,000 FE: $REPLY"
ctl wait 40
line=$(info "$DBUCKETX" "$Y" "$Z")
echo "  after the distilled bucket filling run: $line"
DBUCKET_FILLED=$(slot_of "$line" 2)
echo "  produced: $DBUCKET_FILLED"
if [ "$SELFTEST" = bucketfluids ]; then
    [ "$DBUCKET_FILLED" = "extended_industrialization:distilled_water_bucket x0" ] \
        || fail "SELFTEST: the distilled water bucket filling run gave $DBUCKET_FILLED, so the assertion is alive"
fi
case "$DBUCKET_FILLED" in
    "extended_industrialization:distilled_water_bucket x1") ;;
    *) fail "expected the distilled water bucket in output slot 2, got '$DBUCKET_FILLED' ($line)" ;;
esac
[ "$(distilled_in_mb "$line")" = "" ] \
    || fail "the distilled bucket run did not spend exactly its 1000 mB (parsed 1000 -> $(distilled_in_mb "$line")): $line"
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the empty bucket was not consumed by the distilled filling run: $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the distilled bucket run did not spend exactly its 200 EU (2,000 FE): $line"
echo "  one empty bucket + 1000 mB of distilled water -> the distilled water bucket, 1000 mB and 2000 FE spent exact (parsed 1000 -> 0)"

echo "== the distilled water bucket emptying run: the distilled bucket -> one empty bucket + 1000 mB =="
put_slot "$DBUCKETX" "$Y" "$Z" 2 minecraft:air
ctl wait 4
put_slot "$DBUCKETX" "$Y" "$Z" 0 extended_industrialization:distilled_water_bucket
say "extended_industrialization energy 2000 $DBUCKETX $Y $Z"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 2000 FE." ] \
    || fail "the distilled bucket machine's buffer did not take 2,000 FE for the emptying run: $REPLY"
ctl wait 40
line=$(info "$DBUCKETX" "$Y" "$Z")
echo "  after the distilled bucket emptying run: $line"
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the distilled bucket was not consumed by the emptying run: $line"
[ "$(distilled_out_mb "$line")" = 1000 ] \
    || fail "the distilled emptying run did not give 1000 mB of distilled water: $line"
DEMPTIED=$(slot_of "$line" 2)
echo "  produced: $DEMPTIED"
case "$DEMPTIED" in
    "minecraft:bucket x1") ;;
    *) fail "expected an empty bucket in output slot 2, got '$DEMPTIED' ($line)" ;;
esac
[ "$(energy_of "$line")" = 0 ] \
    || fail "the distilled emptying run did not spend exactly its 200 EU (2,000 FE): $line"
echo "  the distilled bucket -> one empty bucket + 1000 mB of distilled water in tank 1 (parsed), 2000 FE spent exact"

echo "== the EI manure bucket pair: one empty bucket + 999 mB of manure runs nothing =="
# Slice 27: manure is registered as a world fluid, which brings
# extended_industrialization:manure_bucket; the generated manure bucket pair
# (1000 mB, 2 EU x 100) joins the shared canning table. Insufficient-amount
# control first, on its own machine: 999 mB of manure + one empty bucket must
# run nothing, parsed inert.
MBUCKCTRLX=8
ctl command "setblock $MBUCKCTRLX $Y $Z $MACHINE" >/dev/null
ctl wait 6
got=$(ctl block "$MBUCKCTRLX" "$Y" "$Z" | jq -r '.name // .block // empty')
echo "  block($MBUCKCTRLX,$Y,$Z) = $got"
[ "$got" = "$MACHINE" ] || fail "expected $MACHINE at $MBUCKCTRLX,$Y,$Z, got '$got'"
say "extended_industrialization fluid 999 $MBUCKCTRLX $Y $Z manure"
REPLY=$(wait_chat "Inserted 999 mB of extended_industrialization:manure into tank 0.")
echo "  fluid manure: $REPLY"
[ "$REPLY" = "Inserted 999 mB of extended_industrialization:manure into tank 0." ] \
    || fail "the manure insufficient control's tank did not take 999 mB of manure: $REPLY"
put_slot "$MBUCKCTRLX" "$Y" "$Z" 0 minecraft:bucket
say "extended_industrialization energy 2000 $MBUCKCTRLX $Y $Z"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 2000 FE." ] \
    || fail "the manure insufficient control's buffer did not take 2,000 FE: $REPLY"
ctl wait 40
line=$(info "$MBUCKCTRLX" "$Y" "$Z")
echo "  manure insufficient-amount control after 40 ticks: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "the manure insufficient-amount control started a run: $line" ;;
esac
[ "$(energy_of "$line")" = 2000 ] \
    || fail "the manure insufficient-amount control spent FE: $line"
[ "$(slot_of "$line" 0)" = "minecraft:bucket x1" ] \
    || fail "the manure insufficient-amount control took the bucket: $line"
[ "$(manure_in_of "$line")" = 999 ] \
    || fail "the manure insufficient-amount control took manure: $line"
echo "  999 mB of manure is insufficient and inert: bucket, 999 mB of manure and 2000 FE unchanged (parsed)"

echo "== the EI manure bucket pair: one empty bucket + 1000 mB of manure -> the manure bucket =="
MBUCKETX=9
ctl command "setblock $MBUCKETX $Y $Z $MACHINE" >/dev/null
ctl wait 6
got=$(ctl block "$MBUCKETX" "$Y" "$Z" | jq -r '.name // .block // empty')
echo "  block($MBUCKETX,$Y,$Z) = $got"
[ "$got" = "$MACHINE" ] || fail "expected $MACHINE at $MBUCKETX,$Y,$Z, got '$got'"
say "extended_industrialization fluid 1000 $MBUCKETX $Y $Z manure"
REPLY=$(wait_chat "Inserted 1000 mB of extended_industrialization:manure into tank 0.")
echo "  fluid manure: $REPLY"
[ "$REPLY" = "Inserted 1000 mB of extended_industrialization:manure into tank 0." ] \
    || fail "the manure bucket machine's input tank did not take 1000 mB of manure: $REPLY"
line=$(info "$MBUCKETX" "$Y" "$Z")
echo "  manure bucket machine after the manure fill: $line"
[ "$(manure_in_of "$line")" = 1000 ] \
    || fail "the manure bucket machine's input tank does not hold 1000 mB of manure: $line"
put_slot "$MBUCKETX" "$Y" "$Z" 0 minecraft:bucket
say "extended_industrialization energy 2000 $MBUCKETX $Y $Z"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 2000 FE." ] \
    || fail "the manure bucket machine's buffer did not take 2,000 FE: $REPLY"
ctl wait 40
line=$(info "$MBUCKETX" "$Y" "$Z")
echo "  after the manure bucket filling run: $line"
MBUCKET_FILLED=$(slot_of "$line" 2)
echo "  produced: $MBUCKET_FILLED"
if [ "$SELFTEST" = manureacids ]; then
    [ "$MBUCKET_FILLED" = "extended_industrialization:manure_bucket x0" ] \
        || fail "SELFTEST: the manure bucket filling run gave $MBUCKET_FILLED, so the assertion is alive"
fi
case "$MBUCKET_FILLED" in
    "extended_industrialization:manure_bucket x1") ;;
    *) fail "expected the manure bucket in output slot 2, got '$MBUCKET_FILLED' ($line)" ;;
esac
[ "$(manure_in_of "$line")" = "" ] \
    || fail "the manure bucket run did not spend exactly its 1000 mB (parsed 1000 -> $(manure_in_of "$line")): $line"
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the empty bucket was not consumed by the manure filling run: $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the manure bucket run did not spend exactly its 200 EU (2,000 FE): $line"
echo "  one empty bucket + 1000 mB of manure -> the manure bucket, 1000 mB and 2000 FE spent exact (parsed 1000 -> 0)"

echo "== the manure bucket emptying run: the manure bucket -> one empty bucket + 1000 mB =="
put_slot "$MBUCKETX" "$Y" "$Z" 2 minecraft:air
ctl wait 4
put_slot "$MBUCKETX" "$Y" "$Z" 0 extended_industrialization:manure_bucket
say "extended_industrialization energy 2000 $MBUCKETX $Y $Z"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 2000 FE." ] \
    || fail "the manure bucket machine's buffer did not take 2,000 FE for the emptying run: $REPLY"
ctl wait 40
line=$(info "$MBUCKETX" "$Y" "$Z")
echo "  after the manure bucket emptying run: $line"
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the manure bucket was not consumed by the emptying run: $line"
[ "$(manure_out_of "$line")" = 1000 ] \
    || fail "the manure emptying run did not give 1000 mB of manure: $line"
MEMPTIED=$(slot_of "$line" 2)
echo "  produced: $MEMPTIED"
case "$MEMPTIED" in
    "minecraft:bucket x1") ;;
    *) fail "expected an empty bucket in output slot 2, got '$MEMPTIED' ($line)" ;;
esac
[ "$(energy_of "$line")" = 0 ] \
    || fail "the manure emptying run did not spend exactly its 200 EU (2,000 FE): $line"
echo "  the manure bucket -> one empty bucket + 1000 mB of manure in tank 1 (parsed), 2000 FE spent exact"

# Steel honey extractor (slice 7): the steam twin of the electric one below, run first so the
# extended SELFTEST=extractor flips on its harvest. A steam-less control facing a level-3 hive
# harvests nothing and takes no level; with exactly 200 mB of steam in the input tank,
# 100 pumping ticks at 2 mB/t take one level (3 -> 2, read off the hive block) for 200 mB of
# honey (multiplier 1), and the honey leaves tank 1 through the fluid capability.
echo "== the steel honey extractor: 100 pumping ticks at 2 mB/t of steam take one honey level =="
STEEL_EXTRACTOR=extended_industrialization:steel_honey_extractor
SCX=-4
ctl command "setblock -3 100 2 minecraft:beehive[facing=west,honey_level=3]" >/dev/null
ctl command "setblock $SCX 100 2 $STEEL_EXTRACTOR[facing=east]" >/dev/null
ctl wait 6
got=$(ctl block "$SCX" 100 2 | jq -r '.name // .block // empty')
echo "  block($SCX,100,2) = $got"
[ "$got" = "$STEEL_EXTRACTOR" ] || fail "expected $STEEL_EXTRACTOR at $SCX,100,2, got '$got'"
say "extended_industrialization fluid 100 $SCX 100 2 water"
REPLY=$(wait_chat "input tank holds extended_industrialization:steam only")
echo "  fluid water on the steel extractor: $REPLY"
[ -n "$REPLY" ] || fail "the steel extractor's steam-only input tank accepted water"
ctl wait 40
line=$(info "$SCX" 100 2)
echo "  steam-less steel extractor after 40 ticks facing a hive: $line"
[ "$(steel_steam_of "$line")" = 0 ] || fail "the steam-less steel extractor holds steam: $line"
[ "$(extractor_honey_of "$line")" = 0 ] || fail "the steam-less steel extractor harvested honey: $line"
[ "$(pumping_of "$line")" = 0 ] || fail "the steam-less steel extractor banked pumping ticks: $line"
[ "$(hive_of "$line")" = 3 ] || fail "the steam-less steel extractor does not see its hive: $line"
LEVEL=$(hive_level_of -3 100 2)
echo "  control hive honey_level: $LEVEL"
[ "$LEVEL" = 3 ] || fail "the steam-less steel extractor took a honey level: $line"
echo "  the steam-less control harvested nothing and took no level"

# The harvest: fill exactly 200 mB of steam (2 mB/t x 100 ticks) while no hive is in front, so
# the input tank reads 200 exactly, then place the level-3 hive: the run stops dead on the
# harvest tick with the steam tank empty, and every number is exact.
SEX=-2
SHIVE_X=-1
ctl command "setblock $SEX 100 0 $STEEL_EXTRACTOR[facing=east]" >/dev/null
ctl wait 6
got=$(ctl block "$SEX" 100 0 | jq -r '.name // .block // empty')
echo "  block($SEX,100,0) = $got"
[ "$got" = "$STEEL_EXTRACTOR" ] || fail "expected $STEEL_EXTRACTOR at $SEX,100,0, got '$got'"
say "extended_industrialization fluid 200 $SEX 100 0 steam"
REPLY=$(wait_chat "Inserted 200 mB of extended_industrialization:steam into tank 0.")
echo "  fluid steam: $REPLY"
[ "$REPLY" = "Inserted 200 mB of extended_industrialization:steam into tank 0." ] \
    || fail "the declared steam fluid did not fill the steel extractor's input tank: $REPLY"
line=$(info "$SEX" 100 0)
echo "  steel extractor after the steam fill: $line"
STEAM_BEFORE=$(steel_steam_of "$line")
[ "$STEAM_BEFORE" = 200 ] || fail "the steel extractor's steam tank does not hold 200 mB: $line"
[ "$(extractor_honey_of "$line")" = 0 ] || fail "a fresh steel extractor holds honey: $line"
[ "$(hive_of "$line")" = none ] || fail "air was read as a hive: $line"
ctl command "setblock $SHIVE_X 100 0 minecraft:beehive[facing=west,honey_level=3]" >/dev/null
ctl wait 6
STATE=$(ctl block "$SHIVE_X" 100 0 | jq -r '.state // empty')
echo "  hive state: $STATE"
case "$STATE" in
    *"honey_level=3"*) ;;
    *) fail "the placed hive does not read honey_level=3: $STATE" ;;
esac
HARVESTED_STEEL=0
for _ in $(seq 1 30); do
    line=$(info "$SEX" 100 0)
    if [ "$(extractor_honey_of "$line")" = 200 ]; then
        HARVESTED_STEEL=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the pumping run: $line"
if [ "$SELFTEST" = extractor ]; then
    # The flipped assertion: it says the steel extractor harvested nothing, which the run disproves.
    [ "$HARVESTED_STEEL" = 0 ] \
        || fail "SELFTEST: the steel extractor harvested 200 mB of honey and dropped the hive to level 2, so the assertion is alive"
fi
[ "$HARVESTED_STEEL" = 1 ] || fail "the steel extractor harvested no honey in 100 pumping ticks: $line"
STEAM_AFTER=$(steel_steam_of "$line")
echo "  steam tank: $STEAM_BEFORE -> $STEAM_AFTER mB"
[ "$STEAM_AFTER" = 0 ] \
    || fail "the harvest did not spend exactly 200 mB of steam (2 mB/t x 100 ticks): $line"
[ $(( STEAM_BEFORE - STEAM_AFTER )) = 200 ] \
    || fail "the parsed steam delta is not 200 mB ($STEAM_BEFORE -> $STEAM_AFTER): $line"
[ "$(pumping_of "$line")" = 0 ] || fail "the steel pump did not restart: $line"
[ "$(hive_of "$line")" = 2 ] || fail "the hive level did not drop to 2: $line"
LEVEL=$(hive_level_of "$SHIVE_X" 100 0)
echo "  hive honey_level after the harvest: $LEVEL"
[ "$LEVEL" = 2 ] || fail "the hive block's honey_level is '$LEVEL', not 2"
echo "  one honey level (3 -> 2) became 200 mB of honey for exactly 200 mB of steam spent"
say "extended_industrialization fluiddrain 200 $SEX 100 0 up"
REPLY=$(wait_chat "Extracted 200 mB of extended_industrialization:honey from tank 1.")
echo "  fluiddrain: $REPLY"
[ "$REPLY" = "Extracted 200 mB of extended_industrialization:honey from tank 1." ] \
    || fail "the harvested honey did not leave through the fluid capability: $REPLY"
line=$(info "$SEX" 100 0)
echo "  steel extractor after the drain: $line"
[ "$(extractor_honey_of "$line")" = 0 ] || fail "the steel extractor's tank still holds honey: $line"
echo "  the harvested honey left tank 1 through the fluid capability"

echo "== the electric honey extractor: 100 pumping ticks at 4 EU/t take one honey level =="
# The control: an extractor facing plain stone, fully powered, pumps nothing and spends nothing.
EXTRACTOR=extended_industrialization:electric_honey_extractor
CX=-2
ctl command "setblock $CX 100 2 $EXTRACTOR[facing=east]" >/dev/null
ctl command "setblock -1 100 2 minecraft:stone" >/dev/null
ctl wait 6
got=$(ctl block "$CX" 100 2 | jq -r '.name // .block // empty')
echo "  block($CX,100,2) = $got"
[ "$got" = "$EXTRACTOR" ] || fail "expected $EXTRACTOR at $CX,100,2, got '$got'"
say "extended_industrialization energy 32000 $CX 100 2"
REPLY=$(wait_chat "Energy set to 32000 FE.")
echo "  control energy: $REPLY"
[ "$REPLY" = "Energy set to 32000 FE." ] \
    || fail "the control extractor's buffer did not take 32,000 FE: $REPLY"
ctl wait 40
line=$(info "$CX" 100 2)
echo "  control extractor after 40 powered ticks facing stone: $line"
[ "$(extractor_honey_of "$line")" = 0 ] || fail "the hive-less extractor harvested honey: $line"
[ "$(pumping_of "$line")" = 0 ] || fail "the hive-less extractor banked pumping ticks: $line"
[ "$(extractor_fe_of "$line")" = 32000 ] || fail "the hive-less extractor spent FE: $line"
[ "$(hive_of "$line")" = none ] || fail "stone was read as a hive: $line"
echo "  the hive-less control harvested nothing and spent nothing"

# The harvest: a beehive in the facing direction, exactly 400 EU (4 EU x 100 ticks) in the
# buffer, so the run stops dead on the harvest tick and every number is exact.
EX=2
HIVE_X=3
ctl command "setblock $HIVE_X 100 0 minecraft:beehive[facing=west,honey_level=3]" >/dev/null
ctl command "setblock $EX 100 0 $EXTRACTOR[facing=east]" >/dev/null
ctl wait 6
got=$(ctl block "$EX" 100 0 | jq -r '.name // .block // empty')
echo "  block($EX,100,0) = $got"
[ "$got" = "$EXTRACTOR" ] || fail "expected $EXTRACTOR at $EX,100,0, got '$got'"
STATE=$(ctl block "$HIVE_X" 100 0 | jq -r '.state // empty')
echo "  hive state: $STATE"
case "$STATE" in
    *"honey_level=3"*) ;;
    *) fail "the placed hive does not read honey_level=3: $STATE" ;;
esac
line=$(info "$EX" 100 0)
echo "  fresh extractor: $line"
[ "$(extractor_honey_of "$line")" = 0 ] || fail "a fresh extractor holds honey: $line"
[ "$(hive_of "$line")" = 3 ] || fail "the extractor does not see the hive in front: $line"
say "extended_industrialization energy 4000 $EX 100 0"
REPLY=$(wait_chat "Energy set to 4000 FE.")
echo "  extractor energy: $REPLY"
[ "$REPLY" = "Energy set to 4000 FE." ] \
    || fail "the extractor's buffer did not take 4,000 FE: $REPLY"
HARVESTED=0
for _ in $(seq 1 30); do
    line=$(info "$EX" 100 0)
    if [ "$(extractor_honey_of "$line")" = 400 ]; then
        HARVESTED=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the pumping run: $line"
if [ "$SELFTEST" = extractor ]; then
    # The flipped assertion: it says the extractor harvested nothing, which the run disproves.
    [ "$HARVESTED" = 0 ] \
        || fail "SELFTEST: the extractor harvested 400 mB of honey and dropped the hive to level 2, so the assertion is alive"
fi
[ "$HARVESTED" = 1 ] || fail "the extractor harvested no honey in 100 pumping ticks: $line"
[ "$(extractor_fe_of "$line")" = 0 ] \
    || fail "the harvest did not spend exactly 400 EU (4,000 FE): $line"
[ "$(hive_of "$line")" = 2 ] || fail "the hive level did not drop to 2: $line"
LEVEL=$(hive_level_of "$HIVE_X" 100 0)
echo "  hive honey_level after the harvest: $LEVEL"
[ "$LEVEL" = 2 ] || fail "the hive block's honey_level is '$LEVEL', not 2"
echo "  one honey level (3 -> 2) became 400 mB of honey for exactly 400 EU spent"
say "extended_industrialization fluiddrain 400 $EX 100 0 up"
REPLY=$(wait_chat "Extracted 400 mB of extended_industrialization:honey from tank 0.")
echo "  fluiddrain: $REPLY"
[ "$REPLY" = "Extracted 400 mB of extended_industrialization:honey from tank 0." ] \
    || fail "the harvested honey did not leave through the fluid capability: $REPLY"
line=$(info "$EX" 100 0)
echo "  extractor after the drain: $line"
[ "$(extractor_honey_of "$line")" = 0 ] || fail "the extractor's tank still holds honey: $line"
echo "  the harvested honey left tank 0 through the fluid capability"

echo "== the electric extractor's redstone control: a low-signal module blocks the pump =="
# Deviation 17's redstone half (slice 49): upstream wraps the harvesting tick in a
# RedstoneControlComponent, so a low-signal module with a neighbour signal in place
# banks no pumping ticks, spends no FE and takes no honey level; the block leaving
# resumes the pump. The no-module twin beside it is the differential: the same
# redstone block does not stop a machine with no module fitted.
GX=2
GZ=4
GHIVE_X=3
GRS_Z=5
ctl command "setblock $GHIVE_X 100 $GZ minecraft:beehive[facing=west,honey_level=3]" >/dev/null
ctl command "setblock $GX 100 $GZ $EXTRACTOR[facing=east]" >/dev/null
ctl wait 6
got=$(ctl block "$GX" 100 $GZ | jq -r '.name // .block // empty')
echo "  block($GX,100,$GZ) = $got"
[ "$got" = "$EXTRACTOR" ] || fail "expected $EXTRACTOR at $GX,100,$GZ, got '$got'"
say "extended_industrialization extractorrs $GX 100 $GZ low"
REPLY=$(wait_chat "Extractor redstone mode set to low.")
echo "  extractorrs: $REPLY"
[ "$REPLY" = "Extractor redstone mode set to low." ] \
    || fail "the extractor's redstone module was not fitted: $REPLY"
ctl command "setblock $GX 100 $GRS_Z minecraft:redstone_block" >/dev/null
ctl wait 2
say "extended_industrialization energy 4000 $GX 100 $GZ"
REPLY=$(wait_chat "Energy set to 4000 FE.")
echo "  gated extractor energy: $REPLY"
[ "$REPLY" = "Energy set to 4000 FE." ] \
    || fail "the gated extractor's buffer did not take 4,000 FE: $REPLY"
line=$(info "$GX" 100 $GZ)
echo "  gated extractor: $line"
case "$line" in
    *"redstone low signal high allowed no"*) ;;
    *) fail "the low-signal module did not read blocked at the redstone block: $line" ;;
esac
ctl wait 120
line=$(info "$GX" 100 $GZ)
BLOCKED_PUMPING=$(pumping_of "$line")
echo "  after 120 gated ticks: $line"
[ "$BLOCKED_PUMPING" = 0 ] || fail "the redstone-blocked extractor banked pumping ticks: $line"
[ "$(extractor_fe_of "$line")" = 4000 ] || fail "the redstone-blocked extractor spent FE: $line"
[ "$(extractor_honey_of "$line")" = 0 ] || fail "the redstone-blocked extractor harvested honey: $line"
BLOCKED_LEVEL=$(hive_level_of "$GHIVE_X" 100 $GZ)
echo "  gated hive honey_level: $BLOCKED_LEVEL"
[ "$BLOCKED_LEVEL" = 3 ] || fail "the redstone-blocked extractor took a honey level"
echo "  the blocked extractor banked no ticks, spent no FE and took no level"
if [ "$SELFTEST" = extractorrs ]; then
    # The inverted assertion: it says the blocked machine pumped, which the run disproves.
    [ "$BLOCKED_PUMPING" = 1 ] \
        || fail "SELFTEST: the blocked extractor banked 0 pumping ticks, so the assertion is alive (selftest: must fail)"
fi
ctl command "setblock $GX 100 $GRS_Z minecraft:air" >/dev/null
RESUMED=0
for _ in $(seq 1 30); do
    line=$(info "$GX" 100 $GZ)
    if [ "$(extractor_honey_of "$line")" = 400 ]; then
        RESUMED=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the redstone block left: $line"
[ "$RESUMED" = 1 ] || fail "the extractor did not resume after the redstone block left: $line"
[ "$(extractor_fe_of "$line")" = 0 ] \
    || fail "the resumed harvest did not spend exactly 400 EU (4,000 FE): $line"
[ "$(hive_of "$line")" = 2 ] || fail "the resumed extractor did not take one honey level: $line"
LEVEL=$(hive_level_of "$GHIVE_X" 100 $GZ)
echo "  resumed hive honey_level: $LEVEL"
[ "$LEVEL" = 2 ] || fail "the hive block's honey_level is '$LEVEL', not 2"
echo "  the pump resumed: one honey level (3 -> 2) became 400 mB for exactly 4,000 FE"

# The differential: no module fitted, the same redstone block beside the machine,
# and the pump runs to its harvest (an empty module stack always allows).
DX=2
DZ=6
DHIVE_X=3
DRS_Z=7
ctl command "setblock $DHIVE_X 100 $DZ minecraft:beehive[facing=west,honey_level=3]" >/dev/null
ctl command "setblock $DX 100 $DZ $EXTRACTOR[facing=east]" >/dev/null
ctl command "setblock $DX 100 $DRS_Z minecraft:redstone_block" >/dev/null
ctl wait 6
say "extended_industrialization energy 4000 $DX 100 $DZ"
REPLY=$(wait_chat "Energy set to 4000 FE.")
[ "$REPLY" = "Energy set to 4000 FE." ] \
    || fail "the no-module extractor's buffer did not take 4,000 FE: $REPLY"
line=$(info "$DX" 100 $DZ)
echo "  no-module extractor beside a redstone block: $line"
case "$line" in
    *"redstone none signal high allowed yes"*) ;;
    *) fail "the no-module extractor does not read allowed at a signal: $line" ;;
esac
DIFFERENTIAL=0
for _ in $(seq 1 30); do
    line=$(info "$DX" 100 $DZ)
    if [ "$(extractor_honey_of "$line")" = 400 ]; then
        DIFFERENTIAL=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the no-module run: $line"
[ "$DIFFERENTIAL" = 1 ] \
    || fail "the no-module extractor did not harvest beside a redstone block: $line"
echo "  the no-module differential harvested: the redstone block alone stops nothing"

echo "== the extractor's fluid auto-extract: the harvested honey leaves into the output neighbour =="
# Deviation 17's fluid half: MIInventory.autoExtractFluids pushes the output tank into the
# neighbour on the output face every tick (outside the redstone gate), so the honey leaves with
# no drain command. The output face is a saved word (exOut, north by default) and extractorout
# is its harness surface (MI's wrench is not carried here).
EAX=6; EAZ=10; EAHIVE_X=7; EACAN_Z=9
ctl command "setblock $EAX 100 $EACAN_Z extended_industrialization:electric_canning_machine" >/dev/null
ctl command "setblock $EAHIVE_X 100 $EAZ minecraft:beehive[facing=west,honey_level=3]" >/dev/null
ctl command "setblock $EAX 100 $EAZ $EXTRACTOR[facing=east]" >/dev/null
ctl wait 6
got=$(ctl block "$EAX" 100 "$EAZ" | jq -r '.name // .block // empty')
echo "  block($EAX,100,$EAZ) = $got"
[ "$got" = "$EXTRACTOR" ] || fail "expected $EXTRACTOR at $EAX,100,$EAZ, got '$got'"
say "extended_industrialization extractorout $EAX 100 $EAZ north"
REPLY=$(wait_chat "Extractor output face set to north.")
echo "  extractorout: $REPLY"
[ "$REPLY" = "Extractor output face set to north." ] \
    || fail "the extractor's output face was not set: $REPLY"
line=$(info "$EAX" 100 "$EAZ")
echo "  extractor with its output neighbour: $line"
[ "$(harvester_output_of "$line")" = north ] \
    || fail "the extractor does not read its output face: $line"
say "extended_industrialization energy 4000 $EAX 100 $EAZ"
REPLY=$(wait_chat "Energy set to 4000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 4000 FE." ] \
    || fail "the auto-extracting extractor's buffer did not take 4,000 FE: $REPLY"
EA_EXTRACTED=0
for _ in $(seq 1 30); do
    line=$(info "$EAX" 100 "$EAZ")
    canline=$(info "$EAX" 100 "$EACAN_Z")
    if [ "$(honey_in_mb "$canline")" = 400 ] && [ "$(extractor_honey_of "$line")" = 0 ]; then
        EA_EXTRACTED=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  extractor after the harvest: $line"
echo "  output neighbour: $canline"
if [ "$SELFTEST" = extractorauto ]; then
    # The inverted assertion: it says the honey never left the extractor, which the run disproves.
    [ "$EA_EXTRACTED" = 0 ] \
        || fail "SELFTEST: the extractor auto-extracted its honey into its neighbour, so the assertion is alive (selftest: must fail)"
fi
[ "$EA_EXTRACTED" = 1 ] \
    || fail "the extractor's honey did not leave into its output neighbour: $line / $canline"
[ "$(hive_of "$line")" = 2 ] || fail "the auto-extracting extractor took no honey level: $line"
echo "  the harvested 400 mB left the extractor's tank into the neighbour with no drain command"
# The differential: the same harvest with no neighbour keeps its 400 mB.
EDX=10; EDZ=10; EDHIVE_X=11
ctl command "setblock $EDHIVE_X 100 $EDZ minecraft:beehive[facing=west,honey_level=3]" >/dev/null
ctl command "setblock $EDX 100 $EDZ $EXTRACTOR[facing=east]" >/dev/null
ctl wait 6
say "extended_industrialization energy 4000 $EDX 100 $EDZ"
REPLY=$(wait_chat "Energy set to 4000 FE.")
[ "$REPLY" = "Energy set to 4000 FE." ] \
    || fail "the no-neighbour extractor's buffer did not take 4,000 FE: $REPLY"
EXTRACTOR_KEPT=0
for _ in $(seq 1 30); do
    line=$(info "$EDX" 100 "$EDZ")
    if [ "$(extractor_honey_of "$line")" = 400 ]; then
        EXTRACTOR_KEPT=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  extractor with no neighbour: $line"
[ "$EXTRACTOR_KEPT" = 1 ] || fail "the no-neighbour extractor lost its honey: $line"
echo "  the no-neighbour differential kept its 400 mB"

echo "== the machine keeps its state across a relaunch =="
before=$(info "$X" "$Y" "$Z")
echo "  before: $before"
BE=$(energy_of "$before")
BIN=$(in_mb "$before")
BOUT=$(out_mb "$before")
ctl command "save-all" >/dev/null 2>&1 || true
ctl wait 10
ctl quit >/dev/null 2>&1 || true
sleep 2
launch
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 20
after=$(info "$X" "$Y" "$Z")
echo "  after: $after"
[ "$(energy_of "$after")" = "$BE" ] || fail "the buffer changed across the relaunch ($BE -> $(energy_of "$after"))"
[ "$(in_mb "$after")" = "$BIN" ] || fail "the input tank changed across the relaunch ($BIN -> $(in_mb "$after"))"
[ "$(out_mb "$after")" = "$BOUT" ] || fail "the output tank changed across the relaunch ($BOUT -> $(out_mb "$after"))"
[ "$(slot_of "$after" 0)" = "minecraft:potion(minecraft:awkward) x1" ] \
    || fail "the input slot changed across the relaunch: $after"

echo "== the solar panels: the day's sun makes FE, and what hides it makes none =="
# Noon, clear weather, and the arena's shaft above: the only thing that can cover the sky is the
# block the differential places.
ctl command "time set noon" >/dev/null
ctl command "weather clear 1000000" >/dev/null
ctl wait 6
LV=4; LVM=5; MV=6; HV=7
for pair in "$LV:lv" "$LVM:lv" "$MV:mv" "$HV:hv"; do
    x=${pair%%:*}
    tier=${pair##*:}
    ctl command "setblock $x 100 0 extended_industrialization:${tier}_solar_panel" >/dev/null
done
ctl wait 8
for pair in "$LV:lv" "$LVM:lv" "$MV:mv" "$HV:hv"; do
    x=${pair%%:*}
    tier=${pair##*:}
    got=$(ctl block "$x" 100 0 | jq -r '.name // .block // empty')
    echo "  block($x,100,0) = $got"
    [ "$got" = "extended_industrialization:${tier}_solar_panel" ] \
        || fail "expected extended_industrialization:${tier}_solar_panel at $x,100,0, got '$got'"
done

line=$(info "$LV" 100 0)
echo "  fresh LV panel: $line"
case "$line" in
    *"extended_industrialization:lv_solar_panel at $LV,100,0:"*) ;;
    *) fail "the info command does not answer for a solar panel: $line" ;;
esac
[ "$(energy_of "$line")" = 0 ] || fail "a fresh panel holds FE: $line"
[ "$(capacity_of "$line")" = 32000 ] || fail "the LV panel's buffer is not 32,000 FE: $line"
[ "$(cell_of "$line")" = none ] || fail "a fresh panel holds a cell: $line"
[ "$(rate_of "$line")" != 0 ] && fail "a panel with no cell makes a rate: $line"
case "$line" in
    *"sky yes"*) ;;
    *) fail "the panel cannot see the sky: the arena's shaft is not open ($line)" ;;
esac
echo "  the panel is empty, sees the sky and makes nothing without a cell"

ctl wait 40
line=$(info "$LV" 100 0)
echo "  after 40 ticks with no cell: $line"
[ "$(energy_of "$line")" = 0 ] || fail "a panel with no cell made FE: $line"

echo "== the cell's rate makes the buffer rise, and the readouts' t= differ =="
put_slot "$LV" 100 0 0 extended_industrialization:lv_photovoltaic_cell
ctl wait 4
BEFORE=$(info "$LV" 100 0)
echo "  with the LV cell: $BEFORE"
CELL=$(cell_of "$BEFORE")
# The wear count moves while the panel runs, so the shape is asserted, not the tick it was read on.
case "$CELL" in
    "extended_industrialization:lv_photovoltaic_cell (lv) "*"/12000 left, 32 EU/t, match yes") ;;
    *) fail "the cell's component does not read back as the jar's LV cell: '$CELL'" ;;
esac
[ "$(rate_of "$BEFORE")" = 320 ] || fail "the LV panel's rate is not 320 FE/t at noon: $BEFORE"
E1=$(energy_of "$BEFORE")
T1=$(tick_of "$BEFORE")
ctl wait 40
AFTER=$(info "$LV" 100 0)
echo "  after 40 ticks: $AFTER"
E2=$(energy_of "$AFTER")
T2=$(tick_of "$AFTER")
[ -n "$T1" ] && [ -n "$T2" ] && [ "$T2" -gt "$T1" ] \
    || fail "the two readouts are not distinct ticks (t=$T1 then t=$T2)"
if [ "$SELFTEST" = 1 ]; then
    # The flipped assertion: it says the buffer stood still, which the run above disproves.
    [ "$E2" -le "$E1" ] \
        || fail "SELFTEST: the LV panel's buffer rose from $E1 to $E2 FE in the sun, so the assertion is alive (selftest, must fail)"
fi
[ "$E2" -gt "$E1" ] || fail "the LV panel's buffer did not rise in the sun ($E1 -> $E2 FE)"
[ $((E2 - E1)) -ge 8000 ] \
    || fail "the LV panel made only $((E2 - E1)) FE between t=$T1 and t=$T2 (40 ticks at 320 FE/t is 12,800)"
echo "  the buffer rose $E1 -> $E2 FE across t=$T1 -> t=$T2"

echo "== differential: a covered sky stops it, and uncovering starts it again =="
ctl command "setblock $LV 101 0 minecraft:stone" >/dev/null
ctl wait 6
COVERED=$(info "$LV" 100 0)
echo "  under a block: $COVERED"
case "$COVERED" in
    *"sky no"*) ;;
    *) fail "a block above the panel left the sky visible: $COVERED" ;;
esac
[ "$(rate_of "$COVERED")" = 0 ] || fail "a panel under a block still makes a rate: $COVERED"
E3=$(energy_of "$COVERED")
ctl wait 40
STILL=$(info "$LV" 100 0)
echo "  after 40 ticks under the block: $STILL"
[ "$(energy_of "$STILL")" = "$E3" ] \
    || fail "the panel made FE with its sky covered ($E3 -> $(energy_of "$STILL"))"

# Empty it through the energy capability, then take the block away: the same panel starts again, so
# the differential is the sky and not a dead panel.
say "extended_industrialization drain 1000000 $LV 100 0 down"
ctl wait 4
DRAINED=$(wait_chat "Extracted $E3 FE.")   # the exact amount: an older "Extracted" line is no proof
echo "  drain down: $DRAINED"
[ "$DRAINED" = "Extracted $E3 FE." ] || fail "the drain did not take the whole buffer ($E3 FE): $DRAINED"
line=$(info "$LV" 100 0)
[ "$(energy_of "$line")" = 0 ] || fail "the drained panel still holds FE: $line"
ctl command "setblock $LV 101 0 minecraft:air" >/dev/null
ctl wait 6
UNCOVERED=$(info "$LV" 100 0)
echo "  uncovered again: $UNCOVERED"
case "$UNCOVERED" in
    *"sky yes"*) ;;
    *) fail "the panel's sky is still covered after the block was taken away: $UNCOVERED" ;;
esac
ctl wait 40
AGAIN=$(info "$LV" 100 0)
echo "  after 40 ticks in the sun again: $AGAIN"
[ "$(energy_of "$AGAIN")" -gt 0 ] || fail "the uncovered panel made no FE: $AGAIN"

echo "== differential: the night makes none either =="
ctl command "time set midnight" >/dev/null
ctl wait 6
NIGHT=$(info "$LV" 100 0)
echo "  at midnight: $NIGHT"
[ "$(rate_of "$NIGHT")" = 0 ] || fail "the panel makes a rate at midnight: $NIGHT"
N1=$(energy_of "$NIGHT")
ctl wait 40
NIGHT2=$(info "$LV" 100 0)
echo "  after 40 ticks at midnight: $NIGHT2"
[ "$(energy_of "$NIGHT2")" = "$N1" ] \
    || fail "the panel made FE at midnight ($N1 -> $(energy_of "$NIGHT2"))"
ctl command "time set noon" >/dev/null
ctl wait 6
DAY=$(info "$LV" 100 0)
echo "  noon again: $DAY"
[ "$(rate_of "$DAY")" = 320 ] || fail "the panel's rate did not come back at noon: $DAY"

echo "== the buffer leaves through the energy capability, every face but the top =="
# Covered again, so the buffer is frozen while the drain arithmetic is read: a panel in the sun would
# refill faster than a read can round-trip.
ctl command "setblock $LV 101 0 minecraft:stone" >/dev/null
ctl wait 6
DAY=$(info "$LV" 100 0)
E4=$(energy_of "$DAY")
TAKEN=$(( E4 < 5000 ? E4 : 5000 ))
say "extended_industrialization drain 5000 $LV 100 0 down"
ctl wait 4
GOT=$(wait_chat "Extracted $TAKEN FE.")   # the exact amount, so a stale reply cannot pass
echo "  drain 5000 down: $GOT"
[ "$GOT" = "Extracted $TAKEN FE." ] || fail "the down face did not give $TAKEN FE: $GOT"
line=$(info "$LV" 100 0)
echo "  after the drain: $line"
[ "$(energy_of "$line")" = $(( E4 - TAKEN )) ] || fail "the buffer did not lose the drained FE: $line"
say "extended_industrialization drain 5000 $LV 100 0 up"
ctl wait 4
UP=$(wait_chat "no energy on its up face")
echo "  drain up: $UP"
[ -n "$UP" ] || fail "the top face did not refuse the drain"
line=$(info "$LV" 100 0)
[ "$(energy_of "$line")" = $(( E4 - TAKEN )) ] || fail "the refused drain changed the buffer: $line"
say "extended_industrialization drain 1000 $LV 100 0 sideways"
ctl wait 4
SIDEWAYS=$(wait_chat "Unknown face")
echo "  drain sideways: $SIDEWAYS"
[ -n "$SIDEWAYS" ] || fail "an unknown face was not refused"
ctl command "setblock $LV 101 0 minecraft:air" >/dev/null
ctl wait 6

echo "== differential: a cell of another tier is not used =="
put_slot "$LVM" 100 0 0 extended_industrialization:mv_photovoltaic_cell
ctl wait 40
MISMATCH=$(info "$LVM" 100 0)
echo "  an MV cell in an LV panel: $MISMATCH"
case "$(cell_of "$MISMATCH")" in
    *"match no") ;;
    *) fail "the MV cell does not read back as another tier: $MISMATCH" ;;
esac
[ "$(rate_of "$MISMATCH")" = 0 ] || fail "an LV panel made a rate from an MV cell: $MISMATCH"
[ "$(energy_of "$MISMATCH")" = 0 ] || fail "an LV panel made FE from an MV cell: $MISMATCH"

echo "== the MV and HV panels make their own cells' rates =="
put_slot "$MV" 100 0 0 extended_industrialization:mv_photovoltaic_cell
put_slot "$HV" 100 0 0 extended_industrialization:hv_photovoltaic_cell
ctl wait 40
MVLINE=$(info "$MV" 100 0)
echo "  MV panel: $MVLINE"
[ "$(capacity_of "$MVLINE")" = 128000 ] || fail "the MV panel's buffer is not 128,000 FE: $MVLINE"
[ "$(rate_of "$MVLINE")" = 1280 ] || fail "the MV panel's rate is not 1,280 FE/t at noon: $MVLINE"
[ "$(energy_of "$MVLINE")" -gt 0 ] || fail "the MV panel made no FE: $MVLINE"
HVLINE=$(info "$HV" 100 0)
echo "  HV panel: $HVLINE"
[ "$(capacity_of "$HVLINE")" = 512000 ] || fail "the HV panel's buffer is not 512,000 FE: $HVLINE"
[ "$(rate_of "$HVLINE")" = 5120 ] || fail "the HV panel's rate is not 5,120 FE/t at noon: $HVLINE"
[ "$(energy_of "$HVLINE")" -gt 0 ] || fail "the HV panel made no FE: $HVLINE"

echo "== the panels keep their buffer, their cell and its wear across a relaunch =="
# Covered, so the buffer cannot move between the two reads.
ctl command "setblock $LV 101 0 minecraft:stone" >/dev/null
ctl wait 6
PRE=$(info "$LV" 100 0)
echo "  before: $PRE"
PE=$(energy_of "$PRE")
PCELL=$(cell_of "$PRE")
ctl command "save-all" >/dev/null 2>&1 || true
ctl wait 10
ctl quit >/dev/null 2>&1 || true
sleep 2
launch
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 20
POST=$(info "$LV" 100 0)
echo "  after: $POST"
[ "$(energy_of "$POST")" = "$PE" ] \
    || fail "the panel's buffer changed across the relaunch ($PE -> $(energy_of "$POST"))"
[ "$(cell_of "$POST")" = "$PCELL" ] \
    || fail "the panel's cell or its wear changed across the relaunch ('$PCELL' -> '$(cell_of "$POST")')"

echo "== distilled water: a panel makes 1.5x the energy and wears its cell half as fast =="
ctl command "setblock $LV 101 0 minecraft:air" >/dev/null
ctl command "time set noon" >/dev/null
ctl command "weather clear 1000000" >/dev/null
ctl wait 6
say "extended_industrialization drain 1000000 $LV 100 0 down"
ctl wait 4
DRAINED=$(wait_chat "Extracted")
echo "  drain before the distilled phase: $DRAINED"
[ -n "$(energy_of "$(info "$LV" 100 0)")" ] || fail "no panel readout for the distilled baseline"
DRY1=$(info "$LV" 100 0)
echo "  dry panel at noon: $DRY1"
[ "$(rate_of "$DRY1")" = 320 ] || fail "the dry LV panel's rate is not 320 FE/t: $DRY1"
# (The buffer is not 0 here: the drain took it empty, and the panel has been refilling at
# 320 FE/t since, at noon under a clear sky — the drain reply above is the emptying proof.)
L1=$(cell_left_of "$DRY1")
ctl wait 40
DRY2=$(info "$LV" 100 0)
echo "  dry panel after 40 ticks: $DRY2"
L2=$(cell_left_of "$DRY2")
DRY_WEAR=$(( L1 - L2 ))
[ "$DRY_WEAR" -ge 30 ] \
    || fail "the dry panel's cell did not wear about a tick a tick ($L1 -> $L2 left): $DRY2"
say "extended_industrialization fluid 4000 $LV 100 0 distilled_water"
REPLY=$(wait_chat "Inserted 4000 mB of extended_industrialization:distilled_water into tank 0.")
echo "  fluid distilled_water: $REPLY"
[ "$REPLY" = "Inserted 4000 mB of extended_industrialization:distilled_water into tank 0." ] \
    || fail "the panel's tank did not take distilled water: $REPLY"
# Empty the buffer again (the dry baseline refilled it) so the wet rise has the full 32,000 FE of room.
say "extended_industrialization drain 1000000 $LV 100 0 down"
ctl wait 4
wait_chat "Extracted" >/dev/null
WET1=$(info "$LV" 100 0)
echo "  watered panel: $WET1"
[ "$(rate_of "$WET1")" = 480 ] \
    || fail "the distilled-water LV panel's rate is not 480 FE/t (1.5 x 320): $WET1"
E1=$(energy_of "$WET1"); C1=$(cell_left_of "$WET1"); M1=$(panel_distilled_of "$WET1"); T1=$(tick_of "$WET1")
[ -n "$C1" ] && [ -n "$M1" ] || fail "the watered panel does not read back its cell and tank: $WET1"
ctl wait 40
WET2=$(info "$LV" 100 0)
echo "  watered panel after 40 ticks: $WET2"
E2=$(energy_of "$WET2"); C2=$(cell_left_of "$WET2"); M2=$(panel_distilled_of "$WET2"); T2=$(tick_of "$WET2")
[ -n "$T1" ] && [ -n "$T2" ] && [ "$T2" -gt "$T1" ] \
    || fail "the two watered-panel readouts are not distinct ticks (t=$T1 then t=$T2)"
if [ "$SELFTEST" = distilled ]; then
    # The flipped assertion: it says the watered buffer stood still, which the run above disproves.
    [ "$E2" -le "$E1" ] \
        || fail "SELFTEST: the distilled panel's buffer rose from $E1 to $E2 FE, so the assertion is alive"
fi
[ "$E2" -gt "$E1" ] || fail "the distilled panel's buffer did not rise ($E1 -> $E2 FE)"
[ $(( E2 - E1 )) -ge 12000 ] \
    || fail "the distilled panel made only $(( E2 - E1 )) FE between t=$T1 and t=$T2 (480 FE/t is 1.5x the dry 320)"
WET_WEAR=$(( C1 - C2 ))
[ "$WET_WEAR" -lt "$DRY_WEAR" ] && [ $(( WET_WEAR * 2 )) -le $(( DRY_WEAR + 10 )) ] \
    || fail "the watered cell wore $WET_WEAR ticks where the dry cell wore $DRY_WEAR (distilled water halves the wear)"
[ "$M2" -lt "$M1" ] \
    || fail "the watered panel spent no distilled water ($M1 -> $M2 mB)"
echo "  the distilled panel rose $E1 -> $E2 FE across t=$T1 -> t=$T2, wore $WET_WEAR ticks against the dry $DRY_WEAR, and spent $(( M1 - M2 )) mB of distilled water"

echo "== the solar panel's auto-output and redstone control =="
# Upstream's panel tick: `if (generator.getEnergyEfficiency() > 0 &&
# redstoneControl.doAllowNormalOperation(this)) generator.tick();` then
# `EnergyHelper.autoOutput(this, orientation, tier, extractable)` into the one
# output face (north by default; the wrench surface is the panelout command).
ctl command "time set noon" >/dev/null
ctl command "weather clear 1000000" >/dev/null
ctl wait 6
AX=8; AZ=1
ctl command "setblock $AX 100 $AZ extended_industrialization:lv_solar_panel" >/dev/null
ctl command "setblock $AX 100 0 extended_industrialization:electric_canning_machine" >/dev/null
ctl wait 8
put_slot "$AX" 100 "$AZ" 0 extended_industrialization:lv_photovoltaic_cell
ctl wait 4
# The neighbour is this phase's measuring vessel: empty it before every leg so a
# saturated 32,000 FE buffer can never make an assertion vacuous.
zero_machine() {
    # Not asserted empty afterwards: a running panel refills it in the read gap,
    # so the leg reads its baseline after this and asserts the delta (or the
    # exact standstill, under a covered sky).
    say "extended_industrialization energy 0 $AX 100 0"
    ctl wait 4
    echo "  the neighbour machine was emptied: $(info "$AX" 100 0)"
}
zero_machine
P0=$(info "$AX" 100 "$AZ")
M0=$(info "$AX" 100 0)
echo "  panel: $P0"
echo "  neighbour machine: $M0"
[ "$(panel_output_of "$P0")" = north ] \
    || fail "a fresh panel's output face is not north: $P0"
[ "$(panel_allowed_of "$P0")" = yes ] \
    || fail "a fresh panel's redstone control does not allow: $P0"
ME0=$(energy_of "$M0"); MT0=$(tick_of "$M0")
ctl wait 20
P1=$(info "$AX" 100 "$AZ"); M1=$(info "$AX" 100 0)
ME1=$(energy_of "$M1"); MT1=$(tick_of "$M1")
DT=$(( MT1 - MT0 )); GOT=$(( ME1 - ME0 ))
echo "  across $DT ticks the panel pushed $GOT FE into the machine (parsed $ME0 -> $ME1, no drain issued)"
if [ "$SELFTEST" = solaroutput ]; then
    [ "$GOT" -eq 0 ] \
        || fail "SELFTEST: the LV panel auto-output $GOT FE to its neighbour, so the assertion is alive (selftest: must fail)"
fi
[ "$DT" -ge 18 ] || fail "the two machine readouts are not a 20-tick span (t=$MT0 then t=$MT1)"
[ "$GOT" -ge $(( 320 * (DT - 2) )) ] && [ "$GOT" -le $(( 320 * (DT + 2) )) ] \
    || fail "the panel pushed $GOT FE across $DT ticks, not its parsed 320 FE/t (a two-tick read skew allowed)"

echo "== redstone control: a low-signal module blocks the generator on a signal =="
say "extended_industrialization panelrs $AX 100 $AZ low"
REPLY=$(wait_chat "Panel redstone mode set to low.")
echo "  panelrs low: $REPLY"
[ "$REPLY" = "Panel redstone mode set to low." ] || fail "the panel's redstone mode was not set: $REPLY"
# The redstone block goes beside the panel, not above it: above would also cover
# its sky, and the freeze would not be the redstone gate's.
ctl command "setblock $AX 100 2 minecraft:redstone_block" >/dev/null
ctl wait 6
PR=$(info "$AX" 100 "$AZ")
echo "  with a redstone block beside it: $PR"
[ "$(panel_redstone_of "$PR")" = low ] || fail "the panel's mode does not read back: $PR"
[ "$(panel_signal_of "$PR")" = high ] || fail "the panel does not read the neighbor signal: $PR"
[ "$(panel_allowed_of "$PR")" = no ] || fail "a low-signal module still allows on a signal: $PR"
[ "$(rate_of "$PR")" = 320 ] || fail "the sunlight rate changed (the gate is not the sun): $PR"
MR0=$(energy_of "$(info "$AX" 100 0)"); CR0=$(cell_left_of "$PR")
ctl wait 20
PR2=$(info "$AX" 100 "$AZ"); MR1=$(energy_of "$(info "$AX" 100 0)")
echo "  after 20 blocked ticks: machine $MR0 -> $MR1, cell $(cell_left_of "$PR2") left"
[ "$MR1" = "$MR0" ] || fail "the panel kept pushing while its redstone control blocked ($MR0 -> $MR1)"
[ "$(cell_left_of "$PR2")" = "$CR0" ] \
    || fail "the cell wore while the redstone control blocked ($CR0 -> $(cell_left_of "$PR2"))"
ctl command "setblock $AX 100 2 minecraft:air" >/dev/null
ctl wait 6
PR3=$(info "$AX" 100 "$AZ")
[ "$(panel_allowed_of "$PR3")" = yes ] || fail "removing the block did not allow again: $PR3"
zero_machine
R2=$(info "$AX" 100 0); MR2=$(energy_of "$R2"); RT2=$(tick_of "$R2")
ctl wait 20
R3=$(info "$AX" 100 0); MR3=$(energy_of "$R3"); RT3=$(tick_of "$R3")
RDT=$(( RT3 - RT2 )); RGOT=$(( MR3 - MR2 ))
echo "  after $RDT resumed ticks: machine $MR2 -> $MR3 (+$RGOT)"
[ "$RGOT" -ge $(( 320 * (RDT - 2) )) ] && [ "$RGOT" -le $(( 320 * (RDT + 2) )) ] \
    || fail "the panel did not resume at its 320 FE/t after the block was removed (+$RGOT across $RDT ticks)"

echo "== covered-sky control: no generation and no push either =="
ctl command "setblock $AX 101 $AZ minecraft:stone" >/dev/null
ctl wait 10
zero_machine
PC=$(info "$AX" 100 "$AZ")
echo "  under a block: $PC"
case "$PC" in
    *"sky no"*) ;;
    *) fail "a block above the panel left the sky visible: $PC" ;;
esac
[ "$(rate_of "$PC")" = 0 ] || fail "a covered panel still makes a rate: $PC"
MC0=$(energy_of "$(info "$AX" 100 0)")
ctl wait 20
MC1=$(energy_of "$(info "$AX" 100 0)")
echo "  after 20 covered ticks: machine $MC0 -> $MC1"
[ "$MC1" = "$MC0" ] || fail "the panel pushed under a covered sky ($MC0 -> $MC1)"
ctl command "setblock $AX 101 $AZ minecraft:air" >/dev/null
ctl wait 6

echo "== differential: an LV neighbour takes nothing from an MV panel =="
ctl command "setblock 6 100 -1 extended_industrialization:electric_canning_machine" >/dev/null
ctl wait 8
MVLINE=$(info 6 100 0)
echo "  MV panel: $MVLINE"
[ "$(energy_of "$MVLINE")" -gt 0 ] || fail "the MV panel has nothing to push: $MVLINE"
MT0=$(energy_of "$(info 6 100 -1)")
ctl wait 20
MT1=$(energy_of "$(info 6 100 -1)")
echo "  the LV machine beside the MV panel: $MT0 -> $MT1"
[ "$MT1" = "$MT0" ] || fail "an MV panel pushed into an LV neighbour ($MT0 -> $MT1)"

echo "== the solar boilers: the sun makes steam, and what hides it makes none =="
# The two boilers stand in the arena's own sky shaft (x 3..8, z -1..1), one block beside the
# panels, so `canSeeSky(pos.above())` is true and only the block this phase places can cover it.
BX=4; SX=5; BZ=1
ctl command "setblock $BX 100 $BZ extended_industrialization:bronze_solar_boiler" >/dev/null
ctl command "setblock $SX 100 $BZ extended_industrialization:steel_solar_boiler" >/dev/null
ctl wait 8
BRONZE=extended_industrialization:bronze_solar_boiler
STEEL=extended_industrialization:steel_solar_boiler
for pair in "$BX:$BRONZE" "$SX:$STEEL"; do
    x=${pair%%:*}
    id=${pair#*:}
    got=$(ctl block "$x" 100 "$BZ" | jq -r '.name // .block // empty')
    echo "  block($x,100,$BZ) = $got"
    [ "$got" = "$id" ] || fail "expected $id at $x,100,$BZ, got '$got'"
done
BRONZE_LINE=$(info "$BX" 100 "$BZ")
echo "  fresh bronze boiler: $BRONZE_LINE"
[ "$(steam_of "$BRONZE_LINE")" = 0 ] || fail "a fresh boiler holds steam: $BRONZE_LINE"
[ "$(steam_capacity_of "$BRONZE_LINE")" = 8000 ] \
    || fail "the bronze boiler's steam tank is not 8,000 mB: $BRONZE_LINE"
[ "$(calcification_of "$BRONZE_LINE")" = 0 ] || fail "a fresh boiler is calcified: $BRONZE_LINE"
case "$BRONZE_LINE" in
    *"water empty"*) ;;
    *) fail "a fresh boiler's water tank is not empty: $BRONZE_LINE" ;;
esac
STEEL_LINE=$(info "$SX" 100 "$BZ")
echo "  fresh steel boiler: $STEEL_LINE"
[ "$(steam_capacity_of "$STEEL_LINE")" = 16000 ] \
    || fail "the steel boiler's steam tank is not 16,000 mB: $STEEL_LINE"

echo "== counterfactual: a boiler with no water makes no steam =="
ctl command "time set noon" >/dev/null
ctl command "weather clear 1000000" >/dev/null
ctl wait 6
DRY=$(info "$BX" 100 "$BZ")
echo "  dry boiler at noon: $DRY"
# `rate` is the machine's sunlight-and-calcification rate (upstream's `getEfficiency(true)`), not
# what it can make without water: `active no` and a still tank are the dry boiler's proof.
case "$DRY" in
    *"active no"*) ;;
    *) fail "a dry boiler reports active: $DRY" ;;
esac
[ "$(steam_of "$DRY")" = 0 ] || fail "a dry boiler holds steam: $DRY"
ctl wait 40
DRY2=$(info "$BX" 100 "$BZ")
echo "  after 40 dry ticks: $DRY2"
[ "$(steam_of "$DRY2")" = 0 ] || fail "a dry boiler made steam: $DRY2"

echo "== the water tank fills through the declared fluid capability =="
say "extended_industrialization fluid 4000 $BX 100 $BZ water"
REPLY=$(wait_chat "Inserted 4000 mB of minecraft:water into tank 0.")
echo "  fluid: $REPLY"
[ "$REPLY" = "Inserted 4000 mB of minecraft:water into tank 0." ] \
    || fail "the boiler's fluid capability did not take 4,000 mB: $REPLY"
FILLED=$(info "$BX" 100 "$BZ")
echo "  after the fill: $FILLED"
# The boiler is already in the sun when the fill lands, so it has spent a little water and made
# steam by the time the readback arrives: 4,000 mB at most, and never much less.
WATER=$(water_of "$FILLED")
[ -n "$WATER" ] && [ "$WATER" -le 4000 ] && [ "$WATER" -ge 3900 ] \
    || fail "the boiler's water tank does not hold about 4,000 mB: $FILLED"
[ "$(steam_of "$FILLED")" -gt 0 ] || fail "the filled boiler made no steam in the sun: $FILLED"

echo "== the sun makes steam, and the readouts' t= differ =="
BEFORE=$(info "$BX" 100 "$BZ")
echo "  before: $BEFORE"
[ "$(rate_mb_of "$BEFORE")" = 4 ] || fail "the bronze boiler's noon rate is not 4 mB/t: $BEFORE"
S1=$(steam_of "$BEFORE")
T1=$(tick_of "$BEFORE")
W1=$(water_of "$BEFORE")
ctl wait 40
AFTER=$(info "$BX" 100 "$BZ")
echo "  after 40 ticks: $AFTER"
S2=$(steam_of "$AFTER")
T2=$(tick_of "$AFTER")
[ -n "$T1" ] && [ -n "$T2" ] && [ "$T2" -gt "$T1" ] \
    || fail "the two boiler readouts are not distinct ticks (t=$T1 then t=$T2)"
if [ "$SELFTEST" = steam ]; then
    # The flipped assertion: it says the steam stood still, which the run above disproves.
    [ "$S2" -le "$S1" ] \
        || fail "SELFTEST: the boiler made $S1 -> $S2 mB of steam in the sun, so the assertion is alive"
fi
[ "$S2" -gt "$S1" ] || fail "the boiler made no steam in the sun ($S1 -> $S2 mB)"
[ $(( S2 - S1 )) -ge 100 ] \
    || fail "the boiler made only $(( S2 - S1 )) mB between t=$T1 and t=$T2 (40 ticks at 4 mB/t is 160)"
[ "$(water_of "$AFTER")" -lt "$W1" ] || fail "the boiler spent no water on its steam: $AFTER"
echo "  the steam rose $S1 -> $S2 mB across t=$T1 -> t=$T2, and the water fell $W1 -> $(water_of "$AFTER")"

echo "== the steam leaves through the declared fluid capability =="
# The boiler keeps producing while the drain round-trips, so the drain asks for everything and the
# assertion is that the capability gave at least what the readout held and the tank is then empty
# (only the ticks since the drain may be in it).
BEFORE=$(info "$BX" 100 "$BZ")
S3=$(steam_of "$BEFORE")
say "extended_industrialization fluiddrain 100000 $BX 100 $BZ down"
ctl wait 4
GOT=$(wait_chat "from tank 1.")
echo "  fluiddrain down: $GOT"
DRAINED=$(drained_of "$GOT")
[ -n "$DRAINED" ] || fail "the fluid capability did not answer the drain: $GOT"
[ "$DRAINED" -ge "$S3" ] \
    || fail "the fluid capability gave $DRAINED mB of steam, less than the $S3 mB it read: $GOT"
line=$(info "$BX" 100 "$BZ")
echo "  after the drain: $line"
# The drain's own round trip is ~15 ticks, so the tank may hold what the boiler made since; it
# must be far below what it held before (4 mB a tick at noon).
AFTER_STEAM=$(steam_of "$line")
[ "$AFTER_STEAM" -lt "$S3" ] && [ "$AFTER_STEAM" -le 100 ] \
    || fail "the drained steam stayed in the tank ($S3 -> $AFTER_STEAM mB): $line"
say "extended_industrialization fluiddrain 1000 $BX 100 $BZ sideways"
ctl wait 4
SIDEWAYS=$(wait_chat "Unknown face")
echo "  fluid drain sideways: $SIDEWAYS"
[ -n "$SIDEWAYS" ] || fail "an unknown fluid face was not refused"

echo "== differential: a covered sky stops the boiler, and uncovering starts it again =="
ctl command "setblock $BX 101 $BZ minecraft:stone" >/dev/null
ctl wait 6
COVERED=$(info "$BX" 100 "$BZ")
echo "  under a block: $COVERED"
case "$COVERED" in
    *"sky no"*) ;;
    *) fail "a block above the boiler left the sky visible: $COVERED" ;;
esac
[ "$(rate_mb_of "$COVERED")" = 0 ] || fail "a covered boiler still has a rate: $COVERED"
C1=$(steam_of "$COVERED")
ctl wait 40
STILL=$(info "$BX" 100 "$BZ")
echo "  after 40 ticks under the block: $STILL"
[ "$(steam_of "$STILL")" = "$C1" ] \
    || fail "the boiler made steam with its sky covered ($C1 -> $(steam_of "$STILL"))"
ctl command "setblock $BX 101 $BZ minecraft:air" >/dev/null
ctl wait 40
AGAIN=$(info "$BX" 100 "$BZ")
echo "  after 40 ticks uncovered: $AGAIN"
[ "$(steam_of "$AGAIN")" -gt "$(steam_of "$STILL")" ] \
    || fail "the uncovered boiler made no steam: $AGAIN"

echo "== the calcification component costs efficiency, and an axe scrapes it off =="
HALF=$(( 3 * 60 * 60 * 20 + 3 * 60 * 30 * 20 ))
say "extended_industrialization calcify $HALF $BX 100 $BZ"
REPLY=$(wait_chat "Calcification set to $HALF ticks.")
echo "  calcify: $REPLY"
[ "$REPLY" = "Calcification set to $HALF ticks." ] || fail "the calcification control failed: $REPLY"
CALC=$(info "$BX" 100 "$BZ")
echo "  half calcified: $CALC"
[ "$(calcification_of "$CALC")" = 50 ] || fail "half calcification does not read 50%: $CALC"
[ "$(rate_mb_of "$CALC")" = 2 ] || fail "a half calcified boiler still makes 4 mB/t: $CALC"
# A stick is no axe: the same click changes nothing.
ctl command "item replace entity @s hotbar.0 with minecraft:stick" >/dev/null
ctl wait 3
ctl select minecraft:stick >/dev/null
ctl tp "$BX.5" 100 3.5 >/dev/null
ctl wait 6
ctl look-at-block "$BX" 100 "$BZ" up >/dev/null
ctl wait 2
ctl interact "$BX" 100 "$BZ" up >/dev/null 2>&1 || true
ctl wait 4
STICK=$(info "$BX" 100 "$BZ")
echo "  after a stick click: $STICK"
[ "$(calcification_of "$STICK")" = 50 ] || fail "a stick reset the calcification: $STICK"
# An axe is: the same click resets it to zero.
ctl command "item replace entity @s hotbar.0 with minecraft:iron_axe" >/dev/null
ctl wait 3
ctl select minecraft:iron_axe >/dev/null
ctl wait 4
ctl look-at-block "$BX" 100 "$BZ" up >/dev/null
ctl wait 2
AXED=$(ctl interact "$BX" 100 "$BZ" up 2>&1 || true)
echo "  axe: $AXED"
ctl wait 4
RESET=$(info "$BX" 100 "$BZ")
echo "  after the axe: $RESET"
[ "$(calcification_of "$RESET")" = 0 ] || fail "the axe did not reset the calcification: $RESET"
[ "$(rate_mb_of "$RESET")" = 4 ] || fail "the axe did not bring the rate back: $RESET"

echo "== the steel boiler makes its own rate and its own tank size =="
say "extended_industrialization fluid 4000 $SX 100 $BZ water"
wait_chat "Inserted 4000 mB of minecraft:water into tank 0." >/dev/null
ctl wait 40
STEEL_LINE=$(info "$SX" 100 "$BZ")
echo "  steel boiler: $STEEL_LINE"
[ "$(rate_mb_of "$STEEL_LINE")" = 8 ] || fail "the steel boiler's rate is not 8 mB/t: $STEEL_LINE"
[ "$(steam_of "$STEEL_LINE")" -gt 0 ] || fail "the steel boiler made no steam: $STEEL_LINE"
[ "$(steam_capacity_of "$STEEL_LINE")" = 16000 ] \
    || fail "the steel boiler's tank is not 16,000 mB: $STEEL_LINE"

echo "== distilled water: a boiler makes steam and never calcifies =="
# A second bronze boiler (the first holds plain water, and a tank takes one fluid at a time).
DX=6; DZ=1
ctl command "setblock $DX 100 $DZ extended_industrialization:bronze_solar_boiler" >/dev/null
ctl command "time set noon" >/dev/null
ctl command "weather clear 1000000" >/dev/null
ctl wait 8
say "extended_industrialization fluid 4000 $DX 100 $DZ distilled_water"
REPLY=$(wait_chat "Inserted 4000 mB of extended_industrialization:distilled_water into tank 0.")
echo "  fluid distilled_water: $REPLY"
[ "$REPLY" = "Inserted 4000 mB of extended_industrialization:distilled_water into tank 0." ] \
    || fail "the boiler's tank did not take distilled water: $REPLY"
DIST1=$(info "$DX" 100 "$DZ")
echo "  distilled boiler after the fill: $DIST1"
DW=$(distilled_water_of "$DIST1")
[ -n "$DW" ] && [ "$DW" -le 4000 ] && [ "$DW" -ge 3900 ] \
    || fail "the boiler's input does not hold about 4,000 mB of distilled water: $DIST1"
ctl wait 40
DIST2=$(info "$DX" 100 "$DZ")
echo "  distilled boiler after 40 ticks: $DIST2"
[ "$(calcification_of "$DIST2")" = 0 ] \
    || fail "the distilled boiler calcified in 40 ticks: $DIST2"
[ "$(rate_mb_of "$DIST2")" = 4 ] || fail "the distilled bronze boiler's rate is not 4 mB/t: $DIST2"
[ "$(steam_of "$DIST2")" -gt 0 ] || fail "the distilled boiler made no steam: $DIST2"
# The curve moves 1% per 2,160 ticks, so 40 ticks of plain-water advance is invisible in the
# printed percent. Put both boilers just below a rounding boundary (50.5%) and let them run:
# the plain one crosses to 51%, the distilled one stays at 50% because its ticks never count.
HALF=$(( 3 * 60 * 60 * 20 + 3 * 60 * 30 * 20 ))
say "extended_industrialization calcify $HALF $DX 100 $DZ"
wait_chat "Calcification set to $HALF ticks." >/dev/null
say "extended_industrialization calcify $HALF $BX 100 $BZ"
wait_chat "Calcification set to $HALF ticks." >/dev/null
EDGE=$(( HALF + 1060 ))
say "extended_industrialization calcify $EDGE $DX 100 $DZ"
wait_chat "Calcification set to $EDGE ticks." >/dev/null
say "extended_industrialization calcify $EDGE $BX 100 $BZ"
wait_chat "Calcification set to $EDGE ticks." >/dev/null
ctl wait 60
DIST3=$(info "$DX" 100 "$DZ")
PLAIN3=$(info "$BX" 100 "$BZ")
echo "  distilled boiler at the edge after 60 ticks: $DIST3"
echo "  plain boiler at the edge after 60 ticks:     $PLAIN3"
[ "$(calcification_of "$DIST3")" = 50 ] \
    || fail "the distilled boiler advanced past the edge (expected 50%): $DIST3"
[ "$(calcification_of "$PLAIN3")" = 51 ] \
    || fail "the plain boiler did not cross the edge to 51%: $PLAIN3"

echo "== a boiler keeps its steam and water across a relaunch =="
# Covered and drained of sunlight, so the steam cannot move between the two reads.
ctl command "setblock $BX 101 $BZ minecraft:stone" >/dev/null
say "extended_industrialization calcify $HALF $BX 100 $BZ"
wait_chat "Calcification set to $HALF ticks." >/dev/null
ctl wait 6
PRE=$(info "$BX" 100 "$BZ")
echo "  before: $PRE"
PS=$(steam_of "$PRE")
PW=$(water_of "$PRE")
PC=$(calcification_of "$PRE")
ctl command "save-all" >/dev/null 2>&1 || true
ctl wait 10
ctl quit >/dev/null 2>&1 || true
sleep 2
launch
ctl tp "$BX.5" 100 3.5 >/dev/null
ctl wait 20
POST=$(info "$BX" 100 "$BZ")
echo "  after: $POST"
[ "$(steam_of "$POST")" = "$PS" ] || fail "the steam changed across the relaunch ($PS -> $(steam_of "$POST"))"
[ "$(water_of "$POST")" = "$PW" ] || fail "the water changed across the relaunch ($PW -> $(water_of "$POST"))"
[ "$(calcification_of "$POST")" = "$PC" ] \
    || fail "the calcification changed across the relaunch ($PC% -> $(calcification_of "$POST")%)"
ctl command "setblock $BX 101 $BZ minecraft:air" >/dev/null
ctl wait 4

echo "== the three cells are items this world has, and an unknown one is refused =="
for tier in lv mv hv; do
    reply=$(ctl command "give @s extended_industrialization:${tier}_photovoltaic_cell" 2>&1 || true)
    echo "  give ${tier}_photovoltaic_cell: $reply"
    case "$reply" in
        *Unknown*|*unknown*|*invalid*) fail "the game does not know ${tier}_photovoltaic_cell: $reply" ;;
    esac
done
ctl wait 4
STOCK=$(ctl inventory | jq -c '.counts')
echo "  inventory counts: $STOCK"
for tier in lv mv hv; do
    count=$(jq -r --arg id "extended_industrialization:${tier}_photovoltaic_cell" '.[$id] // 0' <<<"$STOCK")
    [ "$count" -ge 1 ] \
        || fail "the given ${tier}_photovoltaic_cell is not in the inventory: $STOCK"
done
REFUSED=$(ctl command "item replace block $LV 100 0 container.0 with extended_industrialization:no_such_cell" 2>&1 || true)
echo "  unknown cell: $REFUSED"
case "$REFUSED" in
    *Unknown*|*unknown*|*invalid*) ;;
    *) fail "an unknown cell id was accepted: $REFUSED" ;;
esac

# Composter (slice 8): three tiers on the canning machine's CrafterComponent tick. The jar
# carries one manager recipe (1 bone meal + 1 mulch + 150 mB manure -> 200 mB composted
# manure, 4 EU x 100, no item output) and a generated family (a compostable item at upstream's
# amount -> 2 bone meal, 2 EU x 100, no fluids); the electric tier proves the manager row and
# the generated row, the bronze tier proves the generated row paid in steam (and that without
# steam it runs nothing), the steel tier proves the manager row paid in steam.
echo "== the composter: the jar's manager recipe on the electric tier =="
ELC=0; BZC=1; STC=2; CPZ=4
for pair in "$ELC:electric" "$BZC:bronze" "$STC:steel"; do
    x=${pair%%:*}; tier=${pair##*:}
    ctl command "setblock $x 100 $CPZ extended_industrialization:${tier}_composter" >/dev/null
    ctl wait 4
    got=$(ctl block "$x" 100 "$CPZ" | jq -r '.name // .block // empty')
    echo "  block($x,100,$CPZ) = $got"
    [ "$got" = "extended_industrialization:${tier}_composter" ] \
        || fail "expected extended_industrialization:${tier}_composter at $x,100,$CPZ, got '$got'"
done
line=$(info "$BZC" 100 "$CPZ")
echo "  fresh bronze composter: $line"
[ "$(steam_capacity_of "$line")" = 2000 ] \
    || fail "the bronze composter's steam slot is not 2,000 mB: $line"
say "extended_industrialization fluid 150 $ELC 100 $CPZ manure"
REPLY=$(wait_chat "Inserted 150 mB of extended_industrialization:manure into tank 0.")
echo "  fluid manure: $REPLY"
[ "$REPLY" = "Inserted 150 mB of extended_industrialization:manure into tank 0." ] \
    || fail "the declared manure fluid did not fill the electric composter: $REPLY"
put_slot "$ELC" 100 "$CPZ" 0 minecraft:bone_meal
put_slot "$ELC" 100 "$CPZ" 1 extended_industrialization:mulch
say "extended_industrialization energy 4000 $ELC 100 $CPZ"
REPLY=$(wait_chat "Energy set to 4000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 4000 FE." ] \
    || fail "the electric composter's buffer did not take 4,000 FE: $REPLY"
ctl wait 6
line=$(info "$ELC" 100 "$CPZ")
echo "  composter started: $line"
case "$line" in
    *"active extended_industrialization:composter/fertilizer/composted_manure"*) ;;
    *) fail "the composted manure recipe did not start: $line" ;;
esac
case "$line" in
    *"in: empty"*) ;;
    *) fail "the run did not take 150 mB of manure at the start: $line" ;;
esac
ctl wait 80
line=$(info "$ELC" 100 "$CPZ")
echo "  after the composting run: $line"
COMPOSTED=$(composted_out_of "$line")
echo "  composted manure out: $COMPOSTED mB"
if [ "$SELFTEST" = composter ]; then
    [ "$COMPOSTED" = 0 ] \
        || fail "SELFTEST: the composter gave $COMPOSTED mB of composted manure, so the assertion is alive"
fi
[ "$COMPOSTED" = 200 ] \
    || fail "expected 200 mB of composted manure in the output tank, got '$COMPOSTED' ($line)"
case "$line" in
    *"in: empty"*) ;;
    *) fail "the manure was not consumed: $line" ;;
esac
[ "$(slot_of "$line" 0)" = empty ] || fail "the bone meal was not consumed: $line"
[ "$(slot_of "$line" 1)" = empty ] || fail "the mulch was not consumed: $line"
[ "$(energy_of "$line")" = 0 ] || fail "the run did not spend exactly 400 EU: $line"
echo "  one bone meal + one mulch + 150 mB of manure -> 200 mB of composted manure, all consumed"
say "extended_industrialization fluiddrain 1000 $ELC 100 $CPZ down"
REPLY=$(wait_chat "Extracted 200 mB of extended_industrialization:composted_manure from tank 1.")
echo "  fluiddrain: $REPLY"
[ "$REPLY" = "Extracted 200 mB of extended_industrialization:composted_manure from tank 1." ] \
    || fail "the composted manure did not leave through the fluid capability: $REPLY"

echo "== the composter: a generated recipe (pumpkin pie x4 -> bone meal x2) on the electric tier =="
put_slot "$ELC" 100 "$CPZ" 0 minecraft:pumpkin_pie 4
say "extended_industrialization energy 32000 $ELC 100 $CPZ"
REPLY=$(wait_chat "Energy set to 32000 FE.")
echo "  energy: $REPLY"
ctl wait 60
line=$(info "$ELC" 100 "$CPZ")
echo "  after the generated run: $line"
[ "$(slot_of "$line" 0)" = empty ] || fail "the 4 pumpkin pies were not consumed: $line"
[ "$(slot_of "$line" 2)" = "minecraft:bone_meal x2" ] \
    || fail "expected bone_meal x2 in output slot 2, got '$(slot_of "$line" 2)' ($line)"
echo "  4 pumpkin pies -> 2 bone meal in slot 2"

echo "== the composter: the bronze tier pays steam and runs nothing without it =="
put_slot "$BZC" 100 "$CPZ" 0 minecraft:pumpkin_pie 4
ctl wait 40
line=$(info "$BZC" 100 "$CPZ")
echo "  steam-less bronze composter after 40 ticks: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "a steam-less bronze composter started a run: $line" ;;
esac
[ "$(slot_of "$line" 0)" = "minecraft:pumpkin_pie x4" ] \
    || fail "a steam-less bronze composter took the pumpkin pies: $line"
[ "$(steam_of "$line")" = 0 ] || fail "a steam-less bronze composter invented steam: $line"
say "extended_industrialization fluid 200 $BZC 100 $CPZ steam"
REPLY=$(wait_chat "Inserted 200 mB of extended_industrialization:steam into tank 0.")
echo "  fluid steam: $REPLY"
[ "$REPLY" = "Inserted 200 mB of extended_industrialization:steam into tank 0." ] \
    || fail "steam did not fill the bronze composter's slot: $REPLY"
ctl wait 180
line=$(info "$BZC" 100 "$CPZ")
echo "  after the bronze steam run: $line"
[ "$(slot_of "$line" 0)" = empty ] || fail "the bronze run did not consume the 4 pumpkin pies: $line"
[ "$(slot_of "$line" 2)" = "minecraft:bone_meal x2" ] \
    || fail "expected bone_meal x2 in the bronze output slot 2, got '$(slot_of "$line" 2)' ($line)"
[ "$(steam_of "$line")" = 0 ] || fail "the bronze run did not spend exactly 200 mB of steam: $line"
echo "  200 mB of steam paid for the generated run, parsed 200 -> 0"

echo "== the composter: the manager recipe on the steel tier, paid in steam =="
say "extended_industrialization fluid 400 $STC 100 $CPZ steam"
REPLY=$(wait_chat "Inserted 400 mB of extended_industrialization:steam into tank 0.")
echo "  fluid steam: $REPLY"
[ "$REPLY" = "Inserted 400 mB of extended_industrialization:steam into tank 0." ] \
    || fail "steam did not fill the steel composter's slot: $REPLY"
say "extended_industrialization fluid 150 $STC 100 $CPZ manure"
REPLY=$(wait_chat "Inserted 150 mB of extended_industrialization:manure into tank 1.")
echo "  fluid manure: $REPLY"
[ "$REPLY" = "Inserted 150 mB of extended_industrialization:manure into tank 1." ] \
    || fail "manure did not fill the steel composter's recipe tank: $REPLY"
put_slot "$STC" 100 "$CPZ" 0 minecraft:bone_meal
put_slot "$STC" 100 "$CPZ" 1 extended_industrialization:mulch
ctl wait 6
line=$(info "$STC" 100 "$CPZ")
echo "  steel composter started: $line"
case "$line" in
    *"active extended_industrialization:composter/fertilizer/composted_manure"*) ;;
    *) fail "the composted manure recipe did not start on steel: $line" ;;
esac
ctl wait 180
line=$(info "$STC" 100 "$CPZ")
echo "  after the steel composting run: $line"
[ "$(steam_of "$line")" = 0 ] || fail "the steel run did not spend exactly 400 mB of steam: $line"
case "$line" in
    *"in: empty"*) ;;
    *) fail "the steel run did not consume the manure: $line" ;;
esac
[ "$(composted_out_of "$line")" = 200 ] \
    || fail "expected 200 mB of composted manure from the steel tier, got '$(composted_out_of "$line")' ($line)"
[ "$(slot_of "$line" 0)" = empty ] || fail "the steel run did not consume the bone meal: $line"
[ "$(slot_of "$line" 1)" = empty ] || fail "the steel run did not consume the mulch: $line"
echo "  400 mB of steam + 150 mB of manure -> 200 mB of composted manure on steel"
say "extended_industrialization fluiddrain 1000 $STC 100 $CPZ down"
REPLY=$(wait_chat "Extracted 200 mB of extended_industrialization:composted_manure from tank 2.")
echo "  fluiddrain: $REPLY"
[ "$REPLY" = "Extracted 200 mB of extended_industrialization:composted_manure from tank 2." ] \
    || fail "the steel tier's composted manure did not leave tank 2: $REPLY"

# Brewery (slice 9): two tiers on the composter-proven CrafterComponent tick, over upstream's
# generated vanilla brewing graph. The proved row is the vanilla one at 26.3
# (data/minecraft/recipe/brewing/potion_water_nether_wart.json): 4 potion(water) + 1 nether
# wart + 1 mB of blazing essence -> 4 potion(awkward) in slot 3, 4 EU x 100, no fluid out.
echo "== the brewery: one generated recipe on the electric tier =="
ELB=0; STB=1; BRZ=5
for pair in "$ELB:electric" "$STB:steel"; do
    x=${pair%%:*}; tier=${pair##*:}
    ctl command "setblock $x 100 $BRZ extended_industrialization:${tier}_brewery" >/dev/null
    ctl wait 4
    got=$(ctl block "$x" 100 "$BRZ" | jq -r '.name // .block // empty')
    echo "  block($x,100,$BRZ) = $got"
    [ "$got" = "extended_industrialization:${tier}_brewery" ] \
        || fail "expected extended_industrialization:${tier}_brewery at $x,100,$BRZ, got '$got'"
done
line=$(info "$STB" 100 "$BRZ")
echo "  fresh steel brewery: $line"
[ "$(steam_capacity_of "$line")" = 4000 ] \
    || fail "the steel brewery's steam slot is not 4,000 mB: $line"
say "extended_industrialization fluid 10 $ELB 100 $BRZ blazing_essence"
REPLY=$(wait_chat "Inserted 10 mB of extended_industrialization:blazing_essence into tank 0.")
echo "  fluid blazing_essence: $REPLY"
[ "$REPLY" = "Inserted 10 mB of extended_industrialization:blazing_essence into tank 0." ] \
    || fail "the declared blazing essence did not fill the electric brewery: $REPLY"
put_water_potions "$ELB" 100 "$BRZ"
put_slot "$ELB" 100 "$BRZ" 1 minecraft:nether_wart
line=$(info "$ELB" 100 "$BRZ")
echo "  before the run: $line"
[ "$(slot_of "$line" 0)" = "minecraft:potion(minecraft:water) x4" ] \
    || fail "expected 4 water bottles in brewery slot 0, got '$(slot_of "$line" 0)' ($line)"
say "extended_industrialization energy 4000 $ELB 100 $BRZ"
REPLY=$(wait_chat "Energy set to 4000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 4000 FE." ] \
    || fail "the electric brewery's buffer did not take 4,000 FE: $REPLY"
ctl wait 6
line=$(info "$ELB" 100 "$BRZ")
echo "  brewery started: $line"
case "$line" in
    *"active generated:brewing|minecraft:brewing/potion_water_nether_wart"*) ;;
    *) fail "the water + nether wart brewing recipe did not start: $line" ;;
esac
[ "$(essence_in_of "$line")" = 9 ] \
    || fail "the run did not take exactly 1 mB of blazing essence at the start: $line"
ctl wait 160
line=$(info "$ELB" 100 "$BRZ")
echo "  after the brewing run: $line"
BREWED=$(slot_of "$line" 3)
echo "  slot 3 after the run: $BREWED"
if [ "$SELFTEST" = brewery ]; then
    [ "$BREWED" = empty ] \
        || fail "SELFTEST: the brewery brewed $BREWED in slot 3, so the assertion is alive"
fi
[ "$BREWED" = "minecraft:potion(minecraft:awkward) x4" ] \
    || fail "expected 4 awkward potions in slot 3, got '$BREWED' ($line)"
[ "$(slot_of "$line" 0)" = empty ] || fail "the 4 water bottles were not consumed: $line"
[ "$(slot_of "$line" 1)" = empty ] || fail "the nether wart was not consumed: $line"
[ "$(essence_in_of "$line")" = 9 ] \
    || fail "the run did not spend exactly 1 mB of blazing essence: $line"
[ "$(energy_of "$line")" = 0 ] || fail "the run did not spend exactly 400 EU: $line"
echo "  4 water bottles + 1 nether wart + 1 mB of blazing essence -> 4 awkward potions in slot 3, all consumed"

echo "== the brewery: the steel tier pays steam and runs nothing without it =="
say "extended_industrialization fluid 10 $STB 100 $BRZ blazing_essence"
REPLY=$(wait_chat "Inserted 10 mB of extended_industrialization:blazing_essence into tank 1.")
echo "  fluid blazing_essence: $REPLY"
[ "$REPLY" = "Inserted 10 mB of extended_industrialization:blazing_essence into tank 1." ] \
    || fail "the declared blazing essence did not fill the steel brewery's recipe tank: $REPLY"
put_water_potions "$STB" 100 "$BRZ"
put_slot "$STB" 100 "$BRZ" 1 minecraft:nether_wart
ctl wait 40
line=$(info "$STB" 100 "$BRZ")
echo "  steam-less steel brewery after 40 ticks: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "a steam-less steel brewery started a run: $line" ;;
esac
[ "$(slot_of "$line" 0)" = "minecraft:potion(minecraft:water) x4" ] \
    || fail "a steam-less steel brewery took the water bottles: $line"
[ "$(essence_in_of "$line")" = 10 ] \
    || fail "a steam-less steel brewery took blazing essence: $line"
[ "$(steam_of "$line")" = 0 ] || fail "a steam-less steel brewery invented steam: $line"
say "extended_industrialization fluid 400 $STB 100 $BRZ steam"
REPLY=$(wait_chat "Inserted 400 mB of extended_industrialization:steam into tank 0.")
echo "  fluid steam: $REPLY"
[ "$REPLY" = "Inserted 400 mB of extended_industrialization:steam into tank 0." ] \
    || fail "steam did not fill the steel brewery's slot: $REPLY"
ctl wait 260
line=$(info "$STB" 100 "$BRZ")
echo "  after the steel brewing run: $line"
[ "$(slot_of "$line" 3)" = "minecraft:potion(minecraft:awkward) x4" ] \
    || fail "expected 4 awkward potions in the steel brewery's slot 3, got '$(slot_of "$line" 3)' ($line)"
[ "$(slot_of "$line" 0)" = empty ] \
    || fail "the steel run did not consume the water bottles: $line"
[ "$(slot_of "$line" 1)" = empty ] \
    || fail "the steel run did not consume the nether wart: $line"
[ "$(essence_in_of "$line")" = 9 ] \
    || fail "the steel run did not spend exactly 1 mB of blazing essence: $line"
[ "$(steam_of "$line")" = 0 ] \
    || fail "the steel run did not spend exactly 400 mB of steam: $line"
echo "  400 mB of steam + 1 mB of essence brewed 4 awkward potions on steel, parsed steam 400 -> 0"

echo "== the waste collectors: an animal over the collector is harvested for manure =="
# WasteCollectorBehavior counts Animal entities in the column over the machine (y+1..y+4,
# capped at one); 300 paid ticks at the tier's euCost harvest multiplier * 500 mB of manure.
# A NoAI cow standing on the collector is that animal.
ELW=0; STW=1; BRW=2; WZ=6
ctl command "setblock $ELW 100 $WZ extended_industrialization:electric_waste_collector" >/dev/null
ctl wait 6
got=$(ctl block "$ELW" 100 "$WZ" | jq -r '.name // .block // empty')
echo "  block($ELW,100,$WZ) = $got"
[ "$got" = "extended_industrialization:electric_waste_collector" ] \
    || fail "expected extended_industrialization:electric_waste_collector at $ELW,100,$WZ, got '$got'"
line=$(info "$ELW" 100 "$WZ")
echo "  fresh electric waste collector: $line"
[ "$(waste_manure_of "$line")" = 0 ] || fail "a fresh electric waste collector holds manure: $line"
[ "$(extractor_fe_of "$line")" = 0 ] || fail "a fresh electric waste collector holds FE: $line"
[ "$(animals_of "$line")" = 0 ] || fail "air over a fresh collector counted as an animal: $line"
# The source-less control: exactly one cycle's FE (4 EU x 300) and no animal over it.
say "extended_industrialization energy 12000 $ELW 100 $WZ"
REPLY=$(wait_chat "Energy set to 12000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 12000 FE." ] \
    || fail "the electric waste collector's buffer did not take 12,000 FE: $REPLY"
say "extended_industrialization fluid 100 $ELW 100 $WZ manure"
REPLY=$(wait_chat "has no fluid input")
echo "  fluid manure on the electric waste collector: $REPLY"
[ -n "$REPLY" ] || fail "the electric waste collector accepted a fluid fill"
ctl wait 40
line=$(info "$ELW" 100 "$WZ")
echo "  source-less electric waste collector after 40 powered ticks: $line"
[ "$(extractor_fe_of "$line")" = 12000 ] || fail "the source-less collector spent FE: $line"
[ "$(waste_manure_of "$line")" = 0 ] || fail "the source-less collector harvested manure: $line"
[ "$(waste_pumping_of "$line")" = 0 ] || fail "the source-less collector banked pumping ticks: $line"
echo "  the source-less control harvested nothing and spent nothing"
REPLY=$(ctl command "summon minecraft:cow $ELW.5 101 $WZ.5 {NoAI:1b}" 2>&1 || true)
echo "  summon cow over the electric collector: $REPLY"
ctl wait 6
line=$(info "$ELW" 100 "$WZ")
echo "  electric waste collector with a cow over it: $line"
[ "$(animals_of "$line")" = 1 ] || fail "the cow over the collector was not counted as one animal: $line"
WASTE_HARVESTED=0
for _ in $(seq 1 60); do
    line=$(info "$ELW" 100 "$WZ")
    if [ "$(waste_manure_of "$line")" = 2000 ]; then
        WASTE_HARVESTED=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the electric pumping run: $line"
if [ "$SELFTEST" = waste ]; then
    # The flipped assertion: it says the collector harvested nothing, which the run disproves.
    [ "$WASTE_HARVESTED" = 0 ] \
        || fail "SELFTEST: the electric waste collector harvested 2000 mB of manure for exactly 12000 FE spent, so the assertion is alive"
fi
[ "$WASTE_HARVESTED" = 1 ] || fail "the electric waste collector harvested no manure in 300 pumping ticks: $line"
[ "$(extractor_fe_of "$line")" = 0 ] \
    || fail "the electric harvest did not spend exactly 12000 FE (4 EU x 300): $line"
[ "$(waste_pumping_of "$line")" = 0 ] || fail "the electric pump did not restart: $line"
echo "  one animal over the electric collector gave 2000 mB of manure for exactly 12000 FE spent (parsed FE 12000 -> 0)"
say "extended_industrialization fluiddrain 2000 $ELW 100 $WZ up"
REPLY=$(wait_chat "Extracted 2000 mB of extended_industrialization:manure from tank 0.")
echo "  fluiddrain: $REPLY"
[ "$REPLY" = "Extracted 2000 mB of extended_industrialization:manure from tank 0." ] \
    || fail "the harvested manure did not leave through the fluid capability: $REPLY"
line=$(info "$ELW" 100 "$WZ")
echo "  electric waste collector after the drain: $line"
[ "$(waste_manure_of "$line")" = 0 ] || fail "the electric collector's tank still holds manure: $line"
echo "  the harvested manure left tank 0 through the fluid capability"

echo "== the waste collectors: the steel tier pays steam and runs nothing without it =="
ctl command "setblock $STW 100 $WZ extended_industrialization:steel_waste_collector" >/dev/null
ctl wait 6
got=$(ctl block "$STW" 100 "$WZ" | jq -r '.name // .block // empty')
echo "  block($STW,100,$WZ) = $got"
[ "$got" = "extended_industrialization:steel_waste_collector" ] \
    || fail "expected extended_industrialization:steel_waste_collector at $STW,100,$WZ, got '$got'"
# The auto-extract pushes the manure out of the saved output face (north by default); the
# steel brewery stands at 1,100,5 and would take it, so point this collector south (air).
say "extended_industrialization wastecollectorout $STW 100 $WZ south"
REPLY=$(wait_chat "Waste collector output face set to south.")
echo "  steel collector output: $REPLY"
[ "$REPLY" = "Waste collector output face set to south." ] \
    || fail "the steel waste collector's output face was not set: $REPLY"
line=$(info "$STW" 100 "$WZ")
echo "  fresh steel waste collector: $line"
[ "$(steam_capacity_of "$line")" = 16000 ] \
    || fail "the steel waste collector's steam tank is not 16,000 mB: $line"
REPLY=$(ctl command "summon minecraft:cow $STW.5 101 $WZ.5 {NoAI:1b}" 2>&1 || true)
echo "  summon cow over the steel collector: $REPLY"
ctl wait 40
line=$(info "$STW" 100 "$WZ")
echo "  steam-less steel waste collector after 40 ticks with a cow over it: $line"
[ "$(animals_of "$line")" = 1 ] || fail "the cow over the steel collector was not counted: $line"
[ "$(steam_of "$line")" = 0 ] || fail "the steam-less steel collector invented steam: $line"
[ "$(waste_manure_of "$line")" = 0 ] || fail "the steam-less steel collector harvested manure: $line"
[ "$(waste_pumping_of "$line")" = 0 ] || fail "the steam-less steel collector banked pumping ticks: $line"
echo "  the steam-less control harvested nothing and spent nothing"
# Take the cow away, fill exactly one cycle's steam (2 mB x 300), then put the animal back:
# the tank reads the exact cycle cost and stops dead on the harvest tick. The kill is not
# instant at this pin (a dying cow still counted as an animal for the first ticks after a
# fixed wait 6, banking 8 pumping ticks once the steam landed), so poll the readout until
# no animal stands over the collector before filling.
ctl command "kill @e[type=minecraft:cow]" >/dev/null
for _ in $(seq 1 60); do
    line=$(info "$STW" 100 "$WZ")
    [ "$(animals_of "$line")" = 0 ] && break
    ctl wait 10 >/dev/null
done
echo "  steel waste collector with the control cow removed: $line"
[ "$(animals_of "$line")" = 0 ] \
    || fail "the control cow over the steel collector was never removed: $line"
say "extended_industrialization fluid 600 $STW 100 $WZ steam"
REPLY=$(wait_chat "Inserted 600 mB of extended_industrialization:steam into tank 0.")
echo "  fluid steam: $REPLY"
[ "$REPLY" = "Inserted 600 mB of extended_industrialization:steam into tank 0." ] \
    || fail "the declared steam fluid did not fill the steel waste collector: $REPLY"
line=$(info "$STW" 100 "$WZ")
echo "  steel waste collector after the steam fill: $line"
STEAM_BEFORE=$(steam_of "$line")
[ "$STEAM_BEFORE" = 600 ] || fail "the steel collector's steam tank does not hold 600 mB: $line"
[ "$(animals_of "$line")" = 0 ] || fail "a cow still stands over the steel collector: $line"
REPLY=$(ctl command "summon minecraft:cow $STW.5 101 $WZ.5 {NoAI:1b}" 2>&1 || true)
echo "  summon cow over the steel collector: $REPLY"
ctl wait 6
STEEL_HARVESTED=0
for _ in $(seq 1 60); do
    line=$(info "$STW" 100 "$WZ")
    if [ "$(waste_manure_of "$line")" = 1000 ]; then
        STEEL_HARVESTED=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the steel pumping run: $line"
[ "$STEEL_HARVESTED" = 1 ] || fail "the steel waste collector harvested no manure in 300 pumping ticks: $line"
STEAM_AFTER=$(steam_of "$line")
echo "  steam tank: $STEAM_BEFORE -> $STEAM_AFTER mB"
[ "$STEAM_AFTER" = 0 ] \
    || fail "the steel harvest did not spend exactly 600 mB of steam (2 mB/t x 300): $line"
[ $(( STEAM_BEFORE - STEAM_AFTER )) = 600 ] \
    || fail "the parsed steam delta is not 600 mB ($STEAM_BEFORE -> $STEAM_AFTER): $line"
[ "$(waste_pumping_of "$line")" = 0 ] || fail "the steel pump did not restart: $line"
echo "  one animal over the steel collector gave 1000 mB of manure for exactly 600 mB of steam spent (parsed steam 600 -> 0)"
say "extended_industrialization fluiddrain 1000 $STW 100 $WZ up"
REPLY=$(wait_chat "Extracted 1000 mB of extended_industrialization:manure from tank 1.")
echo "  fluiddrain: $REPLY"
[ "$REPLY" = "Extracted 1000 mB of extended_industrialization:manure from tank 1." ] \
    || fail "the steel-harvested manure did not leave through the fluid capability: $REPLY"

echo "== the waste collectors: the bronze tier pays 1 mB a tick for 500 mB =="
ctl command "setblock $BRW 100 $WZ extended_industrialization:bronze_waste_collector" >/dev/null
ctl wait 6
got=$(ctl block "$BRW" 100 "$WZ" | jq -r '.name // .block // empty')
echo "  block($BRW,100,$WZ) = $got"
[ "$got" = "extended_industrialization:bronze_waste_collector" ] \
    || fail "expected extended_industrialization:bronze_waste_collector at $BRW,100,$WZ, got '$got'"
line=$(info "$BRW" 100 "$WZ")
echo "  fresh bronze waste collector: $line"
[ "$(steam_capacity_of "$line")" = 8000 ] \
    || fail "the bronze waste collector's steam tank is not 8,000 mB: $line"
say "extended_industrialization fluid 300 $BRW 100 $WZ steam"
REPLY=$(wait_chat "Inserted 300 mB of extended_industrialization:steam into tank 0.")
echo "  fluid steam: $REPLY"
[ "$REPLY" = "Inserted 300 mB of extended_industrialization:steam into tank 0." ] \
    || fail "the declared steam fluid did not fill the bronze waste collector: $REPLY"
line=$(info "$BRW" 100 "$WZ")
echo "  bronze waste collector after the steam fill: $line"
[ "$(steam_of "$line")" = 300 ] || fail "the bronze collector's steam tank does not hold 300 mB: $line"
[ "$(animals_of "$line")" = 0 ] || fail "an animal already stands over the bronze collector: $line"
REPLY=$(ctl command "summon minecraft:cow $BRW.5 101 $WZ.5 {NoAI:1b}" 2>&1 || true)
echo "  summon cow over the bronze collector: $REPLY"
ctl wait 6
BRONZE_HARVESTED=0
for _ in $(seq 1 60); do
    line=$(info "$BRW" 100 "$WZ")
    if [ "$(waste_manure_of "$line")" = 500 ]; then
        BRONZE_HARVESTED=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the bronze pumping run: $line"
[ "$BRONZE_HARVESTED" = 1 ] || fail "the bronze waste collector harvested no manure in 300 pumping ticks: $line"
[ "$(steam_of "$line")" = 0 ] \
    || fail "the bronze harvest did not spend exactly 300 mB of steam (1 mB/t x 300): $line"
echo "  one animal over the bronze collector gave 500 mB of manure for exactly 300 mB of steam spent (parsed steam 300 -> 0)"
say "extended_industrialization fluiddrain 500 $BRW 100 $WZ up"
REPLY=$(wait_chat "Extracted 500 mB of extended_industrialization:manure from tank 1.")
echo "  fluiddrain: $REPLY"
[ "$REPLY" = "Extracted 500 mB of extended_industrialization:manure from tank 1." ] \
    || fail "the bronze-harvested manure did not leave through the fluid capability: $REPLY"
ctl command "kill @e[type=minecraft:cow]" >/dev/null
ctl wait 4

echo "== the electric waste collector's redstone control: a low-signal module blocks the pump =="
# Deviation 26's redstone half: upstream's electric twin wraps its consumer in a
# RedstoneControlComponent (doAllowNormalOperation), so a low-signal module with a
# neighbour signal banks no pumping ticks, spends no FE and harvests nothing; the block
# leaving resumes the pump. The no-module twin beside the same block is the differential:
# the same redstone block does not stop a machine with no module fitted.
ERW_Z=8
ETW_Z=6
ERS_Z=7
ctl command "setblock 0 100 $ERW_Z extended_industrialization:electric_waste_collector" >/dev/null
ctl command "setblock 0 100 $ETW_Z extended_industrialization:electric_waste_collector" >/dev/null
ctl wait 6
say "extended_industrialization wastecollectorrs 0 100 $ERW_Z low"
REPLY=$(wait_chat "Waste collector redstone mode set to low.")
echo "  wastecollectorrs: $REPLY"
[ "$REPLY" = "Waste collector redstone mode set to low." ] \
    || fail "the waste collector's redstone module was not fitted: $REPLY"
ctl command "setblock 0 100 $ERS_Z minecraft:redstone_block" >/dev/null
ctl wait 2
REPLY=$(ctl command "summon minecraft:cow 0.5 101 $ERW_Z.5 {NoAI:1b}" 2>&1 || true)
echo "  summon cow over the gated collector: $REPLY"
REPLY=$(ctl command "summon minecraft:cow 0.5 101 $ETW_Z.5 {NoAI:1b}" 2>&1 || true)
echo "  summon cow over the twin: $REPLY"
ctl wait 6
say "extended_industrialization energy 12000 0 100 $ERW_Z"
REPLY=$(wait_chat "Energy set to 12000 FE.")
echo "  gated collector energy: $REPLY"
say "extended_industrialization energy 12000 0 100 $ETW_Z"
REPLY=$(wait_chat "Energy set to 12000 FE.")
echo "  twin energy: $REPLY"
ctl wait 320
line=$(info 0 100 $ERW_Z)
echo "  gated electric waste collector beside a redstone block: $line"
[ "$(extractor_fe_of "$line")" = 12000 ] \
    || fail "the redstone-blocked waste collector did not hold its 12,000 FE: $line"
[ "$(waste_redstone_of "$line")" = low ] \
    || fail "the fitted module did not read back as low: $line"
[ "$(waste_signal_of "$line")" = high ] \
    || fail "the collector beside a redstone block did not read a high signal: $line"
[ "$(waste_allowed_of "$line")" = no ] \
    || fail "the low-signal module did not read blocked at the redstone block: $line"
[ "$(animals_of "$line")" = 1 ] \
    || fail "the cow over the gated collector was not counted: $line"
BLOCKED_PUMPING=$(waste_pumping_of "$line")
echo "  after 320 gated ticks: pumping $BLOCKED_PUMPING/300, manure $(waste_manure_of "$line")/32000 mB"
[ "$BLOCKED_PUMPING" = 0 ] \
    || fail "the redstone-blocked waste collector banked pumping ticks: $line"
[ "$(waste_manure_of "$line")" = 0 ] \
    || fail "the redstone-blocked waste collector harvested manure: $line"
echo "  the blocked collector banked no ticks, spent no FE and harvested nothing"
if [ "$SELFTEST" = wastecollectorrs ]; then
    # The inverted assertion: it says the blocked machine pumped, which the run disproves.
    [ "$BLOCKED_PUMPING" = 1 ] \
        || fail "SELFTEST: the blocked waste collector banked 0 pumping ticks, so the assertion is alive (selftest: must fail)"
fi
TWIN=$(info 0 100 $ETW_Z)
echo "  no-module twin beside the same redstone block: $TWIN"
[ "$(waste_redstone_of "$TWIN")" = none ] \
    || fail "the no-module twin reads a module: $TWIN"
[ "$(waste_allowed_of "$TWIN")" = yes ] \
    || fail "the no-module twin did not allow its pump beside the redstone block: $TWIN"
[ "$(waste_manure_of "$TWIN")" = 2000 ] \
    || fail "the no-module twin harvested no manure beside the redstone block: $TWIN"
[ "$(extractor_fe_of "$TWIN")" = 0 ] \
    || fail "the no-module twin did not spend exactly 12,000 FE: $TWIN"
echo "  the no-module twin harvested 2000 mB for exactly 12000 FE beside the same block"
ctl command "setblock 0 100 $ERS_Z minecraft:air" >/dev/null
RESUMED=0
for _ in $(seq 1 60); do
    line=$(info 0 100 $ERW_Z)
    if [ "$(waste_manure_of "$line")" = 2000 ]; then
        RESUMED=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the redstone block left: $line"
[ "$RESUMED" = 1 ] || fail "the electric waste collector did not resume after the redstone block left: $line"
[ "$(extractor_fe_of "$line")" = 0 ] \
    || fail "the resumed harvest did not spend exactly 12,000 FE: $line"
[ "$(waste_allowed_of "$line")" = yes ] \
    || fail "the low-signal module did not allow with no signal: $line"
echo "  300 paid ticks gave 2000 mB of manure for exactly 12000 FE (parsed FE 12000 -> 0)"
# The unpowered control stays inert as now: this collector has 0 FE left and the cow
# still stands over it, so 40 more ticks bank nothing.
ctl wait 40
line=$(info 0 100 $ERW_Z)
echo "  the unpowered control after 40 ticks: $line"
[ "$(waste_pumping_of "$line")" = 0 ] \
    || fail "the unpowered waste collector banked pumping ticks: $line"
[ "$(waste_manure_of "$line")" = 2000 ] \
    || fail "the unpowered waste collector harvested manure: $line"
ctl command "kill @e[type=minecraft:cow]" >/dev/null
# The collectors stay standing: the loot-table phase below breaks them and asserts their
# own-item drops. Only the redstone block was removed (above), and the cows are gone.
ctl wait 4

echo "== the waste collectors' fluid auto-extract: the manure leaves into the output neighbour =="
# Deviation 26's fluid half (deviation 17's shape for the harvesting framework):
# MIInventory.autoExtractFluids pushes the manure tank into the neighbour on the output face
# every tick, so the manure leaves with no drain command. The output face is a saved word
# (wsOut, north by default) and wastecollectorout is its harness surface.
WAX=10; WAZ=14; WACAN_Z=13
ctl command "setblock $WAX 100 $WACAN_Z extended_industrialization:electric_canning_machine" >/dev/null
ctl command "setblock $WAX 100 $WAZ extended_industrialization:electric_waste_collector" >/dev/null
ctl wait 6
got=$(ctl block "$WAX" 100 "$WAZ" | jq -r '.name // .block // empty')
echo "  block($WAX,100,$WAZ) = $got"
[ "$got" = "extended_industrialization:electric_waste_collector" ] \
    || fail "expected the electric waste collector at $WAX,100,$WAZ, got '$got'"
say "extended_industrialization wastecollectorout $WAX 100 $WAZ north"
REPLY=$(wait_chat "Waste collector output face set to north.")
echo "  wastecollectorout: $REPLY"
[ "$REPLY" = "Waste collector output face set to north." ] \
    || fail "the waste collector's output face was not set: $REPLY"
line=$(info "$WAX" 100 "$WAZ")
echo "  waste collector with its output neighbour: $line"
[ "$(harvester_output_of "$line")" = north ] \
    || fail "the waste collector does not read its output face: $line"
REPLY=$(ctl command "summon minecraft:cow $WAX.5 101 $WAZ.5 {NoAI:1b}" 2>&1 || true)
echo "  summon cow over the auto-extracting collector: $REPLY"
ctl wait 6
say "extended_industrialization energy 12000 $WAX 100 $WAZ"
REPLY=$(wait_chat "Energy set to 12000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 12000 FE." ] \
    || fail "the auto-extracting collector's buffer did not take 12,000 FE: $REPLY"
WA_EXTRACTED=0
for _ in $(seq 1 60); do
    line=$(info "$WAX" 100 "$WAZ")
    canline=$(info "$WAX" 100 "$WACAN_Z")
    if [ "$(manure_in_of "$canline")" = 2000 ] && [ "$(waste_manure_of "$line")" = 0 ]; then
        WA_EXTRACTED=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  waste collector after the harvest: $line"
echo "  output neighbour: $canline"
if [ "$SELFTEST" = wasteauto ]; then
    # The inverted assertion: it says the manure never left the collector, which the run disproves.
    [ "$WA_EXTRACTED" = 0 ] \
        || fail "SELFTEST: the waste collector auto-extracted its manure into its neighbour, so the assertion is alive (selftest: must fail)"
fi
[ "$WA_EXTRACTED" = 1 ] \
    || fail "the waste collector's manure did not leave into its output neighbour: $line / $canline"
echo "  the harvested 2000 mB left the collector's tank into the neighbour with no drain command"
# The differential: the same harvest with no neighbour keeps its 2000 mB.
WDX=14; WDZ=14
ctl command "setblock $WDX 100 $WDZ extended_industrialization:electric_waste_collector" >/dev/null
ctl wait 6
REPLY=$(ctl command "summon minecraft:cow $WDX.5 101 $WDZ.5 {NoAI:1b}" 2>&1 || true)
echo "  summon cow over the no-neighbour collector: $REPLY"
ctl wait 6
say "extended_industrialization energy 12000 $WDX 100 $WDZ"
REPLY=$(wait_chat "Energy set to 12000 FE.")
[ "$REPLY" = "Energy set to 12000 FE." ] \
    || fail "the no-neighbour collector's buffer did not take 12,000 FE: $REPLY"
WASTE_KEPT=0
for _ in $(seq 1 60); do
    line=$(info "$WDX" 100 "$WDZ")
    if [ "$(waste_manure_of "$line")" = 2000 ]; then
        WASTE_KEPT=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  waste collector with no neighbour: $line"
[ "$WASTE_KEPT" = 1 ] || fail "the no-neighbour waste collector lost its manure: $line"
echo "  the no-neighbour differential kept its 2000 mB"
ctl command "kill @e[type=minecraft:cow]" >/dev/null
ctl wait 4

echo "== the farmers: the documented shape forms, harvests one cycle and plants =="
# The smallest shape (index 0) of FarmerBlockEntity.ShapeWrapper: a 3x3 tower of four layers
# (base casing top, second and bottom; pipe casing between, centre filled) with the controller
# at the top layer's front-centre, over a dirt disc at the second layer (radius 4.5, the 3x3
# excluded). Facing south the template maps (x, y, z) to world (x, y, -z) from the controller,
# so the tower stands at x-1..x+1, z-2..z and the disc spreads around it. Random ticks are off
# so a placed sugar cane cannot grow a third block mid-cycle; the farmer's own ticks are
# paid block-entity ticks, not random ticks.
ctl command "gamerule random_tick_speed 0" >/dev/null
ctl command "fill 8 100 7 26 110 26 minecraft:air" >/dev/null
ctl wait 6
EFX=14; EFY=104; EFZ=14
NOTELECTRIC=extended_industrialization:electric_farmer
ctl tp "$EFX.5" "$EFY" "$((EFZ + 3)).5" >/dev/null
ctl wait 10
ctl command "fill 9 103 8 19 103 19 minecraft:dirt" >/dev/null
ctl command "fill 13 104 12 15 104 14 extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill 13 103 12 15 103 14 extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill 13 102 12 15 102 14 extended_industrialization:steel_machine_casing_pipe" >/dev/null
ctl command "fill 13 101 12 15 101 14 extended_industrialization:steel_machine_casing" >/dev/null
ctl command "setblock $EFX $EFY $EFZ $NOTELECTRIC[facing=south]" >/dev/null
ctl wait 8
got=$(ctl block "$EFX" "$EFY" "$EFZ" | jq -r '.name // .block // empty')
echo "  block($EFX,$EFY,$EFZ) = $got"
[ "$got" = "$NOTELECTRIC" ] || fail "expected $NOTELECTRIC at $EFX,$EFY,$EFZ, got '$got'"
line=$(info "$EFX" "$EFY" "$EFZ")
echo "  formed electric farmer: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the documented electric shape did not form: $line"
[ "$(farmer_process_of "$line")" = 0 ] || fail "a fresh farmer has banked process ticks: $line"
[ "$(energy_of "$line")" = 0 ] || fail "a fresh electric farmer holds FE: $line"
echo "  the documented shape formed (controller readout: formed yes)"
# One harvesting cycle: a two-high sugar cane column on a disc tile at
# controller+(3,0,-3) (water beside its soil, or it pops at this pin), and exactly one
# cycle's FE (64 EU x 5 = 320 EU = 3,200 FE).
EFCROPX=17; EFROPY=104; EFROPZ=11
ctl command "setblock $((EFCROPX + 1)) $((EFROPY - 1)) $EFROPZ minecraft:water" >/dev/null
ctl command "setblock $EFCROPX $EFROPY $EFROPZ minecraft:sugar_cane" >/dev/null
ctl command "setblock $EFCROPX 105 $EFROPZ minecraft:sugar_cane" >/dev/null
ctl wait 6
STATE=$(ctl block "$EFCROPX" 105 "$EFROPZ" | jq -r '.name // .block // empty')
echo "  sugar cane column top: $STATE"
[ "$STATE" = "minecraft:sugar_cane" ] || fail "the two-high sugar cane column did not stand: $STATE"
say "extended_industrialization energy 3200 $EFX $EFY $EFZ"
REPLY=$(wait_chat "Energy set to 3200 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 3200 FE." ] || fail "the electric farmer's buffer did not take 3,200 FE: $REPLY"
FARMER_HARVESTED=0
for _ in $(seq 1 30); do
    line=$(info "$EFX" "$EFY" "$EFZ")
    if [ "$(slot_of "$line" 2)" = "minecraft:sugar_cane x2" ]; then
        FARMER_HARVESTED=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the electric harvest run: $line"
if [ "$SELFTEST" = farmer ]; then
    # The flipped assertion: it says the farmer harvested nothing, which the run disproves.
    [ "$FARMER_HARVESTED" = 0 ] \
        || fail "SELFTEST: the electric farmer harvested 2 sugar cane for exactly 320 EU spent, so the assertion is alive"
fi
[ "$FARMER_HARVESTED" = 1 ] || fail "the electric farmer harvested no sugar cane in one 5-tick interval: $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the electric harvest did not spend exactly 320 EU (3,200 FE): $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the electric farmer stopped forming: $line"
CROP=$(ctl block "$EFCROPX" "$EFROPY" "$EFROPZ" | jq -r '.name // .block // empty')
echo "  harvested sugar cane cell: $CROP"
[ "$CROP" = "minecraft:air" ] || fail "the harvested sugar cane still stands ($CROP): $line"
echo "  one cycle's store spent to 0 and 2 sugar cane out (parsed FE 3200 -> 0, slot 2 = minecraft:sugar_cane x2)"
# The products leave through the container capability, as a hopper would take them.
put_slot "$EFX" "$EFY" "$EFZ" 2 minecraft:air
ctl wait 6
line=$(info "$EFX" "$EFY" "$EFZ")
echo "  electric farmer after the product was taken out: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "the harvested sugar cane did not leave through the container: $line"
echo "  the harvested product left through the container capability"
# Planting: one oak sapling in an input slot, exactly one planting cycle's FE (64 EU x 5);
# the first disc tile's crop cell (controller+(-4,0,0)) gains the sapling, the input spent.
put_slot "$EFX" "$EFY" "$EFZ" 0 minecraft:oak_sapling
say "extended_industrialization energy 3200 $EFX $EFY $EFZ"
REPLY=$(wait_chat "Energy set to 3200 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 3200 FE." ] || fail "the electric farmer's buffer did not refill: $REPLY"
FARMER_PLANTED=0
for _ in $(seq 1 30); do
    PLANTED_AT=$(ctl block 10 "$EFY" "$EFZ" | jq -r '.name // .block // empty')
    if [ "$PLANTED_AT" = "minecraft:oak_sapling" ]; then
        FARMER_PLANTED=1
        break
    fi
    ctl wait 5 >/dev/null
done
echo "  first disc tile's crop cell after the planting run: $PLANTED_AT"
[ "$FARMER_PLANTED" = 1 ] || fail "the electric farmer planted no sapling on its first empty tile: $line"
line=$(info "$EFX" "$EFY" "$EFZ")
echo "  electric farmer after planting: $line"
[ "$(slot_of "$line" 0)" = empty ] || fail "the planted sapling was not taken from the inputs: $line"
echo "  planted from the input slots on the 5-tick planting interval, the sapling consumed"
# Smalllists (0.1.33): the disc's dirt membership is the runtime farmer_dirt tag read, not a
# shipped list. One disc tile (17,103,14) swapped dirt -> grass_block (in the tag via
# #minecraft:grass_blocks; sand would fall out of the floating disc) keeps formed yes;
# swapped to stone (not in the tag) formed drops to no; back to dirt, formed yes again -
# each parsed off the controller readout.
ctl command "setblock 17 103 14 minecraft:grass_block" >/dev/null
ctl wait 8
line=$(info "$EFX" "$EFY" "$EFZ")
echo "  electric farmer with a grass_block disc tile: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the farmer with a grass_block disc tile did not form (farmer_dirt tag read): $line"
ctl command "setblock 17 103 14 minecraft:stone" >/dev/null
ctl wait 8
line=$(info "$EFX" "$EFY" "$EFZ")
echo "  electric farmer with a stone disc tile: $line"
[ "$(farmer_formed_of "$line")" = no ] || fail "the farmer with a stone disc tile formed (farmer_dirt tag read): $line"
ctl command "setblock 17 103 14 minecraft:dirt" >/dev/null
ctl wait 8
line=$(info "$EFX" "$EFY" "$EFZ")
echo "  electric farmer with the disc tile restored to dirt: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the farmer did not re-form with the dirt tile restored: $line"
echo "  farmer_dirt tag read parsed exact (grass_block tile formed yes, stone tile formed no, dirt tile formed yes)"

echo "== the farmer's planting mode: alternating lines picks a type per line =="
# Deviation 30's second half (slice 55): PlantingMode.ALTERNATING_LINES is the
# electric farmer's default and AS_NEEDED the steam farmer's (the electric one can
# switch in its GUI). Under alternating lines a tile plants only
# plantables[line % size], where a tile's line is |world x - the template disc's
# minimum x| (FarmerTile.line: every column shares a line); under AS_NEEDED every
# type is tried on each tile in turn. The two types are an oak sapling (slot 0,
# even lines) and sugar cane (slot 1, odd lines, water beside its soil): cactus
# cannot be the pair because it pops off dirt and sand at this pin (slice 11's
# measured probe, e2e-0.1.10-default-red-cactus.log).
FPM_X=340; FPM_Y=104; FPM_Z=200
FPM_AX=$((FPM_X - 4)); FPM_AZ=$FPM_Z
FPM_BX=$((FPM_X - 3)); FPM_BZ=$((FPM_Z - 4))
FPM_WX=$((FPM_BX - 1))
# Teleport first: the console tp loads the chunks the fill/setblock commands then write.
ctl command "tp @s $((FPM_X + 1)).5 105 $((FPM_Z + 3)).5" >/dev/null
ctl wait 10
ctl command "fill 330 100 190 350 110 210 minecraft:air" >/dev/null
ctl command "fill $((FPM_X - 6)) 103 $((FPM_Z - 6)) $((FPM_X + 6)) 103 $((FPM_Z + 6)) minecraft:dirt" >/dev/null
ctl command "fill $((FPM_X - 6)) 104 $((FPM_Z - 6)) $((FPM_X + 6)) 104 $((FPM_Z + 6)) minecraft:stone" >/dev/null
ctl command "setblock $FPM_AX 104 $FPM_AZ minecraft:air" >/dev/null
ctl command "setblock $FPM_BX 104 $FPM_BZ minecraft:air" >/dev/null
ctl command "setblock $FPM_WX 103 $FPM_BZ minecraft:water" >/dev/null
ctl command "fill $((FPM_X - 1)) 104 $((FPM_Z - 2)) $((FPM_X + 1)) 104 $FPM_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FPM_X - 1)) 103 $((FPM_Z - 2)) $((FPM_X + 1)) 103 $FPM_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FPM_X - 1)) 102 $((FPM_Z - 2)) $((FPM_X + 1)) 102 $FPM_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
ctl command "fill $((FPM_X - 1)) 101 $((FPM_Z - 2)) $((FPM_X + 1)) 101 $FPM_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "setblock $FPM_X $FPM_Y $FPM_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
ctl wait 20
line=$(info "$FPM_X" "$FPM_Y" "$FPM_Z")
echo "  formed planting-mode farmer: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the planting-mode farmer did not form: $line"
[ "$(farmer_planting_of "$line")" = alternating_lines ] \
    || fail "the electric farmer's default planting mode is not alternating_lines: $line"
echo "  the electric farmer defaults to alternating_lines"
# Alternating lines: the even-line tile plants the first type, the odd-line tile the second.
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 0 minecraft:oak_sapling 2
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 1 minecraft:sugar_cane
say "extended_industrialization energy 6400 $FPM_X $FPM_Y $FPM_Z"
REPLY=$(wait_chat "Energy set to 6400 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 6400 FE." ] || fail "the planting-mode farmer's buffer did not take 6,400 FE: $REPLY"
FPM_A=; FPM_B=
for _ in $(seq 1 40); do
    FPM_A=$(ctl block "$FPM_AX" 104 "$FPM_AZ" | jq -r '.name // .block // empty')
    FPM_B=$(ctl block "$FPM_BX" 104 "$FPM_BZ" | jq -r '.name // .block // empty')
    if [ "$FPM_A" = minecraft:oak_sapling ] && [ "$FPM_B" = minecraft:sugar_cane ]; then break; fi
    ctl wait 5 >/dev/null
done
echo "  alternating lines: even-line tile $FPM_A, odd-line tile $FPM_B"
if [ "$SELFTEST" = plantingmode ]; then
    [ "$FPM_A" = minecraft:sugar_cane ] \
        || fail "SELFTEST: the even line planted its own oak sapling, so the assertion is alive (selftest: must fail)"
fi
[ "$FPM_A" = minecraft:oak_sapling ] || fail "the even-line tile did not plant the first type ($FPM_A)"
[ "$FPM_B" = minecraft:sugar_cane ] || fail "the odd-line tile did not plant the second type ($FPM_B)"
line=$(info "$FPM_X" "$FPM_Y" "$FPM_Z")
[ "$(slot_of "$line" 0)" = "minecraft:oak_sapling x1" ] \
    || fail "the planted sapling did not leave one in input 0: $line"
[ "$(slot_of "$line" 1)" = empty ] || fail "the planted sugar cane was not taken from input 1: $line"
echo "  each tile planted its line's type, one from each input"
# AS_NEEDED: the same two tiles and types, first-suitable order - both plant the first type.
say "extended_industrialization farmerplanting $FPM_X $FPM_Y $FPM_Z as_needed"
REPLY=$(wait_chat "Farmer planting mode set to as_needed.")
echo "  farmerplanting: $REPLY"
[ "$REPLY" = "Farmer planting mode set to as_needed." ] \
    || fail "the farmer's planting mode was not set: $REPLY"
line=$(info "$FPM_X" "$FPM_Y" "$FPM_Z")
[ "$(farmer_planting_of "$line")" = as_needed ] || fail "the planting mode does not read back: $line"
ctl command "setblock $FPM_AX 104 $FPM_AZ minecraft:air" >/dev/null
ctl command "setblock $FPM_BX 104 $FPM_BZ minecraft:air" >/dev/null
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 0 minecraft:oak_sapling 2
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 1 minecraft:sugar_cane
say "extended_industrialization energy 6400 $FPM_X $FPM_Y $FPM_Z"
REPLY=$(wait_chat "Energy set to 6400 FE.")
[ "$REPLY" = "Energy set to 6400 FE." ] || fail "the as-needed farmer's buffer did not take 6,400 FE: $REPLY"
FPM_A=; FPM_B=
for _ in $(seq 1 40); do
    FPM_A=$(ctl block "$FPM_AX" 104 "$FPM_AZ" | jq -r '.name // .block // empty')
    FPM_B=$(ctl block "$FPM_BX" 104 "$FPM_BZ" | jq -r '.name // .block // empty')
    if [ "$FPM_A" = minecraft:oak_sapling ] && [ "$FPM_B" = minecraft:oak_sapling ]; then break; fi
    ctl wait 5 >/dev/null
done
echo "  as needed: even-line tile $FPM_A, odd-line tile $FPM_B"
[ "$FPM_A" = minecraft:oak_sapling ] || fail "the first-suitable tile did not plant the first type ($FPM_A)"
[ "$FPM_B" = minecraft:oak_sapling ] || fail "the second tile did not plant the first type under as_needed ($FPM_B)"
line=$(info "$FPM_X" "$FPM_Y" "$FPM_Z")
[ "$(slot_of "$line" 1)" = "minecraft:sugar_cane x1" ] \
    || fail "as_needed consumed the second type ($(slot_of "$line" 1)): $line"
echo "  as_needed planted the first type on both tiles and kept the second in its input"
# One type: alternating lines agrees with the old first-tile order (index 0 on every line).
say "extended_industrialization farmerplanting $FPM_X $FPM_Y $FPM_Z alternating_lines"
REPLY=$(wait_chat "Farmer planting mode set to alternating_lines.")
[ "$REPLY" = "Farmer planting mode set to alternating_lines." ] \
    || fail "the farmer's planting mode was not set back: $REPLY"
ctl command "setblock $FPM_AX 104 $FPM_AZ minecraft:air" >/dev/null
ctl command "setblock $FPM_BX 104 $FPM_BZ minecraft:air" >/dev/null
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 1 minecraft:air
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 0 minecraft:sugar_cane
ctl command "setblock $((FPM_AX - 1)) 103 $FPM_AZ minecraft:water" >/dev/null
say "extended_industrialization energy 3200 $FPM_X $FPM_Y $FPM_Z"
REPLY=$(wait_chat "Energy set to 3200 FE.")
[ "$REPLY" = "Energy set to 3200 FE." ] || fail "the single-type farmer's buffer did not take 3,200 FE: $REPLY"
FPM_A=
for _ in $(seq 1 40); do
    FPM_A=$(ctl block "$FPM_AX" 104 "$FPM_AZ" | jq -r '.name // .block // empty')
    [ "$FPM_A" = minecraft:sugar_cane ] && break
    ctl wait 5 >/dev/null
done
FPM_B=$(ctl block "$FPM_BX" 104 "$FPM_BZ" | jq -r '.name // .block // empty')
echo "  one type: even-line tile $FPM_A, odd-line tile $FPM_B"
[ "$FPM_A" = minecraft:sugar_cane ] || fail "the single-type farmer did not plant on the first tile ($FPM_A)"
[ "$FPM_B" = minecraft:air ] || fail "the single-type farmer reached the second tile on one interval ($FPM_B)"
echo "  with one type the mode agrees with the old first-tile order"
# QUADRANTS (slice 56, deviation 30's last mode): plantables[quadrant % size] around the
# block behind the controller (FarmerBlockMap.quadrant: facing south the centre is
# (x, z-1), so x < centre and z >= centre is quadrant 2 and x < centre and z < centre
# quadrant 3). The two tiles share one line (same x) but sit in different quadrants:
# under alternating lines they plant the same type, under quadrants the quadrant-2 tile
# plants the first type and the quadrant-3 tile the second. This scene is left standing
# for the vision leg.
FQ2X=$((FPM_X - 3)); FQ2Z=$FPM_Z
FQ3X=$((FPM_X - 3)); FQ3Z=$((FPM_Z - 4))
ctl command "setblock $FPM_AX 104 $FPM_AZ minecraft:air" >/dev/null
ctl command "setblock $FQ2X 104 $FQ2Z minecraft:air" >/dev/null
ctl command "setblock $FQ3X 104 $FQ3Z minecraft:air" >/dev/null
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 0 minecraft:oak_sapling 2
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 1 minecraft:birch_sapling 2
say "extended_industrialization farmerplanting $FPM_X $FPM_Y $FPM_Z alternating_lines"
REPLY=$(wait_chat "Farmer planting mode set to alternating_lines.")
[ "$REPLY" = "Farmer planting mode set to alternating_lines." ] \
    || fail "the farmer's planting mode was not set back to alternating_lines: $REPLY"
say "extended_industrialization energy 12800 $FPM_X $FPM_Y $FPM_Z"
REPLY=$(wait_chat "Energy set to 12800 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 12800 FE." ] || fail "the quadrant farmer's buffer did not take 12,800 FE: $REPLY"
FQ2=; FQ3=
for _ in $(seq 1 40); do
    FQ2=$(ctl block "$FQ2X" 104 "$FQ2Z" | jq -r '.name // .block // empty')
    FQ3=$(ctl block "$FQ3X" 104 "$FQ3Z" | jq -r '.name // .block // empty')
    if [ "$FQ2" != minecraft:air ] && [ "$FQ3" != minecraft:air ]; then break; fi
    ctl wait 5 >/dev/null
done
echo "  alternating lines on one line: quadrant-2 tile $FQ2, quadrant-3 tile $FQ3"
[ "$FQ2" != minecraft:air ] && [ "$FQ2" = "$FQ3" ] \
    || fail "the same line planted different types under alternating_lines ($FQ2 / $FQ3)"
echo "  the differential: one line, one type under alternating_lines"
ctl command "setblock $FQ2X 104 $FQ2Z minecraft:air" >/dev/null
ctl command "setblock $FQ3X 104 $FQ3Z minecraft:air" >/dev/null
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 0 minecraft:oak_sapling 2
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 1 minecraft:birch_sapling 2
say "extended_industrialization farmerplanting $FPM_X $FPM_Y $FPM_Z quadrants"
REPLY=$(wait_chat "Farmer planting mode set to quadrants.")
echo "  farmerplanting: $REPLY"
[ "$REPLY" = "Farmer planting mode set to quadrants." ] \
    || fail "the farmer's planting mode was not set to quadrants: $REPLY"
line=$(info "$FPM_X" "$FPM_Y" "$FPM_Z")
[ "$(farmer_planting_of "$line")" = quadrants ] || fail "the quadrants mode does not read back: $line"
say "extended_industrialization energy 12800 $FPM_X $FPM_Y $FPM_Z"
REPLY=$(wait_chat "Energy set to 12800 FE.")
[ "$REPLY" = "Energy set to 12800 FE." ] || fail "the quadrants farmer's buffer did not take 12,800 FE: $REPLY"
FQ2=; FQ3=
for _ in $(seq 1 40); do
    FQ2=$(ctl block "$FQ2X" 104 "$FQ2Z" | jq -r '.name // .block // empty')
    FQ3=$(ctl block "$FQ3X" 104 "$FQ3Z" | jq -r '.name // .block // empty')
    if [ "$FQ2" = minecraft:oak_sapling ] && [ "$FQ3" = minecraft:birch_sapling ]; then break; fi
    ctl wait 5 >/dev/null
done
echo "  quadrants: quadrant-2 tile $FQ2, quadrant-3 tile $FQ3"
if [ "$SELFTEST" = quadrants ]; then
    [ "$FQ2" = minecraft:birch_sapling ] \
        || fail "SELFTEST: the quadrant-2 tile planted its own oak sapling, so the assertion is alive (selftest: must fail)"
fi
[ "$FQ2" = minecraft:oak_sapling ] || fail "the quadrant-2 tile did not plant the first type ($FQ2)"
[ "$FQ3" = minecraft:birch_sapling ] || fail "the quadrant-3 tile did not plant the second type ($FQ3)"
echo "  the quadrant, not the line, picked the type: 2 -> oak sapling, 3 -> birch sapling"

echo "== the farmer's seed planting: a seed plants the crop block its item names =="
# Deviation 30's remaining half (this slice): the jar's farmer_plantable tag inherits
# #minecraft:villager_plantable_seeds, so seed items are plantable too. A seed places
# the crop block its item names (`item_block`: wheat_seeds -> wheat) at its default
# state, not a block carrying the seed's own id, and a crop stands on farmland (the
# 26.3 `supports_crops` tag), not on any farmer_dirt block. The dirt tile is the
# differential: the seed is refused there and stays in its input.
FSD_X=$((FPM_X - 2)); FSD_Z=$FPM_Z
FSF_X=$((FPM_X - 2)); FSF_Z=$((FPM_Z - 4))
ctl command "setblock $FSD_X 104 $FSD_Z minecraft:air" >/dev/null
ctl command "setblock $FSF_X 104 $FSF_Z minecraft:air" >/dev/null
ctl command "setblock $FSD_X 103 $FSD_Z minecraft:dirt" >/dev/null
ctl command "setblock $FSF_X 103 $FSF_Z minecraft:dirt" >/dev/null
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 0 minecraft:air
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 1 minecraft:air
# The control, with the farmer holding nothing: the game's own wheat placement on
# farmland stands, and the farmland stays farmland under it (a solid block above
# turns farmland to dirt, the engine's Rule::Farmland, so the cover is wheat).
ctl command "setblock $FSF_X 103 $FSF_Z minecraft:farmland[moisture=7]" >/dev/null
ctl command "setblock $FSF_X 104 $FSF_Z minecraft:wheat[age=0]" >/dev/null
ctl wait 8
SEED_CONTROL=$(ctl block "$FSF_X" 104 "$FSF_Z" | jq -r '.name // .block // empty')
SEED_SOIL_A=$(ctl block "$FSF_X" 103 "$FSF_Z" | jq -r '.name // .block // empty')
echo "  vanilla wheat on the farmland tile: $SEED_CONTROL, soil: $SEED_SOIL_A"
[ "$SEED_CONTROL" = minecraft:wheat ] \
    || fail "vanilla wheat did not stand on the farmland tile ($SEED_CONTROL)"
[ "$SEED_SOIL_A" = minecraft:farmland ] \
    || fail "the farmland turned under the wheat ($SEED_SOIL_A)"
ctl command "setblock $FSF_X 104 $FSF_Z minecraft:air" >/dev/null
ctl command "setblock $FSF_X 103 $FSF_Z minecraft:dirt" >/dev/null
put_slot "$FPM_X" "$FPM_Y" "$FPM_Z" 0 minecraft:wheat_seeds 2
say "extended_industrialization farmerplanting $FPM_X $FPM_Y $FPM_Z as_needed"
REPLY=$(wait_chat "Farmer planting mode set to as_needed.")
[ "$REPLY" = "Farmer planting mode set to as_needed." ] \
    || fail "the seed farmer's planting mode was not set: $REPLY"
say "extended_industrialization energy 12800 $FPM_X $FPM_Y $FPM_Z"
REPLY=$(wait_chat "Energy set to 12800 FE.")
[ "$REPLY" = "Energy set to 12800 FE." ] || fail "the seed farmer's buffer did not take 12,800 FE: $REPLY"
ctl wait 30
LINE=$(info "$FPM_X" "$FPM_Y" "$FPM_Z")
SEED_DIRT=$(ctl block "$FSD_X" 104 "$FSD_Z" | jq -r '.name // .block // empty')
SEED_DRY=$(ctl block "$FSF_X" 104 "$FSF_Z" | jq -r '.name // .block // empty')
echo "  wheat_seeds over dirt tiles: $SEED_DIRT / $SEED_DRY, slot 0 = $(slot_of "$LINE" 0)"
[ "$SEED_DIRT" = minecraft:air ] || fail "a seed was planted on a tile whose soil cannot sustain it ($SEED_DIRT)"
[ "$SEED_DRY" = minecraft:air ] || fail "a seed was planted on a second dirt tile ($SEED_DRY)"
[ "$(slot_of "$LINE" 0)" = "minecraft:wheat_seeds x2" ] \
    || fail "the seed was spent on a tile that cannot sustain its crop: $LINE"
echo "  every dirt tile refused the seed and no seed was spent (the differential)"
ctl command "setblock $FSF_X 103 $FSF_Z minecraft:farmland[moisture=7]" >/dev/null
ctl wait 4
SEED_SOIL=$(ctl block "$FSF_X" 103 "$FSF_Z" | jq -r '.name // .block // empty')
echo "  farmland tile soil: $SEED_SOIL"
[ "$SEED_SOIL" = minecraft:farmland ] || fail "the tile did not take farmland ($SEED_SOIL)"
say "extended_industrialization energy 12800 $FPM_X $FPM_Y $FPM_Z"
REPLY=$(wait_chat "Energy set to 12800 FE.")
[ "$REPLY" = "Energy set to 12800 FE." ] || fail "the seed farmer's buffer did not refill: $REPLY"
SEED_CROP=; SEED_STATE=; SEED_AGE=
for _ in $(seq 1 40); do
    SEED_CROP=$(ctl block "$FSF_X" 104 "$FSF_Z" | jq -r '.name // .block // empty')
    SEED_STATE=$(ctl block "$FSF_X" 104 "$FSF_Z" | jq -r '.state // empty')
    SEED_AGE=$(sed -nE 's/.*age=([0-9]+).*/\1/p' <<<"$SEED_STATE")
    [ "$SEED_CROP" = minecraft:wheat ] && break
    ctl wait 5 >/dev/null
done
LINE=$(info "$FPM_X" "$FPM_Y" "$FPM_Z")
echo "  wheat_seeds over a farmland tile: $SEED_CROP ($SEED_STATE), slot 0 = $(slot_of "$LINE" 0)"
if [ "$SELFTEST" = seedplanting ]; then
    [ "$SEED_CROP" != minecraft:wheat ] \
        || fail "SELFTEST: the seed planted its crop block on farmland, so the assertion is alive (selftest: must fail)"
fi
[ "$SEED_CROP" = minecraft:wheat ] || fail "the seed did not plant its crop block ('$SEED_CROP')"
[ "$SEED_AGE" = 0 ] || fail "the planted crop is not age 0 ('$SEED_STATE')"
[ "$(slot_of "$LINE" 0)" = "minecraft:wheat_seeds x1" ] \
    || fail "the seed was not spent exactly once: $LINE"
echo "  the seed placed minecraft:wheat (age 0) and one of two seeds left the input"

echo "== the electric farmer's redstone control: a low-signal module blocks the whole tick =="
# Deviation 29's redstone half (slice 51): FarmerBlockEntity.tick runs only when
# `isEnabled() && isShapeValid()`, and ElectricFarmerBlockEntity.isEnabled() is
# redstoneControl.doAllowNormalOperation(this) (no module always allows, a low-signal
# module only with no neighbour signal, a high one only with one). Two fresh farmers
# stand far from every other machine, each over its own dirt disc: A carries the
# low-signal module and a redstone block above its controller, B carries no module
# beside the same block (the differential). Blocked A spends no FE, banks no process
# ticks and harvests nothing; when the block leaves it runs to its harvest for exactly
# one interval (64 EU x 5 = 320 EU = 3,200 FE).
FRA_X=200; FRA_Y=104; FRA_Z=200
FRB_X=212
ctl command "fill 193 100 192 219 110 206 minecraft:air" >/dev/null
ctl command "fill 195 103 194 217 103 204 minecraft:dirt" >/dev/null
for FX in "$FRA_X" "$FRB_X"; do
    ctl command "fill $((FX - 1)) 104 $((FRA_Z - 2)) $((FX + 1)) 104 $FRA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "fill $((FX - 1)) 103 $((FRA_Z - 2)) $((FX + 1)) 103 $FRA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "fill $((FX - 1)) 102 $((FRA_Z - 2)) $((FX + 1)) 102 $FRA_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
    ctl command "fill $((FX - 1)) 101 $((FRA_Z - 2)) $((FX + 1)) 101 $FRA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "setblock $FX $FRA_Y $FRA_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
done
ctl command "tp @s $((FRA_X + 1)).5 104 $((FRA_Z + 3)).5" >/dev/null
ctl wait 20
line=$(info "$FRA_X" "$FRA_Y" "$FRA_Z")
echo "  formed gated farmer: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the gated farmer's documented shape did not form: $line"
say "extended_industrialization farmerrs $FRA_X $FRA_Y $FRA_Z low"
REPLY=$(wait_chat "Farmer redstone mode set to low.")
echo "  farmerrs: $REPLY"
[ "$REPLY" = "Farmer redstone mode set to low." ] \
    || fail "the farmer's redstone module was not fitted: $REPLY"
ctl command "setblock $FRA_X 105 $FRA_Z minecraft:redstone_block" >/dev/null
ctl command "setblock 204 103 199 minecraft:water" >/dev/null
ctl command "setblock 203 104 199 minecraft:sugar_cane" >/dev/null
ctl command "setblock 203 105 199 minecraft:sugar_cane" >/dev/null
ctl wait 4
say "extended_industrialization energy 3200 $FRA_X $FRA_Y $FRA_Z"
REPLY=$(wait_chat "Energy set to 3200 FE.")
echo "  gated farmer energy: $REPLY"
[ "$REPLY" = "Energy set to 3200 FE." ] \
    || fail "the gated farmer's buffer did not take 3,200 FE: $REPLY"
line=$(info "$FRA_X" "$FRA_Y" "$FRA_Z")
echo "  gated farmer: $line"
[ "$(farmer_redstone_of "$line")" = low ] || fail "the farmer's redstone mode does not read back: $line"
[ "$(farmer_signal_of "$line")" = high ] || fail "the farmer above a redstone block does not read a high signal: $line"
[ "$(farmer_allowed_of "$line")" = no ] || fail "the low-signal module did not read blocked at the redstone block: $line"
BLOCKED_PROCESS=$(farmer_process_of "$line")
[ "$BLOCKED_PROCESS" = 0 ] || fail "the fresh farmer is already mid-process: $line"
[ "$(energy_of "$line")" = 3200 ] || fail "the gated farmer's buffer does not hold 3,200 FE: $line"
ctl wait 40
line=$(info "$FRA_X" "$FRA_Y" "$FRA_Z")
echo "  after 40 gated ticks: $line"
[ "$(farmer_process_of "$line")" = "$BLOCKED_PROCESS" ] || fail "the redstone-blocked farmer banked process ticks: $line"
[ "$(energy_of "$line")" = 3200 ] || fail "the redstone-blocked farmer spent FE: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "the redstone-blocked farmer harvested sugar cane: $line"
CROP=$(ctl block 203 105 199 | jq -r '.name // .block // empty')
echo "  gated sugar cane column top: $CROP"
[ "$CROP" = "minecraft:sugar_cane" ] || fail "the redstone-blocked farmer harvested the column ($CROP): $line"
echo "  the blocked farmer banked no process ticks, spent no FE and harvested nothing"
if [ "$SELFTEST" = farmerrs ]; then
    # The inverted assertion: it says the blocked farmer advanced, which the run disproves.
    [ "$BLOCKED_PROCESS" = 1 ] \
        || fail "SELFTEST: the blocked farmer banked 0 process ticks, so the assertion is alive (selftest: must fail)"
fi
ctl command "setblock $FRA_X 105 $FRA_Z minecraft:air" >/dev/null
RESUMED=0
for _ in $(seq 1 30); do
    line=$(info "$FRA_X" "$FRA_Y" "$FRA_Z")
    if [ "$(slot_of "$line" 2)" = "minecraft:sugar_cane x2" ]; then
        RESUMED=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the redstone block left: $line"
[ "$RESUMED" = 1 ] || fail "the farmer did not resume after the redstone block left: $line"
[ "$(energy_of "$line")" = 0 ] || fail "the resumed harvest did not spend exactly 320 EU (3,200 FE): $line"
[ "$(farmer_process_of "$line")" = 5 ] || fail "the resumed harvest did not run exactly one 5-tick interval: $line"
echo "  the farmer resumed: one 5-tick interval harvested 2 sugar cane for exactly 320 EU"
# The differential: the twin has no module fitted and the same redstone block above it.
ctl command "setblock $FRB_X 105 $FRA_Z minecraft:redstone_block" >/dev/null
ctl command "setblock 216 103 199 minecraft:water" >/dev/null
ctl command "setblock 215 104 199 minecraft:sugar_cane" >/dev/null
ctl command "setblock 215 105 199 minecraft:sugar_cane" >/dev/null
ctl wait 4
say "extended_industrialization energy 3200 $FRB_X $FRA_Y $FRA_Z"
REPLY=$(wait_chat "Energy set to 3200 FE.")
[ "$REPLY" = "Energy set to 3200 FE." ] \
    || fail "the no-module farmer's buffer did not take 3,200 FE: $REPLY"
line=$(info "$FRB_X" "$FRA_Y" "$FRA_Z")
echo "  no-module farmer beside a redstone block: $line"
[ "$(farmer_redstone_of "$line")" = none ] || fail "a fresh farmer reads a redstone module: $line"
[ "$(farmer_allowed_of "$line")" = yes ] || fail "the no-module farmer does not read allowed at a signal: $line"
DIFFERENTIAL=0
for _ in $(seq 1 30); do
    line=$(info "$FRB_X" "$FRA_Y" "$FRA_Z")
    if [ "$(slot_of "$line" 2)" = "minecraft:sugar_cane x2" ]; then
        DIFFERENTIAL=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the no-module run: $line"
[ "$DIFFERENTIAL" = 1 ] || fail "the no-module farmer did not harvest beside a redstone block: $line"
[ "$(energy_of "$line")" = 0 ] || fail "the no-module harvest did not spend exactly 320 EU: $line"
echo "  the no-module differential harvested: the redstone block alone stops nothing"
# Leave the gated scene standing for the vision leg: A keeps its module and gets its
# redstone block back; B's block is removed.
ctl command "setblock $FRA_X 105 $FRA_Z minecraft:redstone_block" >/dev/null
ctl command "setblock $FRB_X 105 $FRA_Z minecraft:air" >/dev/null

echo "== the electric farmer's hydrating task: dry farmland is watered for 50 mB a paid tick =="
# Deviation 28's hydrating half: HydratingFarmerTask sets a farmland disc tile
# below moisture 7 to 7, paying 50 mB of water out of the farmer's water input
# (FarmerComponent.consumeWater) on the every-tick interval (HYDRATING (1, 1)),
# one operation a run. A is fed 500 mB of water; B is its water-less twin (the
# differential), both with 32,000 / 25,600 FE. The paid tick still costs its
# 64 EU: the info line's FE equals its set FE - 640 per process tick.
FHA_X=240; FHA_Y=104; FHA_Z=200
FHB_X=252
FA_TILE_X=$FHA_X; FA_TILE_Z=$((FHA_Z + 2))
FB_TILE_X=$FHB_X; FB_TILE_Z=$((FHA_Z + 2))
ctl command "fill 232 100 192 262 110 208 minecraft:air" >/dev/null
ctl command "fill 235 103 194 257 103 204 minecraft:dirt" >/dev/null
for FX in "$FHA_X" "$FHB_X"; do
    ctl command "fill $((FX - 1)) 104 $((FHA_Z - 2)) $((FX + 1)) 104 $FHA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "fill $((FX - 1)) 103 $((FHA_Z - 2)) $((FX + 1)) 103 $FHA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "fill $((FX - 1)) 102 $((FHA_Z - 2)) $((FX + 1)) 102 $FHA_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
    ctl command "fill $((FX - 1)) 101 $((FHA_Z - 2)) $((FX + 1)) 101 $FHA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "setblock $FX $FHA_Y $FHA_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
done
ctl command "setblock $FA_TILE_X 103 $FA_TILE_Z minecraft:farmland[moisture=0]" >/dev/null
ctl command "setblock $FB_TILE_X 103 $FB_TILE_Z minecraft:farmland[moisture=0]" >/dev/null
ctl command "tp @s $((FHA_X + 1)).5 104 $((FHA_Z + 3)).5" >/dev/null
ctl wait 20
line=$(info "$FHA_X" "$FHA_Y" "$FHA_Z")
echo "  formed hydrating farmer: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the hydrating farmer did not form with a farmland disc tile: $line"
say "extended_industrialization fluid 500 $FHA_X $FHA_Y $FHA_Z water"
REPLY=$(wait_chat "Inserted 500 mB of minecraft:water into tank 0.")
echo "  water: $REPLY"
[ "$REPLY" = "Inserted 500 mB of minecraft:water into tank 0." ] \
    || fail "the hydrating farmer's water tank did not take 500 mB: $REPLY"
say "extended_industrialization energy 32000 $FHA_X $FHA_Y $FHA_Z"
REPLY=$(wait_chat "Energy set to 32000 FE.")
echo "  energy A: $REPLY"
[ "$REPLY" = "Energy set to 32000 FE." ] || fail "the hydrating farmer's buffer did not take 32,000 FE: $REPLY"
say "extended_industrialization energy 25600 $FHB_X $FHA_Y $FHA_Z"
REPLY=$(wait_chat "Energy set to 25600 FE.")
echo "  energy B: $REPLY"
[ "$REPLY" = "Energy set to 25600 FE." ] || fail "the water-less twin's buffer did not take 25,600 FE: $REPLY"
ctl wait 5
line=$(info "$FHA_X" "$FHA_Y" "$FHA_Z")
echo "  hydrating farmer: $line"
PROCESS_A=$(farmer_process_of "$line")
[ "$(farmer_water_of "$line")" = 450 ] \
    || fail "the water-fed farmer did not spend exactly 50 mB on its one hydrate: $line"
[ "$(energy_of "$line")" = "$((32000 - 640 * PROCESS_A))" ] \
    || fail "the hydrating farmer's FE is not 32000 - 640 per process tick (64 EU a paid tick): $line"
STATE=$(ctl block "$FA_TILE_X" 103 "$FA_TILE_Z" | jq -r '.state // empty')
echo "  farmland tile under the water-fed farmer: $STATE"
case "$STATE" in
    *"moisture=7"*) HYDRATED=7 ;;
    *) HYDRATED=0 ;;
esac
if [ "$SELFTEST" = hydrate ]; then
    [ "$HYDRATED" = 0 ] \
        || fail "SELFTEST: the hydrating farmer set its farmland to moisture $HYDRATED for 50 mB of water on a paid tick, so the assertion is alive (selftest: must fail)"
fi
[ "$HYDRATED" = 7 ] || fail "the hydrating farmer left its farmland at moisture $HYDRATED, not 7: $STATE"
[ "$PROCESS_A" -ge 1 ] || fail "the hydrating farmer banked no process ticks: $line"
line=$(info "$FHB_X" "$FHA_Y" "$FHA_Z")
echo "  water-less twin: $line"
PROCESS_B=$(farmer_process_of "$line")
[ "$(farmer_water_of "$line")" = 0 ] || fail "the water-less twin has water: $line"
[ "$PROCESS_B" -ge 1 ] || fail "the water-less twin banked no process ticks: $line"
[ "$(energy_of "$line")" = "$((25600 - 640 * PROCESS_B))" ] \
    || fail "the water-less twin's FE is not 25600 - 640 per process tick: $line"
STATE=$(ctl block "$FB_TILE_X" 103 "$FB_TILE_Z" | jq -r '.state // empty')
echo "  farmland tile under the water-less twin: $STATE"
case "$STATE" in
    *"moisture=0"*) ;;
    *) fail "the water-less twin hydrated its farmland without water: $STATE" ;;
esac
echo "  the water-fed farmer spent exactly 50 mB and set moisture 7 on a paid tick; the water-less twin paid the same ticks and left moisture 0"

echo "== the electric farmer's tilling task: dirt under an empty crop cell becomes farmland =="
# Deviation 28's tilling half (this slice): TillingFarmerTask runs FIRST in the task
# order. With its toggle on and 50 mB of water present (a simulate check - the task
# spends no water) it turns the first dirt-tag tile a diamond hoe would change into
# farmland, one operation a run; the hydrating task then waters it to moisture 7 for
# its 50 mB. Each disc is netherrack (an explicit farmer_dirt member outside
# minecraft:dirt; not sand, which falls) with one dirt tile, so only that tile can be
# tilled. A has the toggle on and 500 mB of water, B is its toggle-off twin with the
# same water (the differential), C is a toggle-on twin with no water (the hasWater gate).
FTA_X=360; FTA_Y=104; FTA_Z=200
FTB_X=372
FTC_X=384
FTA_TILE_Z=$((FTA_Z + 2))
# Teleport first: the console tp loads the chunks the fill/setblock commands then write.
ctl command "tp @s $((FTA_X + 1)).5 105 $((FTA_Z + 3)).5" >/dev/null
ctl wait 10
ctl command "fill 352 100 192 392 110 208 minecraft:air" >/dev/null
ctl command "fill 354 103 194 390 103 206 minecraft:netherrack" >/dev/null
for FX in "$FTA_X" "$FTB_X" "$FTC_X"; do
    ctl command "fill $((FX - 1)) 104 $((FTA_Z - 2)) $((FX + 1)) 104 $FTA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "fill $((FX - 1)) 103 $((FTA_Z - 2)) $((FX + 1)) 103 $FTA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "fill $((FX - 1)) 102 $((FTA_Z - 2)) $((FX + 1)) 102 $FTA_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
    ctl command "fill $((FX - 1)) 101 $((FTA_Z - 2)) $((FX + 1)) 101 $FTA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "setblock $FX $FTA_Y $FTA_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
    ctl command "setblock $FX 103 $FTA_TILE_Z minecraft:dirt" >/dev/null
done
ctl wait 20
line=$(info "$FTA_X" "$FTA_Y" "$FTA_Z")
echo "  formed tilling farmer: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the tilling farmer did not form with a netherrack disc and one dirt tile: $line"
[ "$(farmer_tilling_of "$line")" = off ] || fail "a fresh farmer does not read tilling off: $line"
say "extended_industrialization farmertill $FTA_X $FTA_Y $FTA_Z on"
REPLY=$(wait_chat "Farmer tilling set to on.")
echo "  farmertill: $REPLY"
[ "$REPLY" = "Farmer tilling set to on." ] \
    || fail "the farmer's tilling toggle was not set: $REPLY"
say "extended_industrialization farmertill $FTC_X $FTA_Y $FTA_Z on"
REPLY=$(wait_chat "Farmer tilling set to on.")
[ "$REPLY" = "Farmer tilling set to on." ] \
    || fail "the water-less twin's tilling toggle was not set: $REPLY"
line=$(info "$FTA_X" "$FTA_Y" "$FTA_Z")
[ "$(farmer_tilling_of "$line")" = on ] || fail "the tilling toggle does not read back: $line"
line=$(info "$FTB_X" "$FTA_Y" "$FTA_Z")
[ "$(farmer_tilling_of "$line")" = off ] || fail "the twin's tilling toggle is not off by default: $line"
say "extended_industrialization fluid 500 $FTA_X $FTA_Y $FTA_Z water"
REPLY=$(wait_chat "Inserted 500 mB of minecraft:water into tank 0.")
echo "  water A: $REPLY"
[ "$REPLY" = "Inserted 500 mB of minecraft:water into tank 0." ] \
    || fail "the tilling farmer's water tank did not take 500 mB: $REPLY"
say "extended_industrialization fluid 500 $FTB_X $FTA_Y $FTA_Z water"
REPLY=$(wait_chat "Inserted 500 mB of minecraft:water into tank 0.")
[ "$REPLY" = "Inserted 500 mB of minecraft:water into tank 0." ] \
    || fail "the toggle-off twin's water tank did not take 500 mB: $REPLY"
say "extended_industrialization energy 32000 $FTA_X $FTA_Y $FTA_Z"
REPLY=$(wait_chat "Energy set to 32000 FE.")
[ "$REPLY" = "Energy set to 32000 FE." ] || fail "the tilling farmer's buffer did not take 32,000 FE: $REPLY"
say "extended_industrialization energy 25600 $FTB_X $FTA_Y $FTA_Z"
REPLY=$(wait_chat "Energy set to 25600 FE.")
[ "$REPLY" = "Energy set to 25600 FE." ] || fail "the toggle-off twin's buffer did not take 25,600 FE: $REPLY"
say "extended_industrialization energy 19200 $FTC_X $FTA_Y $FTA_Z"
REPLY=$(wait_chat "Energy set to 19200 FE.")
[ "$REPLY" = "Energy set to 19200 FE." ] || fail "the water-less twin's buffer did not take 19,200 FE: $REPLY"
ctl wait 10
line=$(info "$FTA_X" "$FTA_Y" "$FTA_Z")
echo "  tilling farmer: $line"
PROCESS_A=$(farmer_process_of "$line")
[ "$(farmer_water_of "$line")" = 450 ] \
    || fail "the tilling farmer did not spend exactly 50 mB (the hydrate) and no more (the till is free): $line"
[ "$(energy_of "$line")" = "$((32000 - 640 * PROCESS_A))" ] \
    || fail "the tilling farmer's FE is not 32000 - 640 per process tick: $line"
STATE=$(ctl block "$FTA_X" 103 "$FTA_TILE_Z" | jq -r '.state // empty')
echo "  disc tile under the tilling farmer: $STATE"
case "$STATE" in
    *"farmland"*) TILLED=1 ;;
    *) TILLED=0 ;;
esac
case "$STATE" in
    *"moisture=7"*) MOISTURE=7 ;;
    *) MOISTURE=0 ;;
esac
if [ "$SELFTEST" = till ]; then
    [ "$TILLED" = 0 ] \
        || fail "SELFTEST: the tilling farmer turned its dirt tile into farmland, so the assertion is alive (selftest: must fail)"
fi
[ "$TILLED" = 1 ] || fail "the tilling farmer left its dirt tile at '$STATE', not farmland"
[ "$MOISTURE" = 7 ] || fail "the hydrating task did not water the new farmland to moisture 7: $STATE"
[ "$PROCESS_A" -ge 1 ] || fail "the tilling farmer banked no process ticks: $line"
line=$(info "$FTB_X" "$FTA_Y" "$FTA_Z")
echo "  toggle-off twin: $line"
PROCESS_B=$(farmer_process_of "$line")
[ "$(farmer_water_of "$line")" = 500 ] \
    || fail "the toggle-off twin spent water with no tilling: $line"
[ "$(energy_of "$line")" = "$((25600 - 640 * PROCESS_B))" ] \
    || fail "the toggle-off twin's FE is not 25600 - 640 per process tick: $line"
STATE=$(ctl block "$FTB_X" 103 "$FTA_TILE_Z" | jq -r '.state // empty')
echo "  twin's disc tile: $STATE"
case "$STATE" in
    *"minecraft:dirt"*) ;;
    *) fail "the toggle-off twin tilled its dirt tile: $STATE" ;;
esac
line=$(info "$FTC_X" "$FTA_Y" "$FTA_Z")
echo "  water-less twin: $line"
PROCESS_C=$(farmer_process_of "$line")
[ "$(farmer_water_of "$line")" = 0 ] || fail "the water-less twin has water: $line"
[ "$(energy_of "$line")" = "$((19200 - 640 * PROCESS_C))" ] \
    || fail "the water-less twin's FE is not 19200 - 640 per process tick: $line"
STATE=$(ctl block "$FTC_X" 103 "$FTA_TILE_Z" | jq -r '.state // empty')
echo "  water-less twin's disc tile: $STATE"
case "$STATE" in
    *"minecraft:dirt"*) ;;
    *) fail "the water-less farmer tilled without water (the hasWater gate): $STATE" ;;
esac
echo "  the tilling farmer tilled and watered its tile; the toggle-off and water-less twins left theirs dirt"

echo "== the farmers' trample and moisture listeners: a tilling disc keeps its farmland =="
# Deviation 28's remaining half: the tilling toggle also turns on upstream's
# FarmlandTrampleEvent cancellation and its FarmlandLoseMoistureEvent handler
# (`FarmerComponent`: `tilling && blockMap.containsDirtAt(pos)`, the moisture one
# paying 50 mB of water). The trample event is given no level, so the farmer's tick
# publishes its disc into the listener cache; the moisture host is read-only, so the
# listener queues the 50 mB and the next farmer tick pays it. A: tilling on + 4,000 mB
# of water. B: tilling off + the same water (its trample goes through: the
# differential). C: tilling on, no water (a loss cannot be paid: the differential).
FSTA_X=480; FSTA_Y=104; FSTA_Z=200
FSTB_X=492
FSTC_X=504
FST_TILE_Z=$((FSTA_Z + 2))
# Teleport first: the console tp loads the chunks the fill/setblock commands then write.
ctl command "tp @s $((FSTA_X + 1)).5 105 $((FSTA_Z + 3)).5" >/dev/null
ctl wait 10
ctl command "fill 468 100 192 520 110 208 minecraft:air" >/dev/null
ctl command "fill 470 103 194 518 103 206 minecraft:netherrack" >/dev/null
for FX in "$FSTA_X" "$FSTB_X" "$FSTC_X"; do
    ctl command "fill $((FX - 1)) 104 $((FSTA_Z - 2)) $((FX + 1)) 104 $FSTA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "fill $((FX - 1)) 103 $((FSTA_Z - 2)) $((FX + 1)) 103 $FSTA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "fill $((FX - 1)) 102 $((FSTA_Z - 2)) $((FX + 1)) 102 $FSTA_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
    ctl command "fill $((FX - 1)) 101 $((FSTA_Z - 2)) $((FX + 1)) 101 $FSTA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "setblock $FX $FSTA_Y $FSTA_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
    ctl command "setblock $FX 103 $FST_TILE_Z minecraft:farmland[moisture=7]" >/dev/null
done
ctl wait 20
for FX in "$FSTA_X" "$FSTB_X" "$FSTC_X"; do
    line=$(info "$FX" "$FSTA_Y" "$FSTA_Z")
    echo "  formed listener farmer $FX: $line"
    [ "$(farmer_formed_of "$line")" = yes ] || fail "the listener farmer at $FX did not form over its disc: $line"
done
say "extended_industrialization farmertill $FSTA_X $FSTA_Y $FSTA_Z on"
REPLY=$(wait_chat "Farmer tilling set to on.")
echo "  farmertill A: $REPLY"
[ "$REPLY" = "Farmer tilling set to on." ] || fail "the tilling toggle was not set on A: $REPLY"
say "extended_industrialization farmertill $FSTC_X $FSTA_Y $FSTA_Z on"
REPLY=$(wait_chat "Farmer tilling set to on.")
echo "  farmertill C: $REPLY"
[ "$REPLY" = "Farmer tilling set to on." ] || fail "the tilling toggle was not set on C: $REPLY"
say "extended_industrialization fluid 4000 $FSTA_X $FSTA_Y $FSTA_Z water"
REPLY=$(wait_chat "Inserted 4000 mB of minecraft:water into tank 0.")
echo "  water A: $REPLY"
[ "$REPLY" = "Inserted 4000 mB of minecraft:water into tank 0." ] || fail "A's water tank did not take 4,000 mB: $REPLY"
say "extended_industrialization fluid 4000 $FSTB_X $FSTA_Y $FSTA_Z water"
REPLY=$(wait_chat "Inserted 4000 mB of minecraft:water into tank 0.")
echo "  water B: $REPLY"
[ "$REPLY" = "Inserted 4000 mB of minecraft:water into tank 0." ] || fail "B's water tank did not take 4,000 mB: $REPLY"
for FX in "$FSTA_X" "$FSTB_X" "$FSTC_X"; do
    say "extended_industrialization energy 32000 $FX $FSTA_Y $FSTA_Z"
    REPLY=$(wait_chat "Energy set to 32000 FE.")
    [ "$REPLY" = "Energy set to 32000 FE." ] || fail "the listener farmer at $FX did not take 32,000 FE: $REPLY"
done
ctl wait 5
line=$(info "$FSTA_X" "$FSTA_Y" "$FSTA_Z")
[ "$(farmer_tilling_of "$line")" = on ] || fail "A's tilling toggle does not read back: $line"
line=$(info "$FSTC_X" "$FSTA_Y" "$FSTA_Z")
[ "$(farmer_tilling_of "$line")" = on ] || fail "C's tilling toggle does not read back: $line"
# The trample: fall two blocks onto each tile (distance 2 clears vanilla's chance). A's
# listener keeps the farmland, B's toggle-off twin lets it become dirt.
ctl command "tp @s $((FSTA_X)).5 106 $((FST_TILE_Z)).5" >/dev/null
ctl wait 10
ctl command "tp @s $((FSTB_X)).5 106 $((FST_TILE_Z)).5" >/dev/null
ctl wait 10
STATE_A=$(ctl block "$FSTA_X" 103 "$FST_TILE_Z" | jq -r '.state // empty')
STATE_B=$(ctl block "$FSTB_X" 103 "$FST_TILE_Z" | jq -r '.state // empty')
echo "  trampled tiles: tilling-on $STATE_A / tilling-off $STATE_B"
case "$STATE_A" in
    *"minecraft:farmland"*) KEPT=1 ;;
    *) KEPT=0 ;;
esac
if [ "$SELFTEST" = trample ]; then
    [ "$KEPT" = 0 ] \
        || fail "SELFTEST: the tilling farmer kept its farmland through the trample, so the assertion is alive (selftest: must fail)"
fi
[ "$KEPT" = 1 ] || fail "the tilling farmer's farmland was trampled to '$STATE_A'"
case "$STATE_A" in
    *"moisture=7"*) ;;
    *) fail "the tilling farmer's kept tile lost its moisture: $STATE_A" ;;
esac
case "$STATE_B" in
    *"minecraft:dirt"*) ;;
    *) fail "the toggle-off twin's farmland was not trampled: $STATE_B" ;;
esac
# The drying loss: random ticks make the farmland lose moisture. A's listener cancels
# each loss and queues 50 mB (paid on the next farmer tick), so its tile stays at 7 and
# its tank falls in exact 50 mB steps; C (no water) cannot pay and dries.
ctl command "weather clear 1000000" >/dev/null
ctl command "gamerule random_tick_speed 1000" >/dev/null
ctl wait 40
ctl command "gamerule random_tick_speed 0" >/dev/null
ctl wait 5
line=$(info "$FSTA_X" "$FSTA_Y" "$FSTA_Z")
WATER_A=$(farmer_water_of "$line")
echo "  after the drying window, A: $line"
[ "$WATER_A" -lt 4000 ] || fail "no moisture loss was paid: the listener never fired: $line"
[ $(( (4000 - WATER_A) % 50 )) -eq 0 ] \
    || fail "the moisture debit is not whole 50 mB steps (4000 -> $WATER_A): $line"
STATE_A=$(ctl block "$FSTA_X" 103 "$FST_TILE_Z" | jq -r '.state // empty')
echo "  A's tile after the drying window: $STATE_A"
case "$STATE_A" in
    *"minecraft:farmland"*"moisture=7"*) ;;
    *) fail "the tilling farmer's tile dried past its moisture listener: $STATE_A" ;;
esac
line=$(info "$FSTC_X" "$FSTA_Y" "$FSTA_Z")
echo "  after the drying window, C: $line"
STATE_C=$(ctl block "$FSTC_X" 103 "$FST_TILE_Z" | jq -r '.state // empty')
echo "  C's tile after the drying window: $STATE_C"
case "$STATE_C" in
    *"moisture=7"*) fail "the water-less twin kept its moisture: $STATE_C" ;;
esac
# The forced restore: a setblock to moisture 0 skips the event, so the hydrating task
# waters it back to 7 for exactly 50 mB; the water-less twin stays 0. The drying window
# has drained the buffer (640 FE per tick), and the hydrating task runs on paid ticks
# only, so the buffer is refilled first.
say "extended_industrialization energy 32000 $FSTA_X $FSTA_Y $FSTA_Z"
REPLY=$(wait_chat "Energy set to 32000 FE.")
echo "  restore energy: $REPLY"
[ "$REPLY" = "Energy set to 32000 FE." ] || fail "A's buffer did not take 32,000 FE before the restore: $REPLY"
say "extended_industrialization energy 32000 $FSTC_X $FSTA_Y $FSTA_Z"
REPLY=$(wait_chat "Energy set to 32000 FE.")
[ "$REPLY" = "Energy set to 32000 FE." ] || fail "C's buffer did not take 32,000 FE before the restore: $REPLY"
line=$(info "$FSTA_X" "$FSTA_Y" "$FSTA_Z")
WATER_BEFORE=$(farmer_water_of "$line")
ctl command "setblock $FSTA_X 103 $FST_TILE_Z minecraft:farmland[moisture=0]" >/dev/null
ctl command "setblock $FSTC_X 103 $FST_TILE_Z minecraft:farmland[moisture=0]" >/dev/null
ctl wait 5
line=$(info "$FSTA_X" "$FSTA_Y" "$FSTA_Z")
WATER_AFTER=$(farmer_water_of "$line")
echo "  restore: water $WATER_BEFORE -> $WATER_AFTER"
[ "$WATER_AFTER" = "$((WATER_BEFORE - 50))" ] \
    || fail "the restore did not cost exactly 50 mB (water $WATER_BEFORE -> $WATER_AFTER): $line"
STATE_A=$(ctl block "$FSTA_X" 103 "$FST_TILE_Z" | jq -r '.state // empty')
case "$STATE_A" in
    *"moisture=7"*) ;;
    *) fail "the hydrating task did not restore the forced dry tile: $STATE_A" ;;
esac
line=$(info "$FSTC_X" "$FSTA_Y" "$FSTA_Z")
[ "$(farmer_water_of "$line")" = 0 ] || fail "the water-less twin gained water: $line"
STATE_C=$(ctl block "$FSTC_X" 103 "$FST_TILE_Z" | jq -r '.state // empty')
case "$STATE_C" in
    *"moisture=0"*) ;;
    *) fail "the water-less twin watered its tile: $STATE_C" ;;
esac
echo "  the tilling farmer kept its trampled tile, paid its drying losses in 50 mB steps and restored a forced dry tile for exactly 50 mB; the toggle-off twin was trampled and the water-less twin dried"

echo "== the farmer's growing-plant harvest: a kelp column of 2+ is taken whole =="
# Deviation 29's harvest family (this slice): GrowingPlantHarvestable matches any
# GrowingPlantBlock growing UP (the 26.3 census: kelp, kelp_plant, twisting_vines,
# twisting_vines_plant), scans at most 27 blocks up from the tile's crop cell,
# harvests only a column of 2+ blocks (top-down), rolls each block's loot on its own,
# and leaves each harvested block as its fluid's legacy block (water under kelp).
# Tile A carries a two-high kelp column in water; tile B a one-high control.
FGP_X=420; FGP_Y=104; FGP_Z=200
FGA_X=$((FGP_X - 4)); FGA_Z=$FGP_Z
FGB_X=$((FGP_X - 3)); FGB_Z=$((FGP_Z - 4))
# Teleport first: the console tp loads the chunks the fill/setblock commands then write.
ctl command "tp @s $((FGP_X + 1)).5 105 $((FGP_Z + 3)).5" >/dev/null
ctl wait 10
ctl command "fill 410 100 190 430 110 210 minecraft:air" >/dev/null
ctl command "fill 414 103 194 426 103 206 minecraft:dirt" >/dev/null
ctl command "fill $((FGP_X - 1)) 104 $((FGP_Z - 2)) $((FGP_X + 1)) 104 $FGP_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FGP_X - 1)) 103 $((FGP_Z - 2)) $((FGP_X + 1)) 103 $FGP_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FGP_X - 1)) 102 $((FGP_Z - 2)) $((FGP_X + 1)) 102 $FGP_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
ctl command "fill $((FGP_X - 1)) 101 $((FGP_Z - 2)) $((FGP_X + 1)) 101 $FGP_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "setblock $FGP_X $FGP_Y $FGP_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
ctl command "setblock $FGA_X 104 $FGA_Z minecraft:water" >/dev/null
ctl command "setblock $FGA_X 105 $FGA_Z minecraft:water" >/dev/null
ctl command "setblock $FGA_X 106 $FGA_Z minecraft:water" >/dev/null
# A kelp column is body blocks below and the growing head on top (kelp_plant, ..., kelp).
ctl command "setblock $FGA_X 104 $FGA_Z minecraft:kelp_plant" >/dev/null
ctl command "setblock $FGA_X 105 $FGA_Z minecraft:kelp" >/dev/null
ctl command "setblock $FGB_X 104 $FGB_Z minecraft:water" >/dev/null
ctl command "setblock $FGB_X 104 $FGB_Z minecraft:kelp" >/dev/null
ctl wait 20
line=$(info "$FGP_X" "$FGP_Y" "$FGP_Z")
echo "  formed kelp farmer: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the kelp farmer did not form: $line"
A_BOT=$(ctl block "$FGA_X" 104 "$FGA_Z" | jq -r '.name // .block // empty')
A_TOP=$(ctl block "$FGA_X" 105 "$FGA_Z" | jq -r '.name // .block // empty')
B_ONE=$(ctl block "$FGB_X" 104 "$FGB_Z" | jq -r '.name // .block // empty')
echo "  the columns: two-high $A_BOT/$A_TOP, one-high $B_ONE"
[ "$A_BOT" = minecraft:kelp_plant ] && [ "$A_TOP" = minecraft:kelp ] \
    || fail "the two-high kelp column did not stand ($A_BOT/$A_TOP)"
[ "$B_ONE" = minecraft:kelp ] || fail "the one-high kelp control did not stand ($B_ONE)"
# No FE: the farmer runs nothing and both columns stand (the payment control).
ctl wait 40
line=$(info "$FGP_X" "$FGP_Y" "$FGP_Z")
echo "  without FE: $line"
[ "$(farmer_process_of "$line")" = 0 ] || fail "an unpowered farmer banked process ticks: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "an unpowered farmer harvested into slot 2: $line"
A_BOT=$(ctl block "$FGA_X" 104 "$FGA_Z" | jq -r '.name // .block // empty')
[ "$A_BOT" = minecraft:kelp_plant ] || fail "the unpowered farmer harvested the kelp column ($A_BOT)"
# One paid harvest interval: the column is taken whole for its two per-block drops.
say "extended_industrialization energy 32000 $FGP_X $FGP_Y $FGP_Z"
REPLY=$(wait_chat "Energy set to 32000 FE.")
[ "$REPLY" = "Energy set to 32000 FE." ] || fail "the kelp farmer's buffer did not take 32,000 FE: $REPLY"
KELP=
for _ in $(seq 1 40); do
    line=$(info "$FGP_X" "$FGP_Y" "$FGP_Z")
    KELP=$(slot_of "$line" 2)
    [ "$KELP" = "minecraft:kelp x2" ] && break
    ctl wait 5 >/dev/null
done
A_BOT=$(ctl block "$FGA_X" 104 "$FGA_Z" | jq -r '.name // .block // empty')
A_TOP=$(ctl block "$FGA_X" 105 "$FGA_Z" | jq -r '.name // .block // empty')
B_ONE=$(ctl block "$FGB_X" 104 "$FGB_Z" | jq -r '.name // .block // empty')
echo "  after the harvest interval: column $A_BOT/$A_TOP, control $B_ONE, slot 2 $KELP"
if [ "$SELFTEST" = growingplant ]; then
    # The flipped assertion: it says the farmer left the column standing, which the run disproves.
    [ "$A_BOT" = minecraft:kelp_plant ] \
        || fail "SELFTEST: the farmer harvested the two-high kelp column, so the assertion is alive (selftest: must fail)"
fi
[ "$A_BOT" = minecraft:water ] \
    || fail "the harvested column's bottom is '$A_BOT', not the water its fluid leaves"
[ "$A_TOP" = minecraft:water ] \
    || fail "the harvested column's top is '$A_TOP', not water"
[ "$B_ONE" = minecraft:kelp ] || fail "the one-high kelp control was harvested ($B_ONE)"
[ "$KELP" = "minecraft:kelp x2" ] \
    || fail "the two-block column did not drop 2 kelp, one per block (slot 2 '$KELP'): $line"
PROCESS=$(farmer_process_of "$line")
[ "$(energy_of "$line")" = "$((32000 - 640 * PROCESS))" ] \
    || fail "the kelp farmer's FE is not 32000 - 640 per process tick: $line"
# The drops leave through the container capability, as a hopper would take them.
put_slot "$FGP_X" "$FGP_Y" "$FGP_Z" 2 minecraft:air
ctl wait 6
line=$(info "$FGP_X" "$FGP_Y" "$FGP_Z")
[ "$(slot_of "$line" 2)" = empty ] || fail "the kelp did not leave through the container: $line"
echo "  the two-high column was taken whole into water with 2 kelp out; the one-high control stayed standing"

echo "== the farmer's tree harvest: a 2+ log trunk and its canopy are taken whole =="
# Deviation 29's last harvest family (this slice): TreeHarvestable matches a tile whose
# tree was recorded from a TreeGrowthEvent. The pin has no such event, so the port reads
# the tree off the world instead: a sapling at the tile (taken with the tree) or a trunk
# log, a trunk of 2+ logs above it, and every leaf reachable from the trunk. Tile A: a
# sapling under three logs (its sapling drops deterministically). Tile B: the one-log
# control (no tree, stays standing). Tile C: a grown trunk at the cell with four logs and
# a five-block canopy.
FT_X=460; FT_Y=104; FT_Z=200
FTA_X=$((FT_X - 4)); FTA_Z=$((FT_Z - 1))
FTB_X=$((FT_X - 3)); FTB_Z=$((FT_Z - 1))
FTC_X=$((FT_X - 2)); FTC_Z=$((FT_Z - 1))
ctl command "tp @s $((FT_X + 1)).5 105 $((FT_Z + 3)).5" >/dev/null
ctl wait 10
ctl command "fill 450 100 190 470 110 210 minecraft:air" >/dev/null
ctl command "fill 454 103 194 466 103 206 minecraft:dirt" >/dev/null
ctl command "fill $((FT_X - 1)) 104 $((FT_Z - 2)) $((FT_X + 1)) 104 $FT_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FT_X - 1)) 103 $((FT_Z - 2)) $((FT_X + 1)) 103 $FT_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FT_X - 1)) 102 $((FT_Z - 2)) $((FT_X + 1)) 102 $FT_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
ctl command "fill $((FT_X - 1)) 101 $((FT_Z - 2)) $((FT_X + 1)) 101 $FT_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "setblock $FT_X $FT_Y $FT_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
# Tile A: the farmer's own sapling under a three-log trunk.
ctl command "setblock $FTA_X 104 $FTA_Z minecraft:oak_sapling" >/dev/null
ctl command "setblock $FTA_X 105 $FTA_Z minecraft:oak_log" >/dev/null
ctl command "setblock $FTA_X 106 $FTA_Z minecraft:oak_log" >/dev/null
ctl command "setblock $FTA_X 107 $FTA_Z minecraft:oak_log" >/dev/null
# Tile B: the control, one log over a sapling (not a tree).
ctl command "setblock $FTB_X 104 $FTB_Z minecraft:oak_sapling" >/dev/null
ctl command "setblock $FTB_X 105 $FTB_Z minecraft:oak_log" >/dev/null
# Tile C: a grown trunk at the cell, four logs and a persistent canopy.
ctl command "setblock $FTC_X 104 $FTC_Z minecraft:oak_log" >/dev/null
ctl command "setblock $FTC_X 105 $FTC_Z minecraft:oak_log" >/dev/null
ctl command "setblock $FTC_X 106 $FTC_Z minecraft:oak_log" >/dev/null
ctl command "setblock $FTC_X 107 $FTC_Z minecraft:oak_log" >/dev/null
ctl command "setblock $FTC_X 108 $FTC_Z minecraft:oak_leaves[persistent=true]" >/dev/null
ctl command "setblock $((FTC_X + 1)) 108 $FTC_Z minecraft:oak_leaves[persistent=true]" >/dev/null
ctl command "setblock $((FTC_X - 1)) 108 $FTC_Z minecraft:oak_leaves[persistent=true]" >/dev/null
ctl command "setblock $FTC_X 108 $((FTC_Z + 1)) minecraft:oak_leaves[persistent=true]" >/dev/null
ctl command "setblock $FTC_X 108 $((FTC_Z - 1)) minecraft:oak_leaves[persistent=true]" >/dev/null
ctl wait 20
line=$(info "$FT_X" "$FT_Y" "$FT_Z")
echo "  formed tree farmer: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the tree farmer did not form: $line"
A_CELL=$(ctl block "$FTA_X" 104 "$FTA_Z" | jq -r '.name // .block // empty')
B_CELL=$(ctl block "$FTB_X" 104 "$FTB_Z" | jq -r '.name // .block // empty')
C_CELL=$(ctl block "$FTC_X" 104 "$FTC_Z" | jq -r '.name // .block // empty')
echo "  the tiles: sapling $A_CELL, one-log control $B_CELL, grown trunk $C_CELL"
[ "$A_CELL" = minecraft:oak_sapling ] || fail "tile A's sapling did not stand ($A_CELL)"
[ "$B_CELL" = minecraft:oak_sapling ] || fail "tile B's sapling did not stand ($B_CELL)"
[ "$C_CELL" = minecraft:oak_log ] || fail "tile C's trunk did not stand ($C_CELL)"
# No FE: the farmer runs nothing and every tile stands (the payment control).
ctl wait 40
line=$(info "$FT_X" "$FT_Y" "$FT_Z")
echo "  without FE: $line"
[ "$(farmer_process_of "$line")" = 0 ] || fail "an unpowered farmer banked process ticks: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "an unpowered farmer harvested into slot 2: $line"
A_CELL=$(ctl block "$FTA_X" 104 "$FTA_Z" | jq -r '.name // .block // empty')
[ "$A_CELL" = minecraft:oak_sapling ] || fail "the unpowered farmer harvested the sapling ($A_CELL)"
# One paid harvest interval: both trees are taken, the one-log control is not.
say "extended_industrialization energy 32000 $FT_X $FT_Y $FT_Z"
REPLY=$(wait_chat "Energy set to 32000 FE.")
[ "$REPLY" = "Energy set to 32000 FE." ] || fail "the tree farmer's buffer did not take 32,000 FE: $REPLY"
LOGS=
for _ in $(seq 1 40); do
    line=$(info "$FT_X" "$FT_Y" "$FT_Z")
    LOGS=$(slot_of "$line" 2)
    [ "$LOGS" = "minecraft:oak_log x7" ] && break
    ctl wait 5 >/dev/null
done
A_CELL=$(ctl block "$FTA_X" 104 "$FTA_Z" | jq -r '.name // .block // empty')
B_CELL=$(ctl block "$FTB_X" 104 "$FTB_Z" | jq -r '.name // .block // empty')
B_LOG=$(ctl block "$FTB_X" 105 "$FTB_Z" | jq -r '.name // .block // empty')
C_CELL=$(ctl block "$FTC_X" 104 "$FTC_Z" | jq -r '.name // .block // empty')
C_LEAF=$(ctl block "$FTC_X" 108 "$FTC_Z" | jq -r '.name // .block // empty')
SLOT3=$(slot_of "$line" 3)
echo "  after the harvest interval: sapling tile $A_CELL, control $B_CELL/$B_LOG, trunk tile $C_CELL, canopy $C_LEAF, slots 2=$LOGS 3=$SLOT3"
if [ "$SELFTEST" = tree ]; then
    # The flipped assertion: it says the farmer left the tree's origin standing, which the run disproves.
    [ "$A_CELL" = minecraft:oak_sapling ] \
        || fail "SELFTEST: the farmer harvested the tree's origin, so the assertion is alive (selftest: must fail)"
fi
[ "$A_CELL" = minecraft:air ] || fail "the tree's sapling tile was not harvested ($A_CELL)"
[ "$C_CELL" = minecraft:air ] || fail "the grown trunk at the tile was not harvested ($C_CELL)"
[ "$B_CELL" = minecraft:oak_sapling ] || fail "the one-log control's sapling was harvested ($B_CELL)"
[ "$B_LOG" = minecraft:oak_log ] || fail "the one-log control's log was harvested ($B_LOG)"
[ "$C_LEAF" = minecraft:air ] || fail "the canopy leaf was not harvested ($C_LEAF)"
[ "$LOGS" = "minecraft:oak_log x7" ] \
    || fail "the two trees did not drop 7 oak logs, 3 + 4 (slot 2 '$LOGS'): $line"
case "$SLOT3" in
    minecraft:oak_sapling*) ;;
    *) fail "the harvested sapling is not in slot 3 ('$SLOT3'): $line" ;;
esac
PROCESS=$(farmer_process_of "$line")
[ "$(energy_of "$line")" = "$((32000 - 640 * PROCESS))" ] \
    || fail "the tree farmer's FE is not 32000 - 640 per process tick: $line"
# The drops leave through the container capability, as a hopper would take them.
put_slot "$FT_X" "$FT_Y" "$FT_Z" 2 minecraft:air
ctl wait 6
line=$(info "$FT_X" "$FT_Y" "$FT_Z")
[ "$(slot_of "$line" 2)" = empty ] || fail "the oak logs did not leave through the container: $line"
echo "  both trees were taken with 7 oak logs and a sapling out; the one-log control stayed standing"

echo "== the electric farmer's fertilizing task: one npk charge bone-meals a growing crop =="
# Deviation 28's fertilizing half (this slice): FertilizingFarmerTask scans the
# fluid inputs for a fertilizer (the jar's potency data map: npk 30 mB a charge,
# one grow every 10 process ticks), bone-meals one growing crop per charge and
# saves its tick rate and remaining charges. Exactly 6,400 FE pays 10 ticks: the
# charge is taken on the first paid tick and grows the crop on the 10th. A is fed
# 500 mB of npk fertilizer; B is its fertilizer-less twin (the differential).
FEA_X=270; FEA_Y=104; FEA_Z=200
FEB_X=282
FEA_TILE_X=$FEA_X; FEA_TILE_Z=$((FEA_Z + 2))
FEB_TILE_X=$FEB_X; FEB_TILE_Z=$((FEA_Z + 2))
ctl command "fill 260 100 192 292 110 208 minecraft:air" >/dev/null
ctl command "fill 265 103 194 287 103 204 minecraft:dirt" >/dev/null
for FX in "$FEA_X" "$FEB_X"; do
    ctl command "fill $((FX - 1)) 104 $((FEA_Z - 2)) $((FX + 1)) 104 $FEA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "fill $((FX - 1)) 103 $((FEA_Z - 2)) $((FX + 1)) 103 $FEA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "fill $((FX - 1)) 102 $((FEA_Z - 2)) $((FX + 1)) 102 $FEA_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
    ctl command "fill $((FX - 1)) 101 $((FEA_Z - 2)) $((FX + 1)) 101 $FEA_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "setblock $FX $FEA_Y $FEA_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
done
ctl command "setblock $FEA_TILE_X 103 $FEA_TILE_Z minecraft:farmland[moisture=7]" >/dev/null
ctl command "setblock $FEB_TILE_X 103 $FEB_TILE_Z minecraft:farmland[moisture=7]" >/dev/null
ctl command "setblock $FEA_TILE_X 104 $FEA_TILE_Z minecraft:wheat[age=0]" >/dev/null
ctl command "setblock $FEB_TILE_X 104 $FEB_TILE_Z minecraft:wheat[age=0]" >/dev/null
ctl command "tp @s $((FEA_X + 1)).5 104 $((FEA_Z + 3)).5" >/dev/null
ctl wait 20
line=$(info "$FEA_X" "$FEA_Y" "$FEA_Z")
echo "  formed fertilizing farmer: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the fertilizing farmer did not form with a farmland disc tile: $line"
say "extended_industrialization fluid 500 $FEA_X $FEA_Y $FEA_Z npk_fertilizer"
REPLY=$(wait_chat "Inserted 500 mB of extended_industrialization:npk_fertilizer into tank 1.")
echo "  fertilizer: $REPLY"
[ "$REPLY" = "Inserted 500 mB of extended_industrialization:npk_fertilizer into tank 1." ] \
    || fail "the farmer's fertilizer tank did not take 500 mB: $REPLY"
say "extended_industrialization energy 6400 $FEA_X $FEA_Y $FEA_Z"
REPLY=$(wait_chat "Energy set to 6400 FE.")
echo "  energy A: $REPLY"
[ "$REPLY" = "Energy set to 6400 FE." ] || fail "the fertilizing farmer's buffer did not take 6,400 FE: $REPLY"
say "extended_industrialization energy 6400 $FEB_X $FEA_Y $FEA_Z"
REPLY=$(wait_chat "Energy set to 6400 FE.")
echo "  energy B: $REPLY"
[ "$REPLY" = "Energy set to 6400 FE." ] || fail "the twin's buffer did not take 6,400 FE: $REPLY"
for _ in $(seq 1 40); do
    line=$(info "$FEA_X" "$FEA_Y" "$FEA_Z")
    [ "$(energy_of "$line")" = 0 ] && break
    ctl wait 5 >/dev/null
done
for _ in $(seq 1 40); do
    line=$(info "$FEB_X" "$FEA_Y" "$FEA_Z")
    [ "$(energy_of "$line")" = 0 ] && break
    ctl wait 5 >/dev/null
done
line=$(info "$FEA_X" "$FEA_Y" "$FEA_Z")
echo "  fertilized farmer: $line"
PROCESS_A=$(farmer_process_of "$line")
[ "$PROCESS_A" = 10 ] || fail "the fertilized farmer did not run exactly its 10 paid ticks: $line"
[ "$(farmer_fertilizer_of "$line")" = 470 ] \
    || fail "one npk charge (30 mB) was not spent: $line"
STATE=$(ctl block "$FEA_TILE_X" 104 "$FEA_TILE_Z" | jq -r '.state // empty')
echo "  fertilized wheat tile: $STATE"
AGEA=$(sed -nE 's/.*age=([0-9]+).*/\1/p' <<<"$STATE")
AGEA=${AGEA:-0}
if [ "$SELFTEST" = fertilize ]; then
    [ "$AGEA" = 0 ] \
        || fail "SELFTEST: the fertilized wheat grew to age $AGEA on one npk charge, so the assertion is alive (selftest: must fail)"
fi
[ "$AGEA" -gt 0 ] || fail "the fertilized wheat did not grow (age $AGEA): $STATE"
line=$(info "$FEB_X" "$FEA_Y" "$FEA_Z")
echo "  fertilizer-less twin: $line"
[ "$(farmer_fertilizer_of "$line")" = 0 ] || fail "the twin has fertilizer: $line"
[ "$(farmer_process_of "$line")" = 10 ] || fail "the twin did not run its 10 paid ticks: $line"
STATE=$(ctl block "$FEB_TILE_X" 104 "$FEB_TILE_Z" | jq -r '.state // empty')
echo "  twin wheat tile: $STATE"
AGEB=$(sed -nE 's/.*age=([0-9]+).*/\1/p' <<<"$STATE")
AGEB=${AGEB:-0}
[ "$AGEB" = 0 ] || fail "the fertilizer-less twin grew its wheat: $STATE"
echo "  one npk charge grew the wheat tile (parsed fertilizer 500 -> 470 mB) while the fertilizer-less twin left its crop at age 0"

echo "== the electric farmer's enchantment module: the looting module surcharges and raises the drops =="
# Deviation 29's enchantment half (this slice): the looting module is fitted
# through the farmerenchant harness command (upstream's GUI slot right-click).
# At the LV tier its data-map fallback is level 1 for 32 EU a tick: one paid
# tick costs 96 EU (960 FE) instead of 64, and the harvest tool it enchants
# carries looting + fortune, whose looting bonus rolls per drop stack. C is the
# module farmer, D its module-less twin (the differential: exactly 2 a column).
FCF_X=310; FCF_Y=104; FCF_Z=200
FDF_X=322
FCF_COLX=$((FCF_X + 3)); FCF_COLZ=$((FCF_Z + 2))
FDF_COLX=$((FDF_X + 3)); FDF_COLZ=$((FCF_Z + 2))
ctl command "fill 300 100 192 332 110 208 minecraft:air" >/dev/null
ctl command "fill 305 103 194 327 103 204 minecraft:dirt" >/dev/null
for FX in "$FCF_X" "$FDF_X"; do
    ctl command "fill $((FX - 1)) 104 $((FCF_Z - 2)) $((FX + 1)) 104 $FCF_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "fill $((FX - 1)) 103 $((FCF_Z - 2)) $((FX + 1)) 103 $FCF_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "fill $((FX - 1)) 102 $((FCF_Z - 2)) $((FX + 1)) 102 $FCF_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
    ctl command "fill $((FX - 1)) 101 $((FCF_Z - 2)) $((FX + 1)) 101 $FCF_Z extended_industrialization:steel_machine_casing" >/dev/null
    ctl command "setblock $FX $FCF_Y $FCF_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
done
ctl command "setblock $((FCF_COLX + 1)) 103 $FCF_COLZ minecraft:water" >/dev/null
ctl command "setblock $((FDF_COLX + 1)) 103 $FDF_COLZ minecraft:water" >/dev/null
ctl command "tp @s $((FCF_X + 1)).5 104 $((FCF_Z + 3)).5" >/dev/null
ctl wait 20
line=$(info "$FCF_X" "$FCF_Y" "$FCF_Z")
echo "  formed module farmer: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the module farmer did not form: $line"
[ "$(farmer_enchant_of "$line")" = "none:0" ] || fail "a fresh farmer reads an enchantment module: $line"
say "extended_industrialization farmerenchant $FCF_X $FCF_Y $FCF_Z looting_module"
REPLY=$(wait_chat "Farmer enchantment module set to extended_industrialization:looting_module (level 1, 32 EU a tick).")
echo "  farmerenchant: $REPLY"
[ "$REPLY" = "Farmer enchantment module set to extended_industrialization:looting_module (level 1, 32 EU a tick)." ] \
    || fail "the farmer's enchantment module was not fitted: $REPLY"
line=$(info "$FCF_X" "$FCF_Y" "$FCF_Z")
echo "  module farmer: $line"
[ "$(farmer_enchant_of "$line")" = "extended_industrialization:looting_module:1" ] \
    || fail "the farmer's enchantment module does not read back: $line"
# The surcharge, exact: with the buffer at 0 one paid tick costs 96 EU (960 FE)
# on the module farmer and 64 EU (640 FE) on its twin; each banks one process tick.
P0=$(farmer_process_of "$(info "$FCF_X" "$FCF_Y" "$FCF_Z")")
say "extended_industrialization energy 960 $FCF_X $FCF_Y $FCF_Z"
REPLY=$(wait_chat "Energy set to 960 FE.")
for _ in $(seq 1 20); do
    line=$(info "$FCF_X" "$FCF_Y" "$FCF_Z")
    [ "$(energy_of "$line")" = 0 ] && break
    ctl wait 2 >/dev/null
done
P1=$(farmer_process_of "$line")
[ "$P1" = "$((P0 + 1))" ] \
    || fail "960 FE did not buy exactly one 96-EU module tick (process $P0 -> $P1): $line"
P0=$(farmer_process_of "$(info "$FDF_X" "$FCF_Y" "$FCF_Z")")
say "extended_industrialization energy 640 $FDF_X $FCF_Y $FCF_Z"
REPLY=$(wait_chat "Energy set to 640 FE.")
for _ in $(seq 1 20); do
    line=$(info "$FDF_X" "$FCF_Y" "$FCF_Z")
    [ "$(energy_of "$line")" = 0 ] && break
    ctl wait 2 >/dev/null
done
P1=$(farmer_process_of "$line")
[ "$P1" = "$((P0 + 1))" ] \
    || fail "640 FE did not buy exactly one 64-EU plain tick (process $P0 -> $P1): $line"
# The drops: eight harvests per farmer. Each two-block sugar cane column drops
# one per block (its loot table carries no fortune), and the module's looting
# bonus rolls 0..1 per stack, so the module total is above the plain 16 while
# the plain twin is exactly 2 a column.
MODULE_TOTAL=0
MODULE_READS=""
PLAIN_TOTAL=0
PLAIN_READS=""
for _ in $(seq 1 8); do
    for pair in "C:$FCF_X:$FCF_COLX:$FCF_COLZ" "D:$FDF_X:$FDF_COLX:$FDF_COLZ"; do
        name=${pair%%:*}; rest=${pair#*:}
        FX=${rest%%:*}; rest=${rest#*:}
        COLX=${rest%%:*}; COLZ=${rest#*:}
        ctl command "setblock $COLX 104 $COLZ minecraft:sugar_cane" >/dev/null
        ctl command "setblock $COLX 105 $COLZ minecraft:sugar_cane" >/dev/null
        say "extended_industrialization energy 32000 $FX $FCF_Y $FCF_Z"
        REPLY=$(wait_chat "Energy set to 32000 FE.")
        HAD=0
        for _ in $(seq 1 40); do
            line=$(info "$FX" "$FCF_Y" "$FCF_Z")
            SLOT=$(slot_of "$line" 2)
            if [ "$SLOT" != empty ]; then
                N=${SLOT##* x}
                if [ "$name" = C ]; then
                    MODULE_TOTAL=$((MODULE_TOTAL + N)); MODULE_READS="$MODULE_READS $N"
                else
                    PLAIN_TOTAL=$((PLAIN_TOTAL + N)); PLAIN_READS="$PLAIN_READS $N"
                fi
                put_slot "$FX" "$FCF_Y" "$FCF_Z" 2 minecraft:air
                HAD=1
                break
            fi
            ctl wait 5 >/dev/null
        done
        [ "$HAD" = 1 ] || fail "the $name farmer harvested nothing: $line"
    done
done
echo "  module farmer harvests:$MODULE_READS (total $MODULE_TOTAL)"
echo "  plain farmer harvests:$PLAIN_READS (total $PLAIN_TOTAL)"
[ "$PLAIN_TOTAL" = 16 ] || fail "the module-less twin did not harvest exactly 2 a column: $PLAIN_READS"
if [ "$SELFTEST" = farmerenchant ]; then
    [ "$MODULE_TOTAL" = 16 ] \
        || fail "SELFTEST: the looting module raised eight harvests to $MODULE_TOTAL from the plain 16, so the assertion is alive (selftest: must fail)"
fi
[ "$MODULE_TOTAL" -gt 16 ] \
    || fail "the looting module did not raise the harvest total ($MODULE_TOTAL over eight columns):$MODULE_READS"
echo "  the looting module cost 96 EU a tick and raised eight two-block harvests to $MODULE_TOTAL while the module-less twin stayed at exactly 2 a column"

echo "== the steam farmer: a mis-shaped control spends and harvests nothing until it forms =="
SFX=20; SFY=104; SFZ=18
NOTSTEAM=extended_industrialization:steam_farmer
ctl tp "$SFX.5" "$SFY" "$((SFZ + 3)).5" >/dev/null
ctl wait 10
ctl command "fill 15 103 12 25 103 23 minecraft:dirt" >/dev/null
ctl command "fill 19 104 16 21 104 18 extended_industrialization:bronze_plated_bricks" >/dev/null
ctl command "fill 19 103 16 21 103 18 extended_industrialization:bronze_plated_bricks" >/dev/null
ctl command "fill 19 102 16 21 102 18 extended_industrialization:bronze_machine_casing_pipe" >/dev/null
ctl command "fill 19 101 16 21 101 18 extended_industrialization:bronze_plated_bricks" >/dev/null
# The mis-shape: the pipe layer's centre block (template (0,-2,1), world (0,-2,-1)) is missing.
ctl command "setblock 20 102 17 minecraft:air" >/dev/null
ctl command "setblock $SFX $SFY $SFZ $NOTSTEAM[facing=south]" >/dev/null
ctl wait 8
got=$(ctl block "$SFX" "$SFY" "$SFZ" | jq -r '.name // .block // empty')
echo "  block($SFX,$SFY,$SFZ) = $got"
[ "$got" = "$NOTSTEAM" ] || fail "expected $NOTSTEAM at $SFX,$SFY,$SFZ, got '$got'"
SFCROPX=23; SFCROPZ=15
ctl command "setblock $((SFCROPX + 1)) $((SFY - 1)) $SFCROPZ minecraft:water" >/dev/null
ctl command "setblock $SFCROPX $SFY $SFCROPZ minecraft:sugar_cane" >/dev/null
ctl command "setblock $SFCROPX 105 $SFCROPZ minecraft:sugar_cane" >/dev/null
ctl wait 6
say "extended_industrialization fluid 1280 $SFX $SFY $SFZ steam"
REPLY=$(wait_chat "Inserted 1280 mB of extended_industrialization:steam into tank 0.")
echo "  fluid steam: $REPLY"
[ "$REPLY" = "Inserted 1280 mB of extended_industrialization:steam into tank 0." ] \
    || fail "the steam farmer's steam tank did not take 1,280 mB: $REPLY"
line=$(info "$SFX" "$SFY" "$SFZ")
echo "  mis-shaped steam farmer: $line"
[ "$(farmer_formed_of "$line")" = no ] || fail "a farmer missing a pipe block formed: $line"
[ "$(steam_of "$line")" = 1280 ] || fail "the mis-shaped steam farmer's tank does not hold 1,280 mB: $line"
# The steam farmer's planting mode is fixed to AS_NEEDED (canChoosePlantingMode false).
[ "$(farmer_planting_of "$line")" = as_needed ] \
    || fail "the steam farmer's planting mode is not as_needed: $line"
say "extended_industrialization farmerplanting $SFX $SFY $SFZ alternating_lines"
REPLY=$(wait_chat "That farmer is a steam tier; its planting mode is fixed to as_needed.")
echo "  farmerplanting on the steam farmer: $REPLY"
[ "$REPLY" = "That farmer is a steam tier; its planting mode is fixed to as_needed." ] \
    || fail "the steam farmer accepted a planting mode change: $REPLY"
ctl wait 45
line=$(info "$SFX" "$SFY" "$SFZ")
echo "  mis-shaped steam farmer after 45 ticks: $line"
[ "$(farmer_formed_of "$line")" = no ] || fail "the mis-shaped steam farmer formed in 45 ticks: $line"
[ "$(steam_of "$line")" = 1280 ] || fail "the mis-shaped steam farmer spent steam: $line"
[ "$(farmer_process_of "$line")" = 0 ] || fail "the mis-shaped steam farmer banked process ticks: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "the mis-shaped steam farmer harvested sugar cane: $line"
CROP=$(ctl block "$SFCROPX" "$SFY" "$SFCROPZ" | jq -r '.name // .block // empty')
echo "  control sugar cane cell: $CROP"
[ "$CROP" = "minecraft:sugar_cane" ] || fail "the mis-shaped farmer harvested the control sugar cane ($CROP): $line"
echo "  the mis-shaped control spent nothing, banked nothing and harvested nothing"
# Complete the shape: the same tank now pays for exactly one harvesting interval (32 x 40).
ctl command "setblock 20 102 17 extended_industrialization:bronze_machine_casing_pipe" >/dev/null
ctl wait 8
line=$(info "$SFX" "$SFY" "$SFZ")
echo "  completed steam farmer: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the completed steam shape did not form: $line"
STEAM_HARVESTED=0
for _ in $(seq 1 40); do
    line=$(info "$SFX" "$SFY" "$SFZ")
    if [ "$(slot_of "$line" 2)" = "minecraft:sugar_cane x2" ]; then
        STEAM_HARVESTED=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the steam harvest run: $line"
[ "$STEAM_HARVESTED" = 1 ] || fail "the steam farmer harvested no sugar cane in one 40-tick interval: $line"
[ "$(steam_of "$line")" = 0 ] \
    || fail "the steam harvest did not spend exactly 1,280 mB of steam (32 mB/t x 40): $line"
CROP=$(ctl block "$SFCROPX" "$SFY" "$SFCROPZ" | jq -r '.name // .block // empty')
echo "  harvested steam-farmer sugar cane cell: $CROP"
[ "$CROP" = "minecraft:air" ] || fail "the steam-harvested sugar cane still stands ($CROP): $line"
echo "  one cycle's steam spent to 0 and 2 sugar cane out (parsed steam 1280 -> 0, slot 2 = minecraft:sugar_cane x2)"
put_slot "$SFX" "$SFY" "$SFZ" 2 minecraft:air
ctl wait 6
line=$(info "$SFX" "$SFY" "$SFZ")
echo "  steam farmer after the product was taken out: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "the steam-harvested sugar cane did not leave through the container: $line"
echo "  the steam-harvested product left through the container capability"

echo "== the farmers' item auto-extract: the output slots leave into the neighbour on the output face =="
# The coverage row's remaining not-ported farmer family (deviations 27-30's auto-extract):
# MIInventory.autoExtractItems pushes the item output slots into the neighbour on the saved
# output face every tick, beside the tasks (the extractors' and waste collectors' fluid
# push, slice 53). The farmer had no output face before this slice: fmOut is the saved word
# and farmerout is the harness surface (MI's wrench is not carried).
FO_X=760; FO_Y=104; FO_Z=200
FO_CZ=$((FO_Z + 1))          # south of the controller: outside the south-facing tower
FO_TWIN_X=790
ctl command "tp @s $((FO_X + 1)).5 105 $((FO_Z + 3)).5" >/dev/null
ctl wait 10
ctl command "fill 745 98 190 805 112 212 minecraft:air" >/dev/null
ctl command "fill $((FO_X - 6)) 103 $((FO_Z - 6)) $((FO_X + 6)) 103 $((FO_Z + 6)) minecraft:dirt" >/dev/null
ctl command "fill $((FO_X - 1)) 104 $((FO_Z - 2)) $((FO_X + 1)) 104 $FO_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FO_X - 1)) 103 $((FO_Z - 2)) $((FO_X + 1)) 103 $FO_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FO_X - 1)) 102 $((FO_Z - 2)) $((FO_X + 1)) 102 $FO_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
ctl command "fill $((FO_X - 1)) 101 $((FO_Z - 2)) $((FO_X + 1)) 101 $FO_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "setblock $FO_X $FO_Y $FO_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
ctl command "setblock $FO_X $FO_Y $FO_CZ extended_industrialization:large_configurable_chest" >/dev/null
ctl wait 20
line=$(info "$FO_X" "$FO_Y" "$FO_Z")
echo "  formed auto-extract farmer: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the auto-extract farmer did not form: $line"
[ "$(harvester_output_of "$line")" = north ] || fail "a fresh farmer's output face is not north: $line"
say "extended_industrialization farmerout $FO_X $FO_Y $FO_Z south"
REPLY=$(wait_chat "Farmer output face set to south.")
echo "  farmerout: $REPLY"
[ "$REPLY" = "Farmer output face set to south." ] \
    || fail "the farmer's output face was not set: $REPLY"
line=$(info "$FO_X" "$FO_Y" "$FO_Z")
echo "  farmer with its output neighbour: $line"
[ "$(harvester_output_of "$line")" = south ] \
    || fail "the farmer does not read its output face: $line"
# A full output slot pushes into the chest on the next tick: no energy is needed, the push
# sits beside the tasks (the extractor's shape).
put_slot "$FO_X" "$FO_Y" "$FO_Z" 2 minecraft:oak_sapling 64
FO_MOVED=0; chestline=
for _ in $(seq 1 30); do
    line=$(info "$FO_X" "$FO_Y" "$FO_Z")
    chestline=$(info "$FO_X" "$FO_Y" "$FO_CZ")
    if [ "$(slot_of "$line" 2)" = empty ] \
        && [ "$(chest_slot_of "$chestline" 0)" = "minecraft:oak_sapling x64" ]; then
        FO_MOVED=1
        break
    fi
    ctl wait 5 >/dev/null
done
echo "  farmer after the push: $line"
echo "  output neighbour: $chestline"
if [ "$SELFTEST" = farmerout ]; then
    # The inverted assertion: it says the farmer never pushed, which the run disproves.
    [ "$FO_MOVED" = 0 ] \
        || fail "SELFTEST: the farmer auto-extracted its output into the chest on its output face, so the assertion is alive (selftest: must fail)"
fi
[ "$FO_MOVED" = 1 ] \
    || fail "the farmer's output did not leave into its output neighbour: $line / $chestline"
[ "$(slot_of "$line" 3)" = empty ] || fail "the push disturbed the empty second output: $line"
echo "  the full output slot left the farmer into the chest with no take command"
# The differential: the same full output slot on a farmer with no neighbour keeps it.
ctl command "fill $((FO_TWIN_X - 6)) 103 $((FO_Z - 6)) $((FO_TWIN_X + 6)) 103 $((FO_Z + 6)) minecraft:dirt" >/dev/null
ctl command "fill $((FO_TWIN_X - 1)) 104 $((FO_Z - 2)) $((FO_TWIN_X + 1)) 104 $FO_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FO_TWIN_X - 1)) 103 $((FO_Z - 2)) $((FO_TWIN_X + 1)) 103 $FO_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FO_TWIN_X - 1)) 102 $((FO_Z - 2)) $((FO_TWIN_X + 1)) 102 $FO_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
ctl command "fill $((FO_TWIN_X - 1)) 101 $((FO_Z - 2)) $((FO_TWIN_X + 1)) 101 $FO_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "setblock $FO_TWIN_X $FO_Y $FO_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
ctl wait 20
tline=$(info "$FO_TWIN_X" "$FO_Y" "$FO_Z")
echo "  no-neighbour twin: $tline"
[ "$(farmer_formed_of "$tline")" = yes ] || fail "the no-neighbour twin did not form: $tline"
put_slot "$FO_TWIN_X" "$FO_Y" "$FO_Z" 2 minecraft:oak_sapling 64
ctl wait 20
tline=$(info "$FO_TWIN_X" "$FO_Y" "$FO_Z")
echo "  no-neighbour twin after 20 ticks: $tline"
[ "$(slot_of "$tline" 2)" = "minecraft:oak_sapling x64" ] \
    || fail "the no-neighbour farmer lost its product: $tline"
echo "  the no-neighbour twin kept its 64 saplings"

echo "== the farmers' GUI output-face / adjustable-capacity surface =="
# Slice 66: the GUI surface (fmOut face cycling + fmCap{i} adjusted capacity) on the
# same controller. The east-face assertion here is the brief's concrete leg: a chest on
# the east face receives the pushed output, the no-neighbour twin keeps its product, a
# farmer facing stone keeps its slots, and a lowered slot capacity caps an itemput.
FO_EAST_X=$((FO_X + 1))
ctl command "setblock $FO_X $FO_Y $FO_CZ minecraft:air" >/dev/null
ctl command "setblock $FO_EAST_X $FO_Y $FO_Z extended_industrialization:large_configurable_chest" >/dev/null
ctl wait 10
say "extended_industrialization farmerout $FO_X $FO_Y $FO_Z east"
REPLY=$(wait_chat "Farmer output face set to east.")
echo "  farmerout east: $REPLY"
[ "$REPLY" = "Farmer output face set to east." ] || fail "the east output face was not set: $REPLY"
put_slot "$FO_X" "$FO_Y" "$FO_Z" 2 minecraft:oak_sapling 64
FO_EAST_MOVED=0; eastline=
for _ in $(seq 1 30); do
    line=$(info "$FO_X" "$FO_Y" "$FO_Z")
    eastline=$(info "$FO_EAST_X" "$FO_Y" "$FO_Z")
    if [ "$(slot_of "$line" 2)" = empty ] \
        && [ "$(chest_slot_of "$eastline" 0)" = "minecraft:oak_sapling x64" ]; then
        FO_EAST_MOVED=1
        break
    fi
    ctl wait 5 >/dev/null
done
echo "  farmer after the east-face push: $line"
echo "  east-face chest: $eastline"
if [ "$SELFTEST" = farmerout ]; then
    [ "$FO_EAST_MOVED" = 0 ] \
        || fail "SELFTEST: the farmer pushed its output east into the chest, so the assertion is alive (selftest: must fail)"
fi
[ "$FO_EAST_MOVED" = 1 ] \
    || fail "the east-face push did not move the saplings into the chest: $line / $eastline"
echo "  the east-face chest took all 64 saplings"
# The no-neighbour twin (already holding 64 saplings in slot 2) pointed at stone keeps them.
ctl command "setblock $((FO_TWIN_X + 1)) $FO_Y $FO_Z minecraft:stone" >/dev/null
say "extended_industrialization farmerout $FO_TWIN_X $FO_Y $FO_Z east"
REPLY=$(wait_chat "Farmer output face set to east.")
[ "$REPLY" = "Farmer output face set to east." ] || fail "the twin's east face was not set: $REPLY"
ctl wait 15
tline=$(info "$FO_TWIN_X" "$FO_Y" "$FO_Z")
echo "  non-container output face twin: $tline"
[ "$(slot_of "$tline" 2)" = "minecraft:oak_sapling x64" ] \
    || fail "the farmer pointing at stone lost its output: $tline"
echo "  a farmer whose output face points at a non-container keeps its slots"
# Adjustable capacity: default cap 64, stepped by the GUI (proven offscreen below) and
# set deterministically here; can_place_item enforces it on an itemput capability insert.
line=$(info "$FO_X" "$FO_Y" "$FO_Z")
case "$line" in *"caps [64, 64, 64, 64]"*) ;; *) fail "fresh farmer caps are not 64 each: $line" ;; esac
say "extended_industrialization farmerslotcap $FO_X $FO_Y $FO_Z 0 8"
REPLY=$(wait_chat "Farmer slot 0 capacity set to 8.")
echo "  farmerslotcap: $REPLY"
[ "$REPLY" = "Farmer slot 0 capacity set to 8." ] || fail "the farmer's slot cap was not set: $REPLY"
ctl wait 4
say "extended_industrialization itemput 8 $FO_X $FO_Y $FO_Z west oak_sapling"
REPLY=$(wait_chat "Inserted 8 of minecraft:oak_sapling through the west face.")
echo "  itemput into the capped slot: $REPLY"
[ "$REPLY" = "Inserted 8 of minecraft:oak_sapling through the west face." ] \
    || fail "the first 8-item insert did not land in the cap-8 slot: $REPLY"
ctl wait 4
line=$(info "$FO_X" "$FO_Y" "$FO_Z")
echo "  capped farmer after its first 8-item insert: $line"
case "$line" in *"caps [8, 64, 64, 64]"*) ;; *) fail "the saved cap did not read back: $line" ;; esac
[ "$(slot_of "$line" 0)" = "minecraft:oak_sapling x8" ] \
    || fail "slot 0 did not take exactly 8: $line"
# At the adjusted capacity the slot refuses the next insert: the same stack lands in
# slot 1 while slot 0 keeps its 8 (the chest's closed-slot admission shape, slice 17).
say "extended_industrialization itemput 8 $FO_X $FO_Y $FO_Z west oak_sapling"
REPLY=$(wait_chat "Inserted 8 of minecraft:oak_sapling through the west face.")
echo "  second itemput at the capped slot: $REPLY"
[ "$REPLY" = "Inserted 8 of minecraft:oak_sapling through the west face." ] \
    || fail "the insert past the cap did not land in slot 1: $REPLY"
ctl wait 4
line=$(info "$FO_X" "$FO_Y" "$FO_Z")
echo "  capped farmer after its second 8-item insert: $line"
[ "$(slot_of "$line" 0)" = "minecraft:oak_sapling x8" ] \
    || fail "slot 0 took a stack past its adjusted capacity: $line"
[ "$(slot_of "$line" 1)" = "minecraft:oak_sapling x8" ] \
    || fail "the insert past the cap did not land in slot 1: $line"
echo "  the adjusted capacity refused slot 0 at 8 and the next insert went to slot 1"
# Differential: the same 16-item insert on the twin's default 64-cap slot 0 takes all 16.
say "extended_industrialization itemput 16 $FO_TWIN_X $FO_Y $FO_Z west oak_sapling"
REPLY=$(wait_chat "Inserted 16 of minecraft:oak_sapling through the west face.")
echo "  itemput into the default-cap twin: $REPLY"
[ "$REPLY" = "Inserted 16 of minecraft:oak_sapling through the west face." ] \
    || fail "the default 64-cap slot did not take all 16: $REPLY"
ctl wait 4
tline=$(info "$FO_TWIN_X" "$FO_Y" "$FO_Z")
echo "  default-cap twin after the 16-item insert: $tline"
[ "$(slot_of "$tline" 0)" = "minecraft:oak_sapling x16" ] \
    || fail "the default-cap slot did not take all 16: $tline"
echo "  the GUI's adjusted capacity stopped slot 0 at 8 where a default slot took all 16"

echo "== the large furnace family: the documented shapes form and run one batch cycle each =="
# Each shape is three 3x3 layers over the controller (template x -1..1, z 0..2; facing
# south the world is x-1..x+1, z-2..z). The steam furnace's fire-clay layer sits below the
# bronze controller layer (its centre-back hollow), the electric furnace's coil layer
# between heatproof layers, the macerators' plated-brick layers roofed (ends full, middle
# hollow). One batch cycle: inputs and outputs multiplied by the batch the inputs and
# output room allow, at 75% of the recipe EU.
ctl command "gamerule random_tick_speed 0" >/dev/null
ctl command "fill 30 102 10 50 107 24 minecraft:air" >/dev/null
ctl wait 6
# -- the steam furnace: a mis-shaped control smelts nothing until it forms --
LSF=extended_industrialization:large_steam_furnace
LSFX=34; LSFY=104; LSFZ=14
ctl tp "$LSFX.5" "$LSFY" "$((LSFZ + 3)).5" >/dev/null
ctl wait 8
ctl command "fill 33 103 12 35 103 14 extended_industrialization:fire_clay_bricks" >/dev/null
ctl command "fill 33 104 12 35 104 14 extended_industrialization:bronze_plated_bricks" >/dev/null
ctl command "setblock 34 104 13 minecraft:air" >/dev/null
ctl command "fill 33 105 12 35 105 14 extended_industrialization:bronze_plated_bricks" >/dev/null
# The mis-shape: one fire-clay corner (template (1,-1,2)) is missing.
ctl command "setblock 35 103 12 minecraft:air" >/dev/null
ctl command "setblock $LSFX $LSFY $LSFZ $LSF[facing=south]" >/dev/null
ctl wait 8
got=$(ctl block "$LSFX" "$LSFY" "$LSFZ" | jq -r '.name // .block // empty')
echo "  block($LSFX,$LSFY,$LSFZ) = $got"
[ "$got" = "$LSF" ] || fail "expected $LSF at $LSFX,$LSFY,$LSFZ, got '$got'"
put_slot "$LSFX" "$LSFY" "$LSFZ" 0 minecraft:cobblestone 8
say "extended_industrialization fluid 2400 $LSFX $LSFY $LSFZ steam"
REPLY=$(wait_chat "Inserted 2400 mB of extended_industrialization:steam into tank 0.")
echo "  fluid steam: $REPLY"
[ "$REPLY" = "Inserted 2400 mB of extended_industrialization:steam into tank 0." ] \
    || fail "the steam furnace's steam tank did not take 2,400 mB: $REPLY"
line=$(info "$LSFX" "$LSFY" "$LSFZ")
echo "  mis-shaped steam furnace: $line"
[ "$(farmer_formed_of "$line")" = no ] || fail "a steam furnace missing a fire-clay block formed: $line"
[ "$(steam_of "$line")" = 2400 ] || fail "the mis-shaped steam furnace's tank does not hold 2,400 mB: $line"
ctl wait 45
line=$(info "$LSFX" "$LSFY" "$LSFZ")
echo "  mis-shaped steam furnace after 45 ticks: $line"
[ "$(farmer_formed_of "$line")" = no ] || fail "the mis-shaped steam furnace formed in 45 ticks: $line"
[ "$(steam_of "$line")" = 2400 ] || fail "the mis-shaped steam furnace spent steam: $line"
[ "$(slot_of "$line" 0)" = "minecraft:cobblestone x8" ] || fail "the mis-shaped steam furnace took inputs: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "the mis-shaped steam furnace smelted cobblestone: $line"
echo "  the mis-shaped control spent nothing and smelted nothing"
# Complete the shape: one batch of 8 (400 EU x 8 x 75% = 2,400 mB) smelts 8 cobblestone.
ctl command "setblock 35 103 12 extended_industrialization:fire_clay_bricks" >/dev/null
ctl wait 8
line=$(info "$LSFX" "$LSFY" "$LSFZ")
echo "  completed steam furnace: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the completed steam-furnace shape did not form: $line"
[ "$(batch_shape_of "$line")" = 0 ] || fail "the steam furnace matched the wrong shape: $line"
LSF_DONE=0
for _ in $(seq 1 80); do
    line=$(info "$LSFX" "$LSFY" "$LSFZ")
    if [ "$(slot_of "$line" 2)" = "minecraft:stone x8" ]; then
        LSF_DONE=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the steam-furnace batch: $line"
if [ "$SELFTEST" = large_furnace ]; then
    [ "$LSF_DONE" = 0 ] \
        || fail "SELFTEST: the steam furnace smelted 8 cobblestone for exactly 2400 mB of steam, so the assertion is alive"
fi
[ "$LSF_DONE" = 1 ] || fail "the steam furnace smelted no batch of 8 cobblestone: $line"
[ "$(batch_of "$line")" = 8 ] || fail "the steam furnace's batch is not 8: $line"
[ "$(steam_of "$line")" = 0 ] \
    || fail "the steam-furnace batch did not spend exactly 2,400 mB of steam: $line"
[ "$(slot_of "$line" 0)" = empty ] || fail "the batch inputs were not consumed: $line"
echo "  one batch cycle's steam spent to 0 and 8 stone out (parsed steam 2400 -> 0, batch 8, slot 2 = minecraft:stone x8)"
put_slot "$LSFX" "$LSFY" "$LSFZ" 2 minecraft:air
ctl wait 6
line=$(info "$LSFX" "$LSFY" "$LSFZ")
echo "  steam furnace after the product was taken out: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "the smelted stone did not leave through the container: $line"
echo "  the smelted product left through the container capability"
# -- the electric furnace: cupronickel batch 6, then the kanthal shape --
LEF=extended_industrialization:large_electric_furnace
LEFX=40; LEFY=104; LEFZ=14
ctl tp "$LEFX.5" "$LEFY" "$((LEFZ + 3)).5" >/dev/null
ctl wait 8
ctl command "fill 39 104 12 41 104 14 extended_industrialization:heatproof_machine_casing" >/dev/null
ctl command "fill 39 105 12 41 105 14 extended_industrialization:cupronickel_coil" >/dev/null
ctl command "setblock 40 105 13 minecraft:air" >/dev/null
ctl command "fill 39 106 12 41 106 14 extended_industrialization:heatproof_machine_casing" >/dev/null
ctl command "setblock $LEFX $LEFY $LEFZ $LEF[facing=south]" >/dev/null
ctl wait 8
got=$(ctl block "$LEFX" "$LEFY" "$LEFZ" | jq -r '.name // .block // empty')
echo "  block($LEFX,$LEFY,$LEFZ) = $got"
[ "$got" = "$LEF" ] || fail "expected $LEF at $LEFX,$LEFY,$LEFZ, got '$got'"
put_slot "$LEFX" "$LEFY" "$LEFZ" 0 minecraft:cobblestone 6
say "extended_industrialization energy 18000 $LEFX $LEFY $LEFZ"
REPLY=$(wait_chat "Energy set to 18000 FE.")
echo "  energy: $REPLY"
line=$(info "$LEFX" "$LEFY" "$LEFZ")
echo "  formed electric furnace: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the documented electric-furnace shape did not form: $line"
[ "$(batch_shape_of "$line")" = 0 ] || fail "the cupronickel shape did not match index 0: $line"
LEF_DONE=0
for _ in $(seq 1 60); do
    line=$(info "$LEFX" "$LEFY" "$LEFZ")
    if [ "$(slot_of "$line" 2)" = "minecraft:stone x6" ]; then
        LEF_DONE=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the electric-furnace batch: $line"
[ "$LEF_DONE" = 1 ] || fail "the electric furnace smelted no batch of 6 cobblestone: $line"
[ "$(batch_of "$line")" = 6 ] || fail "the electric furnace's batch is not 6: $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the electric-furnace batch did not spend exactly 18,000 FE: $line"
[ "$(slot_of "$line" 0)" = empty ] || fail "the batch inputs were not consumed: $line"
echo "  one batch cycle's FE spent to 0 and 6 stone out (parsed FE 18000 -> 0, batch 6)"
put_slot "$LEFX" "$LEFY" "$LEFZ" 2 minecraft:air
ctl wait 6
# Rebuild the coil layer in kanthal: the shape index becomes 1 and 8 cobblestone batch
# for 400 EU x 8 x 75% = 2,400 EU = 24,000 FE.
ctl command "fill 39 105 12 41 105 14 extended_industrialization:kanthal_coil" >/dev/null
ctl command "setblock 40 105 13 minecraft:air" >/dev/null
put_slot "$LEFX" "$LEFY" "$LEFZ" 0 minecraft:cobblestone 8
say "extended_industrialization energy 24000 $LEFX $LEFY $LEFZ"
REPLY=$(wait_chat "Energy set to 24000 FE.")
echo "  energy: $REPLY"
line=$(info "$LEFX" "$LEFY" "$LEFZ")
echo "  kanthal electric furnace: $line"
[ "$(batch_shape_of "$line")" = 1 ] || fail "the kanthal shape did not match index 1: $line"
LEF_DONE=0
for _ in $(seq 1 60); do
    line=$(info "$LEFX" "$LEFY" "$LEFZ")
    if [ "$(slot_of "$line" 2)" = "minecraft:stone x8" ]; then
        LEF_DONE=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the kanthal batch: $line"
[ "$LEF_DONE" = 1 ] || fail "the kanthal electric furnace smelted no batch of 8 cobblestone: $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the kanthal batch did not spend exactly 24,000 FE: $line"
echo "  the kanthal tier formed at shape 1 and spent exactly one batch cycle's FE to 0"
# -- the electric macerator: 16 stone for exactly 24,000 FE --
LEM=extended_industrialization:large_electric_macerator
LEMX=46; LEMY=104; LEMZ=14
ctl tp "$LEMX.5" "$LEMY" "$((LEMZ + 3)).5" >/dev/null
ctl wait 8
ctl command "fill 45 103 12 47 103 14 extended_industrialization:steel_plated_bricks" >/dev/null
ctl command "fill 45 104 12 47 104 14 extended_industrialization:steel_plated_bricks" >/dev/null
ctl command "setblock 46 104 13 minecraft:air" >/dev/null
ctl command "fill 45 105 12 47 105 14 extended_industrialization:steel_plated_bricks" >/dev/null
ctl command "setblock $LEMX $LEMY $LEMZ $LEM[facing=south]" >/dev/null
ctl wait 8
got=$(ctl block "$LEMX" "$LEMY" "$LEMZ" | jq -r '.name // .block // empty')
echo "  block($LEMX,$LEMY,$LEMZ) = $got"
[ "$got" = "$LEM" ] || fail "expected $LEM at $LEMX,$LEMY,$LEMZ, got '$got'"
put_slot "$LEMX" "$LEMY" "$LEMZ" 0 minecraft:stone 16
say "extended_industrialization energy 24000 $LEMX $LEMY $LEMZ"
REPLY=$(wait_chat "Energy set to 24000 FE.")
echo "  energy: $REPLY"
line=$(info "$LEMX" "$LEMY" "$LEMZ")
echo "  formed electric macerator: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the documented electric-macerator shape did not form: $line"
LEM_DONE=0
for _ in $(seq 1 80); do
    line=$(info "$LEMX" "$LEMY" "$LEMZ")
    if [ "$(slot_of "$line" 2)" = "minecraft:cobblestone x16" ]; then
        LEM_DONE=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the electric-macerator batch: $line"
[ "$LEM_DONE" = 1 ] || fail "the electric macerator macerated no batch of 16 stone: $line"
[ "$(batch_of "$line")" = 16 ] || fail "the electric macerator's batch is not 16: $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the electric-macerator batch did not spend exactly 24,000 FE (2,400 EU): $line"
[ "$(slot_of "$line" 0)" = empty ] || fail "the macerator inputs were not consumed: $line"
echo "  one batch cycle's FE spent to 0 and 16 cobblestone out (parsed FE 24000 -> 0, batch 16)"
put_slot "$LEMX" "$LEMY" "$LEMZ" 2 minecraft:air
ctl wait 6
line=$(info "$LEMX" "$LEMY" "$LEMZ")
[ "$(slot_of "$line" 2)" = empty ] || fail "the macerated cobblestone did not leave through the container: $line"
echo "  the macerated product left through the container capability"
# -- the steam macerator: 8 stone for exactly 1,200 mB of steam --
LSM=extended_industrialization:large_steam_macerator
LSMX=34; LSMY=104; LSMZ=22
ctl tp "$LSMX.5" "$LSMY" "$((LSMZ + 3)).5" >/dev/null
ctl wait 8
ctl command "fill 33 103 20 35 103 22 extended_industrialization:bronze_plated_bricks" >/dev/null
ctl command "fill 33 104 20 35 104 22 extended_industrialization:bronze_plated_bricks" >/dev/null
ctl command "setblock 34 104 21 minecraft:air" >/dev/null
ctl command "fill 33 105 20 35 105 22 extended_industrialization:bronze_plated_bricks" >/dev/null
ctl command "setblock $LSMX $LSMY $LSMZ $LSM[facing=south]" >/dev/null
ctl wait 8
got=$(ctl block "$LSMX" "$LSMY" "$LSMZ" | jq -r '.name // .block // empty')
echo "  block($LSMX,$LSMY,$LSMZ) = $got"
[ "$got" = "$LSM" ] || fail "expected $LSM at $LSMX,$LSMY,$LSMZ, got '$got'"
put_slot "$LSMX" "$LSMY" "$LSMZ" 0 minecraft:stone 8
say "extended_industrialization fluid 1200 $LSMX $LSMY $LSMZ steam"
REPLY=$(wait_chat "Inserted 1200 mB of extended_industrialization:steam into tank 0.")
echo "  fluid steam: $REPLY"
line=$(info "$LSMX" "$LSMY" "$LSMZ")
echo "  formed steam macerator: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the documented steam-macerator shape did not form: $line"
LSM_DONE=0
for _ in $(seq 1 80); do
    line=$(info "$LSMX" "$LSMY" "$LSMZ")
    if [ "$(slot_of "$line" 2)" = "minecraft:cobblestone x8" ]; then
        LSM_DONE=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the steam-macerator batch: $line"
[ "$LSM_DONE" = 1 ] || fail "the steam macerator macerated no batch of 8 stone: $line"
[ "$(batch_of "$line")" = 8 ] || fail "the steam macerator's batch is not 8: $line"
[ "$(steam_of "$line")" = 0 ] \
    || fail "the steam-macerator batch did not spend exactly 1,200 mB of steam: $line"
echo "  one batch cycle's steam spent to 0 and 8 cobblestone out (parsed steam 1200 -> 0, batch 8)"

echo "== the processing array: the documented shape forms and runs the placed machine's recipe =="
# The array's smallest registered shape (depth 3, machine cap 8): three 3x3 layers over
# the controller (template x -1..1, y -1..1, z 0..2; facing south the world is x-1..x+1,
# z-2..z) — clean stainless casing, a pipe casing down the centre column behind the
# controller, and glass at the middle row's sides. The machine in its slot (slot 4) sets
# the recipe type and the batch cap: one electric canning machine batches one canning run
# (200 EU x 1 x processingArrayEU 1.0 = 2,000 FE) at exactly one cycle's FE.
ctl command "fill 51 103 12 53 103 14 extended_industrialization:clean_stainless_steel_machine_casing" >/dev/null
ctl command "fill 51 105 12 53 105 14 extended_industrialization:clean_stainless_steel_machine_casing" >/dev/null
ctl command "fill 51 104 12 51 104 14 minecraft:glass" >/dev/null
ctl command "fill 53 104 12 53 104 14 minecraft:glass" >/dev/null
ctl command "setblock 52 104 13 extended_industrialization:stainless_steel_machine_casing_pipe" >/dev/null
ctl command "setblock 52 104 12 extended_industrialization:stainless_steel_machine_casing_pipe" >/dev/null
# The mis-shape: one top casing corner (template (1,1,2)) is missing.
ctl command "setblock 53 105 12 minecraft:air" >/dev/null
PA=extended_industrialization:processing_array
PAX=52; PAY=104; PAZ=14
ctl tp "$PAX.5" "$PAY" "$((PAZ + 3)).5" >/dev/null
ctl wait 8
ctl command "setblock $PAX $PAY $PAZ $PA[facing=south]" >/dev/null
ctl wait 8
got=$(ctl block "$PAX" "$PAY" "$PAZ" | jq -r '.name // .block // empty')
echo "  block($PAX,$PAY,$PAZ) = $got"
[ "$got" = "$PA" ] || fail "expected $PA at $PAX,$PAY,$PAZ, got '$got'"
put_slot "$PAX" "$PAY" "$PAZ" 4 extended_industrialization:electric_canning_machine 1
put_slot "$PAX" "$PAY" "$PAZ" 0 minecraft:glass_bottle 1
say "extended_industrialization fluid 350 $PAX $PAY $PAZ water"
REPLY=$(wait_chat "Inserted 350 mB of minecraft:water into tank 0.")
echo "  fluid water: $REPLY"
[ "$REPLY" = "Inserted 350 mB of minecraft:water into tank 0." ] \
    || fail "the array's input tank did not take 350 mB of water: $REPLY"
say "extended_industrialization energy 2000 $PAX $PAY $PAZ"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
line=$(info "$PAX" "$PAY" "$PAZ")
echo "  mis-shaped processing array: $line"
[ "$(farmer_formed_of "$line")" = no ] || fail "a processing array missing a casing block formed: $line"
[ "$(slot_of "$line" 4)" = "extended_industrialization:electric_canning_machine x1" ] \
    || fail "the placed canning machine does not stand in the array's machine slot: $line"
ctl wait 45
line=$(info "$PAX" "$PAY" "$PAZ")
echo "  mis-shaped processing array after 45 ticks: $line"
[ "$(farmer_formed_of "$line")" = no ] || fail "the mis-shaped array formed in 45 ticks: $line"
[ "$(energy_of "$line")" = 2000 ] || fail "the mis-shaped array spent FE: $line"
[ "$(in_mb "$line")" = 350 ] || fail "the mis-shaped array took fluid: $line"
[ "$(slot_of "$line" 0)" = "minecraft:glass_bottle x1" ] || fail "the mis-shaped array took inputs: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "the mis-shaped array ran a recipe: $line"
echo "  the mis-shaped control spent nothing, took nothing and ran nothing"
# Complete the shape: the documented (small) shape forms, and the one placed canning
# machine runs one filling batch on exactly one cycle's FE.
ctl command "setblock 53 105 12 extended_industrialization:clean_stainless_steel_machine_casing" >/dev/null
ctl wait 8
line=$(info "$PAX" "$PAY" "$PAZ")
echo "  completed processing array: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the completed processing-array shape did not form: $line"
[ "$(batch_shape_of "$line")" = 0 ] || fail "the processing array matched the wrong shape: $line"
PA_DONE=0
for _ in $(seq 1 80); do
    line=$(info "$PAX" "$PAY" "$PAZ")
    if [ "$(slot_of "$line" 2)" = "minecraft:potion(minecraft:water) x1" ]; then
        PA_DONE=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the processing-array batch: $line"
if [ "$SELFTEST" = processing_array ]; then
    [ "$PA_DONE" = 0 ] \
        || fail "SELFTEST: the processing array filled one glass bottle from 350 mB of water for exactly 2000 FE, so the assertion is alive"
fi
[ "$PA_DONE" = 1 ] || fail "the processing array ran no canning batch: $line"
[ "$(batch_of "$line")" = 1 ] || fail "the processing array's batch is not 1 (one placed machine): $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the processing-array batch did not spend exactly 2,000 FE: $line"
[ "$(in_mb "$line")" = "" ] || fail "the batch did not take its 350 mB of water: $line"
[ "$(slot_of "$line" 0)" = empty ] || fail "the batch inputs were not consumed: $line"
echo "  one batch cycle's FE spent to 0 and 1 water bottle out (parsed FE 2000 -> 0, batch 1, slot 2 = minecraft:potion(minecraft:water) x1)"
put_slot "$PAX" "$PAY" "$PAZ" 2 minecraft:air
ctl wait 6
line=$(info "$PAX" "$PAY" "$PAZ")
echo "  processing array after the product was taken out: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "the filled bottle did not leave through the container: $line"
echo "  the filled bottle left through the container capability"

echo "== the processing array: a placed brewery brews the generated row in batch (deviation 46) =="
# Same formed array, now with brewery inputs: 4 water bottles + 1 nether wart +
# exactly 1 mB of blazing essence, and two machines-or-none to tell apart.
# Control first: NO machine in slot 4 (the recipe type is null upstream), all
# inputs and 4,000 FE present — parsed inert, nothing spent or taken.
put_slot "$PAX" "$PAY" "$PAZ" 4 minecraft:air
put_water_potions "$PAX" "$PAY" "$PAZ"
put_slot "$PAX" "$PAY" "$PAZ" 1 minecraft:nether_wart
say "extended_industrialization fluid 1 $PAX $PAY $PAZ blazing_essence"
REPLY=$(wait_chat "Inserted 1 mB of extended_industrialization:blazing_essence into tank 0.")
echo "  fluid blazing essence: $REPLY"
[ "$REPLY" = "Inserted 1 mB of extended_industrialization:blazing_essence into tank 0." ] \
    || fail "the array's input tank did not take 1 mB of blazing essence: $REPLY"
say "extended_industrialization energy 4000 $PAX $PAY $PAZ"
REPLY=$(wait_chat "Energy set to 4000 FE.")
echo "  energy: $REPLY"
[ "$REPLY" = "Energy set to 4000 FE." ] \
    || fail "the array's buffer did not take 4,000 FE: $REPLY"
ctl wait 45
line=$(info "$PAX" "$PAY" "$PAZ")
echo "  empty-slot array with brewery inputs after 45 ticks: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the completed processing-array shape lost its form: $line"
[ "$(energy_of "$line")" = 4000 ] || fail "the empty-slot array spent FE with no machine placed: $line"
[ "$(essence_in_of "$line")" = 1 ] || fail "the empty-slot array took blazing essence: $line"
[ "$(slot_of "$line" 0)" = "minecraft:potion(minecraft:water) x4" ] \
    || fail "the empty-slot array took the water bottles: $line"
[ "$(slot_of "$line" 1)" = "minecraft:nether_wart x1" ] \
    || fail "the empty-slot array took the nether wart: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "the empty-slot array produced a potion: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "the empty-slot array has an active recipe: $line" ;;
esac
echo "  the empty-slot control spent nothing, took nothing and ran nothing (parsed FE 4000 intact, essence 1 intact)"
# Main run: one electric brewery in slot 4 caps the batch at one
# (getMaxMultiplier is the placed count), so the generated row costs
# 400 EU x 1 x processingArrayEU 1.0 = exactly 4,000 FE for 4 awkward potions.
put_slot "$PAX" "$PAY" "$PAZ" 4 extended_industrialization:electric_brewery 1
ctl wait 6
line=$(info "$PAX" "$PAY" "$PAZ")
echo "  array brewery run started: $line"
case "$line" in
    *"active generated:brewing|minecraft:brewing/potion_water_nether_wart"*) ;;
    *) fail "the placed brewery's generated row did not start in the array: $line" ;;
esac
[ "$(slot_of "$line" 4)" = "extended_industrialization:electric_brewery x1" ] \
    || fail "the placed brewery does not stand in the array's machine slot: $line"
[ "$(essence_in_of "$line")" = "" ] \
    || fail "the array run did not take exactly 1 mB of blazing essence at the start: $line"
[ "$(energy_of "$line")" -lt 4000 ] || fail "the array run spent no FE at the start: $line"
PA_BREW_DONE=0
for _ in $(seq 1 80); do
    line=$(info "$PAX" "$PAY" "$PAZ")
    if [ "$(slot_of "$line" 2)" = "minecraft:potion(minecraft:awkward) x4" ]; then
        PA_BREW_DONE=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the processing-array brewery batch: $line"
BREWED=$(slot_of "$line" 2)
echo "  produced: $BREWED"
if [ "$SELFTEST" = arraybatch ]; then
    [ "$BREWED" = empty ] \
        || fail "SELFTEST: the processing array brewed $BREWED for exactly 4000 FE, so the assertion is alive"
fi
[ "$PA_BREW_DONE" = 1 ] || fail "the processing array brewed no awkward potions: $line"
[ "$(batch_of "$line")" = 1 ] || fail "the array brewery batch is not 1 (one placed brewery): $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the array brewery batch did not spend exactly 4,000 FE: $line"
[ "$(essence_in_of "$line")" = "" ] \
    || fail "the array brewery batch did not spend exactly 1 mB of blazing essence: $line"
[ "$(slot_of "$line" 0)" = empty ] || fail "the 4 water bottles were not consumed in the array: $line"
[ "$(slot_of "$line" 1)" = empty ] || fail "the nether wart was not consumed in the array: $line"
echo "  one placed brewery in the array: 4 water bottles + 1 nether wart + 1 mB of essence -> 4 awkward potions in slot 2, all consumed, exactly 4,000 FE spent (parsed FE 4000 -> 0, batch 1)"
put_slot "$PAX" "$PAY" "$PAZ" 4 minecraft:air
put_slot "$PAX" "$PAY" "$PAZ" 2 minecraft:air
ctl wait 6

echo "== the processing array: a placed canning machine runs the generated canned-food row (deviation 46) =="
# Empty-slot control first: 2 tin cans + 1 apple and 2,000 FE with NO machine in
# slot 4 (the recipe type is null upstream) — parsed inert, nothing spent or taken.
put_slot "$PAX" "$PAY" "$PAZ" 0 extended_industrialization:tin_can 2
put_slot "$PAX" "$PAY" "$PAZ" 1 minecraft:apple
say "extended_industrialization energy 2000 $PAX $PAY $PAZ"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
ctl wait 45
line=$(info "$PAX" "$PAY" "$PAZ")
echo "  empty-slot array with canning inputs after 45 ticks: $line"
[ "$(energy_of "$line")" = 2000 ] || fail "the empty-slot array spent FE with canning inputs: $line"
[ "$(slot_of "$line" 0)" = "extended_industrialization:tin_can x2" ] \
    || fail "the empty-slot array took the tin cans: $line"
[ "$(slot_of "$line" 1)" = "minecraft:apple x1" ] \
    || fail "the empty-slot array took the apple: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "the empty-slot array produced canned food: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "the empty-slot array has an active recipe: $line" ;;
esac
echo "  the empty-slot control spent nothing, took nothing and ran nothing (parsed FE 2000 intact)"
# Main run: one electric canning machine caps the batch at one, so the apple row
# (2 EU x 100) costs 200 EU x 1 x processingArrayEU 1.0 = exactly 2,000 FE.
put_slot "$PAX" "$PAY" "$PAZ" 4 extended_industrialization:electric_canning_machine 1
ctl wait 6
line=$(info "$PAX" "$PAY" "$PAZ")
echo "  array canning run started: $line"
case "$line" in
    *"active generated:canned_food|minecraft:apple"*) ;;
    *) fail "the placed canning machine's generated row did not start in the array: $line" ;;
esac
[ "$(slot_of "$line" 0)" = empty ] || fail "the tin cans were not taken at the run's start: $line"
[ "$(slot_of "$line" 1)" = empty ] || fail "the apple was not taken at the run's start: $line"
PA_CAN_DONE=0
for _ in $(seq 1 80); do
    line=$(info "$PAX" "$PAY" "$PAZ")
    if [ "$(slot_of "$line" 2)" = "extended_industrialization:canned_food x2" ]; then
        PA_CAN_DONE=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the processing-array canning batch: $line"
CANNED=$(slot_of "$line" 2)
echo "  produced: $CANNED"
if [ "$SELFTEST" = arraycanning ]; then
    [ "$CANNED" = empty ] \
        || fail "SELFTEST: the processing array canned $CANNED for exactly 2000 FE, so the assertion is alive (selftest: must fail)"
fi
[ "$PA_CAN_DONE" = 1 ] || fail "the processing array canned nothing: $line"
[ "$(batch_of "$line")" = 1 ] || fail "the array canning batch is not 1 (one placed machine): $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the array canning batch did not spend exactly 2,000 FE: $line"
echo "  one placed canning machine in the array: 2 tin cans + 1 apple -> 2 canned food, both consumed, exactly 2,000 FE spent (parsed FE 2000 -> 0, batch 1)"
put_slot "$PAX" "$PAY" "$PAZ" 4 minecraft:air
put_slot "$PAX" "$PAY" "$PAZ" 2 minecraft:air
ctl wait 6

echo "== the processing array: a placed composter runs the generated compost row (deviation 46) =="
# Empty-slot control: 4 pumpkin pies and 2,000 FE with no machine placed.
put_slot "$PAX" "$PAY" "$PAZ" 0 minecraft:pumpkin_pie 4
say "extended_industrialization energy 2000 $PAX $PAY $PAZ"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
ctl wait 45
line=$(info "$PAX" "$PAY" "$PAZ")
echo "  empty-slot array with compost inputs after 45 ticks: $line"
[ "$(energy_of "$line")" = 2000 ] || fail "the empty-slot array spent FE with compost inputs: $line"
[ "$(slot_of "$line" 0)" = "minecraft:pumpkin_pie x4" ] \
    || fail "the empty-slot array took the pumpkin pies: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "the empty-slot array composted: $line"
# Main run: one electric composter, 4 pies (chance 1.0 -> 4) -> 2 bone meal at
# 2 EU x 100 = exactly 2,000 FE for batch 1.
put_slot "$PAX" "$PAY" "$PAZ" 4 extended_industrialization:electric_composter 1
ctl wait 6
line=$(info "$PAX" "$PAY" "$PAZ")
echo "  array compost run started: $line"
case "$line" in
    *"active generated:compost|minecraft:pumpkin_pie"*) ;;
    *) fail "the placed composter's generated row did not start in the array: $line" ;;
esac
[ "$(slot_of "$line" 0)" = empty ] || fail "the pies were not taken at the run's start: $line"
PA_COMP_DONE=0
for _ in $(seq 1 80); do
    line=$(info "$PAX" "$PAY" "$PAZ")
    if [ "$(slot_of "$line" 2)" = "minecraft:bone_meal x2" ]; then
        PA_COMP_DONE=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the processing-array compost batch: $line"
COMPOSTED=$(slot_of "$line" 2)
echo "  produced: $COMPOSTED"
if [ "$SELFTEST" = arraycompost ]; then
    [ "$COMPOSTED" = empty ] \
        || fail "SELFTEST: the processing array composted $COMPOSTED for exactly 2000 FE, so the assertion is alive (selftest: must fail)"
fi
[ "$PA_COMP_DONE" = 1 ] || fail "the processing array composted nothing: $line"
[ "$(batch_of "$line")" = 1 ] || fail "the array compost batch is not 1 (one placed machine): $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the array compost batch did not spend exactly 2,000 FE: $line"
echo "  one placed composter in the array: 4 pumpkin pies -> 2 bone meal, all consumed, exactly 2,000 FE spent (parsed FE 2000 -> 0, batch 1)"
put_slot "$PAX" "$PAY" "$PAZ" 4 minecraft:air
put_slot "$PAX" "$PAY" "$PAZ" 2 minecraft:air
ctl wait 6

echo "== the processing array: a placed canning machine buckets fluid in and out through its tanks (deviation 46) =="
# One electric canning machine in the array's slot caps the batch at one: the
# generated honey bucket fill row (1,000 mB + 1 empty bucket -> 1 honey bucket,
# 2 EU x 100) costs 200 EU x 1 x processingArrayEU 1.0 = exactly 2,000 FE, and
# the reverse row empties the bucket back into the output tank.
put_slot "$PAX" "$PAY" "$PAZ" 4 extended_industrialization:electric_canning_machine 1
say "extended_industrialization fluid 1000 $PAX $PAY $PAZ honey"
REPLY=$(wait_chat "Inserted 1000 mB of extended_industrialization:honey into tank 0.")
echo "  fluid honey: $REPLY"
[ "$REPLY" = "Inserted 1000 mB of extended_industrialization:honey into tank 0." ] \
    || fail "the array's input tank did not take 1000 mB of honey: $REPLY"
put_slot "$PAX" "$PAY" "$PAZ" 0 minecraft:bucket
say "extended_industrialization energy 2000 $PAX $PAY $PAZ"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
ctl wait 6
line=$(info "$PAX" "$PAY" "$PAZ")
echo "  array bucket-fill run started: $line"
case "$line" in
    *"active generated:bucket_fill|extended_industrialization:honey"*) ;;
    *) fail "the placed canning machine's bucket-fill row did not start in the array: $line" ;;
esac
[ "$(slot_of "$line" 0)" = empty ] || fail "the empty bucket was not taken at the run's start: $line"
PA_BUCKET_DONE=0
for _ in $(seq 1 80); do
    line=$(info "$PAX" "$PAY" "$PAZ")
    if [ "$(slot_of "$line" 2)" = "extended_industrialization:honey_bucket x1" ]; then
        PA_BUCKET_DONE=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the processing-array bucket-fill batch: $line"
BUCKETED=$(slot_of "$line" 2)
echo "  produced: $BUCKETED"
if [ "$SELFTEST" = arraybucket ]; then
    [ "$BUCKETED" = "extended_industrialization:honey_bucket x0" ] \
        || fail "SELFTEST: the processing array bucketed $BUCKETED for exactly 2000 FE, so the assertion is alive (selftest: must fail)"
fi
[ "$PA_BUCKET_DONE" = 1 ] || fail "the processing array bucketed nothing: $line"
[ "$(batch_of "$line")" = 1 ] || fail "the array bucket batch is not 1 (one placed machine): $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the array bucket batch did not spend exactly 2,000 FE: $line"
[ "$(honey_in_mb "$line")" = "" ] \
    || fail "the array bucket-fill run did not spend exactly its 1000 mB: $line"
echo "  one placed canning machine in the array: 1000 mB + 1 empty bucket -> the honey bucket, exactly 2,000 FE (parsed tank 1000 -> 0, bucket consumed, batch 1)"

echo "== the processing array: the honey bucket empties back to the bucket and 1000 mB in the output tank =="
put_slot "$PAX" "$PAY" "$PAZ" 2 minecraft:air
ctl wait 4
put_slot "$PAX" "$PAY" "$PAZ" 0 extended_industrialization:honey_bucket
say "extended_industrialization energy 2000 $PAX $PAY $PAZ"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
PA_EMPTY_DONE=0
for _ in $(seq 1 80); do
    line=$(info "$PAX" "$PAY" "$PAZ")
    if [ "$(slot_of "$line" 2)" = "minecraft:bucket x1" ]; then
        PA_EMPTY_DONE=1
        break
    fi
    ctl wait 10 >/dev/null
done
echo "  after the processing-array bucket-empty batch: $line"
[ "$PA_EMPTY_DONE" = 1 ] || fail "the processing array emptied no bucket: $line"
[ "$(honey_out_mb "$line")" = 1000 ] \
    || fail "the array bucket-empty run did not give 1000 mB in the output tank: $line"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the array bucket-empty batch did not spend exactly 2,000 FE: $line"
echo "  the honey bucket -> one empty bucket and 1000 mB in tank 1, exactly 2,000 FE (parsed)"

echo "== the processing array: water in the tank with no bucket runs nothing =="
put_slot "$PAX" "$PAY" "$PAZ" 2 minecraft:air
say "extended_industrialization fluid 1000 $PAX $PAY $PAZ water"
REPLY=$(wait_chat "Inserted 1000 mB of minecraft:water into tank 0.")
echo "  fluid water: $REPLY"
say "extended_industrialization energy 2000 $PAX $PAY $PAZ"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
ctl wait 45
line=$(info "$PAX" "$PAY" "$PAZ")
echo "  water-without-bucket array after 45 ticks: $line"
case "$line" in
    *"active none"*) ;;
    *) fail "the water-without-bucket array started a run: $line" ;;
esac
[ "$(energy_of "$line")" = 2000 ] || fail "the water-without-bucket array spent FE: $line"
[ "$(in_mb "$line")" = 1000 ] || fail "the water-without-bucket array took water: $line"
[ "$(slot_of "$line" 2)" = empty ] || fail "the water-without-bucket array made a bucket: $line"
echo "  the water is inert: 1000 mB and 2000 FE unchanged, nothing made (parsed)"
put_slot "$PAX" "$PAY" "$PAZ" 4 minecraft:air
ctl wait 6

echo "== the electric beacon: the documented pyramid forms, and its potion is refused at the gate =="
# The smallest registered shape (one metal layer): a 5x5 steel-casing base at y=102, a
# 3x3 beacon-metal layer at y=103 with pipe casing at its centre, the controller on top
# at y=104. The shape is centred and square, so it reads the same from any facing.
ctl command "fill 54 100 10 62 100 18 minecraft:stone" >/dev/null
ctl command "fill 56 102 12 60 102 16 extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill 57 103 13 59 103 15 minecraft:iron_block" >/dev/null
ctl command "setblock 58 103 14 extended_industrialization:steel_machine_casing_pipe" >/dev/null
# The mis-shape: one metal block of the top layer is missing.
ctl command "setblock 59 103 15 minecraft:air" >/dev/null
EB=extended_industrialization:electric_beacon
EBX=58; EBY=104; EBZ=14
ctl tp "$EBX.5" 101 "$((EBZ + 4)).5" >/dev/null
ctl wait 8
ctl command "setblock $EBX $EBY $EBZ $EB[facing=south]" >/dev/null
ctl wait 8
got=$(ctl block "$EBX" "$EBY" "$EBZ" | jq -r '.name // .block // empty')
echo "  block($EBX,$EBY,$EBZ) = $got"
[ "$got" = "$EB" ] || fail "expected $EB at $EBX,$EBY,$EBZ, got '$got'"
put_slot "$EBX" "$EBY" "$EBZ" 0 'minecraft:potion[minecraft:potion_contents={potion:"minecraft:swiftness"}]'
say "extended_industrialization energy 32000 $EBX $EBY $EBZ"
REPLY=$(wait_chat "Energy set to 32000 FE.")
echo "  energy: $REPLY"
ctl effect clear >/dev/null
ctl wait 4
line=$(info "$EBX" "$EBY" "$EBZ")
echo "  mis-shaped electric beacon: $line"
[ "$(farmer_formed_of "$line")" = no ] || fail "a beacon missing a metal block formed: $line"
ctl wait 45
line=$(info "$EBX" "$EBY" "$EBZ")
echo "  mis-shaped beacon after 45 ticks: $line"
[ "$(farmer_formed_of "$line")" = no ] || fail "the mis-shaped beacon formed in 45 ticks: $line"
[ "$(energy_of "$line")" = 32000 ] || fail "the mis-shaped beacon spent FE: $line"
[ "$(slot_of "$line" 0)" = "minecraft:potion(minecraft:swiftness) x1" ] \
    || fail "the mis-shaped beacon took the potion: $line"
[ "$(slot_of "$line" 1)" = empty ] || fail "the mis-shaped beacon ran a potion: $line"
echo "  the mis-shaped control spent nothing, took nothing and ran nothing"
# Drain the buffer while still mis-shaped, and put the beam stone in place before the
# shape completes: a formed beacon with a clear beam and FE pays at once, so the
# blocked-beam control must be read with the stone already over it.
say "extended_industrialization energy 0 $EBX $EBY $EBZ"
REPLY=$(wait_chat "Energy set to 0 FE.")
echo "  energy: $REPLY"
ctl command "setblock 58 105 14 minecraft:stone" >/dev/null
# Complete the shape: the documented (smallest) shape forms at index 0, range 30.
ctl command "setblock 59 103 15 minecraft:iron_block" >/dev/null
ctl wait 8
line=$(info "$EBX" "$EBY" "$EBZ")
echo "  completed electric beacon under a stone: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the completed beacon shape did not form: $line"
[ "$(batch_shape_of "$line")" = 0 ] || fail "the beacon matched the wrong shape: $line"
[ "$(beacon_beam_of "$line")" = no ] || fail "a beacon with a stone over it read a clear beam: $line"
ctl wait 45
line=$(info "$EBX" "$EBY" "$EBZ")
echo "  beam-blocked beacon after 45 ticks: $line"
[ "$(energy_of "$line")" = 0 ] || fail "the beam-blocked beacon spent FE: $line"
[ "$(slot_of "$line" 0)" = "minecraft:potion(minecraft:swiftness) x1" ] \
    || fail "the beam-blocked beacon took the potion: $line"
# Fully powered behind the stone: still nothing spent, taken or applied.
say "extended_industrialization energy 32000 $EBX $EBY $EBZ"
REPLY=$(wait_chat "Energy set to 32000 FE.")
echo "  energy: $REPLY"
ctl wait 45
line=$(info "$EBX" "$EBY" "$EBZ")
echo "  powered beam-blocked beacon after 45 ticks: $line"
[ "$(beacon_beam_of "$line")" = no ] || fail "the powered beacon read a clear beam: $line"
[ "$(energy_of "$line")" = 32000 ] || fail "the beam-blocked beacon spent FE: $line"
[ "$(slot_of "$line" 0)" = "minecraft:potion(minecraft:swiftness) x1" ] \
    || fail "the powered beam-blocked beacon took the potion: $line"
[ "$(slot_of "$line" 1)" = empty ] || fail "the beam-blocked beacon ran a potion: $line"
echo "  the blocked-beam control spent nothing, took nothing and applied nothing"
# Back to empty while still blocked, so unblocking starts the unpowered control with
# no paid tick ever banked (remaining == total is then exact).
say "extended_industrialization energy 0 $EBX $EBY $EBZ"
REPLY=$(wait_chat "Energy set to 0 FE.")
echo "  energy: $REPLY"
ctl command "setblock 58 105 14 minecraft:air" >/dev/null
ctl wait 8
line=$(info "$EBX" "$EBY" "$EBZ")
echo "  unblocked beacon: $line"
[ "$(beacon_beam_of "$line")" = yes ] || fail "the unblocked beacon's beam did not read clear: $line"
# The unpowered control: beam clear, shape formed, buffer empty, swiftness in
# slot 0. The mojangtables gate: no runtime read at this pin resolves a named
# potion's effects, so the potion is refused whole - no run loads, nothing is
# spent, applied or counted down, and the readout says so.
say "extended_industrialization energy 0 $EBX $EBY $EBZ"
REPLY=$(wait_chat "Energy set to 0 FE.")
echo "  energy: $REPLY"
ctl wait 45
line=$(info "$EBX" "$EBY" "$EBZ")
echo "  unpowered beacon after 45 ticks: $line"
[ "$(energy_of "$line")" = 0 ] || fail "the unpowered beacon spent FE: $line"
[ "$(beacon_remaining_of "$line")" = 0 ] \
    || fail "the gated beacon loaded a run it cannot resolve: $line"
case "$line" in
    *"blocked no potion-effects read"*) ;;
    *) fail "the gated beacon did not record its refusal: $line" ;;
esac
case "$(slot_of "$line" 0)" in
    *swiftness*) ;;
    *) fail "the gated beacon took the potion it refuses: $line" ;;
esac
[ "$(slot_of "$line" 1)" = empty ] || fail "the gated beacon ran a potion: $line"
EFF=$(ctl effects)
echo "  player effects (unpowered): $EFF"
case "$EFF" in
    *speed*) fail "the unpowered beacon applied speed to the player: $EFF" ;;
esac
echo "  the unpowered control refused the potion and spent and applied nothing"
# The powered gated run: a full buffer, 45 ticks, and the refusal is exact - FE
# intact, potion in place, no bottle out, no effect applied, refusal recorded.
say "extended_industrialization energy 32000 $EBX $EBY $EBZ"
REPLY=$(wait_chat "Energy set to 32000 FE.")
echo "  energy: $REPLY"
ctl wait 45
line=$(info "$EBX" "$EBY" "$EBZ")
EFF=$(ctl effects)
echo "  powered gated beacon after 45 ticks: $line"
echo "  player effects: $EFF"
EB_DONE=0
case "$line" in
    *"blocked no potion-effects read"*)
        if [ "$(energy_of "$line")" = 32000 ] \
            && [ "$(slot_of "$line" 1)" = empty ]; then
            case "$EFF" in
                *speed*) ;;
                *) EB_DONE=1 ;;
            esac
        fi
        ;;
esac
case "$(slot_of "$line" 0)" in
    *swiftness*) ;;
    *) EB_DONE=0 ;;
esac
if [ "$SELFTEST" = beacon ]; then
    [ "$EB_DONE" = 0 ] \
        || fail "SELFTEST: the gated refusal recorded itself with FE intact and the potion refused, so the assertion is alive"
fi
[ "$EB_DONE" = 1 ] || fail "the gated beacon did not refuse the potion exactly (FE intact, potion in place, no bottle, no effect, refusal recorded): $line"
echo "  the gated refusal parsed exact: FE 32000 intact, slot 0 = swiftness kept, slot 1 empty, no speed on the player, blocked no potion-effects read"
# The out-of-range control: 40 blocks east is past the 30-block range. The gate
# is not range-related: the same refusal, parsed, applies to nobody.
ctl command "fill 94 100 10 102 100 18 minecraft:stone" >/dev/null
ctl command "tp @s 98.5 101 14.5" >/dev/null
ctl wait 8
PX=$(ctl state | jq -r '.player.position[0] // 0')
echo "  player x after the out-of-range tp: $PX"
awk -v x="$PX" 'BEGIN { exit !(x > 90) }' \
    || fail "the player is not out of the beacon's range after the tp (x=$PX)"
say "extended_industrialization energy 32000 $EBX $EBY $EBZ"
REPLY=$(wait_chat "Energy set to 32000 FE.")
echo "  energy: $REPLY"
ctl wait 45
line=$(info "$EBX" "$EBY" "$EBZ")
echo "  beacon after the out-of-range run: $line"
EFF=$(ctl effects)
echo "  player effects (out of range): $EFF"
case "$EFF" in
    *speed*) fail "the gated beacon applied speed to a player 40 blocks out: $EFF" ;;
esac
case "$line" in
    *"blocked no potion-effects read"*) ;;
    *) fail "the out-of-range gated beacon did not record its refusal: $line" ;;
esac
[ "$(energy_of "$line")" = 32000 ] || fail "the out-of-range gated beacon spent FE: $line"
echo "  the out-of-range control refused the same way and applied nothing"
put_slot "$EBX" "$EBY" "$EBZ" 1 minecraft:air
ctl wait 6
line=$(info "$EBX" "$EBY" "$EBZ")
echo "  beacon after the bottle was taken out: $line"
[ "$(slot_of "$line" 1)" = empty ] || fail "the emptied bottle did not leave through the container: $line"
echo "  the emptied bottle left through the container capability"

echo "== the machine chainer: one cycle's FE through the chain spends the chained machine to 0 =="
# A chainer at (70,100,18) facing east, a relay in its line at x=71 and an
# electric canning machine at x=72 holding a glass bottle and exactly 350 mB of
# water — one filling cycle (2 EU x 100 = 2,000 FE). A stone starts in the line
# where the relay will go, so the first control is unlinked.
ctl command "fill 68 99 16 76 99 20 minecraft:stone" >/dev/null
ctl command "fill 68 100 16 76 101 20 minecraft:air" >/dev/null
CHC=extended_industrialization:machine_chainer
CHX=70; CHY=100; CHZ=18; CHTX=72
ctl tp "$CHX.5" 101 20.5 >/dev/null
ctl wait 8
ctl command "setblock $CHX $CHY $CHZ $CHC[facing=east]" >/dev/null
ctl command "setblock 71 100 18 minecraft:stone" >/dev/null
ctl command "setblock $CHTX 100 18 $MACHINE" >/dev/null
ctl wait 8
got=$(ctl block "$CHX" "$CHY" "$CHZ" | jq -r '.name // .block // empty')
echo "  block($CHX,$CHY,$CHZ) = $got"
[ "$got" = "$CHC" ] || fail "expected $CHC at $CHX,$CHY,$CHZ, got '$got'"
put_slot "$CHTX" 100 18 0 minecraft:glass_bottle
REPLY=$(say "extended_industrialization fluid 350 $CHTX 100 18 water" >/dev/null; wait_chat "Inserted 350 mB")
echo "  fluid: $REPLY"
case "$REPLY" in
    *"Inserted 350 mB of minecraft:water into tank 0."*) ;;
    *) fail "the chained machine's tank did not take 350 mB of water: $REPLY" ;;
esac
say "extended_industrialization energy 2000 $CHX $CHY $CHZ"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
ctl wait 45
line=$(info "$CHX" "$CHY" "$CHZ")
echo "  unlinked chainer after 45 ticks: $line"
[ "$(chainer_links_of "$line")" = 0 ] || fail "the chainer linked past a stone: $line"
[ "$(chainer_relays_of "$line")" = 0 ] || fail "the chainer counted a relay that is not there: $line"
[ "$(chainer_fail_of "$line")" = - ] || fail "a stone in the line failed the chain instead of ending it: $line"
[ "$(energy_of "$line")" = 2000 ] || fail "the unlinked chainer spent FE: $line"
tline=$(info "$CHTX" 100 18)
echo "  unlinked target after 45 ticks: $tline"
[ "$(energy_of "$tline")" = 0 ] || fail "the unlinked target took FE: $tline"
[ "$(slot_of "$tline" 0)" = "minecraft:glass_bottle x1" ] || fail "the unlinked target consumed its bottle: $tline"
[ "$(slot_of "$tline" 2)" = empty ] || fail "the unlinked target ran a cycle: $tline"
[ "$(in_mb "$tline")" = 350 ] || fail "the unlinked target spent its water: $tline"
echo "  the unlinked control held its store and the target took nothing"
# Empty the store while still unlinked (a charged chainer forwards the moment
# the relay links it — the red-order leg), then put the relay in: linked but
# unpowered, still nothing moves.
say "extended_industrialization energy 0 $CHX $CHY $CHZ"
REPLY=$(wait_chat "Energy set to 0 FE.")
echo "  energy: $REPLY"
ctl wait 4
ctl command "setblock 71 100 18 extended_industrialization:machine_chainer_relay" >/dev/null
ctl wait 45
line=$(info "$CHX" "$CHY" "$CHZ")
echo "  linked unpowered chainer after 45 ticks: $line"
[ "$(chainer_links_of "$line")" = 2 ] || fail "the relay did not join the chain (links 2 expected): $line"
[ "$(chainer_relays_of "$line")" = 1 ] || fail "the relay was not counted as the chain's filler: $line"
case "$line" in
    *"72,100,18"*) ;;
    *) fail "the chain does not name the canning machine as its target: $line" ;;
esac
[ "$(energy_of "$line")" = 0 ] || fail "the unpowered chainer gained FE: $line"
tline=$(info "$CHTX" 100 18)
echo "  linked unpowered target after 45 ticks: $tline"
[ "$(energy_of "$tline")" = 0 ] || fail "the linked unpowered target took FE: $tline"
[ "$(slot_of "$tline" 0)" = "minecraft:glass_bottle x1" ] || fail "the linked unpowered target consumed its bottle: $tline"
[ "$(slot_of "$tline" 2)" = empty ] || fail "the linked unpowered target ran a cycle: $tline"
echo "  the linked unpowered control spent and applied nothing"
# Exactly one cycle's FE in the chainer: it forwards into the chained machine,
# whose run spends its buffer back to 0 and fills the bottle.
say "extended_industrialization energy 2000 $CHX $CHY $CHZ"
REPLY=$(wait_chat "Energy set to 2000 FE.")
echo "  energy: $REPLY"
CH_DONE=0
for _ in $(seq 1 40); do
    tline=$(info "$CHTX" 100 18)
    if [ "$(slot_of "$tline" 2)" = "minecraft:potion(minecraft:water) x1" ]; then
        CH_DONE=1
        break
    fi
    ctl wait 4
done
line=$(info "$CHX" "$CHY" "$CHZ")
tline=$(info "$CHTX" 100 18)
echo "  chainer after the chained cycle: $line"
echo "  chained canning machine after the cycle: $tline"
if [ "$SELFTEST" = chainer ]; then
    [ "$CH_DONE" = 0 ] \
        || fail "SELFTEST: the chainer forwarded one cycle's FE and the chained machine filled the bottle and spent to 0, so the assertion is alive"
fi
[ "$CH_DONE" = 1 ] || fail "the chained canning machine never filled its bottle: $tline"
[ "$(energy_of "$line")" = 0 ] || fail "the chainer's store did not spend to 0: $line"
[ "$(energy_of "$tline")" = 0 ] || fail "the chained machine's store did not spend to 0: $tline"
case "$tline" in
    *"in: empty"*) ;;
    *) fail "the chained machine did not spend its 350 mB of water: $tline" ;;
esac
[ "$(slot_of "$tline" 0)" = empty ] || fail "the chained machine kept its glass bottle: $tline"
echo "  one cycle's FE spent to 0 through the chain and the filled bottle read back on the target (parsed chainer FE 2000 -> 0, target FE 0, slot 2 = minecraft:potion(minecraft:water) x1)"
put_slot "$CHTX" 100 18 2 minecraft:air
ctl wait 6
tline=$(info "$CHTX" 100 18)
echo "  chained machine after the product was taken out: $tline"
[ "$(slot_of "$tline" 2)" = empty ] || fail "the filled bottle did not leave through the container: $tline"
echo "  the filled bottle left the chained machine through the container capability"


echo "== the tesla family: one cycle's FE through the copper tower/receiver link =="
# A copper-winding tesla tower at (90,100,20) facing north — the jar's 212-block
# shape (TeslaTowerShapes decoded: clean-stainless base, winding rings, silver
# ball; 17 layers over y=100..116) — an LV tesla receiver at (90,100,34) inside
# its range cube from the top-load source (90,114,23), an MV receiver hatch
# beside it (wrong voltage), and a far LV receiver at (90,100,60) past range.
# One copper tick pays 640 FE of passive drain, then transmits 15,360 FE: a
# 16,000 FE fill spends to 0 and the receiver reads back exactly 15,360 FE.
# The coil at (135,100,20) repeats the leg at its own numbers (20 drain +
# 2,560 transfer = a 2,580 FE fill).
ctl command "fill 84 99 16 96 99 30 minecraft:stone" >/dev/null
ctl command "fill 84 100 16 96 118 30 minecraft:air" >/dev/null
ctl command "fill 84 99 32 98 99 66 minecraft:stone" >/dev/null
ctl command "fill 84 100 32 98 103 66 minecraft:air" >/dev/null
ctl command "tp @s 90.5 101 24.5" >/dev/null
ctl wait 8
ctl command "setblock 90 100 20 extended_industrialization:tesla_tower[facing=north]" >/dev/null
TESLA_TOWER_MEMBERS=$(cat <<'TESLA_TOWER_MEMBERS'
92 100 26 extended_industrialization:clean_stainless_steel_machine_casing
91 100 26 extended_industrialization:clean_stainless_steel_machine_casing
90 100 26 extended_industrialization:clean_stainless_steel_machine_casing
89 100 26 extended_industrialization:clean_stainless_steel_machine_casing
88 100 26 extended_industrialization:clean_stainless_steel_machine_casing
93 100 25 extended_industrialization:clean_stainless_steel_machine_casing
92 100 25 extended_industrialization:clean_stainless_steel_machine_casing
91 100 25 extended_industrialization:copper_tesla_winding
90 100 25 extended_industrialization:copper_tesla_winding
89 100 25 extended_industrialization:copper_tesla_winding
88 100 25 extended_industrialization:clean_stainless_steel_machine_casing
87 100 25 extended_industrialization:clean_stainless_steel_machine_casing
93 100 24 extended_industrialization:clean_stainless_steel_machine_casing
92 100 24 extended_industrialization:copper_tesla_winding
91 100 24 extended_industrialization:copper_tesla_winding
90 100 24 extended_industrialization:copper_tesla_winding
89 100 24 extended_industrialization:copper_tesla_winding
88 100 24 extended_industrialization:copper_tesla_winding
87 100 24 extended_industrialization:clean_stainless_steel_machine_casing
93 100 23 extended_industrialization:clean_stainless_steel_machine_casing
92 100 23 extended_industrialization:copper_tesla_winding
91 100 23 extended_industrialization:copper_tesla_winding
90 100 23 extended_industrialization:copper_tesla_winding
89 100 23 extended_industrialization:copper_tesla_winding
88 100 23 extended_industrialization:copper_tesla_winding
87 100 23 extended_industrialization:clean_stainless_steel_machine_casing
93 100 22 extended_industrialization:clean_stainless_steel_machine_casing
92 100 22 extended_industrialization:copper_tesla_winding
91 100 22 extended_industrialization:copper_tesla_winding
90 100 22 extended_industrialization:copper_tesla_winding
89 100 22 extended_industrialization:copper_tesla_winding
88 100 22 extended_industrialization:copper_tesla_winding
87 100 22 extended_industrialization:clean_stainless_steel_machine_casing
93 100 21 extended_industrialization:clean_stainless_steel_machine_casing
92 100 21 extended_industrialization:clean_stainless_steel_machine_casing
91 100 21 extended_industrialization:copper_tesla_winding
90 100 21 extended_industrialization:copper_tesla_winding
89 100 21 extended_industrialization:copper_tesla_winding
88 100 21 extended_industrialization:clean_stainless_steel_machine_casing
87 100 21 extended_industrialization:clean_stainless_steel_machine_casing
92 100 20 extended_industrialization:clean_stainless_steel_machine_casing
91 100 20 extended_industrialization:clean_stainless_steel_machine_casing
89 100 20 extended_industrialization:clean_stainless_steel_machine_casing
88 100 20 extended_industrialization:clean_stainless_steel_machine_casing
91 101 25 extended_industrialization:copper_tesla_winding
90 101 25 extended_industrialization:copper_tesla_winding
89 101 25 extended_industrialization:copper_tesla_winding
92 101 24 extended_industrialization:copper_tesla_winding
88 101 24 extended_industrialization:copper_tesla_winding
92 101 23 extended_industrialization:copper_tesla_winding
90 101 23 extended_industrialization:copper_tesla_winding
88 101 23 extended_industrialization:copper_tesla_winding
92 101 22 extended_industrialization:copper_tesla_winding
88 101 22 extended_industrialization:copper_tesla_winding
91 101 21 extended_industrialization:copper_tesla_winding
90 101 21 extended_industrialization:copper_tesla_winding
89 101 21 extended_industrialization:copper_tesla_winding
90 102 23 extended_industrialization:copper_tesla_winding
90 103 23 extended_industrialization:copper_tesla_winding
91 104 25 extended_industrialization:polished_silver_machine_casing
90 104 25 extended_industrialization:polished_silver_machine_casing
89 104 25 extended_industrialization:polished_silver_machine_casing
92 104 24 extended_industrialization:polished_silver_machine_casing
90 104 24 extended_industrialization:stainless_steel_machine_casing_pipe
88 104 24 extended_industrialization:polished_silver_machine_casing
92 104 23 extended_industrialization:polished_silver_machine_casing
91 104 23 extended_industrialization:stainless_steel_machine_casing_pipe
90 104 23 extended_industrialization:copper_tesla_winding
89 104 23 extended_industrialization:stainless_steel_machine_casing_pipe
88 104 23 extended_industrialization:polished_silver_machine_casing
92 104 22 extended_industrialization:polished_silver_machine_casing
90 104 22 extended_industrialization:stainless_steel_machine_casing_pipe
88 104 22 extended_industrialization:polished_silver_machine_casing
91 104 21 extended_industrialization:polished_silver_machine_casing
90 104 21 extended_industrialization:polished_silver_machine_casing
89 104 21 extended_industrialization:polished_silver_machine_casing
90 105 23 extended_industrialization:copper_tesla_winding
91 106 25 extended_industrialization:polished_silver_machine_casing
90 106 25 extended_industrialization:polished_silver_machine_casing
89 106 25 extended_industrialization:polished_silver_machine_casing
92 106 24 extended_industrialization:polished_silver_machine_casing
90 106 24 extended_industrialization:stainless_steel_machine_casing_pipe
88 106 24 extended_industrialization:polished_silver_machine_casing
92 106 23 extended_industrialization:polished_silver_machine_casing
91 106 23 extended_industrialization:stainless_steel_machine_casing_pipe
90 106 23 extended_industrialization:copper_tesla_winding
89 106 23 extended_industrialization:stainless_steel_machine_casing_pipe
88 106 23 extended_industrialization:polished_silver_machine_casing
92 106 22 extended_industrialization:polished_silver_machine_casing
90 106 22 extended_industrialization:stainless_steel_machine_casing_pipe
88 106 22 extended_industrialization:polished_silver_machine_casing
91 106 21 extended_industrialization:polished_silver_machine_casing
90 106 21 extended_industrialization:polished_silver_machine_casing
89 106 21 extended_industrialization:polished_silver_machine_casing
90 107 23 extended_industrialization:copper_tesla_winding
91 108 25 extended_industrialization:polished_silver_machine_casing
90 108 25 extended_industrialization:polished_silver_machine_casing
89 108 25 extended_industrialization:polished_silver_machine_casing
92 108 24 extended_industrialization:polished_silver_machine_casing
90 108 24 extended_industrialization:stainless_steel_machine_casing_pipe
88 108 24 extended_industrialization:polished_silver_machine_casing
92 108 23 extended_industrialization:polished_silver_machine_casing
91 108 23 extended_industrialization:stainless_steel_machine_casing_pipe
90 108 23 extended_industrialization:copper_tesla_winding
89 108 23 extended_industrialization:stainless_steel_machine_casing_pipe
88 108 23 extended_industrialization:polished_silver_machine_casing
92 108 22 extended_industrialization:polished_silver_machine_casing
90 108 22 extended_industrialization:stainless_steel_machine_casing_pipe
88 108 22 extended_industrialization:polished_silver_machine_casing
91 108 21 extended_industrialization:polished_silver_machine_casing
90 108 21 extended_industrialization:polished_silver_machine_casing
89 108 21 extended_industrialization:polished_silver_machine_casing
90 109 23 extended_industrialization:copper_tesla_winding
91 110 25 extended_industrialization:polished_silver_machine_casing
90 110 25 extended_industrialization:polished_silver_machine_casing
89 110 25 extended_industrialization:polished_silver_machine_casing
92 110 24 extended_industrialization:polished_silver_machine_casing
90 110 24 extended_industrialization:stainless_steel_machine_casing_pipe
88 110 24 extended_industrialization:polished_silver_machine_casing
92 110 23 extended_industrialization:polished_silver_machine_casing
91 110 23 extended_industrialization:stainless_steel_machine_casing_pipe
90 110 23 extended_industrialization:copper_tesla_winding
89 110 23 extended_industrialization:stainless_steel_machine_casing_pipe
88 110 23 extended_industrialization:polished_silver_machine_casing
92 110 22 extended_industrialization:polished_silver_machine_casing
90 110 22 extended_industrialization:stainless_steel_machine_casing_pipe
88 110 22 extended_industrialization:polished_silver_machine_casing
91 110 21 extended_industrialization:polished_silver_machine_casing
90 110 21 extended_industrialization:polished_silver_machine_casing
89 110 21 extended_industrialization:polished_silver_machine_casing
90 111 23 extended_industrialization:copper_tesla_winding
91 112 24 extended_industrialization:polished_silver_machine_casing
90 112 24 extended_industrialization:polished_silver_machine_casing
89 112 24 extended_industrialization:polished_silver_machine_casing
91 112 23 extended_industrialization:polished_silver_machine_casing
90 112 23 extended_industrialization:polished_silver_machine_casing
89 112 23 extended_industrialization:polished_silver_machine_casing
91 112 22 extended_industrialization:polished_silver_machine_casing
90 112 22 extended_industrialization:polished_silver_machine_casing
89 112 22 extended_industrialization:polished_silver_machine_casing
91 113 25 extended_industrialization:polished_silver_machine_casing
90 113 25 extended_industrialization:polished_silver_machine_casing
89 113 25 extended_industrialization:polished_silver_machine_casing
92 113 24 extended_industrialization:polished_silver_machine_casing
91 113 24 extended_industrialization:polished_silver_machine_casing
90 113 24 extended_industrialization:polished_silver_machine_casing
89 113 24 extended_industrialization:polished_silver_machine_casing
88 113 24 extended_industrialization:polished_silver_machine_casing
92 113 23 extended_industrialization:polished_silver_machine_casing
91 113 23 extended_industrialization:polished_silver_machine_casing
90 113 23 extended_industrialization:polished_silver_machine_casing
89 113 23 extended_industrialization:polished_silver_machine_casing
88 113 23 extended_industrialization:polished_silver_machine_casing
92 113 22 extended_industrialization:polished_silver_machine_casing
91 113 22 extended_industrialization:polished_silver_machine_casing
90 113 22 extended_industrialization:polished_silver_machine_casing
89 113 22 extended_industrialization:polished_silver_machine_casing
88 113 22 extended_industrialization:polished_silver_machine_casing
91 113 21 extended_industrialization:polished_silver_machine_casing
90 113 21 extended_industrialization:polished_silver_machine_casing
89 113 21 extended_industrialization:polished_silver_machine_casing
91 114 25 extended_industrialization:polished_silver_machine_casing
90 114 25 extended_industrialization:polished_silver_machine_casing
89 114 25 extended_industrialization:polished_silver_machine_casing
92 114 24 extended_industrialization:polished_silver_machine_casing
91 114 24 extended_industrialization:polished_silver_machine_casing
90 114 24 extended_industrialization:polished_silver_machine_casing
89 114 24 extended_industrialization:polished_silver_machine_casing
88 114 24 extended_industrialization:polished_silver_machine_casing
92 114 23 extended_industrialization:polished_silver_machine_casing
91 114 23 extended_industrialization:polished_silver_machine_casing
90 114 23 extended_industrialization:polished_silver_machine_casing
89 114 23 extended_industrialization:polished_silver_machine_casing
88 114 23 extended_industrialization:polished_silver_machine_casing
92 114 22 extended_industrialization:polished_silver_machine_casing
91 114 22 extended_industrialization:polished_silver_machine_casing
90 114 22 extended_industrialization:polished_silver_machine_casing
89 114 22 extended_industrialization:polished_silver_machine_casing
88 114 22 extended_industrialization:polished_silver_machine_casing
91 114 21 extended_industrialization:polished_silver_machine_casing
90 114 21 extended_industrialization:polished_silver_machine_casing
89 114 21 extended_industrialization:polished_silver_machine_casing
91 115 25 extended_industrialization:polished_silver_machine_casing
90 115 25 extended_industrialization:polished_silver_machine_casing
89 115 25 extended_industrialization:polished_silver_machine_casing
92 115 24 extended_industrialization:polished_silver_machine_casing
91 115 24 extended_industrialization:polished_silver_machine_casing
90 115 24 extended_industrialization:polished_silver_machine_casing
89 115 24 extended_industrialization:polished_silver_machine_casing
88 115 24 extended_industrialization:polished_silver_machine_casing
92 115 23 extended_industrialization:polished_silver_machine_casing
91 115 23 extended_industrialization:polished_silver_machine_casing
90 115 23 extended_industrialization:polished_silver_machine_casing
89 115 23 extended_industrialization:polished_silver_machine_casing
88 115 23 extended_industrialization:polished_silver_machine_casing
92 115 22 extended_industrialization:polished_silver_machine_casing
91 115 22 extended_industrialization:polished_silver_machine_casing
90 115 22 extended_industrialization:polished_silver_machine_casing
89 115 22 extended_industrialization:polished_silver_machine_casing
88 115 22 extended_industrialization:polished_silver_machine_casing
91 115 21 extended_industrialization:polished_silver_machine_casing
90 115 21 extended_industrialization:polished_silver_machine_casing
89 115 21 extended_industrialization:polished_silver_machine_casing
91 116 24 extended_industrialization:polished_silver_machine_casing
90 116 24 extended_industrialization:polished_silver_machine_casing
89 116 24 extended_industrialization:polished_silver_machine_casing
91 116 23 extended_industrialization:polished_silver_machine_casing
90 116 23 extended_industrialization:polished_silver_machine_casing
89 116 23 extended_industrialization:polished_silver_machine_casing
91 116 22 extended_industrialization:polished_silver_machine_casing
90 116 22 extended_industrialization:polished_silver_machine_casing
89 116 22 extended_industrialization:polished_silver_machine_casing
TESLA_TOWER_MEMBERS
)
while read -r bx by bz blk; do ctl command "setblock $bx $by $bz $blk" >/dev/null; done <<<"$TESLA_TOWER_MEMBERS"
ctl wait 10
got=$(ctl block 90 100 20 | jq -r '.name // .block // empty')
echo "  block(90,100,20) = $got"
[ "$got" = "extended_industrialization:tesla_tower" ] || fail "expected the tesla tower at 90,100,20, got '$got'"
line=$(info 90 100 20)
echo "  tower info: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the copper tower shape did not form: $line"
[ "$(batch_shape_of "$line")" = 0 ] || fail "the formed tower is not the copper winding tier: $line"
case "$line" in
    *"copper_tesla_winding"*"range 32"*"drain 640 FE/t"*"transfer 15360 FE/t"*) ;;
    *) fail "the copper tower's limits are not the jar's: $line" ;;
esac
ctl command "setblock 90 100 34 extended_industrialization:tesla_receiver" >/dev/null
ctl command "setblock 86 100 34 extended_industrialization:mv_tesla_receiver_hatch" >/dev/null
ctl command "setblock 90 100 60 extended_industrialization:tesla_receiver" >/dev/null
ctl wait 8
# Unlinked controls (slice 21): freshly placed receivers carry no saved
# network key, so the tower feeds none of them; even powered (drain paid)
# the in-range receiver stays inert.
line=$(info 90 100 20)
echo "  tower before any calibrator link: $line"
[ "$(tesla_receivers_of "$line")" = 0 ] || fail "the tower would feed a receiver nobody linked: $line"
rline=$(info 90 100 34)
echo "  receiver before the link: $rline"
[ "$(tesla_link_of "$rline")" = no_link ] || fail "a fresh receiver reads linked without the calibrator: $rline"
say "extended_industrialization energy 16000 90 100 20"
REPLY=$(wait_chat "Energy set to 16000 FE.")
echo "  energy: $REPLY"
ctl wait 20
rline=$(info 90 100 34)
echo "  receiver after the powered unlinked wait: $rline"
[ "$(energy_of "$rline")" = 0 ] || fail "the powered tower fed its unlinked receiver: $rline"
[ "$(tesla_link_of "$rline")" = no_link ] || fail "the unlinked receiver's link changed under power: $rline"
echo "  the unlinked control stayed inert under power (receiver 0 FE, link no_link)"
say "extended_industrialization energy 0 90 100 20"
REPLY=$(wait_chat "Energy set to 0 FE.")
echo "  energy: $REPLY"
# Handheld + player receiver (slice 22, TeslaHandheldReceiverItem /
# PlayerTeslaReceiver): plain use on the tower selects its network onto the
# handheld stack (no sneak, upstream's onItemUseFirst) and the carrier
# becomes a mobile receiver with no voltage check, charging its inventory
# energy items sequentially. The tower's block receiver is still unlinked,
# so the carrier is the tower's only receiver this cycle: its flat drill
# takes the whole 15,360 FE fair share (the tower store parsed spent).
# A cleared selection and an out-of-range carrier stay flat (drain only).
echo "== the tesla handheld receiver: the carrier's flat drill takes one tower cycle =="
ctl command "clear @s" >/dev/null
ctl command "give @s extended_industrialization:tesla_handheld_receiver" >/dev/null
ctl command "give @s extended_industrialization:electric_mining_drill" >/dev/null
ctl wait 6
HAND_N=$(ctl inventory | jq -r '.counts["extended_industrialization:tesla_handheld_receiver"] // 0')
echo "  handheld receiver in inventory: $HAND_N"
[ "$HAND_N" = 1 ] || fail "the tesla handheld receiver did not give: $HAND_N"
ctl select extended_industrialization:tesla_handheld_receiver >/dev/null
ctl wait 4
ctl command "tp @s 90.5 101 19.5" >/dev/null
ctl wait 6
ctl key shift down >/dev/null 2>&1 || true
ctl wait 2
ctl interact 90 100 20 up --sneak >/dev/null 2>&1 || true
ctl wait 6
ctl key shift up >/dev/null 2>&1 || true
ctl wait 2
ctl wait 6
echo "  handheld messages after selecting on the tower: $(ctl messages 10 | jq -r '.chat[]' | grep -F 'Tesla handheld' | head -2)"
line=$(info 90 100 20)
echo "  tower with its carrier selected: $line"
[ "$(tesla_receivers_of "$line")" = 1 ] || fail "selecting on the handheld did not make the carrier a receiver of the tower: $line"
# The carrier stands inside the source cube (source 90,114,23, range 32)
# holding the flat drill; the handheld rides in the inventory behind it.
ctl command "tp @s 90.5 101 23.5" >/dev/null
ctl wait 6
ctl select extended_industrialization:electric_mining_drill >/dev/null
ctl wait 4
say "extended_industrialization toolcharge 0"
REPLY=$(wait_chat "Tool energy set to 0 FE.")
echo "  toolcharge flat: $REPLY"
say "extended_industrialization energy 16000 90 100 20"
REPLY=$(wait_chat "Energy set to 16000 FE.")
echo "  energy: $REPLY"
HAND_DONE=0
for _ in $(seq 1 30); do
    say "extended_industrialization tool"
    TLINE=$(wait_chat "electric_mining_drill held:")
    if [ "$(tool_fe_of "$TLINE")" = 15360 ]; then
        HAND_DONE=1
        break
    fi
    ctl wait 4
done
line=$(info 90 100 20)
echo "  tower after the carrier cycle: $line"
echo "  drill held after the carrier cycle: $TLINE"
if [ "$SELFTEST" = teslahandheld ]; then
    [ "$HAND_DONE" = 0 ] \
        || fail "SELFTEST: the carrier took the tower's whole 15360 FE fair share into its flat drill, spending the tower store to 0, so the assertion is alive"
fi
[ "$HAND_DONE" = 1 ] || fail "the carrier's flat drill did not take the tower's 15360 FE cycle: $TLINE"
[ "$(energy_of "$line")" = 0 ] || fail "the tower's fill did not spend to 0 behind the carrier (640 drain + 15360 sent): $line"
rline=$(info 90 100 34)
echo "  block receiver after the carrier cycle: $rline"
[ "$(energy_of "$rline")" = 0 ] || fail "the still-unlinked block receiver took FE from the carrier's cycle: $rline"
echo "  one handheld cycle parsed exact (tower 16000 -> 0, carrier's drill 0 -> 15360 FE)"
# Unlinked control: sneak-use air on the handheld clears the selection; a
# powered tower then pays only its 640 FE drain and the drill stays flat.
ctl select extended_industrialization:tesla_handheld_receiver >/dev/null
ctl wait 4
ctl key shift down >/dev/null 2>&1 || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 6
ctl key shift up >/dev/null 2>&1 || true
ctl wait 2
echo "  handheld messages after clearing: $(ctl messages 10 | jq -r '.chat[]' | grep -F 'Tesla handheld' | head -2)"
line=$(info 90 100 20)
echo "  tower after the clear: $line"
[ "$(tesla_receivers_of "$line")" = 0 ] || fail "the cleared handheld still names the carrier a receiver: $line"
ctl select extended_industrialization:electric_mining_drill >/dev/null
ctl wait 4
say "extended_industrialization toolcharge 0"
REPLY=$(wait_chat "Tool energy set to 0 FE.")
echo "  toolcharge flat: $REPLY"
say "extended_industrialization energy 16000 90 100 20"
REPLY=$(wait_chat "Energy set to 16000 FE.")
echo "  energy: $REPLY"
ctl wait 20
say "extended_industrialization tool"
TLINE=$(wait_chat "electric_mining_drill held: 0/98304000 FE")
echo "  drill held after the unlinked wait: $TLINE"
[ "$(tool_fe_of "$TLINE")" = 0 ] || fail "the unlinked carrier's drill charged under power: $TLINE"
line=$(info 90 100 20)
echo "  tower after the unlinked wait: $line"
[ "$(energy_of "$line")" -lt 16000 ] || fail "the tower did not pay its 640 FE drain behind the unlinked carrier: $line"
echo "  the unlinked carrier stayed flat (drill 0 FE, tower below its 16000 fill by drain alone)"
# Out-of-range control: re-select on the tower, then stand the carrier past
# the range cube (source 90,114,23, range 32; z=60 is 37 past the source).
ctl select extended_industrialization:tesla_handheld_receiver >/dev/null
ctl wait 4
ctl command "tp @s 90.5 101 19.5" >/dev/null
ctl wait 6
ctl key shift down >/dev/null 2>&1 || true
ctl wait 2
ctl interact 90 100 20 up --sneak >/dev/null 2>&1 || true
ctl wait 6
ctl key shift up >/dev/null 2>&1 || true
ctl wait 2
ctl wait 6
ctl command "tp @s 90.5 101 60.5" >/dev/null
ctl wait 6
ctl select extended_industrialization:electric_mining_drill >/dev/null
ctl wait 4
say "extended_industrialization toolcharge 0"
REPLY=$(wait_chat "Tool energy set to 0 FE.")
echo "  toolcharge flat: $REPLY"
say "extended_industrialization energy 16000 90 100 20"
REPLY=$(wait_chat "Energy set to 16000 FE.")
echo "  energy: $REPLY"
ctl wait 20
say "extended_industrialization tool"
TLINE=$(wait_chat "electric_mining_drill held: 0/98304000 FE")
echo "  drill held after the out-of-range wait: $TLINE"
[ "$(tool_fe_of "$TLINE")" = 0 ] || fail "the out-of-range carrier's drill charged under power: $TLINE"
line=$(info 90 100 20)
echo "  tower after the out-of-range wait: $line"
[ "$(energy_of "$line")" -lt 16000 ] || fail "the tower did not pay its 640 FE drain behind the out-of-range carrier: $line"
[ "$(tesla_receivers_of "$line")" = 0 ] || fail "the out-of-range carrier still counts as a fed receiver: $line"
echo "  the out-of-range carrier stayed flat (drill 0 FE, tower below its 16000 fill by drain alone)"
# Cleanup: clear the selection again and flatten the drill and the tower,
# so the calibrator legs below run with the carrier inert.
ctl select extended_industrialization:tesla_handheld_receiver >/dev/null
ctl wait 4
ctl key shift down >/dev/null 2>&1 || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 6
ctl key shift up >/dev/null 2>&1 || true
ctl wait 2
ctl select extended_industrialization:electric_mining_drill >/dev/null
ctl wait 4
say "extended_industrialization toolcharge 0"
REPLY=$(wait_chat "Tool energy set to 0 FE.")
echo "  toolcharge flat: $REPLY"
say "extended_industrialization energy 0 90 100 20"
REPLY=$(wait_chat "Energy set to 0 FE.")
echo "  energy: $REPLY"
# Link with the calibrator (TeslaCalibratorItem.use): sneak-use the tower
# to select its network onto the held stack, then use the calibrator on
# the LV receiver and on the MV hatch to write the key onto each.
ctl command "give @s extended_industrialization:tesla_calibrator" >/dev/null
ctl wait 6
CAL_N=$(ctl inventory | jq -r '.counts["extended_industrialization:tesla_calibrator"] // 0')
echo "  calibrator in inventory: $CAL_N"
[ "$CAL_N" = 1 ] || fail "the tesla calibrator did not give: $CAL_N"
ctl select extended_industrialization:tesla_calibrator >/dev/null
ctl wait 4
ctl command "tp @s 90.5 101 19.5" >/dev/null
ctl wait 6
ctl key shift down >/dev/null 2>&1 || true
ctl wait 2
ctl interact 90 100 20 up --sneak >/dev/null 2>&1 || true
ctl wait 6
ctl key shift up >/dev/null 2>&1 || true
ctl wait 2
echo "  calibrator messages after selecting on the tower: $(ctl messages 10 | jq -r '.chat[]' | grep -F 'Tesla calibrator' | head -2)"
ctl command "tp @s 90.5 101 33.5" >/dev/null
ctl wait 6
ctl interact 90 100 34 up >/dev/null 2>&1 || true
ctl wait 6
ctl command "tp @s 86.5 101 33.5" >/dev/null
ctl wait 6
ctl interact 86 100 34 up >/dev/null 2>&1 || true
ctl wait 6
echo "  calibrator messages after linking: $(ctl messages 10 | jq -r '.chat[]' | grep -F 'Tesla calibrator' | head -3)"
ctl wait 4
line=$(info 90 100 20)
echo "  tower with its receivers: $line"
[ "$(tesla_receivers_of "$line")" = 1 ] || fail "the tower would not feed exactly the in-range LV receiver: $line"
rline=$(info 90 100 34)
echo "  receiver info: $rline"
[ "$(tesla_link_of "$rline")" = success ] || fail "the LV receiver is not linked to the tower: $rline"
hray=$(info 86 100 34)
echo "  mv hatch info: $hray"
[ "$(tesla_link_of "$hray")" = mismatching_voltage ] || fail "the MV hatch did not read back as wrong voltage: $hray"
[ "$(capacity_of "$hray")" = 768000 ] || fail "the MV hatch buffer is not 600*128 EU in FE: $hray"
fline=$(info 90 100 60)
echo "  far receiver info: $fline"
[ "$(tesla_link_of "$fline")" = no_link ] || fail "the far receiver is not unlinked: $fline"
# Unpowered control: no FE in the tower, nothing moves for 20 ticks.
say "extended_industrialization energy 0 90 100 20"
REPLY=$(wait_chat "Energy set to 0 FE.")
echo "  energy: $REPLY"
ctl wait 20
rline=$(info 90 100 34)
echo "  receiver after the unpowered wait: $rline"
[ "$(energy_of "$rline")" = 0 ] || fail "the unpowered tower fed its receiver: $rline"
# Mis-shaped control: one silver ball block out, a 16,000 FE fill is held whole.
ctl command "setblock 90 112 23 minecraft:air" >/dev/null
ctl wait 6
line=$(info 90 100 20)
echo "  tower missing one silver block: $line"
[ "$(farmer_formed_of "$line")" = no ] || fail "the tower still formed without its silver block: $line"
say "extended_industrialization energy 16000 90 100 20"
REPLY=$(wait_chat "Energy set to 16000 FE.")
echo "  energy: $REPLY"
ctl wait 20
line=$(info 90 100 20)
echo "  mis-shaped tower after 20 ticks: $line"
[ "$(energy_of "$line")" = 16000 ] || fail "the mis-shaped tower spent FE: $line"
rline=$(info 90 100 34)
[ "$(energy_of "$rline")" = 0 ] || fail "the mis-shaped tower fed its receiver: $rline"
# Empty the store while still mis-shaped: a charged tower transmits the moment
# the shape completes again (the red-order leg: receiver read 30720 FE).
say "extended_industrialization energy 0 90 100 20"
REPLY=$(wait_chat "Energy set to 0 FE.")
echo "  energy: $REPLY"
ctl wait 4
ctl command "setblock 90 112 23 extended_industrialization:polished_silver_machine_casing" >/dev/null
ctl wait 8
line=$(info 90 100 20)
echo "  tower completed again: $line"
[ "$(farmer_formed_of "$line")" = yes ] || fail "the tower did not form once completed: $line"
# One powered cycle: the 16,000 FE fill spends to 0 (640 drain + 15,360
# transmitted) and the receiver reads back exactly the transmitted FE.
say "extended_industrialization energy 16000 90 100 20"
REPLY=$(wait_chat "Energy set to 16000 FE.")
echo "  energy: $REPLY"
TESLA_DONE=0
for _ in $(seq 1 30); do
    rline=$(info 90 100 34)
    if [ "$(energy_of "$rline")" = 15360 ]; then
        TESLA_DONE=1
        break
    fi
    ctl wait 4
done
line=$(info 90 100 20)
echo "  tower after one cycle: $line"
echo "  receiver after one cycle: $rline"
if [ "$SELFTEST" = tesla ]; then
    [ "$TESLA_DONE" = 0 ] \
        || fail "SELFTEST: the copper tower paid 640 FE of drain and transmitted exactly 15360 FE to the linked receiver, spending to 0, so the assertion is alive"
fi
[ "$TESLA_DONE" = 1 ] || fail "the tower/receiver link never delivered one cycle's FE: $rline"
[ "$(energy_of "$line")" = 0 ] || fail "the tower's fill did not spend to 0 (640 drain + 15360 sent): $line"
[ "$(capacity_of "$rline")" = 192000 ] || fail "the receiver buffer is not 600*32 EU in FE: $rline"
hray=$(info 86 100 34)
echo "  mv hatch after the powered cycle: $hray"
[ "$(energy_of "$hray")" = 0 ] || fail "the wrong-voltage hatch took FE from the LV tower: $hray"
fline=$(info 90 100 60)
echo "  far receiver after the powered cycle: $fline"
[ "$(energy_of "$fline")" = 0 ] || fail "the out-of-range receiver took FE: $fline"
echo "  one cycle parsed exact (tower 16000 -> 0, receiver 0 -> 15360 FE, wrong-tier and far receivers inert)"
# The receiver's FE leaves through its declared energy capability.
REPLY=$(say "extended_industrialization drain 15360 90 100 34 down" >/dev/null; wait_chat "Extracted 15360 FE.")
echo "  drain: $REPLY"
rline=$(info 90 100 34)
echo "  receiver after the drain: $rline"
[ "$(energy_of "$rline")" = 0 ] || fail "the receiver's FE did not leave through the capability: $rline"
echo "  the receiver's FE left through the energy capability"
# The tesla interdimensional upgrade (slice 29, TeslaTowerUpgradeComponent):
# link the far receiver (90,100,60) to the tower and prove it inert past the
# copper range (source 90,114,23, range 32, dz=37) without the upgrade, then
# consume the upgrade into the tower slot by right-click and prove the same
# receiver takes its exact fair share of one powered cycle.
echo "== the tesla interdimensional upgrade: the far receiver feeds only with the upgrade in the slot =="
ctl select extended_industrialization:tesla_calibrator >/dev/null
ctl wait 4
ctl command "tp @s 90.5 101 59.5" >/dev/null
ctl wait 6
ctl interact 90 100 60 up >/dev/null 2>&1 || true
ctl wait 6
fline=$(info 90 100 60)
echo "  far receiver linked, no upgrade: $fline"
[ "$(tesla_link_of "$fline")" = too_far ] || fail "the linked far receiver does not read too_far without the upgrade: $fline"
say "extended_industrialization energy 16000 90 100 20"
REPLY=$(wait_chat "Energy set to 16000 FE.")
echo "  energy: $REPLY"
ctl wait 20
fline=$(info 90 100 60)
echo "  far receiver after the no-upgrade powered cycle: $fline"
[ "$(energy_of "$fline")" = 0 ] || fail "the far receiver took FE past its range without the upgrade: $fline"
rline=$(info 90 100 34)
echo "  near receiver after the no-upgrade powered cycle: $rline"
[ "$(energy_of "$rline")" = 15360 ] || fail "the near receiver did not take the whole no-upgrade cycle: $rline"
line=$(info 90 100 20)
echo "  tower after the no-upgrade cycle: $line"
[ "$(energy_of "$line")" = 0 ] || fail "the no-upgrade cycle did not spend the tower fill to 0: $line"
case "$line" in
    *"upgrade none"*) ;;
    *) fail "the tower reads an upgrade before one is installed: $line" ;;
esac
REPLY=$(say "extended_industrialization drain 15360 90 100 34 down" >/dev/null; wait_chat "Extracted 15360 FE.")
echo "  drain near receiver: $REPLY"
ctl command "give @s extended_industrialization:tesla_interdimensional_upgrade" >/dev/null
ctl wait 6
UP_N=$(ctl inventory | jq -r '.counts["extended_industrialization:tesla_interdimensional_upgrade"] // 0')
echo "  interdimensional upgrades in inventory: $UP_N"
[ "$UP_N" = 1 ] || fail "the interdimensional upgrade did not give: $UP_N"
ctl select extended_industrialization:tesla_interdimensional_upgrade >/dev/null
ctl wait 4
ctl command "tp @s 90.5 101 19.5" >/dev/null
ctl wait 6
ctl interact 90 100 20 up >/dev/null 2>&1 || true
ctl wait 8
UP_N=$(ctl inventory | jq -r '.counts["extended_industrialization:tesla_interdimensional_upgrade"] // 0')
echo "  interdimensional upgrades after the right-click: $UP_N"
[ "$UP_N" = 0 ] || fail "the right-click did not consume the upgrade from the hand: $UP_N"
line=$(info 90 100 20)
echo "  tower with the upgrade consumed: $line"
case "$line" in
    *"upgrade extended_industrialization:tesla_interdimensional_upgrade"*) ;;
    *) fail "the tower slot does not hold the upgrade: $line" ;;
esac
[ "$(tesla_receivers_of "$line")" = 2 ] || fail "the upgraded tower would not feed both linked LV receivers: $line"
fline=$(info 90 100 60)
echo "  far receiver with the upgrade: $fline"
[ "$(tesla_link_of "$fline")" = success ] || fail "the far receiver does not read success through the upgrade: $fline"
say "extended_industrialization energy 16000 90 100 20"
REPLY=$(wait_chat "Energy set to 16000 FE.")
echo "  energy: $REPLY"
UPG_DONE=0
for _ in $(seq 1 30); do
    fline=$(info 90 100 60)
    if [ "$(energy_of "$fline")" = 7680 ]; then
        UPG_DONE=1
        break
    fi
    ctl wait 4
done
line=$(info 90 100 20)
echo "  tower after the upgraded cycle: $line"
echo "  far receiver after the upgraded cycle: $fline"
rline=$(info 90 100 34)
echo "  near receiver after the upgraded cycle: $rline"
if [ "$SELFTEST" = teslaupgrade ]; then
    [ "$UPG_DONE" = 0 ] \
        || fail "SELFTEST: with the upgrade consumed into the slot the far receiver took its exact 7680 FE fair share past the copper range, so the assertion is alive"
fi
[ "$UPG_DONE" = 1 ] || fail "the far receiver never took its upgraded fair share: $fline"
[ "$(energy_of "$rline")" = 7680 ] || fail "the near receiver did not take its exact upgraded fair share: $rline"
[ "$(energy_of "$line")" = 0 ] || fail "the upgraded cycle did not spend the tower fill to 0: $line"
echo "  one upgraded cycle parsed exact (tower 16000 -> 0, far and near receivers 0 -> 7680 FE each)"
say "extended_industrialization energy 0 90 100 20"
REPLY=$(wait_chat "Energy set to 0 FE.")
echo "  energy: $REPLY"
# The offhand placement link (slice 30, TeslaCalibratorItem's EntityPlaceEvent
# handler): a receiver placed by hand while the offhand calibrator carries a
# selection takes the key at placement, so its first readout already reads
# linked; one placed with an empty offhand stays no_link under tower power.
echo "== the tesla offhand placement link: a hand-placed receiver links at placement =="
ctl command "clear @s extended_industrialization:tesla_calibrator" >/dev/null
ctl command "item replace entity @s weapon.offhand with minecraft:air" >/dev/null
ctl command "give @s extended_industrialization:tesla_receiver" >/dev/null
ctl wait 6
ctl command "tp @s 94.5 101 33.5" >/dev/null
ctl wait 6
ctl command "setblock 94 100 34 minecraft:air" >/dev/null
ctl wait 4
echo "  place control reply: $(ctl place 94 100 34 --item extended_industrialization:tesla_receiver)"
ctl wait 8
got=$(ctl block 94 100 34 | jq -r '.name // .block // empty')
echo "  block(94,100,34) after the hand placement: $got"
[ "$got" = "extended_industrialization:tesla_receiver" ] || fail "the hand placement put no receiver at 94,100,34: $got"
rline=$(info 94 100 34)
echo "  control receiver first readout: $rline"
[ "$(tesla_link_of "$rline")" = no_link ] || fail "the receiver placed with an empty offhand reads linked: $rline"
say "extended_industrialization energy 16000 90 100 20"
REPLY=$(wait_chat "Energy set to 16000 FE.")
echo "  energy: $REPLY"
ctl wait 20
rline=$(info 94 100 34)
echo "  control receiver under power: $rline"
[ "$(tesla_link_of "$rline")" = no_link ] || fail "the control receiver linked under power without the offhand calibrator: $rline"
[ "$(energy_of "$rline")" = 0 ] || fail "the control receiver took FE under power: $rline"
echo "  the hand-placed control stayed no_link at 0 FE under power"
say "extended_industrialization energy 0 90 100 20"
REPLY=$(wait_chat "Energy set to 0 FE.")
echo "  energy: $REPLY"
# The linked placement: sneak-select the tower's network onto a calibrator
# (slice 21's route), swap it into the offhand, then hand-place a receiver.
ctl command "give @s extended_industrialization:tesla_calibrator" >/dev/null
ctl wait 6
ctl select extended_industrialization:tesla_calibrator >/dev/null
ctl wait 4
ctl command "tp @s 90.5 101 19.5" >/dev/null
ctl wait 6
ctl key shift down >/dev/null 2>&1 || true
ctl wait 2
ctl interact 90 100 20 up --sneak >/dev/null 2>&1 || true
ctl wait 6
ctl key shift up >/dev/null 2>&1 || true
ctl wait 2
echo "  calibrator messages after selecting on the tower: $(ctl messages 10 | jq -r '.chat[]' | grep -F 'Tesla calibrator' | head -2)"
ctl key f tap >/dev/null 2>&1 || true
ctl wait 6
OFFHAND=$(ctl inventory | jq -r '.offhand.item // empty')
echo "  offhand after the swap: $OFFHAND"
[ "$OFFHAND" = "extended_industrialization:tesla_calibrator" ] || fail "the selected calibrator did not reach the offhand: $OFFHAND"
ctl command "tp @s 92.5 101 33.5" >/dev/null
ctl wait 6
ctl command "setblock 92 100 34 minecraft:air" >/dev/null
ctl wait 4
echo "  place linked reply: $(ctl place 92 100 34 --item extended_industrialization:tesla_receiver)"
ctl wait 8
got=$(ctl block 92 100 34 | jq -r '.name // .block // empty')
echo "  block(92,100,34) after the hand placement: $got"
[ "$got" = "extended_industrialization:tesla_receiver" ] || fail "the hand placement put no receiver at 92,100,34: $got"
rline=$(info 92 100 34)
echo "  linked receiver first readout: $rline"
OFFLINK_DONE=0
[ "$(tesla_link_of "$rline")" = success ] && OFFLINK_DONE=1
if [ "$SELFTEST" = teslaoffhand ]; then
    [ "$OFFLINK_DONE" = 0 ] \
        || fail "SELFTEST: the receiver placed with the selected calibrator in the offhand read link success on its first readout, so the assertion is alive"
fi
[ "$OFFLINK_DONE" = 1 ] || fail "the receiver placed with the offhand calibrator did not read link success at placement: $rline"
line=$(info 90 100 20)
echo "  tower with the placement-linked receiver: $line"
[ "$(tesla_receivers_of "$line")" = 3 ] || fail "the tower would not feed exactly three linked receivers (near, far through the upgrade, placement-linked): $line"
# One powered cycle splits the 15,360 FE transfer three ways (the upgrade is
# still in the slot): the placement-linked receiver takes its exact share.
say "extended_industrialization energy 16000 90 100 20"
REPLY=$(wait_chat "Energy set to 16000 FE.")
echo "  energy: $REPLY"
OFFCYCLE_DONE=0
for _ in $(seq 1 30); do
    rline=$(info 92 100 34)
    if [ "$(energy_of "$rline")" = 5120 ]; then
        OFFCYCLE_DONE=1
        break
    fi
    ctl wait 4
done
line=$(info 90 100 20)
echo "  tower after the placement-linked cycle: $line"
echo "  placement-linked receiver after the cycle: $rline"
if [ "$SELFTEST" = teslaoffhand ]; then
    [ "$OFFCYCLE_DONE" = 0 ] \
        || fail "SELFTEST: the placement-linked receiver took its exact 5120 FE third of one tower cycle, so the assertion is alive"
fi
[ "$OFFCYCLE_DONE" = 1 ] || fail "the placement-linked receiver never took its 5120 FE third of a tower cycle: $rline"
[ "$(energy_of "$line")" = 0 ] || fail "the tower fill did not spend to 0 behind the placement-linked cycle: $line"
echo "  one placement-linked cycle parsed exact (receiver 0 -> 5120 FE, its third of 15360)"
say "extended_industrialization energy 0 90 100 20"
REPLY=$(wait_chat "Energy set to 0 FE.")
echo "  energy: $REPLY"
# Swap the calibrator back to the main hand: the coil and lethal legs below
# select it from the hotbar, and the offhand copy is not selectable.
ctl key f tap >/dev/null 2>&1 || true
ctl wait 6
OFFHAND=$(ctl inventory | jq -r '.offhand.item // empty')
echo "  offhand after the swap-back: ${OFFHAND:-empty}"
[ "$OFFHAND" != "extended_industrialization:tesla_calibrator" ] || fail "the calibrator stayed in the offhand after the swap-back: $OFFHAND"
# The hatch replace-swap (slice 31, TeslaReceiverHatchBlockEntity.tryReplaceHatch):
# right-clicking a hatch with another tier's hatch item swaps it in place; the new
# hatch loads the old saved data (buffer clamped to the new capacity, saved key
# carried), and a main-hand click whose offhand carries a selection overwrites the
# key. The rig: an electrum (MV) tower at (204,100,20) built from the copper tower's
# member list shifted east, an LV hatch linked to the copper tower swapped to MV
# with the electrum-selected calibrator in the offhand (link success on the MV tier,
# buffer exact), and an unlinked LV hatch swapped with a selection-free offhand
# (no_link parsed, buffer exact, inert under one powered electrum cycle while the
# swapped hatch takes its exact share).
echo "== the tesla hatch replace-swap: an LV hatch swapped to MV by hand =="
ctl command "fill 198 99 16 210 99 30 minecraft:stone" >/dev/null
ctl command "fill 198 100 16 210 118 30 minecraft:air" >/dev/null
ctl command "fill 198 99 32 210 99 40 minecraft:stone" >/dev/null
ctl command "setblock 204 100 20 extended_industrialization:tesla_tower[facing=north]" >/dev/null
while read -r bx by bz blk; do ctl command "setblock $((bx + 114)) $by $bz ${blk/copper_tesla_winding/electrum_tesla_winding}" >/dev/null; done <<<"$TESLA_TOWER_MEMBERS"
ctl wait 10
eline=$(info 204 100 20)
echo "  electrum tower info: $eline"
[ "$(farmer_formed_of "$eline")" = yes ] || fail "the electrum tower shape did not form: $eline"
[ "$(batch_shape_of "$eline")" = 1 ] || fail "the formed tower is not the electrum winding tier: $eline"
case "$eline" in
    *"electrum_tesla_winding"*"range 64"*"drain 2560 FE/t"*"transfer 61440 FE/t"*) ;;
    *) fail "the electrum tower's limits are not the jar's: $eline" ;;
esac
# The swap clicks below aim at the hatch's north face from beside it: a top-face
# click puts the BlockItem placement cell where the clicker stands, and the pin's
# client then sends no use packet at all (measured: no hook phase fires); from the
# side the packet reaches the server and the ItemBeforeBlock hook swaps.
# Clear the offhand first: it still holds the slice-30 leg's spare receiver, and
# the copper-select click below on the tower would dispatch an off-hand click
# placing that receiver on the tower top (measured: it then blocks the final
# loot sweep's tesla_tower break).
ctl command "item replace entity @s weapon.offhand with minecraft:air" >/dev/null
# Leg A setup: an LV hatch at (208,100,34) charged to 12345 FE and linked to the
# copper tower (the slice-29 upgrade is still in that tower's slot, so the range
# test is skipped and the readout already reads success — the saved key is the
# parsed transmitter field).
ctl command "setblock 208 100 34 extended_industrialization:lv_tesla_receiver_hatch" >/dev/null
ctl wait 6
say "extended_industrialization energy 12345 208 100 34"
REPLY=$(wait_chat "Energy set to 12345 FE.")
echo "  energy: $REPLY"
ctl select extended_industrialization:tesla_calibrator >/dev/null
ctl wait 4
ctl command "tp @s 90.5 101 19.5" >/dev/null
ctl wait 6
ctl key shift down >/dev/null 2>&1 || true
ctl wait 2
ctl interact 90 100 20 up --sneak >/dev/null 2>&1 || true
ctl wait 6
ctl key shift up >/dev/null 2>&1 || true
ctl wait 2
ctl command "tp @s 208.5 101 33.5" >/dev/null
ctl wait 6
ctl interact 208 100 34 up >/dev/null 2>&1 || true
ctl wait 6
rline=$(info 208 100 34)
echo "  LV hatch before the swap (copper-linked): $rline"
[ "$(tesla_link_of "$rline")" = success ] || fail "the LV hatch did not save the copper key: $rline"
case "$rline" in
    *"link success, transmitter 90,100,20"*) ;;
    *) fail "the LV hatch's saved key does not name the copper tower: $rline" ;;
esac
[ "$(energy_of "$rline")" = 12345 ] || fail "the LV hatch buffer did not preset to 12345 FE: $rline"
# Select the electrum tower's network, swap the calibrator into the offhand, then
# swap the hatch by hand with an MV hatch item in the main hand.
ctl command "tp @s 204.5 101 19.5" >/dev/null
ctl wait 6
ctl key shift down >/dev/null 2>&1 || true
ctl wait 2
ctl interact 204 100 20 up --sneak >/dev/null 2>&1 || true
ctl wait 6
ctl key shift up >/dev/null 2>&1 || true
ctl wait 2
ctl key f tap >/dev/null 2>&1 || true
ctl wait 6
OFFHAND=$(ctl inventory | jq -r '.offhand.item // empty')
echo "  offhand after the swap: $OFFHAND"
[ "$OFFHAND" = "extended_industrialization:tesla_calibrator" ] || fail "the selected calibrator did not reach the offhand: $OFFHAND"
echo "  mainhand reply: $(ctl command "item replace entity @s weapon.mainhand with extended_industrialization:mv_tesla_receiver_hatch")"
ctl wait 4
ctl command "tp @s 208.5 101 32.5" >/dev/null
ctl wait 6
ctl interact 208 100 34 north >/dev/null 2>&1 || true
ctl wait 8
got=$(ctl block 208 100 34 | jq -r '.name // .block // empty')
echo "  block(208,100,34) after the hand swap: $got"
[ "$got" = "extended_industrialization:mv_tesla_receiver_hatch" ] || fail "the hand swap put no MV hatch at 208,100,34: $got"
rline=$(info 208 100 34)
echo "  MV hatch after the swap: $rline"
SWAP_DONE=0
[ "$(tesla_link_of "$rline")" = success ] && [ "$(energy_of "$rline")" = 12345 ] && [ "$(capacity_of "$rline")" = 768000 ] && SWAP_DONE=1
if [ "$SELFTEST" = hatchswap ]; then
    [ "$SWAP_DONE" = 0 ] \
        || fail "SELFTEST: the hatch swapped with the selected calibrator in the offhand read link success on the MV tier at its exact 12345 FE, so the assertion is alive"
fi
[ "$SWAP_DONE" = 1 ] || fail "the swapped MV hatch did not read link success at 12345/768000 FE: $rline"
case "$rline" in
    *"mv, link success, transmitter 204,100,20"*) ;;
    *) fail "the swapped hatch's link does not name the electrum tower: $rline" ;;
esac
echo "  the hand swap parsed exact (MV tier, link success to the electrum tower, buffer 12345 FE carried)"
# Leg B: an unlinked LV hatch at (200,100,34), charged to 6789 FE, swapped to MV
# with a selection-free offhand: no link is taken, the buffer carries exact, and
# one powered electrum cycle leaves it inert while leg A's hatch takes its share.
ctl command "item replace entity @s weapon.offhand with minecraft:air" >/dev/null
ctl command "setblock 200 100 34 extended_industrialization:lv_tesla_receiver_hatch" >/dev/null
ctl wait 6
say "extended_industrialization energy 6789 200 100 34"
REPLY=$(wait_chat "Energy set to 6789 FE.")
echo "  energy: $REPLY"
OFFHAND=$(ctl inventory | jq -r '.offhand.item // empty')
[ -z "$OFFHAND" ] || fail "the offhand is not selection-free for the empty-offhand swap: $OFFHAND"
echo "  mainhand reply: $(ctl command "item replace entity @s weapon.mainhand with extended_industrialization:mv_tesla_receiver_hatch")"
ctl wait 4
ctl command "tp @s 200.5 101 32.5" >/dev/null
ctl wait 6
ctl interact 200 100 34 north >/dev/null 2>&1 || true
ctl wait 8
got=$(ctl block 200 100 34 | jq -r '.name // .block // empty')
echo "  block(200,100,34) after the empty-offhand swap: $got"
[ "$got" = "extended_industrialization:mv_tesla_receiver_hatch" ] || fail "the empty-offhand swap put no MV hatch at 200,100,34: $got"
rline=$(info 200 100 34)
echo "  MV hatch after the empty-offhand swap: $rline"
[ "$(tesla_link_of "$rline")" = no_link ] || fail "the empty-offhand swap took a link: $rline"
[ "$(energy_of "$rline")" = 6789 ] || fail "the empty-offhand swap did not carry the buffer exactly: $rline"
say "extended_industrialization energy 64000 204 100 20"
REPLY=$(wait_chat "Energy set to 64000 FE.")
echo "  energy: $REPLY"
ctl wait 20
eline=$(info 204 100 20)
echo "  electrum tower after one powered cycle: $eline"
[ "$(energy_of "$eline")" = 0 ] || fail "the electrum tower fill did not spend to 0 (2560 drain + 61440 sent): $eline"
aline=$(info 208 100 34)
echo "  swapped hatch after the powered cycle: $aline"
[ "$(energy_of "$aline")" = 73785 ] || fail "the swapped hatch did not take its exact 61440 FE share: $aline"
rline=$(info 200 100 34)
echo "  empty-offhand hatch under power: $rline"
[ "$(tesla_link_of "$rline")" = no_link ] || fail "the empty-offhand hatch linked under power: $rline"
[ "$(energy_of "$rline")" = 6789 ] || fail "the empty-offhand hatch took FE under power: $rline"
echo "  the empty-offhand swap stayed no_link at its carried 6789 FE under tower power"
# Restore the calibrator for the coil leg below (the offhand copy was cleared).
ctl command "give @s extended_industrialization:tesla_calibrator" >/dev/null
ctl wait 6
# The coil leg at its own numbers, with the three remaining hatch tiers read back.
ctl command "fill 130 99 16 140 99 40 minecraft:stone" >/dev/null
ctl command "fill 130 100 16 140 103 40 minecraft:air" >/dev/null
ctl command "tp @s 135.5 101 24.5" >/dev/null
ctl wait 8
ctl command "setblock 135 100 20 extended_industrialization:tesla_coil" >/dev/null
ctl command "setblock 135 100 30 extended_industrialization:tesla_receiver" >/dev/null
ctl command "setblock 132 100 30 extended_industrialization:lv_tesla_receiver_hatch" >/dev/null
ctl command "setblock 138 100 30 extended_industrialization:hv_tesla_receiver_hatch" >/dev/null
ctl command "setblock 135 100 36 extended_industrialization:ev_tesla_receiver_hatch" >/dev/null
ctl wait 8
# Link the coil's receiver and LV hatch to the coil with the calibrator
# (still held from the tower leg): sneak-select on the coil, then use the
# calibrator on each receiver.
ctl select extended_industrialization:tesla_calibrator >/dev/null
ctl wait 4
ctl command "tp @s 135.5 101 19.5" >/dev/null
ctl wait 6
ctl key shift down >/dev/null 2>&1 || true
ctl wait 2
ctl interact 135 100 20 up --sneak >/dev/null 2>&1 || true
ctl wait 6
ctl key shift up >/dev/null 2>&1 || true
ctl wait 2
ctl command "tp @s 135.5 101 29.5" >/dev/null
ctl wait 6
ctl interact 135 100 30 up >/dev/null 2>&1 || true
ctl wait 6
ctl command "tp @s 132.5 101 29.5" >/dev/null
ctl wait 6
ctl interact 132 100 30 up >/dev/null 2>&1 || true
ctl wait 6
cline=$(info 135 100 20)
echo "  coil info: $cline"
[ "$(tesla_receivers_of "$cline")" = 2 ] || fail "the coil would not feed exactly its two in-range LV receivers (its receiver and the LV hatch): $cline"
case "$cline" in
    *"range 32"*"drain 20 FE/t"*"transfer 2560 FE/t"*) ;;
    *) fail "the coil's limits are not the jar's LV numbers: $cline" ;;
esac
for pair in "132:lv_tesla_receiver_hatch:192000" "138:hv_tesla_receiver_hatch:6144000" "135:ev_tesla_receiver_hatch:49152000"; do
    hx=${pair%%:*}; rest=${pair#*:}; hid=${rest%%:*}; hcap=${rest##*:}
    hz=30; [ "$hid" = ev_tesla_receiver_hatch ] && hz=36
    hline=$(info "$hx" 100 "$hz")
    echo "  $hid info: $hline"
    [ "$(capacity_of "$hline")" = "$hcap" ] || fail "the $hid buffer is not its tier's 600*eu EU in FE: $hline"
done
say "extended_industrialization energy 2580 135 100 20"
REPLY=$(wait_chat "Energy set to 2580 FE.")
echo "  energy: $REPLY"
# Two LV receivers in range (the coil's receiver and the LV hatch beside it;
# the tower's receiver is 45 blocks west, out of this coil's cube): the
# 2,560 FE transfer limit shares fairly, 1,280 FE each, after the 20 FE drain.
ctl wait 20
cline=$(info 135 100 20)
echo "  coil after one cycle: $cline"
rline=$(info 135 100 30)
echo "  coil receiver after one cycle: $rline"
[ "$(energy_of "$cline")" = 0 ] || fail "the coil's fill did not spend to 0 (20 drain + 2560 sent): $cline"
[ "$(energy_of "$rline")" = 1280 ] || fail "the coil's receiver did not read back its fair share of one cycle: $rline"
echo "  the coil paid 20 FE of drain and transmitted its 2560 FE/t limit (1,280 FE to its receiver)"
# Damage-type probe (slice 21 gate, no assertion): does the content
# datapack file register extended_industrialization:tesla as a damage type
# the lethal coil could hurt with? The /damage reply and the cow's health
# are echoed either way; the lethal leg is built only on a green probe.
echo "== the lethal tesla coil: 2.0 damage a hit for 40 FE every 20 paid ticks =="
# The coil at (240,100,20) hurts every living entity in the ±2 box around
# its centre for 2.0 from the tesla damage type (registered from this
# package's content data — the slice-21 probe) every 20th affordable tick,
# paying 40 FE a hit. A NoAI cow inside the box at (242,100,20) and one
# outside it at (249,100,20) are the differential; the player stands in
# the box under the default-off toggle, then under the harness toggle.
ctl command "fill 238 99 16 252 99 24 minecraft:stone" >/dev/null
ctl command "fill 238 100 16 252 103 24 minecraft:air" >/dev/null
ctl command "setblock 240 100 20 extended_industrialization:lethal_tesla_coil" >/dev/null
REPLY=$(ctl command "summon minecraft:cow 242 100 20 {NoAI:1b}" 2>&1 || true)
echo "  summon in-box cow: $REPLY"
REPLY=$(ctl command "summon minecraft:cow 249 100 20 {NoAI:1b}" 2>&1 || true)
echo "  summon out-of-box cow: $REPLY"
ctl wait 10
cow_health_near() { ctl entities 5 minecraft:cow | jq -r '.entities[0].health // empty' 2>/dev/null || true; }
lline=$(info 240 100 20)
echo "  lethal coil fresh: $lline"
case "$lline" in
    *"damage 2 every 20 ticks at 40 FE, players no"*"range 2, placer none"*) ;;
    *) fail "the lethal coil's readout is not the jar's LV rule: $lline" ;;
esac
ctl command "tp @s 242.5 101 20.5" >/dev/null
ctl wait 6
H0=$(cow_health_near)
echo "  in-box cow health before: ${H0:-unread}"
# Stand clear of the cow (a player on its cell pushes a NoAI cow) but
# inside entities range for the health reads.
ctl command "tp @s 238.5 101 20.5" >/dev/null
ctl wait 4
say "extended_industrialization energy 120 240 100 20"
REPLY=$(wait_chat "Energy set to 120 FE.")
echo "  energy: $REPLY"
LETHAL_DONE=0
for _ in $(seq 1 40); do
    lline=$(info 240 100 20)
    if [ "$(energy_of "$lline")" = 80 ]; then
        LETHAL_DONE=1
        break
    fi
    ctl wait 2
done
H1=$(cow_health_near)
echo "  in-box cow after the first hit: health ${H1:-unread}; coil: $lline"
if [ "$H1" != "8.0" ]; then LETHAL_DONE=0; fi
[ "$LETHAL_DONE" = 1 ] || fail "the first hit did not take 10.0 -> 8.0 health for 120 -> 80 FE: health ${H1:-unread}, $lline"
echo "  first hit parsed exact (cow 10.0 -> 8.0, coil 120 -> 80 FE)"
LETHAL2=0
H2=""
for _ in $(seq 1 40); do
    H2=$(cow_health_near)
    lline=$(info 240 100 20)
    if [ "$H2" = "6.0" ] && [ "$(energy_of "$lline")" = 40 ]; then
        LETHAL2=1
        break
    fi
    ctl wait 3
done
echo "  in-box cow after the second hit window: health ${H2:-unread}; coil: $lline"
[ "$LETHAL2" = 1 ] || fail "the second hit (20 paid ticks on) did not land at 40 FE: health ${H2:-unread}, $lline"
echo "  second hit parsed exact (cow 8.0 -> 6.0, coil 80 -> 40 FE)"
# Unpowered control: drained, the cow is hurt no more and the counter freezes.
# The second hit leaves 40 FE banked with the counter near the next multiple
# of 20, so the banked hit can land in the ticks before the zeroing command
# executes (measured: read at ticks 38, hit at 40); the control therefore
# asserts over two windows — at 0 FE the counter and the cow's health stand
# still, which is upstream's unaffordable-tick freeze.
say "extended_industrialization energy 0 240 100 20"
REPLY=$(wait_chat "Energy set to 0 FE.")
echo "  energy: $REPLY"
ctl wait 25
H3=$(cow_health_near)
lline=$(info 240 100 20)
T3=$(sed -nE 's/.*ticks ([0-9]+),.*/\1/p' <<<"$lline")
echo "  in-box cow after the unpowered wait: health ${H3:-unread}; coil: $lline"
[ "$(energy_of "$lline")" = 0 ] || fail "the coil did not drain to 0 FE for the unpowered control: $lline"
ctl wait 25
H4=$(cow_health_near)
lline=$(info 240 100 20)
T4=$(sed -nE 's/.*ticks ([0-9]+),.*/\1/p' <<<"$lline")
echo "  in-box cow after the second unpowered wait: health ${H4:-unread}; coil: $lline"
[ "$H4" = "$H3" ] || fail "the unpowered coil hurt its cow between windows: health ${H3:-unread} -> ${H4:-unread}"
[ "$T4" = "$T3" ] || fail "the unpowered coil's counter advanced: ticks ${T3:-?} -> ${T4:-?}"
echo "  unpowered control inert (cow still ${H4}, ticks frozen at ${T4}, 0 FE)"
# Out-of-box control cow untouched throughout.
ctl command "tp @s 249.5 101 20.5" >/dev/null
ctl wait 6
HO=$(cow_health_near)
echo "  out-of-box cow health: ${HO:-unread}"
[ "$HO" = "10.0" ] || fail "the out-of-box cow took damage: ${HO:-unread}"
echo "  out-of-box control untouched (10.0)"
# Player toggle: off by default the player in the box is safe; the harness
# toggle turns the hurt on. This coil was setblock-placed (placer none), so
# the player hurts as a non-placer; the hand-placed placer leg is below.
# Survival, or a creative player is invulnerable and proves nothing.
ctl command "gamemode survival" >/dev/null
ctl wait 4
ctl command "tp @s 241.5 101 20.5" >/dev/null
ctl wait 6
say "extended_industrialization energy 120 240 100 20"
REPLY=$(wait_chat "Energy set to 120 FE.")
echo "  energy: $REPLY"
ctl wait 12
PH=$(ctl state | jq -r '.player.health // empty')
echo "  player health in the box, toggle off: $PH"
[ "$PH" = "20.0" ] || fail "the player took damage with the toggle off: $PH"
say "extended_industrialization lethalplayers 240 100 20 on"
REPLY=$(wait_chat "Lethal coil players damage set to on.")
echo "  lethalplayers: $REPLY"
PH=""
for _ in $(seq 1 40); do
    PH=$(ctl state | jq -r '.player.health // empty')
    if [ "$PH" = "18.0" ]; then
        break
    fi
    ctl wait 3
done
echo "  player health in the box, toggle on: $PH"
[ "$PH" = "18.0" ] || fail "the toggled-on coil did not hurt the player for exactly 2.0: $PH"
echo "  player toggle parsed exact (off: 20.0 kept, on: 20.0 -> 18.0)"
# The coil breaks into its own item.
ctl command "gamemode survival" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:stone_pickaxe" >/dev/null
ctl wait 4
ctl select minecraft:stone_pickaxe >/dev/null
ctl wait 4
# Stand near the coil and try a few aim positions: the hosted aimer picks the
# nearest visible face, and the floor edge can intercept a grazing ray from one
# position (measured at ee172b7). A failed `ctl break` refuses before mining,
# so each retry is harmless.
BROKE=""
for STAND in "240.5 101 21.5" "240.5 101 19.5" "241.5 101 20.5" "239.5 101 20.5" "240.5 101 20.5"; do
    ctl command "tp @s $STAND" >/dev/null
    ctl wait 4
    BROKE=$(ctl break 240 100 20 2>&1 || true)
    echo "  break lethal_tesla_coil from ($STAND): $BROKE"
    if jq -e '.drops["extended_industrialization:lethal_tesla_coil"] == 1' <<<"$BROKE" >/dev/null 2>&1; then
        break
    fi
done
jq -e '.drops["extended_industrialization:lethal_tesla_coil"] == 1' <<<"$BROKE" >/dev/null \
    || fail "the lethal coil did not drop itself: $BROKE"
ctl command "gamemode creative" >/dev/null
echo "  lethal coil dropped itself"
# The placer exclusion (slice 33, deviation 39's placer part): a coil placed
# BY HAND records the placing player; with the players toggle on that placer
# standing in the box keeps parsed 20.0 health over three paid hits (120 FE)
# while the in-box cow falls 10.0 -> 8.0 -> 6.0 -> 4.0 at exactly 40 FE a hit.
# A setblock-placed coil records nobody (placer none), so the same player is
# a non-placer there and drops 20.0 -> 18.0 under the toggle (differential).
echo "== the lethal coil placer exclusion: the hand placer is spared with the toggle on =="
ctl command "fill 258 99 16 272 99 24 minecraft:stone" >/dev/null
ctl command "fill 258 100 16 272 103 24 minecraft:air" >/dev/null
ctl command "give @s extended_industrialization:lethal_tesla_coil" >/dev/null
ctl wait 6
ctl command "tp @s 260.5 101 19.5" >/dev/null
ctl wait 6
ctl command "setblock 260 100 20 minecraft:air" >/dev/null
ctl wait 4
echo "  place placer coil reply: $(ctl place 260 100 20 --item extended_industrialization:lethal_tesla_coil)"
ctl wait 8
got=$(ctl block 260 100 20 | jq -r '.name // .block // empty')
echo "  block(260,100,20) after the hand placement: $got"
[ "$got" = "extended_industrialization:lethal_tesla_coil" ] || fail "the hand placement put no lethal coil at 260,100,20: $got"
lline=$(info 260 100 20)
echo "  placer coil fresh: $lline"
case "$lline" in
    *"range 2, placer recorded"*) ;;
    *) fail "the hand placement did not record the placer on the coil: $lline" ;;
esac
REPLY=$(ctl command "summon minecraft:cow 262 100 20 {NoAI:1b}" 2>&1 || true)
echo "  summon placer in-box cow: $REPLY"
REPLY=$(ctl command "summon minecraft:cow 269 100 20 {NoAI:1b}" 2>&1 || true)
echo "  summon placer out-of-box cow: $REPLY"
ctl wait 10
placer_cow_health() { ctl entities 5 minecraft:cow | jq -r '.entities[0].health // empty' 2>/dev/null || true; }
ctl command "gamemode survival" >/dev/null
ctl wait 4
ctl command "tp @s 262.5 101 20.5" >/dev/null
ctl wait 6
PHC0=$(placer_cow_health)
echo "  placer in-box cow health before: ${PHC0:-unread}"
[ "$PHC0" = "10.0" ] || fail "the placer rig's in-box cow did not start at 10.0: ${PHC0:-unread}"
ctl command "tp @s 261.5 101 20.5" >/dev/null
ctl wait 6
# The toggle leg above left the player at 18.0; restore parsed 20.0 first.
ctl command "effect give @s minecraft:instant_health 1 10 true" >/dev/null
ctl wait 6
PH=$(ctl state | jq -r '.player.health // empty')
echo "  placer health restored before the window: $PH"
[ "$PH" = "20.0" ] || fail "the placer rig could not restore the player to 20.0: $PH"
say "extended_industrialization lethalplayers 260 100 20 on"
REPLY=$(wait_chat "Lethal coil players damage set to on.")
echo "  lethalplayers: $REPLY"
say "extended_industrialization energy 120 260 100 20"
REPLY=$(wait_chat "Energy set to 120 FE.")
echo "  energy: $REPLY"
PLACER_DONE=0
for _ in $(seq 1 40); do
    lline=$(info 260 100 20)
    if [ "$(energy_of "$lline")" = 80 ]; then
        PLACER_DONE=1
        break
    fi
    ctl wait 2
done
H1=$(placer_cow_health)
PH=$(ctl state | jq -r '.player.health // empty')
echo "  placer after hit 1: cow ${H1:-unread}, player ${PH:-unread}; coil: $lline"
if [ "$H1" != "8.0" ] || [ "$PH" != "20.0" ]; then PLACER_DONE=0; fi
if [ "$SELFTEST" = lethal ]; then
    [ "$PLACER_DONE" = 0 ] \
        || fail "SELFTEST: with the toggle on the placer kept parsed 20.0 health while the cow fell 10.0 -> 8.0 for exactly 40 FE, so the placer assertion is alive"
fi
[ "$PLACER_DONE" = 1 ] || fail "the placer was not spared on hit 1 (cow 10.0 -> 8.0, coil 120 -> 80 FE, placer 20.0): cow ${H1:-unread}, player ${PH:-unread}, $lline"
echo "  placer hit 1 parsed exact (120 -> 80 FE, cow 10.0 -> 8.0, placer 20.0 kept)"
PLACER2=0
H2=""
PH=""
for _ in $(seq 1 40); do
    H2=$(placer_cow_health)
    lline=$(info 260 100 20)
    PH=$(ctl state | jq -r '.player.health // empty')
    if [ "$H2" = "6.0" ] && [ "$(energy_of "$lline")" = 40 ] && [ "$PH" = "20.0" ]; then
        PLACER2=1
        break
    fi
    ctl wait 3
done
echo "  placer after hit 2: cow ${H2:-unread}, player ${PH:-unread}; coil: $lline"
[ "$PLACER2" = 1 ] || fail "the placer was not spared on hit 2 (cow 8.0 -> 6.0, coil 80 -> 40 FE, placer 20.0): cow ${H2:-unread}, player ${PH:-unread}, $lline"
echo "  placer hit 2 parsed exact (80 -> 40 FE, cow 8.0 -> 6.0, placer 20.0 kept)"
PLACER3=0
H3=""
PH=""
for _ in $(seq 1 40); do
    H3=$(placer_cow_health)
    lline=$(info 260 100 20)
    PH=$(ctl state | jq -r '.player.health // empty')
    if [ "$H3" = "4.0" ] && [ "$(energy_of "$lline")" = 0 ] && [ "$PH" = "20.0" ]; then
        PLACER3=1
        break
    fi
    ctl wait 3
done
echo "  placer after hit 3: cow ${H3:-unread}, player ${PH:-unread}; coil: $lline"
[ "$PLACER3" = 1 ] || fail "the placer was not spared on hit 3 (cow 6.0 -> 4.0, coil 40 -> 0 FE, placer 20.0): cow ${H3:-unread}, player ${PH:-unread}, $lline"
echo "  placer hit 3 parsed exact (40 -> 0 FE, cow 6.0 -> 4.0, placer 20.0 kept over three hits)"
# Out-of-box and unpowered controls for the placer rig.
ctl command "tp @s 269.5 101 20.5" >/dev/null
ctl wait 6
HO=$(placer_cow_health)
echo "  placer out-of-box cow health: ${HO:-unread}"
[ "$HO" = "10.0" ] || fail "the placer rig's out-of-box cow took damage: ${HO:-unread}"
ctl command "tp @s 261.5 101 20.5" >/dev/null
ctl wait 6
lline=$(info 260 100 20)
TA=$(sed -nE 's/.*ticks ([0-9]+),.*/\1/p' <<<"$lline")
HA=$(placer_cow_health)
ctl wait 25
lline=$(info 260 100 20)
TB=$(sed -nE 's/.*ticks ([0-9]+),.*/\1/p' <<<"$lline")
HB=$(placer_cow_health)
PH=$(ctl state | jq -r '.player.health // empty')
echo "  placer unpowered window: cow ${HA:-unread} -> ${HB:-unread}, ticks ${TA:-?} -> ${TB:-?}, player ${PH:-unread}; coil: $lline"
[ "$HB" = "$HA" ] || fail "the unpowered placer coil hurt its cow: cow ${HA:-unread} -> ${HB:-unread}"
[ "$TB" = "$TA" ] || fail "the unpowered placer coil's counter advanced: ticks ${TA:-?} -> ${TB:-?}"
[ "$PH" = "20.0" ] || fail "the placer took damage while unpowered: $PH"
echo "  placer controls inert (out cow 10.0, in cow frozen at ${HB}, ticks frozen at ${TB}, placer 20.0)"
# Non-placer differential: the same player under a setblock-placed coil.
ctl command "setblock 260 100 20 minecraft:air" >/dev/null
ctl wait 6
ctl command "setblock 260 100 20 extended_industrialization:lethal_tesla_coil" >/dev/null
ctl wait 6
lline=$(info 260 100 20)
echo "  differential coil fresh: $lline"
case "$lline" in
    *"range 2, placer none"*) ;;
    *) fail "the setblock coil recorded a placer: $lline" ;;
esac
say "extended_industrialization lethalplayers 260 100 20 on"
REPLY=$(wait_chat "Lethal coil players damage set to on.")
echo "  lethalplayers: $REPLY"
# Exactly 40 FE: one hit can ever land, so the cow cannot take a second
# hit between the health reads (the 120 FE form raced this in the red rig).
say "extended_industrialization energy 40 260 100 20"
REPLY=$(wait_chat "Energy set to 40 FE.")
echo "  energy: $REPLY"
PH=""
for _ in $(seq 1 40); do
    PH=$(ctl state | jq -r '.player.health // empty')
    lline=$(info 260 100 20)
    if [ "$PH" = "18.0" ] && [ "$(energy_of "$lline")" = 0 ]; then
        break
    fi
    ctl wait 3
done
H4=$(placer_cow_health)
echo "  non-placer after the differential hit: player ${PH:-unread}, cow ${H4:-unread}; coil: $lline"
[ "$PH" = "18.0" ] || fail "the non-placer player was not hurt 20.0 -> 18.0 with the toggle on: $PH"
[ "$H4" = "2.0" ] || fail "the differential hit did not take the cow 4.0 -> 2.0 for 40 FE: ${H4:-unread}, $lline"
echo "  non-placer differential parsed exact (coil 40 -> 0 FE, player 20.0 -> 18.0, cow 4.0 -> 2.0)"
# Fake-player credit (slice 36, deviation 39 remainder): hand-place the coil
# again so a placer is recorded, heal the placer to 20.0, and spend exactly
# one hit (40 FE): the in-box cow (at 2.0 from the differential) dies, the
# placer keeps 20.0, and the readout's fake credit parses exact against the
# coil BE's saved placer string.
echo "== the lethal coil fake player: the kill credits Tesla <placer UUID> =="
ctl command "setblock 260 100 20 minecraft:air" >/dev/null
ctl wait 6
ctl command "give @s extended_industrialization:lethal_tesla_coil" >/dev/null
ctl wait 6
ctl command "tp @s 260.5 101 19.5" >/dev/null
ctl wait 6
echo "  place fake-credit coil reply: $(ctl place 260 100 20 --item extended_industrialization:lethal_tesla_coil)"
ctl wait 8
got=$(ctl block 260 100 20 | jq -r '.name // .block // empty')
echo "  block(260,100,20) after the hand placement: $got"
[ "$got" = "extended_industrialization:lethal_tesla_coil" ] || fail "the hand placement put no lethal coil at 260,100,20: $got"
lline=$(info 260 100 20)
echo "  fake-credit coil fresh: $lline"
case "$lline" in
    *"range 2, placer recorded"*) ;;
    *) fail "the hand placement did not record the placer on the coil: $lline" ;;
esac
ctl command "effect give @s minecraft:instant_health 1 10 true" >/dev/null
ctl wait 6
PH=$(ctl state | jq -r '.player.health // empty')
echo "  placer health restored before the kill window: $PH"
[ "$PH" = "20.0" ] || fail "the fake-credit rig could not restore the player to 20.0: $PH"
ctl command "tp @s 261.5 101 20.5" >/dev/null
ctl wait 6
say "extended_industrialization lethalplayers 260 100 20 on"
REPLY=$(wait_chat "Lethal coil players damage set to on.")
echo "  lethalplayers: $REPLY"
say "extended_industrialization energy 40 260 100 20"
REPLY=$(wait_chat "Energy set to 40 FE.")
echo "  energy: $REPLY"
FAKE_KILL=0
H5=""
PH=""
for _ in $(seq 1 60); do
    H5=$(placer_cow_health)
    PH=$(ctl state | jq -r '.player.health // empty')
    lline=$(info 260 100 20)
    if [ -z "$H5" ] && [ "$PH" = "20.0" ] && [ "$(energy_of "$lline")" = 0 ]; then
        FAKE_KILL=1
        break
    fi
    ctl wait 3
done
echo "  after the fake-credit hit: cow ${H5:-gone}, player ${PH:-unread}; coil: $lline"
[ "$FAKE_KILL" = 1 ] || fail "the in-box cow did not die for exactly 40 FE with the placer kept (cow ${H5:-gone}, player ${PH:-unread}, coil $lline)"
FAKE_UUID=$(sed -nE 's/.*fake Tesla ([0-9a-f-]{36}),.*/\1/p' <<<"$lline")
PREPLY=$(ctl command "data get block 260 100 20 placer" 2>&1 || true)
echo "  saved placer data: $PREPLY"
PUUID=$(grep -oE '[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}' <<<"$PREPLY" | head -1)
echo "  fake credit parsed: Tesla ${FAKE_UUID:-unread}; saved placer: ${PUUID:-unread}"
if [ "$SELFTEST" = fakeplayer ]; then
    [ "$FAKE_UUID" != "$PUUID" ] \
        || fail "SELFTEST: the lethal coil credited fake Tesla $FAKE_UUID (the recorded placer $PUUID) as its cow died for exactly 40 FE, so the credit assertion is alive"
fi
[ -n "$FAKE_UUID" ] && [ "$FAKE_UUID" = "$PUUID" ] \
    || fail "the kill credit is not the fake player named for the recorded placer: fake Tesla ${FAKE_UUID:-unread}, saved placer ${PUUID:-unread} ($lline)"
echo "  fake-player credit parsed exact (fake Tesla $FAKE_UUID == saved placer, cow died 40 -> 0 FE spent, placer 20.0 kept)"
ctl command "setblock 260 100 20 minecraft:air" >/dev/null
ctl command "gamemode creative" >/dev/null
ctl wait 4
echo "  placer rig done (hand coil removed, differential coil removed, creative restored)"
# Enchantment module (slice 38, deviation 39 remainder): the looting module
# fits the coil's slot by hand use and surcharges every hit by 320 FE at
# the fixed LV tier (32 EU fallback) - 360 FE a hit instead of 40 - while
# the kill still credits fake Tesla <placer UUID> with killcrit mismatch
# after the cow and the placer kept at 20.0. A module-less hand coil is
# the plain 40 FE control. SELFTEST=enchantmodule flips the 360 assert.
killcrit_of() { sed -nE 's/.*killcrit ([a-z]+),.*/\1/p' <<<"$1"; }
echo "== the lethal coil enchantment module: fitted surcharge 360 FE a hit =="
ctl command "gamemode survival" >/dev/null
ctl wait 4
ctl command "give @s extended_industrialization:lethal_tesla_coil" >/dev/null
ctl wait 6
ctl command "tp @s 260.5 101 19.5" >/dev/null
ctl wait 6
echo "  place module coil reply: $(ctl place 260 100 20 --item extended_industrialization:lethal_tesla_coil)"
ctl wait 8
got=$(ctl block 260 100 20 | jq -r '.name // .block // empty')
echo "  block(260,100,20) after the hand placement: $got"
[ "$got" = "extended_industrialization:lethal_tesla_coil" ] || fail "the hand placement put no lethal coil at 260,100,20: $got"
ctl command "give @s extended_industrialization:looting_module" >/dev/null
ctl wait 6
MOD_N=$(ctl inventory | jq -r '.counts["extended_industrialization:looting_module"] // 0')
echo "  looting modules in inventory: $MOD_N"
[ "$MOD_N" = 1 ] || fail "the looting module did not give: $MOD_N"
for _ in 1 2 3; do
    ctl select extended_industrialization:looting_module >/dev/null 2>&1 || true
    ctl wait 4
    SEL_HELD=$(ctl inventory | jq -r '.held.item // empty')
    [ "$SEL_HELD" = "extended_industrialization:looting_module" ] && break
done
echo "  held after select: $SEL_HELD"
[ "$SEL_HELD" = "extended_industrialization:looting_module" ] \
    || fail "the looting module was not selected in the hand: $SEL_HELD"
ctl command "tp @s 260.5 101 19.5" >/dev/null
ctl wait 6
ctl interact 260 100 20 up >/dev/null 2>&1 || true
ctl wait 8
MOD_N=$(ctl inventory | jq -r '.counts["extended_industrialization:looting_module"] // 0')
echo "  looting modules after the right-click: $MOD_N"
[ "$MOD_N" = 0 ] || fail "the right-click did not consume the module from the hand: $MOD_N"
lline=$(info 260 100 20)
echo "  module coil fresh: $lline"
case "$lline" in
    *"placer recorded, fake Tesla "*"killcrit none, module extended_industrialization:looting_module, "*) ;;
    *) fail "the fitted coil does not read placer/fake/killcrit/module exact: $lline" ;;
esac
case "$lline" in
    *"at 360 FE"*) ;;
    *) fail "the fitted coil does not read the 360 FE tick cost: $lline" ;;
esac
ctl command "effect give @s minecraft:instant_health 1 10 true" >/dev/null
ctl wait 6
PH=$(ctl state | jq -r '.player.health // empty')
[ "$PH" = "20.0" ] || fail "the module rig could not restore the placer to 20.0: $PH"
ctl command "tp @s 261.5 101 20.5" >/dev/null
ctl wait 6
REPLY=$(ctl command "summon minecraft:cow 262 100 20 {NoAI:1b}" 2>&1 || true)
echo "  summon module cow: $REPLY"
ctl wait 6
say "extended_industrialization lethalplayers 260 100 20 on"
REPLY=$(wait_chat "Lethal coil players damage set to on.")
echo "  lethalplayers: $REPLY"
say "extended_industrialization energy 1800 260 100 20"
REPLY=$(wait_chat "Energy set to 1800 FE.")
echo "  energy: $REPLY"
MOD1_DONE=0
SPENT1=""
for _ in $(seq 1 40); do
    lline=$(info 260 100 20)
    if [ "$(energy_of "$lline")" = 1440 ]; then
        MOD1_DONE=1
        SPENT1=360
        break
    fi
    ctl wait 2
done
H8=$(placer_cow_health)
PH=$(ctl state | jq -r '.player.health // empty')
echo "  module after hit 1: cow ${H8:-unread}, player ${PH:-unread}; coil: $lline"
if [ "$SELFTEST" = enchantmodule ]; then
    [ "$SPENT1" != "360" ] \
        || fail "SELFTEST: the fitted module surcharged the first hit by exactly 360 FE (1800 -> 1440, cow ${H8:-unread}), so the surcharge assertion is alive"
fi
[ "$MOD1_DONE" = 1 ] && [ "$H8" = "8.0" ] && [ "$PH" = "20.0" ] \
    || fail "the fitted module's first hit did not spend exactly 360 FE (1800 -> 1440, cow 10.0 -> 8.0, placer 20.0): cow ${H8:-unread}, player ${PH:-unread}, $lline"
echo "  module hit 1 parsed exact (1800 -> 1440 FE = 360 spent, cow 10.0 -> 8.0, placer 20.0 kept, readout at 360 FE)"
MOD_DONE=0
H8=""
PH=""
for _ in $(seq 1 80); do
    H8=$(placer_cow_health)
    PH=$(ctl state | jq -r '.player.health // empty')
    lline=$(info 260 100 20)
    if [ -z "$H8" ] && [ "$PH" = "20.0" ] && [ "$(energy_of "$lline")" = 0 ]; then
        MOD_DONE=1
        break
    fi
    ctl wait 3
done
echo "  after the module kill: cow ${H8:-gone}, player ${PH:-unread}; coil: $lline"
[ "$MOD_DONE" = 1 ] || fail "the module cow did not die at 360 FE a hit with the placer kept (cow ${H8:-gone}, player ${PH:-unread}, coil $lline)"
PROBE=$(say "extended_industrialization killprobe 260 100 20"; ctl wait 4; ctl messages 20 | jq -r '.chat[]' | grep -F 'killprobe at' | tail -1)
echo "  killprobe: ${PROBE:-no reply}"
[ "$(killcrit_of "$lline")" = "mismatch" ] \
    || fail "the module kill did not fire the criterion on the placer (killcrit mismatch): $lline"
case "$lline" in
    *"fake Tesla "*) ;;
    *) fail "the module kill lost the fake credit readout: $lline" ;;
esac
echo "  module kill parsed exact (1800 FE spent over five 360 hits, fake Tesla credit kept, killcrit mismatch, placer 20.0)"
# Module-less control: a second hand coil with no module fitted pays the
# plain 40 FE a hit.
ctl command "setblock 260 100 20 minecraft:air" >/dev/null
ctl wait 6
ctl command "give @s extended_industrialization:lethal_tesla_coil" >/dev/null
ctl wait 6
ctl command "tp @s 260.5 101 19.5" >/dev/null
ctl wait 6
echo "  place module-less coil reply: $(ctl place 260 100 20 --item extended_industrialization:lethal_tesla_coil)"
ctl wait 8
lline=$(info 260 100 20)
echo "  module-less coil fresh: $lline"
case "$lline" in
    *"at 40 FE"*"placer recorded, fake Tesla "*"killcrit none, module none,"*) ;;
    *) fail "the module-less coil does not read placer/fake/killcrit/module/40FE exact: $lline" ;;
esac
ctl command "effect give @s minecraft:instant_health 1 10 true" >/dev/null
ctl wait 6
ctl command "tp @s 261.5 101 20.5" >/dev/null
ctl wait 6
REPLY=$(ctl command "summon minecraft:cow 262 100 20 {NoAI:1b}" 2>&1 || true)
echo "  summon module-less cow: $REPLY"
ctl wait 6
say "extended_industrialization lethalplayers 260 100 20 on"
REPLY=$(wait_chat "Lethal coil players damage set to on.")
echo "  lethalplayers: $REPLY"
say "extended_industrialization energy 200 260 100 20"
REPLY=$(wait_chat "Energy set to 200 FE.")
echo "  energy: $REPLY"
MOD2_DONE=0
H9=""
PH=""
for _ in $(seq 1 80); do
    H9=$(placer_cow_health)
    PH=$(ctl state | jq -r '.player.health // empty')
    lline=$(info 260 100 20)
    if [ -z "$H9" ] && [ "$PH" = "20.0" ] && [ "$(energy_of "$lline")" = 0 ]; then
        MOD2_DONE=1
        break
    fi
    ctl wait 3
done
echo "  after the module-less kill: cow ${H9:-gone}, player ${PH:-unread}; coil: $lline"
[ "$MOD2_DONE" = 1 ] || fail "the module-less cow did not die at plain 40 FE a hit with the placer kept (cow ${H9:-gone}, player ${PH:-unread}, coil $lline)"
[ "$(killcrit_of "$lline")" = "mismatch" ] \
    || fail "the module-less kill did not fire the criterion on the placer (killcrit mismatch): $lline"
echo "  module-less control parsed exact (200 FE over five plain 40 hits, killcrit mismatch, placer 20.0)"
ctl command "setblock 260 100 20 minecraft:air" >/dev/null
ctl command "gamemode creative" >/dev/null
ctl wait 4
echo "  enchantmodule rig done (fitted and module-less coils removed, creative restored)"
# Kill advancement (slice 37, deviation 39 remainder): on a lethal kill the
# coil fires extended_industrialization:killed_by_lethal_tesla_coil on the
# REAL placer (upstream LethalTeslaCoilComponent:133-142) and the criterion
# test's verdict persists as the readout's killcrit word. A cow kill fires
# it but the shipped kill_wither entity predicate (type wither) refuses:
# killcrit mismatch. A wither kill matches: killcrit passed (the game's
# player predicate then grants). A setblock coil (placer none) fires on
# nobody: killcrit none. SELFTEST=killadvancement flips the passed assert.
echo "== the lethal coil kill advancement: the criterion fires on the real placer =="
killcrit_of() { sed -nE 's/.*killcrit ([a-z]+),.*/\1/p' <<<"$1"; }
ctl command "gamemode survival" >/dev/null
ctl wait 4
ctl command "give @s extended_industrialization:lethal_tesla_coil" >/dev/null
ctl wait 6
ctl command "tp @s 260.5 101 19.5" >/dev/null
ctl wait 6
echo "  place killcrit coil reply: $(ctl place 260 100 20 --item extended_industrialization:lethal_tesla_coil)"
ctl wait 8
got=$(ctl block 260 100 20 | jq -r '.name // .block // empty')
echo "  block(260,100,20) after the hand placement: $got"
[ "$got" = "extended_industrialization:lethal_tesla_coil" ] || fail "the hand placement put no lethal coil at 260,100,20: $got"
lline=$(info 260 100 20)
echo "  killcrit coil fresh: $lline"
case "$lline" in
    *"placer recorded, fake Tesla "*) ;;
    *) fail "the killcrit coil did not record the placer with its fake readout: $lline" ;;
esac
[ "$(killcrit_of "$lline")" = "none" ] || fail "a fresh coil already credits a kill criterion: $lline"
ctl command "effect give @s minecraft:instant_health 1 10 true" >/dev/null
ctl wait 6
PH=$(ctl state | jq -r '.player.health // empty')
[ "$PH" = "20.0" ] || fail "the killcrit rig could not restore the placer to 20.0: $PH"
ctl command "tp @s 261.5 101 20.5" >/dev/null
ctl wait 6
REPLY=$(ctl command "summon minecraft:cow 262 100 20 {NoAI:1b}" 2>&1 || true)
echo "  summon killcrit cow: $REPLY"
ctl wait 6
say "extended_industrialization lethalplayers 260 100 20 on"
REPLY=$(wait_chat "Lethal coil players damage set to on.")
echo "  lethalplayers: $REPLY"
say "extended_industrialization energy 200 260 100 20"
REPLY=$(wait_chat "Energy set to 200 FE.")
echo "  energy: $REPLY"
KC_DONE=0
H6=""
PH=""
for _ in $(seq 1 80); do
    H6=$(placer_cow_health)
    PH=$(ctl state | jq -r '.player.health // empty')
    lline=$(info 260 100 20)
    if [ -z "$H6" ] && [ "$PH" = "20.0" ] && [ "$(energy_of "$lline")" = 0 ]; then
        KC_DONE=1
        break
    fi
    ctl wait 3
done
echo "  after the cow kill: cow ${H6:-gone}, player ${PH:-unread}; coil: $lline"
[ "$KC_DONE" = 1 ] || fail "the killcrit cow did not die at exactly 40 FE a hit (5 hits, 200 FE) with the placer kept (cow ${H6:-gone}, player ${PH:-unread}, coil $lline)"
[ "$(killcrit_of "$lline")" = "mismatch" ] \
    || fail "the cow kill did not fire the criterion on the placer with the wither predicate refusing it (killcrit mismatch): $lline"
echo "  cow killcrit mismatch parsed exact (trigger fired on the placer, wither entity predicate refused the cow, placer 20.0 kept)"
# Wither leg: the same coil (toggle still on) spends 40 FE on a wither
# brought to 2 HP and held in the box; the criterion matches and passes.
ctl command "gamemode creative" >/dev/null
ctl wait 4
ctl command "tp @s 262.5 101 20.5" >/dev/null
ctl wait 6
REPLY=$(ctl command "summon minecraft:wither 260.5 101 20.5 {NoAI:1b}" 2>&1 || true)
echo "  summon killcrit wither: $REPLY"
ctl wait 240
REPLY=$(ctl command "damage @e[type=minecraft:wither,limit=1] 298" 2>&1 || true)
echo "  damage wither to 2 HP: $REPLY"
ctl wait 6
WH=$(ctl entities 8 minecraft:wither | jq -r '.entities[0].health // empty' 2>/dev/null || true)
echo "  wither health after the damage: ${WH:-unread}"
say "extended_industrialization energy 40 260 100 20"
REPLY=$(wait_chat "Energy set to 40 FE.")
echo "  energy: $REPLY"
KC2_DONE=0
for _ in $(seq 1 60); do
    ctl command "tp @e[type=minecraft:wither,limit=1] 260.5 101 20.5" >/dev/null 2>&1 || true
    ctl wait 4
    lline=$(info 260 100 20)
    PH=$(ctl state | jq -r '.player.health // empty')
    if [ "$(killcrit_of "$lline")" = "passed" ] && [ "$PH" = "20.0" ]; then
        KC2_DONE=1
        break
    fi
    if [ "$(energy_of "$lline")" = 0 ]; then
        say "extended_industrialization energy 40 260 100 20"
        REPLY=$(wait_chat "Energy set to 40 FE.")
    fi
done
echo "  after the wither kill window: player ${PH:-unread}; coil: $lline"
if [ "$SELFTEST" = killadvancement ]; then
    [ "$KC2_DONE" = 0 ] \
        || fail "SELFTEST: the wither kill fired the criterion on the placer and it passed (killcrit ${lline}), so the criterion assertion is alive"
fi
[ "$KC2_DONE" = 1 ] || fail "the wither kill did not pass the criterion on the placer (killcrit passed, placer 20.0): $lline"
echo "  wither killcrit passed parsed exact (criterion fired on the real placer and matched, placer 20.0 kept)"
# Setblock differential: no placer recorded, so the kill credits nobody.
ctl command "setblock 260 100 20 minecraft:air" >/dev/null
ctl wait 6
ctl command "setblock 260 100 20 extended_industrialization:lethal_tesla_coil" >/dev/null
ctl wait 6
lline=$(info 260 100 20)
echo "  killcrit differential coil fresh: $lline"
case "$lline" in
    *"placer none, fake none, killcrit none"*) ;;
    *) fail "the setblock killcrit coil does not read placer/fake/killcrit none: $lline" ;;
esac
ctl command "gamemode survival" >/dev/null
ctl wait 4
ctl command "effect give @s minecraft:instant_health 1 10 true" >/dev/null
ctl wait 6
PH=$(ctl state | jq -r '.player.health // empty')
[ "$PH" = "20.0" ] || fail "the killcrit differential rig could not restore the player to 20.0: $PH"
# The wither leg's skulls can hole the rig floor; rebuild it so the
# survival player stands in the box for the differential hit.
ctl command "fill 258 99 18 264 99 22 minecraft:stone" >/dev/null
ctl wait 6
ctl command "tp @s 261.5 101 20.5" >/dev/null
ctl wait 6
REPLY=$(ctl command "summon minecraft:cow 262 100 20 {NoAI:1b}" 2>&1 || true)
echo "  summon killcrit differential cow: $REPLY"
ctl wait 6
say "extended_industrialization lethalplayers 260 100 20 on"
REPLY=$(wait_chat "Lethal coil players damage set to on.")
echo "  lethalplayers: $REPLY"
echo "  differential player state before the window: $(ctl state)"
say "extended_industrialization energy 200 260 100 20"
REPLY=$(wait_chat "Energy set to 200 FE.")
echo "  energy: $REPLY"
KC3_DONE=0
H7=""
PH=""
for _ in $(seq 1 80); do
    H7=$(placer_cow_health)
    PH=$(ctl state | jq -r '.player.health // empty')
    lline=$(info 260 100 20)
    if [ -z "$H7" ] && [ "$(energy_of "$lline")" = 0 ]; then
        KC3_DONE=1
        break
    fi
    ctl wait 3
done
echo "  after the differential kill: cow ${H7:-gone}, player ${PH:-unread}; coil: $lline"
[ "$KC3_DONE" = 1 ] || fail "the setblock differential cow did not die at exactly 40 FE a hit (cow ${H7:-gone}, player ${PH:-unread}, coil $lline)"
[ "$(killcrit_of "$lline")" = "none" ] \
    || fail "the placerless kill credited somebody (killcrit none expected): $lline"
[ "${PH:-20.0}" != "20.0" ] \
    || fail "the placerless differential never hurt the player in the box (player still ${PH:-unread}; state $(ctl state)): $lline"
echo "  differential killcrit none parsed exact (placerless kill credited nobody, player hurt ${PH} as a non-placer)"
ctl command "setblock 260 100 20 minecraft:air" >/dev/null
ctl command "gamemode creative" >/dev/null
ctl wait 4
echo "  killadvancement rig done (hand coil and differential coil removed, creative restored)"
# Temp row for the winding/polished breaks in the final section.
ctl command "setblock 86 100 44 extended_industrialization:polished_silver_machine_casing" >/dev/null
ctl command "setblock 88 100 44 extended_industrialization:copper_tesla_winding" >/dev/null
ctl command "setblock 90 100 44 extended_industrialization:electrum_tesla_winding" >/dev/null
ctl command "setblock 92 100 44 extended_industrialization:aluminum_tesla_winding" >/dev/null
ctl command "setblock 94 100 44 extended_industrialization:annealed_copper_tesla_winding" >/dev/null
ctl command "setblock 96 100 44 extended_industrialization:superconductor_tesla_winding" >/dev/null
ctl wait 6

echo "== the large configurable chest: 54 pipe slots, a closed slot refused, auto-extract east =="
# Source chest at (145,100,20) with its east neighbour the target chest at
# (146,100,20); a third chest at (149,100,20) carries the closed-slot refusal
# and a fourth at (151,100,20) the all-closed control. Upstream's chest is
# one 54-slot pool open on every face — the per-face modes the slice brief
# assumed do not exist in the jar (deviation 40) — so the push enters
# through the west face's item capability and the configured output face
# (east) is where the tick pushes to.
ctl command "fill 143 99 18 153 99 24 minecraft:stone" >/dev/null
ctl command "fill 143 100 18 153 103 24 minecraft:air" >/dev/null
ctl command "tp @s 145.5 101 20.5" >/dev/null
ctl wait 6
ctl command "setblock 145 100 20 extended_industrialization:large_configurable_chest" >/dev/null
ctl command "setblock 146 100 20 extended_industrialization:large_configurable_chest" >/dev/null
ctl command "setblock 149 100 20 extended_industrialization:large_configurable_chest" >/dev/null
ctl command "setblock 151 100 20 extended_industrialization:large_configurable_chest" >/dev/null
ctl wait 10
sline=$(info 145 100 20)
echo "  chest info: $sline"
[ "$(chest_filled_of "$sline")" = 0 ] || fail "a fresh chest is not empty: $sline"
[ "$(chest_output_of "$sline")" = north ] || fail "a fresh chest's output is not north: $sline"
[ "$(chest_extract_of "$sline")" = no ] || fail "a fresh chest's auto-extract is not off: $sline"
[ "$(chest_slot_of "$sline" 53)" = empty ] || fail "slot 53 is not the 54-slot pool's last slot: $sline"
# Push five cobblestone in through the west face's item capability.
say "extended_industrialization itemput 5 145 100 20 west cobblestone"
REPLY=$(wait_chat "Inserted 5 of minecraft:cobblestone through the west face.")
echo "  itemput: $REPLY"
ctl wait 4
sline=$(info 145 100 20)
echo "  source chest after the push: $sline"
[ "$(chest_slot_of "$sline" 0)" = "minecraft:cobblestone x5" ] || fail "the west-face push did not land in slot 0: $sline"
[ "$(chest_filled_of "$sline")" = 1 ] || fail "the source chest holds more than the pushed stack: $sline"
# Extract-off control: the toggle is still off, so the tick moves nothing
# into the east neighbour however long it runs.
ctl wait 20
tline=$(info 146 100 20)
echo "  target chest while extract is off: $tline"
[ "$(chest_filled_of "$tline")" = 0 ] || fail "the target took items with auto-extract off: $tline"
sline=$(info 145 100 20)
[ "$(chest_slot_of "$sline" 0)" = "minecraft:cobblestone x5" ] || fail "the source lost its stack with auto-extract off: $sline"
echo "  with auto-extract off the west-face stack stays in slot 0 and the east neighbour stays empty"
# Closed-slot refusal: slot 0 of the third chest configured closed. The
# capability insert refuses that slot, so the stack lands in slot 1.
say "extended_industrialization chestslot 0 149 100 20 closed"
REPLY=$(wait_chat "Chest slot 0 set to closed.")
echo "  chestslot: $REPLY"
say "extended_industrialization itemput 3 149 100 20 west cobblestone"
REPLY=$(wait_chat "Inserted 3 of minecraft:cobblestone through the west face.")
echo "  itemput into the partly closed chest: $REPLY"
ctl wait 4
cline=$(info 149 100 20)
echo "  partly closed chest: $cline"
[ "$(chest_slot_of "$cline" 0)" = empty ] || fail "the closed slot 0 took the capability insert: $cline"
[ "$(chest_slot_of "$cline" 1)" = "minecraft:cobblestone x3" ] || fail "the refused stack did not land in slot 1: $cline"
echo "  the closed slot refused the capability insert (slot 0 empty, stack in slot 1)"
# All-closed control: every slot closed, the same west-face push stores
# nothing.
for slot in $(seq 0 53); do
    say "extended_industrialization chestslot $slot 151 100 20 closed"
done
ctl wait 10
say "extended_industrialization itemput 4 151 100 20 west cobblestone"
REPLY=$(wait_chat "Inserted 0 of minecraft:cobblestone through the west face.")
echo "  itemput into the all-closed chest: $REPLY"
ctl wait 4
aline=$(info 151 100 20)
echo "  all-closed chest: $aline"
[ "$(chest_filled_of "$aline")" = 0 ] || fail "the all-closed chest stored the push: $aline"
echo "  an all-closed chest stores nothing through the capability"
# Configure output east with extract on: the tick pushes slot 0's stack
# into the east neighbour's slot 0.
say "extended_industrialization chestout 145 100 20 east on"
REPLY=$(wait_chat "Chest output set to east, extract yes.")
echo "  chestout: $REPLY"
CHEST_DONE=0
for _ in $(seq 1 30); do
    tline=$(info 146 100 20)
    if [ "$(chest_slot_of "$tline" 0)" = "minecraft:cobblestone x5" ]; then
        CHEST_DONE=1
        break
    fi
    ctl wait 4
done
sline=$(info 145 100 20)
echo "  source chest after the east pushes: $sline"
echo "  target chest after the east pushes: $tline"
if [ "$SELFTEST" = chest ]; then
    [ "$CHEST_DONE" = 0 ] \
        || fail "SELFTEST: the configured east output auto-extracted 5 cobblestone from slot 0 into the neighbour's slot 0, so the assertion is alive"
fi
[ "$CHEST_DONE" = 1 ] || fail "the east-configured auto-extract never moved the stack: $tline"
[ "$(chest_slot_of "$sline" 0)" = empty ] || fail "the source slot 0 was not emptied by the tick: $sline"
[ "$(chest_filled_of "$sline")" = 0 ] || fail "the source chest still holds items after the pushes: $sline"
[ "$(chest_output_of "$sline")" = east ] || fail "the source chest does not read back output east: $sline"
[ "$(chest_extract_of "$sline")" = yes ] || fail "the source chest does not read back extract yes: $sline"
[ "$(chest_filled_of "$tline")" = 1 ] || fail "the target chest holds more than the moved stack: $tline"
echo "  input -> storage -> output parsed exact (west push slot 0 x5, east tick emptied it, target slot 0 x5)"
# The stacks leave again through the item capability.
say "extended_industrialization itemtake 5 146 100 20 west cobblestone"
REPLY=$(wait_chat "Extracted 5 of minecraft:cobblestone through the west face.")
echo "  itemtake: $REPLY"
ctl wait 4
tline=$(info 146 100 20)
echo "  target chest after the take: $tline"
[ "$(chest_filled_of "$tline")" = 0 ] || fail "the take did not empty the target chest through the capability: $tline"
echo "  the moved stack left again through the item capability"
# Slot lock (slice 40, deviation 40 part): slot 0 locked to cobblestone
# admits cobblestone and refuses stone (which falls to slot 1); clearing
# the lock admits stone into slot 0 again. SELFTEST=chestlock flips the
# locked-refusal assert.
echo "== the large configurable chest lock: a locked slot admits only its item =="
say "extended_industrialization chestout 145 100 20 north off"
REPLY=$(wait_chat "extract no")
echo "  chestout off: $REPLY"
say "extended_industrialization chestlock 0 145 100 20 cobblestone"
REPLY=$(wait_chat "Chest slot 0 locked to minecraft:cobblestone.")
echo "  chestlock: $REPLY"
sline=$(info 145 100 20)
echo "  chest lock fresh: $sline"
case "$sline" in
    *"locks [0=minecraft:cobblestone]"*) ;;
    *) fail "the locked slot does not read back in the info line: $sline" ;;
esac
say "extended_industrialization itemput 5 145 100 20 west cobblestone"
REPLY=$(wait_chat "Inserted 5 of minecraft:cobblestone through the west face.")
echo "  itemput locked match: $REPLY"
ctl wait 4
sline=$(info 145 100 20)
echo "  locked slot after the cobble push: $sline"
[ "$(chest_slot_of "$sline" 0)" = "minecraft:cobblestone x5" ] \
    || fail "the locked slot did not admit its cobblestone: $sline"
say "extended_industrialization itemtake 5 145 100 20 west cobblestone"
REPLY=$(wait_chat "Extracted 5 of minecraft:cobblestone through the west face.")
echo "  itemtake locked slot: $REPLY"
ctl wait 4
say "extended_industrialization itemput 3 145 100 20 west stone"
REPLY=$(wait_chat "Inserted 3 of minecraft:stone through the west face.")
echo "  itemput locked mismatch: $REPLY"
ctl wait 4
sline=$(info 145 100 20)
echo "  locked slot after the stone push: $sline"
LOCK_REFUSED=0
if [ "$(chest_slot_of "$sline" 0)" = "empty" ] && [ "$(chest_slot_of "$sline" 1)" = "minecraft:stone x3" ]; then
    LOCK_REFUSED=1
fi
if [ "$SELFTEST" = chestlock ]; then
    [ "$LOCK_REFUSED" = 0 ] \
        || fail "SELFTEST: the locked slot refused stone into slot 1 (slot 0 empty, slot 1 stone x3), so the lock assertion is alive"
fi
[ "$LOCK_REFUSED" = 1 ] \
    || fail "the locked slot did not refuse the mismatched stone (slot 0 empty, slot 1 stone x3 expected): $sline"
echo "  locked refusal parsed exact (stone fell to slot 1, locked slot 0 stayed empty)"
say "extended_industrialization chestlock 0 145 100 20 none"
REPLY=$(wait_chat "Chest slot 0 lock cleared.")
echo "  chestlock clear: $REPLY"
say "extended_industrialization itemput 2 145 100 20 west stone"
REPLY=$(wait_chat "Inserted 2 of minecraft:stone through the west face.")
echo "  itemput unlocked: $REPLY"
ctl wait 4
sline=$(info 145 100 20)
echo "  unlocked slot after the stone push: $sline"
[ "$(chest_slot_of "$sline" 0)" = "minecraft:stone x2" ] \
    || fail "the unlocked slot did not admit stone again: $sline"
echo "  unlocked differential parsed exact (cleared lock admits stone into slot 0)"

echo "== the universal transformer: LV->LV drains west only, LV->MV step-up feeds the output face =="
# Box A at (157,100,20): LV receiver west (156,100,20), MV hatch east
# (158,100,20), LV receiver north (157,100,19). Box B at (161,100,20):
# MV hatch west (160,100,20), MV hatch east (162,100,20), LV receiver
# north (161,100,19). Upstream's tiers gate by the neighbour's cable tier
# and route by step direction (notes.md slice 18); here a neighbour's tier
# is its block's own (receiver LV, hatch by tier).
ctl command "fill 154 99 17 164 99 24 minecraft:stone" >/dev/null
ctl command "fill 154 100 17 164 103 24 minecraft:air" >/dev/null
ctl command "tp @s 157.5 101 20.5" >/dev/null
ctl wait 6
ctl command "setblock 157 100 20 extended_industrialization:universal_transformer" >/dev/null
ctl command "setblock 156 100 20 extended_industrialization:tesla_receiver" >/dev/null
ctl command "setblock 158 100 20 extended_industrialization:mv_tesla_receiver_hatch" >/dev/null
ctl command "setblock 157 100 19 extended_industrialization:tesla_receiver" >/dev/null
ctl command "setblock 161 100 20 extended_industrialization:universal_transformer" >/dev/null
ctl command "setblock 160 100 20 extended_industrialization:mv_tesla_receiver_hatch" >/dev/null
ctl command "setblock 162 100 20 extended_industrialization:mv_tesla_receiver_hatch" >/dev/null
ctl command "setblock 161 100 19 extended_industrialization:tesla_receiver" >/dev/null
ctl wait 10
xline=$(info 157 100 20)
echo "  transformer A info: $xline"
[ "$(energy_of "$xline")" = 0 ] || fail "a fresh transformer holds FE: $xline"
[ "$(capacity_of "$xline")" = 64000 ] || fail "a fresh LV/LV transformer's capacity is not 64000 FE: $xline"
[ "$(transformer_from_of "$xline")" = lv ] || fail "a fresh transformer's from tier is not lv: $xline"
[ "$(transformer_to_of "$xline")" = lv ] || fail "a fresh transformer's to tier is not lv: $xline"
[ "$(chest_output_of "$xline")" = north ] || fail "a fresh transformer's output is not north: $xline"
[ "$(transformer_routing_of "$xline")" = step-down ] || fail "an equal-tier transformer does not read step-down: $xline"
# Fill box A's store through the energy capability, as a cable would.
say "extended_industrialization energypush 25600 157 100 20 south"
REPLY=$(wait_chat "Inserted 25600 FE through the south face.")
echo "  energypush: $REPLY"
TX_DONE=0
for _ in $(seq 1 30); do
    wline=$(info 156 100 20)
    if [ "$(energy_of "$wline")" = 25600 ]; then
        TX_DONE=1
        break
    fi
    ctl wait 4
done
xline=$(info 157 100 20)
eline=$(info 158 100 20)
nline=$(info 157 100 19)
echo "  transformer A after the ticks: $xline"
echo "  west LV receiver: $wline"
echo "  east MV hatch: $eline"
echo "  north LV receiver (output face): $nline"
if [ "$SELFTEST" = transformer ]; then
    [ "$TX_DONE" = 0 ] \
        || fail "SELFTEST: the LV transformer drained 25600 FE into the west LV receiver, so the assertion is alive"
fi
[ "$TX_DONE" = 1 ] || fail "the LV transformer never drained 25600 FE into the west LV receiver: $wline"
[ "$(energy_of "$xline")" = 0 ] || fail "transformer A did not empty into its west neighbour: $xline"
[ "$(energy_of "$eline")" = 0 ] || fail "the wrong-tier MV hatch took FE from an LV/LV transformer: $eline"
[ "$(energy_of "$nline")" = 0 ] || fail "the output-face (north) receiver took FE in the equal-tier branch: $nline"
echo "  LV->LV exact: 25600 FE in through the capability, 25600 FE out west, 0 east (wrong tier), 0 north (output face)"
# Box B: a superconductor pairing is refused, then LV->MV step-up.
say "extended_industrialization transformer 161 100 20 sv mv west"
REPLY=$(wait_chat "Superconductor transformer pairs overflow the declared FE buffer; nothing was changed.")
echo "  transformer sv refusal: $REPLY"
say "extended_industrialization transformer 161 100 20 lv mv west"
REPLY=$(wait_chat "Transformer set to lv -> mv, output west.")
echo "  transformer: $REPLY"
ctl wait 4
xline=$(info 161 100 20)
echo "  transformer B info: $xline"
[ "$(capacity_of "$xline")" = 256000 ] || fail "an LV/MV transformer's capacity is not 256000 FE: $xline"
[ "$(transformer_from_of "$xline")" = lv ] || fail "transformer B's from tier is not lv: $xline"
[ "$(transformer_to_of "$xline")" = mv ] || fail "transformer B's to tier is not mv: $xline"
[ "$(chest_output_of "$xline")" = west ] || fail "transformer B's output is not west: $xline"
[ "$(transformer_routing_of "$xline")" = step-up ] || fail "an LV->MV transformer does not read step-up: $xline"
say "extended_industrialization energypush 25600 161 100 20 south"
REPLY=$(wait_chat "Inserted 25600 FE through the south face.")
echo "  energypush: $REPLY"
TX_DONE=0
for _ in $(seq 1 30); do
    wline=$(info 160 100 20)
    if [ "$(energy_of "$wline")" = 25600 ]; then
        TX_DONE=1
        break
    fi
    ctl wait 4
done
xline=$(info 161 100 20)
eline=$(info 162 100 20)
nline=$(info 161 100 19)
echo "  transformer B after the ticks: $xline"
echo "  west MV hatch (output face): $wline"
echo "  east MV hatch (right tier, wrong face): $eline"
echo "  north LV receiver (wrong tier): $nline"
[ "$TX_DONE" = 1 ] || fail "the LV->MV transformer never fed 25600 FE into the west MV hatch: $wline"
[ "$(energy_of "$xline")" = 0 ] || fail "transformer B did not empty into its west neighbour: $xline"
[ "$(energy_of "$eline")" = 0 ] || fail "the east MV hatch took FE off the output face in the step-up branch: $eline"
[ "$(energy_of "$nline")" = 0 ] || fail "the wrong-tier LV receiver took FE from an LV->MV transformer: $nline"
echo "  LV->MV exact: 25600 FE in, 25600 FE out the west output face, 0 east (wrong face), 0 north (wrong tier)"

# Redstone gate (slice 41, deviation 41): a fresh
# LV/LV rig routes step-down (every face but the output west). With the
# gate set high and no signal, a filled buffer moves nothing; a redstone
# block above opens it and the east receiver takes the exact fill. Then
# a held drill drains into the buffer and charges back out by hand use.
# SELFTEST=transformerrs flips the gated assert.
echo "== the universal transformer redstone gate =="
ctl command "fill 297 99 17 303 99 23 minecraft:stone" >/dev/null
ctl command "fill 297 100 17 303 103 23 minecraft:air" >/dev/null
ctl command "setblock 300 100 20 extended_industrialization:universal_transformer" >/dev/null
ctl command "setblock 299 100 20 extended_industrialization:tesla_receiver" >/dev/null
ctl command "setblock 301 100 20 extended_industrialization:tesla_receiver" >/dev/null
ctl wait 10
say "extended_industrialization transformer 300 100 20 lv lv west"
REPLY=$(wait_chat "Transformer set to lv -> lv, output west.")
echo "  transformer rig config: $REPLY"
say "extended_industrialization transformerrs 300 100 20 high"
REPLY=$(wait_chat "Transformer redstone mode set to high.")
echo "  transformerrs: $REPLY"
say "extended_industrialization energypush 6400 300 100 20 south"
REPLY=$(wait_chat "Inserted 6400 FE through the south face.")
echo "  energypush rig: $REPLY"
ctl wait 40
xline=$(info 300 100 20)
wline=$(info 299 100 20)
eline=$(info 301 100 20)
echo "  gated rig after 40 ticks: transformer: $xline"
echo "  gated west receiver: $wline"
echo "  gated east receiver: $eline"
RS_GATED=0
if [ "$(energy_of "$xline")" = "6400" ] && [ "$(energy_of "$wline")" = "0" ] && [ "$(energy_of "$eline")" = "0" ]; then
    RS_GATED=1
fi
if [ "$SELFTEST" = transformerrs ]; then
    [ "$RS_GATED" = 0 ] \
        || fail "SELFTEST: the high-gate transformer held its 6400 FE with no signal (both receivers 0), so the redstone assertion is alive"
fi
[ "$RS_GATED" = 1 ] \
    || fail "the high redstone gate did not hold the buffer with no signal (6400 held, receivers 0): $xline / $wline / $eline"
case "$xline" in
    *"redstone high"*) ;;
    *) fail "the transformer readout does not name its redstone mode: $xline" ;;
esac
echo "  redstone gate held parsed exact (6400 FE held, west/east 0, no signal)"
ctl command "setblock 300 101 20 minecraft:redstone_block" >/dev/null
ctl wait 10
RS_OPEN=0
for _ in $(seq 1 30); do
    eline=$(info 301 100 20)
    xline=$(info 300 100 20)
    if [ "$(energy_of "$eline")" = "6400" ] && [ "$(energy_of "$xline")" = "0" ]; then
        RS_OPEN=1
        break
    fi
    ctl wait 4
done
wline=$(info 299 100 20)
echo "  ungated rig after the signal: transformer: $xline"
echo "  ungated west receiver: $wline"
echo "  ungated east receiver: $eline"
[ "$RS_OPEN" = 1 ] && [ "$(energy_of "$wline")" = "0" ] \
    || fail "the signal did not open the gate onto the east face only (6400 east, 0 west, buffer 0): $xline / $wline / $eline"
echo "  redstone gate open parsed exact (6400 FE to the east receiver only, buffer spent)"
say "extended_industrialization transformerrs 300 100 20 none"
REPLY=$(wait_chat "Transformer redstone mode set to none.")
echo "  transformerrs clear: $REPLY"
ctl command "setblock 300 101 20 minecraft:air" >/dev/null

echo "== the nano suit and electric tools: charged drill mines for exactly 2048 EU, flat drops nothing, helmet grants night vision =="
# The drill leg (slice 19): charge through the item energy capability, mine a
# diamond ore, and the held FE falls by exactly the jar's 2048 EU (20,480 FE)
# with the ore's drop out; drained flat, the same break cannot move (speed 0)
# and drops nothing. The mine legs run in survival: a creative break drops
# nothing whatever the tool (first red leg, `e2e-0.1.18-default-red-creative.log`:
# FE spent exactly, drops {}), so only survival proves the drop. Then the
# chainsaw strips for the same cost, a hit spends it, and the nano helmet
# worn charged applies night vision (and removes it flat). SELFTEST=nanosuit
# flips the drill's exact-drop assertion.
tool_fe_of() { sed -nE 's/.*held: ([0-9]+)\/.*/\1/p' <<<"$1"; }
suit_fe_of() { sed -nE "s/.*$1: [^ ]+ ([0-9]+)\/.*/\1/p" <<<"$2"; }
ctl command "gamemode creative" >/dev/null
ctl command "fill 168 99 16 182 99 24 minecraft:stone" >/dev/null
ctl command "fill 168 100 16 182 103 24 minecraft:air" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "give @s extended_industrialization:electric_mining_drill" >/dev/null
ctl wait 4
ctl select extended_industrialization:electric_mining_drill >/dev/null
ctl wait 4
say "extended_industrialization toolcharge 40960"
REPLY=$(wait_chat "Tool energy set to 40960 FE.")
echo "  toolcharge: $REPLY"
say "extended_industrialization tool"
TLINE=$(wait_chat "electric_mining_drill held: 40960/98304000 FE")
echo "  drill held charged: $TLINE"
[ "$(tool_fe_of "$TLINE")" = 40960 ] || fail "the charged drill does not read 40960 FE: $TLINE"
# Fortune mode (the harness `toolset`, upstream's sneak-cycle/skipped here): silk
# touch would drop the ore block itself (second red leg), fortune drops diamonds.
say "extended_industrialization toolset mode fortune"
REPLY=$(wait_chat "Tool mode set to fortune.")
echo "  toolset: $REPLY"
ctl command "gamemode survival" >/dev/null
ctl wait 4
ctl command "setblock 172 100 20 minecraft:diamond_ore" >/dev/null
ctl command "tp @s 172.5 101 20.5" >/dev/null
ctl wait 6
ctl look-at-block 172 100 20 up >/dev/null || true
ctl wait 2
BROKE=$(ctl break 172 100 20 2>&1 || true)
echo "  break diamond_ore with the charged drill: $BROKE"
jq -e '.block == "minecraft:air" and ((.drops["minecraft:diamond"] // 0) >= 1)' <<<"$BROKE" >/dev/null \
    || fail "the charged drill did not mine the ore for its diamond: $BROKE"
say "extended_industrialization tool"
TLINE=$(wait_chat "electric_mining_drill held: 20480/98304000 FE")
echo "  drill held after the mine: $TLINE"
NS_DONE=0
if [ "$(tool_fe_of "$TLINE")" = 20480 ]; then NS_DONE=1; fi
if [ "$SELFTEST" = nanosuit ]; then
    [ "$NS_DONE" = 0 ] \
        || fail "SELFTEST: the charged drill mined for exactly 20480 FE spent, so the assertion is alive"
fi
[ "$NS_DONE" = 1 ] || fail "the drill did not spend exactly 20480 FE mining: $TLINE"
echo "  charged drill mined diamond ore for exactly 20480 FE spent (40960 -> 20480), diamond dropped"
# Flat control: drained through the capability, the same break drops nothing.
say "extended_industrialization toolcharge 0"
REPLY=$(wait_chat "Tool energy set to 0 FE.")
echo "  toolcharge flat: $REPLY"
ctl command "setblock 174 100 20 minecraft:diamond_ore" >/dev/null
ctl command "tp @s 174.5 101 20.5" >/dev/null
ctl wait 6
ctl look-at-block 174 100 20 up >/dev/null || true
ctl wait 2
BROKE=$(ctl break 174 100 20 --timeout 10 2>&1 || true)
echo "  break diamond_ore with the flat drill (10s): $BROKE"
STILL=$(ctl block 174 100 20 | jq -r '.name // .block // empty')
echo "  ore after the flat break attempt: $STILL"
[ "$STILL" = "minecraft:diamond_ore" ] \
    || fail "the flat drill broke the ore (its dig speed is 0 upstream): $BROKE"
say "extended_industrialization tool"
TLINE=$(wait_chat "electric_mining_drill held: 0/98304000 FE")
echo "  drill held flat: $TLINE"
[ "$(tool_fe_of "$TLINE")" = 0 ] || fail "the flat drill did not stay at 0 FE: $TLINE"
echo "  flat drill mined inert: ore unbroken at speed 0, 0 FE spent"
# Chainsaw strip: an axe-tagged charged tool strips a log for the same cost.
ctl command "give @s extended_industrialization:electric_chainsaw" >/dev/null
ctl wait 4
ctl select extended_industrialization:electric_chainsaw >/dev/null
ctl wait 4
say "extended_industrialization toolcharge 20480"
REPLY=$(wait_chat "Tool energy set to 20480 FE.")
echo "  chainsaw charge: $REPLY"
ctl command "setblock 176 100 20 minecraft:oak_log" >/dev/null
ctl command "tp @s 176.5 101 20.5" >/dev/null
ctl wait 6
ctl look-at-block 176 100 20 up >/dev/null || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 8
STRIPPED=$(ctl block 176 100 20 | jq -r '.name // .block // empty')
echo "  chainsaw use on oak_log: block(176,100,20) = $STRIPPED"
[ "$STRIPPED" = "minecraft:stripped_oak_log" ] || fail "the charged chainsaw did not strip the log: $STRIPPED"
say "extended_industrialization tool"
TLINE=$(wait_chat "electric_chainsaw held: 0/98304000 FE")
echo "  chainsaw held after the strip: $TLINE"
[ "$(tool_fe_of "$TLINE")" = 0 ] || fail "the chainsaw did not spend exactly 20480 FE stripping: $TLINE"
echo "  charged chainsaw stripped oak_log for exactly 20480 FE spent"
# Hurt: one landed hit spends the same 2048 EU.
ctl command "give @s extended_industrialization:electric_mining_drill" >/dev/null
ctl wait 4
ctl select extended_industrialization:electric_mining_drill >/dev/null
ctl wait 4
say "extended_industrialization toolcharge 61440"
REPLY=$(wait_chat "Tool energy set to 61440 FE.")
echo "  drill recharge: $REPLY"
REPLY=$(ctl command "summon minecraft:cow 178.5 101 20.5 {NoAI:1b}" 2>&1 || true)
echo "  summon cow: $REPLY"
ctl command "tp @s 178.5 101 22.5" >/dev/null
ctl wait 6
COW_ID=$(ctl entities 12 minecraft:cow | jq -r '.entities[0].id // empty')
echo "  cow entity id: $COW_ID"
[ -n "$COW_ID" ] || fail "no cow to attack: $(ctl entities 12 minecraft:cow)"
ATK=$(ctl attack "$COW_ID" 2>&1 || true)
echo "  attack the cow with the charged drill: $ATK"
ctl wait 6
say "extended_industrialization tool"
TLINE=$(wait_chat "electric_mining_drill held: 40960/98304000 FE")
echo "  drill held after the hit: $TLINE"
[ "$(tool_fe_of "$TLINE")" = 40960 ] || fail "the landed hit did not spend exactly 20480 FE: $TLINE"
echo "  one landed hit spent exactly 20480 FE (61440 -> 40960)"
# Flatten (smalllists, 0.1.33): the charged drill flattens grass_block to dirt_path, resolved
# at run time from turns_into_dirt_path + the registry, for the same 20480 FE; plain dirt
# beside it is the tag's one exclusion and stays dirt at no cost. SELFTEST=smalllists flips
# the flatten assertion.
ctl command "give @s extended_industrialization:electric_mining_drill" >/dev/null
ctl wait 4
ctl select extended_industrialization:electric_mining_drill >/dev/null
ctl wait 4
say "extended_industrialization toolcharge 61440"
REPLY=$(wait_chat "Tool energy set to 61440 FE.")
echo "  drill recharge for flatten: $REPLY"
ctl command "setblock 180 100 20 minecraft:grass_block" >/dev/null
ctl command "tp @s 180.5 101 20.5" >/dev/null
ctl wait 6
ctl look-at-block 180 100 20 up >/dev/null || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 8
FLAT=$(ctl block 180 100 20 | jq -r '.name // .block // empty')
echo "  drill use on grass_block: block(180,100,20) = $FLAT"
say "extended_industrialization tool"
TLINE=$(wait_chat "electric_mining_drill held: 40960/98304000 FE")
echo "  drill held after the flatten: $TLINE"
SL_DONE=0
if [ "$FLAT" = "minecraft:dirt_path" ] && [ "$(tool_fe_of "$TLINE")" = 40960 ]; then SL_DONE=1; fi
if [ "$SELFTEST" = smalllists ]; then
    [ "$SL_DONE" = 0 ] \
        || fail "SELFTEST: the charged drill flattened grass_block to dirt_path for exactly 20480 FE spent, so the assertion is alive"
fi
[ "$SL_DONE" = 1 ] || fail "the charged drill did not flatten grass_block to dirt_path for exactly 20480 FE: $FLAT $TLINE"
echo "  charged drill flattened grass_block to dirt_path for exactly 20480 FE spent (61440 -> 40960)"
ctl command "setblock 182 100 20 minecraft:dirt" >/dev/null
ctl command "tp @s 182.5 101 20.5" >/dev/null
ctl wait 6
ctl look-at-block 182 100 20 up >/dev/null || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 8
STILLDIRT=$(ctl block 182 100 20 | jq -r '.name // .block // empty')
echo "  drill use on dirt: block(182,100,20) = $STILLDIRT"
[ "$STILLDIRT" = "minecraft:dirt" ] || fail "the charged drill flattened plain dirt (the flatten tag's one exclusion): $STILLDIRT"
say "extended_industrialization tool"
TLINE=$(wait_chat "electric_mining_drill held: 40960/98304000 FE")
echo "  drill held after the dirt control: $TLINE"
[ "$(tool_fe_of "$TLINE")" = 40960 ] || fail "the dirt control spent FE flattening dirt: $TLINE"
echo "  plain dirt stayed dirt at no cost (turns_into_dirt_path dirt exclusion parsed exact)"
# The suit: equip the nano helmet charged; night vision lands and drains.
ctl command "item replace entity @s armor.head with extended_industrialization:nano_helmet" >/dev/null
ctl wait 4
say "extended_industrialization suitcharge head 40960"
REPLY=$(wait_chat "Suit head energy set to 40960 FE.")
echo "  suitcharge: $REPLY"
ctl wait 30
EFF=$(ctl effects)
echo "  player effects (charged nano helmet worn): $EFF"
case "$EFF" in
    *night_vision*) ;;
    *) fail "the charged worn nano helmet did not grant night vision: $EFF" ;;
esac
say "extended_industrialization suit"
SLINE=$(wait_chat "nano_helmet")
echo "  suit worn charged: $SLINE"
case "$SLINE" in
    *"protection 6 armor"*) ;;
    *) fail "the charged nano helmet does not read its 6 armor protection: $SLINE" ;;
esac
HELMET_FE=$(suit_fe_of head "$SLINE")
[ -n "$HELMET_FE" ] && [ "$HELMET_FE" -le 40960 ] && [ "$HELMET_FE" -gt 39000 ] \
    || fail "the worn helmet's charge did not drain 40 FE a tick from 40960: $SLINE"
echo "  worn charged helmet granted night vision and drained (40960 -> $HELMET_FE FE)"
say "extended_industrialization suitcharge head 0"
REPLY=$(wait_chat "Suit head energy set to 0 FE.")
echo "  suitcharge flat: $REPLY"
ctl wait 12
EFF=$(ctl effects)
echo "  player effects (flat nano helmet worn): $EFF"
case "$EFF" in
    *night_vision*) fail "the flat worn nano helmet kept night vision: $EFF" ;;
esac
say "extended_industrialization suit"
SLINE=$(wait_chat "protection none flat")
echo "  suit worn flat: $SLINE"
case "$SLINE" in
    *"protection none flat"*) ;;
    *) fail "the flat nano helmet does not read protection none flat: $SLINE" ;;
esac
echo "  flat worn helmet granted nothing and read protection none flat"
ctl command "item replace entity @s armor.head with minecraft:air" >/dev/null
ctl wait 4

echo "== quantum armor and infinite damage: the full quantum set cancels a fall hit, the quantum saber one-shots the golem =="
# Quantum behaviours (slice 42): MI's QUANTUM_ARMOR roll (pieces/4, full set
# always) read from this package's declared attribute, and its
# INFINITE_DAMAGE amount (Integer.MAX_VALUE) on a quantum-saber weapon.
# Differentials: the same fall with no suit drops health parsed, with the
# full quantum set it stays at the healed 20.0; the charged nano saber
# leaves the 100 hp golem at exactly 85.0, the quantum saber kills it in
# one hit. SELFTEST=quantum flips the quantum-armor assert.
hp_now() { ctl state | jq -r '.player.health // empty'; }
num_lt() { awk -v a="$1" -v b="$2" 'BEGIN{exit !(a<b)}'; }
num_eq() { awk -v a="$1" -v b="$2" 'BEGIN{exit !(a==b)}'; }
golem_health() { ctl entities 20 minecraft:iron_golem | jq -r --argjson id "$1" '.entities[] | select(.id==$id) | .health // empty' | head -1; }
ctl command "fill 192 99 16 200 99 24 minecraft:stone" >/dev/null
ctl command "fill 192 100 16 200 115 24 minecraft:air" >/dev/null
ctl command "gamemode survival" >/dev/null
for slot in head chest legs feet; do
    ctl command "item replace entity @s armor.$slot with minecraft:air" >/dev/null
done
ctl wait 6
heal_full() {
    ctl command "effect give @s minecraft:instant_health 1 10" >/dev/null
    ctl wait 4
    ctl command "effect clear @s minecraft:instant_health" >/dev/null
    ctl wait 4
}
heal_full
HP0=$(hp_now)
echo "  health before the suitless fall: $HP0"
num_eq "$HP0" 20 || fail "the heal did not restore parsed 20.0 health: $HP0"
ctl command "tp @s 196.5 112 20.5" >/dev/null
ctl wait 40
HP1=$(hp_now)
echo "  health after the suitless fall: $HP1"
num_lt "$HP1" 19 || fail "the suitless fall did not drop parsed health below 19: $HP1"
echo "  suitless fall control parsed exact ($HP0 -> $HP1)"
heal_full
ctl command "item replace entity @s armor.head with extended_industrialization:nano_quantum_helmet" >/dev/null
ctl command "item replace entity @s armor.chest with extended_industrialization:nano_quantum_chestplate" >/dev/null
ctl command "item replace entity @s armor.legs with extended_industrialization:nano_quantum_leggings" >/dev/null
ctl command "item replace entity @s armor.feet with extended_industrialization:nano_quantum_boots" >/dev/null
ctl wait 25
HP2=$(hp_now)
echo "  health before the quantum fall: $HP2"
ctl command "tp @s 196.5 112 20.5" >/dev/null
ctl wait 40
HP3=$(hp_now)
echo "  health after the full-quantum fall: $HP3"
Q_DONE=0
if num_eq "$HP3" 20; then Q_DONE=1; fi
if [ "$SELFTEST" = quantum ]; then
    [ "$Q_DONE" = 0 ] \
        || fail "SELFTEST: the full quantum set cancelled the fall at parsed 20.0 health, so the assertion is alive"
fi
[ "$Q_DONE" = 1 ] || fail "the full quantum set did not cancel the fall (parsed health): $HP3"
echo "  full quantum set cancelled the fall parsed exact (health stayed $HP3)"
for slot in head chest legs feet; do
    ctl command "item replace entity @s armor.$slot with minecraft:air" >/dev/null
done
ctl wait 6
heal_full
ctl command "give @s extended_industrialization:nano_saber" >/dev/null
ctl wait 4
ctl select extended_industrialization:nano_saber >/dev/null
ctl wait 4
say "extended_industrialization toolcharge 40960"
REPLY=$(wait_chat "Tool energy set to 40960 FE.")
echo "  nano saber charge: $REPLY"
REPLY=$(ctl command "summon minecraft:iron_golem 194.5 100 20.5 {NoAI:1b}" 2>&1 || true)
echo "  summon golem (nano control): $REPLY"
ctl wait 8
GOLEM_ID=$(ctl entities 20 minecraft:iron_golem | jq -r '.entities[0].id // empty')
echo "  control golem entity id: $GOLEM_ID"
[ -n "$GOLEM_ID" ] || fail "no golem for the nano-saber control hit: $(ctl entities 8 minecraft:iron_golem)"
GH0=$(golem_health "$GOLEM_ID")
echo "  control golem health before the hit: $GH0"
ctl command "tp @s 194.5 101 22.5" >/dev/null
ctl wait 6
ATK=$(ctl attack "$GOLEM_ID" 2>&1 || true)
echo "  attack the golem with the charged nano saber: $ATK"
ctl wait 8
GH1=$(golem_health "$GOLEM_ID")
echo "  control golem health after the nano hit: $GH1"
num_eq "$GH1" 85 || fail "the charged nano saber did not leave the golem at exactly 85.0 parsed: $GH1"
echo "  charged nano saber control parsed exact (golem 100.0 -> $GH1)"
ctl command "give @s extended_industrialization:nano_quantum_saber" >/dev/null
ctl wait 4
ctl select extended_industrialization:nano_quantum_saber >/dev/null
ctl wait 4
REPLY=$(ctl command "summon minecraft:iron_golem 198.5 100 20.5 {NoAI:1b}" 2>&1 || true)
echo "  summon golem (quantum target): $REPLY"
ctl wait 8
QGOLEM_ID=$(ctl entities 20 minecraft:iron_golem | jq -r --argjson skip "$GOLEM_ID" '[.entities[] | select(.id != $skip)][0].id // empty')
echo "  quantum golem entity id: $QGOLEM_ID"
[ -n "$QGOLEM_ID" ] || fail "no second golem for the quantum hit: $(ctl entities 8 minecraft:iron_golem)"
GH2=$(golem_health "$QGOLEM_ID")
echo "  quantum golem health before the hit: $GH2"
ctl command "tp @s 198.5 101 22.5" >/dev/null
ctl wait 6
ATK=$(ctl attack "$QGOLEM_ID" 2>&1 || true)
echo "  attack the golem with the quantum saber: $ATK"
ctl wait 8
GH3=$(golem_health "$QGOLEM_ID")
echo "  quantum golem health after the quantum hit: $GH3"
[ -z "$GH3" ] || num_eq "$GH3" 0 || fail "the quantum saber did not one-shot the golem (parsed health remains): $GH3"
echo "  quantum saber one-shot parsed exact (golem gone after one hit)"
REPLY=$(ctl command "summon minecraft:iron_golem 196.5 100 17.5 {NoAI:1b}" 2>&1 || true)
echo "  summon golem (quantum sweep target): $REPLY"
ctl wait 8
SGOLEM_ID=$(ctl entities 20 minecraft:iron_golem | jq -r --argjson skip "$GOLEM_ID" '[.entities[] | select(.id != $skip)][0].id // empty')
echo "  sweep golem entity id: $SGOLEM_ID"
[ -n "$SGOLEM_ID" ] || fail "no third golem for the quantum sweep: $(ctl entities 10 minecraft:iron_golem)"
ctl command "tp @s 196.5 101 20.5" >/dev/null
ctl wait 6
ctl look-at 196.5 101 10 >/dev/null 2>&1 || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 10
GH4=$(golem_health "$SGOLEM_ID")
echo "  sweep golem health after the quantum sweep: $GH4"
[ -z "$GH4" ] || num_eq "$GH4" 0 || fail "the quantum sweep did not one-shot the golem (parsed health remains): $GH4"
echo "  quantum sweep one-shot parsed exact (golem gone after one sweep)"

echo "== travelling saber sweep: a 10-block downrange hit where the instant form misses, a wall discards it, the quantum form one-shots at range =="
# Travelling sweep (slice 43): the saber spawns the nano_saber_sweep general
# entity at the upstream spawn point with the look velocity (3/tick); it
# clips each tick's segment and hits the expanded bbox. Differentials: the
# target stands 10 blocks downrange, beyond the removed instant cone's 4.5
# blocks (0.1.40 support.rs saber_sweep horizontal > 4.5 continued), and an
# off-axis golem at the same range stays untouched; a stone wall between
# player and target discards the sweep (the fired leg spends its 8192 EU
# and the target keeps parsed 100.0), and removing the wall the same shot
# lands. The nano sweep spends exactly 81920 FE and the immediate second
# use is refused by the 20-tick cooldown (FE unchanged). SELFTEST=sweep
# flips the 10-block hit assert, naming the observed health.
ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null
ctl wait 4
ctl command "give @s extended_industrialization:nano_saber" >/dev/null
ctl wait 4
ctl select extended_industrialization:nano_saber >/dev/null
ctl wait 4
say "extended_industrialization toolcharge 163840"
REPLY=$(wait_chat "Tool energy set to 163840 FE.")
echo "  nano saber charged for the travelling legs: $REPLY"
REPLY=$(ctl command "summon minecraft:iron_golem 196.5 100 14.5 {NoAI:1b}" 2>&1 || true)
echo "  summon travelling-sweep target (10 blocks north): $REPLY"
ctl wait 8
TGOLEM_ID=$(ctl entities 20 minecraft:iron_golem | jq -r '.entities[0].id // empty')
echo "  travelling target golem entity id: $TGOLEM_ID"
[ -n "$TGOLEM_ID" ] || fail "no golem for the travelling sweep: $(ctl entities 8 minecraft:iron_golem)"
REPLY=$(ctl command "summon minecraft:iron_golem 206.5 100 24.5 {NoAI:1b}" 2>&1 || true)
echo "  summon off-axis control golem (10 blocks east): $REPLY"
ctl command "fill 204 99 22 208 99 26 minecraft:stone" >/dev/null
ctl wait 8
OGOLEM_ID=$(ctl entities 20 minecraft:iron_golem | jq -r --argjson skip "$TGOLEM_ID" '[.entities[] | select(.id != $skip)][0].id // empty')
echo "  off-axis control golem entity id: $OGOLEM_ID"
[ -n "$OGOLEM_ID" ] || fail "no off-axis golem for the travelling sweep: $(ctl entities 8 minecraft:iron_golem)"
TH0=$(golem_health "$TGOLEM_ID")
echo "  travelling target health before the shot (instant-form control: 10 blocks > the 4.5-block cone, untouched): $TH0"
num_eq "$TH0" 100 || fail "the 10-block target did not start at parsed 100.0: $TH0"
ctl command "tp @s 196.5 101 24.5" >/dev/null
ctl wait 6
ctl look-at 196.5 102 14.5 >/dev/null 2>&1 || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 40
say "extended_industrialization tool"
TLINE=$(wait_chat "nano_saber held: 81920/98304000 FE")
echo "  nano saber held after the travelling shot and the immediate second use: $TLINE"
[ "$(tool_fe_of "$TLINE")" = 81920 ] || fail "the travelling shot did not spend exactly 81920 FE with the cooldown refusing the second use (163840 -> 81920 parsed): $TLINE"
echo "  travelling shot cost and cooldown parsed exact (8192 EU spent once, second use refused)"
TH1=$(golem_health "$TGOLEM_ID")
echo "  travelling target health after the shot: $TH1"
SWEEP_DONE=0
if num_eq "$TH1" 85; then SWEEP_DONE=1; fi
if [ "$SELFTEST" = sweep ]; then
    [ "$SWEEP_DONE" = 0 ] \
        || fail "SELFTEST: the travelling sweep hit the golem 10 blocks downrange (observed health $TH1), so the assertion is alive"
fi
[ "$SWEEP_DONE" = 1 ] || fail "the travelling sweep did not hit the 10-block target for exactly 15 parsed (100.0 -> 85.0): $TH1"
echo "  travelling sweep hit parsed exact at 10 blocks (golem 100.0 -> $TH1; the instant 4.5-block form misses this range)"
OH0=$(golem_health "$OGOLEM_ID")
echo "  off-axis control health after the shot: $OH0"
num_eq "$OH0" 100 || fail "the off-axis control was hit by the travelling sweep: $OH0"
echo "  off-axis control untouched parsed exact (health stayed $OH0)"
ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null
ctl wait 4
ctl command "fill 196 101 19 196 102 19 minecraft:stone" >/dev/null
REPLY=$(ctl command "summon minecraft:iron_golem 196.5 100 14.5 {NoAI:1b}" 2>&1 || true)
echo "  summon wall-leg target behind the wall: $REPLY"
ctl wait 8
WGOLEM_ID=$(ctl entities 20 minecraft:iron_golem | jq -r --argjson skip "$TGOLEM_ID" --argjson skip2 "$OGOLEM_ID" '[.entities[] | select(.id != $skip and .id != $skip2)][0].id // empty')
echo "  wall-leg golem entity id: $WGOLEM_ID"
[ -n "$WGOLEM_ID" ] || fail "no golem for the wall leg: $(ctl entities 8 minecraft:iron_golem)"
ctl command "tp @s 196.5 101 24.5" >/dev/null
ctl wait 6
ctl look-at 196.5 102 14.5 >/dev/null 2>&1 || true
ctl wait 2
say "extended_industrialization toolcharge 81920"
REPLY=$(wait_chat "Tool energy set to 81920 FE.")
echo "  nano saber charged for the wall shot: $REPLY"
ctl use-item >/dev/null 2>&1 || true
ctl wait 40
say "extended_industrialization tool"
TLINE=$(wait_chat "nano_saber held: 0/98304000 FE")
echo "  nano saber held after the wall shot: $TLINE"
[ "$(tool_fe_of "$TLINE")" = 0 ] || fail "the wall shot did not spend its 81920 FE (the sweep never fired): $TLINE"
WH0=$(golem_health "$WGOLEM_ID")
echo "  wall-leg target health after the blocked shot: $WH0"
num_eq "$WH0" 100 || fail "the wall did not discard the sweep (target past the wall took the hit): $WH0"
echo "  wall discard parsed exact (fired for 81920 FE, target kept health $WH0)"
ctl command "fill 196 101 19 196 102 19 minecraft:air" >/dev/null
ctl wait 2
say "extended_industrialization toolcharge 81920"
REPLY=$(wait_chat "Tool energy set to 81920 FE.")
echo "  nano saber charged for the wall-removed control shot: $REPLY"
ctl use-item >/dev/null 2>&1 || true
ctl wait 40
WH1=$(golem_health "$WGOLEM_ID")
echo "  wall-leg target health after the wall-removed control shot: $WH1"
num_eq "$WH1" 85 || fail "the wall-removed control shot did not land for exactly 15 parsed (100.0 -> 85.0): $WH1"
echo "  wall-removed control parsed exact (same shot lands: 100.0 -> $WH1)"
ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null
ctl wait 4
ctl command "give @s extended_industrialization:nano_quantum_saber" >/dev/null
ctl wait 4
ctl select extended_industrialization:nano_quantum_saber >/dev/null
ctl wait 4
REPLY=$(ctl command "summon minecraft:iron_golem 196.5 100 14.5 {NoAI:1b}" 2>&1 || true)
echo "  summon quantum travelling target (10 blocks north): $REPLY"
ctl wait 8
QTG_ID=$(ctl entities 20 minecraft:iron_golem | jq -r --argjson skip "$TGOLEM_ID" --argjson skip2 "$OGOLEM_ID" --argjson skip3 "$WGOLEM_ID" '[.entities[] | select(.id != $skip and .id != $skip2 and .id != $skip3)][0].id // empty')
echo "  quantum travelling golem entity id: $QTG_ID"
[ -n "$QTG_ID" ] || fail "no golem for the quantum travelling sweep: $(ctl entities 8 minecraft:iron_golem)"
ctl command "tp @s 196.5 101 24.5" >/dev/null
ctl wait 6
ctl look-at 196.5 102 14.5 >/dev/null 2>&1 || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 40
QH0=$(golem_health "$QTG_ID")
echo "  quantum travelling target health after the shot: ${QH0:-gone}"
[ -z "$QH0" ] || num_eq "$QH0" 0 || fail "the quantum travelling sweep did not one-shot the 10-block golem (parsed health remains): $QH0"
echo "  quantum travelling sweep one-shot parsed exact at 10 blocks (golem gone after one travelling hit)"
ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null
ctl wait 4
ctl wait 4

echo "== nano suite wheel toggle: the scroll-at probe stays inert headless, the wheel-path speedstep command steps and clamps the speed =="
# Wheel toggle (slice 44, deviation 42 remainder): Alt+wheel over an
# adjustable-speed tool steps its speed setting through the speedstep
# chat command the client wheel hook sends (buildinggadgets2 form). The
# headless drive route for the wheel event itself does not exist (ctl
# scroll-at targets GUI pixels; rftoolsutility in-leg probe), so this leg
# probes scroll-at, quotes it inert, then drives the very command the
# wheel sends. The inventory-click toggle is audit-closed this slice
# (gate log addendum: click-slot needs the offscreen renderer, and the
# offscreen launch breaks this harness's earlier legs on final bytes).
# SELFTEST=toggles flips the speedstep assert, naming the observed line.
drill_line() {
    local before line before_t
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -F "electric_mining_drill held:" | head -1) || true
    before_t=$(tick_of "$before")
    say "extended_industrialization tool"
    for _ in $(seq 1 60); do
        ctl wait 4 >/dev/null
        line=$(ctl messages 20 | jq -r '.chat[]' | grep -F "electric_mining_drill held:" | head -1) || true
        if [ -n "$line" ] && [ "$(tick_of "$line")" != "$before_t" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-DRILL-LINE"
}
speed_of() { sed -nE 's/.*speed ([0-9]+).*/\1/p' <<<"$1"; }
ctl command "clear @s" >/dev/null
ctl command "give @s extended_industrialization:electric_mining_drill" >/dev/null
ctl wait 4
ctl select extended_industrialization:electric_mining_drill >/dev/null
ctl wait 4
say "extended_industrialization toolcharge 40960"
REPLY=$(wait_chat "Tool energy set to 40960 FE.")
echo "  wheel-leg drill charge: $REPLY"
say "extended_industrialization toolset speed 5"
REPLY=$(wait_chat "Tool speed set to 5.")
echo "  wheel-leg toolset control (baseline speed 5): $REPLY"
TLINE=$(drill_line)
echo "  drill held before the probes: $TLINE"
[ "$(speed_of "$TLINE")" = 5 ] || fail "the drill did not start at speed 5: $TLINE"
REPLY=$(ctl scroll-at 10 10 1 2>&1 || true)
echo "  scroll-at probe (GUI path; expected not to reach the gameplay wheel): $REPLY"
TLINE=$(drill_line)
echo "  drill held after the scroll-at probe: $TLINE"
[ "$(speed_of "$TLINE")" = 5 ] \
    || fail "the scroll-at probe moved the speed (unexpected gameplay-wheel drive): $TLINE"
echo "  scroll-at probe inert parsed exact (speed stayed 5; the wheel hook is driven by its sent command below)"
WG_DONE=0
say "extended_industrialization speedstep down"
REPLY=$(wait_chat "Tool speed set to 4.")
echo "  wheel-path speedstep down: $REPLY"
TLINE=$(drill_line)
echo "  drill held after speedstep down: $TLINE"
if [ "$(speed_of "$TLINE")" = 4 ]; then WG_DONE=1; fi
if [ "$SELFTEST" = toggles ]; then
    [ "$WG_DONE" = 0 ] \
        || fail "SELFTEST: the wheel-path speedstep stepped the speed 5 -> 4 (observed: $TLINE), so the assertion is alive"
fi
[ "$WG_DONE" = 1 ] || fail "speedstep down did not step the speed 5 -> 4 parsed: $TLINE"
echo "  wheel-path speedstep parsed exact (5 -> 4)"
say "extended_industrialization speedstep up"
REPLY=$(wait_chat "Tool speed set to 5.")
echo "  wheel-path speedstep up: $REPLY"
say "extended_industrialization toolset speed 10"
REPLY=$(wait_chat "Tool speed set to 10.")
echo "  toolset control to the bound: $REPLY"
say "extended_industrialization speedstep up"
REPLY=$(wait_chat "Tool speed already at 10.")
echo "  wheel-path speedstep at the bound: $REPLY"
TLINE=$(drill_line)
echo "  drill held after the clamp control: $TLINE"
[ "$(speed_of "$TLINE")" = 10 ] || fail "speedstep up at the bound did not clamp at parsed 10: $TLINE"
echo "  wheel-path speedsteps parsed exact (5 -> 4 -> 5, clamped at 10), toolset control inert beside them"

echo "== the steam chainsaw and robot auto feeder: water fill, one fuel lights the saw, the feeder feeds at hunger 10 =="
# The steam chainsaw (slice 20): a dry saw strips nothing and fills from no
# stone; aiming at a water block fills its 18,000 mB charge; two coal in the
# store light on the first strip (exactly one consumed, the second strip
# while burning consumes none) and burn+water fall together 5 a tick; at
# water 0 a bucket in the inventory tops it up and empties (the drained
# source is this port's fix for the jar's undrained tryFillWater). The robot
# auto feeder (charge 256 EU a feed) feeds a hunger-10 player one canned
# food for exactly 2560 FE with the tin can back, and is inert with no food,
# full, or flat. SELFTEST=steamfeeder flips the one-fuel assertion.
steam_water_of() { sed -nE 's/.*water ([0-9]+)\/.*/\1/p' <<<"$1"; }
steam_burn_of() { sed -nE 's/.*burn ([0-9]+)\/.*/\1/p' <<<"$1"; }
steam_line() {
    local before line before_t
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -F "steam_chainsaw held:" | head -1) || true
    before_t=$(tick_of "$before")
    say "extended_industrialization steam"
    for _ in $(seq 1 60); do
        ctl wait 4 >/dev/null
        line=$(ctl messages 20 | jq -r '.chat[]' | grep -F "steam_chainsaw held:" | head -1) || true
        if [ -n "$line" ] && [ "$(tick_of "$line")" != "$before_t" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-STEAM-LINE"
}
feeder_line() {
    local before line before_t
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -F "robot_auto_feeder in slot" | head -1) || true
    before_t=$(tick_of "$before")
    say "extended_industrialization feeder"
    for _ in $(seq 1 60); do
        ctl wait 4 >/dev/null
        line=$(ctl messages 20 | jq -r '.chat[]' | grep -F "robot_auto_feeder in slot" | head -1) || true
        if [ -n "$line" ] && [ "$(tick_of "$line")" != "$before_t" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-FEEDER-LINE"
}
feeder_fe_of() { sed -nE 's/.*: ([0-9]+)\/655360.*/\1/p' <<<"$1"; }
inv_count() { ctl inventory | jq -r --arg i "$1" '.counts[$i] // 0'; }
ctl command "fill 184 99 16 190 99 24 minecraft:stone" >/dev/null
ctl command "fill 184 100 16 190 103 24 minecraft:air" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "give @s extended_industrialization:steam_chainsaw" >/dev/null
ctl wait 4
ctl select extended_industrialization:steam_chainsaw >/dev/null
ctl wait 4
SLINE=$(steam_line)
echo "  steam saw fresh: $SLINE"
[ "$(steam_water_of "$SLINE")" = 0 ] || fail "a fresh steam chainsaw is not dry at 0 mB: $SLINE"
# Dry control: use on a log strips nothing, and use aimed at stone fills nothing.
ctl command "setblock 186 100 20 minecraft:oak_log" >/dev/null
ctl command "tp @s 186.5 101 20.5" >/dev/null
ctl wait 6
ctl look-at-block 186 100 20 up >/dev/null || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 8
STILLLOG=$(ctl block 186 100 20 | jq -r '.name // .block // empty')
echo "  dry steam saw use on oak_log: block(186,100,20) = $STILLLOG"
[ "$STILLLOG" = "minecraft:oak_log" ] || fail "the dry steam chainsaw stripped a log: $STILLLOG"
SLINE=$(steam_line)
echo "  steam saw after dry use: $SLINE"
[ "$(steam_water_of "$SLINE")" = 0 ] || fail "the dry steam chainsaw filled from a log/stone aim: $SLINE"
# World fill: face a water block at eye level and use the saw on it. The
# server scan reads the player's yaw/pitch, which `look-at-block` does not
# set in this harness (it aims the crosshair only — measured in probe
# `probe-fill4.log`), so turn explicitly to east (yaw -90) level.
ctl command "setblock 187 101 20 minecraft:water" >/dev/null
# Stand west of the water on the flat floor (feet y=100, eye in the y=101
# row the water sits in), not on the dry-control log at 186 (eye a row high).
ctl command "tp @s 185.5 101 20.5" >/dev/null
ctl wait 6
YAW=$(ctl state | jq -r '.player.yaw // 0')
PITCH=$(ctl state | jq -r '.player.pitch // 0')
DYAW=$(python3 -c "print(((-90 - ($YAW)) + 540) % 360 - 180)")
DPITCH=$(python3 -c "print(0 - ($PITCH))")
echo "  fill turn: yaw $YAW pitch $PITCH -> dyaw $DYAW dpitch $DPITCH"
ctl turn "$DYAW" "$DPITCH" >/dev/null
ctl wait 10
echo "  fill stance: $(ctl state | jq -c '.player.position, .player.yaw, .player.pitch')"
ctl use-item >/dev/null 2>&1 || true
ctl wait 8
SLINE=$(steam_line)
echo "  steam saw after the water aim: $SLINE"
[ "$(steam_water_of "$SLINE")" = 18000 ] || fail "the steam chainsaw did not fill to 18000 mB from the water block: $SLINE"
echo "  steam chainsaw filled to 18000 mB from the water block (dry controls inert)"
# Fuel: two coal into the store (the harness insert; the GUI click has no pin surface).
say "extended_industrialization steamfuel coal 2"
REPLY=$(wait_chat "Steam fuel inserted 2 of minecraft:coal; store minecraft:coal x2.")
echo "  steamfuel: $REPLY"
SLINE=$(steam_line)
echo "  steam saw fuelled: $SLINE"
case "$SLINE" in
    *"fuel minecraft:coal x2"*"usable yes"*) ;;
    *) fail "the fuelled steam chainsaw does not read its coal store usable: $SLINE" ;;
esac
# Strip one: exactly one coal lights it.
ctl command "setblock 188 100 20 minecraft:oak_log" >/dev/null
ctl command "tp @s 188.5 101 20.5" >/dev/null
ctl wait 6
ctl look-at-block 188 100 20 up >/dev/null || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 8
STRIPPED=$(ctl block 188 100 20 | jq -r '.name // .block // empty')
echo "  steam saw strip: block(188,100,20) = $STRIPPED"
[ "$STRIPPED" = "minecraft:stripped_oak_log" ] || fail "the lit steam chainsaw did not strip the log: $STRIPPED"
SLINE=$(steam_line)
echo "  steam saw after the strip: $SLINE"
SF_DONE=0
case "$SLINE" in
    *"fuel minecraft:coal x1"*) SF_DONE=1 ;;
esac
if [ "$SELFTEST" = steamfeeder ]; then
    [ "$SF_DONE" = 0 ] \
        || fail "SELFTEST: the first strip lit exactly one coal (x2 -> x1), so the assertion is alive"
fi
[ "$SF_DONE" = 1 ] || fail "the first strip did not consume exactly one coal: $SLINE"
SW1=$(steam_water_of "$SLINE"); SB1=$(steam_burn_of "$SLINE")
[ "$SB1" -gt 0 ] && [ $((SB1 % 5)) = 0 ] || fail "the lit saw's burn ticks are not a positive multiple of 5: $SLINE"
[ "$SW1" -lt 18000 ] && [ $((SW1 % 5)) = 0 ] || fail "the lit saw's water did not fall by 5s from 18000: $SLINE"
echo "  first strip consumed exactly one coal (x2 -> x1), burn $SB1 ticks, water $SW1 mB"
# Strip two while burning: no second fuel.
ctl command "setblock 188 100 22 minecraft:oak_log" >/dev/null
ctl command "tp @s 188.5 101 22.5" >/dev/null
ctl wait 6
ctl look-at-block 188 100 22 up >/dev/null || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 8
STRIPPED=$(ctl block 188 100 22 | jq -r '.name // .block // empty')
echo "  steam saw second strip: block(188,100,22) = $STRIPPED"
[ "$STRIPPED" = "minecraft:stripped_oak_log" ] || fail "the burning steam chainsaw did not strip the second log: $STRIPPED"
SLINE=$(steam_line)
echo "  steam saw after the second strip: $SLINE"
case "$SLINE" in
    *"fuel minecraft:coal x1"*) ;;
    *) fail "the second strip while burning consumed fuel it should not: $SLINE" ;;
esac
echo "  second strip while burning consumed no fuel (store still x1)"
# Burn drain: water and burn ticks fall together, 5 a tick.
SLINE=$(steam_line)
SW1=$(steam_water_of "$SLINE"); SB1=$(steam_burn_of "$SLINE")
ctl wait 20
SLINE=$(steam_line)
SW2=$(steam_water_of "$SLINE"); SB2=$(steam_burn_of "$SLINE")
echo "  steam saw drain window: water $SW1 -> $SW2, burn $SB1 -> $SB2 ($SLINE)"
[ $((SW1 - SW2)) = $((SB1 - SB2)) ] || fail "water and burn did not fall together: water $SW1->$SW2, burn $SB1->$SB2"
[ $((SW1 - SW2)) -ge 50 ] && [ $((SW1 - SW2)) -le 250 ] || fail "the burn drain over the window is not 5 a tick: $((SW1 - SW2)) mB"
echo "  burning saw spent water and burn ticks together ($((SW1 - SW2)) of each over the window)"
# Auto-fill: dry the saw with a bucket in the inventory; it tops up and empties the bucket.
ctl command "give @s minecraft:water_bucket" >/dev/null
ctl wait 4
ctl select extended_industrialization:steam_chainsaw >/dev/null
ctl wait 4
say "extended_industrialization steamfill 0"
REPLY=$(wait_chat "Steam water set to 0 mB.")
echo "  steamfill dry: $REPLY"
ctl wait 16
SLINE=$(steam_line)
echo "  steam saw after the bucket top-up: $SLINE"
[ "$(steam_water_of "$SLINE")" -ge 17000 ] || fail "the saw did not auto-fill from the water bucket in the inventory: $SLINE"
[ "$(inv_count minecraft:water_bucket)" = 0 ] || fail "the auto-fill left the water bucket undrained (counts: $(ctl inventory | jq -c '.counts'))"
[ "$(inv_count minecraft:bucket)" -ge 1 ] || fail "the drained bucket is not back in the inventory (counts: $(ctl inventory | jq -c '.counts'))"
echo "  dry saw auto-filled from the bucket and the bucket emptied (the drained-source fix)"
# Fuel crafting remainder (slice 46): when a fuel item is burnt, its crafting
# remainder goes back into the tool's containing-item slot (upstream
# `SteamChainsawItem.consumeFuel` inserts it through `ContainerItem.ItemHandler`
# with ignoreFilter and ignoreLock). A lava bucket therefore leaves a bucket in
# the store, which then refuses coal until the bucket is taken out again.
# SELFTEST=steamremainder flips the bucket assertion.
ctl command "clear @s" >/dev/null
ctl command "give @s extended_industrialization:steam_chainsaw" >/dev/null
ctl wait 4
ctl select extended_industrialization:steam_chainsaw >/dev/null
ctl wait 4
say "extended_industrialization steamfill 18000"
REPLY=$(wait_chat "Steam water set to 18000 mB.")
echo "  steamfill fresh saw: $REPLY"
say "extended_industrialization steamfuel lava_bucket 1"
REPLY=$(wait_chat "Steam fuel inserted 1 of minecraft:lava_bucket; store minecraft:lava_bucket x1.")
echo "  steamfuel lava bucket: $REPLY"
ctl command "setblock 189 100 20 minecraft:oak_log" >/dev/null
ctl command "tp @s 189.5 101 20.5" >/dev/null
ctl wait 6
ctl look-at-block 189 100 20 up >/dev/null || true
ctl wait 2
ctl use-item >/dev/null 2>&1 || true
ctl wait 8
STRIPPED=$(ctl block 189 100 20 | jq -r '.name // .block // empty')
echo "  steam saw lava strip: block(189,100,20) = $STRIPPED"
[ "$STRIPPED" = "minecraft:stripped_oak_log" ] || fail "the lava-lit steam chainsaw did not strip the log: $STRIPPED"
SLINE=$(steam_line)
echo "  steam saw after the lava strip: $SLINE"
SR_DONE=0
case "$SLINE" in
    *"fuel minecraft:bucket x1"*) SR_DONE=1 ;;
esac
if [ "$SELFTEST" = steamremainder ]; then
    [ "$SR_DONE" = 0 ] \
        || fail "SELFTEST: the burnt lava bucket left its bucket in the store, so the assertion is alive (selftest: must fail)"
fi
[ "$SR_DONE" = 1 ] || fail "the burnt lava bucket did not leave its crafting remainder in the store: $SLINE"
echo "  the burnt lava bucket left its bucket in the containing-item slot"
say "extended_industrialization steamfuel coal 1"
REPLY=$(wait_chat "Steam fuel inserted 0 of minecraft:coal; store minecraft:bucket x1.")
echo "  steamfuel coal over the bucket: $REPLY"
say "extended_industrialization steamtake 1"
REPLY=$(wait_chat "Steam fuel taken 1; store none.")
echo "  steamtake: $REPLY"
say "extended_industrialization steamfuel coal 2"
REPLY=$(wait_chat "Steam fuel inserted 2 of minecraft:coal; store minecraft:coal x2.")
echo "  steamfuel coal after the take: $REPLY"
# The feeder: no-food, fed, full and flat controls.
ctl command "clear @s" >/dev/null
ctl command "give @s extended_industrialization:robot_auto_feeder" >/dev/null
ctl wait 4
say "extended_industrialization feedercharge 2560"
REPLY=$(wait_chat "Feeder energy set to 2560 FE.")
echo "  feedercharge: $REPLY"
say "extended_industrialization setfood 10"
REPLY=$(wait_chat "Food level set to 10.")
echo "  setfood: $REPLY"
ctl wait 45
FOOD=$(ctl state | jq -r '.player.food')
FLINE=$(feeder_line)
echo "  feeder no-food control: food $FOOD ($FLINE)"
[ "$FOOD" = 10 ] || fail "the feeder fed a player holding no canned food: $FOOD"
[ "$(feeder_fe_of "$FLINE")" = 2560 ] || fail "the feeder spent energy with nothing to eat: $FLINE"
ctl command "give @s extended_industrialization:canned_food 3" >/dev/null
ctl wait 4
ctl wait 45
FOOD=$(ctl state | jq -r '.player.food')
FLINE=$(feeder_line)
echo "  feeder fed: food $FOOD ($FLINE), canned $(inv_count extended_industrialization:canned_food), tin_can $(inv_count extended_industrialization:tin_can)"
[ "$FOOD" = 12 ] || fail "the feeder did not feed the hunger-10 player one canned food (12): $FOOD"
[ "$(feeder_fe_of "$FLINE")" = 0 ] || fail "the feed did not spend exactly 2560 FE: $FLINE"
[ "$(inv_count extended_industrialization:canned_food)" = 2 ] || fail "the feed did not consume exactly one canned food: $(ctl inventory | jq -c '.counts')"
[ "$(inv_count extended_industrialization:tin_can)" = 1 ] || fail "the eaten canned food's tin can did not come back: $(ctl inventory | jq -c '.counts')"
echo "  feeder fed once: food 10 -> 12, exactly 2560 FE spent, one canned food eaten, tin can back"
# Food first, then charge: charging at food 12 lets a feeder tick spend the
# charge before setfood lands (the 0.1.22 feederrace red leg).
say "extended_industrialization setfood 20"
REPLY=$(wait_chat "Food level set to 20.")
echo "  setfood full: $REPLY"
say "extended_industrialization feedercharge 2560"
REPLY=$(wait_chat "Feeder energy set to 2560 FE.")
echo "  feedercharge full control: $REPLY"
ctl wait 45
FOOD=$(ctl state | jq -r '.player.food')
FLINE=$(feeder_line)
echo "  feeder full control: food $FOOD ($FLINE)"
[ "$FOOD" = 20 ] || fail "the feeder fed a full player: $FOOD"
[ "$(feeder_fe_of "$FLINE")" = 2560 ] || fail "the feeder spent energy on a full player: $FLINE"
[ "$(inv_count extended_industrialization:canned_food)" = 2 ] || fail "the feeder ate with a full player: $(ctl inventory | jq -c '.counts')"
echo "  full player: feeder inert, charge and canned food held"
say "extended_industrialization feedercharge 0"
REPLY=$(wait_chat "Feeder energy set to 0 FE.")
echo "  feedercharge flat: $REPLY"
say "extended_industrialization setfood 10"
REPLY=$(wait_chat "Food level set to 10.")
echo "  setfood flat control: $REPLY"
ctl wait 45
FOOD=$(ctl state | jq -r '.player.food')
echo "  feeder flat control: food $FOOD"
[ "$FOOD" = 10 ] || fail "the flat feeder fed a hungry player: $FOOD"
[ "$(inv_count extended_industrialization:canned_food)" = 2 ] || fail "the flat feeder ate a canned food: $(ctl inventory | jq -c '.counts')"
echo "  flat feeder: hungry player unfed, canned food held"
# Nested container extraction (deviation 43's remaining part): the feeder also
# takes its canned food from a container item's contents (upstream's nested
# ItemHandler.ITEM scan), and the tin can goes back to that origin handler, not
# the inventory. The contents are given through the command item component
# syntax and read back from `ctl inventory`'s component SNBT.
# SELFTEST=nestedfeeder flips the bundle fed assertion.
container_components() { # container_components ITEM
    ctl inventory | jq -r --arg i "$1" '[.hotbar[], .main[]] | map(select(.item==$i)) | .[0].components // ""'
}
ctl command "clear @s" >/dev/null
ctl command "give @s extended_industrialization:robot_auto_feeder" >/dev/null
ctl command 'give @s minecraft:bundle[bundle_contents=[{id:"extended_industrialization:canned_food",count:2}]]' >/dev/null
ctl wait 4
BUNDLE_BEFORE=$(container_components minecraft:bundle)
echo "  bundle before: $BUNDLE_BEFORE"
case "$BUNDLE_BEFORE" in
    *extended_industrialization:canned_food*) ;;
    *) fail "the bundle was not given with two canned food inside: '$BUNDLE_BEFORE'" ;;
esac
# Food first, then charge: charging first lets a feeder tick feed during the
# setfood round-trip and the setfood then resets the raised food (the 0.1.22
# feederrace red leg, re-hit here on run 50442689288).
say "extended_industrialization setfood 10"
REPLY=$(wait_chat "Food level set to 10.")
echo "  setfood nested: $REPLY"
say "extended_industrialization feedercharge 2560"
REPLY=$(wait_chat "Feeder energy set to 2560 FE.")
echo "  feedercharge nested: $REPLY"
ctl wait 45
FOOD=$(ctl state | jq -r '.player.food')
FLINE=$(feeder_line)
BUNDLE_AFTER=$(container_components minecraft:bundle)
echo "  feeder nested: food $FOOD ($FLINE), bundle $BUNDLE_AFTER"
if [ "$SELFTEST" = nestedfeeder ]; then
    [ "$FOOD" = 10 ] \
        || fail "SELFTEST: the feeder fed the hunger-10 player from the bundle's contents (food $FOOD), so the assertion is alive (selftest: must fail)"
fi
[ "$FOOD" = 12 ] || fail "the feeder did not feed the hunger-10 player from the bundle's contents (12): $FOOD"
[ "$(feeder_fe_of "$FLINE")" = 0 ] || fail "the nested feed did not spend exactly 2560 FE: $FLINE"
[ "$(inv_count extended_industrialization:canned_food)" = 0 ] || fail "a loose canned food is in the inventory: $(ctl inventory | jq -c '.counts')"
[ "$(inv_count extended_industrialization:tin_can)" = 0 ] || fail "the tin can did not return to the origin bundle: $(ctl inventory | jq -c '.counts')"
[ "$(grep -o 'extended_industrialization:canned_food' <<<"$BUNDLE_AFTER" | wc -l)" = 1 ] \
    || fail "the bundle does not hold one canned food after the feed: $BUNDLE_AFTER"
grep -q 'extended_industrialization:tin_can' <<<"$BUNDLE_AFTER" \
    || fail "the tin can is not back in the origin bundle: $BUNDLE_AFTER"
echo "  nested feeder fed once: food 10 -> 12, exactly 2560 FE spent, bundle 2 canned -> 1 canned + 1 tin can"
# A shulker box (minecraft:container) is not a second nested route at this pin:
# item-container handlers exist only for items a mod declares
# (native_hooks/item_container.rs: "vanilla's items have none"), so only the
# game's own bundle helper answers ITEM_ITEMS for a vanilla item. Recorded in
# notes.md (deviation 43).
ctl wait 4
ctl wait 4
# Restore the empty-hand invariant the loot section's `ctl select 1` assumes
# (third red leg: a chainsaw left in slot 1 breaks its first look/break).
ctl command "clear @s" >/dev/null
ctl wait 4
ctl command "gamemode creative" >/dev/null
ctl wait 4

echo "== every block drops itself: the carried loot tables are 26.3-shaped =="
# Terrain grass grew into the sight line to the beacon (the 0.1.13 red leg
# `e2e-0.1.13-default-red-grass.log`: short_grass at [58,105,15] in the way).
ctl command "fill 57 105 13 59 106 15 minecraft:air" >/dev/null
ctl wait 4
# The boiler phases left the player beside the boilers; go back within survival reach of the
# canning machine before breaking it.
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 10
ctl command "gamemode survival" >/dev/null
ctl wait 6
ctl command "item replace entity @s hotbar.0 with minecraft:stone_pickaxe" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl wait 3
ctl look-at-block "$X" "$Y" "$Z" up >/dev/null
ctl wait 2
BROKE=$(ctl break "$X" "$Y" "$Z" 2>&1 || true)
echo "  break: $BROKE"
jq -e --arg id "$MACHINE" '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
    || fail "the broken machine did not break into its own item (loot table): $BROKE"
gone=$(ctl block "$X" "$Y" "$Z" | jq -r '.name // .block // empty')
echo "  after the break: block($X,$Y,$Z) = $gone"
[ "$gone" = "minecraft:air" ] || fail "the machine did not break ($gone at $X,$Y,$Z)"
echo "  the loot table dropped one $MACHINE"
# The relaunch phase left the LV panel's roof in place; take it away so the crosshair reaches the
# panel itself.
ctl command "setblock $LV 101 0 minecraft:air" >/dev/null
ctl wait 4
for pair in "$LV:lv" "$MV:mv" "$HV:hv"; do
    x=${pair%%:*}
    tier=${pair##*:}
    ctl tp "$x.5" 100 2.5 >/dev/null
    ctl wait 4
    ctl look-at-block "$x" 100 0 up >/dev/null || true
    ctl wait 2
    BROKE=$(ctl break "$x" 100 0 2>&1 || true)
    echo "  break ${tier}_solar_panel at $x,100,0: $BROKE"
    jq -e --arg id "extended_industrialization:${tier}_solar_panel" \
        '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
        || fail "the broken ${tier}_solar_panel did not drop its own item: $BROKE"
done
echo "  each panel's loot table dropped one of its own item"
for pair in "$BX:bronze" "$SX:steel"; do
    x=${pair%%:*}
    tier=${pair##*:}
    ctl tp "$x.5" 100 3.5 >/dev/null
    ctl wait 4
    ctl look-at-block "$x" 100 "$BZ" up >/dev/null || true
    ctl wait 2
    BROKE=$(ctl break "$x" 100 "$BZ" 2>&1 || true)
    echo "  break ${tier}_solar_boiler at $x,100,$BZ: $BROKE"
    jq -e --arg id "extended_industrialization:${tier}_solar_boiler" \
        '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
        || fail "the broken ${tier}_solar_boiler did not drop its own item: $BROKE"
done
echo "  each boiler's loot table dropped one of its own item"
ctl tp 2.5 100 2.5 >/dev/null
ctl wait 4
ctl look-at-block 2 100 0 up >/dev/null || true
ctl wait 2
BROKE=$(ctl break 2 100 0 2>&1 || true)
echo "  break electric_honey_extractor at 2,100,0: $BROKE"
jq -e --arg id "extended_industrialization:electric_honey_extractor" \
    '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
    || fail "the broken electric_honey_extractor did not drop its own item: $BROKE"
echo "  the extractor's loot table dropped one of its own item"
ctl tp -1.5 100 2.5 >/dev/null
ctl wait 4
ctl look-at-block -2 100 0 up >/dev/null || true
ctl wait 2
BROKE=$(ctl break -2 100 0 2>&1 || true)
echo "  break steel_honey_extractor at -2,100,0: $BROKE"
jq -e --arg id "extended_industrialization:steel_honey_extractor" \
    '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
    || fail "the broken steel_honey_extractor did not drop its own item: $BROKE"
echo "  the steel extractor's loot table dropped one of its own item"
for pair in "$ELC:electric" "$BZC:bronze" "$STC:steel"; do
    x=${pair%%:*}; tier=${pair##*:}
    ctl tp "$x.5" 100 3.5 >/dev/null
    ctl wait 4
    ctl look-at-block "$x" 100 "$CPZ" up >/dev/null || true
    ctl wait 2
    BROKE=$(ctl break "$x" 100 "$CPZ" 2>&1 || true)
    echo "  break ${tier}_composter at $x,100,$CPZ: $BROKE"
    jq -e --arg id "extended_industrialization:${tier}_composter" \
        '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
        || fail "the broken ${tier}_composter did not drop its own item: $BROKE"
done
echo "  each composter's loot table dropped one of its own item"
for pair in "$ELB:electric" "$STB:steel"; do
    x=${pair%%:*}; tier=${pair##*:}
    ctl tp "$x.5" 100 4.5 >/dev/null
    ctl wait 4
    ctl look-at-block "$x" 100 "$BRZ" up >/dev/null || true
    ctl wait 2
    BROKE=$(ctl break "$x" 100 "$BRZ" 2>&1 || true)
    echo "  break ${tier}_brewery at $x,100,$BRZ: $BROKE"
    jq -e --arg id "extended_industrialization:${tier}_brewery" \
        '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
        || fail "the broken ${tier}_brewery did not drop its own item: $BROKE"
done
echo "  each brewery's loot table dropped one of its own item"
for pair in "$ELW:electric" "$STW:steel" "$BRW:bronze"; do
    x=${pair%%:*}; tier=${pair##*:}
    ctl tp "$x.5" 100 5.5 >/dev/null
    ctl wait 4
    ctl look-at-block "$x" 100 "$WZ" up >/dev/null || true
    ctl wait 2
    BROKE=$(ctl break "$x" 100 "$WZ" 2>&1 || true)
    echo "  break ${tier}_waste_collector at $x,100,$WZ: $BROKE"
    jq -e --arg id "extended_industrialization:${tier}_waste_collector" \
        '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
        || fail "the broken ${tier}_waste_collector did not drop its own item: $BROKE"
done
echo "  each waste collector's loot table dropped one of its own item"
# The controllers sit at y=104, four above the arena floor the other breaks stand on, so
# each break stands on a temporary stone at the controller's own level. The move there is
# the vanilla console tp, not `ctl tp`: by break time the farmer chunk has unloaded and
# `ctl tp` leaves the player at the waste collectors (15.3 blocks out of reach — the
# red-farmerbreak log, twice); the console tp loads the chunk it lands in.
ctl command "setblock 14 103 16 minecraft:stone" >/dev/null
ctl command "tp @s 14.5 104 16.5" >/dev/null
ctl wait 6
ctl look-at-block "$EFX" 104 "$EFZ" up >/dev/null || true
ctl wait 2
BROKE=$(ctl break "$EFX" 104 "$EFZ" 2>&1 || true)
echo "  break electric_farmer at $EFX,104,$EFZ: $BROKE"
jq -e --arg id "extended_industrialization:electric_farmer" \
    '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
    || fail "the broken electric_farmer did not drop its own item: $BROKE"
ctl command "setblock 20 103 20 minecraft:stone" >/dev/null
ctl command "tp @s 20.5 104 20.5" >/dev/null
ctl wait 6
ctl look-at-block "$SFX" 104 "$SFZ" up >/dev/null || true
ctl wait 2
BROKE=$(ctl break "$SFX" 104 "$SFZ" 2>&1 || true)
echo "  break steam_farmer at $SFX,104,$SFZ: $BROKE"
jq -e --arg id "extended_industrialization:steam_farmer" \
    '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
    || fail "the broken steam_farmer did not drop its own item: $BROKE"
echo "  each farmer's loot table dropped one of its own item"
for pair in "$LSFX:$LSFZ:large_steam_furnace" "$LEFX:$LEFZ:large_electric_furnace" \
            "$LEMX:$LEMZ:large_electric_macerator" "$LSMX:$LSMZ:large_steam_macerator" \
            "$PAX:$PAZ:processing_array" "$EBX:$EBZ:electric_beacon"; do
    bx=${pair%%:*}; rest=${pair#*:}; bz=${rest%%:*}; bid=${rest#*:}
    ctl command "setblock $bx 103 $((bz + 2)) minecraft:stone" >/dev/null
    ctl command "tp @s $bx.5 104 $((bz + 2)).5" >/dev/null
    ctl wait 6
    ctl look-at-block "$bx" 104 "$bz" up >/dev/null || true
    ctl wait 2
    BROKE=$(ctl break "$bx" 104 "$bz" 2>&1 || true)
    echo "  break $bid at $bx,104,$bz: $BROKE"
    jq -e --arg id "extended_industrialization:$bid" \
        '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
        || fail "the broken $bid did not drop its own item: $BROKE"
done
echo "  each large furnace family's loot table dropped one of its own item"
for pair in "70:machine_chainer" "71:machine_chainer_relay"; do
    x=${pair%%:*}; bid=${pair#*:}
    # The console tp, not `ctl tp`: by break time this chunk has unloaded and
    # `ctl tp` leaves the player where it was (the red-tp leg, as slice 11).
    ctl command "tp @s $x.5 100 18.5" >/dev/null
    ctl wait 6
    ctl look-at-block "$x" 100 18 up >/dev/null || true
    ctl wait 2
    BROKE=$(ctl break "$x" 100 18 2>&1 || true)
    echo "  break $bid at $x,100,18: $BROKE"
    jq -e --arg id "extended_industrialization:$bid" \
        '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
        || fail "the broken $bid did not drop its own item: $BROKE"
done
echo "  the chainer's and the relay's loot tables dropped one of their own items"
for pair in "90:20:tesla_tower" "90:34:tesla_receiver" "86:34:mv_tesla_receiver_hatch" "90:60:tesla_receiver" \
            "135:20:tesla_coil" "135:30:tesla_receiver" "132:30:lv_tesla_receiver_hatch" \
            "138:30:hv_tesla_receiver_hatch" "135:36:ev_tesla_receiver_hatch" \
            "86:44:polished_silver_machine_casing" "88:44:copper_tesla_winding" \
            "90:44:electrum_tesla_winding" "92:44:aluminum_tesla_winding" \
            "94:44:annealed_copper_tesla_winding" "96:44:superconductor_tesla_winding" \
            "145:20:large_configurable_chest" "146:20:large_configurable_chest" \
            "157:20:universal_transformer" "161:20:universal_transformer"; do
    bx=${pair%%:*}; rest=${pair#*:}; bz=${rest%%:*}; bid=${rest#*:}
    ctl command "tp @s $bx.5 101 $bz.5" >/dev/null
    ctl wait 6
    ctl look-at-block "$bx" 100 "$bz" up >/dev/null || true
    ctl wait 2
    BROKE=$(ctl break "$bx" 100 "$bz" 2>&1 || true)
    echo "  break $bid at $bx,100,$bz: $BROKE"
    jq -e --arg id "extended_industrialization:$bid" \
        '.block == "minecraft:air" and (.drops[$id] // 0) >= 1' <<<"$BROKE" >/dev/null \
        || fail "the broken $bid did not drop its own item: $BROKE"
done
echo "  each tesla block's loot table dropped one of its own item"
echo "== the farmer's remaining tag plantables: each item's own 26.3 sustain rule =="
# Deviation 30's tail (this slice): the jar's farmer_plantable tag also names sweet
# berries (places sweet_berry_bush), the #minecraft:saplings members the mirrored table
# left out (azalea, flowering_azalea, poplar_sapling) and kelp. The item-to-block route is
# proven (slice 60), so the gate is each plant's own 26.3 mayPlaceOn: a vegetation plant
# (sweet berries, the poplar sapling) stands on #minecraft:supports_vegetation, an azalea on
# #minecraft:supports_azalea, and a kelp head needs water in its cell. A fresh farmer stands
# alone over its own dirt disc with one carved cell; netherrack is in the jar's farmer_dirt
# tag but in no vegetation tag (the differential), and kelp in an air cell is refused.
FPT_X=520; FPT_Y=104; FPT_Z=200
FTX=$((FPT_X - 3)); FTZ=$((FPT_Z - 3))
ctl command "tp @s $((FPT_X + 12)).5 105 $((FPT_Z + 1)).5" >/dev/null
ctl wait 10
ctl command "fill 510 100 190 530 110 210 minecraft:air" >/dev/null
ctl command "fill 514 103 194 526 103 206 minecraft:dirt" >/dev/null
ctl command "fill 514 104 194 526 104 206 minecraft:stone" >/dev/null
ctl command "fill $((FPT_X - 1)) 104 $((FPT_Z - 2)) $((FPT_X + 1)) 104 $FPT_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FPT_X - 1)) 103 $((FPT_Z - 2)) $((FPT_X + 1)) 103 $FPT_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FPT_X - 1)) 102 $((FPT_Z - 2)) $((FPT_X + 1)) 102 $FPT_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
ctl command "fill $((FPT_X - 1)) 101 $((FPT_Z - 2)) $((FPT_X + 1)) 101 $FPT_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "setblock $FPT_X $FPT_Y $FPT_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
ctl command "setblock $FTX 104 $FTZ minecraft:air" >/dev/null
ctl wait 20
LINE=$(info "$FPT_X" "$FPT_Y" "$FPT_Z")
echo "  formed top-up farmer: $LINE"
[ "$(farmer_formed_of "$LINE")" = yes ] || fail "the top-up farmer did not form: $LINE"
say "extended_industrialization farmerplanting $FPT_X $FPT_Y $FPT_Z as_needed"
REPLY=$(wait_chat "Farmer planting mode set to as_needed.")
[ "$REPLY" = "Farmer planting mode set to as_needed." ] \
    || fail "the top-up farmer's planting mode was not set: $REPLY"

# plant_topup SOIL CELL ITEM EXPECTED SLOT0: one planting spell over the carved cell with
# $SOIL under it and $CELL in it; the cell must read $EXPECTED and slot 0 $SLOT0.
plant_topup() { # plant_topup SOIL CELL ITEM EXPECTED SLOT0
    local soil=$1 cell=$2 item=$3 expected=$4 slot=$5 got line
    ctl command "setblock $FTX 103 $FTZ $soil" >/dev/null
    ctl command "setblock $FTX 104 $FTZ $cell" >/dev/null
    put_slot "$FPT_X" "$FPT_Y" "$FPT_Z" 0 "$item" 2
    say "extended_industrialization energy 12800 $FPT_X $FPT_Y $FPT_Z"
    REPLY=$(wait_chat "Energy set to 12800 FE.")
    [ "$REPLY" = "Energy set to 12800 FE." ] \
        || fail "the top-up farmer's buffer did not take 12,800 FE: $REPLY"
    ctl wait 30
    got=$(ctl block "$FTX" 104 "$FTZ" | jq -r '.name // .block // empty')
    line=$(info "$FPT_X" "$FPT_Y" "$FPT_Z")
    echo "  $item over $soil, cell $cell: $got, slot 0 = $(slot_of "$line" 0)"
    [ "$got" = "$expected" ] || fail "$item over $soil placed '$got', expected '$expected'"
    [ "$(slot_of "$line" 0)" = "$slot" ] \
        || fail "$item over $soil left '$(slot_of "$line" 0)' in slot 0, expected '$slot'"
    put_slot "$FPT_X" "$FPT_Y" "$FPT_Z" 0 minecraft:air
}
# The refusals: no vegetation tag, and no water for kelp.
plant_topup minecraft:netherrack minecraft:air minecraft:sweet_berries minecraft:air "minecraft:sweet_berries x2"
plant_topup minecraft:netherrack minecraft:air minecraft:azalea minecraft:air "minecraft:azalea x2"
plant_topup minecraft:dirt minecraft:air minecraft:kelp minecraft:air "minecraft:kelp x2"
# The acceptances, the sweet berry bush last (the vision scene).
plant_topup minecraft:dirt minecraft:air minecraft:poplar_sapling minecraft:poplar_sapling "minecraft:poplar_sapling x1"
plant_topup minecraft:dirt minecraft:air minecraft:azalea minecraft:azalea "minecraft:azalea x1"
plant_topup minecraft:dirt minecraft:water minecraft:kelp minecraft:kelp "minecraft:kelp x1"
plant_topup minecraft:dirt minecraft:air minecraft:sweet_berries minecraft:sweet_berry_bush "minecraft:sweet_berries x1"
if [ "$SELFTEST" = planttopup ]; then
    LAST=$(ctl block "$FTX" 104 "$FTZ" | jq -r '.name // .block // empty')
    [ "$LAST" != minecraft:sweet_berry_bush ] \
        || fail "SELFTEST: the sweet berries planted their bush on dirt, so the assertion is alive (selftest: must fail)"
fi

echo "== the farmer's larger shapes: the size-1 tower forms and works tiles beyond the size-0 disc =="
# The shape coverage row's gap (deviation 27 built both tiers at the smallest shape): the
# registered size is read off the built tower, not a GUI (the processing array's discipline,
# deviation 33), so a size-1 farmer forms as `shape 1` and works its larger disc - 128 tiles
# against 52. The differential: template offset (5, -1, 3) is x^2 + z^2 = 29, outside the
# size-0 disc (4.5^2 truncated 20) and inside size 1's (6.5^2 truncated 42); the size-0 twin
# stays air there while both farmers plant one sapling (the large one on that far tile, the
# twin on an inside tile).
FS1_X=600; FS1_Y=104; FS1_Z=200
FS0_X=640; FS0_Y=104; FS0_Z=200
FS_FAR_DX=5; FS_FAR_DZ=-3
# Creative while the scene is built: the tp below loads the area, then the air
# fill clears the ground under the player, and a survival fall from y=105 is
# lethal (it killed the player in run 50858260445 and every vision frame of
# that run showed the death screen). The planting below is the machine's, so
# no survival step is needed here.
ctl command "gamemode creative" >/dev/null
ctl command "tp @s $((FS1_X + 2)).5 105 $((FS1_Z + 2)).5" >/dev/null
ctl wait 10
# The size-1 electric farmer: five layers (base, base, pipe, pipe, base) over the 6.5 disc.
ctl command "fill 590 98 188 615 112 212 minecraft:air" >/dev/null
ctl command "fill 593 103 192 607 103 206 minecraft:dirt" >/dev/null
# Every crop cell blocked, then one tile carved that only the larger disc has.
ctl command "fill 593 104 192 607 104 206 minecraft:stone" >/dev/null
ctl command "setblock $((FS1_X + FS_FAR_DX)) 104 $((FS1_Z + FS_FAR_DZ)) minecraft:air" >/dev/null
ctl command "fill $((FS1_X - 1)) 104 $((FS1_Z - 2)) $((FS1_X + 1)) 104 $FS1_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FS1_X - 1)) 103 $((FS1_Z - 2)) $((FS1_X + 1)) 103 $FS1_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FS1_X - 1)) 102 $((FS1_Z - 2)) $((FS1_X + 1)) 102 $FS1_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
ctl command "fill $((FS1_X - 1)) 101 $((FS1_Z - 2)) $((FS1_X + 1)) 101 $FS1_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
ctl command "fill $((FS1_X - 1)) 100 $((FS1_Z - 2)) $((FS1_X + 1)) 100 $FS1_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "setblock $FS1_X $FS1_Y $FS1_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
ctl command "tp @s $((FS1_X + 2)).5 105 $((FS1_Z + 2)).5" >/dev/null
ctl wait 20
LINE=$(info "$FS1_X" "$FS1_Y" "$FS1_Z")
echo "  formed size-1 farmer: $LINE"
[ "$(farmer_formed_of "$LINE")" = yes ] || fail "the size-1 farmer did not form: $LINE"
[ "$(farmer_shape_of "$LINE")" = 1 ] \
    || fail "the size-1 farmer read shape $(farmer_shape_of "$LINE"), not 1: $LINE"
echo "  the size-1 shape formed (controller readout: formed yes, shape 1)"
# The size-0 twin: four layers over the 4.5 disc, one inside tile carved.
ctl command "fill 630 98 188 650 112 212 minecraft:air" >/dev/null
ctl command "fill 636 103 195 644 103 205 minecraft:dirt" >/dev/null
ctl command "fill 636 104 195 644 104 205 minecraft:stone" >/dev/null
ctl command "setblock $((FS0_X - 4)) 104 $FS0_Z minecraft:air" >/dev/null
ctl command "fill $((FS0_X - 1)) 104 $((FS0_Z - 2)) $((FS0_X + 1)) 104 $FS0_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FS0_X - 1)) 103 $((FS0_Z - 2)) $((FS0_X + 1)) 103 $FS0_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "fill $((FS0_X - 1)) 102 $((FS0_Z - 2)) $((FS0_X + 1)) 102 $FS0_Z extended_industrialization:steel_machine_casing_pipe" >/dev/null
ctl command "fill $((FS0_X - 1)) 101 $((FS0_Z - 2)) $((FS0_X + 1)) 101 $FS0_Z extended_industrialization:steel_machine_casing" >/dev/null
ctl command "setblock $FS0_X $FS0_Y $FS0_Z extended_industrialization:electric_farmer[facing=south]" >/dev/null
ctl command "tp @s $((FS0_X + 2)).5 105 $((FS0_Z + 2)).5" >/dev/null
ctl wait 20
LINE=$(info "$FS0_X" "$FS0_Y" "$FS0_Z")
echo "  formed size-0 twin: $LINE"
[ "$(farmer_formed_of "$LINE")" = yes ] || fail "the size-0 twin did not form: $LINE"
[ "$(farmer_shape_of "$LINE")" = 0 ] \
    || fail "the size-0 twin read shape $(farmer_shape_of "$LINE"), not 0: $LINE"
put_slot "$FS1_X" "$FS1_Y" "$FS1_Z" 0 minecraft:oak_sapling
put_slot "$FS0_X" "$FS0_Y" "$FS0_Z" 0 minecraft:oak_sapling
say "extended_industrialization energy 12800 $FS1_X $FS1_Y $FS1_Z"
REPLY=$(wait_chat "Energy set to 12800 FE.")
[ "$REPLY" = "Energy set to 12800 FE." ] || fail "the size-1 farmer's buffer did not take 12,800 FE: $REPLY"
say "extended_industrialization energy 12800 $FS0_X $FS0_Y $FS0_Z"
REPLY=$(wait_chat "Energy set to 12800 FE.")
[ "$REPLY" = "Energy set to 12800 FE." ] || fail "the size-0 twin's buffer did not take 12,800 FE: $REPLY"
FS1_FAR=minecraft:air
FS0_NEAR=minecraft:air
for _ in $(seq 1 40); do
    FS1_FAR=$(ctl block $((FS1_X + FS_FAR_DX)) 104 $((FS1_Z + FS_FAR_DZ)) | jq -r '.name // .block // empty')
    FS0_NEAR=$(ctl block $((FS0_X - 4)) 104 $FS0_Z | jq -r '.name // .block // empty')
    if [ "$FS1_FAR" = minecraft:oak_sapling ] && [ "$FS0_NEAR" = minecraft:oak_sapling ]; then
        break
    fi
    ctl wait 5
done
LINE1=$(info "$FS1_X" "$FS1_Y" "$FS1_Z")
LINE0=$(info "$FS0_X" "$FS0_Y" "$FS0_Z")
FS0_FAR=$(ctl block $((FS0_X + FS_FAR_DX)) 104 $((FS0_Z + FS_FAR_DZ)) | jq -r '.name // .block // empty')
echo "  size-1 far tile $(($FS1_X + FS_FAR_DX)),104,$((FS1_Z + FS_FAR_DZ)): $FS1_FAR; size-0 twin same offset: $FS0_FAR; twin inside tile: $FS0_NEAR"
echo "  size-1 after planting: $LINE1"
echo "  size-0 twin after planting: $LINE0"
if [ "$SELFTEST" = shapes ]; then
    [ "$FS1_FAR" != minecraft:oak_sapling ] \
        || fail "SELFTEST: the size-1 farmer planted the disc tile beyond the size-0 radius, so the assertion is alive (selftest: must fail)"
fi
[ "$FS1_FAR" = minecraft:oak_sapling ] \
    || fail "the size-1 farmer did not plant at $((FS1_X + FS_FAR_DX)),104,$((FS1_Z + FS_FAR_DZ)): $FS1_FAR"
[ "$(slot_of "$LINE1" 0)" = empty ] || fail "the size-1 farmer's planted sapling was not taken: $LINE1"
[ "$FS0_NEAR" = minecraft:oak_sapling ] \
    || fail "the size-0 twin did not plant its inside tile: $FS0_NEAR"
[ "$(slot_of "$LINE0" 0)" = empty ] || fail "the size-0 twin's planted sapling was not taken: $LINE0"
[ "$FS0_FAR" = minecraft:air ] \
    || fail "the size-0 twin planted the offset outside its disc: $FS0_FAR"
echo "  the larger disc planted where the smallest cannot (the same offset stays air in the twin)"

echo "== the steam farmer's larger shape: the size-1 tower forms and works the far disc tile =="
# The shape coverage row's remaining gap (slice 62 proved the size-1 tower on the electric
# farmer): the steam tier's second registered shape (height 5) is unit-tested only. The same
# template rule applies - the built tower decides the index, smallest first - so the steam
# size-1 tower reads shape 1 and plants on template (5, -1, 3) (x^2 + z^2 = 34: beyond size
# 0's truncated 20, inside size 1's 42), while its size-0 twin's same offset stays air.
FS2_X=680; FS2_Y=104; FS2_Z=240
FS3_X=720; FS3_Y=104; FS3_Z=240
ctl command "gamemode creative" >/dev/null
ctl command "tp @s $((FS2_X + 2)).5 105 $((FS2_Z + 2)).5" >/dev/null
ctl wait 10
# The size-1 steam farmer: five layers (base, base, pipe, pipe, base) over the 6.5 disc.
ctl command "fill 666 96 226 694 116 254 minecraft:air" >/dev/null
ctl command "fill 672 103 232 688 103 248 minecraft:dirt" >/dev/null
ctl command "fill 672 104 232 688 104 248 minecraft:stone" >/dev/null
ctl command "setblock $((FS2_X + FS_FAR_DX)) 104 $((FS2_Z + FS_FAR_DZ)) minecraft:air" >/dev/null
# Water beside the far tile's soil: sugar cane wants it (the planting-mode phase's rule).
ctl command "setblock $((FS2_X + FS_FAR_DX + 1)) 103 $((FS2_Z + FS_FAR_DZ)) minecraft:water" >/dev/null
ctl command "fill $((FS2_X - 1)) 104 $((FS2_Z - 2)) $((FS2_X + 1)) 104 $FS2_Z extended_industrialization:bronze_plated_bricks" >/dev/null
ctl command "fill $((FS2_X - 1)) 103 $((FS2_Z - 2)) $((FS2_X + 1)) 103 $FS2_Z extended_industrialization:bronze_plated_bricks" >/dev/null
ctl command "fill $((FS2_X - 1)) 102 $((FS2_Z - 2)) $((FS2_X + 1)) 102 $FS2_Z extended_industrialization:bronze_machine_casing_pipe" >/dev/null
ctl command "fill $((FS2_X - 1)) 101 $((FS2_Z - 2)) $((FS2_X + 1)) 101 $FS2_Z extended_industrialization:bronze_machine_casing_pipe" >/dev/null
ctl command "fill $((FS2_X - 1)) 100 $((FS2_Z - 2)) $((FS2_X + 1)) 100 $FS2_Z extended_industrialization:bronze_plated_bricks" >/dev/null
ctl command "setblock $FS2_X $FS2_Y $FS2_Z extended_industrialization:steam_farmer[facing=south]" >/dev/null
ctl command "tp @s $((FS2_X + 2)).5 105 $((FS2_Z + 2)).5" >/dev/null
ctl wait 20
LINE2=$(info "$FS2_X" "$FS2_Y" "$FS2_Z")
echo "  formed steam size-1 farmer: $LINE2"
[ "$(farmer_formed_of "$LINE2")" = yes ] || fail "the steam size-1 farmer did not form: $LINE2"
[ "$(farmer_shape_of "$LINE2")" = 1 ] \
    || fail "the steam size-1 farmer read shape $(farmer_shape_of "$LINE2"), not 1: $LINE2"
echo "  the steam size-1 shape formed (controller readout: formed yes, shape 1)"
# The size-0 steam twin: four layers over the 4.5 disc, one inside tile carved.
ctl command "fill 708 96 228 732 116 252 minecraft:air" >/dev/null
ctl command "fill 716 103 235 724 103 245 minecraft:dirt" >/dev/null
ctl command "fill 716 104 235 724 104 245 minecraft:stone" >/dev/null
ctl command "setblock $((FS3_X - 4)) 104 $FS3_Z minecraft:air" >/dev/null
ctl command "setblock $((FS3_X - 5)) 103 $FS3_Z minecraft:water" >/dev/null
ctl command "fill $((FS3_X - 1)) 104 $((FS3_Z - 2)) $((FS3_X + 1)) 104 $FS3_Z extended_industrialization:bronze_plated_bricks" >/dev/null
ctl command "fill $((FS3_X - 1)) 103 $((FS3_Z - 2)) $((FS3_X + 1)) 103 $FS3_Z extended_industrialization:bronze_plated_bricks" >/dev/null
ctl command "fill $((FS3_X - 1)) 102 $((FS3_Z - 2)) $((FS3_X + 1)) 102 $FS3_Z extended_industrialization:bronze_machine_casing_pipe" >/dev/null
ctl command "fill $((FS3_X - 1)) 101 $((FS3_Z - 2)) $((FS3_X + 1)) 101 $FS3_Z extended_industrialization:bronze_plated_bricks" >/dev/null
ctl command "setblock $FS3_X $FS3_Y $FS3_Z extended_industrialization:steam_farmer[facing=south]" >/dev/null
ctl command "tp @s $((FS3_X + 2)).5 105 $((FS3_Z + 2)).5" >/dev/null
ctl wait 20
LINE3=$(info "$FS3_X" "$FS3_Y" "$FS3_Z")
echo "  formed steam size-0 twin: $LINE3"
[ "$(farmer_formed_of "$LINE3")" = yes ] || fail "the steam size-0 twin did not form: $LINE3"
[ "$(farmer_shape_of "$LINE3")" = 0 ] \
    || fail "the steam size-0 twin read shape $(farmer_shape_of "$LINE3"), not 0: $LINE3"
put_slot "$FS2_X" "$FS2_Y" "$FS2_Z" 0 minecraft:sugar_cane
put_slot "$FS3_X" "$FS3_Y" "$FS3_Z" 0 minecraft:sugar_cane
say "extended_industrialization fluid 1280 $FS2_X $FS2_Y $FS2_Z steam"
REPLY=$(wait_chat "Inserted 1280 mB of extended_industrialization:steam into tank 0.")
echo "  size-1 steam: $REPLY"
[ "$REPLY" = "Inserted 1280 mB of extended_industrialization:steam into tank 0." ] \
    || fail "the steam size-1 farmer's tank did not take 1,280 mB: $REPLY"
say "extended_industrialization fluid 1280 $FS3_X $FS3_Y $FS3_Z steam"
REPLY=$(wait_chat "Inserted 1280 mB of extended_industrialization:steam into tank 0.")
echo "  twin steam: $REPLY"
[ "$REPLY" = "Inserted 1280 mB of extended_industrialization:steam into tank 0." ] \
    || fail "the steam size-0 twin's tank did not take 1,280 mB: $REPLY"
FS2_FAR=minecraft:air
FS3_NEAR=minecraft:air
for _ in $(seq 1 60); do
    FS2_FAR=$(ctl block $((FS2_X + FS_FAR_DX)) 104 $((FS2_Z + FS_FAR_DZ)) | jq -r '.name // .block // empty')
    FS3_NEAR=$(ctl block $((FS3_X - 4)) 104 $FS3_Z | jq -r '.name // .block // empty')
    if [ "$FS2_FAR" = minecraft:sugar_cane ] && [ "$FS3_NEAR" = minecraft:sugar_cane ]; then
        break
    fi
    ctl wait 5
done
# Read the twin's far offset before the info round-trips: the 1,280 mB pays 40 ticks,
# and the steam tier's 40-tick harvest would take the planted cane after that.
FS3_FAR=$(ctl block $((FS3_X + FS_FAR_DX)) 104 $((FS3_Z + FS_FAR_DZ)) | jq -r '.name // .block // empty')
LINE2=$(info "$FS2_X" "$FS2_Y" "$FS2_Z")
LINE3=$(info "$FS3_X" "$FS3_Y" "$FS3_Z")
echo "  size-1 far tile $((FS2_X + FS_FAR_DX)),104,$((FS2_Z + FS_FAR_DZ)): $FS2_FAR; size-0 twin same offset: $FS3_FAR; twin inside tile: $FS3_NEAR"
echo "  steam size-1 after planting: $LINE2"
echo "  steam size-0 twin after planting: $LINE3"
if [ "$SELFTEST" = shapes2 ]; then
    [ "$FS2_FAR" != minecraft:sugar_cane ] \
        || fail "SELFTEST: the steam size-1 farmer planted the far disc tile beyond the size-0 radius, so the assertion is alive (selftest: must fail)"
fi
[ "$FS2_FAR" = minecraft:sugar_cane ] \
    || fail "the steam size-1 farmer did not plant at $((FS2_X + FS_FAR_DX)),104,$((FS2_Z + FS_FAR_DZ)): $FS2_FAR"
[ "$(slot_of "$LINE2" 0)" = empty ] || fail "the steam size-1 farmer's planted cane was not taken: $LINE2"
[ "$FS3_NEAR" = minecraft:sugar_cane ] \
    || fail "the steam size-0 twin did not plant its inside tile: $FS3_NEAR"
[ "$(slot_of "$LINE3" 0)" = empty ] || fail "the steam size-0 twin's planted cane was not taken: $LINE3"
[ "$FS3_FAR" = minecraft:air ] \
    || fail "the steam size-0 twin planted the offset outside its disc: $FS3_FAR"
echo "  the steam larger disc planted where the smallest cannot (the same offset stays air in the twin)"

ctl command "gamemode creative" >/dev/null
ctl wait 4
ctl quit >/dev/null 2>&1 || true
sleep 2

capture_frames

control

echo "PASS: the canning machine's two water recipes ran with their ingredients consumed and a non-water potion started no run; the declared honey fluid filled a second machine's tank and its two honey recipes ran with bottle and 250 mB consumed each way; the LV panel's buffer rose in the sun, stood still under a covered sky, at midnight and with another tier's cell, its FE left through the energy capability on every face but the top, the MV and HV panels made their own rates, a distilled-water panel made 480 FE/t and wore its cell half as fast as the dry one; the bronze boiler made steam in the sun (and none dry or covered), its steam left through the declared fluid capability, half calcification halved its rate and an axe scraped it back to zero while a stick did not, the steel boiler made its own rate and tank size, a distilled-water boiler made steam at 0% calcification and did not advance where the plain one crossed to 51%, the extractor took one honey level (3 -> 2) for 400 mB of honey at exactly 400 EU and gave it out through the fluid capability while a hive-less control spent nothing, a low-signal redstone module with a redstone block beside the extractor banked no pumping ticks, spent no FE and took no honey level for 120 ticks while a no-module twin harvested beside the same block, and the pump resumed when the block left, the steel extractor took one honey level (3 -> 2) for 200 mB of honey at exactly 200 mB of steam spent and gave it out through the fluid capability while a steam-less control facing a hive took nothing, the composter's manager recipe turned bone meal, mulch and 150 mB of manure into 200 mB of composted manure on the electric tier for exactly 400 EU and on the steel tier for exactly 400 mB of steam, its generated recipe turned 4 pumpkin pies into 2 bone meal on the electric tier and on bronze for exactly 200 mB of steam while a steam-less bronze composter ran nothing, the brewery brewed 4 awkward potions from 4 water bottles, 1 nether wart and exactly 1 mB of blazing essence on the electric tier for exactly 400 EU and on steel for exactly 400 mB of steam while a steam-less steel brewery ran nothing, the waste collectors harvested 2000, 1000 and 500 mB of manure with an animal over them for exactly 12000 FE, 600 mB and 300 mB of steam spent while a source-less electric collector and a steam-less steel collector spent and harvested nothing, the farmers formed on their documented shapes, the electric farmer harvested 2 sugar cane for exactly 320 EU and planted a sapling from its inputs for another 320 EU, the steam farmer's mis-shaped control spent and harvested nothing until the missing pipe block went in and then harvested 2 sugar cane for exactly 1280 mB of steam, the large steam furnace's mis-shaped control smelted nothing until the missing fire-clay block went in and then smelted a batch of 8 cobblestone for exactly 2400 mB of steam, the large electric furnace smelted a batch of 6 cobblestone on its cupronickel tier for exactly 18000 FE and a batch of 8 on its kanthal tier for exactly 24000 FE, the large electric macerator macerated 16 stone for exactly 24000 FE and the large steam macerator 8 stone for exactly 1200 mB of steam, the processing array formed on its documented shape, a mis-shaped control spent and ran nothing until the missing casing went in, and with one electric canning machine in its slot it filled one glass bottle from 350 mB of water for exactly 2000 FE spent (batch 1), the filled bottle leaving through the container capability, the electric beacon formed on its documented pyramid shape, a mis-shaped and a beam-blocked control spent and took nothing, an unpowered beacon refused its potion at the mojangtables gate (no potion-effects read at this pin: FE intact, potion kept, nothing applied, refusal recorded) and a powered beacon 40 blocks out refused it the same way, and the machine's buffer, both tanks and slots, the panels' cells and the boilers' steam, water and calcification survived a relaunch, a stone in a machine chainer's line left it unlinked with its 2000 FE held and its target untouched, the relay in the line linked the chained canning machine but an empty store still spent and applied nothing, and exactly one cycle's 2000 FE forwarded through the chain filled the bottle with both stores parsed spent to 0, the copper tesla tower formed on its 212-block shape, a mis-shaped tower held its 16000 FE fill and an unpowered one fed nothing, one cycle parsed exact (tower 16000 -> 0 FE paying 640 drain, receiver 0 -> 15360 FE read back through info and drained through the capability) with the wrong-voltage MV hatch and the far receiver inert, and the coil paid its 20 FE drain and transmitted its 2560 FE/t limit (1,280 FE fair share to its receiver), and the large configurable chest took 5 cobblestone through the west-face item capability into slot 0, moved nothing while auto-extract was off, refused a slot configured closed (the stack landed in slot 1) and stored nothing with every slot closed, then with its output configured east and extract on emptied slot 0 into the east neighbour's slot 0 on the tick (source filled 0/54, target slot 0 = minecraft:cobblestone x5) and gave the stack back out through the item capability, and the universal transformer drained 25600 FE filled through the energy capability exactly to the same-tier neighbour (LV west in the equal branch with the MV hatch east and the output-face receiver north at 0, MV west on the output face in the LV->MV step-up with the east MV hatch and the north LV receiver at 0) and refused a superconductor pairing, and the nano suit and electric tools: the charged drill mined diamond ore for exactly 20480 FE spent with the diamond out while the flat drill's ore stood unbroken at speed 0, the chainsaw stripped a log and one landed hit each spent exactly 20480 FE, and the worn charged nano helmet granted minecraft:night_vision while draining 40 FE a tick (flat it granted nothing and read protection none flat), and the steam chainsaw filled to 18000 mB from a water block (dry controls inert), lit one of two coal on the first strip and none on the second while burning, spent water and burn ticks together at 5 a tick and topped up from a bucket that emptied, and the robot auto feeder fed a hunger-10 player one canned food for exactly 2560 FE with the tin can back while its no-food, full and flat controls stayed inert, and the lethal tesla coil hurt its in-box cow for exactly 2.0 health a hit at 40 FE every 20 paid ticks (10.0 -> 8.0 -> 6.0) with the unpowered and out-of-box cows untouched and the player safe until its toggle was turned on (20.0 kept off, 18.0 on), and the canning machine's generated canned-food row turned 2 tin cans and 1 apple into 2 canned food for exactly 2000 FE while a glass-bottle wrong-container control spent and took nothing, and the steel canning machine ran nothing steam-less (parsed steam unchanged) and filled one water bottle for exactly 200 mB of steam spent (parsed 200 -> 0) with the bottle and its 350 mB of water consumed, and emptied one honey bucket into one empty bucket and 1000 mB of honey in its output tank for exactly 200 mB of steam spent (parsed 200 -> 0, out 0 -> 1000) while its steam-less control kept the bucket and the tank unchanged, and the hatch replace-swap swapped a copper-linked LV hatch to MV by hand with the electrum-selected calibrator in the offhand (link success to the electrum tower at 12345 FE carried exact on the MV tier) while an unlinked LV hatch swapped empty-offhand to MV at no_link with 6789 FE carried exact and inert under one powered electrum cycle as the swapped hatch took its exact 61440 FE share, and the smalllists runtime reads: the farmer disc tile swapped dirt to grass_block still formed yes, to stone formed no and back to dirt formed yes (the farmer_dirt tag read at run time), the charged chainsaw stripped oak_log and the lit steam saw stripped oak_log from the logs tag, and the charged drill flattened grass_block to dirt_path for exactly 20480 FE while plain dirt stayed dirt, and the processing array with one electric brewery in its slot brewed 4 awkward potions from 4 water bottles, 1 nether wart and exactly 1 mB of blazing essence for exactly 4000 FE spent (batch 1) while the empty-slot control with the same inputs spent and took nothing (parsed FE 4000 intact), and the lethal coil credited the fake player Tesla named for its recorded placer UUID (parsed fake readout == saved placer string) as its in-box cow died for exactly 40 FE a hit with the placer kept at 20.0, and the quantum behaviours: the suitless fall dropped parsed health (20.0 -> below 19) while the full quantum set cancelled the same fall at parsed 20.0, the charged nano saber left the 100 hp golem at exactly 85.0, and the quantum saber one-shot it by melee hit and by sweep, each read back parsed, and the travelling saber sweep hit a golem 10 blocks downrange for exactly 15 parsed (100.0 -> 85.0) where the instant 4.5-block form misses with the off-axis control untouched, a stone wall between discarded it with no hit past (fired for its 81920 FE, target kept 100.0, and the same shot landed 100.0 -> 85.0 once the wall was removed), the quantum travelling sweep one-shot its 10-block golem, and the nano travelling shot spent exactly 81920 FE (8192 EU) with the 20-tick cooldown refusing the immediate second use, and the nano suite wheel toggle: the scroll-at probe stayed inert parsed while the wheel-path speedstep command stepped the speed 5 to 4 to 5 clamped at 10 beside the inert toolset control, and the LV panel auto-output its cell's 320 FE/t into its north neighbour with no drain command (an MV panel pushed nothing into an LV neighbour), its low-signal redstone module froze the generator and the cell's wear on a neighbour signal and resumed when the block left, and a covered sky froze it too, and the electric farmer's low-signal redstone module beside a redstone block banked no process ticks, spent no FE and harvested nothing over 40 ticks, then harvested 2 sugar cane for exactly 320 EU once the block left, while a no-module twin beside the same block harvested, and the hydrating farmer watered its dry farmland tile to moisture 7 for exactly 50 mB of water on a paid 64-EU tick while a water-less twin paid the same ticks and left its farmland at moisture 0, and the extractor auto-extracted its harvested 400 mB of honey into the canning machine on its output face with no drain command (its own tank read 0) while a no-neighbour extractor kept its 400 mB, and the waste collector auto-extracted its 2,000 mB of manure into its neighbour while a no-neighbour twin kept its 2,000 mB, and the fertilizing farmer grew its wheat tile from one npk charge (parsed fertilizer 500 -> 470 mB) on its tenth paid tick while the fertilizer-less twin left its wheat at age 0, and the looting module fitted by farmerenchant surcharged the electric tick to exactly 96 EU (960 FE a tick) and raised eight two-block sugar cane harvests to $MODULE_TOTAL drops while the module-less twin harvested exactly 2 a column ($PLAIN_TOTAL), and the electric farmer's planting mode: its default read alternating_lines and two plantable types on two empty tiles in different lines planted the even line's oak sapling and the odd line's sugar cane with both inputs spent one each, as_needed then planted the first type on both tiles and kept the second in its input, and with one type the first tile planted on one interval while the second stayed empty, the steam farmer's fixed mode reading as_needed and refusing a change, and the tilling farmer turned its netherrack-disc dirt tile into farmland and the hydrating task watered it to moisture 7 for 50 mB while the toggle-off twin and a water-less twin left their dirt tiles and water untouched, and the top-up farmer planted sweet berries, azalea, poplar and kelp only where each plant's own 26.3 sustain rule accepts (netherrack and a dry kelp cell refused, the input kept, one planted type spent), and the size-1 electric farmer formed as shape 1 and planted its sapling on a disc tile beyond the size-0 radius while the size-0 twin planted only inside its own disc (the same offset stayed air), and the steam size-1 farmer formed as shape 1 and planted its sugar cane on the far disc tile while the steam size-0 twin's same offset stayed air, and the farmers' GUI output-face and adjustable-capacity surface pushed 64 saplings east into a chest while a stone-facing twin kept its slots, refused a further automation insert past an adjusted capacity of 8 (slot 1 took it) where a default slot took all 16, and round-tripped Cap + and Output widget presses through menu_button_click (16 and down)"
