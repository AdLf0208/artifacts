#!/usr/bin/env bash
# In-game check for the Artifacts port (0.2.3, the off hand is the worn slot).
#
# Upstream defaults (ItemConfigs.java:152-173,491-501,880-903):
# - Bunny Hoppers: jump strength +0.40 (ADD_MULTIPLIED_BASE, 0.42 -> 0.588),
#   safe fall distance +10 (ADD_VALUE, 3 -> 13), fall damage multiplier +0
#   (ADD_MULTIPLIED_BASE, unchanged at 1).
# - Feral Claws: attack speed +0.30 (ADD_MULTIPLIED_BASE, 4 -> 5.2).
# - Shock Pendant: lightning damage is cancelled while worn.
#
# Slice 3's differential is the first effect phase: the same Feral Claws in the
# main inventory changes nothing (4.0), and worn in the off hand it gives 5.2.
# Upstream only counts a *worn* artifact, so the 0.2.0 package — which scanned
# the whole inventory — fails that phase. Every other effect phase wears its
# artifact through the mod's own right click (`use_item`) first.
#
# MODE=control turns all four artifacts off in `config/artifacts.conf`: the
# same worn items leave every attribute at its baseline, the same fall hurts and
# the same lightning hit hurts. That is the config differential. The package
# differential is a run with `GAME=$CONTROL_GAME` (the same Nightly without the
# package), which fails at the first item and exits 1.
#
# SELFTEST=1 keeps the default setup but asserts the furnace's eternal
# steak output is absent (and, later, the worn claws' +30 % absent), so the
# run must fail at the first inversion; that is the counterfactual proving
# the check can fail, naming the observed output id.
#
# The three artifacts are loot-only upstream (no recipes); the mod's only
# recipes are eternal_steak's three cooking recipes (everlasting beef in a
# furnace/smoker/campfire), carried since 0.2.3 and proved by the cooking
# leg below: declared input in, declared block, declared output, consumed.
#
# SDK layout (0.2.0+): GAME must be a **launcher-built** horizon-client carrying
# this package (`horizon-launcher native-build <port> … --trust-native-code`),
# because the mod's code is compiled into the game. The package also carries the
# content, so no `--dev-mod` is needed; DEV_MOD=1 adds the delivered
# `artifacts.hmod` as one anyway (for a build that only carries the code).
set -euo pipefail

SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
# Both layouts put the port root one level above this script: the campaign
# tree is ports/artifacts/tools/, the hosted author repo is tools/ at its
# root. (gh-slice's PORT adaptation assumed the old $CLONE/ports/<mod> line
# together with a campaign-depth CLONE, which misresolves hosted by one
# level — measured run 49602049107: "missing package manifest:
# /home/runner/work/horizon-mod.toml".)
PORT=$(cd "$SCRIPT_DIR/.." && pwd)
CLONE=${CAMPAIGN_ROOT:-$(cd "$PORT/../.." && pwd)}
# The control binary is shared at the campaign pin it was published for; it must speak the
# same protocol as GAME, so point CTL at a horizon-ctl built from the game's own build when
# one is published for it. The game is the launcher build carrying this package.
CTL=${CTL:-$CLONE/ports/_shared/bin/horizon-ee172b7/horizon-ctl}
GAME=${GAME:-$PORT/target/horizon-cargo/fast/horizon-client}
RES=${RES:-${HORIZON_RES:-$HOME/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-/tmp/opencode/artifacts-e2e.sock}
MODE=${MODE:-default}
SELFTEST=${SELFTEST:-0}
# DEV_MOD=1 also hands the delivered package to the game with `--dev-mod` (a
# launcher build already carries it, so this is off by default).
DEV_MOD=${DEV_MOD:-0}
WORLD=ARTIFACTSE2E

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }
[ -f "$PORT/horizon-mod.toml" ] || { echo "missing package manifest: $PORT/horizon-mod.toml" >&2; exit 1; }

SCRATCH=$(mktemp -d /tmp/opencode/artifacts-home.XXXXXX)
# The workflow exports SHOT_DIR (its e2e-shots/ artifact path); a local run
# keeps the frames in the scratch home.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$SCRATCH/config" "$SCRATCH/game/config"
rm -f "$SOCK"
# The game folder is the working directory: keep saves/options out of the port.
cd "$SCRATCH"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { echo "FAIL: $*" >&2; exit 1; }

# Every right click goes through this: a container screen left open by an
# earlier probe refuses world actions with "the container screen is open"
# (measured run 49901880208, after the chest interact probe opened one), so
# close it first.
use_item() {
    local screen
    screen=$(ctl state 2>/dev/null | jq -r '.screen // "playing"')
    if [ "$screen" != "playing" ]; then
        echo "closing the open '$screen' screen before the right click"
        ctl close >/dev/null 2>&1 || true
        ctl wait 3
    fi
    ctl use-item "$@"
}

# `/attribute @s <id> get` prints the live server value. `ctl command` runs it
# on the integrated server as the owner and returns the reply lines, so a slow
# server tick cannot push the reply out of a chat window.
attribute() {
    ctl command "attribute @s $1 get" \
        | jq -r '.chat[]?' \
        | grep -oE 'is -?[0-9]+(\.[0-9]+)?' | head -1 | awk '{print $2}' \
        || true
}
expect_attribute() {
    local got
    got=$(attribute "$1")
    if [ -z "$got" ] \
        || ! awk -v got="$got" -v want="$2" -v tol="$3" \
            'BEGIN { d = got - want; if (d < 0) d = -d; exit !(d <= tol) }'; then
        ctl state | jq -c '.player' >&2 || true
        fail "$4: expected $1 = $2, got ${got:-nothing}"
    fi
    echo "$1 = $got ($4)"
}
health() { ctl effects | jq -r '.health'; }
expect_health() {
    local got
    got=$(health | awk '{printf "%.0f", $1}')
    if [ "$got" != "$1" ]; then
        ctl effects >&2 || true
        fail "$2: expected health $1, got ${got:-nothing}"
    fi
    echo "health $got ($2)"
}
# `ctl effects` replies {"effects":{"active":[{"id","duration","amplifier"}…],
# "thrown":[]},"health":N} (station_control.rs, potions.rs effects_json), and
# names a vanilla effect without its namespace ("night_vision"; a content
# mod's effect as <ns>:<path>) - horizon-client-render/src/effects.rs:11-13.
effect_amplifier() { # ID -> the amplifier, or empty when absent
    ctl effects | jq -r --arg i "$1" \
        '[.effects.active[] | select(.id == $i) | .amplifier] | first // empty'
}
effect_duration() { # ID -> the remaining ticks, or empty when absent
    ctl effects | jq -r --arg i "$1" \
        '[.effects.active[] | select(.id == $i) | .duration] | first // empty'
}
expect_no_effect() { # ID LABEL
    local got
    got=$(effect_amplifier "$1")
    [ -z "$got" ] || fail "$2: expected no $1, got amplifier $got"
    echo "no $1 ($2)"
}
expect_effect() { # ID AMPLIFIER LABEL
    local got
    got=$(effect_amplifier "$1")
    if [ "$got" != "$2" ]; then
        ctl effects >&2 || true
        fail "$3: expected $1 amplifier $2, got ${got:-nothing}"
    fi
    echo "$1 amplifier $got, duration $(effect_duration "$1")t ($3)"
}
# The fall test asserts the differential (a hurt without the artifact, none
# with it); the exact amount depends on the landing height.
expect_hurt() {
    local got
    got=$(health | awk '{printf "%.0f", $1}')
    if [ "${got:-0}" -le 0 ] || [ "${got:-0}" -ge 20 ]; then
        ctl effects >&2 || true
        fail "$1: expected a hurt (health 1..19), got ${got:-nothing}"
    fi
    echo "health $got ($1: hurt)"
}
item_count() { ctl inventory | jq -r --arg i "$1" '.counts[$i] // 0'; }
# Container readback at X Y Z (the bhc furnace-leg pattern): how much of ITEM
# its slots hold, and the cooked-output slot's item id (input/fuel excluded).
container_item() {
    ctl container "$1" "$2" "$3" \
        | jq -r --arg i "$4" '[.slots[] | select(.item == $i) | .count] | add // 0'
}
container_output_id() {
    ctl container "$1" "$2" "$3" | jq -r \
        '[.slots[] | select((.count // 0) >= 1) | .item]
         | map(select(. != "artifacts:everlasting_beef" and . != "minecraft:coal"))
         | first // ""'
}
# One everlasting beef + one coal in a fresh BLOCK container makes one
# eternal steak after the recipe's own cookingtime, not before; the input
# is consumed. SELFTEST inverts the output-id assertion (must FAIL).
cook_leg() { # cook_leg BLOCK X Y Z TICKS LABEL
    local block=$1 x=$2 y=$3 z=$4 ticks=$5 label=$6 still out_id
    ctl command "setblock $x $y $z minecraft:air" >/dev/null
    ctl command "setblock $x $y $z $block" >/dev/null
    ctl wait 3
    ctl command "item replace block $x $y $z container.0 with artifacts:everlasting_beef 1" >/dev/null
    ctl command "item replace block $x $y $z container.1 with minecraft:coal 1" >/dev/null
    ctl wait 2
    still=$(container_item "$x" "$y" "$z" artifacts:everlasting_beef)
    out_id=$(container_output_id "$x" "$y" "$z")
    [ "$still" = 1 ] && [ -z "$out_id" ] \
        || fail "the $label was not primed with one everlasting_beef (input $still, output '${out_id}')"
    # Half-time probe (informational only): the smoker finished ahead of its
    # nominal 100 ticks in runs 49643980052/49646344121 (output already correct
    # and consumed), so a fail here would race the block's cook speed plus ctl
    # round-trip ticks. The fail-capable assertions are the exact output id,
    # the consumed input and the SELFTEST inversion below.
    ctl wait $((ticks / 2))
    echo "half-time: $label input $(container_item "$x" "$y" "$z" artifacts:everlasting_beef) output '$(container_output_id "$x" "$y" "$z")'"
    ctl wait $((ticks - ticks / 2 + 80))
    still=$(container_item "$x" "$y" "$z" artifacts:everlasting_beef)
    out_id=$(container_output_id "$x" "$y" "$z")
    echo "cooked: $label made '${out_id}' in $ticks ticks (input left $still)"
    if [ "$SELFTEST" = 1 ]; then
        [ "$out_id" != "artifacts:eternal_steak" ] \
            || fail "selftest: the $label output id is asserted absent (selftest, must fail): observed '$out_id'"
    else
        [ "$out_id" = "artifacts:eternal_steak" ] \
            || fail "the $label smelting recipe made '${out_id}', expected artifacts:eternal_steak"
        [ "$still" = 0 ] \
            || fail "the $label recipe did not consume the everlasting_beef ($still left)"
    fi
}
heal_full() {
    ctl command "effect give @s minecraft:instant_health 1 10" >/dev/null
    ctl wait 22
}
# `/damage` with an explicit type; a cancelled hit makes the command report
# "invulnerable", which is the protected case and not a script failure.
damage() {
    ctl command "damage @s $1 minecraft:$2" >/dev/null 2>&1 || true
    ctl wait 22
}
# `/damage` with a causing entity: the retaliation rules read that attacker.
damage_by() { # AMOUNT TYPE TARGET_SELECTOR
    ctl command "damage @s $1 minecraft:$2 by $3" >/dev/null 2>&1 || true
    ctl wait 22
}
# A living entity's remaining fire ticks (`Fire` NBT), or empty when the
# entity or the path is gone.
entity_fire() { # SELECTOR
    ctl command "data get entity $1 Fire" | jq -r '.chat[]?' \
        | grep -oE '[0-9]+' | head -1
}
fall_from_10() {
    ctl command "tp @s 0.5 211 0.5" >/dev/null \
        || fail "cannot teleport for the fall test"
    ctl wait 5
    echo "fall-start: $(ctl state | jq -c '{dimension: .dimension, position: .player.position, health: .player.health, on_ground: .player.on_ground}')"
    ctl wait 40
    echo "fall-end: $(ctl state | jq -c '{dimension: .dimension, position: .player.position, health: .player.health, on_ground: .player.on_ground}')"
}

# `ctl inventory` names the off hand with the documented menu slot 564 (560-563
# are the armour slots; the API's own Inventory index for it is still 40); a missing or
# renamed field fails loudly instead of letting an "empty" assertion pass.
offhand_item() { ctl inventory | jq -r '.offhand.item // ""'; }
offhand_slot() { ctl inventory | jq -r '.offhand.slot // ""'; }
offhand_damage() { ctl inventory | jq -r '.offhand.damage // 0'; }
offhand_max() { ctl inventory | jq -r '.offhand.max_damage // 0'; }
# The client's own copy can lag the server by a tick, so `hold_item` selects and
# confirms the held stack before any click: a give/select race must never make
# the use a no-op.
hold_item() {
    local item=$1 i held err=""
    for i in 1 2 3 4 5 6 7 8; do
        err=$(ctl select "$item" 2>&1 >/dev/null) || true
        ctl wait 3 >/dev/null
        held=$(ctl inventory | jq -r '.held.item // ""')
        [ "$held" = "$item" ] && return 0
    done
    fail "cannot hold $item: ${err:-held '$held'}"
}
# `/clear` empties the main inventory, the armour and the off hand; the off hand
# must really be empty afterwards or every "worn" phase below would be lying.
clear_all() {
    ctl command "clear @s" >/dev/null
    ctl wait 6 >/dev/null
    local left
    left=$(offhand_item)
    [ -z "$left" ] || fail "the off hand still holds '${left}' after /clear"
}
# wear ITEM: the mod's own equip path — give one, hold it, right-click it into
# the empty off hand, and require the off hand to hold it afterwards.
wear() {
    local item=$1 got
    clear_all
    ctl give "$item" 1 >/dev/null || fail "cannot give $item"
    ctl wait 4
    hold_item "$item"
    use_item
    ctl wait 6
    got=$(offhand_item)
    [ "$got" = "$item" ] \
        || fail "right-click did not wear $item: off hand is '${got:-empty}'"
    echo "worn: $got"
}

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    # On a failure, keep the game's own words: a panic or a refused command in
    # the server thread is otherwise lost with the scratch home.
    if [ "$status" != 0 ]; then
        for f in "$SCRATCH/game-console.log" "$HORIZON_HOME/logs/latest.log"; do
            if [ -f "$f" ]; then
                echo "== diagnostics: tail of $f =="
                tail -n 40 "$f" || true
            fi
        done
    fi
    rm -rf "$SCRATCH" 2>/dev/null || true
    # Last line of every run: `check-e2e-logs.py` reads it as the verdict.
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() { # launch [WORLD]
    local world=${1:-$WORLD}
    rm -f "$SOCK"
    # --offscreen, not --headless: the default leg captures one screenshot
    # (the visual evidence), and --headless has no renderer.
    local args=(--game "$GAME" --world "$world" --seed 20261105 --creative --offscreen --wait
                --resources "$RES")
    if [ "$DEV_MOD" = 1 ]; then
        args+=(--dev-mod "$PORT/artifacts.hmod")
    fi
    "$CTL" --socket "$SOCK" launch "${args[@]}" >"$SCRATCH/game-console.log" 2>&1
    ctl wait-ready 120
    ctl wait 30
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 5
    ctl command "fill -4 200 -4 4 200 4 minecraft:stone" >/dev/null \
        || fail "cannot build the sky platform floor"
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 10
    ctl command "kill @e[type=minecraft:ender_dragon]" >/dev/null 2>&1 || true
    ctl command "kill @e[type=minecraft:enderman]" >/dev/null 2>&1 || true
    ctl wait 3
}

# The SDK's config service keeps the mod's files in the game's `config/` folder,
# which under this scratch home is `$XDG_CONFIG_HOME` (probed: the package wrote
# its defaults there; `$HORIZON_HOME/config` is not read).
if [ "$MODE" = control ]; then
    cat > "$SCRATCH/config/artifacts.conf" <<'EOF'
bunny_hoppers_enabled = false
bunny_hoppers_fall_damage_multiplier = 0
bunny_hoppers_safe_fall_distance_bonus = 10
bunny_hoppers_jump_strength_bonus = 0.4
feral_claws_enabled = false
feral_claws_attack_speed_bonus = 0.3
shock_pendant_enabled = false
shock_pendant_cancel_lightning_damage = true
crystal_heart_enabled = false
crystal_heart_health_bonus = 10
power_glove_enabled = false
power_glove_attack_damage_bonus = 4
pocket_piston_enabled = false
pocket_piston_attack_knockback_bonus = 0.75
steadfast_spikes_enabled = false
steadfast_spikes_knockback_resistance = 1
digging_claws_enabled = false
digging_claws_block_break_speed_bonus = 0.3
cloud_in_a_bottle_enabled = false
cloud_in_a_bottle_safe_fall_distance_bonus = 3
charm_of_shrinking_enabled = false
charm_of_shrinking_scale_modifier = -0.5
charm_of_sinking_enabled = false
charm_of_sinking_oxygen_bonus = 1.5
night_vision_goggles_enabled = false
scarf_of_invisibility_enabled = false
snorkel_enabled = false
snorkel_is_infinite = false
snorkel_water_breathing_duration = 30
antidote_vessel_enabled = false
antidote_vessel_max_effect_duration = 5
obsidian_skull_enabled = false
obsidian_skull_fire_resistance_duration = 30
obsidian_skull_cooldown = 60
panic_necklace_enabled = false
panic_necklace_speed_level = 1
panic_necklace_speed_duration = 8
panic_necklace_cooldown = 2
vampiric_glove_enabled = false
vampiric_glove_absorption_ratio = 0.2
vampiric_glove_absorption_chance = 1
vampiric_glove_max_healing_per_hit = 1
flame_pendant_enabled = false
flame_pendant_strike_chance = 1
flame_pendant_fire_duration = 10
flame_pendant_grant_fire_resistance = true
flame_pendant_cooldown = 10
pickaxe_heater_enabled = false
rooted_boots_enabled = false
rooted_boots_hunger_replenishing_duration = 1
chorus_totem_enabled = false
chorus_totem_health_restored = 9
strider_shoes_enabled = false
strider_shoes_cancel_hot_floor_damage = true
fire_gauntlet_enabled = false
fire_gauntlet_fire_duration = 8
thorn_pendant_enabled = false
thorn_pendant_strike_chance = 1
thorn_pendant_min_damage = 4
thorn_pendant_max_damage = 4
thorn_pendant_cooldown = 10
withered_bracelet_enabled = false
withered_bracelet_wither_chance = 1
withered_bracelet_wither_duration = 8
withered_bracelet_wither_level = 2
withered_bracelet_cooldown = 10
lucky_scarf_enabled = false
lucky_scarf_fortune_level_bonus = 1
superstitious_hat_enabled = false
superstitious_hat_looting_level_bonus = 1
warp_drive_enabled = false
warp_drive_hunger_cost = 2
warp_drive_nullify_ender_pearl_damage = true
warp_drive_cooldown = 10
umbrella_enabled = false
umbrella_is_shield = true
umbrella_is_glider = true
onion_ring_enabled = false
onion_ring_haste_level = 1
onion_ring_haste_duration_per_food_point = 6
EOF
    echo "control: all thirty artifacts disabled"
else
    cat > "$SCRATCH/config/artifacts.conf" <<'EOF'
bunny_hoppers_enabled = true
bunny_hoppers_fall_damage_multiplier = 0
bunny_hoppers_safe_fall_distance_bonus = 10
bunny_hoppers_jump_strength_bonus = 0.4
feral_claws_enabled = true
feral_claws_attack_speed_bonus = 0.3
shock_pendant_enabled = true
shock_pendant_cancel_lightning_damage = true
crystal_heart_enabled = true
crystal_heart_health_bonus = 10
power_glove_enabled = true
power_glove_attack_damage_bonus = 4
pocket_piston_enabled = true
pocket_piston_attack_knockback_bonus = 0.75
steadfast_spikes_enabled = true
steadfast_spikes_knockback_resistance = 1
digging_claws_enabled = true
digging_claws_block_break_speed_bonus = 0.3
cloud_in_a_bottle_enabled = true
cloud_in_a_bottle_safe_fall_distance_bonus = 3
charm_of_shrinking_enabled = true
charm_of_shrinking_scale_modifier = -0.5
charm_of_sinking_enabled = true
charm_of_sinking_oxygen_bonus = 1.5
night_vision_goggles_enabled = true
scarf_of_invisibility_enabled = true
snorkel_enabled = true
snorkel_is_infinite = false
snorkel_water_breathing_duration = 30
antidote_vessel_enabled = true
antidote_vessel_max_effect_duration = 5
obsidian_skull_enabled = true
obsidian_skull_fire_resistance_duration = 30
obsidian_skull_cooldown = 60
panic_necklace_enabled = true
panic_necklace_speed_level = 1
panic_necklace_speed_duration = 8
panic_necklace_cooldown = 2
vampiric_glove_enabled = true
vampiric_glove_absorption_ratio = 0.2
vampiric_glove_absorption_chance = 1
# Pinned below upstream's 6 so one landed hit proves the per-hit cap too
# (the unit tests cover the default).
vampiric_glove_max_healing_per_hit = 1
# Pinned to a certain strike so the e2e reads the fire and the resistance
# deterministically; the unit tests cover the 0.4 default roll.
flame_pendant_enabled = true
flame_pendant_strike_chance = 1
flame_pendant_fire_duration = 10
flame_pendant_grant_fire_resistance = true
# Pinned above the 2 s default so the right-click readback lands inside the
# cooldown window deterministically (the unit tests cover the default).
flame_pendant_cooldown = 10
pickaxe_heater_enabled = true
# Pinned to 1 s so a 100-tick window proves the periodic replenish (the unit
# tests cover upstream's 10 s default).
rooted_boots_enabled = true
rooted_boots_hunger_replenishing_duration = 1
chorus_totem_enabled = true
chorus_totem_health_restored = 9
strider_shoes_enabled = true
strider_shoes_cancel_hot_floor_damage = true
fire_gauntlet_enabled = true
fire_gauntlet_fire_duration = 8
# Pinned to a certain strike and an exact 4 damage so the golem's health
# read is deterministic (the unit tests cover the 0.5 roll and the 2..6
# default); the cooldown is pinned wide like the flame pendant's.
thorn_pendant_enabled = true
thorn_pendant_strike_chance = 1
thorn_pendant_min_damage = 4
thorn_pendant_max_damage = 4
thorn_pendant_cooldown = 10
# Pinned to a certain strike with the default 8 s duration and level 2 so the
# victim's active_effects read is deterministic (the unit tests cover the 0.3
# roll); the cooldown is pinned wide like the flame pendant's.
withered_bracelet_enabled = true
withered_bracelet_wither_chance = 1
withered_bracelet_wither_duration = 8
withered_bracelet_wither_level = 2
withered_bracelet_cooldown = 10
# Upstream's default bonus (1). The phase holds a fortune-2 pickaxe, so the
# extra level is what makes gravel's flint certain.
lucky_scarf_enabled = true
lucky_scarf_fortune_level_bonus = 1
# Pinned high so a raised level is unmistakable: a cow's leather addition
# rounds level * uniform(0..1), so at 100 nearly every roll adds 1..100 while
# the carried bound stays 2 (the unit tests cover upstream's default 1).
superstitious_hat_enabled = true
superstitious_hat_looting_level_bonus = 100
# Pinned to 10 s so the drive's own cooldown is readable through the use path
# (an item on cooldown is not used; the unit tests cover upstream's 0 default).
warp_drive_enabled = true
warp_drive_hunger_cost = 2
warp_drive_nullify_ender_pearl_damage = true
warp_drive_cooldown = 10
umbrella_enabled = true
umbrella_is_shield = true
umbrella_is_glider = true
onion_ring_enabled = true
# Pinned to level 1 so the in-game haste read is amplifier 0; the unit test
# covers upstream's default level 2 -> amplifier 1.
onion_ring_haste_level = 1
onion_ring_haste_duration_per_food_point = 6
EOF
    echo "default: upstream defaults (the vampiric cap, the flame chance and the thorn strike pinned), all thirty enabled"
fi

echo "== launch (creative, Overworld sky platform, launcher-built game) =="
launch

echo "== baseline attributes =="
expect_attribute minecraft:attack_speed 4.0 0.01 "baseline"
expect_attribute minecraft:safe_fall_distance 3.0 0.01 "baseline"
expect_attribute minecraft:jump_strength 0.42 0.01 "baseline"
expect_attribute minecraft:fall_damage_multiplier 1.0 0.01 "baseline"
expect_attribute minecraft:attack_damage 1.0 0.01 "baseline"
expect_attribute minecraft:attack_knockback 0.0 0.01 "baseline"
expect_attribute minecraft:knockback_resistance 0.0 0.01 "baseline"
expect_attribute minecraft:block_break_speed 1.0 0.01 "baseline"
expect_attribute minecraft:scale 1.0 0.01 "baseline"
expect_attribute minecraft:oxygen_bonus 0.0 0.01 "baseline"

echo "== every content item id is giveable, an unknown id is refused =="
ITEMS="artifacts:bunny_hoppers artifacts:feral_claws artifacts:shock_pendant artifacts:everlasting_beef artifacts:eternal_steak artifacts:crystal_heart artifacts:power_glove artifacts:pocket_piston artifacts:steadfast_spikes artifacts:digging_claws artifacts:cloud_in_a_bottle artifacts:charm_of_shrinking artifacts:charm_of_sinking artifacts:night_vision_goggles artifacts:scarf_of_invisibility artifacts:snorkel artifacts:antidote_vessel artifacts:obsidian_skull artifacts:panic_necklace artifacts:vampiric_glove artifacts:flame_pendant artifacts:pickaxe_heater artifacts:rooted_boots artifacts:strider_shoes artifacts:fire_gauntlet artifacts:thorn_pendant artifacts:withered_bracelet artifacts:lucky_scarf artifacts:superstitious_hat artifacts:warp_drive artifacts:umbrella artifacts:onion_ring"
for item in $ITEMS; do
    ctl give "$item" 1 >/dev/null || fail "the content mod did not provide $item"
done
ctl wait 8
for item in $ITEMS; do
    n=$(item_count "$item")
    [ "$n" -ge 1 ] || fail "$item was not in the inventory after /give"
    echo "giveable: $item x$n"
done
clear_all
# An id the package does not declare must be refused, and nothing may appear.
# A failed vanilla command still answers `ok:true` with the game's message in
# `chat`, so the refusal is read from the reply text.
unknown=$(ctl command "give @s artifacts:not_an_artifact 1" 2>&1) || true
printf '%s' "$unknown" | grep -qi 'unknown item' \
    || fail "an unknown item id was not refused: $unknown"
[ "$(item_count artifacts:not_an_artifact)" = 0 ] \
    || fail "the unknown id entered the inventory"
echo "unknown id refused: artifacts:not_an_artifact"

echo "== a stack of sticks is a control item =="
ctl give minecraft:stick 64 >/dev/null || fail "cannot give sticks"
ctl wait 6
expect_attribute minecraft:attack_speed 4.0 0.01 "64 sticks change nothing"
expect_attribute minecraft:safe_fall_distance 3.0 0.01 "64 sticks change nothing"
clear_all

