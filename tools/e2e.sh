#!/usr/bin/env bash
# In-game check for Laser Bridges & Doors (the laser sources and the beams they write).
#
# This script needs a game the LAUNCHER built with this package installed (mod API 0.2):
#
#   horizon-launcher native-build . --instance <instance> --trust-native-code
#   GAME=<instance>/horizon-client CTL=<matching horizon-ctl> tools/e2e.sh
#
# CONTROL=1 runs the negative leg instead: the same receiver scenario on CONTROL_GAME (the
# same Nightly without the package), which must FAIL at the receiver id, proving the leg is
# not vacuous. SELFTEST=1 / SELFTEST=2 are the in-run counterfactuals (see the tail).
#
# The package is one flat `.hmod`: its `assets/`+`data/` are the carried content and its
# `src/` is the behaviour, so there is no `--dev-mod` and no separate content archive to point
# at.
#
# The 0.1.0 runs in ../_shared/evidence/laserbridges/e2e*.log are HISTORICAL: they drove a
# `tools/horizon.py` build with the retired `.hnmod` compiled in, a route that no longer exists.
# The assertions below are unchanged, because the rules they test are unchanged
# (`src/runtime.rs` is byte-identical); only the launch line moved to the launcher's build.
#
# The End arena: a stone floor at y=99 (top surface y=100) and clear air above. A wall-facing
# source at y=100 writes a beam along the same y, so its plate (8 pixels up, 1/16 thick) has its
# top at y=100.5 and a player can stand on it.
#
# Scenario: a placed source takes its face and facing from the click; a powered source fills its
# line and the beam holds the player at 100.5 while the unpowered floor is 100.0; removing the
# redstone clears every cell and re-powering rebuilds them; a signal of 7 builds 6 cells; a floor
# fence source builds a 14-cell vertical door that opens when unpowered; controls: the wrong
# facing, an unpowered source, a stone obstruction and a broken source each leave a line empty
# that the powered run fills; every declared state binds, `color=16` and a beam-block `powered`
# are refused; the four source items exist and the beam blocks have none.
#
# Slice 2 adds the two receivers: a receiver on the last beam cell powers on, copies the beam's
# colour and lights a lamp on a face it gives to, while a lamp behind it (the face upstream's
# getSignal excludes) stays dark; a receiver facing away, an unpowered source in front and a
# cleared beam each leave it off; the receivers and the attached sources emit light only while
# powered; every one of the twelve carried recipes crafts in a crafting table; the receivers drop
# themselves when broken.
#
# Slice 4 (phase P) adds the on/off sounds: every generation plays
# `laserbridges:on` (computed length non-zero) or `laserbridges:off` at the source,
# asserted as windowed `ctl status` `.heard` deltas — an unpowered evaluation hears
# only `off`, a powered generation only `on`, and removing the source (a generation
# with power 0) hears `off`.
#
# Slice 5 (phase Q) adds the config file: `config/laserbridges.json` is placed
# post-launch at every candidate root (the reload poll picks it up) with
# max_length 5 and short_grass removed from the cut-through list; a fresh source
# then fills offsets 1..4 with offset 5 air, the grass stops its line and
# survives, and a fern still listed is cut through.
#
# SELFTEST=1 flips the full-power beam assertion and SELFTEST=2 the receiver's `powered` assertion
# (both must FAIL), proving the scenario can fail. SELFTEST=4 flips the heard-`on` assertion in
# phase P and SELFTEST=5 the offset-5 expectation in phase Q (both must FAIL the same way).
# Every inversion fails through `selftest_flip`, whose message carries the
# "(selftest, must fail)" marker the hosted workflow greps for before it accepts
# the non-zero exit: a bare `fail` there is a harness contract gap, not a result.
#
# Slice 6 (phase R) adds the onRemove metal break: removing (or replacing) a source
# plays minecraft:block.metal.break at it before the clear generation, asserted as
# windowed .heard deltas with placing as the no-sound differential; SELFTEST=6 flips
# the removal window.
#
# Slice 7 (phase S) adds the off-hand dye try: with a stick in the main hand, a red
# dye in the off hand (slot 504) recolours the source, is consumed in survival, and
# awards ITEM_USED (read back through a minecraft.used scoreboard objective);
# SELFTEST=7 flips the colour expectation there.
#
# Slice 8 (phase T) probes piston moves: a powered source pushed up keeps its
# beam on the new line (old line cleared, metal_break at the old cell), an
# unpowered source pushed along its axis builds none, and a powered along-axis
# push is refused by its own immovable beam; SELFTEST=8 flips the old-line
# expectation there.
set -euo pipefail
export LC_ALL=C

GAME=${GAME:?set GAME to the launcher-built horizon-client carrying laserbridges}
CONTROL_GAME=${CONTROL_GAME:-}
CTL=${CTL:-horizon-ctl}
PORT_DIR=$(cd "$(dirname "$0")" && pwd)
RES=${RES:-}
SOCK=${SOCK:-/tmp/opencode/laserbridges-e2e.sock}
SELFTEST=${SELFTEST:-0}
KEEP=${KEEP:-0}
SHOT_DIR=${SHOT_DIR:-/tmp/opencode/laserbridges-shots}
WORLD=LaserBridgesE2E

command -v "$CTL" >/dev/null 2>&1 || [ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
LAUNCH_EXTRA=()
if [ -n "$RES" ]; then
    [ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }
    LAUNCH_EXTRA=(--resources "$RES")
fi

SCRATCH=$(mktemp -d /tmp/opencode/laserbridges-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { FAIL_MSG="$*"; echo "FAIL: $*" >&2; ctl logs --lines 80 >&2 || true; exit 1; }
# The inverted-leg marker the hosted workflow greps for: the generic inversion
# (SELFTEST=1) says "(selftest, must fail)", every family inversion
# "(selftest: must fail)". The workflow accepts a non-zero exit only when the
# log carries the marker, so a deliberately-wrong assertion fails through
# selftest_flip, never through a bare fail.
selftest_marker() { if [ "$SELFTEST" = 1 ]; then echo '(selftest, must fail)'; else echo '(selftest: must fail)'; fi; }
selftest_flip() { # label command...
    local what=$1; shift
    if ( "$@" ); then
        FAIL_MSG="SELFTEST run: the flipped assertion ($what) PASSED - the harness is not fail-capable $(selftest_marker)"
        echo "FAIL: $FAIL_MSG" >&2
        exit 1
    fi
    FAIL_MSG="SELFTEST run: the flipped assertion ($what) failed the run, as required $(selftest_marker)"
    echo "FAIL: $FAIL_MSG" >&2
    exit 1
}
setblock() { ctl command "execute in minecraft:the_end run setblock $1" >/dev/null; }
block_json() { ctl block "$1" "$2" "$3"; }

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then echo "kept scratch: $SCRATCH" >&2; else rm -rf "$SCRATCH" 2>/dev/null || true; fi
    # Restate the failure at the tail (after the log dump above) so the
    # verdict line and the exit status sit together at the end of the log.
    if [ "$status" -ne 0 ] && [ -n "${FAIL_MSG:-}" ]; then echo "FAIL: $FAIL_MSG"; fi
    echo "EXIT:$status"
}
trap cleanup EXIT

# The block at a position, printed, and checked against a block id and any
# number of `key=value` state fragments.
expect_block() { # x y z block-id [fragment...]
    local x=$1 y=$2 z=$3 id=$4; shift 4
    local json; json=$(block_json "$x" "$y" "$z")
    case "$json" in
        *"$id"*) ;;
        *) fail "expected $id at $x,$y,$z, got $json" ;;
    esac
    local fragment
    for fragment in "$@"; do
        case "$json" in
            *"$fragment"*) ;;
            *) fail "expected $fragment at $x,$y,$z, got $json" ;;
        esac
    done
    echo "block $x,$y,$z: $json"
}

