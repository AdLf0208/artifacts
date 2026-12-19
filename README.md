# Artifacts — Horizon port

A clean-room Rust rewrite of
[Artifacts](https://github.com/ochotonida/artifacts) (MIT) as **one flat SDK
package** for Horizon at pin `7ec3f5b` (0.2.30, 2026-12-19), targeted at
Minecraft 26.3. Upstream read at the 1.21.1 branch `7cf7dc4` (13.2.5) and checked
against the 26.1 (`4b67278`, 15.1.3) and 26.3 (`14802e8`) branches, which behave
identically for these items.

| Item | Effect while worn in the off hand |
|---|---|
| `artifacts:bunny_hoppers` | jump strength +40 %, safe fall distance +10 blocks, fall damage multiplier unchanged (upstream default 0) |
| `artifacts:feral_claws` | attack speed +30 % |
| `artifacts:shock_pendant` | lightning damage is cancelled |
| `artifacts:crystal_heart` | maximum health +10 (upstream `healthBonus`) |
| `artifacts:power_glove` | attack damage +4 (upstream `attackDamageBonus`) |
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
| `artifacts:obsidian_skull` | a hit in `#minecraft:is_fire` while worn grants `minecraft:fire_resistance` (amplifier 0, 619-tick refresh by default) and starts the item's 60 s hurt cooldown (both config keys); its wear (60) is not carried |
| `artifacts:panic_necklace` | any damage while worn grants `minecraft:speed` (amplifier 0 by default, 179-tick refresh) and starts the item's 2 s hurt cooldown (all three config keys); its wear (500) and broken model variant are not carried |
| `artifacts:vampiric_glove` | a landed melee attack heals `min(maxHealingPerHit, absorptionRatio × min(damage dealt, victim health))`, rolled against `absorptionChance` (all three config keys); its wear (120) and broken model variant are not carried |
| `artifacts:flame_pendant` | a hit from a living attacker while worn rolls `strikeChance`; on a win the attacker is ignited for `fireDuration` seconds and the wearer gets `minecraft:fire_resistance` (amplifier 0) for the same duration when `grantFireResistance` is on, then the item goes on its `cooldown` (all four config keys); a fire-immune attacker is neither ignited nor resisted; its wear (120) is not carried |
| `artifacts:pickaxe_heater` | an ore's raw-material drop is smelted while worn: `minecraft:raw_iron` -> `minecraft:iron_ingot`, `raw_gold` -> `gold_ingot`, `raw_copper` -> `copper_ingot`, the result's count times the drop's; upstream's smelting-experience addition, wear (256) and broken model variant are not carried |
| `artifacts:rooted_boots` | standing on a block of `#artifacts:rooted_boots_grass` while worn replenishes one food point (and 1 saturation) every `hungerReplenishingDuration` seconds (a config key, default 10) while the wearer needs food; the eat sound, the post-eating plant growth, wear (400) and broken model variant are not carried |

The mod's only recipes are also carried: `artifacts:everlasting_beef` cooks
into `artifacts:eternal_steak` in a furnace (200 ticks), a smoker (100) and
on a campfire (600).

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
in `#minecraft:is_fire` and puts itself on its 60 s hurt cooldown. The Panic
Necklace grants `minecraft:speed` (amplifier 0, 179 ticks by default) after any
damage and puts itself on its 2 s hurt cooldown. The Vampiric Glove absorbs
health on a landed melee hit (`living_damage_post` records the hit, the
wearer's next tick rolls the chance and heals the capped ratio of the damage
actually dealt). The Flame Pendant resolves a hurt from a living attacker on
the wearer's next tick: it rolls `strikeChance`, ignites the attacker for
`fireDuration` seconds and grants the wearer `minecraft:fire_resistance` for
the same duration when configured, then starts its cooldown. The Shock Pendant
answers `living_incoming_damage` and
cancels a hit whose type is `minecraft:lightning_bolt` (26.3's whole
`#minecraft:is_lightning` tag).
The Pickaxe Heater answers `block_drops`: while worn, an ore's raw-material
drop becomes its smelting result (the carried vanilla smelting table), with the
result's count multiplied by the drop's.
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
src/runtime.rs       the pure rules and their 66 unit tests (69 with the schema tests)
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
