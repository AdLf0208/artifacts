# Artifacts — Horizon port

A clean-room Rust rewrite of
[Artifacts](https://github.com/ochotonida/artifacts) (MIT) as **one flat SDK
package** for Horizon at pin `ee172b7` (0.2.62, 2026-12-26), targeted at
Minecraft 26.4.1. Upstream read at the 1.21.1 branch `7cf7dc4` (13.2.5) and checked
against the 26.1 (`4b67278`, 15.1.3) and 26.3 (`14802e8`) branches, which behave
identically for these items.

| Item | Effect while worn in the off hand |
|---|---|
| `artifacts:bunny_hoppers` | jump strength +40 %, safe fall distance +10 blocks, fall damage multiplier unchanged (upstream default 0) |
| `artifacts:feral_claws` | attack speed +30 % |
| `artifacts:shock_pendant` | lightning damage is cancelled |
| `artifacts:crystal_heart` | maximum health +10 (upstream `healthBonus`); its 600 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each hurt wears the worn off-hand heart by `damageWhenHurt` (1) and the stack breaks at 600; the broken model variant is not carried |
| `artifacts:power_glove` | attack damage +4 (upstream `attackDamageBonus`); its 1500 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so every landed melee hit wears the worn off-hand glove by `damagePerAttack` (1) and the stack breaks at 1500; the broken model variant is not carried |
| `artifacts:pocket_piston` | attack knockback +0.75 (upstream `attackKnockbackBonus`) |
| `artifacts:steadfast_spikes` | knockback resistance +1 (upstream `knockbackResistance`); upstream's slip resistance is a mod attribute the pin cannot register, so it is not carried |
| `artifacts:digging_claws` | block break speed +30 % (upstream `blockBreakSpeedBonus`, ADD_MULTIPLIED_BASE); its tool-tier upgrade is not carried |
| `artifacts:cloud_in_a_bottle` | safe fall distance +3 (upstream `safeFallDistanceBonus`, ADD_VALUE: base 3 becomes 6); its double jump is not carried |
| `artifacts:charm_of_shrinking` | scale ×0.5 (upstream `scaleModifier` -0.50, ADD_MULTIPLIED_TOTAL: base 1 becomes 0.5); its toggle key and toggle-based wear are not carried |
| `artifacts:charm_of_sinking` | oxygen bonus +1.5 (upstream `oxygenBonus`, ADD_VALUE: base 0 becomes 1.5); its sinking, underwater fall immunity, toggle key and wear are not carried |
| `artifacts:night_vision_goggles` | `minecraft:night_vision` (amplifier 0) while worn; upstream's toggle key, toggle-based wear, reduced-night-vision strength and repair variant are not carried |
| `artifacts:scarf_of_invisibility` | `minecraft:invisibility` (amplifier 0) while worn; upstream's toggle key, toggle-based wear, hide-when-invisible/hide-particles components and repair variant are not carried |
| `artifacts:snorkel` | `minecraft:water_breathing` (amplifier 0, 619-tick refresh) while worn and air is replenishing (not under water), ticking down under water; upstream's `isInfinite` and duration are config keys; its underwater wear (900 at 0.2/s) and repair variant are not carried |
| `artifacts:antidote_vessel` | every effect in `#artifacts:antidote_vessel_cancellable` longer than 5 s is capped to 5 s while worn (upstream `maxEffectDuration`, a config key), keeping its amplifier and flags; its wear (100) and 2 s cooldown are not carried |
| `artifacts:obsidian_skull` | a hit in `#minecraft:is_fire` while worn grants `minecraft:fire_resistance` (amplifier 0, 619-tick refresh by default) and starts the item's 60 s hurt cooldown (both config keys); its 60 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each fire hit wears the worn off-hand skull by `damagePerActivation` (1) and the stack breaks at 60; the broken model variant is not carried |
| `artifacts:panic_necklace` | any damage while worn grants `minecraft:speed` (amplifier 0 by default, 179-tick refresh) and starts the item's 2 s hurt cooldown (all three config keys); its 500 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each hit wears the worn off-hand necklace by `damagePerActivation` (1) and the stack breaks at 500; the broken model variant is not carried |
| `artifacts:vampiric_glove` | a landed melee attack heals `min(maxHealingPerHit, absorptionRatio × min(damage dealt, victim health))`, rolled against `absorptionChance` (all three config keys); its 120 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each absorption wears the worn off-hand glove by `damagePerActivation` (1) and the stack breaks at 120; the broken model variant is not carried |
| `artifacts:flame_pendant` | a hit from a living attacker while worn rolls `strikeChance`; on a win the attacker is ignited for `fireDuration` seconds and the wearer gets `minecraft:fire_resistance` (amplifier 0) for the same duration when `grantFireResistance` is on, then the item goes on its `cooldown` (all four config keys); a fire-immune attacker is neither ignited nor resisted; its 120 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each successful activation wears the worn off-hand pendant by `damagePerActivation` (1) and the stack breaks at 120; the broken model variant is not carried |
| `artifacts:pickaxe_heater` | an ore's raw-material drop is smelted while worn: `minecraft:raw_iron` -> `minecraft:iron_ingot`, `raw_gold` -> `gold_ingot`, `raw_copper` -> `copper_ingot`, the result's count times the drop's; its 256 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each ore in `#c:ores` mined while worn wears the off-hand heater by `damagePerOreMined` (1) and the stack breaks at 256; upstream's smelting-experience addition and broken model variant are not carried |
| `artifacts:rooted_boots` | standing on a block of `#artifacts:rooted_boots_grass` while worn replenishes one food point (and 1 saturation) every `hungerReplenishingDuration` seconds (a config key, default 10) while the wearer needs food; its 400 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each replenished food point wears the worn off-hand boots by `damagePerFoodPoint` (1) and the stack breaks at 400; the eat sound, the post-eating plant growth and the broken model variant are not carried |
| `artifacts:chorus_totem` | a fatal hit while worn (and not in `#minecraft:bypasses_invulnerability`) is replaced: health 1 plus `healthRestored` (a config key, default 9), every effect cleared and a random teleport, then the totem is consumed; `enabled` is a config key |
| `artifacts:strider_shoes` | a hit whose damage type is in `#minecraft:burn_from_stepping` (`minecraft:campfire`, `hot_floor`, `sulfur_cube_hot` at 26.3) is cancelled while worn; `enabled` and `cancelHotFloorDamage` are config keys; upstream's lava-walking half is not carried (the pin has no fluid collision surface) |
| `artifacts:fire_gauntlet` | a melee attack while worn ignites a non-fire-immune target for `fireDuration` seconds (a config key, default 8); upstream adds it to its own `ATTACK_BURNING_DURATION` attribute, which the pin cannot register, so the port applies the duration directly; its 1500 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so every landed melee hit wears the worn off-hand gauntlet by `damagePerAttack` (1) whether or not the target ignites, and the stack breaks at 1500; the broken model variant is not carried |
| `artifacts:thorn_pendant` | a hit from a living attacker while worn rolls `strikeChance` (a config key, default 0.50); on a win an attackable attacker takes `minDamage + random.nextInt(maxDamage - minDamage + 1)` (`minDamage`/`maxDamage` config keys, default 2/6), then the item goes on its `cooldown` (default 2 s); its 150 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each successful retaliation wears the worn off-hand pendant by `damagePerActivation` (1) and the stack breaks at 150; the broken model variant is not carried |
| `artifacts:withered_bracelet` | a melee attack while worn rolls `witherChance` (a config key, default 0.3); on a win the target gets `minecraft:wither` at `witherLevel - 1` (default level 2) for `witherDuration * 20 + 19` ticks (default 8 s), and the item goes on its `cooldown` (default 2 s); its 450 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each wither application wears the off-hand bracelet by `damagePerActivation` (1) and the stack breaks at 450 |
| `artifacts:lucky_scarf` | a block loot table's enchantment read gets `fortuneLevelBonus` extra levels (a config key, default 1) while worn by the entity the table rolls for; its 256 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each ore mined while worn wears the off-hand scarf by `damagePerOreMined` (1) and the stack breaks at 256 |
| `artifacts:superstitious_hat` | an entity loot table's enchantment read gets `lootingLevelBonus` extra levels (a config key, default 1) while worn by the attacker the table rolls for; its 300 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each completed kill wears the worn off-hand hat by `damagePerKill` (1) and the stack breaks at 300; the broken model variant is not carried |
| `artifacts:warp_drive` | a thrown ender pearl is kept and costs `min(20, hungerCost)` food instead (both config keys), the drive goes on its `cooldown` (a config key, default 0), and the pearl's teleport damage is nullified when `nullifyEnderPearlDamage` is on; its 128 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each kept pearl wears the worn off-hand drive by `damagePerActivation` (1) and the stack breaks at 128; the broken model variant is not carried |
| `artifacts:umbrella` | a hit is blocked in full while worn (`living_shield_block`): upstream's umbrella is a shield (`isShield`) whose reduction stops every hit it reaches, except a type in `#minecraft:bypasses_shield`; while held upright in a hand (not using or swinging it), falling, without slow falling and not in water unless sinking, the fall distance is reset every tick (`UmbrellaHelper.shouldGlide`), so a fall does no damage; while held in the main hand its weapon modifiers add attack damage +1 (the stone tier's bonus) and attack speed -2.6667 (`(1/0.75)-4`), so the base 1.0/4.0 read 2.0/1.3333; the spear attack range (3.5, 5.5 in creative, hitbox margin 0.25) and the `minecraft:spear` damage type are carried as item components (`minecraft:attack_range`, `minecraft:damage_type`, both read by the pin), while the spear attack animation and the piercing weapon have no stack read at this pin (`blocked`); its 672 durability is carried (`minecraft:max_damage` + `minecraft:weapon` `item_damage_per_attack` 1), so a landed main-hand attack wears one point and the stack breaks at 672, and a hit it blocks wears it by `floor(1 + damage)` (nothing below 3), the worn off-hand stack written back on the next tick, while the raise requirement, the rain block and the flying kick are not carried |
| `artifacts:onion_ring` | edible (food nutrition 2, zero saturation); after a food finishes, the ring applies `minecraft:haste` once per food point actually restored (`min(nutrition, 20 - food)`), for `durationPerFoodPoint * 20 * points + 19` ticks at amplifier `hasteLevel - 1` (both config keys; defaults 6 s and level 2 -> amplifier 1), read from the ring worn in the off hand or from the eaten ring itself; its 640 durability is carried (`minecraft:max_damage` + `minecraft:damage`), so each application wears the worn off-hand ring by `damagePerActivation` (1) and the stack breaks at 640 |