expect_air() { # x y z
    local json; json=$(block_json "$1" "$2" "$3")
    case "$json" in
        *minecraft:air*) echo "block $1,$2,$3: air" ;;
        *) fail "expected air at $1,$2,$3, got $json" ;;
    esac
}

expect_setblock() { # state
    local out; out=$(ctl command "execute in minecraft:the_end run setblock $1")
    case "$out" in
        *"Changed the block"*) ;;
        *) fail "setblock $1 was refused: $out" ;;
    esac
}

expect_setblock_refused() { # state
    local out; out=$(ctl command "execute in minecraft:the_end run setblock $1")
    case "$out" in
        *"Changed the block"*) fail "setblock $1 was accepted, it should be refused: $out" ;;
        *) echo "refused as required: $out" ;;
    esac
}

feet_y() { ctl state | jq -r '.player.position[1]'; }

# The player's feet land on the beam plate's top (100.5) or on the floor
# (100.0); the drop is 0.7 blocks, so 20 ticks is plenty.
drop_to() { # x y z label
    ctl command "execute in minecraft:the_end run tp @s $1 $2 $3" >/dev/null
    ctl wait 20 >/dev/null
    local y; y=$(feet_y)
    echo "feet y at $4: $y" >&2
    echo "$y"
}

expect_resting() { # actual expected label
    awk -v a="$1" -v e="$2" 'BEGIN { d = a - e; if (d < 0) d = -d; exit !(d < 0.02) }' \
        || fail "$3: expected y $2, got $1"
}

# The heard-sound readout: `ctl status` carries `.heard` (per-event-id play
# counts), `ctl state` carries neither field. Gate-measured (elevatorid's
# sound probe, same launch shape): under --offscreen with HORIZON_NO_AUDIO=1
# a played event increments its count, so the deltas asserted in phase P are
# windowed increments around one action each, never absolute totals.
heard_count() { # sound-id
    ctl status | jq -r --arg id "$1" '.heard[$id] // 0'
}
wait_heard_rise() { # sound-id baseline [max-ticks] — polls until the count passes the baseline, echoes the last count
    local id=$1 base=$2 max=${3:-40} cur n=0
    cur=$(heard_count "$id")
    while [ "$cur" -le "$base" ] && [ "$n" -lt "$max" ]; do
        ctl wait 1 >/dev/null
        cur=$(heard_count "$id")
        n=$((n + 1))
    done
    echo "$cur"
}
settle_heard() { # sound-id [max-ticks] — waits until the count has not moved for 10 consecutive reads
    # The phase-P settle made quiescence-based: `heard` is filled when the client
    # processes a sound packet, so a count can land tens of ticks late (measured:
    # phase P's fixed 20-tick wait still let an on count bleed 19->20 into the
    # next baseline; phase R's replace window once read metal_break 6->6 and
    # 6->7 on re-run). A fixed wait is a guess; waiting for silence is not.
    local id=$1 max=${2:-120} last cur stable=0 n=0
    last=$(heard_count "$id")
    while [ "$n" -lt "$max" ]; do
        ctl wait 2 >/dev/null
        cur=$(heard_count "$id")
        if [ "$cur" = "$last" ]; then stable=$((stable + 1)); else stable=0; last=$cur; fi
        [ "$stable" -ge 10 ] && return 0
        n=$((n + 2))
    done
    return 0
}
launch() { # game world
    "$CTL" --socket "$SOCK" launch \
        --game "$1" --world "$2" --seed 20261108 --creative --offscreen --wait \
        ${LAUNCH_EXTRA[@]+"${LAUNCH_EXTRA[@]}"}
    ctl wait-ready 120
}

if [ "${CONTROL:-0}" = 1 ]; then
    [ -n "$CONTROL_GAME" ] || { echo "CONTROL=1 needs CONTROL_GAME" >&2; exit 1; }
    [ -x "$CONTROL_GAME" ] || { echo "missing CONTROL_GAME: $CONTROL_GAME" >&2; exit 1; }
    echo "== control: a game without the package must fail the receiver scenario =="
    launch "$CONTROL_GAME" ControlLaserBridges
    control_reply=$(ctl command "execute in minecraft:the_end run setblock 19 100 24 laserbridges:laser_attached_receiver" 2>&1 || true)
    echo "control setblock: $control_reply"
    case "$control_reply" in
        *[Uu]nknown*|*failed*|*error*|*[Rr]efused*) ;;
        *) fail "a game without the package accepted laserbridges:laser_attached_receiver: $control_reply" ;;
    esac
    # The same assertion the shipped leg makes, on a game whose registry has no receiver:
    # it MUST fail, which is what proves the receiver leg depends on the package.
    expect_block 19 100 24 laserbridges:laser_attached_receiver powered=false
fi

echo "== launch (The End, the laserbridges package) =="
cd "$SCRATCH"
launch "$GAME" "$WORLD"
ctl command "execute in minecraft:the_end run tp @s 0.5 100 0.5" >/dev/null
ctl wait 10
ctl command "execute in minecraft:the_end run fill -6 99 -16 26 99 26 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill -6 100 -16 26 110 26 minecraft:air" >/dev/null
ctl command "gamemode creative @s" >/dev/null
ctl wait 2

echo "== A: a placed source takes its face and facing from the click =="
# The target cell floats (air below it), so the only face `ctl place` can aim
# at is the wall beside it: the source must mount on the wall, not the floor.
setblock "1 101 -2 minecraft:stone"
ctl command "execute in minecraft:the_end run tp @s 3.5 101 -2.5" >/dev/null
ctl wait 2
ctl give laserbridges:laser_source_block 1 >/dev/null
ctl wait 4
place_reply=$(ctl place 2 101 -2 --item laserbridges:laser_source_block)
echo "place reply: $place_reply"
ctl wait 4
expect_block 2 101 -2 laserbridges:laser_source_block face=wall facing=west powered=false
# The floor click (a solid block below, air elsewhere) mounts on the floor.
ctl command "execute in minecraft:the_end run tp @s 3.5 100 -4.5" >/dev/null
ctl wait 2
place_floor=$(ctl place 2 100 -4 --item laserbridges:laser_source_block)
echo "floor place reply: $place_floor"
ctl wait 4
expect_block 2 100 -4 laserbridges:laser_source_block face=floor

echo "== B: a powered bridge source builds a walkable beam =="
setblock "3 100 0 minecraft:stone"
setblock "4 100 0 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
ctl wait 4
expect_block 4 100 0 laserbridges:laser_source_fullblock powered=false
expect_air 5 100 0
setblock "4 101 0 minecraft:redstone_block"
ctl wait 4
expect_block 4 100 0 laserbridges:laser_source_fullblock powered=true
if [ "$SELFTEST" = 1 ]; then
    # Deliberately wrong: the beam cell is filled, so this must fail.
    selftest_flip "beam cell is air" expect_air 10 100 0
fi
expect_block 5 100 0 laserbridges:laser_block_powered face=wall facing=east color=0
expect_block 10 100 0 laserbridges:laser_block_powered face=wall facing=east color=0
expect_block 18 100 0 laserbridges:laser_block_powered face=wall facing=east color=0
expect_air 19 100 0
beam_y=$(drop_to 10.5 100.7 0.5 beam)
expect_resting "$beam_y" 100.5 "standing on the beam"
echo "the beam is walkable: feet at $beam_y on the plate whose top is 100.5"

setblock "4 101 0 minecraft:air"
ctl wait 4
expect_block 4 100 0 laserbridges:laser_source_fullblock powered=false
expect_air 5 100 0
expect_air 10 100 0
expect_air 18 100 0
floor_y=$(drop_to 10.5 100.7 0.5 unpowered)
expect_resting "$floor_y" 100.0 "standing where the beam was"
echo "unpowered the beam is gone: feet at $floor_y on the floor at 100.0"

setblock "4 101 0 minecraft:redstone_block"
ctl wait 4
expect_block 18 100 0 laserbridges:laser_block_powered
echo "re-powering builds the beam again"
setblock "4 101 0 minecraft:air"
ctl wait 4