if [ "$MODE" != control ]; then
    echo "== Campsite feature: /place feature builds it; the chest's loot table is blocked =="
    # The feature type is the mod's own (register_feature_type, SDK 7ec3f5b).
    # Upstream's CampsiteFeature.place builds a cleared ring, the plank floor,
    # the campfire, a bed-or-barrels line and a machines line: three shuffled
    # positions get a crafting station, a furnace and the chest. The chest's
    # (and barrel's) LootTable write is blocked at this pin
    # (FeatureContext::block_entity is not backed), so this leg proves the
    # structure and records the absent table; the SELFTEST inversion is the
    # chest-present read, so it names the observed chest when it must FAIL.
    CAMP_X=44; CAMP_Y=202; CAMP_Z=44
    ctl command "fill 30 200 30 48 200 48 minecraft:stone" >/dev/null \
        || fail "cannot build the campsite platform"
    ctl command "fill 41 201 41 47 204 47 minecraft:air" >/dev/null \
        || fail "cannot clear the campsite box"
    ctl command "tp @s 48 202 48" >/dev/null
    ctl wait 5
    campsite_count() { printf '%s' "$1" | jq -r --arg k "$2" '.[$k] // 0'; }
    box_counts() { ctl blocks 41 201 41 47 204 47 | jq -c '.counts'; }
    before=$(box_counts)
    echo "campsite box before the feature: $before"
    [ "$(printf '%s' "$before" | jq 'length')" = 0 ] \
        || fail "the campsite box is not empty before the feature: $before"
    place_reply=$(ctl command "place feature artifacts:campsite $CAMP_X $CAMP_Y $CAMP_Z" 2>&1) || true
    echo "place feature reply: $place_reply"
    printf '%s' "$place_reply" | grep -q '"ok":true' \
        || fail "the campsite feature did not place: $place_reply"
    ctl wait 5
    box=$(ctl blocks 41 201 41 47 204 47)
    counts=$(printf '%s' "$box" | jq -c '.counts')
    echo "campsite box after the feature: $counts"
    origin_block=$(ctl block $CAMP_X $CAMP_Y $CAMP_Z | jq -r '.block // ""')
    case "$origin_block" in
        minecraft:campfire|minecraft:soul_campfire) ;;
        *) fail "no campfire at the campsite origin ($CAMP_X $CAMP_Y $CAMP_Z): '${origin_block}'" ;;
    esac
    echo "campsite origin: $origin_block"
    planks=$(campsite_count "$counts" minecraft:oak_planks)
    tnt=$(campsite_count "$counts" minecraft:tnt)
    echo "floor: oak_planks $planks + tnt $tnt under a trapped chest"
    [ "$((planks + tnt))" = 21 ] \
        || fail "the floor placed $planks planks and $tnt tnt, expected 21 positions"
    furnaces=$(( $(campsite_count "$counts" minecraft:furnace) + $(campsite_count "$counts" minecraft:blast_furnace) + $(campsite_count "$counts" minecraft:smoker) ))
    stations=0
    for station in minecraft:crafting_table minecraft:smithing_table minecraft:fletching_table \
        minecraft:cartography_table minecraft:anvil minecraft:chipped_anvil minecraft:damaged_anvil; do
        stations=$((stations + $(campsite_count "$counts" "$station")))
    done
    chests=$(( $(campsite_count "$counts" minecraft:chest) + $(campsite_count "$counts" minecraft:trapped_chest) ))
    chest_state=$(printf '%s' "$box" | jq -r '[.blocks[] | select(.[3] | startswith("minecraft:chest") or startswith("minecraft:trapped_chest")) | .[3]] | first // ""')
    chest_pos=$(printf '%s' "$box" | jq -r '[.blocks[] | select(.[3] | startswith("minecraft:chest") or startswith("minecraft:trapped_chest")) | .[0:3]] | first // [] | @tsv')
    echo "machines: chest $chests ($chest_state at $chest_pos), furnace $furnaces, crafting station $stations, barrels $(campsite_count "$counts" minecraft:barrel)"
    [ "$furnaces" = 1 ] || fail "expected one feature furnace, got $furnaces"
    [ "$stations" = 1 ] || fail "expected one feature crafting station, got $stations"
    [ "$(campsite_count "$counts" minecraft:barrel)" -ge 1 ] \
        || fail "the campsite placed no barrel: $counts"
    if [ "$SELFTEST" = 1 ]; then
        [ "$chests" = 0 ] \
            || fail "selftest: the feature chest is asserted absent (selftest, must fail): observed $chest_state at $chest_pos"
    else
        [ "$chests" = 1 ] || fail "expected one feature chest, got $chests"
    fi
    read -r chest_x chest_y chest_z <<< "$chest_pos"
    loot=$(ctl command "data get block $chest_x $chest_y $chest_z LootTable" | jq -r '.chat[]?' | head -1)
    echo "feature chest LootTable: ${loot:-<absent>} (blocked: FeatureContext::block_entity is unbacked at this pin)"
    printf '%s' "$loot" | grep -q 'artifacts:chests/campsite_chest' \
        && fail "the pin now writes block entity data from a feature: wire the campsite loot table instead of recording it blocked"

    echo "== Eternal Steak: eating wears it (damage 1/320), then the 15 s cooldown refuses =="
    # 26.3 ModItems.java:131-147 + ItemConfigs.EverlastingFood: both everlasting
    # foods are infinite consumables that take damageWhenConsumed=1 per eat
    # (max damage 320) and go on a 15 s use cooldown. Eating runs in creative
    # (canEat bypasses hunger there; a survival drain by hunger effect was
    # measured too slow in run 49662694800: food stayed 20 and the eat never
    # started). This leg runs first in SELFTEST mode: its inversion is the
    # damage FAIL naming the observed held damage (EXIT:1), before cooking.
    held_damage() { ctl inventory | jq -r '.held.damage // 0'; }
    clear_all
    ctl give artifacts:eternal_steak 1 >/dev/null || fail "cannot give the eternal steak"
    ctl wait 4
    hold_item artifacts:eternal_steak
    dmg_before=$(held_damage)
    [ "$dmg_before" = 0 ] || fail "a fresh eternal_steak already shows damage $dmg_before"
    use_item --hold 2.2
    ctl wait 30
    dmg=$(held_damage)
    echo "ate eternal_steak: held damage ${dmg}/320, SELFTEST=$SELFTEST, held '$(ctl inventory | jq -rc '.held')'"
    [ "$(ctl inventory | jq -r '.held.item // ""')" = "artifacts:eternal_steak" ] \
        || fail "eating used the eternal_steak up: held '$(ctl inventory | jq -rc '.held')'"
    if [ "$SELFTEST" = 1 ]; then
        [ "$dmg" != 1 ] \
            || fail "selftest: the eaten eternal_steak damage is asserted absent (selftest, must fail): observed damage $dmg/320"
    else
        [ "$dmg" = 1 ] \
            || fail "eating eternal_steak: expected held damage 1/320, got ${dmg}"
    fi
    # Second immediate use: the 15 s cooldown refuses it, so the damage does
    # not move. Without the cooldown this eat would wear the steak to 2.
    use_item --hold 2.2
    ctl wait 10
    dmg2=$(held_damage)
    echo "second immediate use: held damage ${dmg2}/320 (15 s cooldown refuses)"
    [ "$dmg2" = 1 ] \
        || fail "second immediate use was not refused by the cooldown: held damage ${dmg2}/320, expected still 1"
    clear_all

    echo "== Everlasting Beef: eating wears it 1/320, then the 15 s cooldown refuses (0.2.5) =="
    # The raw beef shares the steak's hook, wear and cooldown (both ids in
    # ModItems.java:131-147) but only the steak was eaten in game before this
    # slice. Wait out any cooldown first so the beef eat cannot be refused
    # by the steak's cooldown group.
    ctl wait 320
    ctl give artifacts:everlasting_beef 1 >/dev/null || fail "cannot give the everlasting beef"
    ctl wait 4
    hold_item artifacts:everlasting_beef
    dmg_before=$(held_damage)
    [ "$dmg_before" = 0 ] || fail "a fresh everlasting_beef already shows damage $dmg_before"
    use_item --hold 2.2
    ctl wait 30
    dmg=$(held_damage)
    echo "ate everlasting_beef: held damage ${dmg}/320, held '$(ctl inventory | jq -rc '.held')'"
    [ "$(ctl inventory | jq -r '.held.item // ""')" = "artifacts:everlasting_beef" ] \
        || fail "eating used the everlasting_beef up: held '$(ctl inventory | jq -rc '.held')'"
    [ "$dmg" = 1 ] \
        || fail "eating everlasting_beef: expected held damage 1/320, got ${dmg}"
    use_item --hold 2.2
    ctl wait 10
    dmg2=$(held_damage)
    echo "second immediate beef use: held damage ${dmg2}/320 (15 s cooldown refuses)"
    [ "$dmg2" = 1 ] \
        || fail "second immediate beef use was not refused by the cooldown: held damage ${dmg2}/320, expected still 1"
    clear_all

    echo "== Eternal Steak breakage: the eat at damage 319 breaks the stack (0.2.5) =="
    # Upstream durability 320: the eat that wears the last point breaks the
    # food. The worn stack is set directly with the damage component (the
    # simplemagnets give precedent); the setup readback at 319 is asserted
    # first so a failed fixture cannot pass as a break. The pre-0.2.5 glue
    # wrote the 320/320 stack back, so this leg failed there.
    ctl wait 320
    give_reply=$(ctl command "give @s artifacts:eternal_steak[minecraft:damage=319] 1" 2>&1) || true
    echo "give worn eternal_steak: $give_reply"
    ctl wait 4
    hold_item artifacts:eternal_steak
    dmg_before=$(held_damage)
    [ "$dmg_before" = 319 ] \
        || fail "setup: expected the worn eternal_steak at damage 319/320, got ${dmg_before} (held '$(ctl inventory | jq -rc '.held')')"
    echo "setup: held eternal_steak at damage ${dmg_before}/320"
    use_item --hold 2.2
    ctl wait 30
    held_now=$(ctl inventory | jq -rc '.held')
    echo "ate worn eternal_steak: held ${held_now}, inventory eternal_steak $(item_count artifacts:eternal_steak)"
    [ "$(ctl inventory | jq -r '.held.item // ""')" = "" ] \
        || fail "the eat at damage 319 did not break the eternal_steak: held '${held_now}'"
    [ "$(item_count artifacts:eternal_steak)" = 0 ] \
        || fail "the broken eternal_steak is still in the inventory after the break"
    clear_all

    echo "== Texture overlay: everlasting beef and eternal steak layer the gold outline over vanilla beef (0.2.62) =="
    # The two icons are the port's own gold outlines (gen_textures.py) layered
    # over Minecraft's item/beef and item/cooked_beef in the item models; the
    # package carries no vanilla texture bytes.  The inventory frame shows both
    # rendered icons; the parsed counts prove both stacks are in the inventory.
    ctl command "item replace entity @s hotbar.0 with artifacts:everlasting_beef 1" >/dev/null
    ctl command "item replace entity @s hotbar.8 with artifacts:eternal_steak 1" >/dev/null
    ctl wait 6
    [ "$(item_count artifacts:everlasting_beef)" = 1 ] \
        || fail "the overlay phase did not place one everlasting_beef in the inventory"
    [ "$(item_count artifacts:eternal_steak)" = 1 ] \
        || fail "the overlay phase did not place one eternal_steak in the inventory"
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 3
    ctl open-inventory >/dev/null 2>&1 || true
    ctl wait 4
    [ "$(ctl screen | jq -r '.screen')" = inventory ] \
        || fail "open-inventory did not open the inventory for the beef/steak texture frame"
    ctl screenshot "$SHOT_DIR/beef-steak-overlay.png" \
        || fail "the beef/steak texture screenshot leg captured no frame (offscreen)"
    echo "screenshot: beef-steak-overlay.png (inventory hotbar.0 everlasting beef and hotbar.8 eternal steak, gold outline over vanilla beef/cooked beef)"
    ctl close >/dev/null 2>&1 || true
    ctl wait 2
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 3
    clear_all

    echo "== Eternal Steak: one everlasting beef, cooked three ways =="
    # The jar's and the 26.3 branch's only recipes (runtime census): furnace
    # 200 ticks, smoker 100, campfire 600; each makes one eternal steak and
    # consumes the beef. SELFTEST inverts the furnace output-id assertion so
    # this leg is the counterfactual (observed id named in the FAIL line).
    cook_leg minecraft:furnace 2 201 -2 200 furnace
    cook_leg minecraft:smoker -2 201 -2 100 smoker
    # Campfire: a right click on its top face takes the held beef (the tiab
    # put_food route); after 600 ticks the finished steak drops as an item
    # entity (or is picked straight up by the player standing beside it).
    ctl command "setblock 0 201 3 minecraft:campfire[lit=true]" >/dev/null
    ctl wait 4
    clear_all
    ctl give artifacts:everlasting_beef 1 >/dev/null || fail "cannot give the everlasting beef"
    ctl wait 4
    ctl command "tp @s -0.5 201 3.5" >/dev/null
    ctl wait 2
    hold_item artifacts:everlasting_beef
    # tiab put_food route (look-at-block up from beside the campfire). Probes
    # that failed for harness reasons, measured: hand-count==0 in creative
    # (creative keeps the held item, vanilla consumeAndReturn — runs
    # 49647707915/49649340960 checked that) and ctl container slots (the pin's
    # BlockEntity::slots() is &[] for Campfire — run 49654891467). So this leg
    # runs in survival, where a placed food leaves the hand, and the final
    # dropped-steak assertion below is the product proof.
    ctl command "gamemode survival" >/dev/null
    ctl wait 3
    for attempt in 1 2 3; do
        echo "campfire attempt $attempt: $(ctl look-at-block 0 201 3 up 2>&1 | cut -c1-200)"
        ctl wait 2
        use_item >/dev/null
        ctl wait 4
        left=$(item_count artifacts:everlasting_beef)
        echo "campfire attempt $attempt: inventory everlasting_beef $left"
        [ "$left" = 0 ] && break
    done
    [ "$left" = 0 ] \
        || fail "the campfire did not take the everlasting_beef from the hand (held: $(ctl inventory | jq -c '.held'))"
    ctl command "gamemode creative" >/dev/null
    ctl wait 3
    ctl wait 650
    dropped=$(ctl entities 6 minecraft:item \
        | jq '[.entities[] | select(.item.item == "artifacts:eternal_steak")] | length')
    inv=$(item_count artifacts:eternal_steak)
    echo "campfire: dropped eternal_steak entities $dropped, inventory eternal_steak $inv after 600 ticks"
    [ "$dropped" -ge 1 ] || [ "$inv" -ge 1 ] \
        || fail "the campfire cooked no eternal_steak: $(ctl entities 6 | jq -c '[.entities[] | select(.kind == "item") | .item]')"
    # Remove the lit campfire: the Warp Drive pearl phase lands the player on
    # this block (measured at 26.4.1: a 210-tick cooldown wait burned to death).
    ctl command "setblock 0 201 3 minecraft:air" >/dev/null 2>&1 || true
    clear_all
fi

echo "== Feral Claws: carried is not worn, the off hand is =="
# The same item, two places. Carried in the main inventory it must change
# nothing (upstream only counts a worn artifact); a right click into the off
# hand must then give the full +30 %. The 0.2.0 package fails the carried half.
clear_all
ctl give artifacts:feral_claws 1 >/dev/null || fail "cannot give the feral claws"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried phase already has something in the off hand: '$(offhand_item)'"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:attack_speed 4.0 0.01 "control: a carried claw is off"
else
    expect_attribute minecraft:attack_speed 4.0 0.01 "merely carried: no bonus"
fi
echo "carried: attack_speed 4.0 (the inventory is not a worn slot)"

hold_item artifacts:feral_claws
use_item
ctl wait 6
offhand=$(offhand_item)
[ "$offhand" = "artifacts:feral_claws" ] \
    || fail "right-click equip left the off hand as '${offhand:-empty}'"
[ "$(offhand_slot)" = 564 ] \
    || fail "ctl inventory reports the off hand as slot '$(offhand_slot)', not 564"
echo "worn: offhand $offhand (slot $(offhand_slot))"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:attack_speed 4.0 0.01 "control: worn claws are off"
elif [ "$SELFTEST" = 1 ]; then
    expect_attribute minecraft:attack_speed 4.0 0.01 "selftest: the claws' bonus is asserted absent (selftest, must fail)"
else
    expect_attribute minecraft:attack_speed 5.2 0.01 "worn: the same claws give +30%"
fi
# A duplicate in the inventory adds nothing: one worn slot per kind.
ctl give artifacts:feral_claws 1 >/dev/null
ctl wait 6
if [ "$MODE" = control ]; then
    expect_attribute minecraft:attack_speed 4.0 0.01 "control: two claws are off"
else
    expect_attribute minecraft:attack_speed 5.2 0.01 "a carried duplicate adds nothing"
fi
clear_all
expect_attribute minecraft:attack_speed 4.0 0.01 "claws taken off"

echo "== Bunny Hoppers: safe fall +10, jump +40%, multiplier unchanged =="
wear artifacts:bunny_hoppers
if [ "$MODE" = control ]; then
    expect_attribute minecraft:safe_fall_distance 3.0 0.01 "control: hoppers are off"
    expect_attribute minecraft:jump_strength 0.42 0.01 "control: hoppers are off"
    expect_attribute minecraft:fall_damage_multiplier 1.0 0.01 "control: hoppers are off"
else
    expect_attribute minecraft:safe_fall_distance 13.0 0.01 "safe fall +10"
    expect_attribute minecraft:jump_strength 0.588 0.01 "jump strength +40%"
    expect_attribute minecraft:fall_damage_multiplier 1.0 0.01 "fall multiplier unchanged"
fi
clear_all
expect_attribute minecraft:safe_fall_distance 3.0 0.01 "hoppers taken off"

echo "== Crystal Heart: max health +10 while worn, nothing while carried =="
# 26.3 ModItems.java:407-412: `.increasesAttribute(Attributes.MAX_HEALTH,
# config.healthBonus)`; ItemConfigs.CrystalHeart.healthBonus defaults to 10
# (:347), ADD_VALUE (ArtifactProperties.java:95). Same worn-slot path as the
# other attributes: only the off hand counts, carried is not worn.
# :362-365: the inner DurabilityCategory(600) with damageWhenHurt 1 is what
# DamageOnHurt.onLivingDamaged hurts the equipped stack by on every accepted
# hit, so a worn heart wears 1/600 per hurt and breaks at 600.
# Survival: a creative player refuses /damage ("Target is invulnerable to the
# given damage type"), so the hurt would neither wear the heart nor prove the
# carried half. The campfire leg uses the same survival switch; creative is
# restored after this phase (run 51041505175 measured the refusal).
clear_all
ctl command "gamemode survival" >/dev/null
ctl wait 3
ctl give artifacts:crystal_heart 1 >/dev/null || fail "cannot give the crystal heart"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried heart phase already has something in the off hand: '$(offhand_item)'"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:max_health 20.0 0.01 "control: a carried heart is off"
else
    expect_attribute minecraft:max_health 20.0 0.01 "merely carried: no bonus"
fi
echo "carried: max_health 20.0 (the inventory is not a worn slot)"
hold_item artifacts:crystal_heart
damage 2 magic
carried=$(ctl inventory | jq -r '.held.damage // 0')
carriedmax=$(ctl inventory | jq -r '.held.max_damage // 0')
echo "carried heart after the magic hit: held damage $carried/$carriedmax"
[ "$carriedmax" = 600 ] \
    || fail "the carried crystal heart's max_damage is $carriedmax, expected 600"
[ "$carried" = 0 ] \
    || fail "a merely carried Crystal Heart wore on the magic hit: damage $carried/600, expected 0"
heal_full
hold_item artifacts:crystal_heart
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:crystal_heart" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the crystal heart"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:max_health 20.0 0.01 "control: worn crystal heart is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_attribute minecraft:max_health 20.0 0.01 "selftest: the crystal heart's bonus is asserted absent (selftest, must fail)"
    damage 2 magic
    heartselftest=$(offhand_damage)
    [ "$heartselftest" = 0 ] \
        || fail "selftest: the crystal heart wear is asserted absent (selftest, must fail): observed damage $heartselftest/600"
else
    expect_attribute minecraft:max_health 30.0 0.01 "worn: the crystal heart gives +10 max health"
    damage 2 magic
    wornheart=$(offhand_damage)
    heartmax=$(offhand_max)
    echo "worn heart after one magic hit: offhand damage $wornheart/$heartmax, offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ "$heartmax" = 600 ] \
        || fail "the worn crystal heart's max_damage is $heartmax, expected 600"
    [ "$wornheart" = 1 ] \
        || fail "expected the worn heart at damage 1/600 after one magic hit, got $wornheart"
    # The visual evidence, in the same leg.
    ctl wait 5
    ctl screenshot "$SHOT_DIR/crystal-heart-wear.png" \
        || fail "the heart wear screenshot leg captured no frame (offscreen)"
    echo "screenshot: crystal-heart-wear.png (the worn heart at damage 1/600)"
fi
# Breakage edge: a heart at damage 599 breaks on its next hurt, and its
# +10 max health goes with it.
if [ "$MODE" != control ]; then
    clear_all
    heal_full
    ctl command "give @s artifacts:crystal_heart[minecraft:damage=599] 1" >/dev/null
    ctl wait 4
    hold_item artifacts:crystal_heart
    [ "$(ctl inventory | jq -r '.held.damage // 0')" = 599 ] \
        || fail "setup: expected held heart at damage 599/600, got $(ctl inventory | jq -rc '.held')"
    use_item
    ctl wait 6
    [ "$(offhand_item)" = "artifacts:crystal_heart" ] \
        || fail "setup: right-click did not wear the 599 heart: off hand '$(offhand_item)'"
    expect_attribute minecraft:max_health 30.0 0.01 "the 599 heart still gives +10 before the last hurt"
    damage 2 magic
    echo "hurt at crystal heart damage 599: offhand '$(ctl inventory | jq -rc '.offhand')'"
    if [ "$SELFTEST" = 1 ]; then
        [ -n "$(offhand_item)" ] \
            || fail "selftest: the heart's break is asserted absent (selftest, must fail): the off hand is empty"
    else
        [ -z "$(offhand_item)" ] \
            || fail "the hurt at damage 599 did not break the crystal heart: offhand '$(offhand_item)' damage $(ctl inventory | jq -r '.offhand.damage // 0')/600"
        expect_attribute minecraft:max_health 20.0 0.01 "the broken heart's +10 max health is gone"
    fi
fi
clear_all
expect_attribute minecraft:max_health 20.0 0.01 "crystal heart taken off"
ctl command "gamemode creative" >/dev/null
ctl wait 3

echo "== Power Glove: attack damage +4 while worn, nothing while carried =="
# 26.3 ModItems.java:468-474: `.increasesAttribute(Attributes.ATTACK_DAMAGE,
# config.attackDamageBonus)`; ItemConfigs.PowerGlove.attackDamageBonus defaults
# to 4 (:783-790), ADD_VALUE (ArtifactProperties.java:95). Same worn-slot path
# as the other attributes: only the off hand counts, carried is not worn.
clear_all
ctl give artifacts:power_glove 1 >/dev/null || fail "cannot give the power glove"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried glove phase already has something in the off hand: '$(offhand_item)'"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:attack_damage 1.0 0.01 "control: a carried glove is off"
else
    expect_attribute minecraft:attack_damage 1.0 0.01 "merely carried: no bonus"
fi
echo "carried: attack_damage 1.0 (the inventory is not a worn slot)"
hold_item artifacts:power_glove
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:power_glove" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the power glove"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:attack_damage 1.0 0.01 "control: worn power glove is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_attribute minecraft:attack_damage 1.0 0.01 "selftest: the power glove's bonus is asserted absent (selftest, must fail)"
else
    expect_attribute minecraft:attack_damage 5.0 0.01 "worn: the power glove gives +4 attack damage"
fi
clear_all
expect_attribute minecraft:attack_damage 1.0 0.01 "power glove taken off"

echo "== Pocket Piston: attack knockback +0.75 while worn, nothing while carried =="
# 26.3 ModItems.java:482-487: `.increasesAttribute(Attributes.ATTACK_KNOCKBACK,
# config.attackKnockbackBonus)`; ItemConfigs.PocketPiston.attackKnockbackBonus
# defaults to 0.75 (:770-778), ADD_VALUE (ArtifactProperties.java:95). Same
# worn-slot path as the other attributes: only the off hand counts, carried is
# not worn. The read is /attribute @s minecraft:attack_knockback get (base 0).
clear_all
ctl give artifacts:pocket_piston 1 >/dev/null || fail "cannot give the pocket piston"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried piston phase already has something in the off hand: '$(offhand_item)'"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:attack_knockback 0.0 0.01 "control: a carried piston is off"
else
    expect_attribute minecraft:attack_knockback 0.0 0.01 "merely carried: no bonus"
fi
echo "carried: attack_knockback 0.0 (the inventory is not a worn slot)"
hold_item artifacts:pocket_piston
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:pocket_piston" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the pocket piston"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:attack_knockback 0.0 0.01 "control: worn pocket piston is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_attribute minecraft:attack_knockback 0.0 0.01 "selftest: the pocket piston's bonus is asserted absent (selftest, must fail)"
else
    expect_attribute minecraft:attack_knockback 0.75 0.01 "worn: the pocket piston gives +0.75 attack knockback"
fi
clear_all
expect_attribute minecraft:attack_knockback 0.0 0.01 "pocket piston taken off"

echo "== Steadfast Spikes: knockback resistance +1 while worn, nothing while carried =="
# 26.3 ModItems.java:622-627: `.increasesAttribute(Attributes.KNOCKBACK_RESISTANCE,
# config.knockbackResistance)`; ItemConfigs.SteadfastSpikes.knockbackResistance
# defaults to 1.0 (:963-977), ADD_VALUE (ArtifactProperties.java:95). Same worn-slot
# path as the other attributes: only the off hand counts, carried is not worn. The
# read is /attribute @s minecraft:knockback_resistance get (base 0). Its second
# attribute, ModAttributes.SLIP_RESISTANCE, is the mod's own and the pin registers
# no mod attributes, so it is not carried (recorded in notes.md).
clear_all
ctl give artifacts:steadfast_spikes 1 >/dev/null || fail "cannot give the steadfast spikes"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried spikes phase already has something in the off hand: '$(offhand_item)'"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:knockback_resistance 0.0 0.01 "control: a carried spikes is off"
else
    expect_attribute minecraft:knockback_resistance 0.0 0.01 "merely carried: no bonus"
fi
echo "carried: knockback_resistance 0.0 (the inventory is not a worn slot)"
hold_item artifacts:steadfast_spikes
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:steadfast_spikes" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the steadfast spikes"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:knockback_resistance 0.0 0.01 "control: worn steadfast spikes are off"
elif [ "$SELFTEST" = 1 ]; then
    expect_attribute minecraft:knockback_resistance 0.0 0.01 "selftest: the steadfast spikes' bonus is asserted absent (selftest, must fail)"
else
    expect_attribute minecraft:knockback_resistance 1.0 0.01 "worn: the steadfast spikes give +1 knockback resistance"
fi
clear_all
expect_attribute minecraft:knockback_resistance 0.0 0.01 "steadfast spikes taken off"

echo "== Digging Claws: block break speed +30% while worn, nothing while carried =="
# 26.3 ModItems.java:452-460: `.modifiesAttributeBase(Attributes.BLOCK_BREAK_SPEED,
# config.blockBreakSpeedBonus)`; ItemConfigs.DiggingClaws.blockBreakSpeedBonus
# defaults to 0.30 (:369-404), and modifiesAttributeBase is ADD_MULTIPLIED_BASE
# (ArtifactProperties.java:99-101). Same worn-slot path as the other attributes:
# only the off hand counts, carried is not worn. The read is
# /attribute @s minecraft:block_break_speed get (base 1.0 -> 1.3 worn).
# Its tool-tier upgrade component and its wear are not carried (recorded in notes.md).
clear_all
ctl give artifacts:digging_claws 1 >/dev/null || fail "cannot give the digging claws"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried claws phase already has something in the off hand: '$(offhand_item)'"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:block_break_speed 1.0 0.01 "control: carried digging claws are off"
else
    expect_attribute minecraft:block_break_speed 1.0 0.01 "merely carried: no bonus"
fi
echo "carried: block_break_speed 1.0 (the inventory is not a worn slot)"
hold_item artifacts:digging_claws
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:digging_claws" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the digging claws"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:block_break_speed 1.0 0.01 "control: worn digging claws are off"
elif [ "$SELFTEST" = 1 ]; then
    expect_attribute minecraft:block_break_speed 1.0 0.01 "selftest: the digging claws' bonus is asserted absent (selftest, must fail)"
else
    expect_attribute minecraft:block_break_speed 1.3 0.01 "worn: the digging claws give +30% block break speed"
fi
clear_all
expect_attribute minecraft:block_break_speed 1.0 0.01 "digging claws taken off"

echo "== Cloud in a Bottle: safe fall +3 while worn, nothing while carried =="
# 26.3 ModItems.java:350-362: `.increasesAttribute(Attributes.SAFE_FALL_DISTANCE,
# config.safeFallDistanceBonus)`; ItemConfigs.CloudInABottle.safeFallDistanceBonus
# defaults to 3 (:277-279), ADD_VALUE (ArtifactProperties.java:95-97). Base safe
# fall is 3, so worn is 6. The double-jump component is a separate behaviour,
# not carried (recorded in notes.md).
clear_all
ctl give artifacts:cloud_in_a_bottle 1 >/dev/null || fail "cannot give the cloud in a bottle"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried cloud phase already has something in the off hand: '$(offhand_item)'"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:safe_fall_distance 3.0 0.01 "control: carried cloud is off"
else
    expect_attribute minecraft:safe_fall_distance 3.0 0.01 "merely carried: no bonus"
fi
echo "carried: safe_fall_distance 3.0 (the inventory is not a worn slot)"
hold_item artifacts:cloud_in_a_bottle
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:cloud_in_a_bottle" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the cloud in a bottle"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:safe_fall_distance 3.0 0.01 "control: worn cloud is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_attribute minecraft:safe_fall_distance 3.0 0.01 "selftest: the cloud in a bottle's bonus is asserted absent (selftest, must fail)"
else
    expect_attribute minecraft:safe_fall_distance 6.0 0.01 "worn: the cloud in a bottle gives +3 safe fall distance"
fi
clear_all
expect_attribute minecraft:safe_fall_distance 3.0 0.01 "cloud in a bottle taken off"

echo "== Charm of Shrinking: scale -50% while worn, nothing while carried =="
# 26.3 ModItems.java:340-348: `.modifiesAttributeTotal(Attributes.SCALE,
# config.scaleModifier)`; ItemConfigs.CharmOfShrinking.scaleModifier defaults
# to -0.50 (:194-208), and modifiesAttributeTotal is ADD_MULTIPLIED_TOTAL
# (ArtifactProperties.java:103-104). Base scale is 1, so worn is 0.5.
# Its toggle key and durability are a separate behaviour, not carried
# (recorded in notes.md).
clear_all
ctl give artifacts:charm_of_shrinking 1 >/dev/null || fail "cannot give the charm of shrinking"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried charm phase already has something in the off hand: '$(offhand_item)'"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:scale 1.0 0.01 "control: carried charm is off"
else
    expect_attribute minecraft:scale 1.0 0.01 "merely carried: no bonus"
fi
echo "carried: scale 1.0 (the inventory is not a worn slot)"
hold_item artifacts:charm_of_shrinking
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:charm_of_shrinking" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the charm of shrinking"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:scale 1.0 0.01 "control: worn charm is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_attribute minecraft:scale 1.0 0.01 "selftest: the charm of shrinking's bonus is asserted absent (selftest, must fail)"
else
    expect_attribute minecraft:scale 0.5 0.01 "worn: the charm of shrinking halves the wearer's scale"
fi
clear_all
expect_attribute minecraft:scale 1.0 0.01 "charm of shrinking taken off"

echo "== Charm of Sinking: oxygen bonus +1.5 while worn, nothing while carried =="
# 26.3 ModItems.java:321-338: `.addAttributeModifier(Attributes.OXYGEN_BONUS,
# config.oxygenBonus, AttributeModifier.Operation.ADD_VALUE, config.enabled, true)`;
# ItemConfigs.CharmOfSinking.oxygenBonus defaults to 1.5 (:222-224). The
# attribute's base is 0.0 at the pin, so worn is 1.5. Its sinking, underwater
# fall immunity, toggle key and durability are separate behaviours, not
# carried (recorded in notes.md).
clear_all
ctl give artifacts:charm_of_sinking 1 >/dev/null || fail "cannot give the charm of sinking"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried charm of sinking phase already has something in the off hand: '$(offhand_item)'"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:oxygen_bonus 0.0 0.01 "control: carried charm of sinking is off"
else
    expect_attribute minecraft:oxygen_bonus 0.0 0.01 "merely carried: no bonus"
fi
echo "carried: oxygen_bonus 0.0 (the inventory is not a worn slot)"
hold_item artifacts:charm_of_sinking
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:charm_of_sinking" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the charm of sinking"
if [ "$MODE" = control ]; then
    expect_attribute minecraft:oxygen_bonus 0.0 0.01 "control: worn charm of sinking is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_attribute minecraft:oxygen_bonus 0.0 0.01 "selftest: the charm of sinking's bonus is asserted absent (selftest, must fail)"
else
    expect_attribute minecraft:oxygen_bonus 1.5 0.01 "worn: the charm of sinking gives +1.5 oxygen bonus"
fi
clear_all
expect_attribute minecraft:oxygen_bonus 0.0 0.01 "charm of sinking taken off"

echo "== Night Vision Goggles: night vision while worn, nothing while carried =="
# 26.3 ModItems.java:178-185: `.mobEffect(MobEffects.NIGHT_VISION,
# Value.of(1), Value.of(10), () -> EntityCondition.ALWAYS)`. MobEffectProvider
# gives amplifier level-1 = 0 and duration 10 s -> 219 ticks, particles off,
# icon on; read through ctl effects (the player's active effects). Its toggle
# key, toggle-based wear (900 at 0.1/s) and reduced-night-vision strength are
# separate behaviours, not carried (recorded in notes.md).
# The read route itself: a vanilla-given effect is visible to the same read,
# so the assertions below can only fail on the artifact's own behaviour.
ctl effect night_vision 5 >/dev/null || fail "cannot give the vanilla night vision control"
ctl wait 2
expect_effect night_vision 0 "vanilla control: ctl effect is readable"
ctl effect clear >/dev/null
ctl wait 2
expect_no_effect night_vision "vanilla control cleared"
clear_all
ctl give artifacts:night_vision_goggles 1 >/dev/null || fail "cannot give the night vision goggles"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried goggles phase already has something in the off hand: '$(offhand_item)'"
if [ "$MODE" = control ]; then
    expect_no_effect night_vision "control: carried goggles are off"