The mod's only recipes are also carried: `artifacts:everlasting_beef` cooks
into `artifacts:eternal_steak` in a furnace (200 ticks), a smoker (100) and
on a campfire (600).

The everlasting beef and eternal steak icons are the port's own gold outlines
(`assets/artifacts/textures/item/{everlasting_beef,eternal_steak}.png`,
generated by `tools/gen_textures.py`) layered in the item models over
Minecraft's own `minecraft:item/beef` and `minecraft:item/cooked_beef`
(`layer0` the game's sprite, `layer1` the outline); the package carries no
Minecraft texture bytes.

The campsite family is carried too: the chest and barrel loot tables, and the
`artifacts:campsite` worldgen feature (registered through the pin's
`register_feature_type`) that builds the campsite from its configured-feature
JSON. At this pin a feature cannot write block entity data, so the placed chest
and barrel carry no loot table (recorded `blocked(FeatureContext::block_entity)`).

A right click with an artifact moves it into an empty off hand (`use_item` on
each item's Part); the off hand is the port's **worn slot**, and an artifact
merely carried in the inventory grants nothing. The attribute modifiers are
re-applied at the end of every server player tick (`player_tick_post`) and
refreshed as soon as the inventory changes (`player_inventory_changed`), so
taking an artifact off or disabling it removes them. The Night Vision Goggles
grant upstream's `minecraft:night_vision` effect and the Scarf of Invisibility its
`minecraft:invisibility` (both amplifier 0, 219-tick refresh) while worn, and each
is withdrawn on unequip when the active instance is the port's own. The Snorkel
refreshes `minecraft:water_breathing` (amplifier 0, 619 ticks by default) while the
wearer is not under water and lets it tick down while diving. The Obsidian Skull
grants `minecraft:fire_resistance` (amplifier 0, 619 ticks by default) after a hit
in `#minecraft:is_fire`, puts itself on its 60 s hurt cooldown, and wears one point
of its 60 durability (breaking at 60). The Panic
Necklace grants `minecraft:speed` (amplifier 0, 179 ticks by default) after any
damage and puts itself on its 2 s hurt cooldown. The Vampiric Glove absorbs
health on a landed melee hit (`living_damage_post` records the hit, the
wearer's next tick rolls the chance and heals the capped ratio of the damage
actually dealt). The Flame Pendant resolves a hurt from a living attacker on
the wearer's next tick: it rolls `strikeChance`, ignites the attacker for
`fireDuration` seconds and grants the wearer `minecraft:fire_resistance` for
the same duration when configured, then starts its cooldown. The Thorn Pendant
resolves a hurt from a living attacker the same way: it rolls `strikeChance`,
hurts an attackable attacker by a drawn `minDamage..maxDamage` through
`minecraft:thorns`, then starts its cooldown. The Shock Pendant
answers `living_incoming_damage` and
cancels a hit whose type is `minecraft:lightning_bolt` (26.3's whole
`#minecraft:is_lightning` tag), and the Strider Shoes answer the same hook and
cancel a hit whose type is in `#minecraft:burn_from_stepping` while worn.
The Fire Gauntlet answers `attack_entity`: a melee swing while worn sets the
target's remaining fire ticks to `fireDuration` seconds unless it is
fire-immune, and wears the worn gauntlet by one point of its 1500 (the stack
breaks at 1500). The Withered Bracelet answers the same hook: a melee swing while
worn rolls `witherChance`, and on a win adds `minecraft:wither` to the target
(amplifier `witherLevel - 1`, duration `witherDuration * 20 + 19` ticks), then
starts its cooldown.
The Lucky Scarf answers `enchanted_block_loot`: while worn by the entity a
block's loot table rolls for, it adds its fortune bonus to the level that read
uses (gravel's `table_bonus` at 2 + 1 levels always gives flint). It also
answers `break_block`: a block in `#c:ores` broken by the wearer wears the worn
scarf by one point of its 256, and the stack breaks at 256.
The Superstitious Hat answers `enchanted_entity_loot`: while worn by the
attacker an entity's loot table rolls for, it adds its looting bonus to the
level that read uses (a cow's leather `enchanted_count_increase`).
The Warp Drive answers `projectile_launch`: a thrown ender pearl while worn
pays `min(20, hungerCost)` food instead of the pearl, writes the held stack
back (the throw's own consume then nets nothing), starts the drive's
cooldown and wears it by one point of its 128; the pearl's teleport damage is
cancelled at `living_incoming_damage` (the `minecraft:ender_pearl` type)
while `nullifyEnderPearlDamage` is on.
The Pickaxe Heater answers `block_drops`: while worn, an ore's raw-material
drop becomes its smelting result (the carried vanilla smelting table), with the
result's count multiplied by the drop's. It also answers `break_block`: an ore
in `#c:ores` broken by the wearer wears the worn heater by one point of its
256, and the stack breaks at 256.
The Chorus Totem answers `living_death`: a fatal hit on the wearer (outside
`#minecraft:bypasses_invulnerability`) is cancelled, the effects are cleared,
the wearer is randomly teleported, health is restored to 1 + `healthRestored`
and the totem is consumed.
`config/artifacts.conf` holds upstream's defaults.

Upstream equips artifacts in its own slots (Curios on 1.21.1) and only a worn
artifact works; the pin has no custom slot registry, so the off hand is the one
worn slot and each artifact counts once. See [notes.md](notes.md) for the
upstream evidence, the helper → hook table, the deviations, the coverage table
and the verification, and
[`../_shared/upstream/artifacts/FINDINGS.md`](../_shared/upstream/artifacts/FINDINGS.md)
for the source analysis.

**Local-only**: the licence allows derivatives, but the campaign publishes
nothing without the maintainer's approval (ARCHITECTURE.md §8).

## Layout

```text
horizon-mod.toml     the only manifest: identity, api 0.2, side, the native pins
Cargo.toml           one crate; its only dependency is horizon-mod-api from .horizon/sdk/
src/lib.rs           the one #[mod_api::horizon_mod] impl Hooks, the artifact ItemPart
                     and the campsite FeatureType + its config schema
src/runtime.rs       the pure rules and their 87 unit tests (90 with the schema tests)
assets/artifacts/    models, item definitions, textures and lang for the carried items
data/artifacts/      item templates, the creative tab, loot tables and the campsite feature
tools/e2e.sh         the in-game scenario: the carried/worn pair, equip, the effects,
                     the campsite feature, the loot tables
artifacts.hmod        the delivered package
```

## Build and verify

The slice pipeline is hosted (Tier G primary): the author-repo workflow runs the
ladder (fmt, clippy, unit tests), the package build and its check/fits, and the
in-game e2e with the inverted SELFTEST leg, and uploads the delivered `.hmod`;
`mirror` deploys it to this directory. Local cargo runs are not part of the
pipeline.

```bash
cd ports/artifacts
bash ../tools/gh-slice.sh prepare artifacts
bash ../tools/gh-slice.sh dispatch artifacts
bash ../tools/gh-slice.sh watch-bg artifacts <run-id>
bash ../tools/gh-slice.sh await artifacts <run-id>
bash ../tools/gh-slice.sh mirror artifacts <run-id>   # deploys artifacts.hmod
```

`tools/e2e.sh` needs a launcher-built game carrying the package:

```bash
ports/tools/launcher-game.sh run artifacts            # builds the game, then PASS + EXIT:0
GAME=$CONTROL_GAME bash tools/e2e.sh                  # the same Nightly, no package: EXIT:1
MODE=control bash tools/e2e.sh                        # config off: CONTROL PASS + EXIT:0
SELFTEST=1 bash tools/e2e.sh                          # counterfactual: EXIT:1
```

The in-game legs and their exit statuses are in
[`../_shared/evidence/artifacts-e2e/`](../_shared/evidence/artifacts-e2e/).

The exact results are recorded in [notes.md](notes.md).