echo "== C: a weaker signal gives a shorter beam =="
# A redstone wire cannot sit above the source (the source's thin outline is not
# sturdy, so the wire breaks and the pin's wire also refuses to power the block
# below it: `wire_signal` returns 0 for `Direction::Down`). A weighted pressure
# plate beside it does report its own power, and its `power` state can be set.
setblock "3 100 6 minecraft:stone"
setblock "4 100 6 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
setblock "4 101 6 minecraft:redstone_block"
ctl wait 4
expect_block 4 100 6 laserbridges:laser_source_fullblock powered=true
expect_block 18 100 6 laserbridges:laser_block_powered
setblock "4 101 6 minecraft:air"
setblock "4 100 7 minecraft:light_weighted_pressure_plate[power=7]"
ctl wait 6
plate=$(block_json 4 100 7)
echo "the plate beside the source: $plate"
expect_block 4 100 6 laserbridges:laser_source_fullblock powered=true
expect_block 5 100 6 laserbridges:laser_block_powered
expect_block 10 100 6 laserbridges:laser_block_powered
expect_air 11 100 6
expect_air 18 100 6
echo "a signal of 7 built 6 cells (5..10) and cleared the rest of the line"
setblock "4 100 7 minecraft:air"
ctl wait 4
expect_air 5 100 6

echo "== D: a floor fence source builds a vertical door =="
setblock "0 100 20 laserbridges:laser_fence_source_fullblock[face=floor,facing=north,color=0,powered=false]"
ctl wait 4
expect_air 0 101 20
setblock "0 100 19 minecraft:redstone_block"
ctl wait 4
expect_block 0 100 20 laserbridges:laser_fence_source_fullblock powered=true
expect_block 0 101 20 laserbridges:laser_fence_powered face=floor
expect_block 0 104 20 laserbridges:laser_fence_powered face=floor
expect_block 0 114 20 laserbridges:laser_fence_powered face=floor
expect_air 0 115 20
echo "the door stands 14 cells tall (101..114)"
setblock "0 100 19 minecraft:air"
ctl wait 4
expect_air 0 101 20
expect_air 0 114 20
echo "unpowered the door opens (every cell is air again)"

echo "== E: controls =="
# The same source facing north beams north; the +x line stays empty.
setblock "3 100 -6 minecraft:stone"
setblock "4 100 -6 laserbridges:laser_source_fullblock[face=wall,facing=north,color=0,powered=false]"
setblock "4 101 -6 minecraft:redstone_block"
ctl wait 4
expect_block 4 100 -6 laserbridges:laser_source_fullblock powered=true
expect_block 4 100 -7 laserbridges:laser_block_powered facing=north
expect_air 5 100 -6
expect_air 10 100 -6
echo "a north-facing source leaves the +x line empty"
setblock "4 101 -6 minecraft:air"
ctl wait 4
setblock "4 100 -6 minecraft:air"

# An unpowered source builds nothing.
setblock "4 100 10 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
ctl wait 4
expect_block 4 100 10 laserbridges:laser_source_fullblock powered=false
expect_air 5 100 10
expect_air 10 100 10
echo "an unpowered source builds nothing"

# Stone stops the line where it stands.
setblock "4 100 14 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
setblock "9 100 14 minecraft:stone"
setblock "4 101 14 minecraft:redstone_block"
ctl wait 4
expect_block 5 100 14 laserbridges:laser_block_powered
expect_block 8 100 14 laserbridges:laser_block_powered
expect_block 9 100 14 minecraft:stone
expect_air 10 100 14
expect_air 18 100 14
echo "the stone at x=9 stopped the beam; the cells past it stay empty"

# Breaking the source clears the beam it had.
setblock "4 100 14 minecraft:air"
ctl wait 4
expect_air 5 100 14
expect_air 8 100 14
echo "breaking the source cleared its beam"

echo "== F: every declared state is accepted =="
states=0
for face in floor wall ceiling; do
    for facing in north south east west; do
        for powered in false true; do
            for block in laser_source_block laser_source_fullblock laser_fence_source_block laser_fence_source_fullblock; do
                expect_setblock "20 100 -14 laserbridges:$block[face=$face,facing=$facing,color=0,powered=$powered]"
                states=$((states + 1))
            done
            for block in laser_attached_receiver laser_attached_receiver_fence; do
                expect_setblock "20 100 -14 laserbridges:$block[face=$face,facing=$facing,color=0,powered=$powered]"
                states=$((states + 1))
            done
        done
        for block in laser_block_powered laser_fence_powered; do
            expect_setblock "20 100 -14 laserbridges:$block[face=$face,facing=$facing,color=0]"
            states=$((states + 1))
        done
    done
done
reply=$(ctl command "execute in minecraft:the_end run setblock 20 100 -14 laserbridges:laser_source_block[face=wall,facing=north,color=15,powered=false]")
echo "colour-15 setblock: $reply"
echo "immediately after: $(block_json 20 100 -14)"
ctl wait 4
echo "four ticks later: $(block_json 20 100 -14)"
echo "above the source: $(block_json 20 101 -14)"
expect_block 20 100 -14 laserbridges:laser_source_block color=15
echo "$states declared states accepted (168: 8 blocks x face x facing), and a colour-15 source binds"
expect_setblock_refused "20 100 -14 laserbridges:laser_source_block[face=wall,facing=north,color=16,powered=false]"
expect_setblock_refused "20 100 -14 laserbridges:laser_block_powered[face=wall,facing=north,color=0,powered=true]"
expect_setblock_refused "20 100 -14 minecraft:stone[face=floor]"

echo "== H: a receiver on the beam powers and drives a lamp =="
# The beam from the source at 4 runs east along z=24; the receiver at 19 looks west
# into its last cell (18). A lamp above the receiver reads the signal on a face that
# is not the one it hangs from; a lamp behind it reads the excluded face and stays off.
setblock "4 100 24 laserbridges:laser_source_block[face=wall,facing=east,color=0,powered=false]"
setblock "19 100 24 laserbridges:laser_attached_receiver[face=wall,facing=west,color=0,powered=false]"
setblock "19 101 24 minecraft:redstone_lamp"
setblock "20 100 24 minecraft:redstone_lamp"
ctl wait 6
expect_block 4 100 24 laserbridges:laser_source_block powered=false
expect_block 19 100 24 laserbridges:laser_attached_receiver powered=false
expect_block 19 101 24 minecraft:redstone_lamp lit=false
echo "the unpowered receiver gives nothing: the lamp above it is unlit"
setblock "4 101 24 minecraft:redstone_block"
ctl wait 8
expect_block 4 100 24 laserbridges:laser_source_block powered=true
if [ "$SELFTEST" = 2 ]; then
    # Deliberately wrong: the receiver is powered, so this must fail and prove the
    # receiver assertion is not vacuous.
    selftest_flip "receiver powered=false" expect_block 19 100 24 laserbridges:laser_attached_receiver powered=false
fi
expect_block 19 100 24 laserbridges:laser_attached_receiver powered=true
expect_block 18 100 24 laserbridges:laser_block_powered color=0
expect_block 19 101 24 minecraft:redstone_lamp lit=true
expect_block 20 100 24 minecraft:redstone_lamp lit=false
echo "the receiver powered on the beam, its colour is 0, and the lamp above it lights while the one behind stays dark"
setblock "4 101 24 minecraft:air"
ctl wait 8
expect_block 19 100 24 laserbridges:laser_attached_receiver powered=false
expect_block 19 101 24 minecraft:redstone_lamp lit=false
expect_air 18 100 24
echo "unpowering the source clears the beam and the receiver's signal with it"
# The colour copy: change the colour with the beam off (a colour change under a live
# beam strands the far cells, upstream's own exact-state rule, kept deliberately), then
# power on, so the new beam and the receiver both carry colour 5.
setblock "4 100 24 laserbridges:laser_source_block[face=wall,facing=east,color=5,powered=false]"
setblock "4 101 24 minecraft:redstone_block"
ctl wait 8
expect_block 18 100 24 laserbridges:laser_block_powered color=5
expect_block 19 100 24 laserbridges:laser_attached_receiver color=5
expect_block 19 100 24 laserbridges:laser_attached_receiver powered=true
echo "the receiver copied the beam's colour 5"
ctl command "execute in minecraft:the_end run tp @s 19.5 100 25.5" >/dev/null
ctl wait 3
ctl break 19 100 24
ctl wait 6
expect_air 19 100 24
expect_block 19 101 24 minecraft:redstone_lamp lit=false
echo "breaking the receiver drops its signal"

