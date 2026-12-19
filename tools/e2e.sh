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
# distilled_water_of LINE: the millibuckets of distilled water in a boiler's input tank.
distilled_water_of() { sed -nE 's/.*water ([0-9]+) mB of extended_industrialization:distilled_water.*/\1/p' <<<"$1"; }
# waste_manure_of LINE: the millibuckets of manure in a waste collector's output tank.
waste_manure_of() { sed -nE 's/.*manure ([0-9]+)\/[0-9]+ mB of extended_industrialization:manure.*/\1/p' <<<"$1"; }
# waste_pumping_of LINE: a waste collector's banked pumping ticks.
waste_pumping_of() { sed -nE 's/.*pumping ([0-9]+)\/[0-9]+, animals.*/\1/p' <<<"$1"; }
# animals_of LINE: the animals counted over a waste collector.
animals_of() { sed -nE 's/.*animals ([0-9]+),.*/\1/p' <<<"$1"; }
# farmer_formed_of LINE: whether a farmer's shape currently matches.
farmer_formed_of() { sed -nE 's/.*formed (yes|no),.*/\1/p' <<<"$1"; }
# farmer_process_of LINE: a farmer's banked process ticks.
farmer_process_of() { sed -nE 's/.*process ([0-9]+)\/1200.*/\1/p' <<<"$1"; }
# farmer_water_of LINE: the millibuckets of water in a farmer's water tank.
farmer_water_of() { sed -nE 's/.*water ([0-9]+) mB of minecraft:water.*/\1/p' <<<"$1"; }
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

PACKAGE=$PORT/extended_industrialization.hmod
if [ -f "$PACKAGE" ]; then
    echo "package: $PACKAGE, $(stat -c %s "$PACKAGE") bytes, sha256 $(sha256sum "$PACKAGE" | cut -d' ' -f1)"
fi
echo "game: $GAME"

echo "== launch (Overworld arena at y=100, the package's own content and code) =="
launch
arena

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
ctl command "tp @s 240.5 101 21.5" >/dev/null
ctl wait 6
ctl look-at-block 240 100 20 up >/dev/null || true
ctl wait 2
BROKE=$(ctl break 240 100 20 2>&1 || true)
echo "  break lethal_tesla_coil: $BROKE"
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
ctl select extended_industrialization:looting_module >/dev/null 2>&1 || true
ctl wait 4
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
ctl command "gamemode creative" >/dev/null
ctl wait 4
ctl quit >/dev/null 2>&1 || true
sleep 2

control