else
    expect_no_effect night_vision "merely carried: no effect"
fi
echo "carried: no night vision (the inventory is not a worn slot)"
hold_item artifacts:night_vision_goggles
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:night_vision_goggles" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the night vision goggles"
if [ "$MODE" = control ]; then
    expect_no_effect night_vision "control: worn goggles are off"
elif [ "$SELFTEST" = 1 ]; then
    expect_no_effect night_vision "selftest: the night vision goggles' effect is asserted absent (selftest, must fail)"
else
    expect_effect night_vision 0 "worn: the night vision goggles grant night vision"
fi
clear_all
expect_no_effect night_vision "night vision goggles taken off"

echo "== Scarf of Invisibility: invisibility while worn, nothing while carried =="
# 26.3 ModItems.java:224-231: `.mobEffect(MobEffects.INVISIBILITY,
# Value.of(1), Value.of(10), () -> config.enabled.get() ? ALWAYS : NEVER)`.
# MobEffectProvider gives amplifier level-1 = 0 and duration 10 s -> 219 ticks,
# particles off, icon on; read through ctl effects (the player's active
# effects). Its toggle key, toggle-based wear (1800 at 0.1/s), the
# hide-when-invisible/hide-particles components are separate behaviours, not
# carried (recorded in notes.md).
# The read route itself: a vanilla-given effect is visible to the same read,
# so the assertions below can only fail on the artifact's own behaviour.
ctl effect invisibility 5 >/dev/null || fail "cannot give the vanilla invisibility control"
ctl wait 2
expect_effect invisibility 0 "vanilla control: ctl effect is readable"
ctl effect clear >/dev/null
ctl wait 2
expect_no_effect invisibility "vanilla control cleared"
clear_all
ctl give artifacts:scarf_of_invisibility 1 >/dev/null || fail "cannot give the scarf of invisibility"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried scarf phase already has something in the off hand: '$(offhand_item)'"
if [ "$MODE" = control ]; then
    expect_no_effect invisibility "control: carried scarf is off"
else
    expect_no_effect invisibility "merely carried: no effect"
fi
echo "carried: no invisibility (the inventory is not a worn slot)"
hold_item artifacts:scarf_of_invisibility
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:scarf_of_invisibility" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the scarf of invisibility"
if [ "$MODE" = control ]; then
    expect_no_effect invisibility "control: worn scarf is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_no_effect invisibility "selftest: the scarf of invisibility's effect is asserted absent (selftest, must fail)"
else
    expect_effect invisibility 0 "worn: the scarf of invisibility grants invisibility"
fi
clear_all
expect_no_effect invisibility "scarf of invisibility taken off"

echo "== Snorkel: water breathing while worn and air replenishing, nothing while carried =="
# 26.3 ModItems.java:165-176: `.mobEffect(MobEffects.WATER_BREATHING,
# Value.of(1), config.waterBreathingDuration,
# () -> config.isInfinite.get() ? EntityCondition.ALWAYS
#     : EntityCondition.REPLENISHING_AIR)` plus damageOverTime while losing
# air. MobEffectProvider gives amplifier level-1 = 0 and 30 s -> 619 ticks,
# particles off, icon on; read through ctl effects (the player's active
# effects). REPLENISHING_AIR is upstream's canBreathe (not under water), so
# the effect refreshes at the surface and ticks down while diving. Its wear
# (900 at 0.2/s under water) is a separate behaviour, not carried (notes).
# The read route itself: a vanilla-given effect is visible to the same read,
# so the assertions below can only fail on the artifact's own behaviour.
ctl effect water_breathing 5 >/dev/null || fail "cannot give the vanilla water breathing control"
ctl wait 2
expect_effect water_breathing 0 "vanilla control: ctl effect is readable"
ctl effect clear >/dev/null
ctl wait 2
expect_no_effect water_breathing "vanilla control cleared"
clear_all
ctl give artifacts:snorkel 1 >/dev/null || fail "cannot give the snorkel"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried snorkel phase already has something in the off hand: '$(offhand_item)'"
if [ "$MODE" = control ]; then
    expect_no_effect water_breathing "control: carried snorkel is off"
else
    expect_no_effect water_breathing "merely carried: no effect"
fi
echo "carried: no water breathing (the inventory is not a worn slot)"
hold_item artifacts:snorkel
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:snorkel" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the snorkel"
if [ "$MODE" = control ]; then
    expect_no_effect water_breathing "control: worn snorkel is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_no_effect water_breathing "selftest: the snorkel's effect is asserted absent (selftest, must fail)"
else
    expect_effect water_breathing 0 "worn: the snorkel grants water breathing"
    surface_duration=$(effect_duration water_breathing)
    [ "${surface_duration:-0}" -ge 600 ] \
        || fail "the worn snorkel's effect is not at its full 619 ticks: '${surface_duration}'"
    # Dive into an enclosed water pocket: the eye is under water, so
    # REPLENISHING_AIR is false and the effect is not refreshed. It must also
    # not be withdrawn: the unequip rule runs on unequip, not on a false condition.
    ctl command "fill 19 201 19 23 207 23 minecraft:stone" >/dev/null \
        || fail "cannot build the dive cell"
    ctl command "fill 21 202 21 21 204 21 minecraft:water" >/dev/null \
        || fail "cannot fill the dive cell"
    ctl command "tp @s 21.5 202 21.5" >/dev/null
    ctl wait 5
    underwater_duration=$(effect_duration water_breathing)
    echo "under water: water breathing duration '${underwater_duration}'t (surface ${surface_duration}t)"
    [ -n "$underwater_duration" ] \
        || fail "the effect was removed under water: the unequip rule must not run on a false condition"
    [ "$underwater_duration" -lt "$surface_duration" ] \
        || fail "the effect was refreshed under water: $underwater_duration >= $surface_duration"
    # Surface again: the condition holds and the refresh resets the duration.
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 3
    resurfaced_duration=$(effect_duration water_breathing)
    echo "resurfaced: water breathing duration '${resurfaced_duration}'t"
    [ "${resurfaced_duration:-0}" -ge 600 ] \
        || fail "the effect was not refreshed at the surface: '${resurfaced_duration}'"
fi
clear_all
expect_no_effect water_breathing "snorkel taken off"

echo "== Antidote Vessel: caps negative effect durations while worn, nothing while carried =="
# 26.3 ModItems.java:384-392 + ItemConfigs.java:111-127: CureEffects is worn
# with enabled true and maxEffectDuration 5 s. CureEffects.Ticker.wornTick
# caps every active effect in #artifacts:antidote_vessel_cancellable whose
# duration is over maxEffectDuration*20 (100 ticks) and finite, keeping its
# amplifier and flags; the tag is the jar's nine-effect mob_effect tag. Read
# through ctl effects (duration), with a non-cancellable effect as the tag
# differential. Its wear (TriggerBasedDurabilityCategory(100)) and 2 s
# cooldown are wear-side behaviours, not carried (notes deviation 3).
ctl effect clear >/dev/null 2>&1 || true
ctl wait 2
ctl effect slowness 10 >/dev/null || fail "cannot give the vanilla slowness control"
ctl wait 2
expect_effect slowness 0 "vanilla control: ctl effect is readable"
ctl effect clear >/dev/null
ctl wait 2
expect_no_effect slowness "vanilla control cleared"
clear_all
ctl give artifacts:antidote_vessel 1 >/dev/null || fail "cannot give the antidote vessel"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried antidote vessel phase already has something in the off hand: '$(offhand_item)'"
ctl effect slowness 10 >/dev/null
ctl wait 2
carried_duration=$(effect_duration slowness)
[ "${carried_duration:-0}" -ge 190 ] \
    || fail "merely carried: the slowness duration is already short: '${carried_duration}'t"
echo "carried: slowness ${carried_duration}t (the inventory is not a worn slot)"
ctl effect clear >/dev/null
hold_item artifacts:antidote_vessel
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:antidote_vessel" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the antidote vessel"
ctl effect slowness 10 >/dev/null
ctl wait 2
worn_duration=$(effect_duration slowness)
if [ "$MODE" = control ]; then
    [ "${worn_duration:-0}" -ge 190 ] \
        || fail "control: the disabled vessel still capped slowness: '${worn_duration}'t"
    echo "control: slowness ${worn_duration}t (the vessel is off)"
elif [ "$SELFTEST" = 1 ]; then
    [ "${worn_duration:-0}" -le 100 ] \
        && fail "selftest: the capped duration is asserted absent (selftest, must fail): observed ${worn_duration}t"
    echo "selftest: slowness was not capped (${worn_duration}t)"
else
    [ "${worn_duration:-999}" -le 100 ] \
        || fail "worn: the antidote vessel did not cap slowness: '${worn_duration}'t"
    echo "worn: slowness capped to ${worn_duration}t (carried ${carried_duration}t)"
    # The tag filter: resistance is not in the cancellable tag, so it stays long.
    ctl effect resistance 10 >/dev/null
    ctl wait 2
    resistance_duration=$(effect_duration resistance)
    [ "${resistance_duration:-0}" -ge 190 ] \
        || fail "worn: a non-cancellable effect was shortened: resistance '${resistance_duration}'t"
    echo "worn: resistance ${resistance_duration}t (not in the cancellable tag, untouched)"
fi
ctl effect clear >/dev/null
clear_all
ctl effect slowness 10 >/dev/null
ctl wait 2
after_duration=$(effect_duration slowness)
[ "${after_duration:-0}" -ge 190 ] \
    || fail "taken off: the slowness is still capped: '${after_duration}'t"
echo "taken off: slowness ${after_duration}t (no cap without the vessel)"
ctl effect clear >/dev/null

echo "== survival: lightning and fall hits =="
ctl command "gamerule natural_health_regeneration false" >/dev/null
ctl command "gamerule spawn_mobs false" >/dev/null
ctl command "difficulty normal" >/dev/null
ctl command "gamemode survival" >/dev/null
ctl command "kill @e[type=minecraft:enderman]" >/dev/null 2>&1 || true
ctl wait 5
heal_full

echo "== Shock Pendant: a lightning hit =="
expect_health 20 "survival baseline"
damage 5 lightning_bolt
if [ "$MODE" = control ]; then
    expect_health 15 "control: lightning hurts (pendant off)"
else
    expect_health 15 "no pendant: lightning hurts"
fi
heal_full
wear artifacts:shock_pendant
expect_health 20 "full health with the pendant worn"
damage 5 lightning_bolt
if [ "$MODE" = control ]; then
    expect_health 15 "control: lightning still hurts with the pendant off"
else
    expect_health 20 "the worn pendant cancels lightning"
    # Upstream audit (0.2.6): the cancel is DamageImmunity ALWAYS
    # (ModItems.java:286-292) with no cooldown; the 2 s ItemConfigs cooldown
    # gates the retaliation strike, not the cancel. A second hit landing
    # ~22 ticks later (inside any 2 s window) is therefore cancelled too.
    damage 5 lightning_bolt
    expect_health 20 "the worn pendant cancels a second immediate lightning hit (no cancel cooldown)"
fi
heal_full
damage 5 fall
if [ "$MODE" = control ]; then
    expect_health 15 "control: a fall hit hurts"
else
    expect_health 15 "the pendant does not cancel a fall hit"
fi
heal_full
clear_all
damage 5 lightning_bolt
expect_health 15 "lightning hurts after the pendant is taken off"

echo "== Obsidian Skull: fire resistance after a fire hit, 60 s hurt cooldown =="
# 26.3 ModItems.java:363-382 + ItemConfigs.java:703-713: a hit in
# #minecraft:is_fire while worn applies FIRE_RESISTANCE (level 1 ->
# amplifier 0) for fireResistanceDuration (30 s -> 619 ticks,
# MobEffectProvider.getDuration = duration*20+19) and starts the 60 s item
# cooldown; a hit outside the tag does neither. Read through ctl effects.
ctl effect clear >/dev/null 2>&1 || true
ctl wait 2
ctl effect fire_resistance 5 >/dev/null || fail "cannot give the vanilla fire resistance control"
ctl wait 2
expect_effect fire_resistance 0 "vanilla control: ctl effect is readable"
ctl effect clear >/dev/null
ctl wait 2
expect_no_effect fire_resistance "vanilla control cleared"
clear_all
heal_full
ctl give artifacts:obsidian_skull 1 >/dev/null || fail "cannot give the obsidian skull"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried skull phase already has something in the off hand: '$(offhand_item)'"
hold_item artifacts:obsidian_skull
damage 2 on_fire
if [ "$MODE" = control ]; then
    expect_no_effect fire_resistance "control: carried skull is off"
else
    expect_no_effect fire_resistance "merely carried: no effect"
fi
# A carried (held) skull is not worn: no wear on its stack
# (DamageOnHurt.onLivingDamaged wears the equipped stack only).
skcarried=$(ctl inventory | jq -r '.held.damage // 0')
skcarriedmax=$(ctl inventory | jq -r '.held.max_damage // 0')
echo "carried skull after the fire hit: held damage $skcarried/$skcarriedmax"
[ "$skcarriedmax" = 60 ] \
    || fail "the carried obsidian skull's max_damage is $skcarriedmax, expected 60"
[ "$skcarried" = 0 ] \
    || fail "a merely carried Obsidian Skull wore on the fire hit: damage $skcarried/60, expected 0"
heal_full
hold_item artifacts:obsidian_skull
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:obsidian_skull" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the skull"
damage 2 magic
if [ "$MODE" = control ]; then
    expect_no_effect fire_resistance "control: worn skull is off (non-fire hit)"
else
    expect_no_effect fire_resistance "a non-fire hit does not grant fire resistance"
fi
damage 2 on_fire
if [ "$MODE" = control ]; then
    expect_no_effect fire_resistance "control: worn skull is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_no_effect fire_resistance "selftest: the skull's fire resistance is asserted absent (selftest, must fail)"
    skselftest=$(offhand_damage)
    [ "$skselftest" = 0 ] \
        || fail "selftest: the skull wear is asserted absent (selftest, must fail): observed damage $skselftest/60"
else
    expect_effect fire_resistance 0 "worn: the skull grants fire resistance after a fire hit"
    skull_duration=$(effect_duration fire_resistance)
    [ "${skull_duration:-0}" -ge 500 ] && [ "${skull_duration:-0}" -le 619 ] \
        || fail "the worn skull's fire resistance is not at ~619 ticks: '${skull_duration}'"
    echo "worn: fire resistance ${skull_duration}t (619 at grant)"
    # The wear: TriggerBasedDurabilityCategory(60), one point per fire hit
    # (DamageOnHurt.onLivingDamaged calls hurtAndBreak(itemDamage)).
    skworn=$(offhand_damage)
    skmax=$(offhand_max)
    echo "worn skull after one fire hit: offhand damage $skworn/$skmax, offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ "$skmax" = 60 ] \
        || fail "the worn obsidian skull's max_damage is $skmax, expected 60"
    [ "$skworn" = 1 ] \
        || fail "expected the worn skull at damage 1/60 after one fire hit, got $skworn"
    # The visual evidence, in the same leg.
    ctl wait 5
    ctl screenshot "$SHOT_DIR/obsidian-skull-wear.png" \
        || fail "the skull wear screenshot leg captured no frame (offscreen)"
    echo "screenshot: obsidian-skull-wear.png (the worn skull at damage 1/60)"
fi
if [ "$MODE" != control ] && [ "$SELFTEST" != 1 ]; then
    # The 60 s hurt cooldown: the pin's use path skips an item on cooldown,
    # so a right click cannot equip the skull while it ticks; the retry
    # after the wait proves the readback is not vacuous.
    ctl command "clear @s" >/dev/null
    ctl wait 4
    ctl give artifacts:obsidian_skull 1 >/dev/null || fail "cannot give the skull for the cooldown leg"
    ctl wait 4
    hold_item artifacts:obsidian_skull
    use_item
    ctl wait 6
    [ -z "$(offhand_item)" ] \
        || fail "the skull equipped while its 60 s hurt cooldown was active"
    echo "hurt cooldown: right click did not equip the skull (on cooldown)"
    ctl wait 1210
    hold_item artifacts:obsidian_skull
    use_item
    ctl wait 6
    [ "$(offhand_item)" = "artifacts:obsidian_skull" ] \
        || fail "the skull did not equip after the 60 s hurt cooldown"
    echo "hurt cooldown over: right click equipped the skull"
fi
# Breakage edge: a skull at damage 59 breaks on its next activation.
# The cooldown leg above waited out the worn hit's 60 s cooldown; the
# control (disabled) leg has no activation, so it skips the edge.
if [ "$MODE" != control ]; then
    clear_all
    ctl command "give @s artifacts:obsidian_skull[minecraft:damage=59] 1" >/dev/null
    ctl wait 4
    hold_item artifacts:obsidian_skull
    [ "$(ctl inventory | jq -r '.held.damage // 0')" = 59 ] \
        || fail "setup: expected held skull at damage 59/60, got $(ctl inventory | jq -rc '.held')"
    use_item
    ctl wait 6
    [ "$(offhand_item)" = "artifacts:obsidian_skull" ] \
        || fail "setup: right-click did not wear the 59 skull: off hand '$(offhand_item)'"
    damage 2 on_fire
    echo "activation at skull damage 59: offhand '$(ctl inventory | jq -rc '.offhand')'"
    if [ "$SELFTEST" = 1 ]; then
        [ -n "$(offhand_item)" ] \
            || fail "selftest: the skull's break is asserted absent (selftest, must fail): the off hand is empty"
    else
        [ -z "$(offhand_item)" ] \
            || fail "the activation at damage 59 did not break the skull: offhand '$(offhand_item)' damage $(ctl inventory | jq -r '.offhand.damage // 0')/60"
    fi
fi
ctl effect clear >/dev/null 2>&1 || true
clear_all

echo "== Panic Necklace: speed after any damage, 2 s hurt cooldown =="
# 26.3 ModItems.java:253-266 + ItemConfigs.java:725-744: any damage while
# worn applies SPEED (speedLevel 1 -> amplifier 0) for speedDuration
# (8 s -> 179 ticks, MobEffectProvider.getDuration = duration*20+19) and
# starts the 2 s item cooldown (PostDamageCooldown, cooldown*20 = 40 ticks).
# There is no damage-type filter, so a magic hit is enough. Read through
# ctl effects; the cooldown through the right-click equip readback (the
# pin's use path skips an item on cooldown).
ctl effect clear >/dev/null 2>&1 || true
ctl wait 2
ctl effect speed 5 >/dev/null || fail "cannot give the vanilla speed control"
ctl wait 2
expect_effect speed 0 "vanilla control: ctl effect is readable"
ctl effect clear >/dev/null
ctl wait 2
expect_no_effect speed "vanilla control cleared"
clear_all
heal_full
ctl give artifacts:panic_necklace 1 >/dev/null || fail "cannot give the panic necklace"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried necklace phase already has something in the off hand: '$(offhand_item)'"
hold_item artifacts:panic_necklace
damage 2 magic
if [ "$MODE" = control ]; then
    expect_no_effect speed "control: carried necklace is off"
else
    expect_no_effect speed "merely carried: no effect"
fi
# A carried (held) necklace is not worn: no wear on its stack
# (DamageOnHurt.onLivingDamaged wears the equipped stack only).
pancarried=$(ctl inventory | jq -r '.held.damage // 0')
pancarriedmax=$(ctl inventory | jq -r '.held.max_damage // 0')
echo "carried necklace after the magic hit: held damage $pancarried/$pancarriedmax"
[ "$pancarriedmax" = 500 ] \
    || fail "the carried panic necklace's max_damage is $pancarriedmax, expected 500"
[ "$pancarried" = 0 ] \
    || fail "a merely carried Panic Necklace wore on the magic hit: damage $pancarried/500, expected 0"
heal_full
hold_item artifacts:panic_necklace
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:panic_necklace" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the necklace"
damage 2 magic
if [ "$MODE" = control ]; then
    expect_no_effect speed "control: worn necklace is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_no_effect speed "selftest: the necklace's speed is asserted absent (selftest, must fail)"
    panselftest=$(offhand_damage)
    [ "$panselftest" = 0 ] \
        || fail "selftest: the necklace wear is asserted absent (selftest, must fail): observed damage $panselftest/500"
else
    expect_effect speed 0 "worn: the necklace grants speed after a magic hit"
    panic_duration=$(effect_duration speed)
    [ "${panic_duration:-0}" -ge 120 ] && [ "${panic_duration:-0}" -le 179 ] \
        || fail "the worn necklace's speed is not at ~179 ticks: '${panic_duration}'"
    echo "worn: speed ${panic_duration}t (179 at grant)"
    # The wear: TriggerBasedDurabilityCategory(500), one point per hit
    # (DamageOnHurt.onLivingDamaged calls hurtAndBreak(itemDamage)).
    panworn=$(offhand_damage)
    panmax=$(offhand_max)
    echo "worn necklace after one magic hit: offhand damage $panworn/$panmax, offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ "$panmax" = 500 ] \
        || fail "the worn panic necklace's max_damage is $panmax, expected 500"
    [ "$panworn" = 1 ] \
        || fail "expected the worn necklace at damage 1/500 after one magic hit, got $panworn"
    # The visual evidence, in the same leg.
    ctl wait 5
    ctl screenshot "$SHOT_DIR/panic-necklace-wear.png" \
        || fail "the necklace wear screenshot leg captured no frame (offscreen)"
    echo "screenshot: panic-necklace-wear.png (the worn necklace at damage 1/500)"
fi
if [ "$MODE" != control ] && [ "$SELFTEST" != 1 ]; then
    # The 2 s hurt cooldown, timed tight on purpose: a second necklace is held
    # in the main hand, a fresh hit is dealt inline (no 22-tick helper wait),
    # and only the worn off-hand stack is removed, so the right click comes
    # ~35 ticks before the 40-tick cooldown ends. Then the retry after the
    # wait proves the readback is not vacuous.
    ctl wait 50
    ctl give artifacts:panic_necklace 1 >/dev/null || fail "cannot give the necklace for the cooldown leg"
    ctl wait 2
    hold_item artifacts:panic_necklace
    ctl command "damage @s 2 minecraft:magic" >/dev/null 2>&1 || true
    ctl wait 2
    ctl command "item replace entity @s weapon.offhand with minecraft:air" >/dev/null \
        || fail "cannot empty the off hand for the cooldown leg"
    use_item
    ctl wait 2
    [ -z "$(offhand_item)" ] \
        || fail "the necklace equipped while its 2 s hurt cooldown was active"
    echo "hurt cooldown: right click did not equip the necklace (on cooldown)"
    ctl wait 46
    hold_item artifacts:panic_necklace
    use_item
    ctl wait 6
    [ "$(offhand_item)" = "artifacts:panic_necklace" ] \
        || fail "the necklace did not equip after the 2 s hurt cooldown"
    echo "hurt cooldown over: right click equipped the necklace"
fi
# Breakage edge: a necklace at damage 499 breaks on its next activation.
if [ "$MODE" != control ]; then
    clear_all
    ctl command "give @s artifacts:panic_necklace[minecraft:damage=499] 1" >/dev/null
    ctl wait 4
    hold_item artifacts:panic_necklace
    [ "$(ctl inventory | jq -r '.held.damage // 0')" = 499 ] \
        || fail "setup: expected held necklace at damage 499/500, got $(ctl inventory | jq -rc '.held')"
    use_item
    ctl wait 6
    [ "$(offhand_item)" = "artifacts:panic_necklace" ] \
        || fail "setup: right-click did not wear the 499 necklace: off hand '$(offhand_item)'"
    damage 2 magic
    echo "activation at necklace damage 499: offhand '$(ctl inventory | jq -rc '.offhand')'"
    if [ "$SELFTEST" = 1 ]; then
        [ -n "$(offhand_item)" ] \
            || fail "selftest: the necklace's break is asserted absent (selftest, must fail): the off hand is empty"
    else
        [ -z "$(offhand_item)" ] \
            || fail "the activation at damage 499 did not break the necklace: offhand '$(offhand_item)' damage $(ctl inventory | jq -r '.offhand.damage // 0')/500"
    fi
fi
ctl effect clear >/dev/null 2>&1 || true
clear_all