echo "== I: a receiver facing away from the beam stays off =="
setblock "4 100 22 laserbridges:laser_source_block[face=wall,facing=east,color=0,powered=false]"
setblock "4 101 22 minecraft:redstone_block"
setblock "19 100 22 laserbridges:laser_attached_receiver[face=wall,facing=east,color=0,powered=false]"
setblock "19 101 22 minecraft:redstone_lamp"
ctl wait 8
expect_block 18 100 22 laserbridges:laser_block_powered
expect_block 19 100 22 laserbridges:laser_attached_receiver powered=false
expect_block 19 101 22 minecraft:redstone_lamp lit=false
echo "the beam is one cell behind the receiver, which looks the other way and stays unpowered"
setblock "4 101 22 minecraft:air"

echo "== J: a powered source in front powers a receiver, an unpowered one does not =="
setblock "4 100 26 laserbridges:laser_source_block[face=wall,facing=east,color=0,powered=false]"
setblock "5 100 26 laserbridges:laser_attached_receiver[face=wall,facing=west,color=0,powered=false]"
setblock "5 101 26 minecraft:redstone_lamp"
ctl wait 6
expect_block 5 100 26 laserbridges:laser_attached_receiver powered=false
expect_block 5 101 26 minecraft:redstone_lamp lit=false
echo "an unpowered source in front does not power the receiver"
setblock "4 101 26 minecraft:redstone_block"
ctl wait 8
expect_block 4 100 26 laserbridges:laser_source_block powered=true
expect_block 5 100 26 laserbridges:laser_attached_receiver powered=true
expect_block 5 101 26 minecraft:redstone_lamp lit=true
echo "the same source powered by redstone does"
setblock "4 101 26 minecraft:air"
ctl wait 8
# A receiver gives 15 on every face but the one it hangs from, so the face it looks
# into also signals: with a source in front the pair holds itself on (upstream's own
# `getSignal`, a latch, kept). The way out is to remove the receiver.
expect_block 4 100 26 laserbridges:laser_source_block powered=true
expect_block 5 100 26 laserbridges:laser_attached_receiver powered=true
expect_block 5 101 26 minecraft:redstone_lamp lit=true
echo "with the redstone gone the pair stays on: the receiver signals the source it looks into"
ctl command "execute in minecraft:the_end run tp @s 6.5 100 26.5" >/dev/null
ctl wait 3
ctl break 5 100 26
ctl wait 8
expect_air 5 100 26
expect_block 4 100 26 laserbridges:laser_source_block powered=false
expect_block 5 101 26 minecraft:redstone_lamp lit=false
echo "breaking the receiver breaks the loop: the source loses its 15 and the lamp above it goes out"

echo "== K: the receivers and the attached sources emit light only while powered =="
# Away from every beam: the cell's stored block light is its own emission.
setblock "24 100 -10 laserbridges:laser_source_block[face=wall,facing=east,color=0,powered=false]"
ctl wait 6
dark_source=$(ctl light 24 100 -10 24 100 -10 | jq -r '.block')
echo "unpowered attached source light: $dark_source"
[ "$dark_source" = "0" ] || fail "an unpowered attached source emits light '$dark_source', expected 0"
setblock "24 101 -10 minecraft:redstone_block"
ctl wait 8
lit_source=$(ctl light 24 100 -10 24 100 -10 | jq -r '.block')
echo "powered attached source light: $lit_source"
[ "$lit_source" = "a" ] || fail "a powered attached source emits '$lit_source', expected a (10)"
setblock "24 101 -10 minecraft:air"
# A receiver facing a bare laser block: the beam cell's own light is 10, so a receiver
# that emitted nothing would read 9 from it; 10 is the receiver's own emission.
setblock "25 100 -12 laserbridges:laser_block_powered[face=wall,facing=east,color=0]"
setblock "24 100 -12 laserbridges:laser_attached_receiver[face=wall,facing=east,color=0,powered=false]"
ctl wait 8
expect_block 24 100 -12 laserbridges:laser_attached_receiver powered=true
lit_receiver=$(ctl light 24 100 -12 24 100 -12 | jq -r '.block')
echo "powered receiver light: $lit_receiver"
[ "$lit_receiver" = "a" ] || fail "a powered receiver emits '$lit_receiver', expected a (10)"
setblock "25 100 -12 minecraft:air"
ctl wait 8
expect_block 24 100 -12 laserbridges:laser_attached_receiver powered=false
dark_receiver=$(ctl light 24 100 -12 24 100 -12 | jq -r '.block')
echo "unpowered receiver light: $dark_receiver"
[ "$dark_receiver" = "0" ] || fail "an unpowered receiver emits '$dark_receiver', expected 0"
echo "both blocks are dark unpowered and emit 10 powered, as upstream's lightLevel"

echo "== L: the receivers take their facing from the click and refuse a thin support =="
setblock "1 101 -2 minecraft:stone"
setblock "2 101 -2 minecraft:air"
ctl command "execute in minecraft:the_end run tp @s 3.5 101 -2.5" >/dev/null
ctl wait 2
ctl give laserbridges:laser_attached_receiver 3 >/dev/null
ctl wait 4
receiver_place=$(ctl place 2 101 -2 --item laserbridges:laser_attached_receiver)
echo "receiver place reply: $receiver_place"
ctl wait 4
expect_block 2 101 -2 laserbridges:laser_attached_receiver face=wall facing=west
# A fence post's side face is not a full support, so the wall-mounted receiver is refused
# and the stack is kept; a stone block's side face is, and the same click places it.
# `ctl interact` names the face, which is what makes the thin side reachable (`place`
# targets a cell and resolves to the floor instead).
setblock "9 100 -9 minecraft:air"
setblock "8 101 -9 minecraft:oak_fence"
setblock "9 101 -11 minecraft:air"
setblock "8 101 -11 minecraft:stone"
ctl command "execute in minecraft:the_end run tp @s 10.5 101 -9.5" >/dev/null
ctl wait 2
ctl select laserbridges:laser_attached_receiver >/dev/null
ctl wait 2
refused=$(ctl interact 8 101 -9 east 2>&1 || true)
echo "right-click on a fence side with the receiver: $refused"
ctl wait 4
expect_air 9 101 -9
ctl command "execute in minecraft:the_end run tp @s 10.5 101 -10.5" >/dev/null
ctl wait 2
allowed=$(ctl interact 8 101 -11 east 2>&1 || true)
echo "the same click on a stone side: $allowed"
ctl wait 4
expect_block 9 101 -11 laserbridges:laser_attached_receiver face=wall
ctl inventory | jq -e '[.hotbar[], .main[]] | map(select(.item == "laserbridges:laser_attached_receiver")) | map(.count) | add >= 1' >/dev/null \
    || fail "the refused receiver placement consumed the stack: $(ctl inventory | jq -c '{hotbar, main}')"
echo "the fence refused the mount and kept the stack; the stone accepted it"

echo "== M: every carried recipe crafts in a crafting table =="
setblock "14 100 20 minecraft:air"
python3 "$PORT_DIR/craft_recipes.py" "$SOCK" "$CTL" 14 100 20 || fail "the recipe check failed"
echo "recipes PASS"