echo "PASS: the canning machine's two water recipes ran with their ingredients consumed and a non-water potion started no run; the declared honey fluid filled a second machine's tank and its two honey recipes ran with bottle and 250 mB consumed each way; the LV panel's buffer rose in the sun, stood still under a covered sky, at midnight and with another tier's cell, its FE left through the energy capability on every face but the top, the MV and HV panels made their own rates, a distilled-water panel made 480 FE/t and wore its cell half as fast as the dry one; the bronze boiler made steam in the sun (and none dry or covered), its steam left through the declared fluid capability, half calcification halved its rate and an axe scraped it back to zero while a stick did not, the steel boiler made its own rate and tank size, a distilled-water boiler made steam at 0% calcification and did not advance where the plain one crossed to 51%, the extractor took one honey level (3 -> 2) for 400 mB of honey at exactly 400 EU and gave it out through the fluid capability while a hive-less control spent nothing, the steel extractor took one honey level (3 -> 2) for 200 mB of honey at exactly 200 mB of steam spent and gave it out through the fluid capability while a steam-less control facing a hive took nothing, the composter's manager recipe turned bone meal, mulch and 150 mB of manure into 200 mB of composted manure on the electric tier for exactly 400 EU and on the steel tier for exactly 400 mB of steam, its generated recipe turned 4 pumpkin pies into 2 bone meal on the electric tier and on bronze for exactly 200 mB of steam while a steam-less bronze composter ran nothing, the brewery brewed 4 awkward potions from 4 water bottles, 1 nether wart and exactly 1 mB of blazing essence on the electric tier for exactly 400 EU and on steel for exactly 400 mB of steam while a steam-less steel brewery ran nothing, the waste collectors harvested 2000, 1000 and 500 mB of manure with an animal over them for exactly 12000 FE, 600 mB and 300 mB of steam spent while a source-less electric collector and a steam-less steel collector spent and harvested nothing, the farmers formed on their documented shapes, the electric farmer harvested 2 sugar cane for exactly 320 EU and planted a sapling from its inputs for another 320 EU, the steam farmer's mis-shaped control spent and harvested nothing until the missing pipe block went in and then harvested 2 sugar cane for exactly 1280 mB of steam, the large steam furnace's mis-shaped control smelted nothing until the missing fire-clay block went in and then smelted a batch of 8 cobblestone for exactly 2400 mB of steam, the large electric furnace smelted a batch of 6 cobblestone on its cupronickel tier for exactly 18000 FE and a batch of 8 on its kanthal tier for exactly 24000 FE, the large electric macerator macerated 16 stone for exactly 24000 FE and the large steam macerator 8 stone for exactly 1200 mB of steam, the processing array formed on its documented shape, a mis-shaped control spent and ran nothing until the missing casing went in, and with one electric canning machine in its slot it filled one glass bottle from 350 mB of water for exactly 2000 FE spent (batch 1), the filled bottle leaving through the container capability, the electric beacon formed on its documented pyramid shape, a mis-shaped and a beam-blocked control spent and took nothing, an unpowered beacon refused its potion at the mojangtables gate (no potion-effects read at this pin: FE intact, potion kept, nothing applied, refusal recorded) and a powered beacon 40 blocks out refused it the same way, and the machine's buffer, both tanks and slots, the panels' cells and the boilers' steam, water and calcification survived a relaunch, a stone in a machine chainer's line left it unlinked with its 2000 FE held and its target untouched, the relay in the line linked the chained canning machine but an empty store still spent and applied nothing, and exactly one cycle's 2000 FE forwarded through the chain filled the bottle with both stores parsed spent to 0, the copper tesla tower formed on its 212-block shape, a mis-shaped tower held its 16000 FE fill and an unpowered one fed nothing, one cycle parsed exact (tower 16000 -> 0 FE paying 640 drain, receiver 0 -> 15360 FE read back through info and drained through the capability) with the wrong-voltage MV hatch and the far receiver inert, and the coil paid its 20 FE drain and transmitted its 2560 FE/t limit (1,280 FE fair share to its receiver), and the large configurable chest took 5 cobblestone through the west-face item capability into slot 0, moved nothing while auto-extract was off, refused a slot configured closed (the stack landed in slot 1) and stored nothing with every slot closed, then with its output configured east and extract on emptied slot 0 into the east neighbour's slot 0 on the tick (source filled 0/54, target slot 0 = minecraft:cobblestone x5) and gave the stack back out through the item capability, and the universal transformer drained 25600 FE filled through the energy capability exactly to the same-tier neighbour (LV west in the equal branch with the MV hatch east and the output-face receiver north at 0, MV west on the output face in the LV->MV step-up with the east MV hatch and the north LV receiver at 0) and refused a superconductor pairing, and the nano suit and electric tools: the charged drill mined diamond ore for exactly 20480 FE spent with the diamond out while the flat drill's ore stood unbroken at speed 0, the chainsaw stripped a log and one landed hit each spent exactly 20480 FE, and the worn charged nano helmet granted minecraft:night_vision while draining 40 FE a tick (flat it granted nothing and read protection none flat), and the steam chainsaw filled to 18000 mB from a water block (dry controls inert), lit one of two coal on the first strip and none on the second while burning, spent water and burn ticks together at 5 a tick and topped up from a bucket that emptied, and the robot auto feeder fed a hunger-10 player one canned food for exactly 2560 FE with the tin can back while its no-food, full and flat controls stayed inert, and the lethal tesla coil hurt its in-box cow for exactly 2.0 health a hit at 40 FE every 20 paid ticks (10.0 -> 8.0 -> 6.0) with the unpowered and out-of-box cows untouched and the player safe until its toggle was turned on (20.0 kept off, 18.0 on), and the canning machine's generated canned-food row turned 2 tin cans and 1 apple into 2 canned food for exactly 2000 FE while a glass-bottle wrong-container control spent and took nothing, and the steel canning machine ran nothing steam-less (parsed steam unchanged) and filled one water bottle for exactly 200 mB of steam spent (parsed 200 -> 0) with the bottle and its 350 mB of water consumed, and emptied one honey bucket into one empty bucket and 1000 mB of honey in its output tank for exactly 200 mB of steam spent (parsed 200 -> 0, out 0 -> 1000) while its steam-less control kept the bucket and the tank unchanged, and the hatch replace-swap swapped a copper-linked LV hatch to MV by hand with the electrum-selected calibrator in the offhand (link success to the electrum tower at 12345 FE carried exact on the MV tier) while an unlinked LV hatch swapped empty-offhand to MV at no_link with 6789 FE carried exact and inert under one powered electrum cycle as the swapped hatch took its exact 61440 FE share, and the smalllists runtime reads: the farmer disc tile swapped dirt to grass_block still formed yes, to stone formed no and back to dirt formed yes (the farmer_dirt tag read at run time), the charged chainsaw stripped oak_log and the lit steam saw stripped oak_log from the logs tag, and the charged drill flattened grass_block to dirt_path for exactly 20480 FE while plain dirt stayed dirt, and the processing array with one electric brewery in its slot brewed 4 awkward potions from 4 water bottles, 1 nether wart and exactly 1 mB of blazing essence for exactly 4000 FE spent (batch 1) while the empty-slot control with the same inputs spent and took nothing (parsed FE 4000 intact), and the lethal coil credited the fake player Tesla named for its recorded placer UUID (parsed fake readout == saved placer string) as its in-box cow died for exactly 40 FE a hit with the placer kept at 20.0, and the quantum behaviours: the suitless fall dropped parsed health (20.0 -> below 19) while the full quantum set cancelled the same fall at parsed 20.0, the charged nano saber left the 100 hp golem at exactly 85.0, and the quantum saber one-shot it by melee hit and by sweep, each read back parsed, and the travelling saber sweep hit a golem 10 blocks downrange for exactly 15 parsed (100.0 -> 85.0) where the instant 4.5-block form misses with the off-axis control untouched, a stone wall between discarded it with no hit past (fired for its 81920 FE, target kept 100.0, and the same shot landed 100.0 -> 85.0 once the wall was removed), the quantum travelling sweep one-shot its 10-block golem, and the nano travelling shot spent exactly 81920 FE (8192 EU) with the 20-tick cooldown refusing the immediate second use, and the nano suite wheel toggle: the scroll-at probe stayed inert parsed while the wheel-path speedstep command stepped the speed 5 to 4 to 5 clamped at 10 beside the inert toolset control"
