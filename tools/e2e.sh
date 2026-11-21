#!/usr/bin/env bash
# In-game check for Extended Industrialization slice 1: the electric canning machine.
#
# 0.1.0 is one flat SDK package (mod API 0.2), built by the launcher, so the game carries the package
# itself; there is no `--dev-mod` folder any more.
#
# The arena is built in the Overworld at y=100 (a stone floor, clear air), so every block read is in
# the player's own dimension.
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
#
# SELFTEST=1 flips the "the filling recipe gave one water bottle" assertion (it must FAIL), proving
# the scenario can fail.
#
#   GAME=<launcher-built horizon-client> [CTL=<horizon-ctl>] [CONTROL_GAME=<unmodded game>] \
#       [SELFTEST=1] tools/e2e.sh
set -euo pipefail
export LC_ALL=C

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/extended_industrialization
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/extended_industrialization-e2e.sock}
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

SCRATCH=$(mktemp -d /tmp/opencode/extended_industrialization-home.XXXXXX)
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
fail() { echo "FAIL: $*" >&2; ctl logs --lines 80 >&2 || true; exit 1; }

# info X Y Z: the machine's line, after a fresh reply arrives. The reply goes to chat.
info() { # info X Y Z
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "electric_canning_machine at $1,$2,$3:" | head -1)
    say "extended_industrialization info $1 $2 $3"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "electric_canning_machine at $1,$2,$3:|No block entity there|not an electric canning machine" | head -1)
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
        line=$(jq -r '.chat[]' <<<"$out" | grep -F "$1" | tail -1)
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
# progress_of LINE: the number before "/1000".
progress_of() { sed -nE 's/.*progress ([0-9]+)\/1000.*/\1/p' <<<"$1"; }
# in_mb LINE: the millibuckets in tank 0, 0 when it is empty.
in_mb() { sed -nE 's/.*in: ([0-9]+) mB of minecraft:water.*/\1/p' <<<"$1"; }
# out_mb LINE: the millibuckets in tank 1, 0 when it is empty.
out_mb() { sed -nE 's/.*out: ([0-9]+) mB of minecraft:water.*/\1/p' <<<"$1"; }
# slot_of LINE INDEX: the text of slot INDEX, e.g. "minecraft:glass_bottle x1" or "empty".
slot_of() { sed -nE "s/.*slots \[.*$2=([^],]+).*/\1/p" <<<"$1"; }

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
    ctl command "kill @e[type=!player]" >/dev/null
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
    local reply
    reply=$(ctl command "setblock 0 100 0 $MACHINE" 2>&1 || true)
    echo "  setblock without the package: $reply"
    case "$reply" in
        *"Unknown block"*) ;;
        *) fail "an unmodded game placed $MACHINE ($reply)" ;;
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
say "extended_industrialization fluid 1000 $X $Y $Z"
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
if [ "$SELFTEST" = 1 ]; then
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

echo "== the block drops itself: the carried loot table is 26.3-shaped =="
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
ctl command "gamemode creative" >/dev/null
ctl wait 4
ctl quit >/dev/null 2>&1 || true
sleep 2

control

echo "PASS: the canning machine's two water recipes ran with their ingredients consumed, a non-water potion started no run, and the buffer, both tanks and the slots survived a relaunch"