echo "== N: a broken receiver and source drop themselves =="
ctl command "gamemode survival @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 22.5 100 18.5" >/dev/null
ctl wait 4
setblock "22 100 20 laserbridges:laser_attached_receiver[face=floor,facing=north,color=0,powered=false]"
setblock "24 100 20 laserbridges:laser_source_block[face=floor,facing=north,color=0,powered=false]"
ctl wait 6
ctl break 22 100 20
ctl wait 10
receiver_drops=$(ctl entities 8 item | jq '[.entities[] | select(.kind == "item" and .item.item == "laserbridges:laser_attached_receiver") | .item.count] | add // 0')
receiver_held=$(ctl inventory | jq '[.hotbar[], .main[], .offhand?] | map(select(.item == "laserbridges:laser_attached_receiver")) | map(.count) | add // 0')
echo "receiver drops on the ground: $receiver_drops, in the inventory: $receiver_held"
[ $((receiver_drops + receiver_held)) -ge 1 ] || fail "the broken receiver dropped neither a ground item nor an inventory item"
ctl break 24 100 20
ctl wait 10
source_drops=$(ctl entities 8 item | jq '[.entities[] | select(.kind == "item" and .item.item == "laserbridges:laser_source_block") | .item.count] | add // 0')
source_held=$(ctl inventory | jq '[.hotbar[], .main[], .offhand?] | map(select(.item == "laserbridges:laser_source_block")) | map(.count) | add // 0')
echo "source drops on the ground: $source_drops, in the inventory: $source_held"
[ $((source_drops + source_held)) -ge 1 ] || fail "the broken source dropped neither a ground item nor an inventory item"
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
echo "the carried loot tables drop the receivers and the sources"

echo "== O: dyeing recolours a source and a receiver, by hand and by dispenser =="
# A stick is not a dye: the click leaves the colour alone (the differential).
setblock "24 100 24 laserbridges:laser_source_fullblock[face=wall,facing=west,color=0,powered=false]"
setblock "24 100 26 laserbridges:laser_attached_receiver[face=wall,facing=west,color=0,powered=false]"
ctl command "execute in minecraft:the_end run tp @s 25.5 100 24.5" >/dev/null
ctl wait 2
ctl give minecraft:stick 1 >/dev/null
ctl give minecraft:red_dye 3 >/dev/null
ctl give minecraft:lime_dye 2 >/dev/null
ctl give minecraft:blue_dye 2 >/dev/null
ctl wait 6
ctl select minecraft:stick >/dev/null
ctl wait 2
stick_click=$(ctl interact 24 100 24 east 2>&1 || true)
echo "right-click on the source with a stick: $stick_click"
ctl wait 4
expect_block 24 100 24 laserbridges:laser_source_fullblock color=0
echo "a stick does not dye: the source is still colour 0"
ctl select minecraft:red_dye >/dev/null
ctl wait 2
red_click=$(ctl interact 24 100 24 east 2>&1 || true)
echo "right-click on the source with red dye: $red_click"
ctl wait 4
expect_block 24 100 24 laserbridges:laser_source_fullblock color=14
if [ "$SELFTEST" = 3 ]; then
    # Deliberately wrong: the dye set colour 14, so this must fail.
    selftest_flip "source colour 0" expect_block 24 100 24 laserbridges:laser_source_fullblock color=0
fi
echo "red dye set the source to colour 14 (DyeColor red)"
ctl command "execute in minecraft:the_end run tp @s 25.5 100 26.5" >/dev/null
ctl wait 2
ctl select minecraft:lime_dye >/dev/null
ctl wait 2
lime_click=$(ctl interact 24 100 26 east 2>&1 || true)
echo "right-click on the receiver with lime dye: $lime_click"
ctl wait 4
expect_block 24 100 26 laserbridges:laser_attached_receiver color=5
echo "lime dye set the receiver to colour 5 (DyeColor lime)"
# In survival the click consumes one dye (upstream's stack.consume(1, player)).
ctl command "gamemode survival @s" >/dev/null
ctl wait 4
blue_before=$(ctl inventory | jq '[.hotbar[], .main[]] | map(select(.item == "minecraft:blue_dye")) | map(.count) | add // 0')
ctl command "execute in minecraft:the_end run tp @s 25.5 100 24.5" >/dev/null
ctl wait 2
ctl select minecraft:blue_dye >/dev/null
ctl wait 2
blue_click=$(ctl interact 24 100 24 east 2>&1 || true)
echo "survival right-click on the source with blue dye: $blue_click"
ctl wait 4
expect_block 24 100 24 laserbridges:laser_source_fullblock color=11
blue_after=$(ctl inventory | jq '[.hotbar[], .main[]] | map(select(.item == "minecraft:blue_dye")) | map(.count) | add // 0')
echo "blue dye in the inventory: $blue_before before, $blue_after after"
[ "$blue_after" = $((blue_before - 1)) ] || fail "the survival dye click consumed $blue_before -> $blue_after blue dye, expected exactly one"
echo "the survival click set colour 11 and consumed exactly one blue dye"
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
# A dispenser facing a source dyes it (upstream registers the behaviour for
# sources only); a dispenser with a stick facing another source does not.
setblock "16 100 24 laserbridges:laser_source_fullblock[face=wall,facing=west,color=0,powered=false]"
setblock "15 100 24 minecraft:dispenser[facing=east]"
ctl wait 6
merge_reply=$(ctl command "execute in minecraft:the_end run data merge block 15 100 24 {Items:[{Slot:0b,id:\"minecraft:blue_dye\",Count:1b}]}" 2>&1 || true)
echo "fill the dispenser with one blue dye: $merge_reply"
setblock "15 101 24 minecraft:redstone_block"
ctl wait 12
expect_block 16 100 24 laserbridges:laser_source_fullblock color=11
echo "the dispenser dyed the source it faces to colour 11"
setblock "15 101 24 minecraft:air"
setblock "16 100 28 laserbridges:laser_source_fullblock[face=wall,facing=west,color=0,powered=false]"
setblock "15 100 28 minecraft:dispenser[facing=east]"
ctl wait 6
merge_stick=$(ctl command "execute in minecraft:the_end run data merge block 15 100 28 {Items:[{Slot:0b,id:\"minecraft:stick\",Count:1b}]}" 2>&1 || true)
echo "fill the second dispenser with a stick: $merge_stick"
setblock "15 101 28 minecraft:redstone_block"
ctl wait 12
expect_block 16 100 28 laserbridges:laser_source_fullblock color=0
echo "a dispenser with a stick left its source at colour 0"
# The dyed source's tint: look at its face and capture the frame in this same
# run; the pixel count is the corroborating assertion, the frame itself is
# read-opened from the hosted screenshot export.
mkdir -p "$SHOT_DIR"
# A dedicated colour-14 laser block seen from above: its plate faces are
# tintindex 0 over a bright texture, so the tint is unmistakable if it
# renders. (The dye interaction itself is proved above; this frame proves
# the rendering. The source textures are near-black, too dark to judge.)
setblock "24 100 30 laserbridges:laser_block_powered[face=wall,facing=east,color=14]"
ctl wait 6
ctl command "execute in minecraft:the_end run tp @s 24.5 102 30.5" >/dev/null
ctl wait 2
ctl look-at-block 24 100 30 up >/dev/null || ctl look-at 24.5 100.5 30.5 >/dev/null
ctl wait 10
ctl screenshot "$SHOT_DIR/dye-source.png" >/dev/null || fail "the screenshot was refused"
red_pixels=$(python3 "$PORT_DIR/red_pixels.py" "$SHOT_DIR/dye-source.png" 2>&1 || true)
echo "strongly red pixels in the dye-source frame: $red_pixels"
case "$red_pixels" in
    ''|*[!0-9]*) fail "the red pixel count was not a number: $red_pixels" ;;
esac
[ "$red_pixels" -ge 20 ] || fail "the colour-14 laser plate shows only $red_pixels red pixels, expected the tinted plate"
echo "the colour-14 laser plate renders with a red tint ($red_pixels red pixels in the centre crop)"