echo "== Flame Pendant: the attacker is ignited and the wearer gets fire resistance =="
# 26.3 ModItems.java:294-306 + ItemConfigs.java:517-545: on a hurt from a
# living attacker while worn, a strikeChance roll ignites the attacker for
# fireDuration seconds and (grantFireResistance) gives the wearer
# FIRE_RESISTANCE amplifier 0 for fireDuration*20 ticks (FireEffect builds
# its own MobEffectInstance, no +19); the item goes on its cooldown only
# when the effect applied. Read through ctl effects; the attacker's Fire NBT
# is the ignite read; a fire-immune attacker is the guard's differential.
ctl effect clear >/dev/null 2>&1 || true
ctl wait 2
ctl effect fire_resistance 5 >/dev/null || fail "cannot give the vanilla fire resistance control"
ctl wait 2
expect_effect fire_resistance 0 "vanilla control: ctl effect is readable"
ctl effect clear >/dev/null
ctl wait 2
expect_no_effect fire_resistance "vanilla control cleared"
clear_all
heal_full
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null 2>&1 || true
ctl command "summon minecraft:iron_golem 2.5 201 0.5 {NoAI:1b}" >/dev/null
ctl wait 5
golem=$(ctl entities 6 iron_golem 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:iron_golem") | .id] | first // empty')
[ -n "$golem" ] || fail "no golem at the summon point for the flame pendant leg"
ctl give artifacts:flame_pendant 1 >/dev/null || fail "cannot give the flame pendant"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried pendant phase already has something in the off hand: '$(offhand_item)'"
hold_item artifacts:flame_pendant
ctl command "tp @s 0.5 201 0.5" >/dev/null
damage_by 2 mob_attack "@e[type=minecraft:iron_golem,limit=1]"
if [ "$MODE" = control ]; then
    expect_no_effect fire_resistance "control: carried pendant is off"
else
    expect_no_effect fire_resistance "merely carried: no effect"
fi
# A carried (held) pendant is not worn: no wear on its stack
# (RetaliationEffect.onLivingHurt wears the equipped stack only).
flcarried=$(ctl inventory | jq -r '.held.damage // 0')
flcarriedmax=$(ctl inventory | jq -r '.held.max_damage // 0')
echo "carried pendant after the golem hit: held damage $flcarried/$flcarriedmax"
[ "$flcarriedmax" = 120 ] \
    || fail "the carried flame pendant's max_damage is $flcarriedmax, expected 120"
[ "$flcarried" = 0 ] \
    || fail "a merely carried Flame Pendant wore on the golem hit: damage $flcarried/120, expected 0"
heal_full
hold_item artifacts:flame_pendant
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:flame_pendant" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the flame pendant"
ctl command "summon minecraft:blaze 3.5 201 0.5 {NoAI:1b}" >/dev/null
ctl wait 5
blaze=$(ctl entities 8 blaze 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:blaze") | .id] | first // empty')
[ -n "$blaze" ] || fail "no blaze at the summon point for the fire-immune differential"
ctl command "tp @s 0.5 201 0.5" >/dev/null
damage_by 2 mob_attack "@e[type=minecraft:blaze,limit=1]"
if [ "$MODE" = control ]; then
    expect_no_effect fire_resistance "control: worn pendant is off (fire-immune attacker)"
else
    expect_no_effect fire_resistance "a fire-immune attacker is not ignited: no fire resistance"
fi
fire_before=$(entity_fire "@e[type=minecraft:iron_golem,limit=1]")
ctl command "tp @s 0.5 201 0.5" >/dev/null
damage_by 2 mob_attack "@e[type=minecraft:iron_golem,limit=1]"
if [ "$MODE" = control ]; then
    expect_no_effect fire_resistance "control: worn pendant is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_no_effect fire_resistance "selftest: the pendant's fire resistance is asserted absent (selftest, must fail)"
    flselftest=$(offhand_damage)
    [ "$flselftest" = 0 ] \
        || fail "selftest: the pendant wear is asserted absent (selftest, must fail): observed damage $flselftest/120"
else
    expect_effect fire_resistance 0 "worn: the pendant grants fire resistance after a hit"
    flame_duration=$(effect_duration fire_resistance)
    [ "${flame_duration:-0}" -ge 150 ] && [ "${flame_duration:-0}" -le 200 ] \
        || fail "the worn pendant's fire resistance is not at ~200 ticks: '${flame_duration}'"
    echo "worn: fire resistance ${flame_duration}t (200 at grant)"
    fire_after=$(entity_fire "@e[type=minecraft:iron_golem,limit=1]")
    [ "${fire_after:-0}" -gt 100 ] \
        || fail "the attacker was not ignited: Fire '${fire_after}' (before '${fire_before:-0}')"
    echo "attacker ignited: Fire ${fire_before:-0} -> ${fire_after}t"
    # The wear: TriggerBasedDurabilityCategory(120), one point per
    # successful activation (RetaliationEffect.onLivingHurt calls
    # hurtAndBreak(itemDamage) after applyEffect succeeded).
    flworn=$(offhand_damage)
    flmax=$(offhand_max)
    echo "worn pendant after one activation: offhand damage $flworn/$flmax, offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ "$flmax" = 120 ] \
        || fail "the worn flame pendant's max_damage is $flmax, expected 120"
    [ "$flworn" = 1 ] \
        || fail "expected the worn pendant at damage 1/120 after one activation, got $flworn"
    # The visual evidence, in the same leg.
    ctl look-at 2.5 201 0.5 >/dev/null 2>&1 || true
    ctl wait 5
    ctl screenshot "$SHOT_DIR/flame-pendant-golem.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: flame-pendant-golem.png (the ignited attacker beside the wearer)"
    ctl screenshot "$SHOT_DIR/flame-pendant-wear.png" \
        || fail "the wear screenshot leg captured no frame (offscreen)"
    echo "screenshot: flame-pendant-wear.png (the worn pendant at damage 1/120)"
fi
if [ "$MODE" != control ] && [ "$SELFTEST" != 1 ]; then
    # The worn hit above started the configured 10 s cooldown (the e2e pins
    # it above the 2 s default so the readback window is wide): the pin's use
    # path skips an item on cooldown, so the right click cannot equip while
    # it ticks; the retry after the wait proves the readback is not vacuous.
    ctl give artifacts:flame_pendant 1 >/dev/null || fail "cannot give the pendant for the cooldown leg"
    hold_item artifacts:flame_pendant
    ctl command "item replace entity @s weapon.offhand with minecraft:air" >/dev/null \
        || fail "cannot empty the off hand for the cooldown leg"
    use_item
    ctl wait 2
    [ -z "$(offhand_item)" ] \
        || fail "the pendant equipped while its hurt cooldown was active"
    echo "hurt cooldown: right click did not equip the pendant (on cooldown)"
    ctl wait 210
    hold_item artifacts:flame_pendant
    use_item
    ctl wait 6
    [ "$(offhand_item)" = "artifacts:flame_pendant" ] \
        || fail "the pendant did not equip after the hurt cooldown"
    echo "hurt cooldown over: right click equipped the pendant"
fi
# Breakage edge: a pendant at damage 119 breaks on its next activation.
# The cooldown leg above waited out the worn hit's 10 s cooldown; the
# control (disabled) leg has no activation, so it skips the edge.
if [ "$MODE" != control ]; then
    clear_all
    ctl command "give @s artifacts:flame_pendant[minecraft:damage=119] 1" >/dev/null
    ctl wait 4
    hold_item artifacts:flame_pendant
    [ "$(ctl inventory | jq -r '.held.damage // 0')" = 119 ] \
        || fail "setup: expected held pendant at damage 119/120, got $(ctl inventory | jq -rc '.held')"
    use_item
    ctl wait 6
    [ "$(offhand_item)" = "artifacts:flame_pendant" ] \
        || fail "setup: right-click did not wear the 119 pendant: off hand '$(offhand_item)'"
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    damage_by 2 mob_attack "@e[type=minecraft:iron_golem,limit=1]"
    echo "activation at pendant damage 119: offhand '$(ctl inventory | jq -rc '.offhand')'"
    if [ "$SELFTEST" = 1 ]; then
        [ -n "$(offhand_item)" ] \
            || fail "selftest: the pendant's break is asserted absent (selftest, must fail): the off hand is empty"
    else
        [ -z "$(offhand_item)" ] \
            || fail "the activation at damage 119 did not break the pendant: offhand '$(offhand_item)' damage $(ctl inventory | jq -r '.offhand.damage // 0')/120"
    fi
fi
ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null 2>&1 || true
ctl command "kill @e[type=minecraft:blaze]" >/dev/null 2>&1 || true
ctl effect clear >/dev/null 2>&1 || true
clear_all

echo "== Thorn Pendant: attackers take retaliation damage =="
# 26.3 ModItems.java:308-320 + ItemConfigs.java:1033-1056 +
# RetaliationEffect.onLivingHurt + ThornsEffect.applyEffect: on a hurt from
# a living attacker while worn, a strikeChance roll (pinned to 1 here) deals
# minDamage + random.nextInt(maxDamage - minDamage + 1) to an attackable
# attacker (pinned min = max = 4 so the amount is exact). The attacker's
# health via ctl entities is the read (the shock pendant's golem leg); a
# carried pendant deals nothing.
clear_all
heal_full
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null 2>&1 || true
ctl command "summon minecraft:iron_golem 2.5 201 0.5 {NoAI:1b}" >/dev/null
ctl wait 5
golem=$(ctl entities 6 iron_golem 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:iron_golem") | .id] | first // empty')
[ -n "$golem" ] || fail "no golem at the summon point for the thorn pendant leg"
thorn_golem_health() { ctl entities 16 iron_golem 2>/dev/null | jq -r --argjson id "$golem" '[.entities[] | select(.id == $id) | .health | floor] | first // -1'; }
tbase=$(thorn_golem_health)
echo "thorn attacker: golem id=$golem health=$tbase"
ctl give artifacts:thorn_pendant 1 >/dev/null || fail "cannot give the thorn pendant"
ctl wait 6
[ -z "$(offhand_item)" ] \
    || fail "the carried pendant phase already has something in the off hand: '$(offhand_item)'"
hold_item artifacts:thorn_pendant
damage_by 1 mob_attack "@e[type=minecraft:iron_golem,limit=1]"
tcarried=$(thorn_golem_health)
if [ "$MODE" = control ]; then
    [ "$tcarried" = "$tbase" ] || fail "control: the disabled pendant hurt the golem ($tbase -> $tcarried)"
    echo "control: the worn pendant is off, golem health $tcarried"
else
    [ "$tcarried" = "$tbase" ] || fail "carried: the golem was hurt without the pendant worn ($tbase -> $tcarried)"
    echo "carried: golem health $tcarried (no retaliation)"
fi
# A carried (held) pendant is not worn: no wear on its stack
# (RetaliationEffect.onLivingHurt wears the equipped stack only).
thcarried=$(ctl inventory | jq -r '.held.damage // 0')
thcarriedmax=$(ctl inventory | jq -r '.held.max_damage // 0')
echo "carried pendant after the golem hit: held damage $thcarried/$thcarriedmax"
[ "$thcarriedmax" = 150 ] \
    || fail "the carried thorn pendant's max_damage is $thcarriedmax, expected 150"
[ "$thcarried" = 0 ] \
    || fail "a merely carried Thorn Pendant wore on the golem hit: damage $thcarried/150, expected 0"
heal_full
hold_item artifacts:thorn_pendant
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:thorn_pendant" ] \
    || fail "right-click equip left the off hand as '$(offhand_item)' for the thorn pendant"
ctl command "tp @s 0.5 201 0.5" >/dev/null
damage_by 1 mob_attack "@e[type=minecraft:iron_golem,limit=1]"
tworn=$(thorn_golem_health)
tndam=$(ctl inventory | jq -r '.offhand.damage // 0')
tnmax=$(ctl inventory | jq -r '.offhand.max_damage // 0')
if [ "$MODE" = control ]; then
    [ "$tworn" = "$tbase" ] || fail "control: the disabled pendant hurt the golem ($tbase -> $tworn)"
    echo "control: the worn pendant is off, golem health $tworn"
elif [ "$SELFTEST" = 1 ]; then
    [ "$tndam" = 0 ] \
        || fail "selftest: the pendant wear is asserted absent (selftest, must fail): observed damage $tndam/$tnmax"
    [ "$tworn" = "$tbase" ] \
        || fail "selftest: the golem's retaliation damage is asserted absent (selftest, must fail): observed $tbase -> $tworn"
else
    [ "$tworn" = "$((tbase - 4))" ] \
        || fail "worn: the golem's health is $tworn, expected exactly $((tbase - 4)) (4 retaliation damage)"
    echo "worn: golem health $tbase -> $tworn (exactly 4 retaliation damage)"
    # The wear: TriggerBasedDurabilityCategory(150), one point per
    # successful retaliation (RetaliationEffect.onLivingHurt calls
    # hurtAndBreak(itemDamage) after applyEffect succeeded).
    echo "worn pendant after one retaliation: offhand damage $tndam/$tnmax, offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ "$tnmax" = 150 ] \
        || fail "the worn thorn pendant's max_damage is $tnmax, expected 150"
    [ "$tndam" = 1 ] \
        || fail "expected the worn pendant at damage 1/150 after one retaliation, got $tndam"
    # The visual evidence, in the same leg.
    ctl look-at 2.5 201 0.5 >/dev/null 2>&1 || true
    ctl wait 5
    ctl screenshot "$SHOT_DIR/thorn-pendant-golem.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: thorn-pendant-golem.png (the retaliating wearer beside the golem)"
    ctl screenshot "$SHOT_DIR/thorn-pendant-wear.png" \
        || fail "the wear screenshot leg captured no frame (offscreen)"
    echo "screenshot: thorn-pendant-wear.png (the worn pendant at damage 1/150)"
fi
# Breakage edge: a pendant at damage 149 breaks on its next retaliation.
# The worn hit above started a 10 s cooldown, so wait it out first. The
# control (disabled) leg has no retaliation, so it skips the edge.
if [ "$MODE" != control ]; then
    ctl wait 200
    clear_all
    ctl command "give @s artifacts:thorn_pendant[minecraft:damage=149] 1" >/dev/null
    ctl wait 4
    hold_item artifacts:thorn_pendant
    [ "$(ctl inventory | jq -r '.held.damage // 0')" = 149 ] \
        || fail "setup: expected held pendant at damage 149/150, got $(ctl inventory | jq -rc '.held')"
    use_item
    ctl wait 6
    [ "$(offhand_item)" = "artifacts:thorn_pendant" ] \
        || fail "setup: right-click did not wear the 149 pendant: off hand '$(offhand_item)'"
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    damage_by 1 mob_attack "@e[type=minecraft:iron_golem,limit=1]"
    echo "retaliation at pendant damage 149: offhand '$(ctl inventory | jq -rc '.offhand')'"
    if [ "$SELFTEST" = 1 ]; then
        [ -n "$(offhand_item)" ] \
            || fail "selftest: the pendant's break is asserted absent (selftest, must fail): the off hand is empty"
    else
        [ -z "$(offhand_item)" ] \
            || fail "the retaliation at damage 149 did not break the pendant: offhand '$(offhand_item)' damage $(ctl inventory | jq -r '.offhand.damage // 0')/150"
    fi
fi
ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null 2>&1 || true
clear_all

if [ "$MODE" != control ]; then
    echo "== Shock Pendant retaliation: counted attacker hits strike the attacker (0.2.8) =="
    # Upstream: 25% per hit taken from a living attacker while off cooldown,
    # lightning strike on the attacker, 40t cooldown, 1 wear per activation,
    # max 50 (ItemConfigs:880-903; RetaliationEffect:32-40;
    # LightningEffect:27-38). The roll is not forced: counted hits are dealt
    # with /damage by <golem> and activations are parsed from the pendant's
    # wear and the golem's health, with server-tick gaps between activations.
    pendant_damage() { ctl inventory | jq -r '.offhand.damage // 0'; }
    golem_health() { ctl entities 16 iron_golem 2>/dev/null | jq -r --argjson id "$golem" '[.entities[] | select(.id == $id) | .health | floor] | first // -1'; }
    server_tick() { ctl state | jq -r '.ticks // 0'; }
    heal_full
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null 2>&1 || true
    ctl command "summon minecraft:iron_golem 2.5 201 0.5 {NoAI:1b}" >/dev/null
    ctl wait 5
    golem=$(ctl entities 6 iron_golem 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:iron_golem") | .id] | first // empty')
    [ -n "$golem" ] || fail "no golem at the summon point for the retaliation leg"
    gbase=$(golem_health)
    echo "retaliation attacker: golem id=$golem health=$gbase"
    # Control: without the pendant, counted hits hurt only the player.
    clear_all
    heal_full
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 2
    expect_health 20 "retaliation setup: alive on the platform before the first counted hit"
    first_reply=$(ctl command "damage @s 1 minecraft:mob_attack by @e[type=minecraft:iron_golem,limit=1]" 2>&1) || true
    echo "first counted hit reply: $first_reply"
    ctl wait 5
    [ "$(health | awk '{printf "%.0f", $1}')" = "19" ] \
        || fail "setup: the first counted hit did not land (health $(health), want 19)"
    heal_full
    for i in $(seq 1 11); do
        ctl command "tp @s 0.5 201 0.5" >/dev/null
        ctl command "damage @s 1 minecraft:mob_attack by @e[type=minecraft:iron_golem,limit=1]" >/dev/null 2>&1 || true
        ctl wait 5
    done
    gcontrol=$(golem_health)
    echo "control (no pendant): 12 counted hits, golem health $gcontrol (baseline $gbase)"
    if [ "$gcontrol" = -1 ]; then
        echo "diagnostic golem search: $(ctl entities 16 iron_golem 2>&1 | head -c 400)"
        echo "diagnostic player state: $(ctl state 2>&1 | jq -c '{position: .player.position, ticks}' 2>/dev/null)"
    fi
    [ "$gcontrol" = "$gbase" ] || fail "control golem health changed without the pendant: $gcontrol (want $gbase)"
    # Worn: counted hits until two activations, capped at 80 hits.
    wear artifacts:shock_pendant
    [ "$(pendant_damage)" = 0 ] || fail "setup: freshly worn pendant already shows damage $(pendant_damage)/50"
    activations=0; last_act_tick=-100000; first_act_hit=0; prev_pdmg=0; ghurt_seen=0; hits=0
    while [ "$hits" -lt 80 ]; do
        hits=$((hits+1))
        ctl command "tp @s 0.5 201 0.5" >/dev/null
        pre_tick=$(server_tick)
        ctl command "damage @s 1 minecraft:mob_attack by @e[type=minecraft:iron_golem,limit=1]" >/dev/null 2>&1 || true
        ctl wait 5
        pdmg=$(pendant_damage)
        gh=$(golem_health)
        if [ "$pdmg" != "$prev_pdmg" ]; then
            activations=$((activations+1))
            if [ "$activations" -eq 1 ]; then first_act_hit=$hits; fi
            gap=$((pre_tick - last_act_tick))
            echo "activation $activations at hit $hits tick~$pre_tick (gap ${gap}t): pendant damage $pdmg/50, golem health $gh"
            [ "$activations" -eq 1 ] || [ "$gap" -ge 34 ] \
                || fail "activations inside the 40t cooldown: gap ${gap}t at hit $hits"
            last_act_tick=$pre_tick
            prev_pdmg=$pdmg
        fi
        [ "$gh" -lt "$gbase" ] && ghurt_seen=1
        if [ "$gh" = -1 ]; then
            echo "golem missing at hit $hits (knocked out of read radius or dead); respawning"
            ctl command "summon minecraft:iron_golem 2.5 201 0.5 {NoAI:1b}" >/dev/null
            ctl wait 5
            golem=$(ctl entities 16 iron_golem 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:iron_golem") | .id] | first // empty')
            [ -n "$golem" ] || fail "could not respawn the retaliation golem"
            gbase=$(golem_health)
            echo "retaliation golem replaced: id=$golem health=$gbase"
        fi
        if [ $((hits % 8)) -eq 0 ]; then heal_full; fi
        if [ "$activations" -ge 2 ] && [ $((hits - first_act_hit)) -ge 8 ]; then break; fi
    done
    echo "retaliation loop: $hits counted hits, $activations activations, pendant damage $(pendant_damage)/50, golem hurt seen=$ghurt_seen"
    [ "$activations" -ge 2 ] \
        || fail "expected >=2 retaliation activations in $hits counted hits, got $activations (pendant damage $(pendant_damage)/50)"
    [ "$(pendant_damage)" = "$activations" ] \
        || fail "pendant damage $(pendant_damage)/50 != activations $activations"
    [ "$ghurt_seen" = 1 ] \
        || fail "no lightning damage observed on the attacker across $activations activations"
    # Remove the golem: left standing at the summon point it blocks the
    # claws leg's cow swing (measured: swing missed the cow under it).
    ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null 2>&1 || true
    ctl wait 5
    clear_all
fi

if [ "$MODE" != control ]; then
    echo "== Feral Claws: melee attacks wear the worn claws 1 per attack (0.2.6) =="
    # Upstream: AttackBasedDurabilityCategory(1500) max damage,
    # damagePerAttack 1, damageOnMeleeAttack while worn (ItemConfigs:497,
    # 1362-1368; ModItems:465). Recorded port deviations: upstream's
    # canBeDamaged=false default and indestructible clamp-at-1499 are not
    # carried; the port wears while the claws are enabled and breaks at 1500.
    offhand_damage() { ctl inventory | jq -r '.offhand.damage // 0'; }
    heal_full
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 3
    ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
    ctl command "summon minecraft:cow 2.5 201 0.5 {NoAI:1b}" >/dev/null
    ctl wait 5
    cow=$(ctl entities 6 cow 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:cow") | .id] | first // empty')
    [ -n "$cow" ] || fail "no cow at the summon point for the claws wear leg"
    echo "claws target: cow id=$cow"
    # Repeated swings knock the NoAI cow out of reach (or kill it) before
    # the breaking swing (measured 0.2.8); refresh the target and the
    # player's position before every swing. Wear counts landed swings only.
    cow_refresh() {
        local found
        # Deterministic target: every cow is removed first, so the first cow
        # within 6 blocks is always the freshly summoned NoAI one at
        # 2.5 201 0.5, two blocks from the player. Before this, a knocked-back
        # or wild cow could be "found" but out of reach and every swing missed
        # (measured run 49863297712: three worn-claws attacks wore 0/1500).
        ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
        ctl command "summon minecraft:cow 2.5 201 0.5 {NoAI:1b}" >/dev/null
        ctl command "tp @s 0.5 201 0.5" >/dev/null
        ctl wait 5
        found=$(ctl entities 6 cow 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:cow") | .id] | first // empty')
        [ -n "$found" ] || fail "no cow available for the claws wear leg"
        cow=$found
    }
    # Differential: claws merely held in the main hand are not worn — one
    # attack wears nothing.
    clear_all
    ctl give artifacts:feral_claws 1 >/dev/null || fail "cannot give the feral claws"
    ctl wait 4
    hold_item artifacts:feral_claws
    cow_refresh
    ctl attack "$cow" >/dev/null || fail "the held-claws swing missed the cow"
    ctl wait 8
    held_dmg=$(ctl inventory | jq -r '.held.damage // 0')
    echo "attack with claws held (not worn): held damage $held_dmg/1500, held '$(ctl inventory | jq -rc '.held')'"
    [ "$held_dmg" = 0 ] || fail "a merely held Feral Claws wore on attack: damage $held_dmg/1500, expected 0"
    # Worn: three counted attacks wear exactly 3.
    wear artifacts:feral_claws
    [ "$(offhand_damage)" = 0 ] || fail "setup: freshly worn claws already show damage $(offhand_damage)/1500"
    for i in 1 2 3; do
        cow_refresh
        ctl attack "$cow" >/dev/null || fail "worn-claws swing $i missed the cow"
        ctl wait 8
    done
    worn_dmg=$(offhand_damage)
    echo "three worn-claws attacks: offhand damage $worn_dmg/1500, offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ "$worn_dmg" = 3 ] || fail "expected worn claws damage 3/1500 after 3 attacks, got $worn_dmg"
    # Breakage edge: claws set to 1499 (wear() would clear them, so equip by
    # hand here) break on the next attack — off hand empty, never a spent
    # 1500/1500 stack.
    clear_all
    give_reply=$(ctl command "give @s artifacts:feral_claws[minecraft:damage=1499] 1" 2>&1) || true
    echo "give worn claws: $give_reply"
    ctl wait 4
    hold_item artifacts:feral_claws
    [ "$(ctl inventory | jq -r '.held.damage // 0')" = 1499 ] \
        || fail "setup: expected held claws at damage 1499/1500, got $(ctl inventory | jq -rc '.held')"
    use_item
    ctl wait 6
    [ "$(offhand_item)" = "artifacts:feral_claws" ] \
        || fail "setup: right-click did not wear the 1499 claws: off hand '$(offhand_item)'"
    cow_refresh
    ctl attack "$cow" >/dev/null || fail "the breaking swing missed the cow"
    ctl wait 8
    echo "attack at damage 1499: offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ -z "$(offhand_item)" ] \
        || fail "the attack at damage 1499 did not break the claws: offhand '$(offhand_item)' damage $(offhand_damage)/1500"
    clear_all
fi

echo "== Vampiric Glove: a landed melee hit heals the wearer (0.2.27) =="
# 26.3 ModItems.java:489-501 + ItemConfigs.java:1118-1137 +
# ArtifactHooks.java:247-260: on a landed melee attack, roll
# absorptionChance; heal min(maxHealingPerHit, absorptionRatio *
# min(damage dealt, victim health)). The e2e config sets
# maxHealingPerHit = 1, so one run proves the cap and the ratio: an
# 8-damage sword hit on a 10 HP cow heals min(1, 0.2*8) = 1, and a hit on
# a cow left at 2 HP heals min(1, 0.2*2) = 0.4.
expect_health_near() { # EXPECTED LABEL
    local got
    got=$(health)
    awk -v g="${got:-nan}" -v w="$1" 'BEGIN { d = g - w; if (d < 0) d = -d; exit !(d <= 0.02) }' \
        || fail "$2: expected health $1 (+-0.02), got ${got:-nothing}"
    echo "health $got (~$1) ($2)"
}
vampire_cow() {
    ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
    # A killed cow keeps its death animation for about a second and stays in
    # the entity list: let it leave before summoning, or the id read below can
    # name the corpse (measured run 50434816589).
    ctl wait 25
    ctl command "summon minecraft:cow 2.5 201 0.5 {NoAI:1b}" >/dev/null
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 5
    # The cow just killed is still in its death animation for some ticks and
    # sorts before the new one: only a live cow is a target (measured run
    # 50434816589, "no entity 971" on a 0-health pick).
    cow=$(ctl entities 6 cow 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:cow" and .health > 0) | .id] | first // empty')
    [ -n "$cow" ] || fail "no live cow at the summon point for the vampiric glove leg"
    echo "vampiric target: cow id=$cow health=$(cow_health 2>/dev/null || true)"
}
cow_health() { ctl entities 6 cow 2>/dev/null | jq -r --argjson id "$cow" '[.entities[] | select(.id == $id) | .health] | first // empty'; }
# Ambient mobs can wound the NoAI target between its summon and the measured
# swing (measured run 50677166553: the worn leg's cow read 9.0 at summon and
# 4.0 at the hit, so the capped 1.0 heal read 0.8). Require a full-health
# target right before the swing; the assertion keeps its value.
full_cow() {
    local attempt
    for attempt in 1 2 3 4; do
        if awk -v h="$(cow_health)" 'BEGIN { exit !(h == 10) }'; then
            return 0
        fi
        echo "target cow at '$(cow_health)' HP, not the full 10; refreshing (attempt $attempt)"
        vampire_cow
        ctl wait 5
    done
    fail "no full-health cow for the capped heal read: '$(cow_health)'"
}
wound_cow() {
    ctl command "damage @e[type=minecraft:cow,limit=1] 8 minecraft:magic" >/dev/null
    ctl wait 25
}
# A swing can be refused (a stale pick, a knocked-back victim); refresh the
# target and retry, keeping the first exact refusal in the log either way.
attack_cow() { # LABEL
    local i err
    for i in 1 2 3; do
        if err=$(ctl attack "$cow" 2>&1); then
            echo "attack $i ok: $err"
            return 0
        fi
        echo "attack $i failed: $err"
        ctl state | jq -c '{screen: .screen, pos: .player.position, held: .held}' >&2 || true
        prepare_target
        ctl wait 15
    done
    fail "$1: the swing missed the target: $err"
}
prepare_target() { vampire_cow; }
# The swing must really have hurt the cow, or a "no heal" read is vacuous.
cow_hurt() { # BEFORE LABEL
    local after
    after=$(cow_health)
    awk -v b="$1" -v a="${after:-0}" 'BEGIN { exit !(b > a) }' \
        || fail "$2: the swing did not hurt the cow ($1 -> ${after:-gone})"
}
# Natural regeneration would race a 0.4 heal read: turn it off for the
# phase (the 26.3 rule id) and prove the rule really changed.
ctl command "gamerule natural_health_regeneration false" >/dev/null
regen=$(ctl command "gamerule natural_health_regeneration" | jq -r '.chat[]?' | tail -1)
echo "regen rule: $regen"
printf '%s' "$regen" | grep -q "false" \
    || fail "cannot turn natural regeneration off for the heal read: $regen"
clear_all
ctl give minecraft:netherite_sword 1 >/dev/null || fail "cannot give the sword"
ctl give artifacts:vampiric_glove 1 >/dev/null || fail "cannot give the vampiric glove"
hold_item minecraft:netherite_sword
ctl wait 25
vampire_cow
heal_full
damage 10 magic
[ -z "$(offhand_item)" ] \
    || fail "the carried-glove leg already wears something: '$(offhand_item)'"
cow_before=$(cow_health)
h0=$(health)
attack_cow "carried glove"
ctl wait 4
h1=$(health)
cow_hurt "$cow_before" "carried glove"
echo "carried glove: health $h0 -> $h1 (no absorption), cow $cow_before -> $(cow_health)"
if [ "$MODE" = control ]; then
    expect_health_near "$h0" "control: carried glove is off"
else
    expect_health_near "$h0" "merely carried: the glove heals nothing"
fi
# A carried (inventory) glove is never the absorbing stack, so it wears not
# at all: upstream hurts the equipped stack that absorbed
# (ArtifactHooks.absorbDamage -> slot.hurtAndBreak).
hold_item artifacts:vampiric_glove
vgt_carried=$(ctl inventory | jq -r '.held.damage // 0')
vgt_carried_max=$(ctl inventory | jq -r '.held.max_damage // 0')
echo "carried glove after the attack: held damage $vgt_carried/$vgt_carried_max"
[ "$vgt_carried_max" = 120 ] \
    || fail "the carried vampiric glove's max_damage is $vgt_carried_max, expected 120"
[ "$vgt_carried" = 0 ] \
    || fail "a merely carried Vampiric Glove wore on the attack: damage $vgt_carried/120, expected 0"
wear artifacts:vampiric_glove
ctl give minecraft:netherite_sword 1 >/dev/null || fail "cannot give the sword"
hold_item minecraft:netherite_sword
ctl wait 25
vampire_cow
heal_full
damage 10 magic
full_cow
cow_before=$(cow_health)
h0=$(health)
attack_cow "worn glove"
ctl wait 4
h1=$(health)
cow_hurt "$cow_before" "worn glove"
echo "worn glove on a 10 HP cow: health $h0 -> $h1, cow $cow_before -> $(cow_health)"
if [ "$MODE" = control ]; then
    expect_health_near "$h0" "control: the worn glove is off"
elif [ "$SELFTEST" = 1 ]; then
    vgt_selftest=$(offhand_damage)
    [ "$vgt_selftest" = 0 ] \
        || fail "selftest: the glove wear is asserted absent (selftest, must fail): observed damage $vgt_selftest/120"
    expect_health_near "$h0" "selftest: the glove's heal is asserted absent (selftest, must fail)"
else
    expect_health_near "$(awk -v h="$h0" 'BEGIN { printf "%.4f", h + 1 }')" \
        "worn: the hit heals the capped 1.0"
    # The wear: TriggerBasedDurabilityCategory(120), one point per
    # absorption (ArtifactHooks.absorbDamage heals, then hurtAndBreak(1)).
    vgt_worn=$(offhand_damage)
    vgt_max=$(offhand_max)
    echo "worn glove after one absorption: offhand damage $vgt_worn/$vgt_max, offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ "$vgt_max" = 120 ] \
        || fail "the worn vampiric glove's max_damage is $vgt_max, expected 120"
    [ "$vgt_worn" = 1 ] \
        || fail "expected the worn glove at damage 1/120 after one absorption, got $vgt_worn"
    # The visual evidence, in the same leg.
    ctl wait 5
    ctl screenshot "$SHOT_DIR/vampiric-glove-wear.png" \
        || fail "the glove wear screenshot leg captured no frame (offscreen)"
    echo "screenshot: vampiric-glove-wear.png (the worn glove at damage 1/120)"
fi
# The clamp: a fresh cow at exactly 2 HP heals min(1, 0.2*2) = 0.4.
prepare_target() { vampire_cow; wound_cow; }
prepare_target
heal_full
damage 10 magic
[ "$(cow_health | awk '{printf "%.0f", $1}')" = 2 ] \
    || fail "setup: the wounded cow is not at 2 HP: '$(cow_health)'"
h0=$(health)
attack_cow "worn glove on a wounded cow"
ctl wait 4
h1=$(health)
echo "worn glove on a 2 HP cow: health $h0 -> $h1"
if [ "$MODE" = control ]; then
    expect_health_near "$h0" "control: the worn glove is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_health_near "$h0" "selftest: the glove's heal is asserted absent (selftest, must fail)"
else
    expect_health_near "$(awk -v h="$h0" 'BEGIN { printf "%.4f", h + 0.4 }')" \
        "worn: 2 HP dealt heals min(cap, ratio*2) = 0.4"
    # A second absorption is a second point: the wear is per absorption, not
    # a one-off on the first hit.
    vgt_worn2=$(offhand_damage)
    [ "$vgt_worn2" = 2 ] \
        || fail "expected the worn glove at damage 2/120 after two absorptions, got $vgt_worn2"
    echo "worn glove after two absorptions: offhand damage $vgt_worn2/120"
fi
# Breakage edge: a glove at damage 119 breaks on its next absorption.
if [ "$MODE" != control ]; then
    clear_all
    ctl command "give @s artifacts:vampiric_glove[minecraft:damage=119] 1" >/dev/null
    ctl wait 4
    hold_item artifacts:vampiric_glove
    [ "$(ctl inventory | jq -r '.held.damage // 0')" = 119 ] \
        || fail "setup: expected held glove at damage 119/120, got $(ctl inventory | jq -rc '.held')"
    use_item
    ctl wait 6
    [ "$(offhand_item)" = "artifacts:vampiric_glove" ] \
        || fail "setup: right-click did not wear the 119 glove: off hand '$(offhand_item)'"
    ctl give minecraft:netherite_sword 1 >/dev/null || fail "cannot give the sword"
    hold_item minecraft:netherite_sword
    ctl wait 10
    vampire_cow
    attack_cow "glove at 119"
    ctl wait 5
    echo "absorption at glove damage 119: offhand '$(ctl inventory | jq -rc '.offhand')'"
    if [ "$SELFTEST" = 1 ]; then
        [ -n "$(offhand_item)" ] \
            || fail "selftest: the glove's break is asserted absent (selftest, must fail): the off hand is empty"
    else
        [ -z "$(offhand_item)" ] \
            || fail "the absorption at damage 119 did not break the glove: offhand '$(offhand_item)' damage $(ctl inventory | jq -r '.offhand.damage // 0')/120"
    fi
fi
ctl command "gamerule natural_health_regeneration true" >/dev/null
clear_all

echo "== Bunny Hoppers: a 10-block fall =="
heal_full
fall_from_10
if [ "$MODE" = control ]; then
    expect_hurt "control: the 10-block fall hurts"
else
    expect_hurt "no hoppers: the 10-block fall hurts"
fi
heal_full
wear artifacts:bunny_hoppers
heal_full
fall_from_10
if [ "$MODE" = control ]; then
    expect_hurt "control: the hoppers are off and the fall hurts"
else
    expect_health 20 "the worn hoppers make a 10-block fall safe"
fi
heal_full
if [ "$MODE" != control ]; then
    echo "== Bunny Hoppers: survived falls wear the worn hoppers 1 per fall (0.2.7) =="
    # Upstream: maxDamage 200, damagePerFallSurvived 1 (ItemConfigs:172-190);
    # trigger damage<=0 && effective fall distance>3 (ArtifactHooks:339-344).
    # The safe fall above already wore 1; two more survived falls make 3.
    # Recorded port deviations: canBeDamaged=false default and the
    # indestructible clamp are not carried (0.2.6 claws precedent); the
    # effective-distance definition is distance-3 (see notes 0.2.7).
    [ "$(offhand_damage)" = 1 ] \
        || fail "expected the safe fall to wear the hoppers to damage 1/200, got $(offhand_damage) (offhand '$(ctl inventory | jq -rc '.offhand')')"
    fall_from_10
    expect_health 20 "second survived fall stays safe"
    [ "$(offhand_damage)" = 2 ] \
        || fail "expected hoppers damage 2/200 after the second survived fall, got $(offhand_damage)"
    fall_from_10
    expect_health 20 "third survived fall stays safe"
    echo "three survived falls: offhand damage $(offhand_damage)/200, offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ "$(offhand_damage)" = 3 ] \
        || fail "expected hoppers damage 3/200 after three survived falls, got $(offhand_damage)"
    # Breakage edge: hoppers set to 199 break on the next survived fall.
    clear_all
    give_reply=$(ctl command "give @s artifacts:bunny_hoppers[minecraft:damage=199] 1" 2>&1) || true
    echo "give worn hoppers: $give_reply"
    ctl wait 4
    hold_item artifacts:bunny_hoppers
    [ "$(ctl inventory | jq -r '.held.damage // 0')" = 199 ] \
        || fail "setup: expected held hoppers at damage 199/200, got $(ctl inventory | jq -rc '.held')"
    use_item
    ctl wait 6
    [ "$(offhand_item)" = "artifacts:bunny_hoppers" ] \
        || fail "setup: right-click did not wear the 199 hoppers: off hand '$(offhand_item)'"
    fall_from_10
    expect_health 20 "the breaking fall stays safe"
    echo "survived fall at damage 199: offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ -z "$(offhand_item)" ] \
        || fail "the survived fall at damage 199 did not break the hoppers: offhand '$(offhand_item)' damage $(offhand_damage)/200"
    # Carried control: hoppers held (not worn) protect nothing and wear nothing.
    clear_all
    ctl give artifacts:bunny_hoppers 1 >/dev/null || fail "cannot give the bunny hoppers"
    ctl wait 4
    hold_item artifacts:bunny_hoppers
    fall_from_10
    expect_hurt "carried hoppers do not protect: the fall hurts"
    held_dmg=$(ctl inventory | jq -r '.held.damage // 0')
    echo "fall with hoppers held (not worn): held damage $held_dmg/200"
    [ "$held_dmg" = 0 ] \
        || fail "a merely held Bunny Hoppers wore on fall: damage $held_dmg/200, expected 0"
    clear_all
fi
clear_all
fall_from_10
expect_hurt "the fall hurts after the hoppers are taken off"

if [ "$MODE" != control ]; then
    echo "== Bunny Hoppers: rabbit hurt sound rule unit-proved; ctl readback blocked (0.2.10) =="
    # Upstream: HurtSound(RABBIT_HURT) played additively at playHurtSound
    # while worn (ModItems:582-584; ArtifactHooks:179-184). Readback routes
    # gated: ctl events has no sound kind; ctl state .sounds census is null
    # under HORIZON_NO_AUDIO=1 (measured). Rule landed unit-proved only.
    census_has_rabbit() {
        ctl state 2>/dev/null | jq -r '.sounds.events | map(.[0]) | .[]' 2>/dev/null | grep -qi 'rabbit'
    }
    clear_all
    heal_full
    diag_hit=$(ctl command "damage @s 1 minecraft:generic" 2>&1) || true
    echo "control hit reply: $diag_hit"
    rabbit_seen=0; polls=0
    while [ "$polls" -lt 30 ]; do
        if census_has_rabbit; then rabbit_seen=1; break; fi
        if [ "$polls" -eq 0 ]; then
            echo "census diagnostic (first poll): $(ctl state 2>/dev/null | jq -c '.sounds' | head -c 300)"
        fi
        polls=$((polls+1))
        ctl wait 2
    done
    echo "control (no hoppers): rabbit hurt sound seen=$rabbit_seen after $polls polls"
    [ "$rabbit_seen" = 0 ] || fail "rabbit hurt sound heard without the hoppers (control)"
    heal_full
    wear artifacts:bunny_hoppers
    heal_full
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl command "damage @s 1 minecraft:generic" >/dev/null 2>&1 || true
    ctl wait 5
    # Blocked readback, measured (0.2.10): the state audio census is null
    # under HORIZON_NO_AUDIO=1 and ctl events has no sound kind, so the
    # rabbit sound cannot be read back in this harness. Assert the hit
    # landed and the census is still null — if a future pin populates it,
    # this leg fails and the glue gets wired + proved then.
    [ "$(health | awk '{printf "%.0f", $1}')" = "19" ] \
        || fail "setup: the worn hit did not land (health $(health), want 19)"
    census_now=$(ctl state 2>/dev/null | jq -c '.sounds')
    echo "worn hit landed; audio census now: $census_now (null = no readback route at this pin)"
    [ "$census_now" = "null" ] \
        || fail "audio census is populated ($census_now): re-gate the rabbit hurt-sound readback and wire the glue"
    clear_all
fi

echo "== Campsite loot: the carried tables load from the package and roll their own contents =="
# The campsite chest and barrel tables (and the barrel's ten sub-tables) are
# carried 26.3 data under data/artifacts/loot_table/. The pin loads loot tables
# from every namespace of the content root (horizon-world/src/loot.rs
# shared_tables: "a content mods' root theirs ... whose chests name their own
# loot tables"), so these roll from the package itself. The expected universes
# are read from the carried JSON in this same tree, not hard-coded.
LOOT_DIR="$PORT/data/artifacts/loot_table"
table_universe() { # FILE -> item ids a table can give, one per line
    jq -r '[.. | objects | select(.type? == "minecraft:item") | .name] | unique | .[]' "$1"
}
pool_universe() { # FILE POOL -> item ids that pool can give
    jq -r --arg p "$2" '[.pools[] | select(.name == $p) | .. | objects | select(.type? == "minecraft:item") | .name] | unique | .[]' "$1"
}
in_list() { awk -v id="$1" '$0 == id { found = 1 } END { exit !found }' <<< "$2"; }
inventory_ids() { ctl inventory | jq -r '.counts | keys | .[]'; }
count_lines() { printf '%s\n' "$1" | sed '/^$/d' | wc -l; }
tp_platform() {
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 3
}
tp_platform
clear_all
campsite_chest_reply=$(ctl command "loot give @s loot artifacts:chests/campsite_chest" 2>&1) || true
echo "campsite chest give reply: $campsite_chest_reply"
printf '%s' "$campsite_chest_reply" | grep -q '"ok":true' \
    || fail "the campsite chest table did not load from the package: $campsite_chest_reply"
ctl wait 8
chest_counts=$(ctl inventory | jq -c '.counts')
chest_ids=$(inventory_ids)
chest_n=$(count_lines "$chest_ids")
echo "campsite chest rolled $chest_n stacks: $chest_counts"
# tools 1-3 + junk 1-4 + ores 1-4 + treasure 0-1 rolls, disjoint universes, so
# 3..12 distinct stacks; the artifact pool adds nothing (its condition is unclaimed).
[ "$chest_n" -ge 3 ] && [ "$chest_n" -le 12 ] \
    || fail "the campsite chest rolled $chest_n stacks, expected 3..12"
chest_universe=$(table_universe "$LOOT_DIR/chests/campsite_chest.json")
while IFS= read -r id; do
    [ -z "$id" ] || in_list "$id" "$chest_universe" \
        || fail "the campsite chest gave '$id', not one of its declared items"
done <<< "$chest_ids"
for pool_name in tools junk ores; do
    pool_ids=$(pool_universe "$LOOT_DIR/chests/campsite_chest.json" "$pool_name")
    hit=0
    for id in $chest_ids; do in_list "$id" "$pool_ids" && hit=1; done
    [ "$hit" = 1 ] || fail "the campsite chest rolled nothing from its '$pool_name' pool"
done
clear_all

# The barrel family: first one sub-table by its own id (the nested file must
# load on its own), then the top table, whose one pool rolls one of its twenty
# entries (ten sub-table references and ten plain items).
tnt_reply=$(ctl command "loot give @s loot artifacts:chests/campsite_barrel/tnt" 2>&1) || true
echo "campsite barrel/tnt give reply: $tnt_reply"
ctl wait 8
tnt_ids=$(inventory_ids)
echo "campsite barrel/tnt rolled: $(ctl inventory | jq -c '.counts')"
[ -n "$tnt_ids" ] || fail "the campsite barrel/tnt sub-table gave nothing"
tnt_universe=$(table_universe "$LOOT_DIR/chests/campsite_barrel/tnt.json")
while IFS= read -r id; do
    [ -z "$id" ] || in_list "$id" "$tnt_universe" \
        || fail "the campsite barrel/tnt gave '$id', not one of its declared items"
done <<< "$tnt_ids"
clear_all
barrel_ids=""
barrel_attempt=""
for attempt in 1 2 3 4 5; do
    barrel_reply=$(ctl command "loot give @s loot artifacts:chests/campsite_barrel" 2>&1) || true
    echo "campsite barrel attempt $attempt reply: $barrel_reply"
    printf '%s' "$barrel_reply" | grep -q '"ok":true' \
        || fail "the campsite barrel table did not load from the package: $barrel_reply"
    ctl wait 6
    barrel_ids=$(inventory_ids)
    if [ -n "$barrel_ids" ]; then barrel_attempt=$attempt; break; fi
    # Its one pool is gated by the table's own random_chance 0.7, so an empty
    # roll is the table's design; each roll advances the sequence RNG.
done
echo "campsite barrel rolled on attempt ${barrel_attempt:-none}: $(ctl inventory | jq -c '.counts')"
[ -n "$barrel_attempt" ] \
    || fail "five campsite barrel rolls all failed the table's 0.7 pool chance"
barrel_union=$(
    {
        jq -r '[.. | objects | select(.type? == "minecraft:item") | .name] | unique | .[]' \
            "$LOOT_DIR/chests/campsite_barrel.json"
        for f in "$LOOT_DIR"/chests/campsite_barrel/*.json; do table_universe "$f"; done
    } | sort -u
)
while IFS= read -r id; do
    [ -z "$id" ] || in_list "$id" "$barrel_union" \
        || fail "the campsite barrel gave '$id', not one of its declared items"
done <<< "$barrel_ids"
clear_all

# The artifact table's config_value condition (our loot_condition hook): only
# registered items generate, following their switches.
artifact_reply=$(ctl command "loot give @s loot artifacts:artifact" 2>&1) || true
echo "artifact table give reply: $artifact_reply"
printf '%s' "$artifact_reply" | grep -q '"ok":true' \
    || fail "the artifact table did not load from the package: $artifact_reply"
ctl wait 6
artifact_ids=$(inventory_ids)
artifact_n=$(count_lines "$artifact_ids")
echo "artifact table rolled $artifact_n stacks: $(ctl inventory | jq -c '.counts')"
[ "$artifact_n" = 1 ] \
    || fail "the artifact table gave $artifact_n stacks, expected exactly 1 (one pool, one roll)"
if [ "$MODE" = control ]; then
    # All three wearables are disabled: only the everlasting beef entry passes.
    [ "$artifact_ids" = "artifacts:everlasting_beef" ] \
        || fail "with every artifact disabled the artifact table gave '$artifact_ids', expected only artifacts:everlasting_beef"
else
    for id in $artifact_ids; do
        case "$id" in
            artifacts:bunny_hoppers|artifacts:feral_claws|artifacts:shock_pendant|artifacts:everlasting_beef) ;;
            *) fail "the artifact table gave '$id', which this port does not register" ;;
        esac
    done
fi
clear_all

# The chest container path: assign the table to a real chest (the campsite
# feature's own shape: a chest carrying a LootTable), then read it back through
# a container access. `item replace block` reads/writes a block slot through
# Game::loot_inventory_item / block_slot_set, which unpack the pending table on
# first access (game/world/container_loot.rs); the stick it writes then sits in
# slot 0 beside the generated loot. The interact-menu probe is reported, not
# asserted: two hosted runs measured that a ctl right-click on a chest does not
# open a container screen at this pin.
ctl command "setblock 3 201 0 minecraft:chest" >/dev/null || fail "cannot place the campsite chest"
ctl command 'data merge block 3 201 0 {LootTable:"artifacts:chests/campsite_chest"}' >/dev/null || fail "cannot assign the campsite table"
ctl wait 3
assigned=$(ctl command "data get block 3 201 0 LootTable" | jq -r '.chat[]?' | head -1)
echo "chest assigned: $assigned"
printf '%s' "$assigned" | grep -q 'artifacts:chests/campsite_chest' \
    || fail "the chest did not take the campsite table: '${assigned}'"
ctl look-at-block 3 201 0 >/dev/null || true
ctl wait 2
interact_reply=$(ctl interact 3 201 0 2>&1) || true
echo "chest interact probe reply: $interact_reply"
ctl wait 4
echo "chest interact probe screen: $(ctl state | jq -r '.screen // ""')"
ctl close >/dev/null 2>&1 || true
replace_reply=$(ctl command "item replace block 3 201 0 container.0 with minecraft:stick 1" 2>&1) || true
echo "chest slot replace reply: $replace_reply"
ctl wait 3
chest_slots=$(ctl container 3 201 0 | jq -r '[.slots[] | select(.item != null) | .item] | .[]')
echo "chest slots after the access: $(printf '%s' "$chest_slots" | tr '\n' ' ')"
loot_slots=$(printf '%s\n' "$chest_slots" | grep -v '^minecraft:stick$' || true)
[ -n "$loot_slots" ] \
    || fail "the chest with the campsite table generated no loot on access (slots: $(printf '%s' "$chest_slots" | tr '\n' ' '))"
while IFS= read -r id; do
    [ -z "$id" ] || in_list "$id" "$chest_universe" \
        || fail "chest slot '$id' is not in the campsite chest universe"
done <<< "$loot_slots"
# The control: the same access path on a chest with no table leaves only the
# stick, so the loot above is not just "the command works".
ctl command "setblock 5 201 0 minecraft:chest" >/dev/null || fail "cannot place the control chest"
ctl command "item replace block 5 201 0 container.0 with minecraft:stick 1" >/dev/null || fail "cannot write the control chest slot"
ctl wait 3
control_slots=$(ctl container 5 201 0 | jq -r '[.slots[] | select(.item != null) | .item] | .[]')
echo "control chest slots: $(printf '%s' "$control_slots" | tr '\n' ' ')"
[ "$(printf '%s\n' "$control_slots" | sed '/^$/d')" = "minecraft:stick" ] \
    || fail "the chest without a table holds more than the written stick: $(printf '%s' "$control_slots" | tr '\n' ' ')"

echo "== Pickaxe Heater: an ore's raw drop is smelted while worn =="
# 26.3 ModItems.java:531-537 (the AUTO_SMELT component carries `config.enabled`)
# + ItemConfigs.java:746-768 (enabled true; durability 256, 1 per ore mined);
# ArtifactHooks.applySmeltOresAbility: a mined ore's raw-material drop is
# replaced by its smelting result, copied with the result's count times the
# drop's. This is a real block break (the block_drops hook), so the leg goes
# survival with a pickaxe; the heater is worn in the off hand, the port's one
# worn slot. Peaceful keeps a mob from stealing the drop (measured: the first
# attempt lost it).
mode_before=$(ctl state | jq -r '.server.game_mode')
difficulty_before=$(ctl state | jq -r '.server.difficulty // "normal"')
heater_mine() { # X Z: place an iron ore on the floor, break it, collect the drop
    ctl command "setblock $1 201 $2 minecraft:iron_ore" >/dev/null \
        || fail "cannot place the iron ore at $1 201 $2"
    ctl wait 2
    [ "$(ctl block "$1" 201 "$2" | jq -r '.block // ""')" = "minecraft:iron_ore" ] \
        || fail "the ore at $1 201 $2 did not place"
    ctl look-at-block "$1" 201 "$2" >/dev/null 2>&1 || true
    ctl break "$1" 201 "$2" --timeout 60 >/dev/null \
        || fail "cannot break the iron ore at $1 201 $2"
    ctl wait 5
    # Stand on the drop so the pickup is not a distance race (the first
    # attempt read an empty inventory while the drop was still an entity).
    ctl command "tp @s $1.5 201 0.5" >/dev/null
    ctl wait 25
    echo "after the break at $1 201 $2: block $(ctl block "$1" 201 "$2" | jq -r '.block // "?"'), inventory $(ctl inventory | jq -c '.counts')"
}
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl command "difficulty peaceful" >/dev/null
mode_reply=$(ctl command "gamemode survival" 2>&1)
echo "gamemode reply: $mode_reply"
ctl wait 3
echo "state game_mode: $(ctl state | jq -r '.server.game_mode // "?"') (0 = survival)"
survival_ok=$(ctl command "execute if entity @s[gamemode=survival] run say SURVIVAL_OK" 2>/dev/null \
    | jq -r '.chat[]?' | grep -c SURVIVAL_OK || true)
[ "$survival_ok" -ge 1 ] || fail "the pickaxe heater leg is not in survival"
clear_all
ctl give minecraft:diamond_pickaxe 1 >/dev/null || fail "cannot give the pickaxe"
ctl wait 4
hold_item minecraft:diamond_pickaxe
heater_mine 1 0
raw=$(item_count minecraft:raw_iron)
ingot=$(item_count minecraft:iron_ingot)
[ "$raw" -ge 1 ] || fail "the carried heater leg mined no raw iron (raw $raw)"
[ "$ingot" = 0 ] || fail "the carried heater leg smelted already (ingot $ingot)"
echo "carried: raw_iron $raw, iron_ingot $ingot (no smelting)"
ctl command "clear @s minecraft:raw_iron" >/dev/null
# A crosshair on a block captures the right click (the chests from the loot
# phase are within reach here): clear them and aim at the sky before equipping.
ctl command "setblock 3 201 0 minecraft:air" >/dev/null 2>&1 || true
ctl command "setblock 5 201 0 minecraft:air" >/dev/null 2>&1 || true
ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
ctl wait 3
wear artifacts:pickaxe_heater
ctl give minecraft:diamond_pickaxe 1 >/dev/null || fail "cannot give the pickaxe after wearing"
ctl wait 4
hold_item minecraft:diamond_pickaxe
heater_mine 2 0
raw=$(item_count minecraft:raw_iron)
ingot=$(item_count minecraft:iron_ingot)
if [ "$MODE" = control ]; then
    [ "$raw" -ge 1 ] && [ "$ingot" = 0 ] \
        || fail "control: the disabled heater smelted (raw $raw, ingot $ingot)"
    echo "control: the worn heater is off: raw_iron $raw, iron_ingot $ingot"
elif [ "$SELFTEST" = 1 ]; then
    [ "$ingot" = 0 ] \
        || fail "selftest: the smelted ingot is asserted absent (selftest, must fail): observed minecraft:iron_ingot $ingot"
else
    [ "$ingot" -ge 1 ] || fail "the worn heater did not smelt the raw iron (ingot $ingot)"
    [ "$raw" = 0 ] || fail "the worn heater left raw iron behind (raw $raw)"
    echo "worn: raw_iron $raw, iron_ingot $ingot (the ore's drop was smelted)"
fi
if [ "$MODE" != control ]; then
    ctl command "item replace entity @s weapon.offhand with minecraft:air" >/dev/null \
        || fail "cannot take the heater off"
    ctl wait 4
    ctl command "clear @s minecraft:iron_ingot" >/dev/null
    hold_item minecraft:diamond_pickaxe
    heater_mine 3 0
    raw=$(item_count minecraft:raw_iron)
    [ "$raw" -ge 1 ] || fail "the ore mined without the heater gave no raw iron (raw $raw)"
    echo "taken off: raw_iron $raw (no smelting without the heater)"
fi
ctl command "difficulty $difficulty_before" >/dev/null
if [ "$mode_before" = 1 ]; then
    ctl command "gamemode creative" >/dev/null
fi
ctl wait 4
clear_all

echo "== Rooted Boots: hunger is replenished while worn on grass =="
# 26.3 ReplenishHungerOnGrass.Ticker.wornTick + ItemConfigs.RootedBoots: worn
# and enabled, on the ground, needing food, every max(1, duration) * 20 ticks
# (the e2e config pins 1 s -> 20 ticks) and standing on a block of
# #artifacts:rooted_boots_grass, FoodData.eat(1, 0.5F) restores one food point
# and its saturation.
food() { ctl state | jq -r '.player.food // -1'; }
saturation() { ctl state | jq -r '.player.saturation // -1'; }
drain_food() { # TARGET
    ctl command "effect give @s minecraft:hunger 60 255" >/dev/null
    local n now
    for n in $(seq 1 40); do
        ctl wait 5
        now=$(food)
        [ "$now" -le "$1" ] && break
    done
    ctl command "effect clear @s minecraft:hunger" >/dev/null
    # Let the leftover exhaustion drain before the baseline read.
    ctl wait 40
    now=$(food)
    [ "$now" -le "$1" ] || fail "the hunger drain left food $now, wanted <= $1"
    echo "drained: food $now, saturation $(saturation)"
}
mode_before=$(ctl state | jq -r '.server.game_mode')
ctl command "gamemode survival" >/dev/null
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl command "setblock 0 200 0 minecraft:grass_block" >/dev/null
ctl wait 10
[ "$(ctl block 0 200 0 | jq -r '.block // ""')" = "minecraft:grass_block" ] \
    || fail "the grass block under the player did not place"
# Carried is not worn: the same boots in the main inventory replenish nothing.
clear_all
ctl give artifacts:rooted_boots 1 >/dev/null || fail "cannot give the rooted boots"
ctl wait 4
drain_food 14
carried_before=$(food)
ctl wait 100
carried_after=$(food)
[ "$carried_after" -le "$carried_before" ] \
    || fail "a carried Rooted Boots replenished hunger ($carried_before -> $carried_after)"
carried_boots_damage=$(ctl inventory | jq -r --arg i artifacts:rooted_boots '[.hotbar[], .main[]] | map(select(.item == $i)) | first | .damage // 0')
[ "$carried_boots_damage" = 0 ] \
    || fail "a carried Rooted Boots wore on grass: $carried_boots_damage/400"
echo "carried: food $carried_before -> $carried_after (no replenish), boots damage $carried_boots_damage/400"
# Worn: one point per 20 ticks (the config's 1 s), so 100 ticks give 5.
# Drain before wearing: the boots replenish while worn, so a drain after the
# equip fights the rule (measured run 50537111762: the post-drain read was 13,
# one above the target). The carried pair in the inventory replenishes nothing.
drain_food 12
wear artifacts:rooted_boots
ctl wait 4
worn_before=$(food)
sat_before=$(saturation)
echo "diag: $(ctl command 'data get entity @s OnGround') | $(ctl command 'execute if block 0 200 0 #artifacts:rooted_boots_grass')"
ctl wait 100
worn_after=$(food)
sat_after=$(saturation)
rise=$((worn_after - worn_before))
echo "worn: food $worn_before -> $worn_after (+$rise in 100 ticks), saturation $sat_before -> $sat_after"
if [ "$MODE" = control ]; then
    [ "$rise" -le 0 ] || fail "control: the disabled Rooted Boots replenished hunger ($rise)"
    echo "control: the worn boots are off: food stayed $worn_after"
elif [ "$SELFTEST" = 1 ]; then
    [ "$rise" -le 0 ] \
        || fail "selftest: the replenished hunger is asserted absent (selftest, must fail): observed food $worn_before -> $worn_after"
else
    [ "$rise" -ge 4 ] && [ "$rise" -le 6 ] \
        || fail "the worn Rooted Boots replenished $rise food points in 100 ticks, expected 4..6 (one per 20 ticks)"
fi
if [ "$MODE" != control ] && [ "$SELFTEST" != 1 ]; then
    # Heal first: at full hunger a wounded player regenerates, which spends
    # saturation and then food, and would fail "stays 20" for a reason that is
    # not the boots.
    ctl command "effect give @s minecraft:instant_health 1 10" >/dev/null
    ctl wait 5
    # At full food needsFood is false: no more replenishing, and never above 20.
    for n in $(seq 1 30); do
        ctl wait 20
        [ "$(food)" -ge 20 ] && break
    done
    [ "$(food)" = 20 ] || fail "the worn boots never filled the food bar ($(food))"
    ctl wait 100
    [ "$(food)" = 20 ] || fail "food passed 20 ($(food))"
    echo "worn at full: food stayed 20 (needsFood gates the replenish)"
    # The visual evidence, in the same leg: the wearer at full food on the
    # grass block. The frame is read-open against the parsed reads above.
    ctl look-at 0.5 200 0.5 >/dev/null 2>&1 || true
    ctl wait 5
    ctl screenshot "$SHOT_DIR/rooted-boots-grass.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: rooted-boots-grass.png (worn boots on grass, food 20)"
    # Off grass: the block-tag gate.
    ctl command "setblock 0 200 0 minecraft:stone" >/dev/null
    drain_food 15
    stone_before=$(food)
    ctl wait 100
    stone_after=$(food)
    [ "$stone_after" -le "$stone_before" ] \
        || fail "the boots replenished off grass ($stone_before -> $stone_after)"
    echo "stone floor: food $stone_before -> $stone_after (no replenish)"
    ctl command "setblock 0 200 0 minecraft:grass_block" >/dev/null
fi

echo "== Rooted Boots: each replenished food point wears the worn boots 1/400 =="
# 26.3 ItemConfigs.java:796-825: RootedBoots.durability is a
# DurabilityCategory(20 * 20 = 400) whose damagePerFoodPoint defaults to 1;
# ModItems.java:636-649 passes it to ReplenishHungerOnGrass;
# ReplenishHungerOnGrass.Ticker.wornTick calls slot.hurtAndBreak(itemDamage)
# after FoodData.eat(1, 0.5F). The carried pair in the inventory is untouched;
# the worn off-hand stack wears one point per replenish and breaks at 400.
# Equip on stone so no replenish can land during setup, then stand on grass.
ctl command "setblock 0 200 0 minecraft:stone" >/dev/null
clear_all
ctl give artifacts:rooted_boots 1 >/dev/null \
    || fail "cannot give the carried boots for the wear phase"
ctl wait 4
carried_boots_before=$(ctl inventory | jq -r --arg i artifacts:rooted_boots '[.hotbar[], .main[]] | map(select(.item == $i)) | first | .damage // 0')
ctl command "setblock 0 200 0 minecraft:grass_block" >/dev/null
drain_food 13
ctl wait 40
carried_boots_after=$(ctl inventory | jq -r --arg i artifacts:rooted_boots '[.hotbar[], .main[]] | map(select(.item == $i)) | first | .damage // 0')
echo "carried boots after the replenish: damage $carried_boots_before -> $carried_boots_after/400"
[ "$carried_boots_after" = "$carried_boots_before" ] \
    || fail "a merely carried Rooted Boots wore on grass: $carried_boots_before -> $carried_boots_after/400"
ctl command "setblock 0 200 0 minecraft:stone" >/dev/null
drain_food 13
wear artifacts:rooted_boots
[ "$(offhand_max)" = 400 ] \
    || fail "expected the worn boots at max_damage 400, got $(offhand_max)"
[ "$(offhand_damage)" = 0 ] \
    || fail "setup: the freshly worn boots were already worn: $(ctl inventory | jq -rc '.offhand')"
boots_before=$(food)
ctl command "setblock 0 200 0 minecraft:grass_block" >/dev/null
for n in $(seq 1 40); do
    ctl wait 1
    [ "$(offhand_damage)" -ge 1 ] && break
done
boots_after=$(food)
boots_damage=$(offhand_damage)
echo "worn boots after one replenish: offhand damage $boots_damage/400, food $boots_before -> $boots_after"
if [ "$MODE" = control ]; then
    [ "$boots_damage" = 0 ] || fail "control: the disabled boots wore on grass: $boots_damage/400"
    echo "control: the worn boots are off, no wear"
elif [ "$SELFTEST" = 1 ]; then
    [ "$boots_damage" = 0 ] \
        || fail "selftest: the rooted boots wear is asserted absent (selftest, must fail): observed damage $boots_damage/400"
else
    [ "$boots_damage" = 1 ] \
        || fail "expected the worn boots at damage 1/400 after one replenish, got $(ctl inventory | jq -rc '.offhand')"
    [ "$boots_after" -gt "$boots_before" ] \
        || fail "the worn boots wore without replenishing food ($boots_before -> $boots_after)"
    echo "worn boots: offhand '$(ctl inventory | jq -rc '.offhand')'"
    ctl screenshot "$SHOT_DIR/rooted-boots-wear.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: rooted-boots-wear.png (the worn boots at damage 1/400 on grass)"
    # Off grass: no replenish, therefore no wear (the differential).
    ctl command "setblock 0 200 0 minecraft:stone" >/dev/null
    drain_food 15
    stone_before=$(food)
    ctl wait 100
    stone_after=$(food)
    [ "$(offhand_damage)" = 1 ] \
        || fail "the worn boots wore off grass (stone): $(ctl inventory | jq -rc '.offhand')"
    echo "stone floor: food $stone_before -> $stone_after, offhand damage still 1/400 (no replenish, no wear)"
    # Breakage edge: a pair at 399 breaks on its next replenish, emptying the
    # off hand (never a spent 400/400 pair), the direct server write.
    clear_all
    ctl command "item replace entity @s weapon.offhand with artifacts:rooted_boots[minecraft:damage=399] 1" >/dev/null
    ctl wait 4
    [ "$(offhand_item)" = "artifacts:rooted_boots" ] \
        || fail "setup: the 399 boots are not in the off hand: '$(offhand_item)'"
    [ "$(offhand_damage)" = 399 ] \
        || fail "setup: expected the worn boots at damage 399/400, got $(ctl inventory | jq -rc '.offhand')"
    drain_food 13
    edge_food=$(food)
    ctl command "setblock 0 200 0 minecraft:grass_block" >/dev/null
    for n in $(seq 1 60); do
        ctl wait 1
        [ -z "$(offhand_item)" ] && break
    done
    [ -z "$(offhand_item)" ] \
        || fail "the replenish at boots damage 399 did not break them: $(ctl inventory | jq -rc '.offhand')"
    [ "$(food)" -gt "$edge_food" ] \
        || fail "the break replenish did not restore food ($edge_food -> $(food))"
    echo "boots at 399 on grass: offhand '$(ctl inventory | jq -rc '.offhand')', food $edge_food -> $(food)"
fi
ctl command "effect clear @s" >/dev/null 2>&1 || true
clear_all
if [ "$mode_before" = 1 ]; then
    ctl command "gamemode creative" >/dev/null
fi
ctl wait 4

echo "== Onion Ring: eating it grants haste per restored food point =="
# 26.3 ModItems.java:512-524 + ItemConfigs.java:708-723: the ring is edible
# (food nutrition 2) and carries POST_EATING_EFFECTS with a HASTE
# MobEffectProvider; PostEatingEffect.applyEffects restores
# min(nutrition, 20 - food) points and applies the provider once per point:
# duration * 20 * points + 19 ticks, amplifier = level - 1. The e2e config
# pins the level at 1 so the read is amplifier 0; the unit test covers
# upstream's default level 2 -> amplifier 1.
mode_before=$(ctl state | jq -r '.server.game_mode')
ctl command "gamemode survival" >/dev/null
heal_full
# Occupy the off hand: an empty one makes the right click equip the ring.
clear_all
ctl command "item replace entity @s weapon.offhand with minecraft:stick 1" >/dev/null
ctl wait 4
ctl command "effect clear @s" >/dev/null 2>&1 || true
# The control: a plain apple in the same drained state leaves no haste.
drain_food 8
ctl give minecraft:apple 1 >/dev/null || fail "cannot give the apple"
ctl wait 4
hold_item minecraft:apple
apple_before=$(food)
use_item --hold 2.2
ctl wait 10
expect_no_effect haste "a plain apple grants no haste"
[ "$(food)" -gt "$apple_before" ] || fail "the control apple was not eaten"
echo "ate a plain apple: food $apple_before -> $(food)"
# The ring: eaten (the off hand is occupied), it restores 2 and grants haste.
drain_food 8
ctl give artifacts:onion_ring 1 >/dev/null || fail "cannot give the onion ring"
ctl wait 4
hold_item artifacts:onion_ring
ring_before=$(food)
use_item --hold 2.2
ctl wait 10
held_now=$(ctl inventory | jq -rc '.held')
food_after=$(food)
echo "ate the onion ring: held ${held_now}, food $ring_before -> $food_after, effects $(ctl effects | jq -c '.effects.active')"
[ "$(ctl inventory | jq -r '.held.item // ""')" != "artifacts:onion_ring" ] \
    || fail "eating did not consume the onion ring: held '${held_now}'"
[ "$food_after" = "$((ring_before + 2))" ] \
    || fail "the eaten onion ring restored $((food_after - ring_before)) food, expected 2"
dur=$(effect_duration haste)
if [ "$MODE" = control ]; then
    expect_no_effect haste "control: the eaten ring is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_no_effect haste "selftest: the eaten ring's haste is asserted absent (selftest, must fail)"
else
    expect_effect haste 0 "the eaten onion ring grants haste"
    [ -n "$dur" ] && [ "$dur" -ge 200 ] && [ "$dur" -le 259 ] \
        || fail "the haste duration ${dur:-nothing}t is not ~2 x 6 s (259 at apply, some spent before the read)"
fi
# The worn ring: the provider comes from the off-hand equipment, so eating
# an apple (nutrition 4) with the ring worn applies its 4 points.
ctl command "effect clear @s" >/dev/null 2>&1 || true
ctl wait 2
ctl command "item replace entity @s weapon.offhand with artifacts:onion_ring 1" >/dev/null
ctl wait 4
[ "$(offhand_item)" = "artifacts:onion_ring" ] \
    || fail "the off hand did not take the onion ring: '$(offhand_item)'"
echo "worn: $(offhand_item)"
drain_food 8
ctl give minecraft:apple 1 >/dev/null || fail "cannot give the apple"
ctl wait 4
hold_item minecraft:apple
use_item --hold 2.2
ctl wait 10
worn_dur=$(effect_duration haste)
echo "ate an apple with the ring worn: haste amplifier $(effect_amplifier haste | sed 's/^$/none/'), duration ${worn_dur:-none}t"
# The ring's wear: ItemConfigs.java:708-723 TriggerBasedDurabilityCategory(640),
# damagePerActivation 1 (ItemConfigs.java:1341-1355); PostEatingEffect.applyEffects
# hurts the stack carrying the component once per activation. The port's worn slot
# is the off hand, so the worn ring takes 1 per haste application and breaks at 640.
ring_damage=$(offhand_damage)
ring_max=$(offhand_max)
echo "worn ring after the apple: offhand damage $ring_damage/${ring_max:-none}, offhand '$(ctl inventory | jq -rc '.offhand')'"
if [ "$MODE" = control ]; then
    [ "$ring_damage" = 0 ] \
        || fail "control: the disabled ring does not wear: expected 0/640, got $ring_damage"
elif [ "$SELFTEST" = 1 ]; then
    [ "$ring_damage" != 1 ] \
        || fail "selftest: the ring wear is asserted absent (selftest, must fail): observed damage $ring_damage/640"
else
    [ "$ring_max" = 640 ] || fail "the worn ring's max damage is ${ring_max:-none}, expected 640"
    [ "$ring_damage" = 1 ] || fail "the worn ring's damage after one apple is $ring_damage, expected 1/640"
fi
if [ "$MODE" = control ]; then
    expect_no_effect haste "control: the worn ring is off"
elif [ "$SELFTEST" = 1 ]; then
    expect_no_effect haste "selftest: the worn ring's haste is asserted absent (selftest, must fail)"
else
    expect_effect haste 0 "the worn onion ring grants haste on an apple"
    [ -n "$worn_dur" ] && [ "$worn_dur" -ge 400 ] && [ "$worn_dur" -le 499 ] \
        || fail "the worn ring's haste duration ${worn_dur:-nothing}t is not ~4 x 6 s (499 at apply, some spent before the read)"
fi
ctl screenshot "$SHOT_DIR/onion-ring-haste.png" \
    || fail "the screenshot leg captured no frame (offscreen)"
echo "screenshot: onion-ring-haste.png (the ring worn, haste active after the apple)"
# Break edge: at 639 the next activation wears the last point and breaks the ring -
# the off hand is emptied, never left holding a spent 640/640 stack.
ctl command "effect clear @s" >/dev/null 2>&1 || true
ctl command "item replace entity @s weapon.offhand with artifacts:onion_ring[minecraft:damage=639] 1" >/dev/null
ctl wait 4
[ "$(offhand_damage)" = 639 ] \
    || fail "setup: expected the worn ring at damage 639/640, got '$(ctl inventory | jq -rc '.offhand')'"
drain_food 8
ctl give minecraft:apple 1 >/dev/null || fail "cannot give the apple for the break leg"
ctl wait 4
hold_item minecraft:apple
use_item --hold 2.2
ctl wait 10
echo "eat at ring damage 639: offhand '$(ctl inventory | jq -rc '.offhand')'"
if [ "$MODE" = control ]; then
    [ "$(offhand_damage)" = 639 ] \
        || fail "control: the disabled ring does not wear: expected 639, got $(offhand_damage)"
else
    [ -z "$(offhand_item)" ] \
        || fail "the eat at damage 639 did not break the ring: offhand '$(ctl inventory | jq -rc '.offhand')'"
fi
ctl command "effect clear @s" >/dev/null 2>&1 || true
clear_all
if [ "$mode_before" = 1 ]; then
    ctl command "gamemode creative" >/dev/null
fi
ctl wait 4

echo "== Chorus Totem: a fatal hit is replaced by a random teleport and a heal =="
# 26.3 ModItems.java:423-437: the delayed DEATH_PROTECTION component carries
# [ClearAllStatusEffects, TeleportRandomly(32), Heal(healthRestored)];
# ItemConfigs.ChorusTotem gates it on `enabled` (true) with `healthRestored`
# (9). The LivingEntityMixin replaces checkTotemDeathProtection for an
# equipped totem unless the killing damage is in
# #minecraft:bypasses_invulnerability (out_of_world, generic_kill): health 1,
# then the effects, and the totem is consumed. The port resolves it at
# living_death - the exact lethal moment, with a server host - reading the
# worn off hand directly.
mode_before=$(ctl state | jq -r '.server.game_mode')
difficulty_before=$(ctl state | jq -r '.server.difficulty // "normal"')
ctl command "gamemode survival" >/dev/null
# Normal difficulty: peaceful regenerates health every second and would move
# the health read after the save. At food 10 nothing regenerates.
ctl command "difficulty normal" >/dev/null
ctl command "time set 6000" >/dev/null
# A wide floor under the random teleport: a 32 diameter offset (+/- 16) plus
# the pin's own +/- 8 landing search stays inside +/- 32.
ctl command "fill -32 200 -32 32 200 32 minecraft:stone" >/dev/null
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl wait 10
position() { ctl state | jq -c '.player.position'; }
# The death screen is the read for "the hit killed"; respawn and come back.
respawn_after_death() { # LABEL
    local screen
    screen=$(ctl state | jq -r '.screen')
    [ "$screen" = "dead" ] \
        || fail "$1: the fatal hit did not kill (screen '$screen', health $(health))"
    echo "$1: the fatal hit killed the player (death screen)"
    ctl respawn >/dev/null
    ctl wait 25
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 5
}
clear_all
heal_full
drain_food 10
# Carried is not worn: the same totem in the main inventory saves nothing.
ctl give artifacts:chorus_totem 1 >/dev/null || fail "cannot give the chorus totem"
ctl wait 4
[ -z "$(offhand_item)" ] || fail "the carried totem is already in the off hand"
ctl command "effect give @s minecraft:speed 30 0" >/dev/null
damage 100 magic
respawn_after_death "carried"
clear_all
heal_full
drain_food 10
# Aim at the sky: a crosshair on a block captures the right click.
ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
ctl wait 3
wear artifacts:chorus_totem
ctl command "effect give @s minecraft:speed 30 0" >/dev/null
ctl wait 5
expect_effect speed 0 "the known effect is on before the hit"
pos_before=$(position)
damage 100 magic
ctl wait 5
pos_after=$(position)
screen=$(ctl state | jq -r '.screen')
saved_health=$(health)
if [ "$MODE" = control ]; then
    respawn_after_death "control (disabled)"
    echo "control: the disabled totem saved nothing"
elif [ "$SELFTEST" = 1 ]; then
    [ "$screen" = "dead" ] \
        || fail "selftest: the death-protected hit is asserted absent (selftest, must fail): observed health $saved_health after the fatal hit"
else
    [ "$screen" != "dead" ] || fail "the worn totem did not save the player (death screen)"
    awk -v h="$saved_health" 'BEGIN { exit !(h >= 9.9 && h <= 10.1) }' \
        || fail "the worn totem restored $saved_health health, expected 10 (1 + healthRestored 9)"
    expect_no_effect speed "the totem cleared the effects"
    [ "$pos_before" != "$pos_after" ] \
        || fail "the totem did not teleport the player (position $pos_after)"
    echo "worn: survived at health $saved_health, effects cleared, position $pos_before -> $pos_after"
    [ -z "$(offhand_item)" ] || fail "the totem was not consumed: off hand '$(offhand_item)'"
    echo "worn: the totem was consumed"
    # The visual evidence, in the same leg: alive at half health, no effect
    # icons, empty off hand.
    ctl look-at 0.5 200 0.5 >/dev/null 2>&1 || true
    ctl wait 5
    ctl screenshot "$SHOT_DIR/chorus-totem-saved.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: chorus-totem-saved.png (after the totem save)"
fi
ctl command "difficulty $difficulty_before" >/dev/null
ctl command "tp @s 0.5 201 0.5" >/dev/null
if [ "$mode_before" = 1 ]; then
    ctl command "gamemode creative" >/dev/null
fi
ctl command "effect clear @s" >/dev/null 2>&1 || true
clear_all
ctl wait 4

echo "== Strider Shoes: hot floor damage is cancelled while worn =="
# 26.3 ModItems.java:650-663 + ItemConfigs.StriderShoes: the DAMAGE_IMMUNITY
# component is DamageImmunity(cancelHotFloorDamage, #minecraft:burn_from_stepping,
# ALWAYS) and isInvulnerableTo returns true for it, so the hit is refused
# entirely; the port answers the same question at living_incoming_damage. The
# lava-walking half (FLUID_COLLISION) is not carried: the pin has no fluid
# collision surface.
mode_before=$(ctl state | jq -r '.server.game_mode')
ctl command "gamemode survival" >/dev/null
ctl command "tp @s 0.5 201 0.5" >/dev/null
# Below 18 the player regenerates no health, so a read after a hit is the hit's.
drain_food 10
heal_full
clear_all
ctl give artifacts:strider_shoes 1 >/dev/null || fail "cannot give the strider shoes"
ctl wait 4
[ -z "$(offhand_item)" ] || fail "the carried strider shoes are already in the off hand"
read_health() { health | awk '{printf "%.0f", $1}'; }
heal_full
carried_before=$(read_health)
damage 3 hot_floor
carried_after=$(read_health)
[ "$carried_after" -lt "$carried_before" ] \
    || fail "carried: a hot floor hit did not hurt ($carried_before -> $carried_after)"
echo "carried: health $carried_before -> $carried_after (hot floor hurts)"
heal_full
ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
ctl wait 3
wear artifacts:strider_shoes
heal_full
worn_before=$(read_health)
damage 3 hot_floor
worn_after=$(read_health)
if [ "$MODE" = control ]; then
    [ "$worn_after" -lt "$worn_before" ] \
        || fail "control: the disabled Strider Shoes cancelled the hit ($worn_before -> $worn_after)"
    echo "control: the worn shoes are off: health $worn_before -> $worn_after"
elif [ "$SELFTEST" = 1 ]; then
    [ "$worn_after" -lt "$worn_before" ] \
        || fail "selftest: the hot-floor immunity is asserted absent (selftest, must fail): observed health $worn_before -> $worn_after"
else
    [ "$worn_after" = "$worn_before" ] \
        || fail "worn: the hot floor hit was not cancelled ($worn_before -> $worn_after)"
    echo "worn: health stayed $worn_after (hot floor cancelled)"
    # The cancel is the tag's, not blanket invulnerability: magic still hurts.
    damage 3 magic
    after_magic=$(read_health)
    [ "$after_magic" -lt "$worn_after" ] \
        || fail "worn: a magic hit was cancelled too ($worn_after -> $after_magic)"
    echo "worn: a magic hit still hurts ($worn_after -> $after_magic)"
    # The game's own source of the tag: standing on a magma block.
    heal_full
    ctl command "setblock 0 200 0 minecraft:magma_block" >/dev/null
    ctl wait 5
    [ "$(ctl block 0 200 0 | jq -r '.block // ""')" = "minecraft:magma_block" ] \
        || fail "the magma block under the player did not place"
    magma_before=$(read_health)
    ctl wait 40
    magma_after=$(read_health)
    [ "$magma_after" = "$magma_before" ] \
        || fail "standing on magma hurt through the worn shoes ($magma_before -> $magma_after)"
    echo "worn on magma: health stayed $magma_after (the game's own hot floor source)"
    # The visual evidence, in the same leg.
    ctl look-at 0.5 200 0.5 >/dev/null 2>&1 || true
    ctl wait 5
    ctl screenshot "$SHOT_DIR/strider-shoes-magma.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: strider-shoes-magma.png (worn shoes over magma)"
fi
ctl command "setblock 0 200 0 minecraft:stone" >/dev/null
if [ "$mode_before" = 1 ]; then
    ctl command "gamemode creative" >/dev/null
fi
clear_all
ctl wait 4

echo "== Fire Gauntlet: a melee hit ignites the target while worn =="
# 26.3 ModItems.java:476-481 + ArtifactHooks.onAttackBurningLivingHurt: a
# melee hurt from an attacker carrying ATTACK_BURNING_DURATION ignites a
# non-fire-immune victim for (int) fireDuration seconds (default 8). The
# attribute is the mod's own and the pin registers no mod attributes, so the
# port applies the duration directly to the target on the worn attack. The
# victim's Fire NBT is the read (the flame pendant's attacker read); a blaze
# is the fire-immune differential.
gauntlet_cow() {
    ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
    ctl wait 25
    ctl command "summon minecraft:cow 2.5 201 0.5 {NoAI:1b}" >/dev/null
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 5
    cow=$(ctl entities 6 cow 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:cow" and .health > 0) | .id] | first // empty')
    [ -n "$cow" ] || fail "no live cow at the summon point for the fire gauntlet leg"
}
attack_gauntlet_cow() { # LABEL
    local i err
    gauntlet_cow
    for i in 1 2 3; do
        if err=$(ctl attack "$cow" 2>&1); then
            echo "attack $i ok: $err"
            return 0
        fi
        echo "attack $i failed: $err"
        gauntlet_cow
        ctl wait 15
    done
    fail "$1: the swing missed the cow: $err"
}
clear_all
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl give artifacts:fire_gauntlet 1 >/dev/null || fail "cannot give the fire gauntlet"
ctl wait 4
[ -z "$(offhand_item)" ] || fail "the carried gauntlet is already in the off hand"
attack_gauntlet_cow "carried gauntlet"
ctl wait 5
fire_carried=$(entity_fire "@e[type=minecraft:cow,limit=1]")
[ "${fire_carried:-0}" = 0 ] \
    || fail "carried: the cow burned (Fire '${fire_carried:-0}') without the gauntlet worn"
echo "carried: cow Fire '${fire_carried:-0}' (no ignite)"
ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
ctl wait 3
wear artifacts:fire_gauntlet
attack_gauntlet_cow "worn gauntlet"
ctl wait 2
fire_worn=$(entity_fire "@e[type=minecraft:cow,limit=1]")
if [ "$MODE" = control ]; then
    [ "${fire_worn:-0}" = 0 ] \
        || fail "control: the disabled gauntlet ignited the cow (Fire '${fire_worn:-0}')"
    echo "control: the worn gauntlet is off, cow Fire '${fire_worn:-0}'"
elif [ "$SELFTEST" = 1 ]; then
    [ "${fire_worn:-0}" = 0 ] \
        || fail "selftest: the cow's fire ticks are asserted absent (selftest, must fail): observed Fire '${fire_worn:-0}'"
else
    [ "${fire_worn:-0}" -gt 100 ] && [ "${fire_worn:-0}" -le 160 ] \
        || fail "worn: the cow's Fire is '${fire_worn:-0}', expected about 160 (8 s)"
    echo "worn: cow ignited, Fire ${fire_worn}t (160 at the hit)"
    # The visual evidence, in the same leg, while the cow still burns.
    ctl look-at 2.5 201 0.5 >/dev/null 2>&1 || true
    ctl wait 5
    ctl screenshot "$SHOT_DIR/fire-gauntlet-burn.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: fire-gauntlet-burn.png (the burning cow beside the wearer)"
    # The fire-immune differential: a blaze is immune, so the same hit sets
    # nothing. Same two-block reach spot as the cow.
    ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
    ctl command "kill @e[type=minecraft:blaze]" >/dev/null 2>&1 || true
    ctl wait 25
    ctl command "summon minecraft:blaze 2.5 201 0.5 {NoAI:1b}" >/dev/null
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 5
    blaze=$(ctl entities 8 blaze 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:blaze") | .id] | first // empty')
    [ -n "$blaze" ] || fail "no blaze at the summon point for the fire-immune differential"
    ctl attack "$blaze" >/dev/null || fail "the swing missed the blaze"
    ctl wait 3
    fire_blaze=$(entity_fire "@e[type=minecraft:blaze,limit=1]")
    [ "${fire_blaze:-0}" = 0 ] \
        || fail "a fire-immune blaze was ignited (Fire '${fire_blaze:-0}')"
    echo "fire-immune: blaze Fire '${fire_blaze:-0}' (not ignited)"
fi
ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl command "kill @e[type=minecraft:blaze]" >/dev/null 2>&1 || true
clear_all
ctl wait 4

echo "== Fire Gauntlet: melee attacks wear the worn gauntlet 1 per attack (0.2.48) =="
# Upstream: FireGauntlet.durability = AttackBasedDurabilityCategory(1500)
# (ItemConfigs.java:504-515), damagePerAttack defaults to 1
# (ItemConfigs.java:1358-1372), ModItems.java:475-481 damageOnMeleeAttack, and
# ArtifactHooks.damageItemsWhenAttacking (:263-272) hurts every equipped stack
# carrying the component on a melee hit. The port's worn slot is the off hand,
# so a landed hit wears the worn gauntlet by one and the hit at 1499 breaks it.
if [ "$MODE" != control ]; then
    heal_full
    clear_all
    ctl give artifacts:fire_gauntlet 1 >/dev/null || fail "cannot give the fire gauntlet"
    ctl wait 4
    hold_item artifacts:fire_gauntlet
    attack_gauntlet_cow "held gauntlet"
    ctl wait 8
    held_dmg=$(ctl inventory | jq -r '.held.damage // 0')
    echo "attack with gauntlet held (not worn): held damage $held_dmg/1500, held '$(ctl inventory | jq -rc '.held')'"
    [ "$held_dmg" = 0 ] \
        || fail "a merely held Fire Gauntlet wore on attack: damage $held_dmg/1500, expected 0"
    wear artifacts:fire_gauntlet
    [ "$(offhand_max)" = 1500 ] \
        || fail "the worn gauntlet's max damage is $(offhand_max), expected 1500"
    [ "$(offhand_damage)" = 0 ] \
        || fail "setup: freshly worn gauntlet already shows damage $(offhand_damage)/1500"
    for i in 1 2 3; do
        attack_gauntlet_cow "worn gauntlet swing $i"
        ctl wait 8
    done
    worn_dmg=$(offhand_damage)
    echo "three worn-gauntlet attacks: offhand damage $worn_dmg/1500, offhand '$(ctl inventory | jq -rc '.offhand')'"
    if [ "$SELFTEST" = 1 ]; then
        [ "$worn_dmg" != 3 ] \
            || fail "selftest: the gauntlet wear is asserted absent (selftest, must fail): observed damage $worn_dmg/1500"
    else
        [ "$worn_dmg" = 3 ] \
            || fail "expected worn gauntlet damage 3/1500 after 3 attacks, got $worn_dmg"
        ctl screenshot "$SHOT_DIR/fire-gauntlet-wear.png" \
            || fail "the screenshot leg captured no frame (offscreen)"
        echo "screenshot: fire-gauntlet-wear.png (the gauntlet worn after three attacks, damage 3/1500)"
        # Break edge: the hit at 1499 wears the last point and empties the off
        # hand, never leaving a spent 1500/1500 stack.
        clear_all
        give_reply=$(ctl command "give @s artifacts:fire_gauntlet[minecraft:damage=1499] 1" 2>&1) || true
        echo "give worn gauntlet: $give_reply"
        ctl wait 4
        hold_item artifacts:fire_gauntlet
        [ "$(ctl inventory | jq -r '.held.damage // 0')" = 1499 ] \
            || fail "setup: expected held gauntlet at damage 1499/1500, got $(ctl inventory | jq -rc '.held')"
        use_item
        ctl wait 6
        [ "$(offhand_item)" = "artifacts:fire_gauntlet" ] \
            || fail "setup: right-click did not wear the 1499 gauntlet: off hand '$(offhand_item)'"
        attack_gauntlet_cow "breaking swing"
        ctl wait 8
        echo "attack at damage 1499: offhand '$(ctl inventory | jq -rc '.offhand')'"
        [ -z "$(offhand_item)" ] \
            || fail "the attack at damage 1499 did not break the gauntlet: offhand '$(offhand_item)' damage $(offhand_damage)/1500"
        clear_all
    fi
fi

echo "== Power Glove: melee attacks wear the worn glove 1 per attack (0.2.61) =="
# Upstream: PowerGlove.durability = AttackBasedDurabilityCategory(1500)
# (ItemConfigs.java:783-794), damagePerAttack defaults to 1
# (ItemConfigs.java:1358-1372), ModItems.java:468-474 damageOnMeleeAttack, and
# ArtifactHooks.damageItemsWhenAttacking (:263-272) hurts every equipped stack
# carrying the component on a melee hit. The port's worn slot is the off hand,
# so a landed hit wears the worn glove by one and the hit at 1499 breaks it.
if [ "$MODE" != control ]; then
    heal_full
    clear_all
    ctl give artifacts:power_glove 1 >/dev/null || fail "cannot give the power glove"
    ctl wait 4
    hold_item artifacts:power_glove
    attack_gauntlet_cow "held glove"
    ctl wait 8
    held_dmg=$(ctl inventory | jq -r '.held.damage // 0')
    echo "attack with glove held (not worn): held damage $held_dmg/1500, held '$(ctl inventory | jq -rc '.held')'"
    [ "$held_dmg" = 0 ] \
        || fail "a merely held Power Glove wore on attack: damage $held_dmg/1500, expected 0"
    wear artifacts:power_glove
    [ "$(offhand_max)" = 1500 ] \
        || fail "the worn glove's max damage is $(offhand_max), expected 1500"
    [ "$(offhand_damage)" = 0 ] \
        || fail "setup: freshly worn glove already shows damage $(offhand_damage)/1500"
    for i in 1 2 3; do
        attack_gauntlet_cow "worn glove swing $i"
        ctl wait 8
    done
    worn_dmg=$(offhand_damage)
    echo "three worn-glove attacks: offhand damage $worn_dmg/1500, offhand '$(ctl inventory | jq -rc '.offhand')'"
    if [ "$SELFTEST" = 1 ]; then
        [ "$worn_dmg" != 3 ] \
            || fail "selftest: the power glove wear is asserted absent (selftest, must fail): observed damage $worn_dmg/1500"
    else
        [ "$worn_dmg" = 3 ] \
            || fail "expected worn power glove damage 3/1500 after 3 attacks, got $worn_dmg"
        ctl screenshot "$SHOT_DIR/power-glove-wear.png" \
            || fail "the screenshot leg captured no frame (offscreen)"
        echo "screenshot: power-glove-wear.png (the glove worn after three attacks, damage 3/1500)"
        # Break edge: the hit at 1499 wears the last point and empties the off
        # hand, never leaving a spent 1500/1500 stack.
        clear_all
        give_reply=$(ctl command "give @s artifacts:power_glove[minecraft:damage=1499] 1" 2>&1) || true
        echo "give worn glove: $give_reply"
        ctl wait 4
        hold_item artifacts:power_glove
        [ "$(ctl inventory | jq -r '.held.damage // 0')" = 1499 ] \
            || fail "setup: expected held glove at damage 1499/1500, got $(ctl inventory | jq -rc '.held')"
        use_item
        ctl wait 6
        [ "$(offhand_item)" = "artifacts:power_glove" ] \
            || fail "setup: right-click did not wear the 1499 glove: off hand '$(offhand_item)'"
        attack_gauntlet_cow "breaking swing"
        ctl wait 8
        echo "attack at damage 1499: offhand '$(ctl inventory | jq -rc '.offhand')'"
        [ -z "$(offhand_item)" ] \
            || fail "the attack at damage 1499 did not break the glove: offhand '$(offhand_item)' damage $(offhand_damage)/1500"
        clear_all
    fi
fi

echo "== Withered Bracelet: a melee hit withers the target while worn =="
# 26.3 ModItems.java:538-554 + AttackEffect.onLivingHurt: a melee hurt from a
# wearer carrying ATTACK_EFFECTS rolls witherChance (default 0.3) and adds
# MobEffectProvider(WITHER, witherLevel 2, witherDuration 8 s) to the target,
# then starts the item cooldown. `ctl effects` reads the player only, so the
# victim's active_effects NBT is the read (the Fire Gauntlet's `data get entity`
# route); a vanilla /effect give proves the route first.
bracelet_cow() {
    ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
    ctl wait 25
    ctl command "summon minecraft:cow 2.5 201 0.5 {NoAI:1b}" >/dev/null
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 5
    cow=$(ctl entities 6 cow 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:cow" and .health > 0) | .id] | first // empty')
    [ -n "$cow" ] || fail "no live cow at the summon point for the withered bracelet leg"
}
attack_bracelet_cow() { # LABEL
    local i err
    bracelet_cow
    for i in 1 2 3; do
        if err=$(ctl attack "$cow" 2>&1); then
            echo "attack $i ok: $err"
            return 0
        fi
        echo "attack $i failed: $err"
        bracelet_cow
        ctl wait 15
    done
    fail "$1: the swing missed the cow: $err"
}
# The victim's active effects NBT as the game prints it, or empty.
entity_effects() { # SELECTOR
    ctl command "data get entity $1 active_effects" | jq -r '.chat[]?' | head -1
}
clear_all
ctl command "tp @s 0.5 201 0.5" >/dev/null
# The read route: a vanilla wither on a cow is visible in active_effects.
bracelet_cow
ctl command "effect give @e[type=minecraft:cow,limit=1] minecraft:wither 5 0" >/dev/null
ctl wait 2
vanilla_effects=$(entity_effects "@e[type=minecraft:cow,limit=1]")
printf '%s' "$vanilla_effects" | grep -q 'wither' \
    || fail "the vanilla wither control is not readable: '$vanilla_effects'"
echo "vanilla control: $vanilla_effects"
ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25

ctl give artifacts:withered_bracelet 1 >/dev/null || fail "cannot give the withered bracelet"
ctl wait 4
[ -z "$(offhand_item)" ] || fail "the carried bracelet is already in the off hand"
attack_bracelet_cow "carried bracelet"
ctl wait 5
carried_effects=$(entity_effects "@e[type=minecraft:cow,limit=1]")
if printf '%s' "$carried_effects" | grep -q 'wither'; then
    fail "carried: the cow withered without the bracelet worn: '$carried_effects'"
fi
echo "carried: no wither ('$carried_effects')"
# 26.3 ItemConfigs.java:1219 + AttackEffect.onLivingHurt (:48-55): the wear is
# the AttackEffect's `itemDamage` (damagePerActivation, default 1) hurtAndBreak
# in the same branch that adds the wither. A carried bracelet is not the worn
# stack and takes nothing.
hold_item artifacts:withered_bracelet
carried_wear=$(ctl inventory | jq -r '.held.damage // 0')
carried_max=$(ctl inventory | jq -r '.held.max_damage // 0')
echo "carried bracelet after the attack: held damage $carried_wear/$carried_max"
[ "$carried_max" = 450 ] \
    || fail "the carried withered bracelet's max_damage is $carried_max, expected 450"
[ "$carried_wear" = 0 ] \
    || fail "a merely carried Withered Bracelet wore on the attack: damage $carried_wear/450, expected 0"
ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
ctl wait 3
wear artifacts:withered_bracelet
attack_bracelet_cow "worn bracelet"
ctl wait 2
worn_effects=$(entity_effects "@e[type=minecraft:cow,limit=1]")
if [ "$MODE" = control ]; then
    if printf '%s' "$worn_effects" | grep -q 'wither'; then
        fail "control: the disabled bracelet withered the cow: '$worn_effects'"
    fi
    echo "control: the worn bracelet is off, no wither ('$worn_effects')"
elif [ "$SELFTEST" = 1 ]; then
    if printf '%s' "$worn_effects" | grep -q 'wither'; then
        fail "selftest: the cow's wither effect is asserted absent (selftest, must fail): observed '$worn_effects'"
    fi
    bracelet_selftest=$(offhand_damage)
    [ "$bracelet_selftest" = 0 ] \
        || fail "selftest: the withered bracelet wear is asserted absent (selftest, must fail): observed damage $bracelet_selftest/450"
else
    printf '%s' "$worn_effects" | grep -q 'minecraft:wither' \
        || fail "worn: the cow has no wither effect: '$worn_effects'"
    amplifier=$(printf '%s' "$worn_effects" | grep -oE 'amplifier: *[0-9]+' | head -1 | grep -oE '[0-9]+')
    [ "$amplifier" = 1 ] || fail "worn: wither amplifier is '${amplifier:-none}', expected 1 (level 2)"
    duration=$(printf '%s' "$worn_effects" | grep -oE 'duration: *[0-9]+' | head -1 | grep -oE '[0-9]+')
    if [ -z "$duration" ] || [ "$duration" -le 100 ] || [ "$duration" -gt 179 ]; then
        fail "worn: wither duration is '${duration:-none}', expected just under 179 (8 s)"
    fi
    echo "worn: cow withered, amplifier $amplifier, duration ${duration}t (179 at the hit)"
    worn_wear=$(offhand_damage)
    worn_max=$(offhand_max)
    echo "worn bracelet after the wither application: offhand damage $worn_wear/$worn_max, offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ "$worn_max" = 450 ] \
        || fail "the worn withered bracelet's max_damage is $worn_max, expected 450"
    [ "$worn_wear" = 1 ] \
        || fail "expected the worn bracelet at damage 1/450 after one wither application, got $worn_wear"
    # The visual evidence, in the same leg, while the cow still withers.
    ctl look-at 2.5 201 0.5 >/dev/null 2>&1 || true
    ctl wait 3
    ctl screenshot "$SHOT_DIR/withered-bracelet-wither.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: withered-bracelet-wither.png (the withered cow beside the wearer)"
    # Breakage edge: a bracelet at damage 449 breaks on its next wither
    # application, emptying the off hand (never a spent 450/450 stack).
    # The 449 stack goes into the worn slot by a direct server write:
    # right-clicking a pre-damaged bracelet into the off hand left both hands
    # empty in runs 51392062074/51406059120 (main cleared, off-hand write not
    # landed), which is recorded as an open equip-path finding, not this
    # slice's rule.
    clear_all
    ctl command "item replace entity @s weapon.offhand with artifacts:withered_bracelet[minecraft:damage=449] 1" >/dev/null
    ctl wait 4
    [ "$(offhand_item)" = "artifacts:withered_bracelet" ] \
        || fail "setup: the 449 bracelet is not in the off hand: '$(offhand_item)'"
    [ "$(offhand_damage)" = 449 ] \
        || fail "setup: expected the worn bracelet at damage 449/450, got $(ctl inventory | jq -rc '.offhand')"
    attack_bracelet_cow "bracelet at 449"
    ctl wait 5
    echo "wither application at bracelet damage 449: offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ -z "$(offhand_item)" ] \
        || fail "the wither application at damage 449 did not break the withered bracelet: offhand '$(offhand_item)' damage $(ctl inventory | jq -r '.offhand.damage // 0')/450"
fi
ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
clear_all
ctl wait 4

echo "== Lucky Scarf: the fortune level a block's loot table reads is raised while worn =="
# 26.3 ModItems.java:217-224 + ItemConfigs.java:653-676: the scarf carries an
# EnchantmentLevelModifier(FORTUNE, fortuneLevelBonus 1); the ApplyBonusCount /
# BonusLevelTableCondition mixins add that sum to the level a block's loot table
# reads for the wearer. gravel.json's table_bonus chances are
# [0.1, 0.14285715, 0.25, 1.0]: a fortune-2 pickaxe turns gravel into flint a
# quarter of the time, and 2 + 1 levels make it certain. `/loot give @s mine
# <pos> mainhand` rolls the gravel table with the held tool and the player as
# THIS_ENTITY - the same block-table read a real break does, without a drop to
# chase.
SCARF_ROLLS=12
scarf_pick() {
    ctl give minecraft:diamond_pickaxe 1 >/dev/null || fail "cannot give the pickaxe"
    ctl wait 4
    hold_item minecraft:diamond_pickaxe
    ctl command "enchant @s minecraft:fortune 2" >/dev/null \
        || fail "cannot enchant the held pickaxe with fortune 2"
    ctl wait 3
    local held
    held=$(ctl command "data get entity @s SelectedItem" | jq -r '.chat[]?' | head -1)
    printf '%s' "$held" | grep -q 'fortune' \
        || fail "the held pickaxe carries no fortune: $held"
    echo "held: diamond pickaxe with fortune 2"
}
scarf_rolls() { # LABEL
    local i label=$1
    ctl command "clear @s minecraft:flint" >/dev/null
    ctl command "clear @s minecraft:gravel" >/dev/null
    ctl command "setblock 1 201 1 minecraft:gravel" >/dev/null
    ctl wait 2
    for i in $(seq 1 $SCARF_ROLLS); do
        ctl command "loot give @s mine 1 201 1 mainhand" >/dev/null \
            || fail "$label: loot roll $i failed"
    done
    ctl wait 3
    flint=$(item_count minecraft:flint)
    gravel=$(item_count minecraft:gravel)
    echo "$label: $SCARF_ROLLS gravel-table rolls -> flint $flint, gravel $gravel"
}
clear_all
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
ctl wait 3
ctl give artifacts:lucky_scarf 1 >/dev/null || fail "cannot give the lucky scarf"
ctl wait 4
scarf_pick
scarf_rolls "carried scarf"
# At fortune 2 a run of all flint has probability 0.25^12 (~6e-8): a carried
# scarf that raised the level would make it all flint every time.
[ "$gravel" -ge 1 ] || fail "carried: 12 rolls at fortune 2 gave no gravel (all flint) - the scarf raised the level without being worn"
ctl command "setblock 1 201 1 minecraft:air" >/dev/null 2>&1 || true
wear artifacts:lucky_scarf
scarf_pick
scarf_rolls "worn scarf"
if [ "$MODE" = control ]; then
    [ "$gravel" -ge 1 ] || fail "control: the disabled scarf raised the level (all flint)"
    echo "control: the worn scarf is off, fortune stayed 2 (gravel $gravel)"
elif [ "$SELFTEST" = 1 ]; then
    [ "$gravel" -ge 1 ] || fail "selftest: the raised fortune level is asserted absent (selftest, must fail): all $SCARF_ROLLS rolls gave flint"
else
    [ "$flint" = "$SCARF_ROLLS" ] || fail "worn: fortune 3 makes flint certain, got flint $flint of $SCARF_ROLLS (gravel $gravel)"
    echo "worn: $flint/$SCARF_ROLLS flint (fortune 3 is certain)"
    ctl look-at 0.5 201 0.5 >/dev/null 2>&1 || true
    ctl wait 2
    ctl screenshot "$SHOT_DIR/lucky-scarf-loot.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: lucky-scarf-loot.png (the wearer beside the gravel block)"
fi
ctl command "setblock 1 201 1 minecraft:air" >/dev/null 2>&1 || true
clear_all
ctl wait 4

echo "== Lucky Scarf: mining an ore wears the worn scarf 1/256 =="
# 26.3 ItemConfigs.java:653-674: LuckyScarf.durability is a
# DurabilityCategory(256) with damagePerOreMined 1; ModItems.java:217-224
# attaches damageOnOreMined, a DamageOnBlockMined gated on ModTags.ORES
# (#c:ores), and DamageOnBlockMined.onBlockBroken hurts every equipped stack
# carrying it when the broken state is in the tag. A real survival break (the
# Pickaxe Heater leg's route), the off-hand damage read back. The mode and
# difficulty are restored afterwards: a later phase (the Warp Drive's pearl
# damage) relies on the inherited survival mode, and a leaked creative mode
# makes /damage refuse ("Target is invulnerable", measured run 51432053707).
mode_before=$(ctl state | jq -r '.server.game_mode')
difficulty_before=$(ctl state | jq -r '.server.difficulty // "normal"')
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl command "difficulty peaceful" >/dev/null
ctl command "gamemode survival" >/dev/null
ctl wait 3
clear_all
ctl give minecraft:diamond_pickaxe 1 >/dev/null \
    || fail "cannot give the pickaxe for the scarf wear"
ctl wait 4
hold_item minecraft:diamond_pickaxe
carried_damage() { # ITEM: the first matching stack in the hotbar or main inventory
    ctl inventory \
        | jq -r --arg i "$1" '[.hotbar[], .main[]] | map(select(.item == $i)) | first | .damage // 0'
}
mine_block() { # X Z BLOCK LABEL
    ctl command "setblock $1 201 $2 $3" >/dev/null || fail "$4: cannot place $3"
    ctl wait 2
    [ "$(ctl block "$1" 201 "$2" | jq -r '.block // ""')" = "$3" ] \
        || fail "$4: $3 did not place at $1 201 $2"
    ctl look-at-block "$1" 201 "$2" >/dev/null 2>&1 || true
    ctl break "$1" 201 "$2" --timeout 60 >/dev/null || fail "$4: cannot break $3"
    ctl wait 5
    echo "$4: block now $(ctl block "$1" 201 "$2" | jq -r '.block // "?"')"
}
ctl give artifacts:lucky_scarf 1 >/dev/null \
    || fail "cannot give the lucky scarf for the wear phase"
ctl wait 4
scarf_carried_before=$(carried_damage artifacts:lucky_scarf)
mine_block 1 1 minecraft:coal_ore "carried scarf, coal ore"
scarf_carried_after=$(carried_damage artifacts:lucky_scarf)
echo "carried scarf after the ore: damage $scarf_carried_before -> $scarf_carried_after/256"
[ "$scarf_carried_after" = 0 ] \
    || fail "a merely carried Lucky Scarf wore on the ore: damage $scarf_carried_after/256, expected 0"
wear artifacts:lucky_scarf
ctl give minecraft:diamond_pickaxe 1 >/dev/null \
    || fail "cannot give the pickaxe after wearing the scarf"
ctl wait 4
hold_item minecraft:diamond_pickaxe
mine_block 1 1 minecraft:stone "worn scarf, stone"
[ "$(offhand_damage)" = 0 ] \
    || fail "the worn scarf wore on stone (not an ore): $(ctl inventory | jq -rc '.offhand')"
echo "worn scarf after stone: offhand damage $(offhand_damage)/$(offhand_max) (stone is not an ore)"
mine_block 1 1 minecraft:coal_ore "worn scarf, coal ore"
if [ "$MODE" = control ]; then
    [ "$(offhand_damage)" = 0 ] \
        || fail "control: the disabled scarf wore on the ore: $(ctl inventory | jq -rc '.offhand')"
    echo "control: the worn scarf is off, no wear"
elif [ "$SELFTEST" = 1 ]; then
    [ "$(offhand_damage)" = 0 ] \
        || fail "selftest: the lucky scarf wear is asserted absent (selftest, must fail): observed damage $(offhand_damage)/256"
else
    [ "$(offhand_damage)" = 1 ] \
        || fail "expected the worn scarf at damage 1/256 after one ore, got $(ctl inventory | jq -rc '.offhand')"
    echo "worn scarf after the ore: offhand damage 1/256, offhand '$(ctl inventory | jq -rc '.offhand')'"
    ctl command "setblock 1 201 1 minecraft:coal_ore" >/dev/null
    ctl look-at-block 1 201 1 >/dev/null 2>&1 || true
    ctl wait 2
    ctl screenshot "$SHOT_DIR/lucky-scarf-wear.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: lucky-scarf-wear.png (the wearer beside the ore)"
    # Breakage edge: a scarf at 255 breaks on its next ore, emptying the off
    # hand (never a spent 256/256 stack). The 255 stack goes into the worn slot
    # by a direct server write (the withered bracelet precedent).
    clear_all
    ctl command "item replace entity @s weapon.offhand with artifacts:lucky_scarf[minecraft:damage=255] 1" >/dev/null
    ctl wait 4
    [ "$(offhand_item)" = "artifacts:lucky_scarf" ] \
        || fail "setup: the 255 scarf is not in the off hand: '$(offhand_item)'"
    [ "$(offhand_damage)" = 255 ] \
        || fail "setup: expected the worn scarf at damage 255/256, got $(ctl inventory | jq -rc '.offhand')"
    ctl give minecraft:diamond_pickaxe 1 >/dev/null \
        || fail "cannot give the pickaxe for the scarf break edge"
    ctl wait 4
    hold_item minecraft:diamond_pickaxe
    mine_block 1 1 minecraft:coal_ore "scarf at 255, coal ore"
    echo "ore at scarf damage 255: offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ -z "$(offhand_item)" ] \
        || fail "the ore mined at damage 255 did not break the lucky scarf: offhand '$(offhand_item)' damage $(offhand_damage)/256"
fi
ctl command "difficulty $difficulty_before" >/dev/null
if [ "$mode_before" = 1 ]; then
    ctl command "gamemode creative" >/dev/null
fi
ctl wait 3
clear_all
ctl wait 4

echo "== Pickaxe Heater: mining an ore wears the worn heater 1/256 and smelts its drop =="
# 26.3 ItemConfigs.java:746-768: PickaxeHeater.durability is a
# DurabilityCategory(256) with damagePerOreMined 1; ModItems.java:532-537
# attaches damageOnOreMined (a DamageOnBlockMined gated on #c:ores) beside the
# AUTO_SMELT component. A real survival ore break, the off-hand damage read
# back while the drop is the smelted iron ingot; the mode and difficulty are
# restored afterwards (the Lucky Scarf wear phase's convention).
mode_before=$(ctl state | jq -r '.server.game_mode')
difficulty_before=$(ctl state | jq -r '.server.difficulty // "normal"')
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl command "difficulty peaceful" >/dev/null
ctl command "gamemode survival" >/dev/null
ctl wait 3
clear_all
heater_pick() {
    ctl give minecraft:diamond_pickaxe 1 >/dev/null \
        || fail "cannot give the pickaxe for the heater wear phase"
    ctl wait 4
    hold_item minecraft:diamond_pickaxe
}
heater_mine_ore() { # LABEL
    ctl command "setblock 1 201 1 minecraft:iron_ore" >/dev/null \
        || fail "$1: cannot place the iron ore"
    ctl wait 2
    [ "$(ctl block 1 201 1 | jq -r '.block // ""')" = "minecraft:iron_ore" ] \
        || fail "$1: the iron ore did not place at 1 201 1"
    ctl look-at-block 1 201 1 >/dev/null 2>&1 || true
    ctl break 1 201 1 --timeout 60 >/dev/null || fail "$1: cannot break the iron ore"
    ctl wait 5
    echo "$1: block now $(ctl block 1 201 1 | jq -r '.block // "?"')"
    # Stand on the drop so the pickup is not a distance race (the smelting
    # phase's route; the ore is at 1 201 1, its drop spawns at its centre).
    ctl command "tp @s 1.5 201 1.5" >/dev/null
    ctl wait 25
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 3
}
ctl give artifacts:pickaxe_heater 1 >/dev/null \
    || fail "cannot give the pickaxe heater for the wear phase"
ctl wait 4
heater_carried_before=$(carried_damage artifacts:pickaxe_heater)
heater_pick
heater_mine_ore "carried heater, iron ore"
heater_carried_after=$(carried_damage artifacts:pickaxe_heater)
echo "carried heater after the ore: damage $heater_carried_before -> $heater_carried_after/256"
[ "$heater_carried_after" = 0 ] \
    || fail "a merely carried Pickaxe Heater wore on the ore: damage $heater_carried_after/256, expected 0"
carried_raw=$(item_count minecraft:raw_iron)
carried_ingot=$(item_count minecraft:iron_ingot)
[ "$carried_raw" -ge 1 ] && [ "$carried_ingot" = 0 ] \
    || fail "the carried heater smelted the ore (raw $carried_raw, ingot $carried_ingot)"
echo "carried heater leg: raw_iron $carried_raw, iron_ingot $carried_ingot (no smelting while carried)"
ctl command "clear @s minecraft:raw_iron" >/dev/null
ctl command "clear @s minecraft:iron_ingot" >/dev/null
ctl command "setblock 1 201 1 minecraft:air" >/dev/null 2>&1 || true
ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
ctl wait 3
wear artifacts:pickaxe_heater
heater_pick
mine_block 1 1 minecraft:stone "worn heater, stone"
[ "$(offhand_damage)" = 0 ] \
    || fail "the worn heater wore on stone (not an ore): $(ctl inventory | jq -rc '.offhand')"
echo "worn heater after stone: offhand damage $(offhand_damage)/$(offhand_max) (stone is not an ore)"
heater_mine_ore "worn heater, iron ore"
if [ "$MODE" = control ]; then
    [ "$(offhand_damage)" = 0 ] \
        || fail "control: the disabled heater wore on the ore: $(ctl inventory | jq -rc '.offhand')"
    echo "control: the worn heater is off, no wear"
elif [ "$SELFTEST" = 1 ]; then
    [ "$(offhand_damage)" = 0 ] \
        || fail "selftest: the pickaxe heater wear is asserted absent (selftest, must fail): observed damage $(offhand_damage)/256"
else
    [ "$(offhand_damage)" = 1 ] \
        || fail "expected the worn heater at damage 1/256 after one ore, got $(ctl inventory | jq -rc '.offhand')"
    worn_raw=$(item_count minecraft:raw_iron)
    worn_ingot=$(item_count minecraft:iron_ingot)
    [ "$worn_raw" = 0 ] && [ "$worn_ingot" -ge 1 ] \
        || fail "the worn heater's ore did not smelt (raw $worn_raw, ingot $worn_ingot)"
    echo "worn heater after the ore: offhand damage 1/256, offhand '$(ctl inventory | jq -rc '.offhand')'"
    echo "worn heater leg: raw_iron $worn_raw, iron_ingot $worn_ingot (the ore's drop was smelted)"
    ctl command "setblock 1 201 1 minecraft:iron_ore" >/dev/null
    ctl look-at-block 1 201 1 >/dev/null 2>&1 || true
    ctl wait 2
    ctl screenshot "$SHOT_DIR/pickaxe-heater-wear.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: pickaxe-heater-wear.png (the wearer beside the ore)"
    # Breakage edge: a heater at 255 breaks on its next ore, emptying the off
    # hand (never a spent 256/256 stack), the direct server write (Lucky Scarf
    # precedent).
    clear_all
    ctl command "item replace entity @s weapon.offhand with artifacts:pickaxe_heater[minecraft:damage=255] 1" >/dev/null
    ctl wait 4
    [ "$(offhand_item)" = "artifacts:pickaxe_heater" ] \
        || fail "setup: the 255 heater is not in the off hand: '$(offhand_item)'"
    [ "$(offhand_damage)" = 255 ] \
        || fail "setup: expected the worn heater at damage 255/256, got $(ctl inventory | jq -rc '.offhand')"
    heater_pick
    heater_mine_ore "heater at 255, iron ore"
    echo "ore at heater damage 255: offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ -z "$(offhand_item)" ] \
        || fail "the ore mined at damage 255 did not break the pickaxe heater: offhand '$(offhand_item)' damage $(offhand_damage)/256"
fi
ctl command "difficulty $difficulty_before" >/dev/null
if [ "$mode_before" = 1 ]; then
    ctl command "gamemode creative" >/dev/null
fi
ctl wait 3
clear_all
ctl wait 4

echo "== Superstitious Hat: the looting level an entity's loot table reads is raised while worn =="
# 26.3 ModItems.java:193-199 + ItemConfigs.java:1020-1031: the hat carries an
# EnchantmentLevelModifier(LOOTING, lootingLevelBonus); the
# EnchantedCountIncreaseFunction / LootItemRandomChanceWithEnchantedBonusCondition
# mixins add that sum to the level an entity's loot table reads for the attacker.
# A cow's leather is set_count uniform 0..2 then enchanted_count_increase
# (count uniform 0..1, looting), whose addition rounds level * f: at the
# pinned level 100 nearly every roll adds 1..100, so a worn roll above the base
# maximum 2 proves the extra level, while a carried hat can never pass 2.
# `/loot give @s kill <cow>` rolls the cow's table with the player as
# ATTACKING_ENTITY - the same read a death's roll does, without a kill to chase.
HAT_ROLLS=8
hat_cow() {
    ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
    ctl wait 25
    ctl command "summon minecraft:cow 2.5 201 0.5 {NoAI:1b}" >/dev/null \
        || fail "cannot summon the cow for the hat rolls"
    ctl wait 5
}
hat_rolls() { # LABEL
    local i label=$1 before now delta
    hat_total=0
    hat_max=0
    for i in $(seq 1 $HAT_ROLLS); do
        before=$(item_count minecraft:leather)
        ctl command "loot give @s kill @e[type=minecraft:cow,limit=1]" >/dev/null \
            || fail "$label: loot roll $i failed"
        ctl wait 2
        now=$(item_count minecraft:leather)
        delta=$((now - before))
        hat_total=$((hat_total + delta))
        if [ "$delta" -gt "$hat_max" ]; then
            hat_max=$delta
        fi
    done
    echo "$label: $HAT_ROLLS cow-table rolls -> leather $hat_total, max per roll $hat_max"
}
clear_all
ctl command "clear @s minecraft:leather" >/dev/null 2>&1 || true
hat_cow
ctl give artifacts:superstitious_hat 1 >/dev/null || fail "cannot give the superstitious hat"
ctl wait 4
hat_rolls "carried hat"
[ "$hat_max" -le 2 ] || fail "carried: a cow roll gave $hat_max leather without the hat worn (base is 0..2)"
ctl command "clear @s minecraft:leather" >/dev/null 2>&1 || true
wear artifacts:superstitious_hat
hat_rolls "worn hat"
if [ "$MODE" = control ]; then
    [ "$hat_max" -le 2 ] || fail "control: the disabled hat raised the looting level (max $hat_max)"
    echo "control: the worn hat is off, looting stayed 0 (max per roll $hat_max)"
elif [ "$SELFTEST" = 1 ]; then
    [ "$hat_max" -le 2 ] \
        || fail "selftest: the raised looting level is asserted absent (selftest, must fail): a roll gave $hat_max leather"
else
    [ "$hat_max" -gt 2 ] \
        || fail "worn: the hat raised nothing over $HAT_ROLLS cow-table rolls (max per roll $hat_max, expected above the base 2)"
    echo "worn: max per roll $hat_max (looting raised, base is at most 2)"
    ctl look-at 2.5 201 0.5 >/dev/null 2>&1 || true
    ctl wait 2
    ctl screenshot "$SHOT_DIR/superstitious-hat-loot.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: superstitious-hat-loot.png (the cow beside the wearer)"
fi
ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
clear_all
ctl wait 4

echo "== Superstitious Hat: each kill wears the worn hat 1/300 =="
# 26.3 ItemConfigs.java:1020-1031, 1374-1386: SuperstitiousHat.durability is a
# KillBasedDurabilityCategory(300) whose damagePerKill defaults to 1;
# ModItems.java:193-199 attaches damageOnKill(1), a DamageOnAttack(1, false,
# true, empty) applied by ArtifactHooks.damageItemsWhenAttacking on the killing
# blow. The carried hat in the inventory is untouched; the worn off-hand stack
# wears one point per kill and breaks at 300. The in-game kill here uses an
# unenchanted iron sword against a summoned NoAI cow (no Looting on the weapon).
hat_kill_cow() { # LABEL — kill one summoned cow with unenchanted sword swings
    local i err cow_id
    ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
    ctl wait 25
    ctl command "summon minecraft:cow 2.5 201 0.5 {NoAI:1b}" >/dev/null
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 5
    for i in 1 2 3 4 5; do
        cow_id=$(ctl entities 6 cow 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:cow" and .health > 0) | .id] | first // empty')
        [ -n "$cow_id" ] || return 0
        if err=$(ctl attack "$cow_id" 2>&1); then
            ctl wait 18
        else
            echo "attack $i failed: $err"
            ctl wait 10
        fi
    done
    cow_id=$(ctl entities 6 cow 2>/dev/null | jq -r '[.entities[] | select(.type == "minecraft:cow" and .health > 0) | .id] | first // empty')
    [ -z "$cow_id" ] || fail "$1: the cow survived 5 unenchanted sword swings"
}
ctl command "tp @s 0.5 201 0.5" >/dev/null
clear_all
ctl give artifacts:superstitious_hat 1 >/dev/null || fail "cannot give the carried hat"
ctl give minecraft:iron_sword 1 >/dev/null || fail "cannot give the unenchanted sword"
ctl wait 4
hold_item minecraft:iron_sword
hat_kill_cow "carried hat"
carried_hat_damage=$(ctl inventory | jq -r --arg i artifacts:superstitious_hat '[.hotbar[], .main[]] | map(select(.item == $i)) | first | .damage // 0')
echo "carried hat after the kill: damage $carried_hat_damage/300"
[ "$carried_hat_damage" = 0 ] \
    || fail "a merely carried hat wore on a kill: $carried_hat_damage/300"
wear artifacts:superstitious_hat
ctl give minecraft:iron_sword 1 >/dev/null || fail "cannot give the unenchanted sword"
ctl wait 4
hold_item minecraft:iron_sword
[ "$(offhand_max)" = 300 ] \
    || fail "expected the worn hat at max_damage 300, got $(offhand_max)"
[ "$(offhand_damage)" = 0 ] \
    || fail "setup: the freshly worn hat was already worn: $(ctl inventory | jq -rc '.offhand')"
hat_kill_cow "worn hat"
hat_damage=$(offhand_damage)
echo "worn hat after the kill: offhand damage $hat_damage/300"
if [ "$MODE" = control ]; then
    [ "$hat_damage" = 0 ] || fail "control: the disabled hat wore on a kill: $hat_damage/300"
    echo "control: the worn hat is off, no wear"
elif [ "$SELFTEST" = 1 ]; then
    [ "$hat_damage" = 0 ] \
        || fail "selftest: the superstitious hat wear is asserted absent (selftest, must fail): observed damage $hat_damage/300"
else
    [ "$hat_damage" = 1 ] \
        || fail "expected the worn hat at damage 1/300 after one kill, got $(ctl inventory | jq -rc '.offhand')"
    echo "worn hat: offhand '$(ctl inventory | jq -rc '.offhand')'"
    ctl screenshot "$SHOT_DIR/superstitious-hat-wear.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: superstitious-hat-wear.png (the worn hat at damage 1/300 after a cow kill)"
    # Breakage edge: a hat at 299 breaks on its next kill, emptying the off hand
    # (never a spent 300/300 hat), the direct server write.
    clear_all
    ctl command "item replace entity @s weapon.offhand with artifacts:superstitious_hat[minecraft:damage=299] 1" >/dev/null
    ctl give minecraft:iron_sword 1 >/dev/null || fail "cannot give the unenchanted sword"
    ctl wait 4
    hold_item minecraft:iron_sword
    [ "$(offhand_damage)" = 299 ] \
        || fail "setup: expected the worn hat at damage 299/300, got $(ctl inventory | jq -rc '.offhand')"
    hat_kill_cow "hat at 299"
    [ -z "$(offhand_item)" ] \
        || fail "the kill at hat damage 299 did not break it: $(ctl inventory | jq -rc '.offhand')"
    echo "kill at hat damage 299: offhand '$(ctl inventory | jq -rc '.offhand')'"
fi
ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
clear_all
ctl wait 4

echo "== Warp Drive: the pearl's own damage type is cancelled while worn =="
# The exact health reads below need no natural healing during the 22-tick
# waits: with food 20 the player regenerates 1 HP per 10 ticks, so a 5-damage
# hit can read 15..17 (measured run 51438503067: health 17). The rule is
# switched off for these reads and restored after.
regen_before=$(ctl command "gamerule natural_health_regeneration" 2>/dev/null \
    | jq -r '.chat[]?' | grep -oE 'true|false' | head -1 || true)
ctl command "gamerule natural_health_regeneration false" >/dev/null
echo "pearl damage context: mode $(ctl state | jq -r '.server.game_mode // "?"') difficulty $(ctl state | jq -r '.server.difficulty // "?"') food $(ctl state | jq -r '.player.food // "?"') saturation $(ctl state | jq -r '.player.saturation // "?"') regen_was '${regen_before:-?}'"
clear_all
heal_full
expect_health 20 "pearl damage baseline"
ctl command "damage @s 5 minecraft:ender_pearl" >/dev/null 2>&1 || true
ctl wait 22
expect_health 15 "carried: the pearl's damage type hurts"
wear artifacts:warp_drive
heal_full
expect_health 20 "worn baseline"
ctl command "damage @s 5 minecraft:ender_pearl" >/dev/null 2>&1 || true
ctl wait 22
if [ "$MODE" = control ]; then
    expect_health 15 "control: the disabled drive leaves the pearl damage"
elif [ "$SELFTEST" = 1 ]; then
    got=$(health | awk '{printf "%.0f", $1}')
    [ "$got" = 20 ] || fail "selftest: the nullified pearl damage is asserted present (selftest, must fail): health $got"
else
    expect_health 20 "worn: the pearl's damage type is cancelled"
    ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
    ctl wait 2
    ctl screenshot "$SHOT_DIR/warp-drive-pearl.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: warp-drive-pearl.png (the warp drive in the off hand)"
fi
ctl command "gamerule natural_health_regeneration ${regen_before:-true}" >/dev/null
echo "== Warp Drive: the ender pearl is kept and deals no damage while worn =="
# 26.3 ModItems.java:439-449 + ItemConfigs.WarpDrive: the drive carries an
# EnderPearlHungerCost (enabled, hungerCost 2, cooldown 0) and an
# EnderPearlDamageImmunity (nullifyEnderPearlDamage true).
# EnderPearlItemMixin pays min(20, hungerCost) food and returns without
# consuming the pearl when the drive is worn and the cost is payable;
# ThrownEnderPearlMixin skips the pearl's teleport damage. The pin exposes the
# pearl launch (projectile_launch, before the held stack is consumed), the
# food level (player_food/player_set_food_level) and the item cooldown.
ctl command "gamemode survival" >/dev/null
ctl wait 5
pearl_throw() { # throw one held ender pearl and let it land
    ctl look-at 0.5 200 3.5 >/dev/null 2>&1 || true
    ctl wait 2
    use_item
    ctl wait 30
    # A landed pearl may spawn an endermite (5 %): it would confound the reads.
    ctl command "kill @e[type=minecraft:endermite]" >/dev/null 2>&1 || true
    ctl wait 2
}
health_now() { health | awk '{printf "%.1f", $1}'; }
heal_full
clear_all
ctl command "clear @s minecraft:ender_pearl" >/dev/null 2>&1 || true
ctl give minecraft:ender_pearl 1 >/dev/null || fail "cannot give the ender pearl"
ctl wait 4
hold_item minecraft:ender_pearl
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl wait 3
pearl_throw "carried"
pearls=$(item_count minecraft:ender_pearl)
[ "$pearls" = 0 ] || fail "carried: the thrown pearl was not consumed ($pearls left)"
expect_hurt "carried: the pearl hurts the wearer"
heal_full
# Worn only: the same drive merely carried takes no wear from the throw.
ctl give artifacts:warp_drive 1 >/dev/null || fail "cannot give the carried warp drive"
ctl wait 4
hold_item artifacts:warp_drive
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:warp_drive" ] \
    || fail "the carried warp drive did not equip: off hand '$(offhand_item)'"
[ "$(offhand_damage)" = 0 ] \
    || fail "the carried warp drive was worn by the pearl throw: $(offhand_damage)/128"
echo "carried: the warp drive is untouched ($(offhand_damage)/128)"
heal_full
wear artifacts:warp_drive
drain_food 15
food_before=$(food)
heal_full
ctl give minecraft:ender_pearl 1 >/dev/null || fail "cannot give the ender pearl"
ctl wait 4
hold_item minecraft:ender_pearl
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl wait 3
pos_before=$(ctl state | jq -c '.player.position')
pearl_throw "worn"
pos_after=$(ctl state | jq -c '.player.position')
food_after=$(food)
pearls=$(item_count minecraft:ender_pearl)
echo "worn: health $(health_now), hunger $food_before -> $food_after, pearls $pearls, position $pos_before -> $pos_after"
if [ "$MODE" = control ]; then
    [ "$pearls" = 0 ] || fail "control: the disabled warp drive kept the pearl ($pearls left)"
    [ "$(offhand_damage)" = 0 ] \
        || fail "control: the disabled warp drive was worn: $(offhand_damage)/128"
    echo "control: the worn drive is off: the pearl was consumed, no wear"
elif [ "$SELFTEST" = 1 ]; then
    [ "$pearls" = 1 ] || fail "selftest: the kept pearl is asserted absent (selftest, must fail): $pearls left"
    [ "$(offhand_damage)" != 1 ] \
        || fail "selftest: the warp drive wear is asserted absent (selftest, must fail): observed damage $(offhand_damage)/128"
else
    [ "$pearls" = 1 ] || fail "worn: the pearl was consumed ($pearls left)"
    [ "$pos_before" != "$pos_after" ] || fail "worn: the pearl did not teleport the wearer ($pos_before)"
    [ "$food_after" = "$((food_before - 2))" ] \
        || fail "worn: hunger $food_before -> $food_after, expected the 2 point cost"
    echo "worn: pearl kept, hunger $food_before -> $food_after, position moved"
    # The drive's wear: ItemConfigs.java:1163-1185 TriggerBasedDurabilityCategory(128),
    # damagePerActivation 1 (ItemConfigs.java:1341-1355); EnderPearlItemMixin hurts
    # the stack carrying the component once per kept pearl. The port's worn slot is
    # the off hand, so one kept throw wears the worn drive to 1/128.
    wear_max=$(offhand_max)
    wear_dmg=$(offhand_damage)
    echo "worn drive after the kept pearl: offhand damage $wear_dmg/${wear_max:-none}, offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ "$wear_max" = 128 ] || fail "the worn drive's max damage is ${wear_max:-none}, expected 128"
    [ "$wear_dmg" = 1 ] || fail "the worn drive's damage after one kept pearl is $wear_dmg, expected 1/128"
    ctl screenshot "$SHOT_DIR/warp-drive-wear.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: warp-drive-wear.png (the warp drive worn after one kept pearl)"
fi
# The real throw's health read is confounded at this pin (a landed pearl can
# spawn an endermite, and the teleport moves the player), so the immunity is
# read through the exact damage type the pearl's teleport applies:
# `/damage @s 5 minecraft:ender_pearl` (the pin calls
# hurt_player_by("minecraft:ender_pearl", damage) in ThrownEnderpearl.onHit).
# The drive's own 10 s cooldown: the pin's use path skips an item on cooldown,
# so a fresh warp drive cannot be equipped until it runs out (the same
# right-click readback as the skull and the necklace). Only the default leg
# starts one: the disabled drive writes nothing, and the selftest leg exits at
# its first inversion.
if [ "$MODE" != control ] && [ "$SELFTEST" != 1 ]; then
    clear_all
    ctl give artifacts:warp_drive 1 >/dev/null || fail "cannot give the warp drive"
    ctl wait 4
    hold_item artifacts:warp_drive
    use_item
    ctl wait 6
    [ -z "$(offhand_item)" ] || fail "the warp drive equipped while its cooldown was active"
    echo "cooldown: right click did not equip the warp drive (on cooldown)"
    ctl wait 210
    use_item
    ctl wait 6
    [ "$(offhand_item)" = "artifacts:warp_drive" ] || fail "the warp drive did not equip after its cooldown"
    echo "cooldown over: right click equipped the warp drive"
fi
# Break edge: at 127 the next kept pearl wears the last point and breaks the drive -
# the off hand is emptied, never left holding a spent 128/128 stack.
if [ "$MODE" != control ] && [ "$SELFTEST" != 1 ]; then
    clear_all
    ctl command "item replace entity @s weapon.offhand with artifacts:warp_drive[minecraft:damage=127] 1" >/dev/null
    ctl wait 4
    [ "$(offhand_damage)" = 127 ] \
        || fail "setup: expected the worn drive at damage 127/128, got '$(ctl inventory | jq -rc '.offhand')'"
    drain_food 15
    # The drain can leave food at 0 (the hunger effect keeps draining before it
    # is cleared), and a kept pearl needs 2: refill before the throw.
    ctl command "effect give @s minecraft:saturation 1 10" >/dev/null
    ctl wait 10
    [ "$(food)" -ge 2 ] || fail "the break leg could not refill food ($(food))"
    ctl give minecraft:ender_pearl 1 >/dev/null || fail "cannot give the ender pearl for the break leg"
    ctl wait 4
    hold_item minecraft:ender_pearl
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 3
    pearl_throw "break"
    echo "throw at drive damage 127: offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ -z "$(offhand_item)" ] \
        || fail "the throw at damage 127 did not break the warp drive: offhand '$(offhand_item)'"
fi
ctl command "fill -1 201 4 1 203 4 minecraft:air" >/dev/null
clear_all
ctl command "gamemode creative" >/dev/null
ctl wait 4

echo "== Umbrella: a worn umbrella blocks a hit =="
# 26.3 ModItems.java:70-120 + ItemConfigs.Umbrella: the umbrella is an
# off-hand equippable carrying vanilla BLOCKS_ATTACKS (isShield) beside its
# glider ability. The port's worn-slot model has no raised-shield state, so a
# worn umbrella answers living_shield_block: the hit is forced blocked in full
# ("a block forced on a hit vanilla lets through stops all of it"), except a
# type in #minecraft:bypasses_shield. A golem's hit is the read: the stick and
# the carried umbrella drop 20 -> 15, the worn umbrella keeps 20.
clear_all
heal_full
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null 2>&1 || true
ctl command "summon minecraft:iron_golem 2.5 201 0.5 {NoAI:1b}" >/dev/null
ctl wait 5
ctl command "gamemode survival" >/dev/null
ctl wait 5
heal_full
offhand_wear() { ctl inventory | jq -r '.offhand.damage // 0'; }
expect_health 20 "umbrella block baseline"
ctl give minecraft:stick 1 >/dev/null || fail "cannot give the stick control"
ctl wait 4
hold_item minecraft:stick
damage_by 5 mob_attack "@e[type=minecraft:iron_golem,limit=1]"
expect_health 15 "stick control: the hit hurts"
[ -z "$(offhand_item)" ] \
    || fail "the stick control's off hand is not empty: '$(offhand_item)'"
echo "stick control: off hand empty, no blocked wear"
heal_full
ctl command "tp @s 0.5 201 0.5" >/dev/null
ctl give artifacts:umbrella 1 >/dev/null || fail "cannot give the umbrella"
ctl wait 4
hold_item artifacts:umbrella
damage_by 5 mob_attack "@e[type=minecraft:iron_golem,limit=1]"
expect_health 15 "carried umbrella: the hit hurts"
heal_full
ctl command "tp @s 0.5 201 0.5" >/dev/null
wear artifacts:umbrella
damage_by 5 mob_attack "@e[type=minecraft:iron_golem,limit=1]"
if [ "$MODE" = control ]; then
    expect_health 15 "control: the disabled umbrella leaves the hit"
    [ "$(offhand_wear)" = 0 ] \
        || fail "control: the disabled umbrella was worn by the hit ($(offhand_wear)/672)"
elif [ "$SELFTEST" = 1 ]; then
    # The inverted leg exits at the first inversion: this phase's is the wear
    # read (the health inversion stays after it in the same shape).
    wear_dmg=$(offhand_wear)
    [ "$wear_dmg" != 6 ] \
        || fail "selftest: the blocked wear is asserted absent (selftest, must fail): observed damage $wear_dmg/672"
    got=$(health | awk '{printf "%.0f", $1}')
    [ "$got" != 20 ] \
        || fail "selftest: the blocked hit is asserted to hurt (selftest, must fail): health $got"
else
    expect_health 20 "worn: the umbrella blocks the hit"
    # The blocked hit wears the umbrella by upstream's
    # ItemDamageFunction(3, base 1, factor 1): floor(1 + 1 * 5) = 6 on the
    # golem's 5-damage hit, written back to the worn off-hand stack on the
    # next tick (the block hook is handed no entity host).
    wear_dmg=$(offhand_wear)
    echo "worn: offhand damage $wear_dmg/672 after the blocked hit, offhand '$(ctl inventory | jq -rc '.offhand')'"
    [ "$wear_dmg" = 6 ] \
        || fail "expected the blocked hit to wear the umbrella 6/672, got $wear_dmg"
    ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
    ctl wait 2
    ctl screenshot "$SHOT_DIR/umbrella-block.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: umbrella-block.png (the umbrella in the off hand after the blocked hit)"
fi

echo "== Umbrella: a held umbrella glides, resetting the fall distance =="
# UmbrellaHelper.shouldGlide (26.3 branch 14802e8): while off the ground and
# descending, without slow falling, not in water unless the SINKING component
# is worn, and holding the umbrella upright in a hand that is not being used
# or swung, the fall distance is zeroed every tick - a 10-block fall does no
# damage. The stick and the umbrella merely carried are the differentials.
ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null 2>&1 || true
clear_all
heal_full
fall_from_10
expect_hurt "no umbrella: the 10-block fall hurts"
heal_full
ctl give minecraft:stick 1 >/dev/null || fail "cannot give the stick for the glide phase"
ctl wait 4
hold_item minecraft:stick
ctl give artifacts:umbrella 1 >/dev/null || fail "cannot give the umbrella for the glide phase"
ctl wait 4
fall_from_10
expect_hurt "umbrella carried while a stick is held: the fall still hurts"
heal_full
hold_item artifacts:umbrella
fall_from_10
if [ "$MODE" = control ]; then
    expect_hurt "control: the disabled umbrella does not glide"
elif [ "$SELFTEST" = 1 ]; then
    expect_hurt "selftest: the glide is asserted absent (selftest, must fail)"
else
    expect_health 20 "held umbrella: the fall distance resets, no hurt"
    ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
    ctl wait 2
    ctl screenshot "$SHOT_DIR/umbrella-glide.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: umbrella-glide.png (the umbrella held after the glided fall)"
fi
clear_all
ctl give minecraft:stick 1 >/dev/null || fail "cannot give the stick control for the glide phase"
ctl wait 4
hold_item minecraft:stick
heal_full
fall_from_10
expect_hurt "stick control: the 10-block fall hurts"

echo "== Umbrella: the main-hand weapon half =="
# 26.3 ModItems.java:70-120: the umbrella's ItemAttributeModifiers for
# EquipmentSlotGroup.MAINHAND add ATTACK_DAMAGE with the stone tier's bonus
# (ToolMaterial.STONE.attackDamageBonus() = 1, read from the 26.3 vanilla
# sword tables: stone 4.0 - wood 3.0) and ATTACK_SPEED with (1 / 0.75) - 4 =
# -2.6667, both ADD_VALUE: the player's base 1.0 / 4.0 read 2.0 / 1.3333 while
# it is held. The stick control leaves both at base; the worn off-hand phases
# above prove the effects key on the main-hand stack, not the worn slot.
clear_all
ctl give minecraft:stick 1 >/dev/null || fail "cannot give the stick for the weapon phase"
ctl wait 4
hold_item minecraft:stick
expect_attribute minecraft:attack_damage 1.0 0.01 "stick control: no weapon damage bonus"
expect_attribute minecraft:attack_speed 4.0 0.01 "stick control: no weapon speed bonus"
ctl give artifacts:umbrella 1 >/dev/null || fail "cannot give the umbrella for the weapon phase"
ctl wait 4
hold_item artifacts:umbrella
ctl wait 4
if [ "$MODE" = control ]; then
    expect_attribute minecraft:attack_damage 1.0 0.01 "control: the disabled umbrella gives no weapon damage"
    expect_attribute minecraft:attack_speed 4.0 0.01 "control: the disabled umbrella gives no weapon speed"
elif [ "$SELFTEST" = 1 ]; then
    expect_attribute minecraft:attack_damage 1.0 0.01 "selftest: the weapon damage bonus is asserted absent (selftest, must fail)"
else
    expect_attribute minecraft:attack_damage 2.0 0.01 "held: the stone tier damage bonus"
    expect_attribute minecraft:attack_speed 1.3333 0.01 "held: (1/0.75)-4 attack speed"
    ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
    ctl wait 2
    ctl screenshot "$SHOT_DIR/umbrella-weapon.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: umbrella-weapon.png (the umbrella held in the main hand)"
fi
clear_all
ctl command "gamemode creative" >/dev/null
ctl command "kill @e[type=minecraft:iron_golem]" >/dev/null 2>&1 || true
clear_all
ctl wait 4

echo "== Umbrella: the spear components (attack range, damage type) =="
# 26.3 ModItems.java:70-120: the umbrella carries ATTACK_RANGE
# (`new AttackRange(0, 3.5F, 0, 5.5F, 0.25F, 0.5F)`) and DAMAGE_TYPE
# `DamageTypes.SPEAR`. The pin reads a held stack's attack_range for its
# attack pick (hand.rs) and its damage_type as the melee source
# (mace.rs stack_melee_damage_type); the attack animation and the piercing
# weapon have no stack read at this pin (notes.md records both as blocked).
ctl command "gamemode survival" >/dev/null
clear_all
ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25
ctl command "tp @s -1.5 201 0.5" >/dev/null
heal_full
ctl give artifacts:umbrella 1 >/dev/null || fail "cannot give the umbrella for the spear phase"
ctl wait 4
hold_item artifacts:umbrella
# The component readback: the held stack carries the attack_range and the
# spear damage type. The item predicate reads the *effective* components
# (the item's own included); `/data get entity @s SelectedItem` prints the
# stack's saved patch, echoed for the record. The exact numbers are proved by
# the reach below (3.4 blocks) and by the unit test.
selected=$(ctl command "data get entity @s SelectedItem" | jq -r '.chat[]?' | tr '\n' ' ')
echo "selected item: $selected"
case "$selected" in
    *artifacts:umbrella*) ;;
    *) fail "the held item is not the umbrella: $selected" ;;
esac
expect_item_predicate() { # PREDICATE LABEL
    local reply
    reply=$(ctl command "execute if items entity @s weapon.mainhand *[$1]" \
        | jq -r '.chat[]?' | tr '\n' ' ')
    case "$reply" in
        *"Test passed"*) echo "component query $1: passed ($2)" ;;
        *) fail "component query $1 failed ($2): $reply" ;;
    esac
}
expect_item_predicate 'minecraft:attack_range' "the attack range component"
expect_item_predicate 'minecraft:damage_type="minecraft:spear"' "the spear damage type"

# The reach differential: the cow's box is 3.4 blocks from the eye - inside
# the umbrella's 3.5 (+ 0.25 margin) and outside the plain 3.0 entity reach.
# The swing goes through the ordinary click path (`ctl attack` without an id:
# the id guard's pick is the previous tick's, while the click is picked in its
# own tick), so the stick swings at air and the umbrella finds the cow.
spear_cow() { # re-summon the reach-test cow on the platform
    ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
    ctl wait 25
    ctl command "summon minecraft:cow 2.35 201 0.5 {NoAI:1b}" >/dev/null
    ctl wait 5
    cow=$(ctl entities 6 cow 2>/dev/null \
        | jq -r '[.entities[] | select(.type == "minecraft:cow" and .health > 0) | .id] | first // empty')
    [ -n "$cow" ] || fail "no live cow at the reach-test spot"
}
swing_cow() { # LABEL -> 0 when the cow lost health
    local before after i
    before=$(cow_health)
    [ -n "$before" ] || fail "$1: no cow health readback"
    ctl look-at-entity "$cow" >/dev/null || fail "$1: cannot face the cow"
    ctl wait 2
    for i in 1 2 3; do
        ctl attack >/dev/null 2>&1 || true
        ctl wait 15
        after=$(cow_health)
        if awk -v b="$before" -v a="${after:-0}" 'BEGIN { exit !(b > a) }'; then
            echo "$1: cow health $before -> $after (hit)"
            return 0
        fi
    done
    echo "$1: cow health $before -> ${after:-gone} (no hit)"
    return 1
}
ctl give minecraft:stick 1 >/dev/null || fail "cannot give the stick for the reach leg"
hold_item minecraft:stick
spear_cow
if swing_cow "stick at 3.4 blocks"; then
    fail "the 3.4-block stick hit landed (the plain reach is 3.0)"
fi
ctl give artifacts:umbrella 1 >/dev/null || fail "cannot give the umbrella for the reach leg"
hold_item artifacts:umbrella
ctl wait 15
spear_cow
if [ "$MODE" = control ]; then
    # The range is the item's content component, not the port's code: the
    # config does not gate it, and upstream does not gate it either.
    swing_cow "control: umbrella at 3.4 blocks" \
        || fail "control: the umbrella was refused at 3.4 blocks"
elif [ "$SELFTEST" = 1 ]; then
    if swing_cow "selftest: umbrella at 3.4 blocks"; then
        fail "selftest: the extended reach is asserted absent (selftest, must fail): the umbrella hit at 3.4 blocks"
    fi
else
    swing_cow "umbrella at 3.4 blocks" \
        || fail "the umbrella was refused at 3.4 blocks (attack_range not read)"
fi

# The damage type: a stick hit is `minecraft:player_attack` and knocks the cow
# back; a hit with the umbrella's `minecraft:spear` is in #minecraft:no_knockback
# and leaves its motion alone.
cow_motion() {
    ctl command "data get entity @e[type=minecraft:cow,limit=1] Motion" \
        | jq -r '.chat[]?' | grep -oE '\[[^]]*\]' | head -1
}
motion_sum() { # "[0.1d,0.0d,-0.2d]" -> 0.3
    tr -d '[]d ' <<<"$1" | tr ',' '\n' | awk '{ s += ($1 < 0 ? -$1 : $1) } END { printf "%.6f", s }'
}
knock_leg() { # ITEM LABEL -> echoes the motion sum after one landed hit
    local item=$1 label=$2 id m0 m1
    clear_all
    ctl give "$item" 1 >/dev/null || fail "$label: cannot give $item"
    hold_item "$item"
    ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
    ctl wait 25 >/dev/null
    ctl command "summon minecraft:cow 2.5 201 0.5 {NoAI:1b}" >/dev/null
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 5 >/dev/null
    id=$(ctl entities 6 cow 2>/dev/null \
        | jq -r '[.entities[] | select(.type == "minecraft:cow" and .health > 0) | .id] | first // empty')
    [ -n "$id" ] || fail "$label: no live cow"
    m0=$(cow_motion)
    [ -n "$m0" ] || fail "$label: no Motion readback"
    awk -v s="$(motion_sum "$m0")" 'BEGIN { exit !(s < 0.001) }' \
        || fail "$label: the cow was already moving ($m0)"
    ctl attack "$id" >/dev/null || fail "$label: the swing missed"
    ctl wait 2 >/dev/null
    m1=$(cow_motion)
    [ -n "$m1" ] || fail "$label: no Motion readback after the hit"
    echo "$label: motion $m0 -> $m1" >&2
    motion_sum "$m1"
}
stick_motion=$(knock_leg minecraft:stick "stick hit")
umbrella_motion=$(knock_leg artifacts:umbrella "umbrella hit")
if [ "$MODE" = control ]; then
    awk -v s="$stick_motion" 'BEGIN { exit !(s > 0.001) }' \
        || fail "control: the stick hit knocked nothing (motion sum $stick_motion)"
    awk -v s="$umbrella_motion" 'BEGIN { exit !(s < 0.001) }' \
        || fail "control: the spear-typed hit knocked the cow (motion sum $umbrella_motion)"
    echo "control: the damage type still reads (the stick knocks, minecraft:spear does not)"
elif [ "$SELFTEST" = 1 ]; then
    awk -v s="$umbrella_motion" 'BEGIN { exit !(s > 0.001) }' \
        || fail "selftest: the no-knockback is asserted absent (selftest, must fail): motion sum $umbrella_motion"
else
    awk -v s="$stick_motion" 'BEGIN { exit !(s > 0.001) }' \
        || fail "the stick hit knocked nothing (motion sum $stick_motion)"
    awk -v s="$umbrella_motion" 'BEGIN { exit !(s < 0.001) }' \
        || fail "the spear-typed umbrella hit knocked the cow (motion sum $umbrella_motion)"
    echo "damage type: the stick knocked the cow, the minecraft:spear hit did not"
    ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
    ctl wait 2
    ctl screenshot "$SHOT_DIR/umbrella-spear.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: umbrella-spear.png (the umbrella held beside the cow)"
fi
ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl command "gamemode creative" >/dev/null
clear_all
ctl wait 4

echo "== Umbrella: attacks wear it 1 per hit, and the hit at 671 breaks it (0.2.43) =="
# ItemConfigs.Umbrella.Durability (26.3 branch 14802e8): max damage
# `super(336 * 2)` = 672, `damagePerAttack` default 1; ModItems.java:107
# carries `Weapon(damagePerAttack)` as `minecraft:weapon`, so the engine's
# `weapon_wear` wears a held weapon by `item_damage_per_attack` per landed
# attack while the item has max damage - and skips a creative player, so this
# leg runs in survival. A stick has no weapon component and no max damage: its
# damage read stays 0 (the differential).
ctl command "gamemode survival" >/dev/null
ctl wait 4
clear_all
heal_full
held_damage() { ctl inventory | jq -r '.held.damage // 0'; }
held_max() { ctl inventory | jq -r '.held.max_damage // 0'; }
wear_cow() {
    ctl command "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
    ctl wait 25
    ctl command "summon minecraft:cow 2.5 201 0.5 {NoAI:1b}" >/dev/null
    ctl command "tp @s 0.5 201 0.5" >/dev/null
    ctl wait 5
    cow=$(ctl entities 6 cow 2>/dev/null \
        | jq -r '[.entities[] | select(.type == "minecraft:cow" and .health > 0) | .id] | first // empty')
    [ -n "$cow" ] || fail "no live cow for the umbrella wear leg"
}
ctl give minecraft:stick 1 >/dev/null || fail "cannot give the stick control for the wear leg"
ctl wait 4
hold_item minecraft:stick
wear_cow
ctl attack "$cow" >/dev/null || fail "the stick control swing missed the cow"
ctl wait 8
stick_dmg=$(held_damage)
echo "stick control after one hit: held damage $stick_dmg, held '$(ctl inventory | jq -rc '.held')'"
[ "$stick_dmg" = 0 ] || fail "the stick control read damage $stick_dmg, expected 0"
clear_all
ctl give artifacts:umbrella 1 >/dev/null || fail "cannot give the umbrella for the wear leg"
ctl wait 4
hold_item artifacts:umbrella
# The `max_damage` readout appears only once the stack is damaged: `ctl
# inventory` prints it for a damageable stack, and damageable needs the
# `minecraft:damage` component a fresh stack does not carry yet
# (stations.rs:228, properties.rs:49-51). The post-hit read below is the
# assertion; this line is informational.
echo "held umbrella before any hit: '$(ctl inventory | jq -rc '.held')'"
expect_item_predicate 'minecraft:weapon' "the weapon component"
for i in 1 2 3; do
    wear_cow
    ctl attack "$cow" >/dev/null || fail "umbrella hit $i missed the cow"
    ctl wait 8
done
umbrella_dmg=$(held_damage)
umbrella_max=$(held_max)
echo "three umbrella hits: held damage $umbrella_dmg/$umbrella_max, held '$(ctl inventory | jq -rc '.held')'"
[ "$umbrella_max" = 672 ] || fail "the damaged umbrella's max damage is $umbrella_max, expected 672"
# Breakage edge: at 671 the next hit wears the last point and breaks it -
# the main hand is emptied, never left holding a spent 672/672 stack.
clear_all
give_reply=$(ctl command "give @s artifacts:umbrella[minecraft:damage=671] 1" 2>&1) || true
echo "give damaged umbrella: $give_reply"
ctl wait 4
hold_item artifacts:umbrella
[ "$(held_damage)" = 671 ] \
    || fail "setup: expected held umbrella at damage 671/672, got $(ctl inventory | jq -rc '.held')"
wear_cow
ctl attack "$cow" >/dev/null || fail "the breaking umbrella swing missed the cow"
ctl wait 8
echo "hit at damage 671: held '$(ctl inventory | jq -rc '.held')'"
held_after=$(ctl inventory | jq -r '.held.item // ""')
if [ "$MODE" = control ]; then
    # The wear is the item's content component, not the port's config-gated
    # code: the disabled umbrella still wears and breaks.
    [ "$umbrella_dmg" = 3 ] \
        || fail "control: the umbrella's content wear is not config-gated: expected 3/672, got $umbrella_dmg"
    [ -z "$held_after" ] || fail "control: the hit at 671 did not break the umbrella: held '$held_after'"
    echo "control: the umbrella still wears 3/672 and breaks at 671 (the content component is not config-gated)"
elif [ "$SELFTEST" = 1 ]; then
    [ "$umbrella_dmg" != 3 ] \
        || fail "selftest: the umbrella wear is asserted absent (selftest, must fail): observed damage $umbrella_dmg/672"
else
    [ "$umbrella_dmg" = 3 ] || fail "expected umbrella damage 3/672 after 3 hits, got $umbrella_dmg"
    [ -z "$held_after" ] \
        || fail "the hit at damage 671 did not break the umbrella: held '$held_after'"
    ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
    ctl wait 2
    ctl screenshot "$SHOT_DIR/umbrella-wear.png" \
        || fail "the screenshot leg captured no frame (offscreen)"
    echo "screenshot: umbrella-wear.png (the umbrella held after the wear hits)"
fi
ctl command "gamemode creative" >/dev/null
clear_all
ctl wait 4

echo "== right click equip: a non-artifact is never moved, an occupied off hand is never replaced =="
# Aim at the sky and drop the loot-phase chests first: a crosshair on a block
# captures the right click (measured run 49911478701 - the claws click
# reopened the chest screen and the off hand stayed empty).
ctl command "setblock 3 201 0 minecraft:air" >/dev/null 2>&1 || true
ctl command "setblock 5 201 0 minecraft:air" >/dev/null 2>&1 || true
ctl look-at 0.5 260 0.5 >/dev/null 2>&1 || true
ctl wait 3
# A freshly cleared player has an empty off hand; fail if the precondition does
# not hold, so the control below cannot pass vacuously.
clear_all
offhand=$(offhand_item)
[ -z "$offhand" ] || fail "the off hand is not empty before the equip phase: '${offhand}'"

ctl give minecraft:stick 1 >/dev/null || fail "cannot give the stick control"
hold_item minecraft:stick
use_item
ctl wait 6
offhand=$(offhand_item)
[ -z "$offhand" ] || fail "a non-artifact was equipped: offhand '${offhand}'"
[ "$(ctl inventory | jq -r '.held.item // ""')" = "minecraft:stick" ] \
    || fail "the stick left the main hand"
echo "non-artifact control: offhand stayed empty, the stick stayed in the main hand"

# An occupied off hand is never replaced, and the refused item stays in hand.
wear artifacts:feral_claws
ctl give artifacts:bunny_hoppers 1 >/dev/null || fail "cannot give the bunny hoppers"
hold_item artifacts:bunny_hoppers
use_item
ctl wait 6
[ "$(offhand_item)" = "artifacts:feral_claws" ] \
    || fail "an occupied off hand was replaced: offhand '$(offhand_item)'"
[ "$(ctl inventory | jq -r '.held.item // ""')" = "artifacts:bunny_hoppers" ] \
    || fail "the refused item left the main hand"
echo "occupied off hand: kept artifacts:feral_claws, the bunny hoppers stayed in the main hand"

if [ "$MODE" = "control" ]; then
    echo "CONTROL PASS: all twenty-eight artifacts disabled left attack speed 4.0, safe fall 3.0, jump 0.42, max health 20, attack damage 1.0, attack knockback 0.0, knockback resistance 0.0, block break speed 1.0, scale 1.0, oxygen bonus 0.0 and no night vision, invisibility, water breathing or speed; the same lightning hit and the same 10-block fall hurt, the attacked cow stayed unlit, the attacking golem took no retaliation, the thrown pearl was consumed and hurt with the warp drive disabled, the golem hit hurt with the umbrella disabled (attack damage 1.0 and speed 4.0 while it is held), while the off-hand equip controls still held and the umbrella's content spear range/type stayed active"
else
    echo "PASS: the nineteen ids are giveable and an unknown id is refused, the carried campsite chest and barrel tables load from the package and roll their declared pools while an assigned chest fills its slots and a no-table chest stays empty, the campsite feature type builds its cleared ring, 21-position plank floor, origin campfire and one each of chest, furnace, crafting station and barrel from the carried config (the chest's loot table stays blocked: a feature cannot write block entity data at this pin), the artifact table gives only registered items, eating an eternal_steak wears the held stack to damage 1/320 and a second immediate use is refused by the 15 s cooldown, eating an everlasting_beef wears it 1/320 under the same cooldown and the eat at damage 319 breaks the steak stack gone, three worn-claws attacks wear the offhand stack to damage 3/1500 and the attack at 1499 breaks it gone, three survived falls wear the worn hoppers to damage 3/200 and the fall at 199 breaks them gone, the rabbit hurt-sound rule is unit-proved with its ctl readback blocked (audio census null), a second immediate lightning hit stays cancelled, counted attacker hits strike the golem with lightning (>=2 activations, none inside the 40t cooldown, pendant damage == activations), one everlasting beef cooks into one eternal steak in a furnace (200t), a smoker (100t) and on a campfire (600t) with the input consumed, a carried Feral Claws gives nothing while the same claws worn in the off hand (slot 564) give attack speed 5.2 once, hoppers give safe fall 13 and jump 0.588, a carried Crystal Heart gives nothing while the worn one raises max health 20 to 30, a carried Power Glove gives nothing while the worn one raises attack damage 1 to 5, a carried Pocket Piston gives nothing while the worn one raises attack knockback 0 to 0.75, a carried Steadfast Spikes gives nothing while the worn one raises knockback resistance 0 to 1, a carried Digging Claws gives nothing while the worn one raises block break speed 1 to 1.3, a carried Cloud in a Bottle gives nothing while the worn one raises safe fall distance 3 to 6, a carried Charm of Shrinking gives nothing while the worn one shrinks the wearer's scale 1 to 0.5, a carried Charm of Sinking gives nothing while the worn one raises oxygen bonus 0 to 1.5, a carried Night Vision Goggles gives no effect while the worn one grants night vision, a carried Scarf of Invisibility gives no effect while the worn one grants invisibility, a carried Snorkel gives no effect while the worn one grants water breathing that refreshes at the surface and only ticks down under water, a carried Antidote Vessel gives nothing while the worn one caps a 10 s slowness to 5 s and leaves a non-cancellable effect alone, a carried Panic Necklace gives nothing while the worn one grants speed after a magic hit and goes on its 2 s hurt cooldown, the pendant cancels a lightning hit but not a fall hit, and the hoppers make a 10-block fall safe, and the worn Rooted Boots replenish hunger on grass (one point per second, capped at 20) while a carried pair, a stone floor and the disabled control replenish nothing, and the worn Strider Shoes cancel hot floor damage while a carried pair does not and a magic hit still hurts, and the worn Fire Gauntlet ignites an attacked cow for 8 s while a carried one does not and a fire-immune blaze is not ignited, and the worn Thorn Pendant deals exactly 4 retaliation damage to an attacking golem while a carried one deals none, and the worn Withered Bracelet withers an attacked cow while a carried one does not, and the worn Lucky Scarf raises the fortune level a gravel loot table reads (12/12 flint at held fortune 2) while a carried one leaves it at 2, and the worn Superstitious Hat raises the looting level a cow's loot table reads (a roll above the base 2) while a carried one does not, and the worn Warp Drive keeps the thrown ender pearl, pays its 2 point hunger cost and nullifies the pearl damage while a carried drive consumes the pearl and takes the damage, and the worn Umbrella blocks a golem's hit (health stays 20 while a stick or a carried umbrella drops to 15), and the Umbrella held in the main hand raises attack damage 1.0 to 2.0 and attack speed 4.0 to 1.3333 while a stick leaves both at base, and the Umbrella's spear components reach a cow 3.4 blocks away while a stick does not, and its minecraft:spear hit knocks nothing while the stick knocks)"
fi