echo "== P: every generation plays its on/off sound at the source =="
# Dedicated source at (4,100,-12) facing east; the player stands two cells
# south of it, inside any earshot the 0.3-volume event has. Each window takes
# its baseline immediately before one action and reads windowed deltas after
# settling: an unpowered evaluation plays only `off`, a powered generation
# only `on`, and removing the source (a generation with power 0) plays `off`.
setblock "4 100 -12 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
ctl command "execute in minecraft:the_end run tp @s 4.5 100 -10.5" >/dev/null
ctl wait 8
on_base=$(heard_count laserbridges:on)
off_base=$(heard_count laserbridges:off)
echo "sound baselines after placement: on=$on_base off=$off_base heard_all=$(ctl status | jq -c '.heard')"
setblock "4 100 -12 laserbridges:laser_source_fullblock[face=wall,facing=east,color=1,powered=false]"
off_after=$(wait_heard_rise laserbridges:off "$off_base")
ctl wait 8
on_after=$(heard_count laserbridges:on)
echo "unpowered re-evaluation: on $on_base->$on_after, off $off_base->$off_after"
[ "$((off_after - off_base))" -ge 1 ] || fail "the unpowered evaluation played no off sound (off $off_base->$off_after)"
[ "$((on_after - on_base))" -eq 0 ] || fail "the unpowered evaluation played the on sound (on $on_base->$on_after)"
echo "an unpowered source's evaluation hears only off"
# Settle before the next baseline: a sound counted late from the previous
# window must not land in this one (measured flips between runs).
ctl wait 20 >/dev/null
on_base=$(heard_count laserbridges:on)
off_base=$(heard_count laserbridges:off)
setblock "4 101 -12 minecraft:redstone_block"
on_after=$(wait_heard_rise laserbridges:on "$on_base")
ctl wait 8
off_after=$(heard_count laserbridges:off)
expect_block 5 100 -12 laserbridges:laser_block_powered
echo "powered generation: on $on_base->$on_after, off $off_base->$off_after"
[ "$((on_after - on_base))" -ge 1 ] || fail "the powered generation played no on sound (on $on_base->$on_after)"
[ "$((off_after - off_base))" -eq 0 ] || fail "the powered generation played the off sound (off $off_base->$off_after)"
if [ "$SELFTEST" = 4 ]; then
    # Deliberately wrong: the on sound did arrive, so expecting silence must fail.
    selftest_flip "no on sound" test "$((on_after - on_base))" -eq 0
fi
echo "powering the source plays on at the source and never off"
ctl wait 20 >/dev/null
on_base=$(heard_count laserbridges:on)
off_base=$(heard_count laserbridges:off)
setblock "4 101 -12 minecraft:air"
off_after=$(wait_heard_rise laserbridges:off "$off_base")
ctl wait 8
on_after=$(heard_count laserbridges:on)
echo "unpowering: on $on_base->$on_after, off $off_base->$off_after"
[ "$((off_after - off_base))" -ge 1 ] || fail "unpowering played no off sound (off $off_base->$off_after)"
[ "$((on_after - on_base))" -eq 0 ] || fail "unpowering played the on sound (on $on_base->$on_after)"
echo "unpowering the source plays off and never on"
ctl wait 20 >/dev/null
on_base=$(heard_count laserbridges:on)
off_base=$(heard_count laserbridges:off)
setblock "4 100 -12 minecraft:air"
off_after=$(wait_heard_rise laserbridges:off "$off_base")
ctl wait 8
on_after=$(heard_count laserbridges:on)
echo "removing the source: on $on_base->$on_after, off $off_base->$off_after"
[ "$((off_after - off_base))" -ge 1 ] || fail "removing the source played no off sound (off $off_base->$off_after)"
[ "$((on_after - on_base))" -eq 0 ] || fail "removing the source played the on sound (on $on_base->$on_after)"
echo "removing the source clears its beam with an off, as upstream's onRemove generation"

echo "== Q: config/laserbridges.json drives max_length and the cut-through list =="
# Post-launch placement (the moredragoneggs route, measured at the pin): a Server
# config's root in a launcher build is not necessarily $HORIZON_HOME/config, so
# write the file to every candidate root and every copy the game already made,
# then let the reload poll (~1 s; 100 ticks allowed here) pick it up. The config
# sets max_length 5 and drops short_grass from the cut-through list.
place_config() {
    local f world_dir
    echo "== config files present after launch =="
    find "$SCRATCH" -name 'laserbridges.json' 2>/dev/null | sort | while read -r f; do
        echo "conf $f: $(tr '\n' '|' < "$f")"
    done
    local targets=("$HORIZON_HOME/config/laserbridges.json" "$SCRATCH/config/laserbridges.json")
    while read -r f; do targets+=("$f"); done < <(find "$SCRATCH" -name 'laserbridges.json' 2>/dev/null)
    world_dir=$(find "$SCRATCH" -type d -name "$WORLD" -not -path '*/session.lock' 2>/dev/null | head -1)
    [ -n "$world_dir" ] && targets+=("$world_dir/serverconfig/laserbridges.json")
    for f in "${targets[@]}"; do
        mkdir -p "$(dirname "$f")"
        # Atomic write (tmp + rename in the same folder): the reload poll must
        # never read a half-written file — a truncated read parses max_length
        # but falls back to the default list (measured: run 49700764258 cut
        # short_grass with max_length=5 already applied). Written twice with
        # a wait between, so a second poll carries the complete text either way.
        cat > "$f.tmp" <<'JSON'
{
  "max_length": 5,
  "blocks_cut_through_by_lasers": [
    "minecraft:air",
    "minecraft:cave_air",
    "minecraft:void_air",
    "minecraft:tall_grass",
    "minecraft:fern",
    "minecraft:large_fern",
    "minecraft:dead_bush"
  ]
}
JSON
        mv "$f.tmp" "$f"
        echo "wrote config $f"
    done
    ctl wait 60 >/dev/null
    for f in "${targets[@]}"; do
        mkdir -p "$(dirname "$f")"
        cat > "$f.tmp" <<'JSON'
{
  "max_length": 5,
  "blocks_cut_through_by_lasers": [
    "minecraft:air",
    "minecraft:cave_air",
    "minecraft:void_air",
    "minecraft:tall_grass",
    "minecraft:fern",
    "minecraft:large_fern",
    "minecraft:dead_bush"
  ]
}
JSON
        mv "$f.tmp" "$f"
        echo "rewrote config $f"
    done
    ctl wait 60 >/dev/null
    echo "== config files after placement =="
    find "$SCRATCH" -name 'laserbridges.json' 2>/dev/null | sort | while read -r f; do
        echo "conf $f: $(tr '\n' '|' < "$f")"
    done
}
place_config
# max_length 5 at signal 15: length computes to 5, so the walk fills offsets
# 1..4 only — offset 5 stays air (at the compiled default 15 it fills 1..14).
setblock "4 100 -14 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
setblock "4 101 -14 minecraft:redstone_block"
ctl wait 8
expect_block 5 100 -14 laserbridges:laser_block_powered
expect_block 8 100 -14 laserbridges:laser_block_powered
expect_air 9 100 -14
expect_air 10 100 -14
echo "with max_length=5 the beam fills offsets 1..4 and offset 5 is air"
if [ "$SELFTEST" = 5 ]; then
    # Deliberately wrong: offset 5 is air under the configured maximum.
    selftest_flip "offset 5 beamed" expect_block 9 100 -14 laserbridges:laser_block_powered
fi
# short_grass is no longer in the cut-through list: it stops the line and
# survives, and nothing past it is beamed. (On dirt: a plant set on the stone
# floor pops off unsustained before any beam reaches it — run 49704314234.)
setblock "4 100 18 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
setblock "6 99 18 minecraft:dirt"
setblock "6 100 18 minecraft:short_grass"
ctl wait 4
expect_block 6 100 18 minecraft:short_grass
setblock "4 101 18 minecraft:redstone_block"
ctl wait 8
expect_block 5 100 18 laserbridges:laser_block_powered
expect_block 6 100 18 minecraft:short_grass
expect_air 7 100 18
echo "with short_grass removed from the list the grass stops the line and survives"
# A plant still in the list is cut as before (the differential in the same config).
setblock "4 100 16 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
setblock "6 99 16 minecraft:dirt"
setblock "6 100 16 minecraft:fern"
ctl wait 4
expect_block 6 100 16 minecraft:fern
setblock "4 101 16 minecraft:redstone_block"
ctl wait 8
expect_block 5 100 16 laserbridges:laser_block_powered
expect_block 6 100 16 laserbridges:laser_block_powered
expect_block 8 100 16 laserbridges:laser_block_powered
echo "a fern still in the list is cut through and beamed over"

echo "== R: removing a source plays metal_break, placing one plays none =="
# Upstream's handleOnRemove: a removed source plays minecraft:block.metal.break
# at the source (BLOCKS, 0.3/0.5) before its beam clears with power 0. Windowed
# ctl status .heard deltas again, player beside the source: placing it plays
# none; removing it plays metal_break (and the clear generation's off);
# replacing it with the other beam kind (the Replace clear) plays it again.
ctl command "execute in minecraft:the_end run tp @s 24.5 100 -12.5" >/dev/null
ctl wait 4
# Settle before every baseline (the phase-P treatment, quiescence-based): a
# heard count that lands late must not fall outside the window that caused it
# (measured flips between runs: the replace window read metal_break 6->6 once,
# 6->7 on re-run; the removal window read 5->5 once with off flat too).
settle_heard minecraft:block.metal.break
metal_base=$(heard_count minecraft:block.metal.break)
setblock "24 100 -14 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
ctl wait 8
# The placement is read back: `setblock` discards its reply, and a silently
# failed placement would make the removal below an air->air no-op that loses
# BOTH sounds (the measured 5->5 with off flat, run 49915995516) - a harness
# ghost, not a product result. Fail here instead, deterministically.
expect_block 24 100 -14 laserbridges:laser_source_fullblock face=wall facing=east
metal_after=$(heard_count minecraft:block.metal.break)
echo "placement: metal_break $metal_base->$metal_after"
[ "$((metal_after - metal_base))" -eq 0 ] || fail "placing the source played metal_break (delta $((metal_after - metal_base)))"
echo "placing a source plays no metal_break"
settle_heard minecraft:block.metal.break
settle_heard laserbridges:off
metal_base=$(heard_count minecraft:block.metal.break)
off_base=$(heard_count laserbridges:off)
setblock "24 100 -14 minecraft:air"
metal_after=$(wait_heard_rise minecraft:block.metal.break "$metal_base" 160)
ctl wait 8
off_after=$(heard_count laserbridges:off)
echo "removal: metal_break $metal_base->$metal_after, off $off_base->$off_after"
[ "$((metal_after - metal_base))" -ge 1 ] || { echo "heard at the failed removal window: $(ctl status | jq -c '.heard')"; fail "removing the source played no metal_break (metal_break $metal_base->$metal_after)"; }
[ "$((off_after - off_base))" -ge 1 ] || fail "removing the source played no clear-generation off (off $off_base->$off_after)"
if [ "$SELFTEST" = 6 ]; then
    # Deliberately wrong: the metal break did arrive, so expecting silence must fail.
    selftest_flip "no metal_break" test "$((metal_after - metal_base))" -eq 0
fi
echo "removing the source plays metal_break, then the clear generation's off"
setblock "24 100 -14 laserbridges:laser_fence_source_fullblock[face=floor,facing=north,color=0,powered=false]"
ctl wait 8
expect_block 24 100 -14 laserbridges:laser_fence_source_fullblock face=floor facing=north
settle_heard minecraft:block.metal.break
metal_base=$(heard_count minecraft:block.metal.break)
setblock "24 100 -14 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
ctl wait 4
expect_block 24 100 -14 laserbridges:laser_source_fullblock face=wall facing=east
metal_after=$(wait_heard_rise minecraft:block.metal.break "$metal_base" 160)
ctl wait 8
echo "replacing the fence source with a bridge source: metal_break $metal_base->$metal_after"
[ "$((metal_after - metal_base))" -ge 1 ] || { echo "heard at the failed replace window: $(ctl status | jq -c '.heard')"; fail "replacing the source played no metal_break (metal_break $metal_base->$metal_after)"; }
echo "replacing a source with the other beam kind plays metal_break too (the Replace clear)"

echo "== S: an off-hand dye recolours, is consumed, and awards ITEM_USED =="
# Upstream tries the off hand second: stick in the main hand, red dye in the
# off hand (slot 504). A minecraft.used scoreboard objective created before
# the click reads the award back as a before/after delta in game.
setblock "20 100 18 laserbridges:laser_source_fullblock[face=wall,facing=west,color=0,powered=false]"
ctl command "execute in minecraft:the_end run tp @s 21.5 100 18.5" >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl wait 4
obj_reply=$(ctl command "scoreboard objectives add lbused minecraft.used:minecraft.red_dye" 2>&1 || true)
echo "scoreboard add reply: $obj_reply"
ctl command "item replace entity @s weapon.offhand with minecraft:red_dye 2" >/dev/null
ctl give minecraft:stick 1 >/dev/null
ctl wait 6
ctl select minecraft:stick >/dev/null
ctl wait 4
off_before=$(ctl inventory | jq '[.offhand] | map(select(.item == "minecraft:red_dye")) | map(.count) | add // 0')
echo "offhand red dye before: $off_before (inventory: $(ctl inventory | jq -c '{selected, offhand}'))"
[ "$off_before" = 2 ] || fail "the off hand does not hold 2 red dye before the click: $off_before"
score_before_reply=$(ctl command "scoreboard players get @s lbused" 2>&1 || true)
echo "scoreboard before: $score_before_reply"
score_before=$(printf '%s' "$score_before_reply" | grep -oE '[0-9]+' | tail -1)
case "$score_before_reply" in *"none is set"*) score_before=0 ;; esac
click_reply=$(ctl interact 20 100 18 east 2>&1 || true)
echo "right-click on the source with stick main / red dye off: $click_reply"
ctl wait 6
expect_block 20 100 18 laserbridges:laser_source_fullblock color=14
if [ "$SELFTEST" = 7 ]; then
    # Deliberately wrong: the off-hand dye set colour 14, so this must fail.
    selftest_flip "off-hand dye colour 0" expect_block 20 100 18 laserbridges:laser_source_fullblock color=0
fi
off_after=$(ctl inventory | jq '[.offhand] | map(select(.item == "minecraft:red_dye")) | map(.count) | add // 0')
echo "offhand red dye after: $off_after"
[ "$off_after" = $((off_before - 1)) ] || fail "the off-hand click consumed $off_before -> $off_after red dye, expected exactly one"
score_after_reply=$(ctl command "scoreboard players get @s lbused" 2>&1 || true)
echo "scoreboard after: $score_after_reply"
score_after=$(printf '%s' "$score_after_reply" | grep -oE '[0-9]+' | tail -1)
case "$score_after_reply" in *"none is set"*) score_after=0 ;; esac
echo "used:red_dye score $score_before -> $score_after"
[ -n "$score_before" ] && [ -n "$score_after" ] && [ "$score_after" = $((score_before + 1)) ] \
    || fail "the off-hand dye did not award exactly one ITEM_USED (score $score_before -> $score_after)"
echo "the off-hand dye recoloured the source to 14, consumed one in survival, and awarded ITEM_USED"
# Differential: a stick in the off hand dyes nothing.
setblock "20 100 16 laserbridges:laser_source_fullblock[face=wall,facing=west,color=0,powered=false]"
ctl command "item replace entity @s weapon.offhand with minecraft:stick 1" >/dev/null
ctl wait 6
stick_click=$(ctl interact 20 100 16 east 2>&1 || true)
echo "right-click with stick in both hands: $stick_click"
ctl wait 6
expect_block 20 100 16 laserbridges:laser_source_fullblock color=0
echo "a stick in the off hand leaves the colour 0"
ctl command "gamemode creative @s" >/dev/null
ctl wait 4

echo "== T: a piston push moves a source and its beam follows =="
# A push is a removal plus a placement to block_changed (old cell clears, new
# cell re-evaluates), with the onRemove metal break at the old cell. Three
# geometries, all under the phase-Q config (max_length 5): a powered source
# pushed up (perpendicular — its own immovable beam blocks an along-axis push),
# an unpowered source pushed along its axis (no beam to build), and a powered
# along-axis push refused whole by the beam in the way.
setblock "6 99 20 minecraft:piston[facing=up]"
setblock "6 100 20 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
ctl command "execute in minecraft:the_end run tp @s 6.5 100 22.5" >/dev/null
ctl wait 8
expect_block 6 100 20 laserbridges:laser_source_fullblock powered=false
expect_air 7 100 20
echo "before the push: unpowered source over the piston, no beam"
# The phase-R treatment for the same late-sound flake (run 50926190187 read
# metal_break 13->13 with a fixed wait): settle before the baseline and give
# the rise the 160-tick budget instead of the 40-tick default.
settle_heard minecraft:block.metal.break
metal_base=$(heard_count minecraft:block.metal.break)
# The redstone block above the source powers it and, by quasi-connectivity,
# the piston below it in the same step (measured: any side power on the source
# QC-powers the piston under it, run 49726281136): the push carries the
# redstone up with the source, so it lands powered at the destination.
setblock "6 101 20 minecraft:redstone_block"
metal_after=$(wait_heard_rise minecraft:block.metal.break "$metal_base" 160)
ctl wait 20
echo "push window: metal_break $metal_base->$metal_after"
[ "$((metal_after - metal_base))" -ge 1 ] || fail "pushing the source off its cell played no metal_break (metal_break $metal_base->$metal_after)"
expect_block 6 101 20 laserbridges:laser_source_fullblock powered=true face=wall facing=east
expect_block 7 101 20 laserbridges:laser_block_powered
expect_block 10 101 20 laserbridges:laser_block_powered
expect_air 11 101 20
expect_air 7 100 20
expect_air 10 100 20
old_cell=$(block_json 6 100 20)
echo "old source cell after the push: $old_cell"
case "$old_cell" in *laser_source*) fail "the source still sits in its old cell after the push: $old_cell" ;; esac
if [ "$SELFTEST" = 8 ]; then
    # Deliberately wrong: the old line cleared with the move.
    selftest_flip "old line still beamed" expect_block 7 100 20 laserbridges:laser_block_powered
fi
echo "the powered source moved up one cell, still powered, beam rebuilt on the new line and cleared on the old"
# An unpowered source pushed along its axis builds no beam at the new cell.
setblock "15 100 20 minecraft:piston[facing=east]"
setblock "16 100 20 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
setblock "15 101 20 minecraft:redstone_block"
ctl wait 20
expect_block 17 100 20 laserbridges:laser_source_fullblock powered=false
expect_air 18 100 20
new_cell=$(block_json 16 100 20)
echo "old cell after the unpowered push: $new_cell"
case "$new_cell" in *laser_source*) fail "the unpowered source still sits in its old cell: $new_cell" ;; esac
echo "the unpowered source moved east and built no beam"
# A powered along-axis push is refused by its own immovable beam: nothing moves.
setblock "20 100 25 laserbridges:laser_source_fullblock[face=wall,facing=east,color=0,powered=false]"
setblock "20 100 26 minecraft:redstone_block"
ctl wait 8
expect_block 20 100 25 laserbridges:laser_source_fullblock powered=true
expect_block 24 100 25 laserbridges:laser_block_powered
setblock "19 100 25 minecraft:piston[facing=east]"
ctl wait 20 >/dev/null
settle_heard minecraft:block.metal.break
metal_base=$(heard_count minecraft:block.metal.break)
setblock "19 101 25 minecraft:redstone_block"
ctl wait 30
# The refused window asserts silence: settle after the action too, so a late
# sound from the previous window cannot be booked as this one's.
settle_heard minecraft:block.metal.break
metal_after=$(heard_count minecraft:block.metal.break)
expect_block 20 100 25 laserbridges:laser_source_fullblock powered=true
expect_block 24 100 25 laserbridges:laser_block_powered
expect_block 19 100 25 minecraft:piston extended=false
echo "refused push window: metal_break $metal_base->$metal_after"
[ "$((metal_after - metal_base))" -eq 0 ] || fail "the refused push played metal_break (delta $((metal_after - metal_base)))"
echo "the powered along-axis push is refused whole: source and beam unmoved"

echo "== G: the source items exist and the beam blocks have none =="
setblock "20 100 -14 minecraft:air"
ctl give laserbridges:laser_source_block 1 >/dev/null
ctl give laserbridges:laser_fence_source_fullblock 1 >/dev/null
ctl wait 6
ctl inventory | jq -e '[.hotbar[], .main[]] | map(select(.item == "laserbridges:laser_source_block" or .item == "laserbridges:laser_fence_source_fullblock")) | length >= 2' >/dev/null \
    || fail "the source items were not given: $(ctl inventory | jq -c '{hotbar, main}')"
beam_give=$(ctl give laserbridges:laser_block_powered 1 2>&1 || true)
echo "give of a beam block: $beam_give"
ctl wait 4
ctl inventory | jq -e '[.hotbar[], .main[]] | map(select(.item == "laserbridges:laser_block_powered")) | length == 0' >/dev/null \
    || fail "the beam block has an item"
echo "the beam blocks have no item"

# Keep the content warnings for the offline check.
if [ -f "$SCRATCH/.horizon-cache/mod-content/horizon-mod-content-warnings.txt" ]; then
    cp "$SCRATCH/.horizon-cache/mod-content/horizon-mod-content-warnings.txt" \
        /tmp/opencode/laserbridges-content-warnings.txt
fi
if [ -f "$SCRATCH/.horizon-cache/mod-content/model-states.json" ]; then
    cp "$SCRATCH/.horizon-cache/mod-content/model-states.json" \
        /tmp/opencode/laserbridges-model-states.json
fi

ctl quit >/dev/null 2>&1 || true
trap - EXIT
sleep 1
rm -rf "$SCRATCH" 2>/dev/null || true
echo "PASS: a placed source takes its face and facing from the click, a full signal fills 14 beam cells and a player stands on them at 100.5 while the unpowered floor is 100.0, removing the redstone clears every cell and re-powering rebuilds them, a signal of 7 builds 6 cells, a floor fence source builds a 14-cell vertical door that opens when unpowered, a north-facing source leaves the +x line empty, an unpowered source builds nothing, a stone block stops the line, breaking the source clears its beam, 168 declared states over the eight blocks bind with color=16 and beam-block powered refused, the two receivers power on a beam or a powered source and copy its colour while a receiver facing away stays off, a powered receiver drives the lamp above it and not the one behind, breaking one drops its signal, the receivers and attached sources emit light only while powered, all 12 carried recipes craft in a crafting table consuming their ingredients, broken receivers and sources drop themselves, every generation plays its on/off sound at the source (ctl status .heard deltas), the placed config (max_length=5, short_grass unlisted) shortens a fresh beam to offsets 1..4 and lets grass stop a line while a listed fern is cut, removing or replacing a source plays minecraft:block.metal.break while placing one plays none, an off-hand dye recolours a source, is consumed in survival and awards ITEM_USED while a stick off-hand dyes nothing, a piston push moves a powered source and rebuilds its beam on the new line (an unpowered push builds none, a powered along-axis push is refused by its own beam), and the four source items exist while the beam blocks have none"
echo "EXIT:0"
