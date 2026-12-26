# Artifacts — port notes (migrated to the SDK format, 0.2.0)

Ported from **Artifacts 13.2.5** on the **1.21.1** branch
(`ochotonida/artifacts`, **MIT**, © 2019 Wouter Pauwels) at commit
`7cf7dc42e322e13f096eea16cee17a4b400b75f7`, and checked against the
**26.1** branch `4b67278df94e4d3669119f1abb24a1c3a758afe1` (15.1.3) and the
**26.3** branch `27bab878fc038d4f7aa11e63eeb0e3adb7236620`. The three slice-1
items behave identically on all three branches. The extraction with `file:line`
evidence is in
[`../_shared/upstream/artifacts/FINDINGS.md`](../_shared/upstream/artifacts/FINDINGS.md).

**LOCAL-ONLY** until the maintainer approves publishing (ARCHITECTURE.md §8).
The licence is MIT, so derivatives are allowed; publication still needs the
maintainer's approval.

Status: **slices 1–3 implemented and verified in-game**, and the package is **one flat SDK
`.hmod`** (content and code together, the retired `.hnmod` container having been closed by
the mod-API merge). **0.2.1** is slice 3: the **off hand is the worn slot** (slot 504 to
`horizon-ctl`), and an artifact merely carried in the inventory grants nothing. The 0.1.0
bundle embedded its content with a `content_root` injection; that whole mechanism is gone,
because `assets/` and `data/` now travel inside the same package. See
[`## Migration to the SDK format`](#migration-to-the-sdk-format) for the file map, the
helper → hook table, the traps and the changelog that supersedes submission **#791**, and
[`## Slice 3`](#slice-3--the-off-hand-is-the-worn-slot-021-2026-11-20) for this slice's rule,
its red/green evidence and the coverage table.

0.2.0's `src/runtime.rs` was **byte-identical** to the retired `mixins/artifacts/runtime.rs`
(sha256 `7f23ded0…2207`, 21 tests). Slice 3 changes that file on purpose — the loadout is
built from the worn slot, not from item ids (`623c9b79…`, 24 tests) — and re-runs the in-game
leg on the launcher-built game, which the 0.2.0 migration could not.

Historical status (0.1.0): three artifact items, a pure runtime with the upstream
effect rules, four hook helpers, a valid `.hmod`/`.hnmod` that carried its own content,
the full staged `stage → check → test → build` ladder green with 0 warnings, and an
in-game default/control differential on the fast build (slice 1) plus a right-click
off-hand equip (slice 2). Slice 2 was re-verified on pin `83ad384f` with the debug build;
the embedded slice on `1d63e0a` with the game launched from the `.hnmod` alone (no
`--dev-mod`).

## Class and tier

Ledger row (`ports/ledger.csv`): **class `content`, tier `deep`**. Artifacts is
a content mod (items, the Mimic mob) and upstream needs what
`horizon/docs/modpacks.md` calls the deep tier: "entities and AI, custom
renderers and animated models, dimensions, new vanilla hooks". The port
therefore takes the **content carry-over + logic-tier slice** of that row — the
items, the effect table, and the `use_item`/`player_tick`/
`living_incoming_damage` behaviour — and records the deep half (the Mimic
entity/AI in gap A8, upstream's own equipment slots/renderers in A1) as
deferred rather than pretending it is done. Slice 2 (right-click equip) is the
audit's highest-value A2 item mapped onto the one real worn slot the pin
exposes (the off hand).

## Behaviour (slices 1 + 3)

Upstream equips artifacts in its own equipment slots (Curios on 1.21.1,
`WearableArtifactItem`; the 26.x branches use their own equipment providers) and
only a **worn** artifact grants its effect. Slice 1 stood in for the slots with
the whole inventory; slice 3 replaced that with the one worn slot the pin exposes:
the **off hand**. A carried artifact now grants nothing, and each artifact counts
at most once, like one slot. The attributes are re-applied every player tick, so
taking an artifact off or disabling it removes its modifiers.

| Artifact | Effect while worn (off hand) | Upstream |
|---|---|---|
| `artifacts:bunny_hoppers` | `minecraft:jump_strength` +0.40 `add_multiplied_base` (0.42 → 0.588); `minecraft:safe_fall_distance` +10 `add_value` (3 → 13); `minecraft:fall_damage_multiplier` +0.00 `add_multiplied_base` (unchanged at 1) | `ModItems.java:572-587`, `ItemConfigs.java:152-173` |
| `artifacts:feral_claws` | `minecraft:attack_speed` +0.30 `add_multiplied_base` (4 → 5.2) | `ModItems.java:462-467`, `ItemConfigs.java:491-501` |
| `artifacts:shock_pendant` | cancels a hit whose damage type is `minecraft:lightning_bolt` (26.3's whole `#minecraft:is_lightning` tag) | `ModItems.java:275-293`, `DamageImmunity.java:17-41`, `LivingEntityMixin.java:14-20` |

The pure core (`runtime.rs`) owns the ids, the worn set, the worn-slot rule, the
config, the attribute-effect table and the lightning decision. The glue
(`src/lib.rs`, the SDK layout has no per-hook files) reads the player's off hand,
calls `replace_attribute_modifier` for each effect, and caches each player's
loadout by entity id for the static damage hook.

### Right-click equip (slice 2)

A right click (`use_item`, API 13) with an artifact in the **main hand** and an
**empty off hand** moves that stack into the off hand, the port's worn slot.
The hook refuses when the off hand already holds anything, so an equip never
silently replaces an item, and a non-artifact is never moved. Slice 3 makes the
off hand the *only* worn slot, so the attributes apply from there and not from
the inventory.
This is upstream's `tryEquipFromUse` path (audit A2) mapped onto the one real
worn slot the pin exposes; the custom Curios-like slot stays blocked (A1,
`living_set_equipment` refuses a player's body/saddle slot).

### Why a cached loadout

`living_incoming_damage` (API 50) is a **static** hook: it receives no `Game`,
so it cannot scan the inventory. `player_tick` (API 31) runs after the
inventory tick in the same server tick and refreshes a `BTreeMap<entity id,
Carried>`; the damage hook reads that map. The host's loadout is cached under
both the hub's `host_entity` and the local body's `entity_id`, because an
integrated server can leave `PlayerMotion.entity_id` at 0.

## Config (`config/artifacts.conf`)

A missing file is written with upstream's defaults:

```
# Artifacts (Horizon) — server settings.
# Upstream's defaults; -1 cancels an ADD_MULTIPLIED_BASE bonus.
bunny_hoppers_enabled = true
bunny_hoppers_fall_damage_multiplier = 0
bunny_hoppers_safe_fall_distance_bonus = 10
bunny_hoppers_jump_strength_bonus = 0.4
feral_claws_enabled = true
feral_claws_attack_speed_bonus = 0.3
shock_pendant_enabled = true
shock_pendant_cancel_lightning_damage = true
```

| Key | Default | Range | Upstream |
|---|---|---|---|
| `bunny_hoppers_enabled` | `true` | bool | item always on; port switch |
| `bunny_hoppers_fall_damage_multiplier` | `0` | −10…10 | `fallDamageMultiplier` (`ItemConfigs.java:158`) |
| `bunny_hoppers_safe_fall_distance_bonus` | `10` | −1024…1024 | `safeFallDistanceBonus` (`ItemConfigs.java:168`) |
| `bunny_hoppers_jump_strength_bonus` | `0.4` | −1…32 | `jumpStrengthBonus` (`ItemConfigs.java:164`) |
| `feral_claws_enabled` | `true` | bool | item always on; port switch |
| `feral_claws_attack_speed_bonus` | `0.3` | −1…32 | `attackSpeedBonus` (`ItemConfigs.java:493`) |
| `shock_pendant_enabled` | `true` | bool | item always on; port switch |
| `shock_pendant_cancel_lightning_damage` | `true` | bool | `cancelLightningDamage` (`ItemConfigs.java:886`) |

A non-finite or badly typed number keeps its default; booleans that do not
parse keep theirs. Everything is read at `server_about_to_start`.

## Hooks (pin `1d63e0a`, mixins `5a64af9`) — the retired 0.1.0 mapping, kept for history

*The 0.1.0 `.hnmod` bundle's four injections. The 0.2.0 SDK package implements the same
four moments as `Hooks` methods and one `ItemPart`; the helper → hook table is in
[`## Migration to the SDK format`](#migration-to-the-sdk-format).*

| Hook | Helper | What it does |
|---|---|---|
| `server_about_to_start` (v1, API 44) | `about.rs` | Read/create `config/artifacts.conf`. |
| `player_tick` (v1, API 31) | `player.rs` | Scan the acting player's inventory/off hand, apply the attribute modifiers, cache the loadout. |
| `use_item` (v1, API 13) | `equip.rs` | A right click with an artifact in the main hand moves it to the off hand when the off hand is empty. |
| `living_incoming_damage` (v1, API 50) | `damage.rs` | Cancel a lightning hit on a player whose cached loadout has the Shock Pendant. |

The acting player comes from `native_acting_player()`. A LAN guest's inventory
is read from the hub's guest record (`game.lan`); the host's is
`game.inventory` plus `game.offhand`. Embedded tests run as
`game::artifacts::tests`.

## Content (`.hmod`)

No ATM10 jar was carried; everything comes from the **MIT upstream
repository**:

- `data/artifacts/horizon/item/{bunny_hoppers,feral_claws,shock_pendant}.json`:
  the `minecraft:stick` template with `max_stack_size: 1`, `rarity: "rare"`,
  the stick's cooking fuel removed, and `minecraft:damage_resistant` against
  `#minecraft:is_fire` (upstream items are `stacksTo(1)`, `Rarity.RARE`,
  fire resistant: `ArtifactProperties.java:254-266`).
- `assets/artifacts/items/*.json` + `models/item/*.json` (parent
  `minecraft:item/generated`) and the real 16×16 upstream textures
  (`shock_pendant.png`, `feral_claws.png`, `bunny_hoppers.png`; identical
  SHA-256 on the 1.21.1, 26.1 and 26.3 branches).
- `assets/artifacts/lang/en_us.json`: the three upstream names and
  `artifacts.creative_tab`.
- `data/artifacts/horizon/creative_tab/main.json`: the three items, with the
  Bunny Hoppers icon (upstream's tab icon, `ModItems.java:56-62`).

## Deviations and gaps

1. **One worn slot instead of one per artifact kind.** Upstream wears artifacts in
   Curios/its own equipment slots. The pin has no custom slot registry, so the port's
   worn slot is the **off hand** (slice 3): the same artifact carried in the main
   inventory or worn in an armour slot grants nothing, and a second copy of a worn
   artifact adds nothing. Upstream's own/Curios slots stay blocked (A1).
2. **Equip is a right click, not a slot UI.** Slice 2 moves a main-hand artifact into
   an **empty off hand** and refuses an occupied one; there is no drag-and-drop slot
   screen. A player wears one artifact at a time, where upstream wears one per kind.
3. **No durability/breakage (except the everlasting foods, 0.2.4).** Upstream
   artifacts lose durability on use, being hurt or mining and can break
   (`ItemConfigs` durability categories); slice 1 treats them as permanent
   while carried. The everlasting foods are the exception since 0.2.4: eating
   one wears the held stack by `damageWhenConsumed` (1 of 320) instead of
   using it up. Breakage at 320 is proved in game since 0.2.5 (the eat at
   damage 319 leaves the hand empty). The Feral Claws joined them in 0.2.6
   (1 per landed melee attack while worn, max 1500, breaks at max; upstream's
   `canBeDamaged=false` default and indestructible clamp-at-1499 are not
   carried — see the 0.2.6 section). The Bunny Hoppers joined them in 0.2.7
   (1 per fall survived undamaged past the effective threshold, max 200,
   breaks at max; same recorded deviations — see the 0.2.7 section). The
   Crystal Heart's hurt wear (max 600, 1 per hurt, 26.3
   `ItemConfigs.java:362-365`) landed in 0.2.54 (breaks at 600). The Obsidian
   Skull's fire wear (60) landed in 0.2.51 (1 per fire hit,
   breaks at 60), and the Vampiric Glove's (120, 1 per absorption) landed in
   0.2.53 (breaks at 120). The Withered Bracelet's wear (450, 1 per wither
   application) landed in 0.2.55 (breaks at 450), and the Superstitious Hat's
   wear (300, 1 per kill) landed in 0.2.60 (breaks at 300).
4. **No cooldowns (except the everlasting foods, 0.2.4).** The everlasting
   foods go on their 15 s use cooldown after being eaten. The Shock Pendant's
   cancel has **no cooldown upstream** (audit-closed 0.2.6): the cancel is
   `DamageImmunity(..., EntityCondition.ALWAYS)` and the 2 s `ItemConfigs`
   cooldown gates the retaliation strike after an activation, not the cancel
   (retaliation stays deviation 5). The Feral Claws' per-attack durability
   landed in 0.2.6 (deviation 3).
5. **No particles/sounds (retaliation landed for the pendant, 0.2.8).** The
   Shock Pendant's 25 % lightning strike landed in 0.2.8 (40-tick cooldown,
   1 wear per activation, max 50; the upstream can-see-sky condition is not
   carried). The Bunny Hoppers' rabbit hurt sound is rule-only since 0.2.10
   (unit-proved; glue `blocked(no ctl sound readback)` — the audio census is
   null under `HORIZON_NO_AUDIO=1` and ctl events has no sound kind).
6. **Fall damage multiplier default is upstream's 0, not −1.** Upstream's
   default does not change the vanilla multiplier; the benefit is the +10 safe
   fall distance. A pack can set `-1` to cancel fall damage entirely.
7. **Other artifacts, the Mimic, campsite loot and the config UI** are out of
   scope for slice 1.
8. **Client tooltip generation only (0.2.9, readback blocked).** The runtime
   now generates upstream's ability lines (`runtime::tooltip_lines`, unit-
   proved) and the 0.2.9 package carries that source, but no client glue is
   wired and no ctl readback exists at this pin:
   `blocked(no ctl tooltip readback)` for the glue half. No behaviour change
   for players until a readback route exists to prove the glue in game.
9. **One-tick loadout cache.** `living_incoming_damage` is static, so the
   Shock Pendant decision reads the `player_tick` cache. A pickup and a hit in
   the same tick are not protected; the next tick is. Inherent to the static
   hook at this pin.

## Embedded content (AE2 pattern) — retired in 0.2.0

> **Retired 2026-11-18.** Horizon's mod-API merge (#16941) replaced the `.hnmod`
> container with one flat `.hmod` that carries content *and* code, so this whole
> mechanism — the `content_root` injection, `native_data!`, the embedded
> `data/artifacts-content.hmod` and the `.horizon-cache` write — has no job left and was
> deleted. `assets/` and `data/` are in the package itself now; the section below is the
> 0.1.0 record (its in-game transcript is still the evidence that the items register).

The registry stores **one file per project** (playbook §1.0), so a port with both
halves could not be listed faithfully: an `.hnmod` is code-only and an `.hmod`
is content. This bundle now carries its content, exactly as the merged AE2 entry
does:

- **`mixins/artifacts/data/artifacts-content.hmod`** is the built
  `content/artifacts.hmod`, byte for byte (4,492 B, `d2136172…321d`).
  `tools/package.py` packs the bundle's top-level `.rs`/`.toml` **and**
  everything under `data/` as `mixins/<id>/data/…`, with the same fixed zip
  timestamps, so a rebuild reproduces the SHA-256 (two consecutive runs:
  identical). It refuses a `data/<id>-content.hmod` that is not byte-identical
  to `content/<id>.hmod`, so a rebuilt content mod can never ship stale.
- **`mixins/artifacts/embedded_content.rs`** with the `embedded-content`
  `[[injection]]` (`target = "horizon_client::game::mods::content_root"`,
  `kind = "HEAD"`, `cancellable = true`, bindings `root`/`enabled`/`dev`)
  compiles the file in with `native_data!` (API 41), writes it to
  `.horizon-cache/artifacts-embedded-content.hmod` when the copy on disk
  differs, appends it to the dev-mod list and returns its `content_root`. The
  helper calls `content_root` once more and stops at its own
  `dev.contains(&file)` guard, so the second call runs the vanilla body — the
  same one-level recursion AE2 uses. An unwritable cache logs a warning and
  `Continue`s (no content) instead of failing the game.

Verified in game with **only the bundle** (`EMBEDDED=1`, no `--dev-mod`): the
whole slice-1/2 scenario passes, and the file the helper wrote is byte-identical
to `content/artifacts.hmod`. The control (`CONTROL=1`) launches the same binary
with `.horizon-cache` replaced by a plain file, so the helper refuses its
content: `item replace … artifacts:bunny_hoppers` gives nothing and
`setblock … artifacts:bunny_hoppers` leaves `minecraft:air` — the ids are
unknown without the embedded file, so the PASS is not vacuous.

This makes the `.hnmod` the single listable artifact of this port; it does not by
itself publish it (licence approval is still required, ARCHITECTURE.md §8).

### In-game transcript (quoted from `e2e-embedded.log`)

```
== control: the same game with no embedded content file ==
  without the embedded file: no artifacts item, the block stayed minecraft:air
  launch: no --dev-mod; the bundle carries its own content
  embedded content: 4492 B at /tmp/opencode/artifacts-home.RZNonJ/.horizon-cache/artifacts-embedded-content.hmod, identical to content/artifacts.hmod
minecraft:attack_speed = 5.2 (one feral claws (+30%))
minecraft:safe_fall_distance = 13.0 (safe fall +10)
health 20 (the pendant cancels lightning)
health 20 (the hoppers make a 10-block fall safe)
right-click equip: offhand artifacts:feral_claws, main hand 'empty'
PASS: one bundle, no --dev-mod: the embedded content gave the three ids …
EXIT:0
```

The same scenario with `SELFTEST=1` ends `FAIL` + `EXIT:1`
(`e2e-embedded-selftest.log`).

## Migration to the SDK format

*Migrated 2026-11-18 from the retired `.hnmod` container, following the verified recipe in
`ports/imfast/notes.md` → `## Migration to the SDK format`. Pins: nightly
**`0b14f8acfd97fa2c750e42795249dcc981178ca4`**, mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, launcher ≥ 0.2.70. The registry closed
this bundle's submission (#791) with the rest on 2026-11-18; the SDK package supersedes
it.*

**Why.** Horizon's mod-API merge (#16941) retired `.hnmod`: one flat `.hmod` now carries
content, native code, or both, and the launcher compiles it against the build `[native]`
pins. For this port that removed the whole split-package workaround — the content is no
longer embedded through a `content_root` injection, it is simply `assets/` and `data/` in
the same package.

**What changed, and what did not.** `src/runtime.rs` (the ids, the config parse/format,
the attribute table, the lightning decision, 21 tests) is **byte-identical** —
`sha256 7f23ded00061da0c017766478ad229d6601edf559369a42a3560c0a51b8b2207` for both the
working file, the retired `mixins/artifacts/runtime.rs` and the copy inside the built
package (`evidence/artifacts/sdk-runtime-cmp.txt`). The carried content is byte-identical
too: all 14 `assets/` + `data/` files compare equal to the 0.1.0 content package's entries
(`LICENSE`/`LICENSE-NOTICE.md` are the same bytes as the two files that used to sit in
`data/artifacts/license/`, now at the package root). Every number, id and rule still lives
in `runtime.rs`; only the glue, the manifest and the packaging were rewritten.

### File map (0.2.0)

| Path | What it is |
|---|---|
| `horizon-mod.toml` | the only manifest: `id = "artifacts"`, `version = "0.2.0"`, `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]`, `[native]` pinned to `0b14f8a` / `e59da90`, `game = "26.3"` |
| `Cargo.toml` | one crate; the only dependency is `horizon-mod-api` from `.horizon/sdk/` (no registry dependency, so no `Cargo.lock` is packed) |
| `src/lib.rs` | the one `#[mod_api::horizon_mod] impl Hooks` — `register`, `server_about_to_start`, `player_tick_post`, `living_incoming_damage`, `player_logged_out` — plus the artifact `ItemPart` and the `Ids` table |
| `src/runtime.rs` | the pure core, carried byte-for-byte, with its 21 tests |
| `assets/artifacts/` | the three items' definitions, models, textures and `en_us` lang (unchanged) |
| `data/artifacts/` | the three `horizon/item/*.json` templates and the creative tab (unchanged) |
| `LICENSE`, `LICENSE-NOTICE.md`, `README.md`, `AGENTS.md` | root files the packer includes; the licence travels inside the package |
| `tools/e2e.sh` | the in-game scenario and its assertions, unchanged (format-independent) |
| `artifacts.hmod` | the delivered package, 23,267 B, sha256 `72ebd4a2…cae3` |
| `.gitignore` | `/target`, `/.horizon`, `/Cargo.lock` |

### Files deleted, and where the evidence went

Into `ports/_shared/evidence/artifacts/retired-hnmod-0.1.0/`, **before** the first build:

| Deleted | Why |
|---|---|
| `mixins/artifacts/` (`horizon-mixin.toml`, `runtime.rs`, `support.rs`, `about.rs`, `player.rs`, `equip.rs`, `damage.rs`, `embedded_content.rs`, `data/`) | the container is retired; `runtime.rs` moved to `src/` |
| `artifacts.hnmod` (0.1.0, sha256 `99c2f00f…920b`) | unloadable on launcher ≥ 0.2.70 |
| `compatibility.json` | `[native]` in the manifest is the pin now |
| `rust-toolchain.toml` | the pinned Horizon commit and the launcher decide the toolchain |
| `tools/horizon.py`, `tools/package.py`, `tools/package.sh`, `tools/stamp_license.py`, `tools/test_stage.py`, `tools/test_template.py`, `tools/audit/` | staging, `.hnmod` packaging and the plan-fixture tests are gone |
| `.github/workflows/ci.yml` | it ran the retired ladder |
| `content/` (`horizon-mod.toml` + the built `artifacts.hmod`) | it was a second project inside the port root, which the packer refuses |

**Kept:** `tools/e2e.sh`, `notes.md`, `FINDINGS.md`, `VALIDATION.md`, `REPIN-AUDIT.md`,
`LICENSE`, `LICENSE-NOTICE.md`, and `content/`'s `assets/` + `data/` (moved to the root).

### Helper → hook, one by one

| 0.1.0 `.hnmod` | 0.2.0 SDK | What the mapping had to solve |
|---|---|---|
| `[[injection]] hook = "server_about_to_start"` (API 44), helper `about.rs`, binding `game` | `fn server_about_to_start(&self, host: &mut dyn ServerHost, event: &mut ServerAboutToStartEvent)` | config through the mod's own checked service: `host.config_files()` + `ConfigPath::new("artifacts.conf")` → `config/artifacts.conf`, with `read`/`write` instead of `Game::native_config_dir()` + `fs::*`. Same file, same name, same defaults. |
| `[[injection]] hook = "player_tick"` (API 31), helper `player.rs`, binding `game` | `fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent)` | the hook was **renamed**: there is no `player_tick` in the SDK catalog at all, only `player_tick_pre`/`player_tick_post`, and they fire on **both** logical sides — the glue matches `HostSide::Server` and does nothing on a client. `event.player: PlayerRef` names the ticked player, so 0.1.0's "cache under both the hub's `host_entity` and the local body's id" workaround is gone; the inventory comes from `PlayerRef::inventory_slots(host)` (0–35 main, 40 off hand) instead of `game.inventory` / `game.offhand` / `game.lan.hub.guests`. |
| `[[injection]] hook = "use_item"` (API 13 v1, global, `claimed: &mut bool`), helper `equip.rs` | `impl ItemPart for ArtifactPart { fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> }`, attached to the three items in `register` | the global v1 `use_item` is **gone**: the moment is a Part now, called only for the items it is attached to, which is exactly what the old helper's own stack comparison faked. `claimed = true` → `Some(InteractionResult::SuccessServer)`; `event.hand` (`Hand::Main`) replaces the `game.held()` test; the move is `LivingRef::set_equipment(MainHand, None)` then `set_equipment(OffHand, Some(stack))` instead of writing `game.offhand`. |
| `[[injection]] hook = "living_incoming_damage"` (API 50, static), helper `damage.rs`, binding `canceled: &mut bool` | `fn living_incoming_damage(&self, level: &mut dyn LevelRandomHost, event: &mut LivingIncomingDamageEvent<'_>) -> Flow` | the hook survives with a richer event: `event.kind`, `event.source.damage_type` (`HurtSource`) and `event.cancelled` replace the loose `kind`/`damage_type`/`canceled` bindings, and the contract is `cancel`, so `Flow::Cancel` is the idiomatic answer (setting `event.cancelled` would work too). The host is still **level-only**, so the cached loadout stays. |
| `[[injection]] target = horizon_client::game::mods::content_root` (AE2 pattern), helper `embedded_content.rs`, `native_data!("artifacts", "artifacts-content.hmod")`, `mixins/artifacts/data/artifacts-content.hmod` | **deleted** | the package carries `assets/` and `data/`: no write to `.horizon-cache`, no dev-mod list, no one-level recursion, and no way for the embedded copy to go stale. |
| `[[module]] runtime` (`crate::game::artifacts`) and `[[module]] state` (`artifacts_state`), `static CORE: Mutex<Option<Core>>` | `pub mod runtime;` + a `Mutex<State>` field on the mod struct | no plan section: `runtime.rs` is an ordinary module, and the macro boxes one `Default` instance for the session, so the state is a field. `Hooks: Any + Send + Sync` ⇒ `Mutex`. |
| `native_acting_player()`, `game.player.entity_id`, `game.lan.hub.guests` | `event.player: PlayerRef`, `PlayerRef::entity().id()` | one identity from the event instead of guessing between the hub record and the local body. |

### Gaps and debts recorded by this migration

1. **The one-tick loadout cache stays (deviation 9, unchanged).** `living_incoming_damage`
   is handed a `LevelRandomHost`, which is `LevelHost` + the level's random stream: blocks
   and the level's own attachments, **no** entity or player access, so the pendant decision
   still cannot read an inventory at hit time and still reads the cache
   `player_tick_post` refreshed. A pickup and a lightning hit in the *same* tick is still
   unprotected; the next tick is. **Issue shape:** *"Give the damage hooks a host that can
   read the hurt entity's inventory (or an `EntityRef`), so a hit-time decision needs no
   cache."*
2. **`player_inventory_changed` is the cheaper hook, not adopted.** The SDK has a server
   `player_inventory_changed(player, stacks)` (the 41 `Inventory` slots, also fired at a
   player's first check after joining) that would replace the per-tick inventory walk with
   an event. Not adopted here because the migration's contract is the *same* behaviour
   (0.1.0 re-applied the modifiers every tick, which also repairs a modifier lost to a
   respawn); it is the obvious next slice and needs an in-game differential.
3. **No logging in the package.** 0.1.0 logged the config path and every refused modifier
   through `log`; `horizon-mod-api` depends on `log` but does not re-export it, so using it
   means a registry dependency, and a registry dependency means a packed `Cargo.lock` —
   which changes the artifact and pins crates newer than the SDK's own lock (reference trap
   5). This package carries none; the four places that used to log now keep their defaults
   silently, and `notes.md` is the record.
4. **The modifier ids are the runtime's**, parsed with `Identifier::parse`; a malformed one
   is skipped rather than panicking inside a hook (it can only be a bug in the constants).
5. **The in-game e2e was not re-run** — it needs a *launcher-built* game carrying the
   package (`horizon-launcher native-build <port> … --trust-native-code`), and
   `horizon-launcher` is not installed here. `tools/e2e.sh` and its assertions are kept
   unchanged; the 0.1.0 runs stand as the behaviour's evidence, and what changed is the
   transport of the same four decisions, not the rules. **Resolved in 0.2.1:** the launcher
   pipeline (`ports/tools/launcher-game.sh`, `ports/_shared/launcher-e2e.md`) now exists;
   slice 3 rebuilt the game with this package and ran the leg to `PASS` + `EXIT:0`, with the
   package-absent, config-off and selftest legs all `EXIT:1` (§Verification, 0.2.1).
6. **Content is unchanged on purpose.** No item, recipe, model, texture or lang file was
   edited; the only content-side change is where the licence texts live (package root
   instead of `data/artifacts/license/`, same bytes, still inside the package).

### Traps the next migration must know (beyond imfast's 15)

1. **A retired `content/` folder is a second project.** `content/horizon-mod.toml` +
   `content/assets` + `content/data` inside the port root is what the packer refuses
   ("only package paths"); move `assets/` and `data/` to the root and delete `content/`
   *before* the first build, exactly as `mixins/` had to go.
2. **Content items get behaviour from `register`.** `r.item_key("artifacts:feral_claws")`
   then `r.item_part(key, Part)`; the keys are validated after all declarations, so a
   missing item refuses the mod instead of silently doing nothing. A `data/`-declared item
   needs no `native_blocks`/`native_items`.
3. **The API resolves id → key, never key → id.** There is no public `ItemKey::id()`; the
   glue keeps a small `Ids` table and maps a stack's key back to the runtime's `&'static
   str` id through it. Do not invent a lookup.
4. **Handle reads are called on the handle, not the host.**
   `player.inventory_slots(host)`, not `host.player_inventory_slots(player)` — the host
   trait's method of that name is the backend one and is not in scope.
5. **A `side = "both"` hook must be matched on `HostSide`.** `player_tick_pre/_post` and
   `use_item` run on the client window too; writing there is refused, so take
   `HostSide::Server(host)` and return early otherwise.
6. **`use std::sync::OnceLock` + `Ids` is the way to keep `register`'s keys**, because
   `register(&self, …)` gets no later access to the registrar and every other hook is
   `&self` as well.
7. **`mod_api::prelude::*` can be an unused import** (host methods are inherent on
   `dyn ServerHost`), and `-D warnings` makes that fatal — drop it if nothing needs it.
8. **Root files are packed.** A stale `README.md`/`AGENTS.md` describing `mixins/` and
   `tools/horizon.py` would ship inside the `.hmod`; rewrite them in the same job.
9. **`cargo horizon-mod build` reports the SDK it used** (`SDK 0b14f8a … in ./.horizon/sdk`);
   seeding `.horizon/sdk` from another port at the same pin is enough to work offline, and
   two consecutive builds of the same tree produced the same 23,267 B and sha256
   `72ebd4a2…`.
10. **`check --uses` prints nothing for a package with content**, but the package's own
    `uses.json` (151 entries here) is the surface record: `hook:server_about_to_start`,
    `hook:player_tick_post(.player)`, `hook:use_item(.stack/.hand/.player)`,
    `hook:living_incoming_damage(.entity/.kind/.source/.cancelled)`,
    `hook:player_logged_out`, `method:ItemPart::use_item`, `method:ItemsRegistrar::item_key`,
    `method:ConfigFiles::{read,write}`, `handle:LivingRef::{equipment,set_equipment,
    replace_attribute_modifier,remove_attribute_modifier}`,
    `handle:PlayerRef::{entity,inventory_slots}`, `handle:Identifier::parse`,
    `handle:AttributeModifier::new`, `macro:horizon_mod`/`horizon_part`,
    `part:item`/`entity`, `capability:registries`.

### Changelog / supersede text (for `submit/artifacts-0.2.0`)

> **Artifacts 0.2.0 — the SDK package.** Republished as a native `.hmod` with the
> mod-API SDK from nightly `0b14f8a` (mixins `e59da90`, launcher ≥ 0.2.70), superseding
> **#791**, closed by the 2026-11-18 format purge: the `.hnmod` container is retired and
> does not load.
>
> **One file, both halves.** The three artifact items (`assets/`, `data/`) now travel
> inside the same package as the code, so the 0.1.0 workaround — a `content_root`
> injection writing an embedded `artifacts-content.hmod` to `.horizon-cache` and appending
> it to the dev-mod list — is deleted. Nothing else about the content changed.
>
> **Same behaviour, typed glue.** The rules are the same file, byte for byte
> (`src/runtime.rs`, 21 tests). The four moments became SDK hooks: `server_about_to_start`
> (config through the mod's own `config/` service), `player_tick_post` (was `player_tick`;
> the loadout and the attribute modifiers), an `ItemPart::use_item` on each artifact (was
> the global v1 `use_item`; a right click into an empty off hand), and
> `living_incoming_damage` (the Shock Pendant's cancel, now `Flow::Cancel`). The worn-slot
> substitute, the config keys and their defaults, and the deferral of the Mimic, the other
> artifacts and the custom slots are unchanged.
>
> **Known**: the damage hook is still handed a level-only host, so the pendant decision
> reads a one-tick loadout cache (`player_tick_post`); a hit in the same tick as a pickup
> is not protected.

### Changelog / supersede text (for the 0.2.1 update PR)

> **Artifacts 0.2.1 — the off hand is the worn slot.** An update of the published
> `artifacts` entry, not a first publication: **keep the existing `0.2.0` `[[versions]]`
> record and add this one** (`file = "artifacts.hmod"`, 23,830 B, sha256
> `0a4cf99d…4914`). Built against the same pins: game 26.3, Horizon `0b14f8a`, mixins
> `e59da90`.
>
> **What changed.** Upstream only grants an artifact's effect while it is *worn*. 0.2.0
> treated the whole main inventory as worn, so a Feral Claws carried in the backpack gave
> +30 % attack speed. 0.2.1 makes the **off hand the one worn slot**: a right click moves an
> artifact there (as in 0.2.0), its effect applies from there, and an artifact merely
> carried grants nothing. The Shock Pendant's lightning immunity follows the same rule. The
> three effects, their config keys and defaults, and the deferral of the other artifacts,
> the custom slot registry and the Mimic are unchanged.
>
> **Evidence.** The in-game leg is green on a launcher-built game (`PASS` + `EXIT:0`), the
> same scenario against 0.2.0 fails at the carried assertion (`EXIT:1`), the package-absent
> control and the `SELFTEST=1` counterfactual both end `EXIT:1`, and the config-off control
> leg ends `CONTROL PASS` + `EXIT:0`. 24 unit tests, clippy `-D warnings` clean,
> `cargo horizon-mod check`/`fits --build 0b14f8a` exit 0.

## Slice 3 — the off hand is the worn slot (0.2.1, 2026-11-20)

### The slice, quoted from the record

- The status line this slice started from: "slices 1 + 2 implemented and verified in-game …
  plus a right-click off-hand equip (slice 2)" (it now reads slices 1–3).
- `### Right-click equip (slice 2)`: "A right click (`use_item`, API 13) with an artifact in the
  **main hand** and an **empty off hand** moves that stack into the off hand, the port's worn
  slot. … The existing inventory scan already counts the off hand, so the attributes keep
  applying."
- Deviation 1: "**Inventory instead of slots.** Upstream wears artifacts in Curios/its own
  equipment slots; the port treats the main inventory and off hand as the worn slots. … carrying
  an artifact is the same as wearing it."
- Orchestrator assignment (`ports/_shared/HANDOVER.md` §0ba): "`artifacts` | **off-hand equip** —
  the item's effect applies from the off hand (slot 504)".

The **equip** half (slice 2) is implemented and was re-verified on 0.2.0 today. What is still
slice 1's stand-in is the **source** of the effect: the whole main inventory counts, so an
artifact is exactly as good merely carried as worn. This slice closes deviation 1's effect half:
the off hand is the only worn slot and a carried artifact grants nothing. That is upstream's
rule ("a worn item adds a permanent modifier", `FINDINGS.md` §Attribute modifiers), and it is
the assertion the 0.2.0 package fails — a carried Feral Claws gives 5.2 there.

### Plan (TDD, in this order)

1. **`src/runtime.rs`, red first**: `WORN_SLOT` (the `Inventory` off-hand number, 40) +
   `is_worn_slot`, `worn_from_slots((slot, artifact, count)…)`, `Loadout::wear`; tests for
   the off hand vs 0/8/35 (main inventory) vs 36–39/41/42 (other equipment), a zero count and a
   duplicate. `add_stack`/`from_stacks` go: the loadout is built from slots now.
2. **`src/lib.rs`**: `worn()` builds the loadout from `inventory_slots` keeping only
   `is_worn_slot`; the tick, attribute and damage paths keep their shape (the cache is still
   refreshed every tick and read by the static damage hook).
3. **`tools/e2e.sh`**: `wear`/`clear_all`/`hold_item` helpers; a **carried** phase (4.0) before the **worn**
   phase (5.2) with the same item; every effect phase wears its artifact first; every existing
   assertion text kept; the worn phase also asserts `ctl inventory`'s `offhand.slot == 504`;
   an unknown item id (`artifacts:not_an_artifact`) is refused by `/give` and enters nothing
   (parity rule, items family).
4. **Prove it red against 0.2.0** (the carried phase) and green on 0.2.1; the control leg
   (`GAME=$CONTROL_GAME`) and `SELFTEST=1` still end `EXIT:1`.
5. Version **0.2.1**; rebuild, record bytes/sha256, update this file, `README.md`,
   `VALIDATION.md`, the manifest and the crate; add the coverage table.

**Recipes (parity rule, checked before writing any):** upstream ships **no recipe for the three
artifacts** — they are loot-only (campsite/mimic loot, deviation 7). The pack's jar
`artifacts-neoforge-13.2.5.jar` carries exactly three recipe files, all `eternal_steak`
(`data/artifacts/recipe/eternal_steak_{campfire,furnace,smoker}.json`), and the 26.3 branch's
generated resources carry the same three and nothing else
(`common/src/generated/resources/data/artifacts/recipe/`, read through the GitHub tree API). So
the package carries no recipe and there is nothing to craft; adding one would invent content the
mod does not have. The item family is proved by give → read back → effect, and the unknown id is
proved refused.

**Left for later** (unchanged from the gap list): `player_inventory_changed` (migration gap 2),
durability/breakage (A3), cooldowns (A4), retaliation/particles (A5), the other ~45 artifacts
(A7), the Mimic (A8), campsite loot (A9), the config UI (A10), the tooltip (A11), and the
one-tick damage-cache blind spot (A12).

### Coverage (parity rule, 2026-11-20)

| Family in the jar | State | Where it is proved |
|---|---|---|
| recipes for the three artifacts | not ported (upstream ships none — loot-only) | jar inventory + the 26.3 generated tree, quoted above |
| `artifacts:everlasting_beef` → `artifacts:eternal_steak` (furnace 200t, smoker 100t, campfire 600t) | tested (0.2.3) | e2e cooking legs, run 49657796167; unit `eternal_steak_recipes_match_upstream` |
| `artifacts:bunny_hoppers` — jump strength, safe fall, fall multiplier | tested | e2e "worn Bunny Hoppers" + the 10-block fall; unit `bunny_hoppers_adds_three_modifiers` |
| `artifacts:bunny_hoppers` — fall-survived wear 1/fall, max 200, breaks at max | tested (0.2.7) | e2e "survived falls wear the worn hoppers": 3 falls → offhand damage 3/200, fall at 199 → offhand `item:null`, held-not-worn 0/200; unit `bunny_hoppers_fall_wear_matches_upstream`; GH run 49706936522 |
| `artifacts:feral_claws` — attack speed | tested | e2e "merely carried / worn Feral Claws"; unit `feral_claws_adds_attack_speed` |
| `artifacts:feral_claws` — melee wear 1/attack, max 1500, breaks at max | tested (0.2.6) | e2e "melee attacks wear the worn claws": held-not-worn 0/1500, 3 worn attacks → offhand damage 3/1500, attack at 1499 → offhand `item:null`; unit `feral_claws_wear_matches_upstream`; GH run 49697552657 |
| `artifacts:shock_pendant` — no cancel cooldown (second immediate hit) | tested (0.2.6) | e2e "cancels a second immediate lightning hit (no cancel cooldown)", health 20 both hits; upstream `DamageImmunity ALWAYS` (`ModItems.java:286-292`) |
| `artifacts:shock_pendant` — lightning immunity | tested | e2e "worn Shock Pendant" + the fall-hit differential; unit `shock_pendant_blocks_lightning` |
| `artifacts:shock_pendant` — retaliation strike 25 %, 40t cooldown, wear 1/activation max 50 | tested (0.2.8) | e2e counted `/damage by` hits: control golem health 100 unchanged, worn activations at hits 6/12 (gaps 97t, ≥34 asserted), pendant damage == activations, golem health 100→95→73; unit `shock_pendant_retaliation_matches_upstream`; GH run 49724130788 |
| the three item ids (give, read back) and an unknown id refused | tested | e2e "every content item id is giveable, an unknown id is refused" |
| right-click equip into an empty off hand; an occupied off hand is refused; a non-artifact is never moved | tested | e2e "right click equip"; unit `an_artifact_equips_only_into_an_empty_off_hand` |
| worn slot vs carried inventory | tested | e2e "the off hand is the worn slot, the inventory is not"; unit `only_the_off_hand_is_worn` |
| `config/artifacts.conf` (all keys) | tested | e2e control leg (all three disabled) + unit `config_parses_and_clamps`/`config_round_trips` |
| `player_inventory_changed` refresh of the worn loadout (0.2.2) | tested | unit `inventory_changed_stacks_use_the_same_worn_slot`; hosted run 49608745176 headline legs green same run (carried 4.0 / worn 5.2, pendant cancel) |
| everlasting foods: eat wears 1/320 + 15 s use cooldown (`damageWhenConsumed`, `useCooldown`) | tested (0.2.4; beef + breakage 0.2.5) | e2e "eating wears it (damage 1/320), then the 15 s cooldown refuses", run 49667673792; 0.2.5 Circle run 039b4a54-8b00-4c43-bbe3-28b3291cb9f0: beef `ate everlasting_beef: held damage 1/320`, second beef use refused, steak at 319 `ate worn eternal_steak: held null, inventory eternal_steak 0`; unit `everlasting_food_rules_match_upstream` |
| durability/breakage (other artifacts' hurt/jump wear; hoppers jump wear is upstream-default 0) | not ported | notes deviation 3; A3 (campsite loot is the next slice) |
| Bunny Hoppers rabbit hurt sound | blocked(no ctl sound readback) | rule tested (0.2.10: unit `bunny_hoppers_hurt_sound_matches_upstream`, GH run 49735077138 census `null` in-run); glue deferred until a readback route exists |
| client tooltip lines (generation) | blocked(no ctl tooltip readback) | generation tested (0.2.9: unit `tooltip_lines_match_upstream_lang`, GH run 49729262261, package rebuilt to match tree); glue deferred until a readback route exists |
| campsite chest + barrel loot tables (26.3 data, 12 files) | tested (0.2.11) | e2e "Campsite loot": chest 5 stacks within its 4 pools and 3..12 bound, barrel/tnt sub-table, top barrel on its 0.7 gate (attempt 3), assigned chest fills 19 slots vs a no-table control holding only the stick; GH run 49879748991 |
| `artifacts:config_value` loot condition (artifact table's generate-as-loot gate) | tested (0.2.11) | e2e "artifact table rolled 1 stacks: {artifacts:bunny_hoppers:1}"; unit `loot_config_value_follows_the_registered_items_and_switches`; the all-disabled direction is unit-proved only (the hosted workflow runs no control leg) |
| `artifacts:artifact_rarity_adjusted_chance` (the chest's artifact pool) | blocked(no artifact rarity condition) | formula is Java code with no public spec; the chest table is carried verbatim and that pool drops nothing (unclaimed condition fails, pin loot.rs:1997) |
| campsite worldgen feature (places the chest/barrel the tables above fill) | tested (0.2.12) | e2e "Campsite feature" (GH run 49913599533): `/place feature artifacts:campsite` at 44 202 44 → campfire origin, 21-position floor, one chest/furnace/crafting station/barrel, 2 bed blocks; the chest LootTable write is `blocked(FeatureContext::block_entity)` and recorded; SELFTEST `EXIT:1` naming the observed chest. The section 0.2.12 lists the still-blocked parts (loot table write, Mimic spawn, modded-chest tag, placement modifiers) |
| `artifacts:crystal_heart` — max health +10 while worn | tested (0.2.13) | e2e "Crystal Heart: max health +10 while worn, nothing while carried" (GH run 49963143166): carried 20.0, worn 30.0, taken off 20.0; unit `crystal_heart_adds_max_health` |
| `artifacts:crystal_heart` - wear (600), 1 per hurt, breaks at 600 | tested (0.2.54) | e2e "Crystal Heart" (GH run 51344699259): carried heart 0/600 untouched, worn heart damage 1/600 after one magic hit, the hurt at damage 599 leaves the off hand `{"item":null,"slot":564}` and the +10 max health gone; unit `crystal_heart_wear_matches_upstream` |
| `artifacts:crystal_heart` - broken model variant | not carried | no wear-state model surface; the 0.2.13/0.2.54 sections record it |
| `artifacts:power_glove` — attack damage +4 while worn | tested (0.2.14) | e2e "Power Glove: attack damage +4 while worn, nothing while carried" (GH run 49977711113): carried 1.0, worn 5.0, taken off 1.0; unit `power_glove_adds_attack_damage` |
| `artifacts:power_glove` - wear (1500), 1 per landed melee attack, breaks at 1500 | tested (0.2.61) | e2e "Power Glove: melee attacks wear the worn glove 1 per attack" (GH run 51936131188): held-not-worn glove 0/1500 untouched, three landed melee attacks wear the worn glove to 3/1500 (`durability_left 1497`, slot 564), the attack at damage 1499 empties the off hand `{"item":null,"slot":564}`; unit `power_glove_wear_matches_upstream` |
| `artifacts:pocket_piston` — attack knockback +0.75 while worn | tested (0.2.15) | e2e "Pocket Piston: attack knockback +0.75 while worn, nothing while carried" (GH run 49982962077): carried 0.0, worn 0.75, taken off 0.0; unit `pocket_piston_adds_attack_knockback` |
| `artifacts:steadfast_spikes` — knockback resistance +1 while worn | tested (0.2.16) | e2e "Steadfast Spikes: knockback resistance +1 while worn, nothing while carried" (GH run 50006790783): carried 0.0, worn 1.0, taken off 0.0; unit `steadfast_spikes_adds_knockback_resistance`; upstream's slip resistance is a mod attribute the pin cannot register (not carried) |
| `artifacts:digging_claws` — block break speed +30% while worn | tested (0.2.17) | e2e "Digging Claws: block break speed +30% while worn, nothing while carried" (GH run 50035318638): carried 1.0, worn 1.3, taken off 1.0; unit `digging_claws_adds_block_break_speed` |
| `artifacts:digging_claws` — tool-tier upgrade, wear, artifact-pool entry | not ported | no tool-tier/component surface and no wear state (deviation 3); its `items/digging_claws.json` table and the `artifacts:mineable/digging_claws` block tag are not carried (the artifact pool stays the 0.2.11 four-item reduction) |
| `artifacts:cloud_in_a_bottle` — safe fall distance +3 while worn | tested (0.2.18) | e2e "Cloud in a Bottle: safe fall +3 while worn, nothing while carried" (GH run 50043679206): carried 3.0, worn 6.0, taken off 3.0; unit `cloud_in_a_bottle_adds_safe_fall_distance` |
| `artifacts:cloud_in_a_bottle` — double jump (motion write, durability 120, 1 per jump) | not ported | a separate behaviour needing key input and motion writes; the port carries the attribute rule only (0.2.18 section) |
| `artifacts:charm_of_shrinking` — scale -50% while worn | tested (0.2.19) | e2e "Charm of Shrinking: scale -50% while worn, nothing while carried" (GH run 50070589164): carried 1.0, worn 0.5, taken off 1.0; unit `charm_of_shrinking_scales_the_wearer` |
| `artifacts:charm_of_shrinking` — toggle key, toggle-based wear (1800 at 0.1/s), repair variant | not ported | no toggle input surface and no wear state (deviation 3); the 0.2.19 section records it |
| `artifacts:charm_of_sinking` — oxygen bonus +1.5 while worn | tested (0.2.20) | e2e "Charm of Sinking: oxygen bonus +1.5 while worn, nothing while carried" (GH run 50088614270): carried 0.0, worn 1.5, taken off 0.0; unit `charm_of_sinking_adds_oxygen_bonus` |
| `artifacts:charm_of_sinking` — sinking, underwater fall immunity, toggle key, wear (1800 at 0.1/s), repair variant | not carried | no toggle input surface and no wear state (deviation 3); the 0.2.20 section records it |
| `artifacts:night_vision_goggles` — night vision while worn | tested (0.2.21) | e2e "Night Vision Goggles: night vision while worn, nothing while carried" (GH run 50108822187): carried none, worn amplifier 0 (duration 218t), taken off none, with a vanilla-give read control; unit `night_vision_goggles_grant_night_vision` |
| `artifacts:night_vision_goggles` — toggle key, toggle-based wear (900 at 0.1/s), reduced-night-vision strength, repair variant | not carried | no toggle input surface and no wear state (deviation 3); the 0.2.21 section records it |
| `artifacts:scarf_of_invisibility` — invisibility while worn | tested (0.2.22) | e2e "Scarf of Invisibility: invisibility while worn, nothing while carried" (GH run 50167132167): carried none, worn amplifier 0 (duration 218t), taken off none, with a vanilla-give read control; unit `scarf_of_invisibility_grants_invisibility` |
| `artifacts:scarf_of_invisibility` — toggle key, toggle-based wear (1800 at 0.1/s), hide-when-invisible/hide-particles components, repair variant | not carried | no toggle input surface and no wear state (deviation 3); the 0.2.22 section records it |
| `artifacts:snorkel` — water breathing while worn and air replenishing | tested (0.2.23) | e2e "Snorkel" (GH run 50313440580): carried none, worn 618t, under water 612t (< 618, not refreshed), resurfaced 617t, taken off none, with a vanilla-give read control; unit `snorkel_grants_water_breathing_only_while_air_replenishes` |
| `artifacts:snorkel` — underwater wear (900 at 0.2/s while losing air), repair variant | not carried | no wear state (deviation 3); the 0.2.23 section records it |
| `artifacts:antidote_vessel` — caps effects in `#artifacts:antidote_vessel_cancellable` at 5 s while worn | tested (0.2.24) | e2e "Antidote Vessel" (GH run 50390596725): carried slowness 197t, worn capped to 97t, non-cancellable resistance 197t untouched, taken off 197t, with a vanilla-give read control; unit `antidote_vessel_caps_cancellable_effect_durations` |
| `artifacts:antidote_vessel` — wear (100), 2 s cooldown after a cure, piglin-loved, broken model | not carried | no wear state (deviation 3); the 0.2.24 section records it |
| `artifacts:obsidian_skull` — fire resistance (619t) after a hit in `#minecraft:is_fire` + the 60 s item hurt cooldown | tested (0.2.25) | e2e "Obsidian Skull" (GH run 50406720706): carried none, a non-fire hit none, worn amplifier 0 at 595t, the cooldown blocks the right-click equip and allows it after 1210t; unit `obsidian_skull_fire_resistance_matches_upstream` |
| `artifacts:obsidian_skull` - wear (60), 1 per fire hit, breaks at 60 | tested (0.2.51) | e2e "Obsidian Skull" (GH run 50937383422): carried skull 0/60 untouched, worn skull damage 1/60 after one fire hit, the activation at damage 59 leaves the off hand `{"item":null,"slot":504}`; unit `obsidian_skull_wear_matches_upstream` |
| `artifacts:obsidian_skull` - broken model variant | not carried | no wear-state model surface; the 0.2.25/0.2.51 sections record it |
| `artifacts:panic_necklace` — speed (179t) after any damage + the 2 s item hurt cooldown | tested (0.2.26) | e2e "Panic Necklace" (GH run 50419465558): carried none, worn amplifier 0 at 155t (179 at grant), the cooldown blocks the right-click equip and allows it after the wait, with a vanilla-give read control; unit `panic_necklace_speed_matches_upstream` |
| `artifacts:panic_necklace` - wear (500), 1 per hit, breaks at 500 | tested (0.2.52) | e2e "Panic Necklace" (GH run 50951122880): carried necklace 0/500 untouched, worn necklace damage 1/500 after one magic hit, the activation at damage 499 leaves the off hand `{"item":null,"slot":504}`; unit `panic_necklace_wear_matches_upstream` |
| `artifacts:panic_necklace` - broken model variant | not carried | no wear-state model surface; the 0.2.26/0.2.52 sections record it |
| `artifacts:vampiric_glove` - a landed melee hit absorbs health (ratio 0.2, chance, per-hit cap 6, clamped to the victim's health) | tested (0.2.27) | e2e "Vampiric Glove" (GH run 50437403805): carried no heal (10.0), worn capped 1.0 (10.0 -> 11.0), wounded 2 HP victim 0.4 (10.0 -> 10.4); unit `vampiric_glove_heals_the_ratio_of_damage_dealt_capped`/`vampiric_glove_rolls_against_the_chance` |
| `artifacts:vampiric_glove` - wear (120), 1 per absorption, breaks at 120 | tested (0.2.53) | e2e "Vampiric Glove" (GH run 51026303806): carried glove 0/120 untouched, worn glove damage 1/120 after one absorption and 2/120 after two, the absorption at damage 119 leaves the off hand `{"item":null,"slot":504}`; unit `vampiric_glove_wear_matches_upstream` |
| `artifacts:vampiric_glove` - broken model variant | not carried | no wear-state model surface; the 0.2.27/0.2.53 sections record it |
| `artifacts:flame_pendant` - ignites a non-fire-immune attacker and grants fire resistance (200t) after a hit, then the cooldown | tested (0.2.28) | e2e "Flame Pendant" (GH run 50467742914): carried none, fire-immune attacker none, worn amplifier 0 at 175t (200 at grant), attacker Fire 0 -> 173, the cooldown blocks the right-click equip and allows it after; unit `flame_pendant_fire_matches_upstream`/`flame_pendant_tooltip_matches_upstream_lang`/`flame_pendant_config_parses_and_clamps` |
| `artifacts:flame_pendant` - wear (120), 1 per activation, breaks at 120 | tested (0.2.50) | e2e "Flame Pendant" (GH run 50926558600): carried pendant 0/120 untouched, worn pendant damage 1/120 after one activation, the activation at damage 119 leaves the off hand `{"item":null,"slot":504}`; unit `flame_pendant_wear_matches_upstream` |
| `artifacts:flame_pendant` - broken model variant | not carried | no wear-state model surface; the 0.2.28/0.2.50 sections record it |
| `artifacts:pickaxe_heater` - an ore's raw-material drop is smelted while worn (the result's count times the drop's) | tested (0.2.29) | e2e "Pickaxe Heater" (GH run 50489767884): carried raw iron, worn iron ingot and no raw iron, taken off raw iron again; unit `pickaxe_heater_smelting_matches_upstream`/`pickaxe_heater_tooltip_matches_upstream_lang`/`pickaxe_heater_config_parses_and_round_trips` |
| `artifacts:pickaxe_heater` - wear (256), 1 per ore mined | tested (0.2.57, re-cut 0.2.58) | e2e "Pickaxe Heater: mining an ore wears the worn heater 1/256 and smelts its drop" (GH run 51621165147): carried heater 0/256 untouched, worn heater stone control 0/256, worn heater damage 1/256 after an iron ore (`durability_left 255`, slot 564) with `raw_iron 0, iron_ingot 1`, the ore at damage 255 leaves the off hand `{"item":null,"slot":564}`; unit `pickaxe_heater_wear_matches_upstream` |
| `artifacts:pickaxe_heater` - smelting experience, broken model variant | not carried | the `block_drops` host has no level random for the fractional experience and there is no wear-state model surface (deviation 3); the 0.2.29/0.2.57 sections record it |
| `artifacts:rooted_boots` - one food point (+ 1 saturation) per interval while worn on `#artifacts:rooted_boots_grass`, gated by on-ground and needs-food | tested (0.2.30) | e2e "Rooted Boots" (GH run 50538680586): carried 13 -> 13, worn +5 in 100 ticks (1 s config), full food stays 20, stone floor 14 -> 14; unit `rooted_boots_replenishes_hunger_matches_upstream` |
| `artifacts:rooted_boots` - wear (400, 1 per food point restored, breaks at 400) | tested (0.2.59) | e2e "Rooted Boots: each replenished food point wears the worn boots 1/400" (GH run 51669314001): carried boots 0/400 untouched, worn boots damage 1/400 (`durability_left 399`, slot 564) with food 7 -> 8, stone floor still 1/400, the replenish at 399 empties the off hand `{"item":null,"slot":564}` with food 2 -> 3; unit `rooted_boots_wear_matches_upstream` |
| `artifacts:superstitious_hat` - wear (300, 1 per kill, breaks at 300) | tested (0.2.60) | e2e "Superstitious Hat: each kill wears the worn hat 1/300" (GH run 51683505865): carried hat 0/300 untouched, worn hat damage 1/300 (`durability_left 299`, slot 564) after an unenchanted-sword cow kill, the kill at 299 empties the off hand `{"item":null,"slot":564}`; unit `superstitious_hat_wear_matches_upstream` |
| `artifacts:rooted_boots` - eat sound, post-eating plant growth, broken model variant | not carried | no audio readback and no wear-state model surface (deviation 3); the 0.2.30 section records it |
| `artifacts:chorus_totem` - a fatal hit is replaced (bypassing sources excepted): health 1 + `healthRestored`, all effects cleared, random teleport (32 diameter, up to 16 attempts), the totem consumed | tested (0.2.31) | e2e "Chorus Totem" (GH run 50551189166): carried killed, worn survived at 10.0 with effects cleared and the position changed, totem consumed; unit `chorus_totem_protects_a_fatal_hit` |
| `artifacts:chorus_totem` - the teleport sound and the directional particles, the totem-use statistic/advancement/vibration, the wearable renderer | not carried | no audio readback (0.2.10 precedent) and no particle readback; client renderer out of the slice's scope; the 0.2.31 section records it |
| `artifacts:thorn_pendant` - retaliation damage to an attackable attacker while worn (strike chance, min/max damage and cooldown are config keys) | tested (0.2.34) | e2e "Thorn Pendant" (GH run 50578828443): golem health 100 -> 96 exactly, unchanged while carried; unit `thorn_pendant_retaliation_matches_upstream` |
| `artifacts:thorn_pendant` - wear (150), 1 per retaliation, breaks at 150 | tested (0.2.49) | e2e "Thorn Pendant" (GH run 50850242485): carried pendant 0/150 untouched, worn pendant damage 1/150 after one retaliation, the retaliation at damage 149 leaves the off hand `{"item":null,"slot":504}`; unit `thorn_pendant_wear_matches_upstream` |
| `artifacts:thorn_pendant` - broken model variant | not carried | no wear-state model surface; the 0.2.34/0.2.49 sections record it |
| `artifacts:withered_bracelet` - a melee attack withers the target while worn (chance, duration, level and cooldown are config keys) | tested (0.2.35) | e2e "Withered Bracelet" (GH run 50586073065): carried no wither, worn `amplifier: 1b` at 172t (179 at the hit), vanilla control readable; unit `withered_bracelet_withers_attacked_entities` |
| `artifacts:withered_bracelet` - wear (450), 1 per wither application, breaks at 450 | tested (0.2.55) | e2e "Withered Bracelet" (GH run 51410254297): carried bracelet 0/450 untouched, worn bracelet damage 1/450 after the wither application, the application at damage 449 leaves the off hand `{"item":null,"slot":564}`; unit `withered_bracelet_wear_matches_upstream` |
| `artifacts:withered_bracelet` - broken model variant | not carried | no wear-state model surface; the 0.2.35/0.2.55 sections record it |
| `artifacts:lucky_scarf` - extra fortune levels on the level a block's loot table reads | tested (0.2.36) | e2e "Lucky Scarf" (GH run 50591847237): held fortune-2 pickaxe, 12 gravel-table rolls carried -> flint 4/gravel 8, worn -> flint 12/gravel 0 (gravel's `table_bonus` at 2+1 levels is chance 1.0); unit `lucky_scarf_raises_the_fortune_level_of_mined_blocks` |
| `artifacts:lucky_scarf` - wear (256), 1 per ore mined | tested (0.2.56) | e2e "Lucky Scarf: mining an ore wears the worn scarf": carried scarf 0/256 untouched, worn scarf damage 1/256 after a coal ore (`durability_left 255`, slot 564), stone control 0/256, the ore at damage 255 leaves the off hand `{"item":null,"slot":564}`; unit `lucky_scarf_wear_matches_upstream`; GH run 51448406848 |
| `artifacts:lucky_scarf` - broken model variant | not carried | no wear-state model surface; the 0.2.36/0.2.56 sections record it |
| `artifacts:warp_drive` - a thrown pearl is kept, pays `min(20, hungerCost)` hunger, starts the drive's cooldown | tested (0.2.38) | e2e "Warp Drive" (GH run 50618612036): the carried pearl was consumed and hurt; the worn pearl was kept, hunger 5 -> 3, and the equip was refused during the cooldown and allowed after; unit `warp_drive_rules_match_upstream` |
| `artifacts:warp_drive` - the pearl's teleport damage is cancelled | tested (0.2.38) | e2e "Warp Drive: the pearl's own damage type is cancelled": `/damage @s 5 minecraft:ender_pearl` carried 20 -> 15, worn 20 -> 20 |
| `artifacts:warp_drive` - wear (128), 1 per kept pearl, breaks at 128 | tested (0.2.47) | e2e "Warp Drive: the ender pearl is kept and deals no damage while worn" (GH run 50800377306): carried drive 0/128 untouched, worn drive damage 1/128 after one kept pearl, the throw at damage 127 leaves the off hand `{"item":null,"slot":504}`; unit `warp_drive_wear_matches_upstream` |
| `artifacts:warp_drive` - broken model variant, eat sound | not carried | no wear-state model surface and no audio readback (deviation 3) |
| `artifacts:umbrella` - a worn umbrella blocks a hit in full, except `#minecraft:bypasses_shield` | tested (0.2.39) | e2e "Umbrella" (GH run 50629857420): stick 20 -> 15, carried umbrella 20 -> 15, worn 20; unit `umbrella_rules_match_upstream` |
| `artifacts:umbrella` - glider half: fall distance reset while held upright, falling, without slow falling, not in water unless sinking | tested (0.2.40) | e2e "Umbrella: a held umbrella glides" (GH run 50638666663): no umbrella hurt, carried-while-a-stick-is-held hurt, held umbrella no hurt, stick control hurt; unit `umbrella_glide_matches_upstream` |
| `artifacts:umbrella` - main-hand weapon half: attack damage +1 (stone tier), attack speed (1/0.75)-4 | tested (0.2.41) | e2e "Umbrella: the main-hand weapon half" (GH run 50646825663): stick 1.0/4.0, held 2.0/1.3333; unit `umbrella_weapon_modifiers_match_upstream` |
| `artifacts:umbrella` - spear `attack_range` (3.5, 5.5 creative, margin 0.25) and `damage_type` spear | tested (0.2.42) | e2e "Umbrella: the spear components" (GH run 50665830122): the component queries passed, the cow 3.4 blocks away was hit by the umbrella (10.0 -> 8.0) and not by the stick (10.0), the spear-typed hit knocked nothing (motion 0.0) while the stick knocked (0.4); unit `umbrella_spear_components_match_upstream` |
| `artifacts:umbrella` - spear attack animation (STAB, 15t), piercing weapon | blocked | animation `blocked(no attack_animation component read)`; piercing `blocked(no piercing_weapon component read)`; the 0.2.42 section records the exact greps |
| `artifacts:umbrella` - main-hand wear: durability 672 (`minecraft:max_damage`) + `minecraft:weapon` `item_damage_per_attack` 1, worn by the engine 1 per landed attack and broken at 672 | tested (0.2.43) | e2e "Umbrella wear" (GH run to be recorded): stick control 0, three held hits damage 3/672, hit at 671 leaves the main hand empty; unit `umbrella_wear_matches_upstream` |
| `artifacts:umbrella` - swinging-hand guard, rain block, flying kick, broken models | not carried / blocked | swing hand `blocked(no swing-state read)`; rain `blocked(no isInRain hook)`; kick `blocked(no player-move hook)`; broken model variants not carried (no wear state for the model, though the durability itself now is); the 0.2.39/0.2.40 sections record them |
| the other ~23 artifacts, the Mimic, config UI | not ported | notes deviation 7; A7, A8, A10 |
| custom artifact/Curios equipment slots | blocked(no custom slot registry) | A1; the off hand is the one worn slot |

## Verification

### 0.2.1 — slice 3, the off hand is the worn slot (2026-11-20, pin `0b14f8a`, mixins `e59da90`)

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

The rule is in `src/runtime.rs`: `WORN_SLOT` (40, the `Inventory` off-hand number that
`player_inventory_slots` uses), `is_worn_slot` and `worn_from_slots`; the loadout type is `Loadout` and has no
from-any-stack constructor any more. The glue's `worn()` keeps only the off-hand row, so a
carried artifact is invisible to the attribute table and to the pendant's decision. The equip
path itself is unchanged.

| Check | Command | Result |
|---|---|---|
| Unit tests, RED | `cargo test --offline` on the new API before the implementation | `cargo_exit 101`, 19 `E0425` (`cannot find function worn_from_slots`, `cannot find value WORN_SLOT`) — `slice3-test-red.log` |
| Unit tests, GREEN | `cargo test --offline` | **24 passed**, 0 failed — `sdk-test.log` |
| Lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** — `slice3-clippy.log` |
| Formatting | `cargo fmt --check` | clean, exit 0 — `slice3-fmt.log` |
| Package | `rm -f Cargo.lock; cargo horizon-mod build` (twice) | exit 0; **23,830 B**, sha256 `0a4cf99d…4914`; the two builds `cmp`-identical — `slice3-build1.log`, `slice3-build2.log` |
| Registry check | `cargo horizon-mod check artifacts.hmod` | `artifacts 0.2.1 (native-mod, format native-1/0b14f8a…/e59da90…, for 26.3)`, **exit 0** — `slice3-check.log` |
| Fits the pinned build | `cargo horizon-mod fits artifacts.hmod --build 0b14f8a` | `0b14f8a  made for`, exit 0 — `slice3-fits.log` |
| Deliverable in the port | `sha256sum artifacts.hmod; stat -c%s` | `0a4cf99daddec0bf3e645360887074de87b0d75b048b414f148049e626e94914`, 23,830 B, 22 entries, no `Cargo.lock` |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | `1/1 package(s) verified` |
| Skills line | `python3 ports/tools/check-skills.py --notes ports/artifacts` | `Skills line present` |

**In game — the differential (`e2e-launcher-0.2.1.log`, `launcher-game.sh run artifacts`).** The same
Feral Claws in the main inventory changes nothing; the same claws right-clicked into the off hand
give +30 %:

```
== Feral Claws: carried is not worn, the off hand is ==
minecraft:attack_speed = 4.0 (merely carried: no bonus)
carried: attack_speed 4.0 (the inventory is not a worn slot)
worn: offhand artifacts:feral_claws (slot 504)
minecraft:attack_speed = 5.2 (worn: the same claws give +30%)
minecraft:attack_speed = 5.2 (a carried duplicate adds nothing)
minecraft:attack_speed = 4.0 (claws taken off)
...
PASS: the three ids are giveable and an unknown id is refused, a carried Feral Claws gives nothing
while the same claws worn in the off hand (slot 504) give attack speed 5.2 once, hoppers give safe
fall 13 and jump 0.588, the pendant cancels a lightning hit but not a fall hit, and the hoppers make
a 10-block fall safe
EXIT:0
```

**The same scenario against the 0.2.0 package fails** (`e2e-newscript-vs-0.2.0.log`) — the assertion
the old package cannot satisfy:

```
== Feral Claws: carried is not worn, the off hand is ==
FAIL: merely carried: no bonus: expected minecraft:attack_speed = 4.0, got 5.2
EXIT:1
```

**The other legs.** `MODE=control` (all three disabled) → `CONTROL PASS` + `EXIT:0`
(`e2e-control.log`); `GAME=$CONTROL_GAME`, the same Nightly without the package →
`FAIL: the content mod did not provide artifacts:bunny_hoppers` + `EXIT:1`
(`e2e-control-nopackage.log`); `SELFTEST=1` → `FAIL: selftest: the claws' bonus is asserted absent
(must FAIL): expected 4.0, got 5.2` + `EXIT:1` (`e2e-selftest.log`).
`python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` → `logs=6 ok=6 missing-exit=0
bad-exit=0`.

**Config path fixed while proving the control leg.** The 0.2.0 e2e wrote the control config to
`$HORIZON_HOME/config/`; the SDK's `config_files()` service keeps a mod's files in the game's
`config/` folder, which under this scratch home is `$XDG_CONFIG_HOME` — probed by letting the package
write its defaults and finding `$SCRATCH/config/artifacts.conf`. The control leg now proves the config
is read; 0.2.0 never ran it.

**Two things recorded rather than worked around.** `cargo horizon-mod fits artifacts.hmod --build
nightly` reports `does not fit: 1 item changed` (`the type Config can no longer be built with a
literal`), because `nightly` resolves to the *newest* nightly whose SDK changed `Config`; the package
targets `0b14f8a`, and `--build 0b14f8a` is the gate (`slice3-fits-nightly-latest.log` kept as the
observation). And `/give` of an unknown id answers `ok:true` with `Unknown item '…'` in `chat`, so the
e2e reads the refusal from the reply text.

### 0.2.0 — the SDK package (2026-11-18, pin `0b14f8a`, mixins `e59da90`)

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Everything below was run **directly in `ports/artifacts`** (`CARGO_INCREMENTAL=0`, no
`--target-dir`, no staged tree — `build-slot.sh` speaks the retired tool). Evidence in
`ports/_shared/evidence/artifacts/`.

| Check | Command | Result |
|---|---|---|
| Runtime unit tests | `cargo test` | **21 passed**, 0 failed, exit 0 (`sdk-test.log`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** (`sdk-clippy.log`) |
| Formatting | `cargo fmt --check` (not `--all`) | clean, exit 0 (`sdk-fmt.log`) |
| Package | `rm -f Cargo.lock; cargo horizon-mod build` | `Built ./target/horizon-mod/artifacts.hmod`, exit 0, SDK reported as `0b14f8a … in ./.horizon/sdk` (`sdk-build.log`) |
| Registry check | `cargo horizon-mod check artifacts.hmod` | `artifacts 0.2.0 (native-mod, format native-1/0b14f8ac…/e59da909…, for 26.3)`, **23,267 B**, sha256 `72ebd4a2…cae3`, **exit 0** (`sdk-check.log`, `sdk-check-json.log`: `"ok":true`) |
| Fits the pinned build | `cargo horizon-mod fits artifacts.hmod --build nightly` | `0b14f8a  made for`, exit 0 (`sdk-fits.log`) |
| `runtime.rs` untouched | `unzip -p artifacts.hmod src/runtime.rs \| sha256sum` vs the retired file | `7f23ded0…2207` both, byte for byte (`sdk-runtime-cmp.txt`) |
| Deliverable in the port, not `target/` | `sha256sum artifacts.hmod; stat -c%s` | `72ebd4a225639317da2e7defd95ec3018c8b207e961a2b1ba057f7ddf8ddcae3`, 23,267 B (`sdk-sha256.txt`) |
| Reproducible | two consecutive `cargo horizon-mod build` runs | same 23,267 B, same sha256 |
| Content unchanged | each packaged `assets/`+`data/` file vs the 0.1.0 content `.hmod` | 14/14 identical; the two licence texts identical and now at the package root |
| Surface | `uses.json` inside the package | 151 entries (`sdk-uses.json`), the hook list in the migration section above |
| Skills line | `python3 ports/tools/check-skills.py --notes ports/artifacts` | `Skills line present` |

### Not re-run in this migration

- **The in-game e2e** — needs a launcher-built game carrying the package, which this
  environment cannot produce (no `horizon-launcher`); migration trap 15 in
  `ports/imfast/notes.md`. The 0.1.0 logs stand as the behaviour's evidence. **Run in
  0.2.1** — see §Verification, 0.2.1: `launcher-game.sh run artifacts` → `PASS` + `EXIT:0`,
  with three `EXIT:1` legs.
- **The staged ladder** (`tools/horizon.py stage/check/test/build`) — deleted with the
  retired format.

### 0.1.0 — the retired `.hnmod` bundle


Commands run in `ports/artifacts` on 2026-11-05 (pin `c9d474dd…`, mixins
`d9c83d7`). `HORIZON_MIXINS=<campaign>/horizon-mixins` and
`--horizon <campaign>/horizon` are passed because the template defaults point
inside `ports/`, where the checkouts are not.

| Command | Evidence |
|---|---|
| RED: `rustc --edition 2024 --test` on the test module without the implementation | compile errors: `cannot find type Config`, `AttributeEffect`, … (`/tmp/opencode/artifacts-red-runtime.rs`) |
| `cargo fmt --all --check` | exit 0 |
| `cargo test --workspace --locked --offline` | exit 0; `test result: ok. 20 passed; 0 failed; 0 ignored` (plus the 0-test audit crate) |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0, **0 warnings** |
| `horizon-mixins plan` on the pin export | exit 0; `status: ok`, **2 modules**, **3 injections** (`server_about_to_start`, `player_tick`, `living_incoming_damage`) |
| `horizon-mod build` (content) | exit 0; `Built ./target/horizon-mod/artifacts.hmod` |
| `horizon-mod check artifacts.hmod` | exit 0; 4,492 bytes; SHA-256 `d2136172…`; `no code: content only` |
| `python3 tools/horizon.py stage --horizon …` | exit 0, `stage_changed: true`, revision `c9d474dd…` (2 modules, **3 injections**) |
| `python3 tools/horizon.py check --horizon …` | `cargo_exit: 0`; `grep -c warning:` → **0** |
| `python3 tools/horizon.py test --horizon …` | `cargo_exit: 0`; `test result: ok. 20 passed; 0 failed; 0 ignored; 531 filtered out`; **0 warnings** |
| `python3 tools/horizon.py build --horizon …` | `cargo_exit: 0`; **0 warnings**; `target/horizon-cargo/fast/horizon-client` (81,620,456 B); the direct fast build took 50 m 29 s under load ~40–55, then the cached `horizon.py build` took 2.0 s |
| `tools/e2e.sh` (default, fast build) | exit 0, `PASS` (below) |
| `MODE=control tools/e2e.sh` (fast build) | exit 0, `CONTROL PASS` (below) |
| debug-build e2e runs | also `PASS` / `CONTROL PASS` (`target/e2e-default.log`, `target/e2e-control.log`) |
| port-local target cleanup | removed `target/mixins` (174 M), `target/horizon-cargo` (4.1 G) and `target/debug` (104 M); kept sources, `notes.md`, `content/`, the `.hmod` and the logs |

The fast build was attempted several times while the campaign queue was at
load ~40–55; one attempt was SIGTERMed (exit 143) after ~1 h. The successful
direct `cargo build --profile fast` took 50 m 29 s, and the cached
`horizon.py build` then reported `cargo_exit: 0` in 2.0 s. The debug client
built from the same staged source was used for the first two e2e runs and
also passed; the canonical runs below are the fast-build ones.

The campaign-wide `ports/tools/clean-targets.sh` was **not** run: the
updated AGENTS.md forbids it while other ports' jobs are active (it deletes
every port's staged tree and has SIGTERMed a live build). The port-local
equivalent above was used instead.

The default in-game run (`target/e2e-default-fast.log`, mode `default`, fast
client, spawn at an Overworld sky platform at y=201) printed:

```
default: upstream defaults, all three enabled
minecraft:attack_speed = 4.0 (baseline)
minecraft:safe_fall_distance = 3.0 (baseline)
minecraft:jump_strength = 0.41999998688697815 (baseline)
minecraft:fall_damage_multiplier = 1.0 (baseline)
giveable: artifacts:bunny_hoppers
giveable: artifacts:feral_claws
giveable: artifacts:shock_pendant
minecraft:attack_speed = 4.0 (64 sticks change nothing)
minecraft:safe_fall_distance = 3.0 (64 sticks change nothing)
minecraft:attack_speed = 5.2 (one feral claws (+30%))
minecraft:attack_speed = 5.2 (a duplicate adds nothing)
minecraft:attack_speed = 4.0 (claws removed)
minecraft:safe_fall_distance = 13.0 (safe fall +10)
minecraft:jump_strength = 0.5879999816417694 (jump strength +40%)
minecraft:fall_damage_multiplier = 1.0 (fall multiplier unchanged)
minecraft:safe_fall_distance = 3.0 (hoppers removed)
health 20 (survival baseline)
health 15 (no pendant: lightning hurts)
health 20 (full health with the pendant)
health 20 (the pendant cancels lightning)
health 15 (the pendant does not cancel a fall hit)
health 15 (lightning hurts after the pendant is removed)
health 13 (no hoppers: the 10-block fall hurts: hurt)
health 20 (the hoppers make a 10-block fall safe)
health 13 (the fall hurts after the hoppers are removed: hurt)
PASS: the three ids are giveable, claws give attack speed 5.2 once, hoppers give safe fall 13 and jump 0.588, the pendant cancels a lightning hit but not a fall hit, and the hoppers make a 10-block fall safe
```

The control run (`target/e2e-control-fast.log`, mode `control`, all three
`enabled = false`) printed:

```
control: all three artifacts disabled
minecraft:attack_speed = 4.0 (baseline)
minecraft:safe_fall_distance = 3.0 (baseline)
minecraft:jump_strength = 0.41999998688697815 (baseline)
minecraft:fall_damage_multiplier = 1.0 (baseline)
giveable: artifacts:bunny_hoppers
giveable: artifacts:feral_claws
giveable: artifacts:shock_pendant
minecraft:attack_speed = 4.0 (64 sticks change nothing)
minecraft:safe_fall_distance = 3.0 (64 sticks change nothing)
minecraft:attack_speed = 4.0 (control: claws are off)
minecraft:attack_speed = 4.0 (control: two claws are off)
minecraft:attack_speed = 4.0 (claws removed)
minecraft:safe_fall_distance = 3.0 (control: hoppers are off)
minecraft:jump_strength = 0.41999998688697815 (control: hoppers are off)
minecraft:fall_damage_multiplier = 1.0 (control: hoppers are off)
minecraft:safe_fall_distance = 3.0 (hoppers removed)
health 20 (survival baseline)
health 15 (control: lightning hurts (pendant off))
health 20 (full health with the pendant)
health 15 (control: lightning still hurts with the pendant off)
health 15 (control: a fall hit hurts)
health 15 (lightning hurts after the pendant is removed)
health 13 (control: the 10-block fall hurts: hurt)
health 13 (control: the hoppers are off and the fall hurts: hurt)
health 13 (the fall hurts after the hoppers are removed: hurt)
CONTROL PASS: all three artifacts disabled left attack speed 4.0, safe fall 3.0, jump 0.42; the same lightning hit and the same 10-block fall hurt
```

That is the differential: the identical sequence with the default config
reaches 5.2 attack speed, 13 safe fall and 0.588 jump strength, cancels the
lightning hit and makes the 10-block fall safe; with the artifacts disabled
every attribute stays at its baseline, the same lightning hit takes 5 health
and the same fall takes 7. A port that ignored the config or the inventory
fails one of the two runs. The fall scenes use an Overworld platform at
y=200/201 with the fall from y=211: the first attempt used `execute in
minecraft:the_end run tp`, but at this pin the local player stayed in the
Overworld (the state dump showed `dimension: minecraft:overworld`), so the
fall hit the Overworld floor 43 blocks below and killed the player; the
platform-at-y=200 version is the reliable scene.

## Skills used

- superpowers `test-driven-development` (the runtime tests were written first
  and the RED run failed on the missing types), `verification-before-completion`
  (every claim above is from recorded command output), `systematic-debugging`
  for any e2e failure.
- Beautiful Rust `rust-best-practices` (read from
  `ports/_shared/skills/BeautifulRust/skills/rust-best-practices/SKILL.md`):
  fmt/clippy `-D warnings`/tests clean, typed `Artifact`/`Carried`/`Config`,
  `Option` for id lookup, no bool parameters, `#[must_use]` on pure functions.

## Re-pin to Horizon `1d63e0a` and artifact rebuild (2026-11-09)

Mode A migration of a port that pinned `83ad384f`, plus the `.hnmod` half it
never had. The stamped hook catalog is byte-identical between the two pins, so
this bundle's four injections, two modules and every binding are unchanged; only
the pin identity moved.

| | Before | After |
|---|---|---|
| Horizon | `83ad384f48d0742746d518737511882680aab5b7` | **`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9`** |
| horizon-mixins | `e8cd0aa38cffef49cb2e088ef716baa107148c02` | **`5a64af938ec86b00d53d16a408aabc0038fb3e57`** |
| `game.rs` SHA-256 | `996432b9f7f9461fa69c90ff798daf6b89fe3795f379d7c6f401916633296463` | `64813cf4db0b9c3983d42908609bb633b9fbbc705f0c890396f940a6c7cef80f` |
| `.hnmod` delivered | none (only the `.hmod`) | `artifacts.hnmod` in the port root |

Migration edits: `compatibility.json` (`horizon_revision`, `source_sha256`,
`horizon_mixins_revision`) and `mixins/artifacts/horizon-mixin.toml`
(`[compatibility] horizon_revision`). No Rust, content, injection or helper
changed.

### Ladder (all through `ports/tools/build-slot.sh`, `CARGO_INCREMENTAL=0`)

| Step | Result | Evidence |
|---|---|---|
| `cargo fmt` + `--check` | exit 0 | `ports/_shared/evidence/artifacts/fmt.log` |
| `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** | `clippy.log` |
| `cargo test --locked --offline` | **21 passed**, 0 failed | `test.log` |
| `horizon.py stage` | exit 0, pin `1d63e0a`, 89 s | `stage.log` |
| `horizon.py check` | `cargo_exit: 0`, **0 warnings**, 53 s | `horizon-check.log`, `.cargo.log` |
| `horizon.py test` | **21 passed**, 0 failed, 1240 filtered, 126 s | `horizon-test.log`, `.cargo.log` |
| `horizon.py build` (fast) | `cargo_exit: 0`, 479 s | `horizon-build.log`, `.cargo.log` |

### Delivered artifacts (reproducible)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `content/artifacts.hmod` | 4,492 B | `d213617282819a61712977c0212307e0e207e97a66596620196995a735b7321d` | 15 |
| `artifacts.hnmod` (content embedded) | 14,874 B | `ca84a1cb948ef746b5d6ec866380a7e7273e69fb2aac89f36d29b5c0181bb8e9` | 10 |

`cargo-horizon-mod build`/`check` (the registry's own code, from the pin's
prebuilt tool) print `no code: content only` for the `.hmod`; a second
`tools/package.py` run reproduced the `.hnmod` hash byte-for-byte. The `.hnmod`
entry list now includes `mixins/artifacts/data/artifacts-content.hmod`, and
`cargo horizon-mod check artifacts.hnmod --kind native-mod` exits 0
(`check-native.log`).

### In-game e2e (fast build, shared `horizon-ctl`, The End / Overworld platform)

| Leg | Command | Verdict |
|---|---|---|
| default | `tools/e2e.sh` | `PASS` + `EXIT:0` (`e2e.log`) |
| negative | `SELFTEST=1 tools/e2e.sh` | `FAIL: selftest: the claws' bonus is asserted absent (must FAIL): expected 4.0, got 5.2` + `EXIT:1` (`e2e-negative.log`) |
| one file only (embedded slice) | `EMBEDDED=1 tools/e2e.sh` (no `--dev-mod`) | `PASS` + `EXIT:0` (`e2e-embedded.log`); the control leg shows the three ids unknown without the embedded file |
| embed fail-capability | `EMBEDDED=1 SELFTEST=1 tools/e2e.sh` | `FAIL: selftest: the claws' bonus is asserted absent (must FAIL): expected 4.0, got 5.2` + `EXIT:1` (`e2e-embedded-selftest.log`) |

`python3 ports/tools/check-e2e-logs.py artifacts --strict` → `4/4 ok`
(`e2e.log`, `e2e-negative.log`, `e2e-embedded.log`, `e2e-embedded-selftest.log`).

The embedded slice's ladder (`ports/_shared/evidence/artifacts/ladder-embed.log`,
run through `ports/tools/remote-slot.sh` on the second machine): `cargo fmt
--all -- --check` and `rustfmt --check mixins/artifacts/embedded_content.rs`
exit 0; `cargo clippy --all-targets --locked --offline -- -D warnings` exit 0;
`cargo test` **21 passed**; `horizon.py stage/check/test/build` all
`cargo_exit: 0`, the in-game module tests `21 passed; 1240 filtered out`, and
**0 `warning:`** lines in `horizon-check.log`/`horizon-test.log`/`horizon-build.log`.

### Submission gate

`python3 ports/tools/upstream_ready.py artifacts` exits **0**
(`READY    artifacts    MIT`). The split content+code blocker is cleared: the
`.hmod` now travels **inside** the `.hnmod` (`mixins/artifacts/data/artifacts-content.hmod`,
the AE2 pattern, proved in game from the one file), so the registry's one-file
rule is satisfied. Pin, licence, artifact in the port (not `target/`),
`Skills:` line and the `PASS` + `EXIT:0` e2e are green.

Skills: superpowers/using-superpowers,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

> **2026-11-10 — embedded slice.** The split port above became one file: the
> content was embedded in the `.hnmod` (`mixins/artifacts/embedded_content.rs` +
> `data/artifacts-content.hmod`), the ladder was re-run on pin `1d63e0a` and the
> port was proved in game with no `--dev-mod`, with a control that shows the ids
> unknown without the embedded file. The `.hnmod` size/SHA-256 in the table above
> is that rebuilt bundle; the earlier split `.hnmod` (11,202 B) is superseded.

## Reviewer repairs (2026-11-11) — PR review items and what changed


Each item below is quoted from `ports/_shared/horizon-mods/reviews/pr-*-artifacts.md` (the review is the specification), with what this repair did about it.

- **Reviewer:** description: empty effect table, bulleted continuations, truncated 'Not yet ported'
  **Repair:** Rewritten: the three artifacts and their effects are a real table, and the worn-slot and off-hand limitations are complete sentences.
- **Reviewer:** [P1] MIT notices not in the bundle
  **Repair:** Both archives carry the notice, the LICENSE holds `Copyright (c) Wouter Pauwels`, and the entry links the absolute upstream URL.
- **Reviewer:** stale audit fixtures (one injection/one module; cancellable injections rejected)
  **Repair:** Fixed exactly as for bhc: the stage test takes its counts from the manifest, the template test checks the real pinned plan against the manifest, and the audit reconstructs the cancellable HEAD guard.
- **Reviewer:** registry artifact delivery
  **Repair:** **Staging (orchestrator, not ours)**: the artifact is not in registry release/staging as `<sha256>.<ext>`; the orchestrator answers it with `horizon-mods#686` (no write access to the registry's releases). Every repackaged artifact below has a fresh sha256 for that re-push, and the author release must be re-uploaded from the port repository.

Skills: superpowers/using-superpowers,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Files (0.2.1)

- `horizon-mod.toml` — the only manifest: `id = "artifacts"`, `version = "0.2.1"`,
  `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]`, `[native]` pinned to
  `0b14f8a` / `e59da90`.
- `Cargo.toml` — one crate; the only dependency is `horizon-mod-api` from `.horizon/sdk/`
  (no registry dependency, no packed `Cargo.lock`).
- `src/lib.rs` — the one `#[mod_api::horizon_mod] impl Hooks`, the artifact `ItemPart`, and
  `worn()`, which keeps only the off-hand row of `inventory_slots`.
- `src/runtime.rs` — the pure rules: the ids, the worn-slot rule (`WORN_SLOT`,
  `is_worn_slot`, `worn_from_slots`), the config, the attribute table and the lightning
  decision, with its 24 tests (sha256 `a97f3820…`).
- `assets/artifacts/`, `data/artifacts/` — the carried content (unchanged bytes).
- `LICENSE`, `LICENSE-NOTICE.md` — inside the package, byte-identical to the two files the
  0.1.0 content package carried under `data/artifacts/license/`.
- `README.md` — rewritten for this layout and packed; `AGENTS.md` is the port's own guide
  and is not packed (the 0.2.0 note said both were; the entry list shows only `README.md`).
- `tools/e2e.sh` — the in-game scenario and assertions, rewritten for slice 3 (the
  carried/worn pair, the unknown-id refusal, the occupied-off-hand refusal).
- `artifacts.hmod` — the delivered package, **23,673 B**, sha256
  `9382fa0cc62bddf15cf410c5811063a1e14c27489a7f355815b00ab5c5726442` (22 entries).
- Evidence: `../_shared/evidence/artifacts/` (`sdk-*.log`, `slice3-*`, `sdk-uses.json`,
  `sdk-sha256.txt`, `sdk-entries.txt`, `sdk-runtime-cmp.txt`, the 0.1.0 runs, and the
  retired tree under `retired-hnmod-0.1.0/`); the in-game legs are in
  `../_shared/evidence/artifacts-e2e/` (`e2e-launcher-0.2.0.log`, `e2e-launcher-0.2.1.log`,
  `e2e-newscript-vs-0.2.0.log`, `e2e-control.log`, `e2e-control-nopackage.log`,
  `e2e-selftest.log`, `build-0.2.*.log`).
- The ATM10 jar is not kept for this port: the content comes from the MIT upstream
  repository, and the retired `.hmod`/`.hnmod` are the packaging evidence.

### Registry fit-gate repair (2026-11-20) — `uses.json` named a local type as an SDK type

The reviewer's finding (`levzzz5154`): the generated `uses.json` mapped the port's **local**
`Config` (`src/runtime.rs:250`) to the SDK's `type:Config`, so `fits` refused the package against
any build other than the one it was made for:

```
f00125f  does not fit: 1 item changed
    the type `Config` can no longer be built with a literal, and `src/runtime.rs:263` builds it
```

Root cause: `uses.json` is a **source-text scan** (`cargo horizon-mod check --uses`). It resolves
a name against the SDK surface by name, so `Self { … }` inside `impl Default for Config` was
recorded as the SDK type with `"built": "full"`, the SDK type's field list and `built_at:
src/runtime.rs:263`. `fits` refuses a `built: full` entry when the target type is not
constructible (`constructible: false`; the SDK type is `#[non_exhaustive]`). The scan is
regenerated by every build, so rebuilding at the same pin produces the same false entry; the
honest fix is to rename the local type so the table is true. `uses.json` was not hand-edited.

Fix: `Config` → `ServerConfig` in `src/runtime.rs` and `runtime::Config` → `runtime::ServerConfig`
in `src/lib.rs`. This port never used the SDK `Config` (its glue uses `ConfigFiles`,
`ConfigPath` and `ConfigFileError`), so `type:Config` is now absent from the table entirely — the
false claim and the true non-use both disappeared.

| step | command | evidence | result |
|---|---|---|---|
| tests | `cargo test --offline` | `sdk-test.log` | **24 passed**, 0 failed, exit 0 |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `sdk-clippy.log` | exit 0, 0 warnings |
| format | `cargo fmt --check` | `sdk-fmt.log` | exit 0 |
| build 1 + 2 | `cargo horizon-mod build` twice, `cmp` | — | **byte-identical** |
| package | `sha256sum; stat -c%s` | — | **23,673 B**, SHA-256 `9382fa0cc62bddf15cf410c5811063a1e14c27489a7f355815b00ab5c5726442`, 22 entries, no packed `Cargo.lock` |
| package check | `cargo horizon-mod check artifacts.hmod` | `sdk-check.log` | exit 0 |
| fits (pin) | `cargo horizon-mod fits artifacts.hmod --build 0b14f8a` | `sdk-fits.log` | `0b14f8a  made for`, exit 0 |
| fits (the refusal build) | `cargo horizon-mod fits artifacts.hmod --build f00125f` | `sdk-fits-next.log` | **`f00125f  fits`, exit 0** |
| gate | `python3 ports/tools/verify-sdk-package.py artifacts` | — | **1/1** |
| in game (modded) | `launcher-game.sh run artifacts` | `e2e-default.log` | **PASS** + `EXIT:0` |
| in game (no package) | `GAME=$CONTROL_GAME` | `e2e-control-nopackage.log` | **FAIL** + `EXIT:1` |
| fail-capability | `SELFTEST=1` | `e2e-selftest-0.2.1.log` | **FAIL** + `EXIT:1` |
| log gate | `python3 ports/tools/check-e2e-logs.py artifacts --strict` | — | 7 ok, 0 missing-exit, 0 bad-exit |

`src/runtime.rs` SHA-256 is now `d8ad3437…fd6e`; only the type's name changed, not its fields,
defaults, values or tests. The earlier `fits --build nightly` note above is superseded: the
refusal was this false entry, not a change to the SDK's `Config`.

Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## 0.2.2 — re-cut at pin `7ec3f5b` + `player_inventory_changed` refresh (2026-12-15)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Gate.** The notes tail carried no `## Next slice` heading (grep: 0 matches), so the scoped
goal came from the next workable Gaps row quoted in
`ports/_shared/evidence/artifacts-repop-gate/gate.log`: migration gap 2 —
"`player_inventory_changed` is the cheaper hook, not adopted … it is the obvious next slice
and needs an in-game differential." Licence/dispatch gates exit 0 (MIT rank 0; ours-on-main →
publish an **Update**, never an Add). The manifest named the retired pin `0b14f8a`, so this
slice recut **0.2.1 → 0.2.2** (`repin-port.sh artifacts --bump patch --apply`; 0.2.2 verified
unused — registry `main` head is 0.2.1, sha256 `9382fa0c…` = the delivered 0.2.1 bytes).

**Per-part verdicts at pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`.**
`player_inventory_changed` is present (`horizon-mod-vocab/src/hooks/player_inventory_changed.rs`:
41 slots, off hand 40, fires at the first check after joining) and is carried as an
**additional** refresh: the glue rebuilds the worn loadout from the event stacks, re-applies
the attribute modifiers and updates the damage hook's cache at inventory-change time.
`player_tick_post` is retained on purpose — per-tick re-application is what repairs a
modifier lost to a respawn (the reason gap 2 recorded for not adopting it as a replacement).
Honest limit: via `horizon-ctl` the event path cannot be told apart from the tick path in
the same run, so the in-game claim is the headline worn/carried differential staying green
with the hook present in `uses.json`, not a separate event-only proof.
`tooltip` (A11) is `blocked(no ctl tooltip readback)` in the headless harness;
cooldowns (A4) are `blocked(no upstream cooldown spec / no tick source in the damage event)`
— not invented from the notes' "2 s" alone. Custom slots stay
`blocked(no custom slot registry)`; durability/retaliation/other artifacts/Mimic unchanged.

**TDD.** RED hosted first: new runtime test `inventory_changed_stacks_use_the_same_worn_slot`
against run **49598281494** (CircleCI ladder route HTTP 403 both attempts → GitHub push run
fallback, recorded) — `unit.log EXIT:101`, `error[E0425]: cannot find function
worn_from_inventory_changed`. GREEN: `runtime::worn_from_inventory_changed` delegating to
`worn_from_slots`, plus the `Hooks::player_inventory_changed` glue in `src/lib.rs`.
Baseline intact: 24 tests before, **25 passed** after.

**Hosted proof (exact code/content/tools bytes).** Run **49608745176** on
`test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full`
(`full: GH primary (GH core 96%, Circle remaining 29631/30000)`; ladder kind routed Circle
and 403'd above). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-49608745176/`:
`unit.log` 25 passed `EXIT:0`; `clippy.log` `EXIT:0`; `fmt.log` `EXIT:0`;
`native-build.log` `EXIT:0` (`native-7ec3f5b-eb061d61fedd built`); e2e default
`PASS … a carried Feral Claws gives nothing while the same claws worn in the off hand
(slot 504) give attack speed 5.2 once …` with observed `attack_speed = 4.0 (merely carried:
no bonus)` then `5.2 (worn: the same claws give +30%)`, `EXIT:0`; inverted SELFTEST
`FAIL: selftest: the claws' bonus is asserted absent (must FAIL): expected
minecraft:attack_speed = 4.0, got 5.2`, `EXIT:1`. No `e2e-shots` artifact was exported
(the harness captured no frames; headless ctl text assertions only — no visual claim made).
An earlier hosted attempt (49602049107) passed the same ladder/native-build and failed only
on the e2e script's hosted path derivation; `tools/e2e.sh` now resolves the port root from
its own location in both layouts (recorded in the script).

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical
(a first build with a stale lock packed differed and was discarded):
**24,462 B**, sha256 `3488a85d2b184d59b3539d65236eb99bdb57873a5f2639684f6e4e6e829cd49e`,
version-inside `0.2.2`, pin `7ec3f5b…/e59da90…`; `cargo horizon-mod check` exit 0;
`fits --build 7ec3f5b` → `7ec3f5b  made for`; `uses.json` contains
`hook:player_inventory_changed`. Deployed at `ports/artifacts/artifacts.hmod` (port root).
Note: gh-slice's hosted subset excludes `README.md`, so the hosted-built package carried
the author-main README while the delivered package carries this slice's pin-line README
update — text only, no behaviour bytes differ. Gates: `check-e2e-logs.py artifacts
--strict` → `logs=9 ok=9`; `check-slice.py artifacts --strict` green with the
`repin-7ec3f5b/` evidence dir.

## 0.2.3 — eternal_steak cooking recipes (next9, 2026-12-15/16)

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

**Gate.** Gap row quoted exact in `ports/_shared/evidence/artifacts-repop-gate/gate-next9.log`:
"recipes for the three artifacts | not ported (upstream ships none — loot-only; the jar's and
26.3's only recipes are `eternal_steak`'s three cooking recipes)". Jar census
(`artifacts-neoforge-13.2.5.jar` sha256 `e36a9294…`): exactly 3 recipe files, all
`everlasting_beef` → `eternal_steak`, xp 0.35, campfire 600t / smelting 200t / smoking 100t.
26.3 branch (`14802e85…`) same three; smelting xp 0.1 there (carried; jar 0.35 recorded as
deviation). Landed code before: none. Pin surfaces per type: data recipe JSON registration
(FD/bhc precedent), furnace+smoker cook/readback via `ctl container` (bhc pattern), campfire
put via tiab `put_food` — all PRESENT, none blocked. Short re-quotes unchanged: tooltip
`blocked(no ctl tooltip readback)`; cooldown `blocked(no upstream spec/damage-event tick
source)`; custom slots `blocked(no custom slot registry)`. Licence MIT rank 0, gates exit 0.
Merge state re-checked at action time: PR #2369 (0.2.2) MERGED 2026-12-15T19:39:43Z, registry
main head 0.2.2 (`3488a85d…`) → 0.2.3 unused, bump justified by landed product.

**TDD.** RED hosted run 49621568143: `eternal_steak_recipes_match_upstream` against missing
`CookingKind`/`cooking_recipe`/`ETERNAL_STEAK_RECIPES` — unit `EXIT:101`, 13 E0425/E0433
errors as designed (Circle ladder route HTTP 403 → GitHub push fallback, recorded in
`dispatch-next9-red-ladder.log`). GREEN: runtime table (`Smelting 200t/0.1`,
`Smoking 100t/0.35`, `CampfireCooking 600t/0.35`), **26 passed** (baseline 25 intact).

**Content carried.** `everlasting_beef` + `eternal_steak` items (apple template, food
3/3.6 and 8/12.8, consumable; `max_damage 320` + `max_stack_size 1` — upstream durability
makes them unstackable; without the stack cap the items did not register, run 49630093953
`FAIL: artifacts:everlasting_beef was not in the inventory after /give`), jar models/textures
(byte-identical, MIT; sha256 `9d831710…`/`e09c60e5…`), lang, creative tab, three recipe files
`eternal_steak_from_{campfire_cooking,smelting,smoking}.json`.

**Hosted proof.** Run **49657796167** success, `ROUTE_DECISION backend=github kind=full`
(`full: GH primary (GH core 95%, Circle remaining 29631/30000)`). Exact lines:
`cooked: furnace made 'artifacts:eternal_steak' in 200 ticks (input left 0)`;
`cooked: smoker made 'artifacts:eternal_steak' in 100 ticks (input left 0)`;
campfire (survival put, tiab route): `campfire attempt 1: inventory everlasting_beef 0`,
`campfire: dropped eternal_steak entities 0, inventory eternal_steak 1 after 600 ticks`;
worn legs green same run (`attack_speed = 4.0 (merely carried)` → `5.2 (worn … +30%)`,
safe fall 13.0, jump 0.588); default `PASS` + `EXIT:0`. SELFTEST:
`FAIL: selftest: the furnace output id is asserted absent (must FAIL): observed
'artifacts:eternal_steak'` + `EXIT:1`. Unit/clippy/fmt/native-build all `EXIT:0`.
No `e2e-shots` artifact (headless text assertions only — no visual claim).
Intermediate harness fixes recorded: smoker half-time probe made informational (runs
49643980052/49646344121: output correct+consumed ahead of nominal ticks); campfire probes
hand-count-in-creative and ctl-container-slots both invalid at this pin (creative keeps the
item; `BlockEntity::slots()` is `&[]` for Campfire) → survival put probe (run 49654891467).

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice (stale-lock precedent
stated), byte-identical, deployed at port root: **29,052 B**, sha256
`70d09bbab61445668052bf5f7249538973806e0ac5270fadf1cf1001958f2f22`, version-inside `0.2.3`,
pin `7ec3f5b…/e59da90…`; `check` exit 0; `fits --build 7ec3f5b` → `7ec3f5b  made for`.

## 0.2.4 — everlasting foods wear on eat + 15 s cooldown (next12, 2026-12-16)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

**Gate.** Log: `ports/_shared/evidence/artifacts-everlasting12/gate.log`. Upstream 26.3
`ModItems.java:131-147` verbatim: both `everlasting_beef` and `eternal_steak` take
`.durability(config.durability) .damageWhenConsumed(config.enabled, config.durability.damageWhenConsumed)
.useCooldown(config.cooldown)` + `INFINITE_CONSUMABLE`; `ItemConfigs.EverlastingFood`:
`cooldown = defineCooldown(15)`, `damageWhenConsumed = define(..., 1)`, durability
`super(64 * 5)` = 320. Landed item (0.2.3): `max_damage 320`, `max_stack_size 1`, vanilla
food+consumable only — eating consumed the count and wore nothing. Pin surfaces per part,
both PRESENT: damage via `Hooks::living_entity_use_item_finish` (`event.result` replaceable)
+ `ItemStack::set_damage` (bhc/theurgy precedent); cooldown via
`PlayerRef::set_item_cooldown(host, group, 300)` + `item_cooldown_group` (theurgy
`support.rs:5960-61` precedent; the pin's use path skips cooldown items). Tooltip row stays
`blocked(no ctl tooltip readback)` — a display spec, distinct from this gameplay cooldown.
MIT rank 0. Merge state re-checked: PR #2410 (0.2.3) still **OPEN**, registry `main` head
0.2.2 (`3488a85d…`) → **0.2.4 verified unused**, bump justified by the landed behaviour.

**TDD.** RED hosted run **49661262281**: new runtime test
`everlasting_food_rules_match_upstream` against missing
`EVERLASTING_MAX_DAMAGE`/`damage_after_eating`/`everlasting_cooldown_active`/… — unit
`EXIT:101`, 12 E0425. GREEN: runtime constants/rules (max 320, damage 1, cooldown 15 s =
300 ticks, `damage_after_eating` saturating, cooldown-active edge at 0) + glue in
`living_entity_use_item_finish` (player only, everlasting keys only): replace `event.result`
with the worn stack, then `set_item_cooldown(group, 300)`. Baseline intact: **27 passed**
(26 before). Applies to both foods; the in-game leg proves `eternal_steak`.

**Hosted proof.** Run **49667673792** success, `ROUTE_DECISION backend=github kind=full`.
Exact lines: `ate eternal_steak: held damage 1/320, SELFTEST=0, held
'{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":319,"item":"artifacts:eternal_steak","max_damage":320}'`;
`second immediate use: held damage 1/320 (15 s cooldown refuses)`; cooking legs green same
run (`cooked: furnace made 'artifacts:eternal_steak' in 200 ticks (input left 0)`, smoker
100t, campfire 600t) and worn legs green (`attack_speed = 4.0 (merely carried)` → `5.2
(worn … +30%)`); default `PASS` + `EXIT:0`. SELFTEST:
`FAIL: selftest: the eaten eternal_steak damage is asserted absent (must FAIL): observed
damage 1/320` + `EXIT:1`. Unit/clippy/fmt/native-build all `EXIT:0`. No `e2e-shots`
artifact (headless text assertions only — no visual claim). Harness fixes recorded:
survival hunger-drain eat never started (run 49662694800, food stayed 20) → creative eat
(`canEat` bypass; the pin's cooldown refusal has no creative bypass); clippy `Host` import
dropped; SELFTEST diagnostic echo added.

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical,
deployed at port root: **30,911 B**, sha256
`632878efe1207bb5e66ec0b5a324bb1fdbd2dd7645d20588b969247ca10b3624`, version-inside `0.2.4`,
pin `7ec3f5b…/e59da90…`; `check` exit 0; `fits --build 7ec3f5b` → `7ec3f5b  made for`;
`uses.json` contains `living_entity_use_item_finish`. Gates: `verify-sdk-package.py
artifacts` 1/1; `check-skills.py --notes ports/artifacts --strict` PASS.

## 0.2.5 — everlasting-food breakage edge + beef eat proof (topup, 2026-12-16)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate.log`. Scoped goal quoted verbatim
from the notes tail `## Next slice` (0.2.4): "everlasting-food breakage edge +
`everlasting_beef` eat proof — eating at damage 319 wears the last point and the stack
breaks (gone), and the raw beef takes the same 1/320 wear + cooldown through the same
hook." Licence MIT rank 0 (`licence-gate` exit 0); `dispatch-gate` exit 0 "OURS on main:
publish an Update, never an Add". Manifest already at pin `7ec3f5b46c…/e59da909…` version
0.2.4, delivered sha256 `632878ef…3624` (31,911 B) = registry `main` head 0.2.4 → **no
recut**; `0.2.5` verified unused (0 matches on `main`). Author repo `AdLf0208/artifacts`
exists. Resume check: last hosted run 49667673792 success carries the current 0.2.4 bytes;
no prior topup work in flight.

**Per-part verdicts.** Breakage: the formula was proved (`damage_after_eating(319)=320`)
but the glue wrote the 320/320 stack back as `Some(result)` (`src/lib.rs`, 0.2.4), and the
engine's `use_item_finished` only filters `count>0`
(`pins/horizon-7ec3f5b/.../items/item_use.rs:227`), while the SDK accepts
`damage == max_damage` (`item_stack.rs:261`) — so the spent stack survived instead of
breaking. **Product fix:** `runtime::breaks_after_eating(current)` (damage ≥ 320 after the
eat) and the glue writes `*event.result = None` at the edge. Set-damage route PRESENT:
`give @s artifacts:eternal_steak[minecraft:damage=319] 1` (simplemagnets precedent), with
the 319 readback asserted before the eat. Beef: same hook and `Ids` table
(`is_everlasting_food` covers both ids) — e2e leg only. Food restoration on the breaking
eat is the engine consumable path (creative leg; hunger stays 20, so no restore readback
is claimed — the eat completing is proved by the damage/breakage readbacks).

**TDD.** RED hosted Circle ladder `b6bb2bfd-adbd-4fce-906b-a8f879e09ee0` (pipeline #5,
`ROUTE_DECISION backend=circle kind=ladder`): unit `EXIT:101`, 3×
`error[E0425]: cannot find function breaks_after_eating`. Intermediate RED
`b7281423-2899-4877-9a5d-a4ea70c7e0f2` (pipeline #3) failed earlier at `cargo fmt --check`
on the new assert; formatting fixed with no behaviour change. GREEN:
`breaks_after_eating` + glue branch; baseline intact, **27 passed** (asserts added inside
`everlasting_food_rules_match_upstream`, no new test fn).

**Hosted proof (exact bytes, Circle full route).** Run
`039b4a54-8b00-4c43-bbe3-28b3291cb9f0` success (pipeline #7,
`ROUTE_DECISION backend=circle kind=full`, spend-Circle-first amended rule; ledger
29562/30000). Exact lines: `ate everlasting_beef: held damage 1/320, held
'{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":319,"item":"artifacts:everlasting_beef","max_damage":320}'`;
`second immediate beef use: held damage 1/320 (15 s cooldown refuses)`;
`setup: held eternal_steak at damage 319/320`;
`ate worn eternal_steak: held null, inventory eternal_steak 0`; cooking legs green same
run (`cooked: furnace made 'artifacts:eternal_steak' in 200 ticks (input left 0)`, smoker
100t, campfire 600t) and worn legs green (`attack_speed = 4.0 (merely carried)` → `5.2
(worn … +30%)`); default `PASS` + `EXIT:0`. SELFTEST:
`FAIL: selftest: the eaten eternal_steak damage is asserted absent (must FAIL): observed
damage 1/320` + `EXIT:1`. Unit/clippy/fmt/native-build all `EXIT:0`, 27 passed. No
`e2e-shots` artifact (headless text assertions only — no visual claim). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-039b4a54-…/` and the default/
selftest legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-launcher-0.2.5.log` /
`e2e-selftest-0.2.5.log` (`check-e2e-logs.py artifacts-e2e --strict` → `logs=10 ok=10`).

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical,
deployed at port root: **31,180 B**, sha256
`ec2d05cd47ab4906f79c2487904dccbdeddfdf6192209cf1801c69045b396359`, version-inside `0.2.5`,
pin `7ec3f5b…/e59da90…`; `check` exit 0; `fits --build 7ec3f5b` → `7ec3f5b  made for`.

## 0.2.6 — claws melee wear lands; pendant cancel audit-closed (next, 2026-12-16)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Gate.** Log: `ports/_shared/evidence/artifacts-next/gate.log`. Scoped goal quoted from
the 0.2.5 report's `## Next slice` + notes deviation 4 at gate (`licence-gate` exit 0 MIT
rank 0; `dispatch-gate` exit 0 OURS-on-main Update). Manifest 0.2.5 at pin `7ec3f5b…`,
delivered sha256 `ec2d05cd…` 31,180 B as re-measured; merge state: registry PR #2449
(0.2.5) still **OPEN**, `main` head 0.2.4 → **0.2.6 verified unused**, bump justified by
the landed claws wear. Circle dispatch returned HTTP 401 twice (recorded) → GitHub
backend override on the same prepared branch throughout; a GitHub API rate-limit window
(403) was backed off sparsely, no run lost.

**Upstream specs re-derived (26.3 branch `27bab878`).** Pendant: cancel is
`DamageImmunity(cancelLightningDamage, IS_LIGHTNING, ALWAYS)` (`ModItems.java:286-292`) —
**no cancel cooldown exists**; the 2 s `defineCooldown(2)` (`ItemConfigs.java:890-892`)
gates the retaliation strike ("after striking an attacker"), with `strikeChance` 0.25
(:882) and `TriggerBasedDurabilityCategory(50)` + `damagePerActivation` 1 (:894, :1346).
The brief's "second hit in-window hurts" assertion was therefore rejected at gate with
cites (artefact wins over brief); the pendant part audit-closes with an in-game proof
that a second immediate hit is also cancelled. Claws: `AttackBasedDurabilityCategory(1500)`
(`ItemConfigs.java:497`) → maxDamage 1500 (`:1296`), `damagePerAttack` default 1
(`:1362-1368`), `damageOnMeleeAttack` (`ModItems.java:465`). Deviations recorded: upstream
`canBeDamaged=false` default (`:1280`, no wear by default) and the indestructible
clamp-at-1499 + disable (`ItemDamageUtil.java:26-38`) are **not carried** — the port wears
1 per landed attack while the claws are enabled (everlasting-food precedent) and breaks
the stack at 1500. Pin surfaces PRESENT: `attack_entity` hook (server,
`AttackEntityEvent`), `LivingRef::set_equipment` writeback (equip-path precedent),
`ctl attack [ID]` (wstweaks precedent).

**TDD.** RED GH run **49695305305**: fmt `EXIT:0`, unit `EXIT:101`, E0425 ×2 functions
(`damage_after_attack`, `breaks_after_attack`); baseline 27 intact. Intermediates
recorded: 49692695885 failed at `cargo fmt --check` on the new test asserts (rustfmt form
applied, no behaviour change); 49696452519 (first GREEN attempt) failed only at fmt on
the new hook signature while its e2e already PASSed on those bytes — signature collapsed
to rustfmt form and re-run. GREEN: runtime wear rules + content `minecraft:max_damage:
1500` on the claws + `attack_entity` glue (acting player only, cancelled events skipped,
off-hand claws only, break writes `None`). **28 passed** (27 before + 1 new test).

**Hosted proof.** GH run **49697552657** success, `ROUTE_DECISION backend=github kind=full
override=--backend (route said circle)`. Exact lines: `health 20 (the worn pendant
cancels a second immediate lightning hit (no cancel cooldown))`;
`attack with claws held (not worn): held damage 0/1500`;
`three worn-claws attacks: offhand damage 3/1500, offhand '{"components":"{\"minecraft:damage\":3}","count":1,"damage":3,"durability_left":1497,"item":"artifacts:feral_claws","max_damage":1500,"slot":504}'`;
`attack at damage 1499: offhand '{"item":null,"slot":504}'`; default `PASS` + `EXIT:0`
(beef/steak/cooking/worn legs green same run). SELFTEST:
`FAIL: selftest: the eaten eternal_steak damage is asserted absent (must FAIL): observed
damage 1/320` + `EXIT:1`. Unit/clippy/fmt/native-build all `EXIT:0`. No `e2e-shots`
artifact (headless text assertions only — no visual claim). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-49697552657/`; default/selftest
legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.6.log`
(`check-e2e-logs.py artifacts-e2e --strict` → `logs=12 ok=12`).

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical,
deployed at port root: **32,220 B**, sha256
`f5a75c3a44630225b182eaaf4f47737b3b1a76c516f02e047b0b704f057a5d05`, version-inside `0.2.6`,
pin `7ec3f5b…/e59da90…`; `check` exit 0; `fits --build 7ec3f5b` → `7ec3f5b  made for`.

## 0.2.7 — Bunny Hoppers fall-survived wear (hoppers, 2026-12-16)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Gate.** Log: `ports/_shared/evidence/artifacts-hoppers/gate.log`. Scoped goal quoted
from the 0.2.6 report's `## Next slice` + notes deviation 3 at gate (`licence-gate` exit
0 MIT rank 0; `dispatch-gate` exit 0 OURS-on-main Update). Manifest 0.2.6 at pin
`7ec3f5b…`, delivered sha256 `f5a75c3a…` 32,220 B re-measured; merge state: registry PR
#2449 (0.2.5) MERGED, `main` head 0.2.5, PR #2462 OPEN carrying 0.2.6 → **0.2.7 verified
unused**, bump justified by the landed wear. Routing probe selected GitHub directly
(`ROUTE_DECISION backend=github`, Circle suspended per brief).

**Upstream specs re-derived (26.3 branch `27bab878`).** Hoppers durability:
`Durability` category `super(200)` → maxDamage 200 (`ItemConfigs.java:172-190`),
`damagePerFallSurvived` 1, `damagePerJump` 0. Trigger (`ArtifactHooks.java:339-344`,
called from `LivingEntityMixin.java:86-90` inside `causeFallDamage`): wear iff the entity
type is not fall-damage-immune, the computed fall damage is ≤ 0 and the effective fall
distance exceeds 3. Only the hoppers carry `DAMAGE_ON_FALL` (`ModItems.java:576`).
Pin surfaces PRESENT: `living_fall` hook (distance + multiplier, no host —
`pins/.../hooks/living_fall.rs`), the pin's fall-damage formula
(`horizon-world/src/living_fall.rs:85-94`: `floor((distance − safe) × mults)`),
`LivingRef::attribute_value` for the live safe-fall/multiplier attributes, and the
0.2.6-proved off-hand writeback. Recorded ambiguity: the vanilla
`effectiveFallDistance` local's exact definition is not in pin sources; the port measures
it as `distance − 3.0` (vanilla base safe), which agrees with every other candidate
reading on the harness's 10-block falls and keeps the component live (reading it as
`distance − safe_attr` would make wear unreachable while the hoppers' own +10 is worn).
Same recorded deviations as claws: `canBeDamaged=false` default and the indestructible
clamp are not carried; wear applies while enabled and the stack breaks at 200.

**Design.** `living_fall` (player kind only, uncancelled) records the landing in state;
`living_incoming_damage` marks entities that took `minecraft:fall` damage; 
`player_tick_post` resolves the record two ticks later (so the landing tick's damage
mark is on record): undamaged + `runtime::fall_wear_applies` + hoppers worn in the off
hand → wear +1, or empty the slot at 200. Landing damage is recomputed from the recorded
distance/multiplier and the player's live attributes, mirroring upstream's
damage-≤-0 condition rather than reading a health delta.

**TDD.** RED GH run **49704041441**: fmt `EXIT:0`, unit `EXIT:101`, E0425 ×5 names;
baseline 28 intact. Intermediates recorded: 49701159174 failed at `cargo fmt --check` on
one new assert (rustfmt form applied); 49705393690 (first GREEN attempt) failed only at
fmt on the import wrap and one fallback expression while its e2e already PASSed on those
bytes — rustfmt forms applied and re-run. GREEN: runtime rules + content
`minecraft:max_damage: 200` on the hoppers + the `living_fall`/tick glue above.
**29 passed** (28 before + 1 new test).

**Hosted proof.** GH run **49706936522** success, `ROUTE_DECISION backend=github
kind=full`. Exact lines: `three survived falls: offhand damage 3/200, offhand
'{"components":"{\"minecraft:damage\":3}","count":1,"damage":3,"durability_left":197,"item":"artifacts:bunny_hoppers","max_damage":200,"slot":504}'`;
`survived fall at damage 199: offhand '{"item":null,"slot":504}'`;
`fall with hoppers held (not worn): held damage 0/200`; default `PASS` + `EXIT:0`
(beef/steak/claws/cooking/worn legs green same run). SELFTEST:
`FAIL: selftest: the eaten eternal_steak damage is asserted absent (must FAIL): observed
damage 1/320` + `EXIT:1`. Unit/clippy/fmt/native-build all `EXIT:0`. No `e2e-shots`
artifact (headless text assertions only — no visual claim). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-49706936522/`; legs copied to
`ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.7.log`
(`check-e2e-logs.py artifacts-e2e --strict` → `logs=14 ok=14`).

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical,
deployed at port root: **34,641 B**, sha256
`ff044391a112f3091eef0f8fc9a79a84f6365ea547d03755f960da6829f81623`, version-inside `0.2.7`,
pin `7ec3f5b…/e59da90…`; `check` exit 0; `fits --build 7ec3f5b` → `7ec3f5b  made for`.

## 0.2.8 — Shock Pendant retaliation strike (pendant, 2026-12-16)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Gate.** Log: `ports/_shared/evidence/artifacts-pendant/gate.log`. Scoped goal quoted
from the 0.2.7 report's `## Next slice` + notes deviation 5 at gate (`licence-gate` exit
0 MIT rank 0; `dispatch-gate` exit 0 OURS-on-main Update). Manifest 0.2.7 at pin
`7ec3f5b…`, delivered sha256 `ff044391…` 34,641 B re-measured; merge state: PR #2484
(0.2.7) OPEN at gate, `main` head ≤ 0.2.5 (entry re-read rate-limited at final check,
PR #2484 since MERGED) → **0.2.8 next in sequence**, bump justified by landed strike.
Routing: probe selected GitHub throughout (`ROUTE_DECISION backend=github`).

**Upstream specs re-derived (26.3 branch `27bab878`).** `strikeChance` 0.25,
`cooldown` 2 s, `TriggerBasedDurabilityCategory(50)`, `damagePerActivation` 1
(`ItemConfigs.java:880-903`, `:1346-1352`). Trigger (`RetaliationEffect.java:32-40`
behind the slot cooldown gate in `EquipmentSlotManager`): attacker present via
`DamageSourceHelper.getAttacker`, slot not disabled/broken, roll < chance →
`LightningEffect` strikes the attacker (only when it can see sky,
`LightningEffect.java:27-38`), then cooldown + 1 wear. Pin surfaces PRESENT: attacker
identity (`HurtSource.causing`, `entity/health.rs:191-201`), level random
(`LevelRandomHost::random`/`set_random`; the tick-side `LevelRef::random` comforts
precedent), `LevelRef::strike_lightning` (powah precedent), tick state + off-hand
writeback. Deviations recorded: the can-see-sky condition is not carried (the port
strikes wherever the attacker stands); `canBeDamaged`/indestructible defaults not
carried (0.2.6 precedent — breaks at 50).

**Design.** The damage hook records a strike candidate (wearer → causing attacker)
when the pendant is worn and the hit was not cancelled; the roll, cooldown check,
strike, cooldown start and wear all execute in `player_tick_post` (the damage hook's
level random can answer `None` where the hit level is not authoritative — measured
attempt 49714466327 failed for an unrelated harness reason, see below, but the tick
roll is the server-authoritative stream either way). A lost roll, an on-cooldown
candidate, or an unappliable strike (pendant/attacker gone, level refuses) wears
nothing and sets no cooldown, matching upstream's apply-then-cool-down order.

**TDD.** RED GH run **49713403813**: fmt `EXIT:0`, unit `EXIT:101`, E0425 ×6 names;
baseline 29 intact. Intermediates recorded: 49710906981/49712614218 fmt-only failures
on the new test/glue formatting (rustfmt forms applied); 49713978876 compile errors
(`RandomSource` trait not in scope, `host.entity` takes `u32`) fixed from the SDK
surface; 49714466327 e2e 0 activations — root-caused in pin source and harness:
`/damage by <numeric id>` is rejected by the pin's parser ("No entity was found", all
80 hits silently missed), fixed by addressing the golem with a type selector; the
first selector run (49718045830) then exposed knockback walking the player out of
read radius — fixed by re-teleporting beside the golem before every counted hit;
49722866434 exposed the leftover golem blocking the claws leg's cow swing — the leg
now kills it on exit and refreshes the cow per swing. GREEN: runtime rules + content
`minecraft:max_damage: 50` on the pendant + the record/roll/strike glue above.
**30 passed** (29 before + 1 new test).

**Hosted proof.** GH run **49724130788** success, `ROUTE_DECISION backend=github
kind=full`. Exact lines: `first counted hit reply: {"chat":["Applied 1.0 damage to
Player94519"],"ok":true}`; `control (no pendant): 12 counted hits, golem health 100
(baseline 100)`; `activation 1 at hit 6 tick~3907 … pendant damage 1/50, golem health
95`; `activation 2 at hit 12 tick~4004 (gap 97t) … pendant damage 2/50, golem health
73`; `retaliation loop: 14 counted hits, 2 activations, pendant damage 2/50, golem
hurt seen=1`; default `PASS` + `EXIT:0` (cancel/cooking/claws/hoppers legs green same
run, incl. the 1499-claws break). SELFTEST:
`FAIL: selftest: the eaten eternal_steak damage is asserted absent (must FAIL):
observed damage 1/320` + `EXIT:1`. Unit/clippy/fmt/native-build all `EXIT:0`. No
`e2e-shots` artifact (headless text assertions only — no visual claim). Logs mirrored
to `ports/_shared/evidence/github-actions-probes/artifacts/run-49724130788/`; legs
copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.8.log`
(`check-e2e-logs.py artifacts-e2e --strict` → `logs=16 ok=16`).

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical,
deployed at port root: **37,398 B**, sha256
`28daea85ff1b272d09f88f5b976af9ac22f7e7a7bb2c5e6fe5da70586011fb24`, version-inside
`0.2.8`, pin `7ec3f5b…/e59da90…`; `check` exit 0; `fits --build 7ec3f5b` →
`7ec3f5b  made for`.

## 0.2.9 — tooltip text generation; readback blocked (tooltips, 2026-12-16)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Gate.** Log: `ports/_shared/evidence/artifacts-tooltips/gate.log`. Scoped goal quoted
from the 0.2.8 report's `## Next slice` + notes deviation 8 at gate (`licence-gate`
exit 0 MIT rank 0; `dispatch-gate` exit 0 OURS-on-main Update). Manifest 0.2.8 at pin
`7ec3f5b…`, delivered sha256 `28daea85…` 37,398 B re-measured; merge state: PR #2503
OPEN carrying 0.2.8. Upstream lines re-derived from the 26.3 lang file: attack speed
"Increases the wearer's attack speed" (`en_us.json:337`), jump height (:345), safe
fall (:351), fall-damage reduction (:342), lightning immunity (:365), retaliation
chance with `%s` (:398). Brief correction recorded: upstream tooltips are per-stack
display lines, not worn-state lines — the brief's worn-vs-carried differential does
not match upstream; generation is per item + config switches.

**Surface verdicts.** Generation PRESENT: `ItemPart::tooltip(host, event)` at the pin
(generated `mod_api_generated.rs:10785`, client side, adds lines with rgba colours).
Readback BLOCKED(no ctl tooltip readback): the ctl catalog has no tooltip/hover verb;
`ctl screen` returns screen label + buttons (label/enabled/rect) + slot ids/components
(`game/runtime/agent/mod.rs` `screen_value`), and `ctl inventory` returns slot stacks
with SNBT components — neither carries tooltip lines, and there is no absolute-cursor
hover verb (mouse-move turns the view). Per brief Task 1 the slice therefore lands
generation unit-proved only: no client glue (unverifiable in game). The package was
rebuilt at **0.2.9** because `verify-sdk-package` requires the delivered package to
match the tree (it failed `package matches the tree` on generation-only source);
behaviour is unchanged — the generation fn is not called by any glue yet. Changelog
0.2.9: tooltip text generation in the runtime (unit-proved); client glue blocked on a
ctl readback route; no behaviour change. Deviation 8 rewritten accordingly.

**TDD.** RED GH run **49726921299**: fmt `EXIT:0`, unit `EXIT:101`, E0425
`tooltip_lines`; baseline 30 intact. (Dispatch was delayed by GitHub API rate limits;
sparse retries only, no run lost.) GREEN: `runtime::tooltip_lines` — claws line iff
enabled; hoppers jump + safe-fall lines, fall-damage line only when the configured
multiplier is negative; pendant immunity line iff cancel enabled plus the formatted
25% retaliation line; empty for foods/other ids. **31 passed** (30 before + 1 new test).
Hosted full run **49729262261** success (`ROUTE_DECISION backend=github kind=full`):
fmt/clippy/unit/native-build all `EXIT:0`, default e2e `PASS` + `EXIT:0` (all prior
legs green on the generation-only tree, versioned 0.2.8 at run time), SELFTEST
`EXIT:1`. Legs copied as `e2e-{launcher,selftest}-0.2.8-gen.log` so the 0.2.8 release
evidence stays intact (`check-e2e-logs.py artifacts-e2e --strict` → `logs=18 ok=18`).
No `e2e-shots` artifact (headless text only — no visual claim; none is made).

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical,
deployed at port root: **38,296 B**, sha256
`03e137a0d5a6afce64a18d6c0c474c500269905f04fc51ca6601da3bb5c42624`, version-inside
`0.2.9`, pin `7ec3f5b…/e59da90…`; `check` exit 0; `fits --build 7ec3f5b` →
`7ec3f5b  made for`. The final tree differs from the hosted-run tree only in the two
version strings.

## 0.2.10 — rabbit hurt-sound rule; readback blocked (hoppersound, 2026-12-16)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Gate.** Log: `ports/_shared/evidence/artifacts-hoppersound/gate.log`. Scoped goal
quoted from the 0.2.9 report's `## Next slice` + notes deviation 5 at gate
(`licence-gate` exit 0 MIT rank 0; `dispatch-gate` exit 0 OURS-on-main Update).
Manifest 0.2.9 at pin `7ec3f5b…`, delivered sha256 `03e137a0…` 38,296 B re-measured;
merge state: PR #2503 OPEN carrying 0.2.9 → **0.2.10 verified unused** (main head
0.2.7). Upstream trigger re-derived: worn `HurtSound` component plays
`SoundEvents.RABBIT_HURT` additively at `playHurtSound` HEAD, gated by
`modifyHurtSounds` default true (`ModItems.java:582-584`,
`ArtifactHooks.java:179-184`, `ItemConfigs.java:154`). Pin surfaces: emission PRESENT
(`EntityRef::play_sound`, server); readback **blocked(no ctl sound readback)** —
`ctl events` kinds contain no sound (events.rs: world/dimension/screen/death/
respawn/chat/hurt/heal/food/item), and the `ctl state` audio census is `null` under
`HORIZON_NO_AUDIO=1` (measured in-run, play attempts aside). The `modifyHurtSounds`
toggle is not carried (0.2.6 precedent).

**Outcome.** Per brief Task 1: rule unit-proved only, no glue. An earlier GREEN
attempt with full glue + census polling (run 49733502916) failed exactly on the
readback (`census diagnostic (first poll): null`, 0 activations observable), which
measured the block; the glue was then reverted rather than shipped unverifiable
(parity rule), leaving `runtime::hurt_sound_for` + `BUNNY_HOPPERS_HURT_SOUND` as the
landed rule. Changelog 0.2.10: rabbit hurt-sound rule in the runtime (unit-proved);
sound glue blocked on a ctl readback route; no behaviour change.

**TDD.** RED GH run **49732127676**: fmt `EXIT:0`, unit `EXIT:101`, E0425 ×4 names;
baseline 31 intact. GREEN (rule-only tree) GH run **49735077138** success
(`ROUTE_DECISION backend=github kind=full`): **32 passed**, fmt/clippy/native-build
`EXIT:0`; e2e leg records the block in-run (`census diagnostic (first poll): null`,
`control (no hoppers): rabbit hurt sound seen=0 after 30 polls`, `worn hit landed;
audio census now: null (null = no readback route at this pin)`) and asserts the
census stays null — if a future pin populates it, the leg fails and the glue gets
wired + proved then. Default `PASS` + `EXIT:0` (all prior legs green), SELFTEST
`EXIT:1`. Legs copied to `e2e-{launcher,selftest}-0.2.10.log`
(`check-e2e-logs.py artifacts-e2e --strict` → `logs=20 ok=20`). No `e2e-shots`
artifact (headless text only — no visual claim; none is made).

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical,
deployed at port root: **38,676 B**, sha256
`798882fac9982c758811be23a309ed37dd61d6e65cd0cebfa2ef12cd2f2d81e6`, version-inside
`0.2.10`, pin `7ec3f5b…/e59da90…`; `check` exit 0; `fits --build 7ec3f5b` →
`7ec3f5b  made for`.

## 0.2.11 — campsite loot tables; artifact config_value condition (campsite, 2026-12-16)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: E2E_HOME: unbound variable (pipelines 11 b3c7e201 and 12 a065ef10); fallback github run 49879748991

**Gate.** Log: `ports/_shared/evidence/artifacts-campsite/gate.log` (with
`circle-e2e-failure.txt`). Scoped goal quoted verbatim from the 0.2.10 notes tail
`## Next slice`: campsite loot tables, deviation 7's remainder. `licence-gate.py
artifacts` exit 0 ("MIT status=ported -> dispatchable"); `dispatch-gate.py
artifacts` exit 0 ("OURS on main ... publish an Update, never an Add");
`precheck-mod.py` exit 3 ("already ported - continuation slices only").
Manifest 0.2.10 at pin `7ec3f5b…`/`e59da90…`, delivered `artifacts.hmod`
38,676 B sha256 `798882fa…` = registry `main` head 0.2.10, no open artifacts PR
(`gh pr list --search artifacts --state open` -> `[]`) → **0.2.11 verified
unused**, bump justified by landed product.

**Upstream census (the family, from the artefact).** Jar 13.2.5 (1.21.1): the
campsite family is `data/artifacts/loot_table/chests/campsite_chest.json`
(10,312 B) and `campsite_barrel.json` (5,312 B) + ten `campsite_barrel/*.json`
sub-tables; `artifact.json` is the artifact pool the chest's last pool names.
The 26.3 branch (`14802e85…`, the current head; the notes' `27bab878` is the
later-analyzed commit for the item specs) has the same family already in 26.3
JSON shape (`"type": "minecraft:chest"`, `modifier` instead of `functions`,
one `condition` object) and `items/<id>.json` per artifact; the port carries
those 26.3 files (sha256s in the gate log), not the 1.21.1 jar's.

**Per-part verdicts at pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`.**
- data-loot loading for content packs: **PRESENT** — `horizon-world/src/loot.rs:876-916`
  `shared_tables()` → `load_kind(&root.join("data"), "loot_table", …)` over
  `crate::json_folder::namespaces(data)` (doc: "a content mods' root theirs
  (docs/modpacks.md), whose chests name their own loot tables"), and
  `docs/modpacks.md:260` states loot reads every namespace.
- unclaimed loot condition: **fails that pool only** — `loot.rs:1991-1997`
  (native hook then "An unknown type fails, as in items.rs `condition`").
- chest table assignment + container access: **PRESENT** —
  `commands/mod.rs:2889-2905` (`take_loot_table` from the chest's
  `LootTable` tag), `game/world/container_loot.rs` (`unpack_loot`, rolled from
  the table's `random_sequence` and the level seed), `commands/items.rs:515,548`
  (`Slot::Block` reads and `block_slot_set` unpack before writing).
- `hook:loot_condition` (`Hooks::loot_condition`, `LootConditionEvent { kind,
  data, ctx, tags, holds }`): **PRESENT** (`surface.json` `hook:loot_condition`).
- `artifacts:artifact_rarity_adjusted_chance`: **BLOCKED(no artifact rarity
  condition)** — the adjustment formula is Java code with no public spec
  (only the table JSONs name the condition), so the port does not guess it;
  the chest's artifact pool is carried verbatim and drops nothing (the
  unclaimed-condition rule above). Its `artifacts:artifact` reference is
  served by the port's own reduced artifact table for the direct `/loot` leg.

**Carried data (26.3 branch, MIT).** `data/artifacts/loot_table/`:
`chests/campsite_chest.json`, `chests/campsite_barrel.json`, the ten
`chests/campsite_barrel/*.json`, four `items/*.json`
(`bunny_hoppers`, `feral_claws`, `shock_pendant`, `everlasting_beef`) and
`artifact.json`. `artifact.json` is upstream's 46-entry pool **reduced to the
four entries whose items this port registers** (each entry byte-for-byte
upstream, weight 8/8/8/2; the other 42 name unregistered items, whose
`config_value` could never hold, so the reduction changes no reachable
outcome). sha256 of the reduced file `1ebba7f4…d68f`.

**TDD.** RED hosted Circle ladder run **0d38d9ef-fd4a-418c-be0f-cdc64cefb89f**
(pipeline 9, `ROUTE_DECISION backend=circle kind=ladder`): unit `EXIT:101`,
10× `error[E0425]` (`CONFIG_VALUE_CONDITION`, `generates_as_loot`);
baseline 32 intact. GREEN: `runtime::CONFIG_VALUE_CONDITION`,
`Artifact::from_name`, `runtime::generates_as_loot` + the `Hooks::loot_condition`
glue in `src/lib.rs`; **33 passed** (32 before + 1 new test
`loot_config_value_follows_the_registered_items_and_switches`).

**Hosted proof.** GH run **49879748991** success,
`ROUTE_DECISION backend=github kind=full override=--backend` (route said
github). unit `33 passed … EXIT:0`; clippy `EXIT:0`; fmt `EXIT:0`;
native-build `native-7ec3f5b-a92db63b8d8b built and selected for its instance`
`EXIT:0`. Exact e2e lines: `campsite chest give reply: {"chat":["Dropped 5
items"],"ok":true}` → `campsite chest rolled 5 stacks:
{"minecraft:diamond":4,"minecraft:golden_apple":1,"minecraft:gunpowder":3,
"minecraft:iron_shovel":1,"minecraft:leather":2}`;
`campsite barrel/tnt give reply: {"chat":["Dropped 4 items"],"ok":true}` →
`campsite barrel/tnt rolled: {"minecraft:gunpowder":5,"minecraft:sand":37,
"minecraft:tnt":1}`; the top barrel's own 0.7 pool chance, measured:
`campsite barrel attempt 1 reply: {"chat":["Dropped 0 items"],"ok":true}`,
attempt 2 the same, `campsite barrel attempt 3 reply: {"chat":["Dropped 16
[Sugar]"],"ok":true}` → `campsite barrel rolled on attempt 3:
{"minecraft:sugar":16}`; the native condition:
`artifact table give reply: {"chat":["Dropped 1 [Bunny Hoppers]"],"ok":true}`
→ `artifact table rolled 1 stacks: {"artifacts:bunny_hoppers":1}`;
`chest assigned: 3, 201, 0 has the following block data:
"artifacts:chests/campsite_chest"`; `chest slots after the access:
minecraft:stick minecraft:gunpowder … minecraft:iron_shovel minecraft:string`
and `control chest slots: minecraft:stick` (a chest with no table holds only
the written stick). Default `PASS` + `EXIT:0` (PASS line above, quoted in the
mirrored `e2e-human.log`). SELFTEST:
`FAIL: selftest: the eaten eternal_steak damage is asserted absent (must FAIL):
observed damage 1/320` + `EXIT:1`. No `e2e-shots` artifact (headless text
assertions only — no visual claim). Legs copied to
`ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.11.log`
(`check-e2e-logs.py artifacts-e2e --strict` → `logs=22 ok=22`).

Recorded, not asserted: the `ctl interact` probe on the chest right-clicks it
(`{"block":{"block":"minecraft:chest",…,"ok":true,"screen":"playing"}`) but
opens no container screen at this pin (three hosted runs), so the container
proof uses `item replace block`, which unpacks on access by code. The chest's
generated slots (19 loot stacks) exceed one roll's 12-stack maximum from the
table's pools, so more than one unpack occurred on that chest; it is a pin
observation about pending-loot lifetime, not a port claim, and the port's
assertions are membership and non-emptiness, not a stack count.

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice,
byte-identical, deployed at the port root: **49,337 B**, sha256
`2f5f0582b5adc333961d677be33cf3b442498d94e11fa6f42ee6d8241c59478e`, 50 files,
version-inside `0.2.11`, pin `7ec3f5b…/e59da90…`; `cargo horizon-mod check`
exit 0; `fits --build 7ec3f5b` → `7ec3f5b  made for`.


## 0.2.12 — campsite worldgen feature (campsite-feature, 2026-12-17)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Gate.** Scoped goal quoted verbatim from the 0.2.11 notes tail `## Next slice`: "the campsite worldgen feature (the Java feature that places the campsite and its chest/barrel, which 0.2.11 made loadable)", with the coverage line "campsite worldgen feature (places the chest/barrel the tables above fill) | not ported | the feature is Java code; the pin at 7ec3f5b has `register_feature_type` + `FeatureType`/`FeaturesRegistrar`, so it is a later deep worldgen slice". `licence-gate.py artifacts` exit 0 ("MIT status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("OURS on main ... publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 (already ported, continuation slice). Merge state re-checked 2026-12-17: `gh pr view 2664` → `{"headRefName":"submit/artifacts-0.2.11","mergedAt":null,"number":2664,"state":"OPEN","title":"Update artifacts 0.2.11"}`; the registry `main` entry's newest version is 0.2.10 → **0.2.12 verified unused**. Manifest re-cut 0.2.11 → 0.2.12 (`horizon-mod.toml`, `Cargo.toml`). The author repo `AdLf0208/artifacts` exists; its test branch carries both `.circleci/config.yml` and `.github/workflows/test-pipeline.yml`.

**The carried config, field by field, against the pin's feature-config surface** (`DatapackFieldKind`). The 26.3 upstream `campsite.json` (sha256 `1507037c…`) is carried normalized (sha256 `cf45e735…`, 6,978 B); the only rewrite is the block-state spelling:

| upstream field | shape | pin surface | verdict |
|---|---|---|---|
| 11 config keys + `type` | object | feature schema fields | present |
| weighted provider | `{type, entries: [{data, weight}]}` | `Object`/`List`/`Int` | present |
| block state, bare string | `"minecraft:white_bed"` | no untagged union kind | **ABSENT as written** → the carry normalizes every state to `{id, properties?}` |
| block state, object | `{id, properties}` | `Object{Identifier, Object}` | present |
| `properties` map | dynamic keys | `Object` with the five carried names enumerated (`candles`, `facing`, `lit`, `signal_fire`, `waterlogged`) | present after enumeration |
| chest | `{chest_loot_table, trapped_chest_chance}` | `Identifier`/`Float` | present |
| `floor`, `unlit_campfires` | direct state | the state kind | present |

A structural diff of the two JSONs shows exactly the string→object `data` differences and no value difference. Three unit tests pin the schema: `the_carried_campsite_config_decodes_against_the_registered_schema` (the carried file decodes), `a_campsite_config_with_an_unknown_key_is_refused` (an undeclared key fails, as the game refuses it) and `a_string_block_state_is_not_expressible` (the normalization reason).

**Placement surface** (`FeatureContext` at `7ec3f5b`):

| need | pin surface | verdict |
|---|---|---|
| read/write blocks, `NEIGHBORS | CLIENTS` | `block`, `set_block`, `ensure_can_write` | present |
| states with properties, property existence, block identity | `state`, `state_with`, `metadata().property`, `metadata().name` | present |
| chest/barrel `LootTable` | `block_entity` (`horizon-mod-vocab/src/world/feature_type.rs:125`): "Not yet backed: always `false`, with a warning logged the first time it is asked" | **ABSENT** → `blocked(FeatureContext::block_entity)` |
| Mimic entity spawn | a feature cannot spawn entities (`feature-types.md`) | **ABSENT** → `blocked(no feature entity spawn)` |
| modded chest from the `artifacts:campsite_chests` tag | `block_in_tag` tests one position; no tag listing | **ABSENT** → `blocked(no tag contents read)` |
| face sturdiness (floor pass) | not exposed | **ABSENT** → `blocked(no face-sturdiness read)`; air reads as not sturdy, non-air assumed sturdy (recorded semantic difference) |
| placed-feature modifiers (`artifacts:config_value_filter`, `campsite_count`, `campsite_height_range`, `ceiling_height_filter`, `surface_flatness_filter`) | no placement-modifier registration in the SDK | **ABSENT** → the placed-feature JSONs are not carried |
| `neoforge:add_features` biome modifier | not a pin type | **ABSENT** |
| `artifacts:suspicious_chest` feature type | another Java feature type | not registered |

**Design.** `src/runtime.rs` holds the pure planning rules: `Facing` (map order, clockwise/opposite/offset), `campsite_ring` (the 21-position 5×5 ring without corners), `line_positions`, a Fisher–Yates `shuffle`, `total_weight`/`weighted_index`, `floor_action` (air → floor; sturdy deepslate/stone → respell on a won flip) and `roll_below`. `src/lib.rs` holds the `Campsite` `FeatureType`, `campsite_schema()` (one `DatapackField` per carried key), `CampsiteConfig::read` over the decoded `DatapackEntry`, and the layout: cleared ring (cave air), floor pass, origin campfire (10 % lit), bed-or-barrels line, and the turned machines line with a shuffled three-position order (crafting station, furnace, chest). Every block key is resolved once in `register` (`CAMPSITE_BLOCKS`), because placement cannot turn a config string into a `BlockKey`. The chest and barrel are written without block-entity data; the port records the blocked table instead of writing an empty one.

**TDD.** RED (counterfactual, re-proved after the respawn because the adopted session's red was not preserved): commit `65cf734` removes `campsite_schema()` from the final tree; hosted run **49947968748** (test-pipeline #89) failed its e2e job at the build (exit 1) and its ladder was cancelled by concurrency when the branch was restored (13m 2s; "Canceling since a higher priority waiting request for test-pipeline-refs/heads/test/github-actions-artifacts exists"). The unit red on that exact tree, run locally: `cargo test` → `error[E0425]: cannot find function campsite_schema in this scope`, `error: could not compile artifacts (lib)`, `EXIT:101`. The branch was then restored to `debac578` (the green bytes). GREEN: hosted run **49913599533** (`unit` 43 passed, `EXIT:0`; fmt/clippy/native-build `EXIT:0`; baseline 33 + 7 runtime and 3 schema tests), independently confirmed by the push re-run **49949956750** (#90, 17m 11s, ladder 1m 40s + e2e 7m 35s, also green).

**Hosted proof.** GitHub Actions run **49913599533** success on `test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full run=49913599533` ("github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 91%)"). The run's tree is the port's exact bytes for the slice files: each blob of head `debac578` matches `git hash-object` (`src/lib.rs` `4ca40f38`, `src/runtime.rs` `0430141f`, `tools/e2e.sh` `68c2e21b`, `data/artifacts/worldgen/feature/campsite.json` `47a6be9c`, `horizon-mod.toml` `63ab7ee2`, `Cargo.toml` `f621ea51`). Exact e2e lines:
- `campsite box before the feature: {}` (the control spot: no campsite before placement)
- `place feature reply: {"chat":["Placed \"artifacts:campsite\" at 44, 202, 44"],"ok":true}`
- `campsite box after the feature: {"minecraft:barrel":1,"minecraft:campfire":1,"minecraft:cartography_table":1,"minecraft:chest":1,"minecraft:cobbled_deepslate_wall":1,"minecraft:furnace":1,"minecraft:light_blue_bed":2,"minecraft:oak_planks":21}`
- `campsite origin: minecraft:campfire`
- `floor: oak_planks 21 + tnt 0 under a trapped chest`
- `machines: chest 1 (minecraft:chest[facing=north,type=single,waterlogged=false] at 43	202	46), furnace 1, crafting station 1, barrels 1`
- `feature chest LootTable: The target block is not a block entity (blocked: FeatureContext::block_entity is unbacked at this pin)`

Default `PASS` + `EXIT:0` (PASS line quotes "the campsite feature type builds its cleared ring, 21-position plank floor, origin campfire and one each of chest, furnace, crafting station and barrel from the carried config (the chest's loot table stays blocked: a feature cannot write block entity data at this pin)"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (must FAIL): observed minecraft:chest[facing=west,type=single,waterlogged=false] at 46	202	44` + `EXIT:1`. No `e2e-shots` artifact (headless text assertions only — no visual claim). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-49913599533/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.12.log`.

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical (both `cfa1c323…`), deployed at the port root: **62,443 B**, sha256 `cfa1c3237dba9db9df0c06ff9dbff53bdafd32cfcbe92382ac74ee43aaf48987`, version-inside `0.2.12`, pin `7ec3f5b…/e59da90…`; `cargo horizon-mod check` exit 0; `fits --build 7ec3f5b` → `7ec3f5b  made for`.

## 0.2.13 — Crystal Heart: max health +10 while worn (crystalheart, 2026-12-17)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate.log`. Scoped goal quoted from the 0.2.12 notes tail `## Next slice`: "the next wearable artifact from the jar's set (the ~45 items still `not ported` in the coverage table) ... each artifact is one item + one pure effect rule on the already-proved worn-slot and `player_tick_post`/`player_inventory_changed` path". `licence-gate.py artifacts` exit 0 ("MIT status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("OURS on main ... publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 (already ported, continuation slice). Merge state re-checked 2026-12-17: `gh pr view 2664 --repo horizon-rust/horizon-mods --json number,title,state,mergedAt,headRefName` -> `{"headRefName":"submit/artifacts-0.2.11","mergedAt":null,"number":2664,"state":"OPEN","title":"Update artifacts 0.2.12"}`; registry `main`'s newest version is 0.2.10 -> **0.2.13 verified unused**. Manifest re-cut 0.2.12 -> 0.2.13 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, from the 26.3 branch `14802e85` (MIT).** Crystal Heart: `ModItems.java:407-412` `.equipable(...).durability(...).damageOnHurt(...).increasesAttribute(Attributes.MAX_HEALTH, config.healthBonus)`; `ItemConfigs.java:345-368` `healthBonus` default `10D` (:347), inner durability `super(600)` (:365) with `damageWhenHurt` 1 (:362); `ArtifactProperties.java:95` `increasesAttribute` is `ADD_VALUE`; the tooltip line `en_us.json:347` "Increases the wearer's maximum health"; texture `assets/artifacts/textures/item/crystal_heart.png` sha256 `0be7806d…4b10` (16x16 RGBA). Workable because `MAX_HEALTH` is one vanilla attribute on the proved worn-slot `replace_attribute_modifier` path (the engine names it `minecraft:max_health`, `horizon-client/src/attribute_updates.rs:38-39`); the hurt wear is not carried (deviation 3) and the broken-state model is not carried (no wear state exists).

**Design.** `runtime::Artifact::CrystalHeart` (so `Loadout` is four slots), `CRYSTAL_HEART_HEALTH_BONUS_DEFAULT = 10.0`, `ServerConfig::{crystal_heart_enabled, crystal_heart_health_bonus}` (parsed, clamped -1024..1024, formatted and round-tripped), one `AttributeEffect` `minecraft:max_health` id `artifacts:crystal_heart/max_health` `AddValue`, the tooltip line, and `generates_as_loot` follows its switch. The glue adds its `ItemKey` to `Ids`, attaches the same `ArtifactPart`, and the existing tick/inventory paths apply it. Content: `assets/artifacts/items/crystal_heart.json`, `models/item/crystal_heart.json`, the upstream texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/crystal_heart.json` (stick template, `max_stack_size` 1, rarity rare, fire-resistant; `max_damage` is not carried without a wear rule).

**TDD.** RED hosted run **49954832010** (push): fmt `EXIT:0`; unit `EXIT:101` with the two designed `error[E0599]: no variant, associated function, or constant named 'CrystalHeart' found for enum 'runtime::Artifact'`; e2e `EXIT:1` at `FAIL: the content mod did not provide artifacts:crystal_heart` (the in-game red against the previous package). The same red was watched locally before the push. GREEN: the design above; baseline 43 intact, **44 passed** (41 runtime + 3 schema tests). First green-candidate run **49961248205** had the ladder and the default e2e PASS on these bytes but failed the workflow's SELFTEST marker check (the template requires the inverted assertion to print `(selftest, must fail)`; this harness printed `(must FAIL)`); `tools/e2e.sh`'s selftest messages now carry the marker, and the same three assertions still fail as required.

**Hosted proof.** GitHub Actions run **49963143166** success on `test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full run=49963143166` ("github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 88%)"). Exact lines: `minecraft:max_health = 20.0 (merely carried: no bonus)`; `carried: max_health 20.0 (the inventory is not a worn slot)`; `minecraft:max_health = 30.0 (worn: the crystal heart gives +10 max health)`; `minecraft:max_health = 20.0 (crystal heart taken off)`. Default `PASS` + `EXIT:0` (every prior leg green same run). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:trapped_chest[facing=east,type=single,waterlogged=false] at 42 202 43` + `EXIT:1`. unit `44 passed … EXIT:0`; fmt/clippy/native-build `EXIT:0` (`native-7ec3f5b-70ff15d89929 built and selected for its instance`). No `e2e-shots` artifact (headless text assertions only - no visual claim). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-49963143166/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.13.log` (`check-e2e-logs.py artifacts-e2e --strict` -> `logs=26 ok=26`).

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical, deployed at the port root: **65,629 B**, sha256 `9b3a8b1621dee37a2013d58b3fbad54fbe71d4ad5be7cc856f457858c03f6300`, version-inside `0.2.13`, pin `7ec3f5b…/e59da90…`; `cargo horizon-mod check` exit 0; `fits --build 7ec3f5b` -> `7ec3f5b  made for`. `verify-sdk-package.py artifacts` -> 1/1 verified. The hosted branch carries the author repo's README (gh-slice's subset copies no README), so the delivered package differs from the tested tree only in README text - the recorded 0.2.2 precedent; no behaviour bytes differ.

## 0.2.14 — Power Glove: attack damage +4 while worn (powerglove, 2026-12-17)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Gate.** Scoped goal quoted from the 0.2.13 notes tail `## Next slice`: "the next wearable artifact from the jar's set (the ~40 items still `not ported` in the coverage table) ... each artifact is one item + one pure effect rule on the already-proved worn-slot and `player_tick_post`/`player_inventory_changed` path", with the named candidate "`artifacts:power_glove` (`Attributes.ATTACK_DAMAGE`, `ModItems.java:473`; `/attribute @s minecraft:attack_damage get` is the read)". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-17: `gh pr view 2664 --repo horizon-rust/horizon-mods --json number,title,state,mergedAt,headRefName` -> `{"headRefName":"submit/artifacts-0.2.11","mergedAt":null,"number":2664,"state":"OPEN","title":"Update artifacts 0.2.13"}`; registry `main`'s newest version is 0.2.10 -> **0.2.14 verified unused**. Manifest re-cut 0.2.13 -> 0.2.14 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT) and the jar.** Power Glove: `ModItems.java:468-474` `.equipable().durability(config.durability).damageOnMeleeAttack(config.durability.damagePerAttack).increasesAttribute(Attributes.ATTACK_DAMAGE, config.attackDamageBonus)`; `ItemConfigs.java:783-793` `PowerGlove.attackDamageBonus` default `4D` (:785) and `AttackBasedDurabilityCategory(1500)` (:789); `ArtifactProperties.java:95` `increasesAttribute` is `ADD_VALUE`, and the modifier id is `<itemName>/<attribute path>` (:117-121) -> `artifacts:power_glove/attack_damage`; tooltip `en_us.json:335` "Increases damage dealt by the wearer"; item name `:473` "Power Glove"; texture `assets/artifacts/textures/item/power_glove.png` sha256 `04aa09d0…ecc4` (16x16 RGBA, byte-identical between the jar and the 26.3 branch). Jar inventory for the item (13.2.5): `assets/artifacts/models/item/power_glove.json`, the item texture, `data/artifacts/loot_table/items/power_glove.json`, and the wearable entity layers under `textures/entity/wearable/power_glove/` (client renderer; not carried). The 26.3 item definition is a `minecraft:condition` model on the Java property `artifacts:needs_repair` with a `power_glove_broken` variant; the port carries the plain model (no wear state exists in the port, deviation 3), so the broken variant is not carried.

**Design.** `runtime::Artifact::PowerGlove` (so `Loadout` is five slots), `POWER_GLOVE_ATTACK_DAMAGE_BONUS_DEFAULT = 4.0`, `ServerConfig::{power_glove_enabled, power_glove_attack_damage_bonus}` (parsed, clamped -1024..1024, formatted and round-tripped), one `AttributeEffect` `minecraft:attack_damage` id `artifacts:power_glove/attack_damage` `AddValue`, the tooltip line, and `generates_as_loot` follows its switch. The glue adds its `ItemKey` to `Ids`, attaches the same `ArtifactPart`, and the existing tick/inventory paths apply it. Content: `assets/artifacts/items/power_glove.json`, `models/item/power_glove.json`, the upstream texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/power_glove.json` (stick template, `max_stack_size` 1, rarity rare, fire-resistant; `max_damage` is not carried without a wear rule).

**TDD.** RED: the test `power_glove_adds_attack_damage` (and the e2e phase/config lines) were written first on the 0.2.14 branch bytes (`137407a`); local `cargo test` -> `EXIT:101` with the five designed errors (`E0425` `POWER_GLOVE_ATTACK_DAMAGE_BONUS_DEFAULT`, `E0599` `PowerGlove` x2, `E0609` `power_glove_attack_damage_bonus`/`power_glove_enabled`). Hosted RED run **49974254709** on `test/github-actions-artifacts` (head `137407a`), `ROUTE_DECISION backend=github kind=full run=49974254709` (GH core 99%): fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (the E0425/E0599/E0609 list above); native-build `EXIT:0` (`native-7ec3f5b-90efd70fac25 built and selected for its instance`); e2e `EXIT:1` at `FAIL: the content mod did not provide artifacts:power_glove` (the in-game red against the previous package). GREEN: the design above; baseline 44 intact, **45 passed** (42 runtime + 3 schema tests).

**Hosted proof.** GitHub Actions run **49977711113** success on `test/github-actions-artifacts` (head `b68bd03`), `ROUTE_DECISION backend=github kind=full run=49977711113`. unit `45 passed … EXIT:0`; fmt/clippy `EXIT:0`; native-build `native-7ec3f5b-5462d9669f84 built and selected for its instance` `EXIT:0`. Exact e2e lines: `minecraft:attack_damage = 1.0 (baseline)`; `minecraft:attack_damage = 1.0 (merely carried: no bonus)`; `carried: attack_damage 1.0 (the inventory is not a worn slot)`; `minecraft:attack_damage = 5.0 (worn: the power glove gives +4 attack damage)`; `minecraft:attack_damage = 1.0 (power glove taken off)`. Default `PASS` + `EXIT:0` (every prior leg green in the same run; the PASS line quotes "a carried Power Glove gives nothing while the worn one raises attack damage 1 to 5"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=south,type=single,waterlogged=false] at 43 202 42` + `EXIT:1`. No `e2e-shots` artifact (headless text assertions only - no visual claim). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-49977711113/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.14.log`.

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical, deployed at the port root: **68,755 B**, sha256 `a2f32d603a23a193a8435112172ee625442ebf6d9cba03e2a618464503594aca`; `cargo horizon-mod check` exit 0; `fits --build 7ec3f5b` -> `7ec3f5b  made for`; `verify-sdk-package.py artifacts` -> `1/1 package(s) verified`.


## 0.2.15 — Pocket Piston: attack knockback +0.75 while worn (pocketpiston, 2026-12-17)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Gate.** Scoped goal quoted from the 0.2.14 notes tail `## Next slice`: "the next wearable artifact from the jar's set (the ~39 items still `not ported` in the coverage table) ... each artifact is one item + one pure effect rule on the already-proved worn-slot and `player_tick_post`/`player_inventory_changed` path", with the named candidate "`artifacts:pocket_piston` (`Attributes.ATTACK_KNOCKBACK`, `ModItems.java:482-488`; `ItemConfigs.java:770-778` `attackKnockbackBonus` default 0.75; `/attribute @s minecraft:attack_knockback get` is the read, base 0)". The brief file's older campsite target was already delivered as 0.2.12, so the brief was rewritten to this slice before dispatch. `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-17: `gh pr view 2664 --repo horizon-rust/horizon-mods --json number,title,state,mergedAt,headRefName` -> `{"headRefName":"submit/artifacts-0.2.11","mergedAt":null,"number":2664,"state":"OPEN","title":"Update artifacts 0.2.14"}`; registry `main`'s newest version is 0.2.10 (entry sha `45586c36…`) -> **0.2.15 verified unused** (0.2.11-0.2.14 are records on #2664). Manifest re-cut 0.2.14 -> 0.2.15 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the 26.3 branch `14802e8` (MIT) and the jar.** Pocket Piston: `ModItems.java:482-487` `.equipable(SoundEvents.PISTON_EXTEND).durability(config.durability).damageOnMeleeAttack(config.durability.damagePerAttack).increasesAttribute(Attributes.ATTACK_KNOCKBACK, config.attackKnockbackBonus)`; `ItemConfigs.java:770-778` `attackKnockbackBonus` default `0.75D` (`ValueTypes.ATTRIBUTE_MODIFIER`) and `AttackBasedDurabilityCategory(1500)`; `ArtifactProperties.java:95` `increasesAttribute` is `ADD_VALUE` and :107-121 the modifier id is `<itemName>/<attribute path>` -> `artifacts:pocket_piston/attack_knockback`; tooltip `en_us.json:336` "Increases knockback dealt by the wearer"; item name `:472` "Pocket Piston"; texture `assets/artifacts/textures/item/pocket_piston.png` sha256 `2e2872b6…a07c` (16x16 RGBA, byte-identical between the jar and the 26.3 branch). Jar inventory (13.2.5): `assets/artifacts/models/item/pocket_piston.json`, the item texture, `data/artifacts/loot_table/items/pocket_piston.json`, and the wearable entity layers under `textures/entity/wearable/pocket_piston/` (client renderer; not carried). The 26.3 item definition is a `minecraft:condition` model on the Java property `artifacts:needs_repair` with a `pocket_piston_broken` variant; the port carries the plain model (no wear state exists in the port, deviation 3), so the broken variant is not carried. The durability half (`AttackBasedDurabilityCategory(1500)`, `damageOnMeleeAttack`) is not carried either (deviation 3).

**Design.** `runtime::Artifact::PocketPiston` (so `Loadout` is six slots), `POCKET_PISTON_ATTACK_KNOCKBACK_BONUS_DEFAULT = 0.75`, `ServerConfig::{pocket_piston_enabled, pocket_piston_attack_knockback_bonus}` (parsed, clamped -1024..1024, formatted and round-tripped), one `AttributeEffect` `minecraft:attack_knockback` id `artifacts:pocket_piston/attack_knockback` `AddValue`, the tooltip line, and `generates_as_loot` follows its switch. The glue adds its `ItemKey` to `Ids`, attaches the same `ArtifactPart`, and the existing tick/inventory paths apply it. Content: `assets/artifacts/items/pocket_piston.json`, `models/item/pocket_piston.json`, the upstream texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/pocket_piston.json` (stick template, `max_stack_size` 1, rarity rare, fire-resistant; `max_damage` is not carried without a wear rule).

**TDD.** RED: the test `pocket_piston_adds_attack_knockback` was written first; local `cargo test pocket_piston` -> `EXIT:101` with the designed errors (`E0425` `POCKET_PISTON_ATTACK_KNOCKBACK_BONUS_DEFAULT`, `E0599` `PocketPiston` x2, `E0609` `pocket_piston_attack_knockback_bonus`/`pocket_piston_enabled`). GREEN: the design above; baseline 45 intact, **46 passed** (43 runtime + 3 schema tests), `cargo fmt --check` and `clippy -D warnings` clean.

**Hosted proof.** GitHub Actions run **49982962077** success on `test/github-actions-artifacts` (head `6e0a0d4`), `ROUTE_DECISION backend=github kind=full run=49982962077` ("github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 83%)"). unit `46 passed … EXIT:0`; fmt/clippy `EXIT:0`; native-build `native-7ec3f5b-49dc7c828ad7 built and selected for its instance` `EXIT:0`. Exact e2e lines: `minecraft:attack_knockback = 0.0 (baseline)`; `minecraft:attack_knockback = 0.0 (merely carried: no bonus)`; `carried: attack_knockback 0.0 (the inventory is not a worn slot)`; `minecraft:attack_knockback = 0.75 (worn: the pocket piston gives +0.75 attack knockback)`; `minecraft:attack_knockback = 0.0 (pocket piston taken off)`. Default `PASS` + `EXIT:0` (every prior leg green in the same run; the PASS line quotes "a carried Pocket Piston gives nothing while the worn one raises attack knockback 0 to 0.75"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=south,type=single,waterlogged=false] at 43 202 42` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the pocket piston's own inversion `(selftest, must fail)` is wired in the same phase shape). No `e2e-shots` artifact (headless text assertions only - no visual claim). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-49982962077/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.15.log` (`check-e2e-logs.py artifacts-e2e --strict` -> `logs=30 ok=30`). Recorded observation: the watch hit a GitHub API rate-limit window (`gh query failed … backing off, not a run failure`) and gave up at 3630 s while the run was still in progress; the completed run was then read with one `gh run view` (both jobs green) and mirrored - an observation delay, not a run failure.

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical, deployed at the port root: **70,685 B**, sha256 `7cacaffa8b8ba9c69de985b22e1a62bc95a465c93133d89daa424610aebcd76c`, version-inside `0.2.15`, pin `7ec3f5b…/e59da90…`; `cargo horizon-mod check` exit 0; `fits --build 7ec3f5b` -> `7ec3f5b  made for`; `verify-sdk-package.py artifacts` -> `1/1 package(s) verified`. The hosted branch carries the author repo's README (gh-slice's subset copies no README), so the delivered package differs from the tested tree only in README text - the recorded 0.2.2 precedent; no behaviour bytes differ.

## 0.2.16 — Steadfast Spikes: knockback resistance +1 while worn (steadfastspikes, 2026-12-17)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Gate.** Scoped goal quoted from the 0.2.15 notes tail `## Next slice`: "the next wearable artifact from the jar's set (the ~39 items still `not ported` in the coverage table) ... each artifact is one item + one pure effect rule on the already-proved worn-slot and `player_tick_post`/`player_inventory_changed` path", with the named candidate "`artifacts:steadfast_spikes` (`Attributes.KNOCKBACK_RESISTANCE`, `ModItems.java:623-627`; `ItemConfigs.java:963-977` `knockbackResistance` default 1.0; `/attribute @s minecraft:knockback_resistance get` is the read, base 0)". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-17: `gh pr view 2664 --repo horizon-rust/horizon-mods --json number,title,state,mergedAt,headRefName` -> `{"headRefName":"submit/artifacts-0.2.11","mergedAt":null,"number":2664,"state":"OPEN","title":"Update artifacts 0.2.15"}`; registry `main`'s newest version is 0.2.10 (entry sha `45586c36…`) -> **0.2.16 verified unused** (0.2.11-0.2.15 are records on #2664). Manifest re-cut 0.2.15 -> 0.2.16 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the 26.3 branch `14802e8` (MIT) and the jar.** Steadfast Spikes: `ModItems.java:622-627` `.equipable().durability(config.durability).increasesAttribute(Attributes.KNOCKBACK_RESISTANCE, config.knockbackResistance).increasesAttribute(ModAttributes.SLIP_RESISTANCE, config.slipperinessReduction).damageOnHurt(config.durability.damageWhenAttacked, ModTags.IS_MELEE)`; `ItemConfigs.java:963-977` `knockbackResistance` default `1.00D` (`ValueTypes.ATTRIBUTE_MODIFIER`, syncToClients), `slipperinessReduction` default `1.00D` and the inner `Durability` `super(1800)` with `damageWhenAttacked` 1; `ArtifactProperties.java:95` `increasesAttribute` is `ADD_VALUE` and :113-121 the modifier id is `<itemName>/<attribute path>` -> `artifacts:steadfast_spikes/knockback_resistance`. `ModAttributes.java:30` registers the mod's own `slip_resistance` (consumed by `ArtifactHooks.getModifiedFriction`, :273-280, for ice): the pin has **no attribute registrar** (`register_attribute` has no hit in the SDK), so it is **not carried** and recorded. Tooltip `en_us.json:346` "Grants immunity to knockback"; item name `:480` "Steadfast Spikes"; texture `assets/artifacts/textures/item/steadfast_spikes.png` sha256 `47feb709ce67c79bedb1bef874be0890eb0017cd515842e12d07a2744b8aa79c` (16x16 RGBA, byte-identical between the jar and the 26.3 branch). Jar inventory (13.2.5): `assets/artifacts/models/item/steadfast_spikes.json`, the item texture, `data/artifacts/loot_table/items/steadfast_spikes.json` (`config_value` `steadfast_spikes.generateAsLoot`) and the wearable entity layers under `textures/entity/wearable/steadfast_spikes/` (client renderer; not carried). The 26.3 item definition is a `minecraft:condition` model on the Java property `artifacts:needs_repair` with a `steadfast_spikes_broken` variant; the port carries the plain model and no `max_damage` (no wear state exists, deviation 3), so the broken variant and the hurt wear are not carried.

**Design.** `runtime::Artifact::SteadfastSpikes` (so `Loadout` is seven slots), `STEADFAST_SPIKES_KNOCKBACK_RESISTANCE_DEFAULT = 1.0`, `ServerConfig::{steadfast_spikes_enabled, steadfast_spikes_knockback_resistance}` (parsed, clamped -1024..1024, formatted and round-tripped), one `AttributeEffect` `minecraft:knockback_resistance` id `artifacts:steadfast_spikes/knockback_resistance` `AddValue`, the tooltip line, and `generates_as_loot` follows its switch. The glue adds its `ItemKey` to `Ids`, attaches the same `ArtifactPart`, and the existing tick/inventory paths apply it. Content: `assets/artifacts/items/steadfast_spikes.json`, `models/item/steadfast_spikes.json`, the upstream texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/steadfast_spikes.json` (stick template, `max_stack_size` 1, rarity rare, fire-resistant).

**TDD.** RED: the test `steadfast_spikes_adds_knockback_resistance` (and the e2e phase/config lines) were written first; local `cargo test steadfast_spikes` -> `EXIT:101` with the designed errors, then hosted RED run **49997962192** (push at head `518e7a9`): fmt `EXIT:0`; unit `EXIT:101` with exactly the five designed errors (E0425 `STEADFAST_SPIKES_KNOCKBACK_RESISTANCE_DEFAULT`; E0599 `SteadfastSpikes` x2; E0609 `steadfast_spikes_knockback_resistance`/`steadfast_spikes_enabled`); the e2e job on that tree passed the previous scenario (`EXIT:0`) because no behaviour had landed yet (recorded: the red is the ladder's unit step). GREEN: the design above; baseline 46 intact, **47 passed** (44 runtime + 3 schema tests), `cargo fmt --check` and `clippy -D warnings` clean.

**Hosted proof.** GitHub Actions run **50006790783** success on `test/github-actions-artifacts` (head `ce4d60b`), `ROUTE_DECISION backend=github kind=full` ("github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 86%)", printed at the dispatch attempt; the run itself is the push-triggered twin). unit `47 passed … EXIT:0`; fmt/clippy `EXIT:0`; native-build `native-7ec3f5b-27368d0adb69 built and selected for its instance` `EXIT:0`. Exact e2e lines: `minecraft:knockback_resistance = 0.0 (baseline)`; `minecraft:knockback_resistance = 0.0 (merely carried: no bonus)`; `carried: knockback_resistance 0.0 (the inventory is not a worn slot)`; `minecraft:knockback_resistance = 1.0 (worn: the steadfast spikes give +1 knockback resistance)`; `minecraft:knockback_resistance = 0.0 (steadfast spikes taken off)`. Default `PASS` + `EXIT:0` (every prior leg green in the same run; the PASS line quotes "a carried Steadfast Spikes gives nothing while the worn one raises knockback resistance 0 to 1"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=west,type=single,waterlogged=false] at 46	202	45` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the steadfast phase carries its own `(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact (headless text assertions only - no visual claim). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50006790783/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.16.log` (`check-e2e-logs.py artifacts-e2e --strict` -> `logs=32 ok=32`).

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical, deployed at the port root: **72,658 B**, sha256 `c8a33df846837c5d18848dd43a747354f80aad9c29083e80530fe51bd3429702`, version-inside `0.2.16`, pin `7ec3f5b…/e59da90…`; `cargo horizon-mod check` exit 0; `fits --build 7ec3f5b` -> `7ec3f5b  made for`; `verify-sdk-package.py artifacts` -> `1/1 package(s) verified`. The hosted branch carries the author repo's README (gh-slice's subset copies no README), so the delivered package differs from the tested tree only in README text - the recorded 0.2.2 precedent; no behaviour bytes differ.

## 0.2.17 — Digging Claws: block break speed +30% while worn (diggingclaws, 2026-12-17)

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.17.log`. Scoped goal quoted from the
0.2.16 notes tail `## Next slice`: "the next wearable artifact from the jar's set (the remaining ~39
artifacts still `not ported` in the coverage table ...) ... each artifact is one item + one pure
effect rule on the already-proved worn-slot and `player_tick_post`/`player_inventory_changed` path",
with the named candidate "`artifacts:digging_claws` (`Attributes.BLOCK_BREAK_SPEED` via
`modifiesAttributeBase`, `:454-459`)". `licence-gate.py artifacts` exit 0 ("artifacts: MIT
status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS
on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3
("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-17:
`gh pr view 2664 --repo horizon-rust/horizon-mods --json number,title,state,mergedAt,headRefName` ->
`{"headRefName":"submit/artifacts-0.2.11","mergedAt":null,"number":2664,"state":"OPEN","title":"Update artifacts 0.2.16"}`;
registry `main`'s entry (sha `45586c36…`) newest version is 0.2.10 -> **0.2.17 verified unused**
(0 occurrences in the entry; 0.2.11-0.2.16 are records on #2664). Manifest re-cut 0.2.16 -> 0.2.17
(`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the 26.3 branch `14802e8` (MIT) and the jar.** Digging Claws:
`ModItems.java:452-460` `.equipable(SoundEvents.ARMOR_EQUIP_NETHERITE).durability(config.durability)
.damageOnOreMined(config.durability.damagePerOreMined).damageOnBlockMined(config.durability.damagePerBlockMined)
.modifiesAttributeBase(Attributes.BLOCK_BREAK_SPEED, config.blockBreakSpeedBonus)
.component(ModDataComponents.TOOL_TIER_UPGRADE.get(), new ToolTierUpgrade(config.toolTier,
config.durability.damagePerBlockHarvested))`; `ItemConfigs.java:369-404` `blockBreakSpeedBonus`
default `0.30D` (`ValueTypes.ATTRIBUTE_MODIFIER`, syncToClients), `toolTier` default `STONE`, the
inner `Durability` `super(500)` with `damagePerBlockMined` 0, `damagePerBlockHarvested` 1,
`damagePerOreMined` 0; `ArtifactProperties.java:99-101` `modifiesAttributeBase` is
`ADD_MULTIPLIED_BASE`, and :107-121 the modifier id is `<itemName>/<attribute path>` ->
`artifacts:digging_claws/block_break_speed`. Tooltip `en_us.json:338` "Increases the wearer's mining
speed"; item name `:453` "Digging Claws"; texture
`assets/artifacts/textures/item/digging_claws.png` sha256
`64b5c0eebf85cf052760287f1be31346ddf3e5cdacf1c3087c2f0c4e3a2712b2` on the 26.3 branch (the
1.21.1 jar's copy differs, `9615ae16…`; the 26.3 bytes are carried, matching the game version).
Jar inventory (13.2.5): `assets/artifacts/models/item/digging_claws.json`, the item texture,
`data/artifacts/loot_table/items/digging_claws.json` (`config_value`
`digging_claws.generateAsLoot`) and `data/artifacts/tags/block/mineable/digging_claws.json` (the
tool-tier upgrade's block set, not carried because that component is not), plus the wearable
entity layers under `textures/entity/wearable/digging_claws/` (client renderer; not carried). The
26.3 item definition is a `minecraft:condition` on the Java property `artifacts:needs_repair` with a
`digging_claws_broken` variant; the port carries the plain model (no wear state exists, deviation 3).

**Design.** `runtime::Artifact::DiggingClaws` (so `Loadout` is eight slots),
`DIGGING_CLAWS_BLOCK_BREAK_SPEED_BONUS_DEFAULT = 0.30`, `ServerConfig::{digging_claws_enabled,
digging_claws_block_break_speed_bonus}` (parsed, clamped -1024..1024, formatted and round-tripped),
one `AttributeEffect` `minecraft:block_break_speed` id `artifacts:digging_claws/block_break_speed`
`AddMultipliedBase`, the tooltip line, and `generates_as_loot` follows its switch. The glue adds its
`ItemKey` to `Ids`, attaches the same `ArtifactPart`, and the existing tick/inventory paths apply it.
Content: `assets/artifacts/items/digging_claws.json`, `models/item/digging_claws.json`, the upstream
texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/digging_claws.json`
(stick template, `max_stack_size` 1, rarity rare, fire-resistant; `max_damage` is not carried
without a wear rule).

**TDD.** RED hosted run **50023286037** (push at head `e981f7f`): fmt `EXIT:0`; unit `EXIT:101`
with exactly the designed errors (9: `E0425` `DIGGING_CLAWS_BLOCK_BREAK_SPEED_BONUS_DEFAULT` ×1,
`E0599` `DiggingClaws` ×4, `E0609` `digging_claws_block_break_speed_bonus`/`digging_claws_enabled`
×4); e2e `EXIT:1` at `FAIL: the content mod did not provide artifacts:digging_claws` (the in-game
red against the previous package). An intermediate run **50016880963** failed first at
`cargo fmt --check` on the new test asserts (rustfmt form applied, no behaviour change). GREEN: the
design above; baseline 47 intact, **48 passed** (45 runtime + 3 schema tests); local `cargo fmt
--check` exit 0 and `cargo clippy --all-targets -- -D warnings` 0 warnings.

**Hosted proof.** GitHub Actions run **50035318638** success on `test/github-actions-artifacts`
(head `a4f7cd8`), `ROUTE_DECISION backend=github kind=full run=50035318638` ("github primary
(pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 93%)"). unit
`48 passed … EXIT:0`; fmt/clippy `EXIT:0`; native-build
`native-7ec3f5b-ce12816625db built and selected for its instance` `EXIT:0`. Exact e2e lines:
`minecraft:block_break_speed = 1.0 (baseline)`; `minecraft:block_break_speed = 1.0 (merely
carried: no bonus)`; `carried: block_break_speed 1.0 (the inventory is not a worn slot)`;
`minecraft:block_break_speed = 1.3 (worn: the digging claws give +30% block break speed)`;
`minecraft:block_break_speed = 1.0 (digging claws taken off)`. Default `PASS` + `EXIT:0` (the PASS
line quotes "a carried Digging Claws gives nothing while the worn one raises block break speed 1
to 1.3"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must
fail): observed minecraft:chest[facing=south,type=single,waterlogged=false] at 44	202	42` +
`EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the digging claws
phase carries its own `(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact
(headless text assertions only - no visual claim). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-50035318638/`; legs copied to
`ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.17.log`
(`check-e2e-logs.py artifacts-e2e --strict` -> `logs=34 ok=34`).

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical, deployed at
the port root: **74,572 B**, sha256
`fb7e7a91f1a1cc53b0af364213cb562099cdb43f7556fc56fb1c2afc9a37dd9f`, version-inside `0.2.17`, pin
`7ec3f5b…/e59da90…`; `cargo horizon-mod check` exit 0; `fits --build 7ec3f5b` -> `7ec3f5b  made
for`; `verify-sdk-package.py artifacts` -> `1/1 package(s) verified`. The hosted branch carries the
author repo's README (gh-slice's subset copies no README), so the delivered package differs from the
tested tree only in README text - the recorded 0.2.2 precedent; no behaviour bytes differ.

## 0.2.18 — Cloud in a Bottle: safe fall distance +3 while worn (cloudinabottle, 2026-12-17)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.18.log`. Scoped goal quoted from the
0.2.17 notes tail `## Next slice`: "the next wearable artifact from the jar's set (the remaining ~38
artifacts still `not ported` in the coverage table ...) ... each artifact is one item + one pure
effect rule on the already-proved worn-slot and `player_tick_post`/`player_inventory_changed` path",
with the named candidate "`artifacts:cloud_in_a_bottle` (`Attributes.SAFE_FALL_DISTANCE`,
`ModItems.java:350-361` `increasesAttribute` = ADD_VALUE, `ItemConfigs.java:277-279` default +3 -> base
3 becomes 6; its double-jump component is a separate behaviour)". `licence-gate.py artifacts` exit 0
("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts:
registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py
artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state
re-checked 2026-12-17: `gh pr view 2664 --repo horizon-rust/horizon-mods --json
number,title,state,mergedAt,headRefName` -> `{"headRefName":"submit/artifacts-0.2.11",
"mergedAt":null,"number":2664,"state":"OPEN","title":"Update artifacts 0.2.17"}`; registry `main`'s
entry (sha `45586c36…`) newest version is 0.2.10 -> **0.2.18 verified unused** (0.2.11-0.2.17 are
records on #2664). Manifest re-cut 0.2.17 -> 0.2.18 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the 26.3 branch `14802e8` (MIT) and the jar.** Cloud in a Bottle:
`ModItems.java:350-362` `.equipable(SoundEvents.BOTTLE_FILL_DRAGONBREATH).durability(config.durability)
.component(ModDataComponents.DOUBLE_JUMP.get(), new DoubleJump(...))
.increasesAttribute(Attributes.SAFE_FALL_DISTANCE, config.safeFallDistanceBonus)`;
`ItemConfigs.java:261-304` `safeFallDistanceBonus` default `3D` (`ValueTypes.ATTRIBUTE_MODIFIER`,
syncToClients), `enabled` true, `fallDamageMultiplier` 0, sprint-jump velocities 0.25, inner
`Durability` `super(120)` with `damagePerDoubleJump` 1; `ArtifactProperties.java:95-97`
`increasesAttribute` is `ADD_VALUE`, and :107-121 the modifier id is `<itemName>/<attribute path>` ->
`artifacts:cloud_in_a_bottle/safe_fall_distance`. Tooltip
`artifacts.tooltip.ability.attribute_modifiers.safe_fall_distance` (en_us:351) "Increases the wearer's
maximum safe fall distance"; item name `:449` "Cloud in a Bottle"; texture
`assets/artifacts/textures/item/cloud_in_a_bottle.png` sha256
`877423600cd193e5b56192093b208b57884c0b9db2bd8094ea7ff8240829e605` on the 26.3 branch (16x16,
4-bit colormap). Jar inventory (13.2.5): `assets/artifacts/models/item/cloud_in_a_bottle.json`, the
item texture, `data/artifacts/loot_table/items/cloud_in_a_bottle.json` (the 13.2.5 table's
config_value is `cloud_in_a_bottle.generateAsLoot`; the 26.3 generated table uses
`items.cloud_in_a_bottle.generateAsLoot`, the spelling `generates_as_loot` parses; the item table is
not carried, as for 0.2.13-0.2.17), `data/artifacts/tags/item/repairs_cloud_in_a_bottle.json`
(`minecraft:phantom_membrane`; repair is not a carried behaviour) and the wearable entity layer
`textures/entity/wearable/cloud_in_a_bottle.png` (client renderer; not carried). The 26.3 item
definition is a `minecraft:condition` on the Java property `artifacts:needs_repair` with a
`cloud_in_a_bottle_broken` variant; the port carries the plain model (no wear state exists,
deviation 3).

**Design.** `runtime::Artifact::CloudInABottle` (so `Loadout` is nine slots),
`CLOUD_IN_A_BOTTLE_SAFE_FALL_DISTANCE_BONUS_DEFAULT = 3.0`, `ServerConfig::{cloud_in_a_bottle_enabled,
cloud_in_a_bottle_safe_fall_distance_bonus}` (parsed, clamped -1024..1024, formatted and
round-tripped), one `AttributeEffect` `minecraft:safe_fall_distance` id
`artifacts:cloud_in_a_bottle/safe_fall_distance` `AddValue`, the tooltip line, and
`generates_as_loot` follows its switch. Unlike the previous eight, its attribute is **shared** with
the Bunny Hoppers' +10, so the unit test selects the effect by modifier id (the attribute-name
lookup would read the hoppers' row). The glue adds its `ItemKey` to `Ids`, attaches the same
`ArtifactPart`, and the existing tick/inventory paths apply it. Content:
`assets/artifacts/items/cloud_in_a_bottle.json`, `models/item/cloud_in_a_bottle.json`, the upstream
texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/cloud_in_a_bottle.json`
(stick template, `max_stack_size` 1, rarity rare, fire-resistant; `max_damage` is not carried without
a wear rule).

**TDD.** RED hosted run **50041829710** (push at head `dae05f5`): fmt `EXIT:0`; unit `EXIT:101`
with exactly the designed errors (5: `E0425` `CLOUD_IN_A_BOTTLE_SAFE_FALL_DISTANCE_BONUS_DEFAULT`,
`E0599` `CloudInABottle` ×2, `E0609` `cloud_in_a_bottle_safe_fall_distance_bonus`/
`cloud_in_a_bottle_enabled`); e2e `EXIT:1` at `FAIL: the content mod did not provide
artifacts:cloud_in_a_bottle` (the in-game red against the previous package). The same red was
watched locally (5 errors) before the push. GREEN: the design above; baseline 48 intact, **49
passed** (46 runtime + 3 schema tests); `cargo fmt --check` exit 0 and `cargo clippy --all-targets
-- -D warnings` 0 warnings. One intermediate green-candidate failure recorded: the first version of
the new test looked the effect up by attribute name and asserted `present` on the hoppers' row; it
was rewritten to select by modifier id (the fix above), no product change.

**Hosted proof.** GitHub Actions run **50043679206** success on `test/github-actions-artifacts`
(head `9968594`), `ROUTE_DECISION backend=github kind=full` with
`ROUTE_RATIONALE=GH queued: active 61 >= limit 20; Cloudflare ineligible (platform boundary: cannot
run cargo ladder/Minecraft e2e), unavailable (CLOUDFLARE_API_TOKEN unset); CircleCI token
invalid/suspended` (the route was recorded read-only; the run itself is the push-triggered one and
was queued under GitHub's 20-job free-tier cap for ~1 h). unit `49 passed … EXIT:0`; fmt/clippy
`EXIT:0`; native-build `EXIT:0`. Exact e2e lines: `minecraft:safe_fall_distance = 3.0 (merely
carried: no bonus)`; `carried: safe_fall_distance 3.0 (the inventory is not a worn slot)`;
`minecraft:safe_fall_distance = 6.0 (worn: the cloud in a bottle gives +3 safe fall distance)`;
`minecraft:safe_fall_distance = 3.0 (cloud in a bottle taken off)`. Default `PASS` + `EXIT:0` (the
PASS line quotes "a carried Cloud in a Bottle gives nothing while the worn one raises safe fall
distance 3 to 6"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent
(selftest, must fail): observed minecraft:chest[facing=west,type=single,waterlogged=false] at 46	202	45`
+ `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the cloud phase
carries its own `(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact
(headless text assertions only - no visual claim) and no `hmod-package` artifact
(`BUILD_PACKAGE_IF_MISSING` is false for this harness: `tools/e2e.sh` does not require a root
`.hmod`). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50043679206/`;
legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.18.log`
(`check-e2e-logs.py artifacts-e2e --strict` -> `logs=36 ok=36`).

**API window (recorded observation).** `prepare` pushed the RED branch at 11:22Z, but `dispatch`
could not resolve it: HTTP 403 rate limit on 11:25 and again after a 60 s backoff at 11:27, and
`gh run list` 403'd at 11:33 (`gh api rate_limit` meanwhile showed core remaining, so the refusal
was a secondary/burst limit under the campaign's parallel load). The push-triggered run ran anyway;
it was located through one anonymous public-API read at 11:34Z and mirrored when the token window
reopened (~12:0xZ). A 403 observation delay, not a run failure.

**Package duty.** `rm -f Cargo.lock && cargo horizon-mod build` twice, byte-identical (the second
build compared with `cmp`), deployed at the port root: **76,707 B**, sha256
`554a9613cacd004145359ac2e41e75a7892bd20499fe2333a43093873306c9a0`, 75 entries, version-inside
`0.2.18`, pin `7ec3f5b…/e59da90…`; `cargo horizon-mod check artifacts.hmod` exit 0;
`fits --build 7ec3f5b` -> `7ec3f5b  made for`; `verify-sdk-package.py artifacts` -> 1/1. The local
runs happened before the owner's 2026-12-17 hosted-only ruling reached this session; the hosted run
above is the acceptance evidence and the package is the same tree's bytes (the hosted branch
excludes README/notes, the recorded 0.2.2 precedent - no behaviour bytes differ).

## 0.2.19 — Charm of Shrinking: scale -50% while worn (charmofshrinking, 2026-12-17)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.19.log`. Scoped goal quoted from the
0.2.18 notes tail `## Next slice`: "the next wearable artifact from the jar's set (the remaining ~37
artifacts still `not ported` in the coverage table ...) ... each artifact is one item + one pure
effect rule on the already-proved worn-slot and `player_tick_post`/`player_inventory_changed` path",
with the named candidate "`artifacts:charm_of_shrinking` (`Attributes.SCALE` via
`modifiesAttributeTotal`, `ModItems.java:340-348`, `ItemConfigs.java:194-208` default -0.50 -> base 1
becomes 0.5 - needs `AttributeOperation::AddMultipliedTotal`, which the pin has, added to the port's
`Operation` enum)". `licence-gate.py artifacts` exit 0 ("artifacts: MIT status=ported ->
dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main
(status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already
ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-17: `gh pr view
2664 --repo horizon-rust/horizon-mods --json number,title,state,mergedAt,headRefName` ->
`{"headRefName":"submit/artifacts-0.2.11","mergedAt":null,"number":2664,"state":"OPEN","title":"Update
artifacts 0.2.18"}`; registry `main`'s entry newest version is 0.2.10 (sha `798882fa…`) -> **0.2.19
verified unused** (0 records; 0.2.11-0.2.18 are records on #2664). Manifest re-cut 0.2.18 -> 0.2.19
(`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT) and the jar.** Charm of Shrinking:
`ModItems.java:340-348` `.equipable().durability(config.durability)
.damageOverTime(config.durability.damagePerSecondActive, EntityCondition.ALWAYS)
.toggleKey(ToggleIdentifier.CHARM_OF_SHRINKING)
.modifiesAttributeTotal(Attributes.SCALE, config.scaleModifier)`; `ItemConfigs.java:194-208`
`CharmOfShrinking.scaleModifier` default `-0.50` (`ValueTypes.ATTRIBUTE_MODIFIER`, syncToClients) and
the inner `ToggleBasedDurabilityCategory(1800, 0.1)`; `ArtifactProperties.java:103-104`
`modifiesAttributeTotal` is `ADD_MULTIPLIED_TOTAL` and :107-121 the modifier id is
`<itemName>/<attribute path>` -> `artifacts:charm_of_shrinking/scale`. Tooltip
`artifacts.tooltip.ability.attribute_modifiers.scale` (en_us.json:352) "Shrinks the wearer"; item
name `:446` "Charm of Shrinking"; texture `assets/artifacts/textures/item/charm_of_shrinking.png`
sha256 `cb7178e6a29cec8f576a405b773b21243937fa66161efe1a2d8123559f6a2beb` (16x16 RGBA,
byte-identical between the jar and the 26.3 branch). Jar inventory (13.2.5):
`assets/artifacts/models/item/charm_of_shrinking.json`, the item texture,
`data/artifacts/loot_table/items/charm_of_shrinking.json` (`config_value`
`charm_of_shrinking.generateAsLoot`; the 26.3 generated table uses
`items.charm_of_shrinking.generateAsLoot`, the spelling `generates_as_loot` parses; the item table is
not carried, as for 0.2.13-0.2.18) and the wearable entity layer
`textures/entity/wearable/charm_of_shrinking.png` (client renderer; not carried). The 26.3 item
definition is a `minecraft:condition` on the Java property `artifacts:needs_repair` with a
`charm_of_shrinking_broken` variant; the port carries the plain model (no wear state exists,
deviation 3), so the broken variant, the toggle key and the toggle-based wear are not carried.

**Design.** `runtime::Artifact::CharmOfShrinking` (so `Loadout` is ten slots),
`CHARM_OF_SHRINKING_SCALE_MODIFIER_DEFAULT = -0.50`, `ServerConfig::{charm_of_shrinking_enabled,
charm_of_shrinking_scale_modifier}` (parsed, clamped -1024..1024, formatted and round-tripped), the
third `Operation` variant `AddMultipliedTotal` (`as_str` "add_multiplied_total", mapped in the glue
to the pin's `AttributeOperation::AddMultipliedTotal`,
`horizon-mod-vocab/src/entity/types.rs:220-232`), one `AttributeEffect` `minecraft:scale` id
`artifacts:charm_of_shrinking/scale` `AddMultipliedTotal`, the tooltip line, and `generates_as_loot`
follows its switch. The glue adds its `ItemKey` to `Ids`, attaches the same `ArtifactPart`, and the
existing tick/inventory paths apply it. Content: `assets/artifacts/items/charm_of_shrinking.json`,
`models/item/charm_of_shrinking.json`, the upstream texture, the lang line, the creative-tab entry
and `data/artifacts/horizon/item/charm_of_shrinking.json` (stick template, `max_stack_size` 1,
rarity rare, fire-resistant; `max_damage` is not carried without a wear rule).

**TDD (hosted, red first).** RED hosted run **50066524526** (head `fadab2e`): fmt `EXIT:0`; unit
`EXIT:101` with exactly the designed errors (7: `E0425` `CHARM_OF_SHRINKING_SCALE_MODIFIER_DEFAULT`;
`E0599` `CharmOfShrinking` ×2; `E0599` `AddMultipliedTotal` ×2; `E0609`
`charm_of_shrinking_scale_modifier`/`charm_of_shrinking_enabled`); e2e `EXIT:1` at `FAIL: the
content mod did not provide artifacts:charm_of_shrinking` (the in-game red against the previous
package). An intermediate run **50060551946** failed first at `cargo fmt --check` on the new test
asserts (rustfmt form applied, no behaviour change). GREEN: the design above; baseline 48 intact,
**50 passed** (47 runtime + 3 schema tests); hosted fmt/clippy `EXIT:0`. The first green candidate
**50068285846** failed only two pre-existing invariant tests that count the artifact set
(`an_empty_loadout_removes_every_modifier` expected 10 effects, now 11; `disabled_artifacts_are_absent`
did not disable the new switch) while its e2e already PASSed on those bytes; both invariants were
extended to the tenth artifact and re-run.

**Hosted proof.** GitHub Actions run **50070589164** success on `test/github-actions-artifacts`
(head `cdc078e`), on GitHub-hosted `ubuntu-24.04` (push-triggered; the recorded dispatch-time
`ROUTE_DECISION` was `backend=github kind=full runner_label=ubuntu-24.04` with rationale "github
primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 Sengi, 4 Groundbox, 5 CircleCI; GH
active 19/20, GH core 88%)"). unit `50 passed … EXIT:0`; fmt/clippy `EXIT:0`; native-build
`EXIT:0`. Exact e2e lines: `minecraft:scale = 1.0 (baseline)`; `minecraft:scale = 1.0 (merely
carried: no bonus)`; `carried: scale 1.0 (the inventory is not a worn slot)`; `minecraft:scale = 0.5
(worn: the charm of shrinking halves the wearer's scale)`; `minecraft:scale = 1.0 (charm of
shrinking taken off)`. Default `PASS` + `EXIT:0` (the PASS line quotes "a carried Charm of Shrinking
gives nothing while the worn one shrinks the wearer's scale 1 to 0.5"). Inverted SELFTEST:
`FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed
minecraft:chest[facing=east,type=single,waterlogged=false] at 42	202	45` + `EXIT:1` (the run exits at
the first inversion, as every SELFTEST run does; the charm phase carries its own
`(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact (headless text
assertions only - no visual claim). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-50070589164/`; legs copied to
`ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.19.log`
(`check-e2e-logs.py artifacts-e2e --strict` -> `logs=38 ok=38`).

**Package duty (hosted).** The workflow built the artifact two times: `BUILD1_SHA256 =
BUILD2_SHA256 = eafb1fe93f671b3413c585bddf1c48608d6a1adf5d380c16999d394aa3f2fffd`,
`BUILD_CMP=identical`, **78,094 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`;
`package-fits.log` `7ec3f5b  made for` `EXIT:0`; `gh-slice.sh mirror` verified it against
`package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod`
(`package-deployed.txt`, `HOSTED_MANIFEST_SHA256` equal). `verify-sdk-package.py artifacts`:
every row ok (hosted provenance/sha/size, runtime byte-identical `27ff1692…`, R9, 50 tests, 0
clippy warnings, check, fits, skills) except `package matches the tree` -> `differs: README.md`:
the hosted branch carries the author repo `main`'s older README (the `prepare` subset copies no
README), a tool-level limitation the port cannot fix (the author README is the publish-time
`repo-docs.py` job; `main` is untouchable by a slice) - the recorded class from `accelerateddecay`,
`techreborn`, `transfer_labels` and `little_big_redstone`. Proposed fix: add README to the
`prepare` subset, or refresh `main`'s README in the publish flow.

## 0.2.20 — Charm of Sinking: oxygen bonus +1.5 while worn (charmofsinking, 2026-12-17)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-4vcpu-ubuntu-2404); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.20.log`. Scoped goal quoted from the
0.2.19 notes tail `## Next slice`: "the next wearable artifact from the jar's set (the remaining ~36
artifacts still `not ported` in the coverage table ...) ... each artifact is one item + one pure
effect rule on the already-proved worn-slot and `player_tick_post`/`player_inventory_changed` path",
with the gate's own rule "re-derives the jar's artifact list at its gate and picks the cleanest
single-attribute read; no candidate is named here from memory". `licence-gate.py artifacts` exit 0
("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts:
registry -> OURS on main (status=ported): publish an Update, never an Add");
`precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice).
Merge state re-checked 2026-12-17: `gh pr view 2664 --repo horizon-rust/horizon-mods --json
number,title,state,mergedAt,headRefName` -> `{"headRefName":"submit/artifacts-0.2.11",
"mergedAt":null,"number":2664,"state":"OPEN","title":"Update artifacts 0.2.19"}`; registry `main`'s
entry newest version is 0.2.10 -> **0.2.20 verified unused** (0 occurrences; 0.2.11-0.2.19 are
records on #2664). Manifest re-cut 0.2.19 -> 0.2.20 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** The jar's 54 item
models are 10 ported wearables + 2 ported foods + the umbrella's five variants (one item) + the
non-artifact spawn egg + 36 remaining artifacts; the 26.3 `ModItems.java` attribute census over
those 36 leaves exactly one vanilla-attribute worn effect: Charm of Sinking
`ModItems.java:321-338` `.addAttributeModifier(Attributes.OXYGEN_BONUS, config.oxygenBonus,
AttributeModifier.Operation.ADD_VALUE, config.enabled, true)` (every other remaining call names
`ModAttributes.*`, which the pin cannot register, or is a non-attribute behaviour).
`ItemConfigs.java:222-224` `oxygenBonus` default `1.5` (`ValueTypes.ATTRIBUTE_MODIFIER`,
syncToClients), `enabled` true (:212), `underwaterFallDamage` false (:217); the same item also
carries sinking, underwater fall immunity, a toggle key and underwater wear (:226-235), none
carried (deviation 3). The modifier id is `<itemName>/<attribute path>` ->
`artifacts:charm_of_sinking/oxygen_bonus` (`ArtifactProperties.java:107-121`). Tooltip
`artifacts.tooltip.ability.attribute_modifiers.generic.oxygen_bonus` (jar en_us:290) "Increases the
time the wearer can stay underwater"; item name `:390` "Charm of Sinking"; texture
`assets/artifacts/textures/item/charm_of_sinking.png` sha256
`7a470f1ffdcfb9d7caadc047ea83ead326caa0df4006931fd35cd8048dbfc224` (identical in the jar and the
26.3 branch). Jar inventory (13.2.5): `assets/artifacts/models/item/charm_of_sinking.json`, the item
texture, `data/artifacts/loot_table/items/charm_of_sinking.json` (`config_value`
`charm_of_sinking.generateAsLoot`; the item table is not carried, as for 0.2.13-0.2.19) and the
wearable entity layer `textures/entity/wearable/charm_of_sinking.png` (client renderer; not
carried). The 26.3 item definition is a `minecraft:condition` on the Java property
`artifacts:needs_repair` with a `charm_of_sinking_broken` variant; the port carries the plain model
(no wear state exists, deviation 3). Pin surfaces per part: `minecraft:oxygen_bonus` exists with
base 0.0, max 1024.0, syncable (`horizon-client/src/living_attributes.rs`, the `decreaseAirSupply`
read), `AttributeOperation::AddValue` is carried, and `LivingRef::replace_attribute_modifier` is the
same write path the previous ten artifacts proved. Both PRESENT.

**Design.** `runtime::Artifact::CharmOfSinking` (so `Loadout` is eleven slots),
`CHARM_OF_SINKING_OXYGEN_BONUS_DEFAULT = 1.5`, `ServerConfig::{charm_of_sinking_enabled,
charm_of_sinking_oxygen_bonus}` (parsed, clamped -1024..1024, formatted and round-tripped), one
`AttributeEffect` `minecraft:oxygen_bonus` id `artifacts:charm_of_sinking/oxygen_bonus` `AddValue`,
the tooltip line, and `generates_as_loot` follows its switch. The glue adds its `ItemKey` to `Ids`,
attaches the same `ArtifactPart`, and the existing tick/inventory paths apply it. Content:
`assets/artifacts/items/charm_of_sinking.json`, `models/item/charm_of_sinking.json`, the upstream
texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/charm_of_sinking.json`
(stick template, `max_stack_size` 1, rarity rare, fire-resistant; `max_damage` is not carried without
a wear rule).

**TDD (hosted, red first).** RED hosted run **50086920569** (head `8c28a2b`): fmt `EXIT:0`; unit
`EXIT:101` with exactly the designed errors (5: `E0425` `CHARM_OF_SINKING_OXYGEN_BONUS_DEFAULT`;
`E0599` `CharmOfSinking` x2; `E0609` `charm_of_sinking_oxygen_bonus`/`charm_of_sinking_enabled`);
e2e `EXIT:1` at `FAIL: the content mod did not provide artifacts:charm_of_sinking` (the in-game red
against the previous package). GREEN: the design above; baseline 50 intact, **51 passed** (48
runtime + 3 schema tests); hosted fmt/clippy `EXIT:0`.

**Hosted proof.** GitHub Actions run **50088614270** success on `test/github-actions-artifacts`
(head `8a7f2dd`), `ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-4vcpu-ubuntu-2404`
(rationale: pipeline order GH -> Cloudflare -> Sengi -> Groundbox -> BuildPulse -> CircleCI; GH active
37 >= 20, Cloudflare ineligible for slice kinds, Sengi third at capacity 10/8 -> Groundbox fourth
1/4). unit `51 passed ... EXIT:0`; fmt/clippy `EXIT:0`; native-build `EXIT:0`. Exact e2e lines:
`minecraft:oxygen_bonus = 0.0 (baseline)`; `minecraft:oxygen_bonus = 0.0 (merely carried: no bonus)`;
`carried: oxygen_bonus 0.0 (the inventory is not a worn slot)`; `minecraft:oxygen_bonus = 1.5 (worn:
the charm of sinking gives +1.5 oxygen bonus)`; `minecraft:oxygen_bonus = 0.0 (charm of sinking taken
off)`. Default `PASS` + `EXIT:0` (the PASS line quotes "a carried Charm of Sinking gives nothing
while the worn one raises oxygen bonus 0 to 1.5"). Inverted SELFTEST: `FAIL: selftest: the feature
chest is asserted absent (selftest, must fail): observed
minecraft:chest[facing=east,type=single,waterlogged=false] at 42	202	45` + `EXIT:1` (the run exits at
the first inversion, as every SELFTEST run does; the charm of sinking phase carries its own
`(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact (headless text
assertions only - no visual claim). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-50088614270/`; legs copied to
`ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.20.log`
(`check-e2e-logs.py artifacts-e2e --strict` -> `logs=40 ok=40`).

**Package duty (hosted).** The workflow built the artifact two times:
`BUILD1_SHA256 = BUILD2_SHA256 = cd1b64d44e36173767884047d1f6aea587cf19027f763ef31f46c427c91dbb13`,
`BUILD_CMP=identical`, **79,801 B**, pin `7ec3f5b...`; `package-check.log` `EXIT:0`;
`package-fits.log` `7ec3f5b  made for` `EXIT:0`; `gh-slice.sh mirror` verified it against
`package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`).
`verify-sdk-package.py artifacts`: every row ok (hosted provenance/sha/size, runtime byte-identical
`562c636f...`, R9, 51 tests, 0 clippy warnings, check, fits, skills) except `package matches the
tree` -> `differs: README.md`: the hosted branch carries the author repo `main`'s older README (the
`prepare` subset copies no README), a tool-level limitation the port cannot fix (`main` is
untouchable by a slice) - the recorded class from `accelerateddecay`, `techreborn`,
`transfer_labels`, `little_big_redstone` and 0.2.19.

## 0.2.21 — Night Vision Goggles: night vision while worn (nightvision, 2026-12-17)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.21.log`. Scoped goal quoted from the
0.2.20 notes tail `## Next slice`: "the next wearable artifact from the jar's set (the remaining ~35
artifacts still `not ported` in the coverage table …) … each artifact is one item + one pure effect
rule on the already-proved worn-slot and `player_tick_post`/`player_inventory_changed` path", with
the gate's own rule "re-derives the jar's artifact list at its gate and picks the cleanest
single-attribute read; no candidate is named here from memory". `licence-gate.py artifacts` exit 0
("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts:
registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py
artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state
re-checked 2026-12-17: `gh pr view 2664 --repo horizon-rust/horizon-mods --json
number,title,state,mergedAt,headRefName` -> `{"headRefName":"submit/artifacts-0.2.11",
"mergedAt":null,"number":2664,"state":"OPEN","title":"Update artifacts 0.2.20"}`; registry `main`'s
entry newest version is 0.2.10 -> **0.2.21 verified unused** (0 occurrences; 0.2.11-0.2.20 are
records on #2664). Manifest re-cut 0.2.20 -> 0.2.21 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** The jar's 54 item
models are the 12 ported items + the umbrella's six models (one item) + the spawn egg + 35 remaining
items. The 26.3 `ModItems.java` attribute census (`increasesAttribute`, `modifiesAttributeBase`,
`modifiesAttributeTotal`, `addAttributeModifier`) leaves **no remaining vanilla-attribute** call:
every one belongs to an already-ported artifact (bunny_hoppers, feral_claws, shock_pendant,
crystal_heart, power_glove, pocket_piston, steadfast_spikes, digging_claws, cloud_in_a_bottle,
charm_of_shrinking, charm_of_sinking), and every remaining item names `ModAttributes.*` (the pin has
no attribute registrar) or is a non-attribute behaviour. The cleanest remaining single effect with a
ctl readback is therefore a **mob effect**:
`ModItems.java:178-185` `NIGHT_VISION_GOGGLES = register("night_vision_goggles", …) …
.mobEffect(MobEffects.NIGHT_VISION, Value.of(1), Value.of(10), () -> EntityCondition.ALWAYS)`;
`ItemConfigs.java:677-689` `NightVisionGoggles.strength` default `0.15` (a client render tweak) and
`ToggleBasedDurabilityCategory(900, 0.1)`; `MobEffectProvider` (`component/ability/mobeffect/
MobEffectProvider.java:18-77`): level 1 -> amplifier 0, duration 10 s -> `10 * 20 + 19` = 219 ticks,
`spawn_particles` false for equipment effects (`codec(false)`) and `show_icon` true
(`ArtifactProperties.java:119-123`). `EquipmentMobEffect.Ticker.onUnequip` removes the effect only
when the instance matches those parameters and `endsWithin(getDuration(1) * 20 + 19)` (its own
219-tick duration converted a second time -> 4,399). Tooltip `artifacts.tooltip.ability.mob_effects.
night_vision.partial` (en_us:386, strength 0.15 < 0.5) "Allows the wearer to see in the dark
slightly"; item name `:465` "Night Vision Goggles"; texture
`assets/artifacts/textures/item/night_vision_goggles.png` sha256
`16310df524bc27b42eaeef3d3d0e925baf7fc1c9cda2e9ff3afc545cb0eafa4e` (**identical** in the jar and
the 26.3 branch). Jar inventory (13.2.5): `assets/artifacts/models/item/night_vision_goggles.json`,
the item texture, `data/artifacts/loot_table/items/night_vision_goggles.json` (`config_value`; the
item table is not carried, as for 0.2.13-0.2.20) and the wearable entity layers under
`textures/entity/wearable/night_vision_goggles/` (client renderer; not carried). The 26.3 item
definition is a `minecraft:condition` on the Java property `artifacts:needs_repair` with a
`night_vision_goggles_broken` variant; the port carries the plain model (no wear state exists,
deviation 3). Pin surfaces per part, all PRESENT: `Registrar::effect_key` (the `EffectsRegistrar`
supertrait, `generated/parts_modules.rs:85`), `LivingRef::{effect,add_effect,remove_effect}`
(`generated/mod_api_generated_host.rs:3073,3457,3467`) and the `ctl effects` read
(`game/runtime/station_control.rs:246`, `game/items/potions.rs::effects_json`).

**Design.** `runtime::Artifact::NightVisionGoggles` (so `Loadout` is twelve slots),
`NIGHT_VISION_GOGGLES_EFFECT_ID`, `NIGHT_VISION_GOGGLES_AMPLIFIER` (0),
`NIGHT_VISION_GOGGLES_DURATION_TICKS` (219), `NIGHT_VISION_GOGGLES_OWNED_MAX_REMAINING_TICKS`
(4,399), `grants_night_vision` (worn and enabled) and `owns_night_vision_effect` (the unequip
rule), `ServerConfig::night_vision_goggles_enabled` (parsed, formatted and round-tripped), the
tooltip line and `generates_as_loot` following its switch. The glue resolves the effect key once in
`register`, and `apply_effects` runs from `player_tick_post` and `player_inventory_changed`: while
worn it refreshes `ActiveEffect::new(night_vision, 219, 0, false, false, true)`; otherwise it
removes the effect only if `owns_night_vision_effect` matches (a potion's visible or infinite night
vision is left alone). Content: `assets/artifacts/items/night_vision_goggles.json`,
`models/item/night_vision_goggles.json`, the upstream texture, the lang line, the creative-tab
entry and `data/artifacts/horizon/item/night_vision_goggles.json` (stick template,
`max_stack_size` 1, rarity rare, fire-resistant; `max_damage` is not carried without a wear rule).

**TDD (hosted, red first).** RED hosted run **50102296098** (head `3d34930`): fmt `EXIT:0`; unit
`EXIT:101` with exactly the designed errors (19: 16×`E0425` for the missing constants and
functions, 2×`E0599` `NightVisionGoggles`, 1×`E0609` `night_vision_goggles_enabled`); e2e `EXIT:1`
at `FAIL: the content mod did not provide artifacts:night_vision_goggles` (the in-game red against
the previous package). GREEN: the design above; baseline 51 intact, **52 passed** (49 runtime + 3
schema tests); hosted fmt/clippy `EXIT:0`.

**Intermediate green candidate 50106509082 (recorded, harness-only).** The first GREEN run failed its
new phase at `FAIL: worn: the night vision goggles grant night vision: expected minecraft:night_vision
amplifier 0, got nothing`: the harness selected `minecraft:night_vision` while the game stores a
vanilla effect id without its namespace (`night_vision`; `horizon-client-render/src/effects.rs:
11-13`). Fixed in `tools/e2e.sh` only (the bare id plus a vanilla-give control that proves the read
route before the artifact assertions); no product change from this failure. Its package had already
built identically (`bb04c6c9…`), and the corrected run below is green.

**Hosted proof.** GitHub Actions run **50108822187** success on `test/github-actions-artifacts`
(head `bcc5ff3`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`
(`ROUTE_RATIONALE=GH queued: active 56 >= limit 20; Cloudflare ineligible (platform boundary:
cannot run cargo ladder/Minecraft e2e); Sengi at capacity (active 10/8); Groundbox at capacity
(active 4/4); BuildPulse fifth unavailable (API status probe failed (HTTP 401)); CircleCI token
invalid/suspended`; GH core 92%). unit `52 passed … EXIT:0`; fmt/clippy `EXIT:0`; native-build
`EXIT:0`. Exact e2e lines: `night_vision amplifier 0, duration 95t (vanilla control: ctl effect is
readable)`; `no night_vision (vanilla control cleared)`; `no night_vision (merely carried: no
effect)`; `night_vision amplifier 0, duration 218t (worn: the night vision goggles grant night
vision)`; `no night_vision (night vision goggles taken off)`. Default `PASS` + `EXIT:0` (the PASS
line quotes "a carried Night Vision Goggles gives no effect while the worn one grants night
vision"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must
fail): observed minecraft:chest[facing=east,type=single,waterlogged=false] at 42 202 45` + `EXIT:1`
(the run exits at the first inversion, as every SELFTEST run does; the goggles phase carries its own
`(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact (headless text
assertions only - no visual claim). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-50108822187/`; legs copied to
`ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.21.log`
(`check-e2e-logs.py artifacts-e2e --strict` -> `logs=42 ok=42`).

**Package duty (hosted).** The workflow built the artifact two times:
`BUILD1_SHA256 = BUILD2_SHA256 = bb04c6c9b796a0e5de9517ac53bcde7d920d0130bbc3b62e0726e5ddf5ee5c12`,
`BUILD_CMP=identical`, **83,399 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`;
`package-fits.log` `7ec3f5b  made for` `EXIT:0`; `gh-slice.sh mirror` verified it against
`package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`,
`HOSTED_MANIFEST_SHA256` equal). `verify-sdk-package.py artifacts`: every row ok (hosted
provenance/sha/size, R9, 52 tests, 0 clippy warnings, check, fits, skills) except `package matches
the tree` -> `differs: README.md`: the hosted branch carries the author repo `main`'s older README
(the `prepare` subset copies no README), a tool-level limitation the port cannot fix (`main` is
untouchable by a slice) - the recorded class from `accelerateddecay`, `techreborn`,
`transfer_labels`, `little_big_redstone`, 0.2.19 and 0.2.20.

## 0.2.22 — Scarf of Invisibility: invisibility while worn (scarf, 2026-12-18)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Scoped goal quoted from the 0.2.21 notes tail `## Next slice`: "the next wearable
artifact from the jar's set (the remaining ~35 items of the 49 registered upstream …) … each
artifact is one item + one pure effect rule on the already-proved worn-slot and
`player_tick_post`/`player_inventory_changed` path", with the gate's own rule to re-derive the
jar's artifact list and name no candidate from memory. `licence-gate.py artifacts` exit 0
("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0
("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add");
`precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice).
Merge state re-checked 2026-12-18: `gh pr view 2664 --repo horizon-rust/horizon-mods --json
number,title,state,mergedAt,headRefName` -> `{"headRefName":"submit/artifacts-0.2.11",
"mergedAt":"2026-12-17T18:37:08Z","number":2664,"state":"MERGED","title":"Update artifacts
0.2.21"}`; `gh pr list --search artifacts --state open` -> `[]`; registry `main`'s entry newest
version is 0.2.21 and the author repo's latest release is `artifacts-0.2.21` -> **0.2.22 verified
unused**. #2664 is merged history, never appended to. Manifest re-cut 0.2.21 -> 0.2.22
(`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** The jar's 54 item
models are 12 ported wearables + 2 foods + the umbrella's six models (one item) + the spawn egg +
33 remaining items. The 26.3 `ModItems.java` attribute census (recorded at 0.2.21) leaves no
remaining vanilla-attribute call, so the next clean read is the first remaining mob-effect
wearable: `ModItems.java:224-238` `SCARF_OF_INVISIBILITY = register("scarf_of_invisibility", …)
… .mobEffect(MobEffects.INVISIBILITY, Value.of(1), Value.of(10), () -> config.enabled.get() ?
EntityCondition.ALWAYS : EntityCondition.NEVER)`; `ItemConfigs.java:857-878`
`ScarfOfInvisibility.enabled` default `true` (`defineEnabled(true)`), `hideWhenInvisible` false,
`hideEffectParticles` false and the inner `ToggleBasedDurabilityCategory(1800, 0.1)`;
`MobEffectProvider.java:47-68`: level 1 -> amplifier 0, duration 10 s -> `10 * 20 + 19` = 219
ticks, `spawn_particles` false for equipment effects (`codec(false)`) and `show_icon` true
(`ArtifactProperties.java:119-126`). `EquipmentMobEffect.Ticker.onUnequip` (`:67-78`) removes the
effect only when the instance matches those parameters and `endsWithin(getDuration(1) * 20 + 19)`
(its own 219-tick duration converted a second time -> 4,399). Tooltip
`artifacts.tooltip.ability.mob_effects.invisibility` (en_us:383) "Turns the wearer invisible";
item name `:476` "Scarf of Invisibility"; texture
`assets/artifacts/textures/item/scarf_of_invisibility.png` sha256
`64051ee71288fec20d1dccf7416d57e71fd1a7ea511c6b644df41e23b0607005` (185 B, **identical** in the
jar and the 26.3 branch). Jar inventory (13.2.5): `models/item/scarf_of_invisibility.json`, the
item texture, `data/artifacts/loot_table/items/scarf_of_invisibility.json` (`config_value`; the
item table is not carried, as for 0.2.13-0.2.21) and the wearable entity layer under
`textures/entity/wearable/scarf_of_invisibility.png` (client renderer; not carried). The 26.3
item definition is a `minecraft:condition` on the Java property `artifacts:needs_repair` with a
`scarf_of_invisibility_broken` variant; the port carries the plain model (no wear state exists,
deviation 3). Pin surfaces per part, all PRESENT (proved at 0.2.21): `Registrar::effect_key`,
`LivingRef::{effect,add_effect,remove_effect}` and the `ctl effects` read.

**Design.** `runtime::Artifact::ScarfOfInvisibility` (thirteenth slot of `Loadout`),
`SCARF_OF_INVISIBILITY_EFFECT_ID` (`minecraft:invisibility`), `_AMPLIFIER` (0), `_DURATION_TICKS`
(219), `_OWNED_MAX_REMAINING_TICKS` (4,399), `grants_invisibility` (worn and enabled) and
`owns_invisibility_effect` (the unequip rule), `ServerConfig::scarf_of_invisibility_enabled`
(parsed, formatted and round-tripped), the tooltip line and `generates_as_loot` following its
switch. The glue resolves the effect key once in `register`, and `apply_effects` runs from
`player_tick_post` and `player_inventory_changed`: while worn it refreshes
`ActiveEffect::new(invisibility, 219, 0, false, false, true)`; otherwise it removes the effect
only if `owns_invisibility_effect` matches (a potion's visible or infinite invisibility is left
alone). Content: `assets/artifacts/items/scarf_of_invisibility.json`,
`models/item/scarf_of_invisibility.json`, the upstream texture, the lang line, the creative-tab
entry and `data/artifacts/horizon/item/scarf_of_invisibility.json` (stick template,
`max_stack_size` 1, rarity rare, fire-resistant; `max_damage` is not carried without a wear rule).

**TDD (hosted, red first).** RED hosted run **50141122959** (head `7fff44b`): fmt `EXIT:0`;
unit `EXIT:101` with exactly the designed errors (19: 16×`E0425` for the missing constants and
functions, 2×`E0599` `ScarfOfInvisibility`, 1×`E0609` `scarf_of_invisibility_enabled`). The
workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped (mirror:
`E2E_SKIPPED ladder=failure`); the in-game red against the previous package was taken in the
next run instead: **50147911037** (head `0c26cf49`; code present, item content absent) ladder
success, e2e failure `EXIT:3` at `Horizon: mod artifacts requested unknown item
artifacts:scarf_of_invisibility` (the game refuses the mod at load). Two ladder reds were then
fixed: **50143026031** fmt `EXIT:1` (one rustfmt diff in the config parse arm) and
**50146846529** clippy `EXIT:101` (`collapsible_if` twice in the new `apply_effects` shape).
GREEN: the design above; baseline 52 intact, **53 passed** (50 runtime + 3 schema tests).

**Hosted proof.** GitHub Actions run **50167132167** success on
`test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full
runner_label=ubuntu-24.04` (`ROUTE_RATIONALE=GH queued: active 67 >= limit 20; Cloudflare
ineligible (platform boundary: cannot run cargo ladder/Minecraft e2e); Sengi at capacity
(active 8/8); Groundbox at capacity (active 7/4); CircleCI token invalid/suspended`). unit `53
passed … EXIT:0`; fmt/clippy `EXIT:0`; native-build `EXIT:0`. Exact e2e lines: `invisibility
amplifier 0, duration 95t (vanilla control: ctl effect is readable)`; `no invisibility (vanilla
control cleared)`; `no invisibility (merely carried: no effect)`; `invisibility amplifier 0,
duration 218t (worn: the scarf of invisibility grants invisibility)`; `no invisibility (scarf of
invisibility taken off)`. Default `PASS` + `EXIT:0` (the PASS line quotes "a carried Scarf of
Invisibility gives no effect while the worn one grants invisibility"). Inverted SELFTEST:
`FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed
minecraft:chest[facing=east,type=single,waterlogged=false] at 42 202 44` + `EXIT:1` (the run
exits at the first inversion, as every SELFTEST run does; the scarf phase carries its own
`(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact (headless text
assertions only - no visual claim). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-50167132167/`; legs copied to
`ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.22.log`
(`check-e2e-logs.py artifacts-e2e --strict` -> `logs=46 ok=46`, the README-fix run's two legs
added as `e2e-{launcher,selftest}-0.2.22-readmefix.log`).

**Package duty (hosted).** The workflow built the artifact two times:
`BUILD1_SHA256 = BUILD2_SHA256 = a2845b142e67327327a7b21c069982b4a9840e9e502b2d805681a87658fabc97`,
`BUILD_CMP=identical`, **85,415 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`;
`package-fits.log` `7ec3f5b  made for` `EXIT:0`; `gh-slice.sh mirror` verified it against
`package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`,
`HOSTED_MANIFEST_SHA256` equal). The same package sha was produced by the three green runs
(50155804898, 50163640076, 50167132167) - reproducible across runs. That first package left one
`verify-sdk-package` row failing, `package matches the tree` -> `differs: README.md` (the
`prepare` subset copies no README, so the hosted branch carried the author repo `main`'s older one
- the `accelerateddecay`/`techreborn`/`transfer_labels`/`little_big_redstone`/0.2.19-0.2.21
class). The port README was then pushed onto the prepared branch and the rebuild run
**50248548825** (GitHub, `ubuntu-24.04`, head `609e15c`) deployed the final package: **86,304 B**,
sha256 `53c48032db394773be8e0c49df147f28c117585ca21c169924c1416f57a689c7`, `BUILD_CMP=identical`,
`package-check.log` `EXIT:0`, `package-fits.log` `7ec3f5b  made for` `EXIT:0`; `verify-sdk-package.py
artifacts` -> **1/1 package(s) verified**, every row ok including `package matches the tree`
("every packed file is the tree's bytes").

## 0.2.23 — Snorkel: water breathing while worn and air replenishing (snorkel, 2026-12-18)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend (route said sengi)); first tried sengi -> failed: run 50272068508 stayed queued 4h at sengi capacity (34/8), cancelled; fallback github

**Gate.** Scoped goal quoted from the 0.2.22 notes tail `## Next slice`: "the next wearable artifact from the jar's set (the remaining ~34 items of the 49 registered upstream …) … each artifact is one item + one pure effect rule on the already-proved worn-slot and `player_tick_post`/`player_inventory_changed` path", with the gate's own rule to re-derive the jar's artifact list and name no candidate from memory. `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already in the horizon-mods registry - this campaign's port is merged; work only continuation slices of ports/artifacts"; continuation slice). Merge state re-checked 2026-12-18: registry `main`'s `mods/artifacts.toml` newest version is **0.2.22**, `gh pr list --state open --search artifacts` -> `[]`, and the author repo's latest release is `artifacts-0.2.22` -> **0.2.23 verified unused**. Manifest re-cut 0.2.22 -> 0.2.23 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** The jar's 54 item models are 14 ported wearables + 2 foods + the umbrella's six models (one item) + the spawn egg + 32 remaining items. The 26.3 `ModItems.java` attribute census is exhausted (recorded at 0.2.21) and the two clean mob-effect wearables were done (0.2.21 night vision, 0.2.22 invisibility), so the next clean read is the mob-effect `snorkel`: `ModItems.java:165-176` `SNORKEL = register("snorkel", …) … .damageOverTime(config.durability.damagePerSecondActive, EntityCondition.LOSING_AIR).mobEffect(MobEffects.WATER_BREATHING, Value.of(1), config.waterBreathingDuration, () -> config.isInfinite.get() ? EntityCondition.ALWAYS : EntityCondition.REPLENISHING_AIR)`; `ItemConfigs.java:905-930` `Snorkel.isInfinite` default `false`, `waterBreathingDuration` default 30 s, durability 900 at 0.2/s while losing air; `EntityCondition.java:28-29` `REPLENISHING_AIR` = `canBreathe` = `isUnderWater() == (Origins loaded && hasWaterBreathing)` (the Origins compat is not carried: not under water), `LOSING_AIR` its negation; `MobEffectProvider.java:47-68` level 1 -> amplifier 0, 30 s -> `30 * 20 + 19` = 619 ticks, `spawn_particles` false for equipment effects (`EquipmentMobEffect.java:32` `codec(false)`) and `show_icon` true (`ArtifactProperties.java:119`); `EquipmentMobEffect.Ticker.onUnequip` (`:67-78`, the match at `:74`) removes the effect only when the instance matches those parameters and `endsWithin(getDuration(1) * 20 + 19)` (619 converted a second time -> 12,399). Tooltip keys `artifacts.tooltip.ability.mob_effects.water_breathing.{limited,infinite}`; item name `item.artifacts.snorkel` "Snorkel"; texture
`assets/artifacts/textures/item/snorkel.png` sha256 `d3316636c5791416c3ab3f706938f7a314c9208c7eb794e29213bdc1b03e780d` (235 B, **identical** in the jar and the 26.3 branch). Jar inventory (13.2.5): `models/item/snorkel.json`, the item texture, `data/artifacts/loot_table/items/snorkel.json` (`config_value`; the item table is not carried) and the wearable entity layer under `textures/entity/wearable/snorkel.png` (client renderer; not carried). The 26.3 item definition is a `minecraft:condition` on the Java property `artifacts:needs_repair` with a `snorkel_broken` variant; the port carries the plain model (no wear state exists, deviation 3). Pin surfaces per part, all PRESENT: `Registrar::effect_key`, `LivingRef::{effect,add_effect,remove_effect}` and `EntityRef::is_under_water` (`generated/mod_api_generated_host.rs:1031`, backend `entity_is_under_water`) plus the `ctl effects` read.

**Design.** `runtime::Artifact::Snorkel` (fourteenth `Loadout` slot), `SNORKEL_EFFECT_ID` (`minecraft:water_breathing`), `SNORKEL_AMPLIFIER` (0), `SNORKEL_WATER_BREATHING_DURATION_DEFAULT` (30 s), `snorkel_duration_ticks` (`seconds * 20 + 19`), `snorkel_owned_max_remaining_ticks`, `snorkel_active` (worn and enabled), `grants_water_breathing` (active and (`isInfinite` or not under water)) and `owns_water_breathing_effect` (the unequip rule), `ServerConfig::{snorkel_enabled,snorkel_is_infinite,snorkel_water_breathing_duration}` (parsed, clamped 0..=3600 s, formatted and round-tripped), the tooltip line and `generates_as_loot` following its switch. The glue resolves the effect key once in `register`, reads `is_under_water` in `apply_effects` (which runs from `player_tick_post` and `player_inventory_changed`): while air replenishes it refreshes `ActiveEffect::new(water_breathing, duration, 0, false, false, true)`; under water it neither refreshes nor removes (the effect ticks down); only an unequip or a disable removes an instance `owns_water_breathing_effect` matches (a potion's visible or long effect is left alone). Content: `assets/artifacts/items/snorkel.json`, `models/item/snorkel.json`, the upstream texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/snorkel.json` (stick template, `max_stack_size` 1, rarity rare, fire-resistant; `max_damage` is not carried without a wear rule).

**TDD (hosted, red first).** RED hosted run **50311353317** (head `82b87d4`): fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (22: 18×`E0425` for the missing constants and functions, 2×`E0599` `Snorkel`, 2×`E0609` `snorkel_enabled`/`snorkel_is_infinite`); the workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped (mirror: `E2E_SKIPPED ladder=failure`). One fmt red followed, **50312726119**: fmt `EXIT:1`, one rustfmt diff (the `snorkel_is_infinite` assignment belongs on one line). GREEN: **50313440580** (head `5436320`); baseline 53 intact, **54 passed** (51 runtime + 3 schema).

**Hosted proof.** GitHub Actions run **50313440580** success on `test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full override=--backend (route said sengi)`; routing first selected sengi (run 50272068508, queued 4 h at capacity 34/8, cancelled), then the push/dispatch path ran on GitHub-hosted `ubuntu-24.04`. Exact e2e lines: `water_breathing amplifier 0, duration 94t (vanilla control: ctl effect is readable)`; `no water_breathing (vanilla control cleared)`; `no water_breathing (merely carried: no effect)`; `water_breathing amplifier 0, duration 618t (worn: the snorkel grants water breathing)`; `under water: water breathing duration '612't (surface 618t)`; `resurfaced: water breathing duration '617't`; `no water_breathing (snorkel taken off)`. Default `PASS` + `EXIT:0` (the PASS line quotes "a carried Snorkel gives no effect while the worn one grants water breathing that refreshes at the surface and only ticks down under water"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=north,type=single,waterlogged=false] at 44 202 46` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the snorkel phase carries its own `(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact (headless text assertions only - no visual claim). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50313440580/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.23.log` (`check-e2e-logs.py artifacts-e2e --strict` -> `logs=48 ok=48`, the README-fix run's two legs added as `e2e-{launcher,selftest}-0.2.23-readmefix.log`).

**Package duty (hosted).** The workflow built the artifact two times:
`BUILD1_SHA256 = BUILD2_SHA256 = 8c28cd2002cdd9e4ef53e138dc3aae2413536a513e3f55462e3556c5fdb8ad22`, `BUILD_CMP=identical`, **89,366 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`; `package-fits.log` `7ec3f5b  made for` `EXIT:0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`). The first green package (README mismatch, 88,341 B, `a484d4be…`) was superseded: the port README was pushed onto the prepared branch (commit `2fae59f`) and the rebuild run **50367174431** deployed the final package; `verify-sdk-package.py artifacts` -> **1/1 package(s) verified**, every row ok including `package matches the tree`.

## 0.2.24 — Antidote Vessel: caps negative effect durations while worn (antidote, 2026-12-18)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Scoped goal quoted from the 0.2.23 notes tail `## Next slice`: "the next wearable artifact from the jar's set … the damage-path ones (`obsidian_skull`, fire resistance after a fire hit, and `antidote_vessel`, short negative effects) are the next clean reads; no candidate is named here from memory beyond that re-derivation", re-derived at the gate (the jar's 54 item models still name `antidote_vessel`). `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 (already ported, continuation slice). Merge state re-checked 2026-12-18: registry `main`'s newest version is **0.2.23**, sha256 `8c28cd20…` = the delivered bytes; `gh pr list --state open --search artifacts` -> `[]`; the author repo's latest release is `artifacts-0.2.23` -> **0.2.24 verified unused**. Manifest re-cut 0.2.23 -> 0.2.24 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** Antidote Vessel: `ModItems.java:384-392` `.equipable(SoundEvents.BOTTLE_FILL).piglinLoved().durability(config.durability).component(ModDataComponents.CURE_EFFECTS.get(), new CureEffects(config.enabled, config.maxEffectDuration, config.durability.damagePerActivation))`; `ItemConfigs.java:111-127` `enabled` default true (`defineEnabled`), `maxEffectDuration` default **5 s** (`ValueTypes.DURATION`, `syncToClients`) and the inner `TriggerBasedDurabilityCategory(100)`; `CureEffects.java:42-68` `Ticker.wornTick`: every active effect in `#artifacts:antidote_vessel_cancellable` that is finite (`!isInfiniteDuration`) and longer than `maxEffectDuration * 20` (`endsWithin`, :53) is removed and re-added at the cap with the same amplifier/ambient/visible/showIcon (:59-61); the wear and 2 s cooldown follow an actual cure (:66-67). The tag is the jar's `data/artifacts/tags/mob_effect/antidote_vessel_cancellable.json`: nine vanilla effects (blindness, nausea, mining_fatigue, hunger, levitation, slowness, poison, weakness, wither). Tooltip `artifacts.tooltip.ability.cure_effects` (en_us:361) "Greatly reduces the duration of negative effects"; item name `:443` "Antidote Vessel"; texture `assets/artifacts/textures/item/antidote_vessel.png` sha256 `d3e1404b…f51d` (16x16, 4-bit colormap, **identical** in the jar and the 26.3 branch). Jar inventory (13.2.5): `models/item/antidote_vessel.json`, the item texture, `loot_table/items/antidote_vessel.json` (not carried, as for 0.2.13-0.2.23) and the wearable entity layer under `textures/entity/wearable/antidote_vessel.png` (client renderer; not carried). The 26.3 item definition is a `minecraft:condition` on `artifacts:needs_repair`; the port carries the plain model (no wear state, deviation 3). Pin surfaces per part, all PRESENT: `LivingRef::effects` (`mod_api_generated_host.rs:3083`, backend `native_living_effects.rs:179`), `LivingRef::{add_effect,remove_effect}`, the public `ActiveEffect` fields, and `Registrar::effect_key`.

**Design.** `runtime::Artifact::AntidoteVessel` (fifteenth `Loadout` slot), `ANTIDOTE_VESSEL_CANCELLABLE` (the nine tag ids, in file order), `ANTIDOTE_VESSEL_MAX_EFFECT_DURATION_{DEFAULT,MIN,MAX}` (5 s, upstream `ValueTypes.DURATION` range 0..=72,000 s), `antidote_active` (worn and enabled) and `capped_effect_duration` (tag member, finite, `duration > max * 20` -> `Some(max * 20)`; a cap of 0 removes without re-adding), `ServerConfig::{antidote_vessel_enabled, antidote_vessel_max_effect_duration}` (parsed, clamped, formatted and round-tripped), the tooltip line and `generates_as_loot` following its switch. The glue resolves the nine effect keys once in `register` in the runtime list's order, and `apply_effects` (from `player_tick_post` and `player_inventory_changed`) reads `LivingRef::effects`, maps each key back to its name by index, removes and re-adds a capped effect with its own flags. Not carried (deviation 3): the wear (100), the 2 s cooldown, `piglinLoved` and the broken model variant.

**TDD (hosted, red first).** RED hosted run **50387795846** (head `f1743b9`): fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (22: 7×`E0425` `capped_effect_duration`, 3×`antidote_active`, 3×`ANTIDOTE_VESSEL_CANCELLABLE`, `ANTIDOTE_VESSEL_MAX_EFFECT_DURATION_DEFAULT`, `ANTIDOTE_VESSEL_MAX_EFFECT_DURATION_MAX`, 2×`E0599` `AntidoteVessel`, 2×`E0609` `antidote_vessel_enabled`, 3×`antidote_vessel_max_effect_duration`); the workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped. Intermediates recorded: **50387016699** fmt `EXIT:1` (two rustfmt diffs, applied with no behaviour change) and **50389818761** unit `E0004` non-exhaustive pattern in `generates_as_loot` (the new artifact's arm added). GREEN: **50390596725** (head `67d3772`); baseline 54 intact, **55 passed** (52 runtime + 3 schema).

**Hosted proof.** GitHub Actions run **50390596725** success on `test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (`ROUTE_RATIONALE=GH queued: active 24 >= limit 20; Cloudflare ineligible (platform boundary: cannot run cargo ladder/Minecraft e2e); Sengi at capacity (active 6/8; queued 6); Groundbox unavailable (groundbox health: held:free_minutes_used …); CircleCI token invalid/suspended`). unit `55 passed … EXIT:0`; fmt/clippy `EXIT:0`; native-build `native-7ec3f5b-c1c681d20c77 built and selected for its instance` `EXIT:0`. Exact e2e lines: `slowness amplifier 0, duration 194t (vanilla control: ctl effect is readable)`; `no slowness (vanilla control cleared)`; `carried: slowness 197t (the inventory is not a worn slot)`; `worn: slowness capped to 97t (carried 197t)`; `worn: resistance 197t (not in the cancellable tag, untouched)`; `taken off: slowness 197t (no cap without the vessel)`. Default `PASS` + `EXIT:0` (the PASS line quotes "a carried Antidote Vessel gives nothing while the worn one caps a 10 s slowness to 5 s and leaves a non-cancellable effect alone"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=south,type=single,waterlogged=false] at 44 202 42` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the antidote phase carries its own `(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact (headless text assertions only - no visual claim). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50390596725/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.24.log` (`check-e2e-logs.py artifacts-e2e --strict` -> `logs=52 ok=52`; `artifacts` -> `logs=9 ok=9`).

**Package duty (hosted).** The workflow built the artifact two times: `BUILD1_SHA256 = BUILD2_SHA256 = e742081d456e11844f4442a68cf41f745f0c66124250d3b840b8376e2db715b3`, `BUILD_CMP=identical`, **91,630 B**, pin `7ec3f5b…`; `CHECK_EXIT=0`; `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`, `HOSTED_MANIFEST_SHA256` equal). That package was then superseded: `prepare`'s subset carries no README, so the branch had the author repo's older one and `verify-sdk-package` failed `package matches the tree` (`differs: README.md`); the port README was committed to the prepared branch (`f519fc1`) and the rebuild run **50393111576** deployed the final package: `BUILD1_SHA256 = BUILD2_SHA256 = 7df143414de5b52591cde115f94cd163f935abab00d6a496ccf0f0f5a2f9c25e`, `BUILD_CMP=identical`, **92,744 B**, `CHECK_EXIT=0`, `FITS_EXIT=0`; `verify-sdk-package.py artifacts` -> **1/1 package(s) verified**, every row ok including `package matches the tree` ("every packed file is the tree's bytes").

## 0.2.25 — Obsidian Skull: fire resistance after a fire hit, 60 s hurt cooldown (obsidianskull, 2026-12-19)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.25.log`. Scoped goal quoted from the 0.2.24 notes tail `## Next slice`: "the remaining damage-path one is `obsidian_skull` (fire resistance after a fire hit): give/wear, `/damage @s 2 minecraft:on_fire`, assert `ctl effects` shows `fire_resistance` at amplifier 0 with its 619-tick duration while carried shows none, and the 60 s hurt cooldown; `SELFTEST=1` inverts the read to `EXIT:1`." `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-18: registry `main`'s newest version is **0.2.23** (sha256 `8c28cd20…`), PR **#2947** OPEN carrying 0.2.24 (`submit/artifacts-0.2.24`), the author release is `artifacts-0.2.24` -> **0.2.25 verified unused** (0 occurrences on `main` and on the PR branch). Manifest re-cut 0.2.24 -> 0.2.25 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e8` (MIT).** Obsidian Skull: `ModItems.java:363-382` `.equipable(SoundEvents.ARMOR_EQUIP_IRON).durability(config.durability).damageOnHurt(config.durability.damagePerActivation, DamageTypeTags.IS_FIRE).cooldownOnHurt(config.cooldown, DamageTypeTags.IS_FIRE).compositeComponent(POST_DAMAGE_EFFECTS, _ -> new PostDamageEffect(new MobEffectProvider(FIRE_RESISTANCE, Value.of(1), config.fireResistanceDuration, Value.of(true), Value.of(true), ALWAYS), Optional.of(IS_FIRE)))`; `ItemConfigs.java:703-713` `ObsidianSkull.fireResistanceDuration` default **30 s** (`ValueTypes.DURATION`, syncToClients) and `cooldown = defineCooldown(60)`, inner `TriggerBasedDurabilityCategory(60)`; `MobEffectProvider.java:47-68`: level 1 -> amplifier 0, `getDuration = duration*20+19` = **619** ticks, spawn-particles true and show-icon true; `PostDamageEffect.java:44-47` adds it after a hit whose source is in the tag; `PostDamageCooldown.java:35-40` starts `cooldown*20` = **1200** item ticks on the same tag. The tag is 26.3's `#minecraft:is_fire` (`data/minecraft/tags/damage_type/is_fire.json`: in_fire, campfire, on_fire, lava, hot_floor, sulfur_cube_hot, unattributed_fireball, fireball), re-read at the gate from the prepared resources. Tooltip `artifacts.tooltip.ability.post_damage_effects.fire_resistance` (en_us:390) "Applies a temporary fire resistance effect after taking fire damage"; item name `:467` "Obsidian Skull"; texture `assets/artifacts/textures/item/obsidian_skull.png` sha256 `959de3408fd88cf625a30c0c983d527d0bcb9e8c6deb229b04e8e396f87d8290` (167 B, 16x16 4-bit colormap, the 26.3 bytes carried). Jar inventory (13.2.5): `models/item/obsidian_skull.json`, the item texture, the wearable entity layer under `textures/entity/wearable/obsidian_skull.png` (client renderer; not carried) and `data/artifacts/loot_table/items/obsidian_skull.json` (not carried, as for 0.2.13-0.2.24). The 26.3 item definition is a `minecraft:condition` on `artifacts:needs_repair`; the port carries the plain model (no wear state, deviation 3). Pin surfaces per part, all PRESENT: `Registrar::effect_key`, `LivingRef::{effect,add_effect,remove_effect}`, `ActiveEffect::new`, `ServerHost::item_cooldown_group` + `PlayerRef::set_item_cooldown` (the pin's use path skips an item on cooldown, which is the in-game readback of the cooldown: `use_hand.rs:352-364`, group `cooldowns::group(stack, info.use_cooldown)`), and the `ctl effects` read.

**Design.** `runtime::Artifact::ObsidianSkull` (sixteenth `Loadout` slot), `FIRE_DAMAGE_TYPES` (the 8 tag entries in file order), `is_fire`, `OBSIDIAN_SKULL_EFFECT_ID` (`minecraft:fire_resistance`), `_AMPLIFIER` (0), `_FIRE_RESISTANCE_DURATION_DEFAULT` (30), `_COOLDOWN_DEFAULT` (60), `_DURATION_MIN/MAX` (upstream's `ValueTypes.DURATION` range), `fire_resistance_duration_ticks`, `hurt_cooldown_ticks`, `obsidian_skull_active`; `ServerConfig::{obsidian_skull_enabled, obsidian_skull_fire_resistance_duration, obsidian_skull_cooldown}` (parsed, clamped, formatted and round-tripped), the tooltip line and `generates_as_loot` following its switch. The damage hook records a fire hit for a wearer (it is handed no entity host); `player_tick_post` resolves it: `ActiveEffect::new(fire_resistance, 619, 0, false, true, true)` (ambient false, particles true, icon true - upstream's own flags) plus `set_item_cooldown(group, 1200)` on the worn skull. Not carried (deviation 3): the wear (60) and the broken model variant.

**TDD (hosted, red first).** RED hosted run **50404451961** (head `a4343bb`): fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (19: 13×`E0425` for the missing constants and functions, 2×`E0599` `ObsidianSkull`, 4×`E0609` for the three missing config fields); the workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped (mirror: `E2E_SKIPPED ladder=failure`). One fmt red followed, **50406053651**: fmt `EXIT:1`, two rustfmt diffs (the ActiveEffect duration argument and the tooltip push), applied with no behaviour change. GREEN: **50406720706** (head `a97f867`); baseline 55 intact, **56 passed** (53 runtime + 3 schema tests); clippy 0 warnings.

**Hosted proof.** GitHub Actions run **50406720706** success on `test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (`ROUTE_RATIONALE=github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 Sengi, 4 Groundbox, 5 CircleCI; GH active 12/20, GH core 81%)`). Exact e2e lines: `fire_resistance amplifier 0, duration 94t (vanilla control: ctl effect is readable)`; `no fire_resistance (vanilla control cleared)`; `no fire_resistance (merely carried: no effect)`; `no fire_resistance (a non-fire hit does not grant fire resistance)`; `fire_resistance amplifier 0, duration 595t (worn: the skull grants fire resistance after a fire hit)`; `worn: fire resistance 594t (619 at grant)`; `hurt cooldown: right click did not equip the skull (on cooldown)`; `hurt cooldown over: right click equipped the skull`. Default `PASS` + `EXIT:0` (every prior leg green in the same run). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=east,type=single,waterlogged=false] at 42	202	43` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the skull phase carries its own `(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact (headless text assertions only - no visual claim). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50406720706/` and the README-fix run `run-50408664131/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.25.log` (`check-e2e-logs.py artifacts-e2e --strict` -> `logs=56 ok=56`).

**Package duty (hosted).** The green run built the artifact two times: `BUILD1_SHA256 = BUILD2_SHA256 = a22b6c98edcc0d170b1d4d908fb03a7465a2c1b1f325cf55f3328774531e1d69`, `BUILD_CMP=identical`, **94,968 B**, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`). That package failed `verify-sdk-package` only on `package matches the tree` (`differs: README.md`: the prepare subset copies no README, the recorded class); the port README was committed to the prepared branch (`c163872`) and the rebuild run **50408664131** deployed the final package: `BUILD1_SHA256 = BUILD2_SHA256 = 5aad8d978bf546fb57c446ed45e95398dd83e7fe50c053460e39c53d455de641`, `BUILD_CMP=identical`, **96,188 B**, `CHECK_EXIT=0`, `FITS_EXIT=0`; `verify-sdk-package.py artifacts` -> **1/1 package(s) verified**, every row ok including `package matches the tree` ("every packed file is the tree's bytes").

## 0.2.26 — Panic Necklace: speed after any damage, 2 s hurt cooldown (panicnecklace, 2026-12-19)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the e2e launches with --headless and takes no screenshot), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full run=50419465558 runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.26.log`. Scoped goal quoted from the 0.2.25 notes tail `## Next slice`: "the next wearable artifact from the jar's set … the next clean post-damage read is `panic_necklace` (speed after any damage, 8 s): give/wear, `/damage @s 2 minecraft:magic`, assert `ctl effects` shows `speed` at amplifier 0 with its 179-tick duration while carried shows none, and the 2 s cooldown through the same right-click readback; `SELFTEST=1` inverts the read to `EXIT:1`", re-derived at the gate from the jar inventory (`unzip -l`: `models/item/panic_necklace.json`, the item and wearable textures, `loot_table/items/panic_necklace.json`) and the 26.3 branch. `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-19: registry `main`'s newest version is **0.2.23** (sha256 `8c28cd20…`), PR **#2947** OPEN carrying 0.2.25 (branch `submit/artifacts-0.2.24`, title "Update artifacts 0.2.25", sha256 `5aad8d97…`), the author release is `artifacts-0.2.25` -> **0.2.26 verified unused** (0 occurrences on `main` and on the PR branch). Manifest re-cut 0.2.25 -> 0.2.26 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e8` (MIT).** Panic Necklace: `ModItems.java:253-266` `.equipable(SoundEvents.ARMOR_EQUIP_DIAMOND).durability(config.durability).damageOnHurt(config.durability.damagePerActivation).cooldownOnHurt(config.cooldown).compositeComponent(POST_DAMAGE_EFFECTS, _ -> new PostDamageEffect(new MobEffectProvider(MobEffects.SPEED, config.speedLevel, config.speedDuration, Value.of(true), Value.of(true), EntityCondition.ALWAYS), Optional.empty()))`; `ItemConfigs.java:725-744` `speedLevel` (MOB_EFFECT_LEVEL, default 1, range 0..=256), `speedDuration` (DURATION, default 8 s, range 0..=72,000), `cooldown` (`defineCooldown(2)`), inner `TriggerBasedDurabilityCategory(500)`. `MobEffectProvider.java:47-68`: level 1 -> amplifier 0, `getDuration = duration*20+19` = **179** ticks, particles and icon shown; `canApply` is `isNonCosmetic` (level > 0 and duration > 0) and the condition (`ALWAYS`). `PostDamageEffect.java:41-51` applies it after any damage (tag `Optional.empty()`), and `PostDamageCooldown.java:35-40` starts `cooldown*20` = **40** item ticks on any damage; `ArtifactHooks.java:70-82` runs both only when the hit lands. Tooltip `artifacts.tooltip.ability.post_damage_effects.speed` (en_us:391) "Increases the wearer's movement speed after taking damage"; item name `:469` "Panic Necklace"; texture `assets/artifacts/textures/item/panic_necklace.png` sha256 `23eb243b79b2bb6b180b98304aa4a5435a1cbda39715e603f0f37076668239e7` (195 B, **identical** in the jar and the 26.3 branch). The 26.3 item definition is a `minecraft:condition` on `artifacts:needs_repair` with a `panic_necklace_broken` variant; the port carries the plain model (no wear state, deviation 3). Pin surfaces per part, all PRESENT: `Registrar::effect_key`, `LivingRef::add_effect`, `ActiveEffect::new`, `ServerHost::item_cooldown_group` + `PlayerRef::set_item_cooldown` (the use path skips an item on cooldown, which is the in-game readback of the cooldown: `use_hand.rs:352-364`), and the `ctl effects` read.

**Design.** `runtime::Artifact::PanicNecklace` (seventeenth `Loadout` slot), `PANIC_NECKLACE_EFFECT_ID` (`minecraft:speed`), `_SPEED_LEVEL_DEFAULT` (1), `_SPEED_DURATION_DEFAULT` (8), `_COOLDOWN_DEFAULT` (2), `_SPEED_LEVEL_MIN/MAX` (0..=256), `_DURATION_MIN/MAX` (0..=72,000), `panic_necklace_speed_duration_ticks`, `panic_necklace_hurt_cooldown_ticks`, `panic_necklace_speed_amplifier`, `panic_necklace_active` and `panic_necklace_grants_speed`; `ServerConfig::{panic_necklace_enabled, panic_necklace_speed_level, panic_necklace_speed_duration, panic_necklace_cooldown}` (parsed, clamped, formatted and round-tripped), the tooltip line and `generates_as_loot` following its switch. The damage hook records a hit for a wearer that the pendant did not cancel (it is handed no entity host); `player_tick_post` resolves it: `ActiveEffect::new(speed, 179, level-1, false, true, true)` (ambient false, particles and icon true - upstream's own flags) when the provider applies, plus `set_item_cooldown(group, 40)` on the worn necklace. Not carried (deviation 3): the wear (500) and the broken model variant.

**TDD (hosted, red first).** RED hosted run **50418411418** (head `5799e19`, backend groundbox): fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (20: 13×`E0425` for the missing constants and functions, 3×`E0599` `PanicNecklace`, 4×`E0609` for the three missing config fields); the workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped (mirror: `E2E_SKIPPED ladder=failure`). GREEN: **50419465558** (head `066f3d4`); baseline 56 intact, **57 passed** (54 runtime + 3 schema).

**Hosted proof.** GitHub Actions run **50419465558** success on `test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full run=50419465558 runner_label=ubuntu-24.04` (`ROUTE_RATIONALE=GH queued: active 24 >= limit 20; Cloudflare ineligible (platform boundary: cannot run cargo ladder/Minecraft e2e); Sengi unavailable (sengi health: credits-exhausted …); Groundbox at capacity (active 4/10; queued 2); CircleCI token invalid/suspended`). Exact e2e lines: `speed amplifier 0, duration 94t (vanilla control: ctl effect is readable)`; `no speed (vanilla control cleared)`; `no speed (merely carried: no effect)`; `speed amplifier 0, duration 155t (worn: the necklace grants speed after a magic hit)`; `worn: speed 154t (179 at grant)`; `hurt cooldown: right click did not equip the necklace (on cooldown)`; `hurt cooldown over: right click equipped the necklace`. Default `PASS` + `EXIT:0` (the PASS line quotes "a carried Panic Necklace gives nothing while the worn one grants speed after a magic hit and goes on its 2 s hurt cooldown"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=north,type=single,waterlogged=false] at 44	202	46` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the necklace phase carries its own `(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact (headless text assertions only - no visual claim). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50419465558/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.26.log` (`check-e2e-logs.py artifacts-e2e --strict` -> `logs=58 ok=58`; `artifacts` -> `logs=9 ok=9`).

**Package duty (hosted).** The workflow built the artifact two times: `BUILD1_SHA256 = BUILD2_SHA256 = d26282202553332a3fba0ebfea091edc43a5e31935ca9fb0807d833646f115e4`, `BUILD_CMP=identical`, **99,086 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0` (`artifacts 0.2.26 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`); `package-fits.log` `7ec3f5b  made for` `EXIT:0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`, `HOSTED_MANIFEST_SHA256` equal); `verify-sdk-package.py artifacts` -> **1/1 package(s) verified**, every row ok including `package matches the tree` ("every packed file is the tree's bytes").

## 0.2.27 — Vampiric Glove: landed melee hits absorb health (vampiric, 2026-12-19)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (tools/e2e.sh launches the game with --headless and has no --offscreen or ctl screenshot leg), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full run=50437403805 runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.27.log`. Scoped goal quoted from the 0.2.26 notes tail `## Next slice`: "the next wearable artifact ... `artifacts:vampiric_glove` (upstream `DamageAbsorption`: a landed melee attack heals the wearer `absorptionRatio` × the damage dealt, capped at `maxHealingPerHit`, rolled against `absorptionChance`)", re-derived at the gate from the jar inventory (`unzip -l`: the item model and texture, the wearable layers, the item loot table) and the 26.3 branch. `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-19: registry `main`'s newest version is **0.2.23**, PR **#2947** OPEN carrying 0.2.26 (branch `submit/artifacts-0.2.24`, title "Update artifacts 0.2.26", head `c2ea577`), so **0.2.27 verified unused**. Manifest re-cut 0.2.26 -> 0.2.27 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e8` (MIT).** Vampiric Glove: `ModItems.java:489-501` `.equipable().durability(config.durability).component(ModDataComponents.DAMAGE_ABSORPTION.get(), new DamageAbsorption(config.absorptionRatio, config.absorptionChance, config.maxHealingPerHit, config.durability.damagePerActivation))`; `ItemConfigs.java:1118-1137` `absorptionRatio` (`NON_NEGATIVE_DOUBLE`, default **0.20**), `absorptionChance` (`FRACTION`, default **1**), `maxHealingPerHit` (`NON_NEGATIVE_INT`, default **6**), inner `TriggerBasedDurabilityCategory(120)`. `ArtifactHooks.java:245-260` `absorbDamage`, called at `:75` just before the health write: `damageDealt = Math.min(amount, entity.getHealth())`, `damageAbsorbed = (float) Math.min(maxHealthAbsorbed, absorptionRatio * damageDealt)`, and if `damageAbsorbed > 0 && absorptionChance > entity.getRandom().nextDouble()` the attacker is healed and the glove worn by `damagePerActivation` (1). The attacker is `DamageSourceHelper.getAttacker(source)` (the causing entity) and the hit must be melee: `source.isDirect() && source.is(#artifacts:is_melee)` (`DamageSourceHelper.isMeleeAttack`). 26.3's `#artifacts:is_melee` is `mob_attack`, `mob_attack_no_aggro`, `spear`, `#minecraft:is_player_attack` and `#minecraft:mace_smash`; `#minecraft:is_player_attack` at this pin is `player_attack`, `spear`, `mace_smash` (prepared resources), so the carried list is the 5 distinct entries. Tooltip `artifacts.tooltip.ability.damage_absorption.{constant,chance}` (en_us:362-363): "Causes the wearer's melee attacks to absorb health" at a chance of exactly 1, else "The wearer's melee attacks have a N% chance to absorb health" with the rounded percentage; nothing when the ability is cosmetic (ratio, chance or cap 0). Item name `:486` "Vampiric Glove"; texture `assets/artifacts/textures/item/vampiric_glove.png` sha256 `e7fc15497a8ee6ee7c7679e724e8b311c34d7d8eb918031075cc58b0d63f329f` (171 B, identical in the jar and the 26.3 branch). The 26.3 item definition is a `minecraft:condition` on `artifacts:needs_repair`; the port carries the plain model (no wear state, deviation 3). Pin surfaces per part, all PRESENT: the `living_damage_post` hook (final health damage and the hit's `HurtSource`), `LivingRef::{health, heal}`, `Host::{entity, living}`, `LevelRef::with_random` for the chance roll, and `ctl effects` `.health` for the readback.

**Design.** `runtime::Artifact::VampiricGlove` (eighteenth `Loadout` slot), `MELEE_DAMAGE_TYPES` (the 5 expanded tag entries), `is_melee_damage`, `is_melee_attack` (direct == causing, non-zero, melee type), `vampiric_glove_active`, `damage_dealt(amount, health_before)` (upstream's health - max(0, newHealth)), `healing_for(dealt, ratio, max)` (the f64 product then the cap, cast like upstream), `absorption_fires(roll, chance)`; `ServerConfig::{vampiric_glove_enabled, vampiric_glove_absorption_ratio, vampiric_glove_absorption_chance, vampiric_glove_max_healing_per_hit}` (parsed, clamped, formatted and round-tripped), the tooltip lines and `generates_as_loot` following its switch. The glue records the victim's pre-hit health in `attack_entity` (the only hit-side hook handed both the target and a host that can read it) and the landed hit's final `health_damage` in `living_damage_post`, then `resolve_pending_absorptions` at the wearer's next tick rolls the chance on the wearer's level random and heals. The one-tick deferral is the static damage hook's no-entity-host limit (same as the Panic Necklace's resolution). Not carried (deviation 3): the wear (120, 1 per absorption) and the broken model variant.

**TDD (hosted, red first).** RED hosted run **50425767471** (head `31342d5`): fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (35: 24×`E0425`, 2×`E0599` `VampiricGlove`, 9×`E0609` for the four missing config fields and the new functions); the workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped (mirror: `E2E_SKIPPED ladder=failure`). One fmt red preceded it, **50424989010**: fmt `EXIT:1`, one rustfmt diff on a long assert, fixed with no behaviour change. GREEN: **50437403805** (head `41a943e`); baseline 57 intact, **63 passed** (60 runtime + 3 schema tests); clippy 0 warnings. Four intermediate runs were red for non-product reasons, each fixed from its own log: 50424989010 (fmt, one long assert), 50430133146 (fmt, the import wrap), 50432650592 (clippy `collapsible_match` on the tooltip arm, fixed by extracting `vampiric_glove_tooltip`), 50434816589 (e2e: the target id named a cow still in its death animation - "no entity 971" - so `vampire_cow` now waits for the corpse to leave and picks only a live cow).

**Hosted proof.** GitHub Actions run **50437403805** success on `test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (`ROUTE_RATIONALE=GH queued: GH queued backlog 22 >= 20; Cloudflare ineligible (platform boundary: cannot run cargo ladder/Minecraft e2e); Sengi unavailable (sengi health: credits-exhausted); Groundbox at capacity (active 1/10; queued 2); CircleCI token invalid/suspended`; the run was enqueued with the documented `GHSLICE_ADMISSION_BYPASS=1` operator override because the queue stayed at cap). Exact e2e lines: `vampiric target: cow id=960 health=10.0`; `attack 1 ok: {"alive":true,"health":2.0,"health_before":10.0,"hit":true,"ok":true,"target":960}`; `health 10.0 (~10.0) (merely carried: the glove heals nothing)`; `vampiric target: cow id=967 health=10.0`; `attack 1 ok: {"alive":true,"health":2.0,"health_before":10.0,"hit":true,"ok":true,"target":967}`; `health 11.0 (~11.0000) (worn: the hit heals the capped 1.0)`; `vampiric target: cow id=971 health=10.0`; `attack 1 ok: {"alive":false,"health":0.0,"health_before":2.0,"hit":true,"ok":true,"target":971}`; `health 10.399999618530272 (~10.4000) (worn: 2 HP dealt heals min(cap, ratio*2) = 0.4)`. Default `PASS` + `EXIT:0`. Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:trapped_chest[facing=north,type=single,waterlogged=false] at 45	202	46` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the glove phase carries its own `(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact (headless text assertions only - no visual claim). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50437403805/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.27.log` (`check-e2e-logs.py artifacts-e2e --strict` -> `logs=60 ok=60`; `artifacts` -> `logs=9 ok=9`).

**Package duty (hosted).** The workflow built the artifact two times: `BUILD1_SHA256 = BUILD2_SHA256 = 1553fc13216d883107bc1629862eb96932fa8c0b8b248e29d22ef47cc6836df1`, `BUILD_CMP=identical`, **105,155 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`; `package-fits.log` `7ec3f5b  made for` `FITS_EXIT=0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> **1/1 package(s) verified**, every row ok including `package matches the tree` ("every packed file is the tree's bytes").

## 0.2.28 — Flame Pendant: ignites the attacker, grants fire resistance, cooldown (flamependant, 2026-12-19)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (tools/e2e.sh launches the game with --headless and has no --offscreen or ctl screenshot leg), no frames, no visual claim

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full run=50467742914 runner_label=groundbox-2vcpu-ubuntu-2404 override=--backend); first tried github -> failed: admission refused circuit-open queue-stalled (no run created); fallback groundbox with GHSLICE_ADMISSION_BYPASS=1 at cap

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.28.log`. Scoped goal quoted from the
0.2.27 notes tail `## Next slice`: "the next single-rule wearable from the jar's remaining set, re-derived
at the gate from the jar inventory and the 26.3 branch … a candidate whose effect reads through `ctl
effects` or `ctl attribute` on an already-proved hook", re-derived at the gate from the jar inventory
(`unzip -l`: 54 distinct item models, 27 remaining after 18 wearables + 2 foods + the umbrella's 6
models + the egg) and the 26.3 branch. `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported
-> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main
(status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported
- not a new dispatch"; continuation slice). Merge state re-checked 2026-12-19: registry `main`'s newest
version is **0.2.23**, PR **#2947** OPEN carrying 0.2.27 (branch `submit/artifacts-0.2.24`, title
"Update artifacts 0.2.27"), so **0.2.28 verified unused**. Manifest re-cut 0.2.27 -> 0.2.28
(`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** The remaining-item
census (recorded in the gate log, read from `ModItems.java` at 14802e8) leaves three items whose rule is
a `ctl effects` read: `onion_ring` (HASTE after eating, but the pin exposes no item food/nutrition read
and the rule needs the restored food points), `withered_bracelet` (WITHER on the victim; `ctl effects`
reads the player only) and `flame_pendant`. Flame Pendant: `ModItems.java:294-306` `.component(
RETALIATION_EFFECTS, new RetaliationEffects(Optional.empty(), Optional.of(new FireEffect(
config.activationParams(), config.fireDuration, config.grantFireResistance)), Optional.empty()))`;
`ItemConfigs.java:517-545` `strikeChance` default **0.40** (`FRACTION` 0..=1), `fireDuration` default
**10 s** (`DURATION` 0..=72000), `grantFireResistance` default **true**, `cooldown` `defineCooldown(2)`
and `TriggerBasedDurabilityCategory(120)`. `RetaliationEffect.java:32-40`: on a hurt from a living
attacker, when the slot is not disabled or broken, `random.nextDouble() < strikeChance`; on a successful
`applyEffect` it `addCooldown(cooldown * 20)` and `hurtAndBreak(itemDamage)`. `FireEffect.java:54-62`:
only when the attacker is not fire immune, is attackable and `fireDuration > 0`; then (when granted)
`target.addEffect(new MobEffectInstance(FIRE_RESISTANCE, fireDuration * 20, 0, false, false, true))`
(no +19, unlike `MobEffectProvider`) and `attacker.igniteForSeconds(fireDuration)` (`setRemainingFireTicks
(seconds * 20)`). Tooltip keys `artifacts.tooltip.ability.retaliation_effects.fire.{chance,constant,
fire_resistance}` (en_us:395-397); item name `:445` "Flame Pendant"; texture
`assets/artifacts/textures/item/flame_pendant.png` sha256
`631d3c1f2ef65df4d98b2ea4b20f2b79305cc0f2ce6cb230284bb6e5e18bf122` (183 B, 16x16 4-bit colormap,
**identical** in the jar and the 26.3 branch). Jar inventory (13.2.5): `models/item/flame_pendant.json`,
the item texture, `textures/entity/wearable/flame_pendant.png` (client renderer; not carried) and
`data/artifacts/loot_table/items/flame_pendant.json` (not carried, as for 0.2.13-0.2.27). The 26.3 item
definition is a `minecraft:condition` on `artifacts:needs_repair` with a `flame_pendant_broken` variant;
the port carries the plain model (no wear state, deviation 3). Pin surfaces per part, all PRESENT:
`EntityRef::{fire_immune,permanently_invulnerable,set_remaining_fire_ticks}`,
`LivingRef::alive`, `Registrar::effect_key`, `LivingRef::{add_effect,equipment}`,
`PlayerRef::set_item_cooldown` + `ServerHost::item_cooldown_group`, and the `ctl effects` read.

**Design.** `runtime::Artifact::FlamePendant` (nineteenth `Loadout` slot),
`FLAME_PENDANT_EFFECT_ID` (`minecraft:fire_resistance`), `_AMPLIFIER` (0),
`_STRIKE_CHANCE_DEFAULT` (0.40), `_FIRE_DURATION_DEFAULT` (10), `_COOLDOWN_DEFAULT` (2),
`_DURATION_MIN/MAX` and `_STRIKE_CHANCE_MIN/MAX` (upstream's `ValueTypes` ranges),
`flame_pendant_fire_ticks` (seconds * 20), `flame_pendant_cooldown_ticks` (seconds * 20),
`flame_pendant_active`, `flame_pendant_ignites` (roll under the chance, attacker not fire immune,
attackable, positive duration) and `flame_pendant_tooltip`;
`ServerConfig::{flame_pendant_enabled,flame_pendant_strike_chance,flame_pendant_fire_duration,
flame_pendant_grant_fire_resistance,flame_pendant_cooldown}` (parsed, clamped, formatted and
round-tripped), the tooltip arm and `generates_as_loot` following its switch. The glue records a hit
from a living attacker in `living_incoming_damage` and resolves it at the wearer's next tick (the
static hook's level random can answer `None`, the Shock Pendant's recorded reason): roll on the level
random, check the attacker through the pin's fire-immune/attackable predicates, add
`ActiveEffect::new(fire_resistance, 200, 0, false, false, true)` when configured, set the attacker's
remaining fire ticks, then start the item's own cooldown (the vanilla use path skips an item on
cooldown, which is the in-game readback). Content: `assets/artifacts/items/flame_pendant.json`,
`models/item/flame_pendant.json`, the upstream texture, the lang line, the creative-tab entry and
`data/artifacts/horizon/item/flame_pendant.json` (stick template, `max_stack_size` 1, rarity rare,
fire-resistant). Not carried (deviation 3): the wear (120) and the broken model variant.

**TDD (hosted, red first).** RED hosted run **50458489803** (head `1cb1c40`): fmt `EXIT:0`; unit
`EXIT:101` with exactly the designed errors (35: 19×`E0425` for the missing constants and functions,
6×`E0599` `FlamePendant`, 10×`E0609` for the missing config fields); the workflow gates e2e on the
ladder (`needs: ladder`), so that run's e2e job was skipped. Intermediate reds: **50459530253** (ladder
green, e2e failure: `FAIL: the pendant equipped while its 2 s hurt cooldown was active` - the resolver
never set the item cooldown) and **50464015860** (the same after the e2e cooldown was widened to 10 s;
the root cause was the missing glue write, fixed with `set_item_cooldown`). GREEN: **50464968683**;
baseline 63 intact, **66 passed** (63 runtime + 3 schema tests); clippy 0 warnings. The final run
**50467742914** repeated the green after the README's test-count line was corrected.

**Hosted proof.** GitHub Actions run **50467742914** success on `test/github-actions-artifacts`,
`ROUTE_DECISION backend=groundbox kind=full run=50467742914 runner_label=groundbox-2vcpu-ubuntu-2404
override=--backend` (`ROUTE_RATIONALE=forced override --backend groundbox (route said github)`; GitHub
was circuit-open after a queue stall and Groundbox was at cap, so the documented
`GHSLICE_ADMISSION_BYPASS=1` operator override was used, as at 0.2.27). Exact e2e lines:
`fire_resistance amplifier 0, duration 94t (vanilla control: ctl effect is readable)`;
`no fire_resistance (vanilla control cleared)`; `no fire_resistance (merely carried: no effect)`;
`no fire_resistance (a fire-immune attacker is not ignited: no fire resistance)`;
`fire_resistance amplifier 0, duration 176t (worn: the pendant grants fire resistance after a hit)`;
`worn: fire resistance 175t (200 at grant)`; `attacker ignited: Fire 0 -> 173t`;
`hurt cooldown: right click did not equip the pendant (on cooldown)`;
`hurt cooldown over: right click equipped the pendant`. Default `PASS` + `EXIT:0`. Inverted SELFTEST:
`FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed
minecraft:chest[facing=south,type=single,waterlogged=false] at 43	202	42` + `EXIT:1` (the run exits
at the first inversion, as every SELFTEST run does; the flame phase carries its own
`(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact (headless text
assertions only - no visual claim). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-50467742914/`; legs copied to
`ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.28.log`
(`check-e2e-logs.py artifacts-e2e --strict` -> `logs=62 ok=62`).

**Package duty (hosted).** The workflow built the artifact two times:
`BUILD1_SHA256 = BUILD2_SHA256 = 69d9987a513f8db46fb36dd55feb344abd75660102629e15899dd7a8c50e3d68`,
`BUILD_CMP=identical`, **109,520 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`; `package-fits.log`
`EXIT:0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to
`ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` ->
**1/1 package(s) verified**, every row ok including `package matches the tree` ("every packed file is
the tree's bytes").

## Next slice

- **Family:** the next wearable from the jar's remaining set (26 item models left), re-derived at the
  gate from the jar inventory and the 26.3 branch: the remaining `ctl effects` reads are exhausted
  (`onion_ring` needs the restored food points, which the pin cannot read from an item; the
  `withered_bracelet`'s WITHER lands on the victim, which `ctl effects` cannot read), so the next
  expressible single rule is `artifacts:pickaxe_heater`'s auto-smelt: a mined block's drops are
  replaced by their smelting result while the heater is worn (`ModItems.java:531-537`,
  `ModDataComponents.AUTO_SMELT`), on the already-proved block-break path.
- **Why it fits the tier:** one pure mapping rule (drop -> smelting result) plus one config block,
  as every slice since 0.2.13.
- **In-game assertion:** `/setblock` an `minecraft:iron_ore` at a known position, mine it with the
  heater carried -> `ctl inventory` holds `minecraft:raw_iron` 1; wear the heater, mine another ->
  `minecraft:iron_ingot` 1 and no `minecraft:raw_iron`, with `SELFTEST=1` inverting the ingot read to
  `EXIT:1`.

## 0.2.29 — Pickaxe Heater: an ore's raw drop is smelted while worn (pickaxeheater, 2026-12-19)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (tools/e2e.sh launches the game with --headless and has no --offscreen or ctl screenshot leg), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; admission refused circuit-open queue-stalled, so the run was created with the canonical template fallback `gh workflow run`); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.29.log`. Scoped goal quoted from the 0.2.28 notes tail `## Next slice`: "the remaining `ctl effects` reads are exhausted (`onion_ring` needs the restored food points, which the pin cannot read from an item; the `withered_bracelet`'s WITHER lands on the victim, which `ctl effects` cannot read), so the next expressible single rule is `artifacts:pickaxe_heater`'s auto-smelt ... on the already-proved block-break path", re-derived at the gate from the jar inventory (`unzip -l`: `models/item/pickaxe_heater.json`, the item texture, the wearable layers, `loot_table/items/pickaxe_heater.json`) and the 26.3 branch. `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-19: registry `main`'s newest version is **0.2.23**, PR **#2947** OPEN carrying 0.2.28 (branch `submit/artifacts-0.2.24`, title "Update artifacts 0.2.28"), so **0.2.29 verified unused**. Manifest re-cut 0.2.28 -> 0.2.29 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e8` (MIT).** Pickaxe Heater: `ModItems.java:531-537` `.equipable(SoundEvents.ARMOR_EQUIP_IRON).durability(config.durability).damageOnOreMined(config.durability.damagePerOreMined).component(ModDataComponents.AUTO_SMELT.get(), config.enabled)`; `ItemConfigs.java:746-768` `PickaxeHeater.enabled` default **true** (`defineEnabled`, syncToClients), inner `Durability` `super(256)` with `damagePerOreMined` default **1**. `ArtifactHooks.applySmeltOresAbility` (`:186-206`): when the wearer has the AUTO_SMELT component, the broken block `state.is(ModTags.ORES)` (`#c:ores`) and the drop `original.is(ModTags.RAW_MATERIALS)` (`#c:raw_materials`), it looks up the **smelting** recipe for the drop, assembles it, adds the recipe's experience to the block's dropped experience and returns `smeltingResult.copyWithCount(smeltingResult.getCount() * original.getCount())`. The NeoForge call site (`ArtifactHooksNeoForge.java:93-100`) runs it on every `BlockDropsEvent` drop and adds the collected experience to `event.getDroppedExperience()`. Tooltip `artifacts.tooltip.ability.auto_smelt` (en_us: "Automatically smelts mined ores"), the AUTO_SMELT component's description; item name "Pickaxe Heater"; texture `assets/artifacts/textures/item/pickaxe_heater.png` sha256 `19c7b8afa5865e5dd47c7f1113f2074f9ff5c8068054f1952a781e1429275366` (357 B, **identical** in the jar and the 26.3 branch). The 26.3 item definition is a `minecraft:condition` on `artifacts:needs_repair` with a `pickaxe_heater_broken` variant; the port carries the plain model (no wear state, deviation 3). Pin surfaces per part, all PRESENT: `Hooks::block_drops` (`BlockDropsEvent` with `breaker_entity`, `state`, `drops: Vec<ItemDrop>`, `experience`), `LevelHost::block_in_tag` for `c:ores`/`minecraft:ores`, `ItemStack::{item,count,new}`.

**Design.** `runtime::Artifact::PickaxeHeater` (twentieth `Loadout` slot), `PICKAXE_HEATER_SMELTING` (the carried vanilla table: raw iron -> iron ingot, raw gold -> gold ingot, raw copper -> copper ingot, each result count 1), `pickaxe_heater_active` (worn and enabled), `smelted_drop` and `auto_smelted_count` (result count times drop count, saturating), `ServerConfig::pickaxe_heater_enabled` (parsed, formatted and round-tripped), the tooltip line and `generates_as_loot` following its switch. The glue resolves the table's item keys once at registration and answers `block_drops`: when the breaker entity's cached loadout has an enabled heater and the block is in `c:ores` (or vanilla `minecraft:ores` when no convention tag is present), each drop whose item is a table raw material becomes `ItemStack::new(result, result_count * count)`. Not carried (deviation 3): the wear (256, 1 per ore mined), the broken model variant and the smelting experience (the `block_drops` host has no level random for the fractional part).

**TDD (hosted, red first).** The first red run, **50472146246** (head `2a4c172`), was an fmt red (`EXIT:1`: one blank line and one long assert), fixed with no behaviour change. RED: **50474793188** (head `562f91f`): fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (22: 5x `E0599` `PickaxeHeater`, 5x `E0425` `smelted_drop`, 3x `E0425` `auto_smelted_count`, 4x `E0425` `pickaxe_heater_active`, 5x `E0609` `pickaxe_heater_enabled`); the workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped (mirror: `E2E_SKIPPED ladder=failure`). GREEN: **50486667324** (head `3e5c68e`); baseline 66 intact, **69 passed** (66 runtime + 3 schema tests); clippy 0 warnings. The in-game leg took three hosted iterations, each fixed from its own log: **50475749380** (the ore was mined but the drop had not reached the inventory: the leg now stands on the drop), **50480911541** (the `ctl state` game_mode read was not the player's mode: replaced by an `execute if entity @s[gamemode=survival]` predicate) and **50483841163** (the right click was captured by a chest screen: the chests from the loot phase are cleared and the player looks at the sky before equipping).

**Hosted proof.** GitHub Actions run **50486667324** was the first full green (head `3e5c68e`); the final record is run **50489767884** (head `1c47835`), success on `test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (admission refused circuit-open queue-stalled, so the runs were created with the canonical template fallback `gh workflow run`). Exact e2e lines (the heater leg, final run):

```
after the break at 1 201 0: block minecraft:air, inventory {"minecraft:beef":4,"minecraft:diamond_pickaxe":1,"minecraft:leather":4,"minecraft:raw_iron":1}
carried: raw_iron 1, iron_ingot 0 (no smelting)
after the break at 2 201 0: block minecraft:air, inventory {"artifacts:pickaxe_heater":1,"minecraft:diamond_pickaxe":1,"minecraft:iron_ingot":1}
worn: raw_iron 0, iron_ingot 1 (the ore's drop was smelted)
after the break at 3 201 0: block minecraft:air, inventory {"minecraft:diamond_pickaxe":1,"minecraft:raw_iron":1}
taken off: raw_iron 1 (no smelting without the heater)
```

Default `PASS` + `EXIT:0` (the PASS summary line is the harness's own long line; the heater leg's lines above are the assertion record). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=north,type=single,waterlogged=false] at 44	202	46` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the heater phase carries its own `(selftest, must fail)` inversion in the same shape). No `e2e-shots` artifact (headless text assertions only - no visual claim). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50486667324/` and `run-50489767884/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.29.log` from the final run (`check-e2e-logs.py artifacts-e2e --strict` -> `logs=64 ok=64`; `artifacts` -> `logs=9 ok=9`).

**Package duty (hosted).** Run 50489767884: `BUILD1_SHA256 = BUILD2_SHA256 = ffc53e29a8949ab6a96563670097602c1c4e9bea8cd0361c2cd483ded804318b`, `BUILD_CMP=identical`, **114,226 B**, pin `7ec3f5b…`; `package-check.log` `artifacts 0.2.29 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)` `EXIT:0`; `package-fits.log` `7ec3f5b  made for` `EXIT:0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> **1/1 package(s) verified**, every row ok including `package matches the tree` ("every packed file is the tree's bytes"). The first green package was `cbc356af074ca00ceaa1f27087d3920826aa8a6bda45cb14f262d6e9b29142f0` (112,350 B) from run 50486667324; it failed only `package matches the tree` (`differs: README.md`, the recorded prepare-subset class), so the port README was committed to the branch (`1c47835`) and the rebuild run above deployed the final package.


## Next slice

- **Family:** the next wearable from the jar's remaining set (25 item models left), re-derived at the
  gate from the jar inventory and the 26.3 branch. The next single rule with a pin readback is
  `artifacts:rooted_boots` (`REPLENISH_HUNGER_ON_GRASS`): the pin exposes `player_food`,
  `player_set_food_level` and `player_needs_food`, and `ctl state` reads the food level.
- **Why it fits the tier:** one pure hunger rule on the already-proved `player_tick_post` path plus
  one config block.
- **In-game assertion:** drain the player's food with a hunger effect, stand on a grass block:
  while the boots are carried the food level stays, while they are worn it rises every tick up to
  the upstream threshold; `SELFTEST=1` inverts the rise to `EXIT:1`.

## 0.2.30 — Rooted Boots: hunger replenished while worn on grass (rootedboots, 2026-12-19)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 38eaa256c319ec6ce0d2f37e2c26c78174664fdd12bdf6e5c25c1e42111648a3, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full run=50538680586 runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.30.log`. Scoped goal quoted from the
0.2.29 notes tail `## Next slice`: "the next single rule with a pin readback is
`artifacts:rooted_boots` (`REPLENISH_HUNGER_ON_GRASS`): the pin exposes `player_food`,
`player_set_food_level` and `player_needs_food`, and `ctl state` reads the food level", re-derived
at the gate from the jar inventory (`unzip -l`: the item model and texture, the wearable layer,
`loot_table/items/rooted_boots.json`, the block tag) and the 26.3 branch `14802e85`.
`licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable");
`dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish
an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new
dispatch"; continuation slice). Merge state re-checked 2026-12-19: registry `main`'s newest version
is **0.2.29** (sha256 `ffc53e29…`), no open artifacts PR -> **0.2.30 verified unused**. Manifest
re-cut 0.2.29 -> 0.2.30 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** Rooted Boots:
`ModItems.java:637-649` `.equipable(SoundEvents.ARMOR_EQUIP_LEATHER).durability(config.durability)
.component(ModDataComponents.REPLENISH_HUNGER_ON_GRASS.get(), new ReplenishHungerOnGrass(
config.enabled, config.hungerReplenishingDuration, config.durability.damagePerFoodPoint))
.component(ModDataComponents.POST_EATING_PLANT_GROWTH.get(), config.growPlantsAfterEating)`;
`ItemConfigs.java:796-812` `enabled` default true, `hungerReplenishingDuration` (DURATION) default
**10 s**, `growPlantsAfterEating` default true, inner `Durability` `super(20 * 20)` = **400**,
`damagePerFoodPoint` default 1. `ReplenishHungerOnGrass.Ticker.wornTick`: worn, not disabled or on
cooldown, non-cosmetic, a **ServerPlayer**, `player.onGround()`, `needsFood()`,
`entity.tickCount % (Math.max(1, duration) * 20) == 0`, `getBlockStateOn().is(ModTags.ROOTED_BOOTS_GRASS)`
-> `FoodData.eat(1, 0.5F)`, `PostEatingEffect.applyEffects(entity, 1)`, the eat sound,
`slot.hurtAndBreak(itemDamage)`. `ModTags.java:22` is the block tag; the 26.3 generated
`rooted_boots_grass.json` lists grass_block, moss_block, moss_carpet, dirt_path, podzol - identical
to the carried file (and to the jar's). Texture `rooted_boots.png` sha256
`5a85c9978931d9bcea24778cff1fad3ba898aec35703288dab3b308a57bac0cf` (223 B in the jar, identical
bytes in the 26.3 branch and carried). The 26.3 item definition is a `minecraft:condition` on
`artifacts:needs_repair`; the port carries the plain model (no wear state, deviation 3).

**Design.** `runtime::Artifact::RootedBoots` (21st `Loadout` slot),
`ROOTED_BOOTS_HUNGER_REPLENISHING_DURATION_{DEFAULT,MIN,MAX}`,
`ROOTED_BOOTS_GRASS_TAG`, `ROOTED_BOOTS_NUTRITION` (1), `ROOTED_BOOTS_SATURATION_MODIFIER` (0.5),
`rooted_boots_active`, `rooted_boots_interval_ticks` (`max(1, seconds) * 20`),
`rooted_boots_ticks_on_interval`, `rooted_boots_replenishes` (the whole wornTick condition) and
`after_rooted_boots_eat` (`FoodData.eat`'s food +1 capped at 20, saturation +1 capped at the new
food); `ServerConfig::{rooted_boots_enabled, rooted_boots_hunger_replenishing_duration}` (parsed,
clamped, formatted and round-tripped), the tooltip line and `generates_as_loot` following its
switch. The glue answers `player_tick_post`: the worn loadout -> enabled boots ->
`on_ground`/`needs_food`/`food` reads -> position -> level -> the block at the feet
(`Entity.getBlockStateOn`, floored `y - 1.0E-5`) -> `block_in_tag` of the grass tag -> on the
interval, `set_food_level` + `set_saturation`. Content: `assets/artifacts/{items,models/item}`,
the upstream texture, the lang line, the creative-tab entry, `data/artifacts/horizon/item/rooted_boots.json`
and `data/artifacts/tags/block/rooted_boots_grass.json`.

**Measured pin deviation (the interval clock).** Upstream tests the wearer's `tickCount`. The pin's
`entity_tick_count` answers only mobs, item entities, orbs and minecarts and **returns None for a
player** (`native_entity_state.rs:525-535`), so the first hosted attempt (run 50534899705)
replenished nothing. The port reads the level's game time instead (`LevelRef::game_time`,
`Level.getGameTime`, the same 20-ticks-per-second clock): the period is identical, only the phase
offset differs from upstream's per-entity count.

**TDD (hosted, red first).** RED hosted run **50497587694**: unit `EXIT:101` with exactly the
designed errors (**26**: 21x `E0425`, 4x `E0599` `RootedBoots`, 1x `E0609` the config field); the
workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped. One fmt red
**50500427595** (one rustfmt diff on the config arm), fixed with no behaviour change. One glue red
**50503432603**: 5x `E0599` on the `ServerHost` methods; the calls are the SDK's generated handle
extensions instead (`entity.on_ground/position/level/tick_count(host)`,
`level.block_state(host, pos)`). Then **50534899705**: ladder green (70 passed), e2e red -
`worn: food 10 -> 10 (+0 in 100 ticks)`; the root cause above. Then **50537111762**: e2e red at the
drain (`the hunger drain left food 13, wanted <= 12`) because the worn boots replenished during the
drain helper's settle; the harness now drains before wearing. GREEN: **50538680586**; **70 passed**
(67 runtime + 3 schema tests), clippy **0 warnings**, fmt `EXIT:0`.

**Hosted proof.** GitHub Actions run **50538680586** success on `test/github-actions-artifacts`,
`ROUTE_DECISION backend=github kind=full run=50538680586 runner_label=ubuntu-24.04`
(`ROUTE_RATIONALE=GH queued: active 22 >= limit 20; Cloudflare ineligible (platform boundary:
cannot run cargo ladder/Minecraft e2e); Sengi unavailable (credits-exhausted); Groundbox
unavailable (quota-exhausted); CircleCI token invalid/suspended`). Exact e2e lines:

```
drained: food 13, saturation 0.0
carried: food 13 -> 13 (no replenish)
drained: food 10, saturation 0.0
worn: artifacts:rooted_boots
diag: {"chat":["Player69038 has the following entity data: 1b"],"ok":true} | {"chat":["Test passed"],"ok":true}
worn: food 11 -> 16 (+5 in 100 ticks), saturation 1.0 -> 6.0
worn at full: food stayed 20 (needsFood gates the replenish)
screenshot: rooted-boots-grass.png (worn boots on grass, food 20)
drained: food 14, saturation 0.0
stone floor: food 14 -> 14 (no replenish)
```

Default `PASS` + `EXIT:0` (the summary ends "the worn Rooted Boots replenish hunger on grass (one
point per second, capped at 20) while a carried pair, a stone floor and the disabled control
replenish nothing"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent
(selftest, must fail): observed minecraft:chest[facing=east,type=single,waterlogged=false] at 42	202	44`
+ `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the boots phase
carries its own `(selftest, must fail)` inversion in the same shape). The one captured frame
`rooted-boots-grass.png` (1280x720, sha256 `38eaa256…48a3`) was read-open: it shows the
first-person view down at the grass block under the crosshair, the Rooted Boots in the off-hand
slot and a full hunger bar - agreeing with the parsed lines above; verdict in
`ports/_shared/evidence/artifacts/shots-50538680586/visual-verdict.txt`, the PNG deleted after the
verdict (the manifest keeps the hash). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-50538680586/`.

**Package duty (hosted).** `BUILD1_SHA256 = BUILD2_SHA256 = d8c11281a6fc625de405d8cbff4a3d110fc8cdb7a4d470db0d109ffd109b93b5`,
`BUILD_CMP=identical`, **118,770 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`;
`package-fits.log` `7ec3f5b  made for` `FITS_EXIT=0`; `gh-slice.sh mirror` verified it against
`package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod`
(`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

## Next slice

- **Family:** the next wearable from the jar's remaining set, re-derived at the gate from the jar
  inventory and the 26.3 branch. The leading candidate is `artifacts:chorus_totem`: 26.3
  `ModItems.java` gives it `DEATH_PROTECTION` (clear all effects, random teleport 32, heal
  `healthRestored` default 9), and the pin exposes both `living_incoming_damage` (cancel) and
  `living_random_teleport` plus `PlayerRef::set_health`.
- **Why it fits the tier:** one pure death-protection rule on the already-proved hurt path plus one
  config block.
- **In-game assertion:** wear the totem, apply a known effect and read the position, `/damage @s 100`:
  the player stays alive at the restored health, `ctl effects` is empty and the position changed;
  carried, the same hit kills; `SELFTEST=1` inverts the alive read to `EXIT:1`.

## 0.2.31 — Chorus Totem: a fatal hit is replaced by a random teleport and a heal (chorustotem, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 2 frame(s), sha256 14aba876cf3c93f68a848463af3143506cef7c4d605b0a94955a610e6dbf4d5e 7333a617cea8e41c4a9bc0532c2220c69cc0c4d0b662634f8572811dbc8d82c5, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: the gate commands were run in this session (2026-12-20): `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-19/20 with `gh`: registry `main`'s newest `mods/artifacts.toml` version is **0.2.30** (sha256 `d8c11281…b93b5`), no open artifacts PR -> **0.2.31 verified unused**. Manifest re-cut 0.2.30 -> 0.2.31 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** Chorus Totem: `ModItems.java:423-437` `.equipable().component(EQUIPABLE_TOTEM, new EquipableTotem(config.enabled)).delayedComponent(DEATH_PROTECTION, config.enabled, _ -> new DeathProtection(List.of(new ClearAllStatusEffectsConsumeEffect(), new TeleportRandomlyConsumeEffect(32, true), new HealConsumeEffect(config.healthRestored))))`; `ItemConfigs.java:245-260` `enabled` default true and `healthRestored` `ValueTypes.NON_NEGATIVE_INT` default **9**. `EquipableTotem.findTotem` takes the first equipped totem carrying DEATH_PROTECTION; `LivingEntityMixin.checkTotemDeathProtection` (HEAD, cancellable) replaces vanilla's check when the killing damage is **not** in `#minecraft:bypasses_invulnerability`: setHealth(1), `deathProtection.applyEffects(copy, self)`, the totem shrinks by one, the entity event broadcasts. `#minecraft:bypasses_invulnerability` at 26.3 is `out_of_world` + `generic_kill` (the prepared root's `damage-tags.json`). The 26.3 `TeleportRandomlyConsumeEvent` path (`horizon-world/src/teleport_consume.rs`) draws x, y, z from the level stream as `(random.nextDouble() - 0.5) * diameter` around the user, up to **16 attempts**, then vanilla's landing search. Jar inventory (13.2.5): `models/item/chorus_totem.json`, `textures/item/chorus_totem.png` (227 B), `textures/entity/wearable/chorus_totem.png` (client renderer, not carried), `loot_table/items/chorus_totem.json`; the 26.3 branch has the item json, the model and the loot table too. The item texture sha256 `fb51266f…5d31` is identical in the jar, the 26.3 branch and the carried asset.

**Design.** `runtime::Artifact::ChorusTotem` (22nd `Loadout` slot), `CHORUS_TOTEM_HEALTH_RESTORED_{DEFAULT,MIN,MAX}`, `BYPASSES_INVULNERABILITY` + `bypasses_invulnerability`, `chorus_totem_active`, `chorus_totem_protects`, `after_chorus_totem`, `CHORUS_TOTEM_TELEPORT_{DIAMETER,ATTEMPTS}` and `teleport_target` (vanilla's draw order and offset), `ServerConfig::{chorus_totem_enabled, chorus_totem_health_restored}` (parsed, clamped, formatted and round-tripped), the tooltip line (`artifacts.tooltip.ability.equipable_totem.teleport`: "A fatal hit teleports you somewhere else instead") and `generates_as_loot` following its switch. The glue answers **`living_death`** (cancel): the exact lethal moment, handed a server host and the killing source; the worn off-hand totem is read directly, health set to 1, `remove_all_effects`, up to 16 attempts drawing x/y/z from `LevelRef::with_random` and calling `LivingRef::random_teleport(teleport_target(position, rolls), None)`, then `set_health(after_chorus_totem(healthRestored))` (the pin's `living_heal` refuses a dying entity; `set_health` is the documented revive) and the off-hand totem emptied. A cancelled death leaves the written health and suppresses loot and the death message. Content: `assets/artifacts/items/chorus_totem.json`, `models/item/chorus_totem.json`, the upstream texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/chorus_totem.json` (stick template, `max_stack_size` 1, rarity rare, fire-resistant).

**TDD (hosted, red first).** RED run **50546971491**: fmt `EXIT:0`; unit `EXIT:101` with exactly the new test's missing symbols (26 errors: `CHORUS_TOTEM_HEALTH_RESTORED_DEFAULT`/`_MIN`, `ChorusTotem` x6, `bypasses_invulnerability` x4, `chorus_totem_protects` x5, `after_chorus_totem` x2, `chorus_totem_active` x4, config fields x2); e2e skipped by the `needs: ladder` gate. Intermediate reds recorded: **50545585661** fmt-only (one assert wrap on the new test); **50546002963** two glue compile errors (`host.living` takes `EntityRef`, not `u32`; `LivingRef` has no `position` - both fixed to `host.entity`/`entity.position`); **50547933376** ladder green (70 passed) but e2e red at the carried phase - the harness expected screen `death` while the pin's label is `dead`, and `time 6000` was refused (`time set 6000` is the command); **50549917037** ladder red on the teleport rolls (`(f64, f64, f64)` vs `[f64; 3]`). GREEN: **50551189166**; baseline 70 intact, **71 passed** (68 runtime + 3 schema tests); clippy **0 warnings**, fmt `EXIT:0`.

**Hosted proof.** GitHub Actions run **50551189166** success on `test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`; `ROUTE_ADMISSION backend=github allowed=yes reason=queue-backlog-bypassed (running 14/20 queued 25/20; GHSLICE_ADMISSION_BYPASS=1)` - the documented operator bypass, since the campaign keeps the queue at its cap by design. Exact e2e lines:

```
carried: the fatal hit killed the player (death screen)
worn: artifacts:chorus_totem
speed amplifier 0, duration 592t (the known effect is on before the hit)
no speed (the totem cleared the effects)
worn: survived at health 10.0, effects cleared, position [0.5,201.0,0.5] -> [12.365215404714576,201.0,7.530313400827513]
worn: the totem was consumed
```

Default `PASS` + `EXIT:0`. Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=east,type=single,waterlogged=false] at 42	202	43` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the totem phase carries its own `(selftest, must fail)` inversion in the same shape). The two captured frames were read-open against the parsed lines: `chorus-totem-saved.png` (`14aba876…4d5e`) shows the chat's gave/speed/100-damage lines, five hearts (10 HP) and no speed icon; `rooted-boots-grass.png` (`7333a617…82c5`) shows the boots in the off hand over grass at full bars. Verdict in `ports/_shared/evidence/artifacts/shots-50551189166/visual-verdict.txt`; the PNGs were deleted after the verdict (the manifest keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50551189166/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.31.log` (`check-e2e-logs.py artifacts-e2e --strict` -> `logs=66 ok=66`).

**Package duty (hosted).** `BUILD1_SHA256 = BUILD2_SHA256 = 34474f51ebdfdff5d157fa957231f1647b3c629c104f5d570cede30c20bd46a4`, `BUILD_CMP=identical`, **123,499 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`; `package-fits.log` `FITS_EXIT=0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Gaps.** The teleport sound and directional particles (no readback; the pin's consume path plays them, the `random_teleport` handle does not), the totem-use statistic/advancement/vibration and the wearable renderer are not carried. The totem is consumed like upstream (one totem per save).

## Next slice

- **Family:** the next wearable from the jar's remaining set, re-derived at the gate from the jar inventory and the 26.3 branch. The `unzip -l` census of 2026-12-20 leaves 31 model names (23 distinct wearables plus the umbrella's five sub-models, the mimic spawn egg and its gui model). Several leading candidates bind to upstream's own attributes, which the pin cannot register (`cross_necklace` -> `ModAttributes.INVINCIBILITY_TICKS`, `running_shoes` -> `SPRINTING_SPEED`/`SPRINTING_STEP_HEIGHT`, `golden_hook` -> `ENTITY_EXPERIENCE`; the 0.2.16 Steadfast Spikes slip-resistance precedent), so the gate must pick among the rest (`snowshoes`, `strider_shoes`, `helium_flamingo`, `warp_drive`, `thorn_pendant`, ...) by the one whose rule reads through a pin surface.
- **Why it fits the tier:** each is one item + one pure rule on an already-proved path (worn slot, tick or hurt hooks), as every slice since 0.2.13.
- **In-game assertion (shape, the exact one decided at the gate):** carry vs wear the item, drive the rule's trigger with `ctl`, assert the parsed readback (attribute, effect, block or inventory), and invert it under `SELFTEST=1` to `EXIT:1`.

## 0.2.32 — Strider Shoes: hot floor damage is cancelled while worn (stridershoes, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 3 frame(s), sha256 e0600481316feb0ea6619d0b3a3a20d02d6b5e97b45b299dadc012e62de17480 b5b302a883ce8de2f9274933867c254242976e30970e48478c93e5042f21b788 82bb71cbf6e316171cc9457963367a908b359629fbdfb13bfacbf851fe836f2c, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.32.log`. Scoped goal quoted from the 0.2.31 notes tail `## Next slice`: "the next wearable from the jar's remaining set ... by the one whose rule reads through a pin surface", re-derived at the gate from the jar inventory (`unzip -l`: 54 `models/item` names; `models/item/strider_shoes.json`, its texture, `loot_table/items/strider_shoes.json`) and the 26.3 branch `14802e85`. `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-20: registry `main`'s newest version is **0.2.31** (sha256 `34474f51…46a4`, the delivered package), no open artifacts PR -> **0.2.32 verified unused**. Manifest re-cut 0.2.31 -> 0.2.32 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** Strider Shoes: `ModItems.java:650-663` `.equipable(ARMOR_EQUIP_LEATHER).durability(config.durability).damageOverTime(damagePerSecondActive, EntityCondition.ON_LAVA).component(FLUID_COLLISION, new FluidCollision(config.enabled, Optional.of(FluidTags.LAVA), EntityCondition.SNEAKING)).component(DAMAGE_IMMUNITY, new DamageImmunity(config.cancelHotFloorDamage, DamageTypeTags.BURN_FROM_STEPPING, EntityCondition.ALWAYS))`; `ItemConfigs.java:992-1012` `enabled` default **true** ("Whether the Strider Shoes allow sneaking on lava"), `cancelHotFloorDamage` default **true** ("Whether the Strider Shoes make the wearer immune to hot floor damage"), durability `super(1800)` with `damagePerSecondActive` 1. `DamageImmunity` is applied by `LivingEntityMixin.isInvulnerableTo` (ModifyReturnValue): `original || ability.condition().test(entity) && source.is(ability.tag())`, so the hit is refused entirely; the port answers the same question at `living_incoming_damage` with `Flow::Cancel`, exactly as the Shock Pendant's `#minecraft:is_lightning` cancel. 26.3's `#minecraft:burn_from_stepping` (`/home/adlf/Desktop/horizon/.local/horizon-client/26.3/data/minecraft/tags/damage_type/burn_from_stepping.json`) is exactly `minecraft:campfire`, `minecraft:hot_floor`, `minecraft:sulfur_cube_hot`. Texture `assets/artifacts/textures/item/strider_shoes.png` sha256 `824d6aeb0cc78f3802531c4cafb19816074f19bb23ab1abd43f3c4e8d8f9853e` (identical in the jar and the 26.3 branch). The 26.3 item definition is a `minecraft:condition` on `artifacts:needs_repair`; the port carries the plain model (no wear state, deviation 3).

**Design.** `runtime::Artifact::StriderShoes` (23rd `Loadout` slot), `HOT_FLOOR_DAMAGE_TYPES` (the carried tag list above), `is_hot_floor`, `strider_shoes_active`, `blocks_damage` extended with the shoes' branch, `ServerConfig::{strider_shoes_enabled, strider_shoes_cancel_hot_floor_damage}` (parsed, formatted and round-tripped), the tooltip line (`artifacts.tooltip.ability.damage_immunity.burn_from_stepping`: "Grants protection against hot floor damage") and `generates_as_loot` following its switch. No new glue path: the existing `living_incoming_damage` cancel reads the cached worn loadout. Content: `assets/artifacts/{items,models/item}`, the upstream texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/strider_shoes.json`. Not carried (deviation 3 and the pin's surface): the lava-walking half (`FLUID_COLLISION`, no fluid collision surface), the lava damage over time, the wear (1800) and the broken model variant.

**TDD (hosted, red first).** RED run **50564862659** (head `af8e761`): fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (**19**: 6x `E0599` `StriderShoes`, 6x `E0425` `is_hot_floor`, 3x `E0425` `strider_shoes_active`, 2x `E0609` `strider_shoes_enabled`, 2x `E0609` `strider_shoes_cancel_hot_floor_damage`); the workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped. Intermediate reds: **50565755889** fmt red (one long line in the config arm), fixed with no behaviour change; **50566677962** unit red after fmt (two older count pins, `pickaxe_heater_smelting_matches_upstream` and `rooted_boots_replenishes_hunger_matches_upstream`, still asserted `Artifact::ALL.len() == 22`; every count pin now reads 23); **50567361280** clippy red (`collapsible_match` on the tooltip arm's nested if; collapsed into the arm guard). GREEN: **50568029539**; baseline 71 intact, **72 passed** (69 runtime + 3 schema tests), clippy **0 warnings**, fmt `EXIT:0`.

**Hosted proof.** GitHub Actions run **50568029539** success on `test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`, `ROUTE_ADMISSION backend=github allowed=yes reason=github-ok (running 14/20 queued 19/20)`. Exact e2e lines (the Strider Shoes leg):

```
drained: food 6, saturation 0.0
carried: health 20 -> 17 (hot floor hurts)
worn: artifacts:strider_shoes
worn: health stayed 20 (hot floor cancelled)
worn: a magic hit still hurts (20 -> 17)
worn on magma: health stayed 20 (the game's own hot floor source)
screenshot: strider-shoes-magma.png (worn shoes over magma)
```

Default `PASS` + `EXIT:0` (the summary ends "...and the worn Strider Shoes cancel hot floor damage while a carried pair does not and a magic hit still hurts"). Inverted SELFTEST: `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the shoes phase carries its own `(selftest, must fail)` inversion in the same shape). Three frames were captured (`SHOT_GATE=PASS frames=3`) and read-open: `strider-shoes-magma.png` (`e0600481…7480`) shows the magma block under the crosshair, the shoes in the off-hand slot, full hearts, and the chat's "Target is invulnerable to the given damage type" beside the landed magic hit; `rooted-boots-grass.png` (`b5b302a8…b788`) and `chorus-totem-saved.png` (`82bb71cb…6f2c`) agree with their parsed lines. Verdict in `ports/_shared/evidence/artifacts/shots-50568029539/visual-verdict.txt`; the PNGs were deleted after the verdict (the manifest keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50568029539/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.32.log` (`check-e2e-logs.py artifacts-e2e --strict` -> `logs=68 ok=68`).

**Package duty (hosted).** `BUILD1_SHA256 = BUILD2_SHA256 = 038870660402410f2ee797966a21767ef04b34e320cf07826555168ab24afe27`, `BUILD_CMP=identical`, **125,978 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`; `package-fits.log` `7ec3f5b  made for` `FITS_EXIT=0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt` in the run evidence); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Gaps.** The lava-walking (sneaking on lava), the lava damage over time, the wear (1800) and the broken model variant are not carried. The sneaking-on-lava rule stays `blocked(no fluid collision surface)` and is re-checked at the next pin.

## Next slice

- **Family:** the next wearable from the jar's remaining set, re-derived at the gate from the jar inventory and the 26.3 branch. After 0.2.32 the census leaves 30 model names. The remaining single rules that read through a pin surface are the enchantment-level ones (`lucky_scarf` -> Fortune, `superstitious_hat` -> Looting, `anglers_hat` -> Luck of the Sea + Lure, via `get_enchantment_level`), the attack-side ones (`withered_bracelet` -> `add_effect` on the victim, `fire_gauntlet` -> `set_remaining_fire_ticks`), and the retaliation one (`thorn_pendant` -> `EntityRef::hurt` from the wearer's tick). The gate picks the one with a deterministic in-game readback.
- **Why it fits the tier:** one item + one pure rule on an already-proved path (enchant read, attack hook or hurt cache), as every slice since 0.2.13.
- **In-game assertion (shape, the exact one decided at the gate):** carry vs wear the item, drive the rule's trigger with `ctl`, assert the parsed readback (enchantment level via the loot it changes, the victim's effect/fire ticks via `data get entity`, or the attacker's health), and invert it under `SELFTEST=1` to `EXIT:1`.

## 0.2.33 — Fire Gauntlet: melee attacks ignite the target while worn (firegauntlet, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 4 frame(s), sha256 ce566ea1ebf87f155dfc49b5a00df1698b7badeb2c93471e73a371d5fd34a5f7 0773e78717f67164b3975a8291dcab15c33b75066e3d1800d4a930d7c561f006 4d6b5122e7d11a681039d197fda779a9dcce2e25f7d7c3d43032fd27ba951b46 201445e2ffdad29cd35d6af870ba57170b2fe8bd8b1c547ac33004c5104dbc03, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.33.log`. Scoped goal quoted from the 0.2.32 notes tail `## Next slice`: "the remaining single rules that read through a pin surface are the enchantment-level ones ... the attack-side ones (`withered_bracelet` -> `add_effect` on the victim, `fire_gauntlet` -> `set_remaining_fire_ticks`), and the retaliation one (`thorn_pendant` -> `EntityRef::hurt` from the wearer's tick). The gate picks the one with a deterministic in-game readback." The Fire Gauntlet is the pick: its readback is the victim's `Fire` NBT, already proved by the 0.2.28 Flame Pendant leg (`entity_fire`), while the enchantment-level rules only manifest through random loot and the other two need effect/health reads on non-player entities that this harness has not proved. `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-20: registry `main`'s newest version was **0.2.31** with PR **#3166** open carrying 0.2.32 at dispatch -> **0.2.33 verified unused**; at mirror time main reads **0.2.32** (#3166 merged) with no open artifacts PR, so 0.2.33 is still unused. Manifest re-cut 0.2.32 -> 0.2.33 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** Fire Gauntlet: `ModItems.java:476-481` `.equipable(SoundEvents.ARMOR_EQUIP_IRON).durability(config.durability).damageOnMeleeAttack(config.durability.damagePerAttack).increasesAttribute(ModAttributes.ATTACK_BURNING_DURATION, config.fireDuration)`; `ItemConfigs.java:504-514` `fireDuration` default **8** (`ValueTypes.ATTRIBUTE_MODIFIER`) and `AttackBasedDurabilityCategory(1500)`; `ModAttributes.java:23` declares `attack_burning_duration` as `0..60`. `ArtifactHooks.onAttackBurningLivingHurt` (`:150-156`): on a melee hurt, `attacker != null && !entity.fireImmune()` -> `entity.igniteForSeconds((int) attacker.getAttributeValue(ATTACK_BURNING_DURATION))`. The attribute is the mod's own and the pin registers no mod attributes (the 0.2.16 Steadfast Spikes precedent), so the port applies the same duration directly. Jar inventory (13.2.5): `models/item/fire_gauntlet.json`, `textures/item/fire_gauntlet.png` (226 B), `loot_table/items/fire_gauntlet.json`; the 26.3 branch has the item json (a `needs_repair` condition), the model, the broken model and the loot table. The item texture sha256 `e6adfd07…ab89` is identical in the jar, the 26.3 branch and the carried asset.

**Design.** `runtime::Artifact::FireGauntlet` (24th `Loadout` slot), `FIRE_GAUNTLET_FIRE_DURATION_{DEFAULT,MIN,MAX}`, `FIRE_GAUNTLET_TICKS_PER_SECOND`, `fire_gauntlet_active`, `fire_gauntlet_fire_ticks` (upstream's `(int)` cast), `fire_gauntlet_ignites`, `ServerConfig::{fire_gauntlet_enabled, fire_gauntlet_fire_duration}` (parsed, clamped, formatted and round-tripped), the tooltip line (`artifacts.tooltip.ability.attack_burning`: "Causes the wearer's melee attacks to deal fire damage") and `generates_as_loot` following its switch. The glue adds the item key, its `ItemPart`, and an `attack_entity` branch: while the worn off-hand stack is the gauntlet, a target that is not fire-immune gets `set_remaining_fire_ticks(fireDuration * 20)`. Content: `assets/artifacts/{items,models/item}`, the upstream texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/fire_gauntlet.json` (stick template, `max_stack_size` 1, rarity rare, fire-resistant).

**TDD (hosted, red first).** RED run **50571857716**: fmt `EXIT:0`; unit `EXIT:101` with exactly the new test's missing symbols (**22** errors: 7x `E0599` `FireGauntlet`, 4x `E0425` `fire_gauntlet_ignites`, 3x `fire_gauntlet_fire_ticks`, 3x `fire_gauntlet_active`, 2x `E0609` `fire_gauntlet_enabled`, 1x `fire_gauntlet_fire_duration`, 1x `FIRE_GAUNTLET_FIRE_DURATION_MAX`, 1x `FIRE_GAUNTLET_FIRE_DURATION_DEFAULT`); the workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped. Intermediate red **50572367096**: `Loadout.present` was still `[bool; 23]`, so three tests panicked `index out of bounds: the len is 23 but the index is 23` (`disabled_artifacts_are_absent`, `fire_gauntlet_ignites_attacked_entities`, `modifier_ids_are_unique`; 70 passed, 3 failed) - fixed to `[bool; 24]`. GREEN: **50572993200**; baseline 72 intact, **73 passed** (70 runtime + 3 schema tests), clippy **0 warnings**, fmt `EXIT:0`.

**Hosted proof.** GitHub Actions run **50572993200** success on `test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`, `ROUTE_ADMISSION backend=github allowed=yes reason=github-ok (running 19/20 queued 10/20)`. Exact e2e lines (the Fire Gauntlet leg):

```
carried: cow Fire '0' (no ignite)
worn: artifacts:fire_gauntlet
worn: cow ignited, Fire 154t (160 at the hit)
screenshot: fire-gauntlet-burn.png (the burning cow beside the wearer)
fire-immune: blaze Fire '0' (not ignited)
```

Default `PASS` + `EXIT:0` (the summary ends "...and the worn Fire Gauntlet ignites an attacked cow for 8 s while a carried one does not and a fire-immune blaze is not ignited"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:trapped_chest[facing=west,type=single,waterlogged=false] at 46	202	43` + `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the gauntlet phase carries its own `(selftest, must fail)` inversion in the same shape). Four frames were captured (`SHOT_GATE=PASS frames=4`) and read-open: `fire-gauntlet-burn.png` (`ce566ea1…a5f7`) shows the burning cow with chat "Cow has the following entity data: 154s" and the gauntlet in the off-hand slot; `chorus-totem-saved.png` (`0773e787…f006`), `rooted-boots-grass.png` (`4d6b5122…1b46`) and `strider-shoes-magma.png` (`201445e2…c03`) agree with their parsed lines. Verdict in `ports/_shared/evidence/artifacts/shots-50572993200/visual-verdict.txt`; the PNGs were deleted after the verdict (the manifest keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50572993200/`; legs copied to `ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.33.log` (`check-e2e-logs.py artifacts-e2e --strict` -> `logs=70 ok=70`).

**Package duty (hosted).** `BUILD1_SHA256 = BUILD2_SHA256 = 153e3666cb4f6c1b52a264f1914133d9b9a1652dd1d8bfa2ddd7f1c298f36c36`, `BUILD_CMP=identical`, **129,002 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`; `package-fits.log` `7ec3f5b  made for` `FITS_EXIT=0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt` in the run evidence); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Coverage.** `fire_gauntlet` | tested | the Fire Gauntlet phase: carried no ignite, worn Fire 154t, fire-immune blaze not ignited. The wear (1500, 1 per attack) and the broken model variant are not carried (deviation 3).

**Gaps.** The wear (1500) and the broken model variant are not carried. The upstream mechanism is an attribute the pin cannot register: the port applies the duration at the melee attack and records the semantic difference.

## Next slice

- **Family:** the next wearable from the jar's remaining set, re-derived at the gate from the jar inventory and the 26.3 branch. After 0.2.33 the census leaves 29 model names. The remaining rules that read through a proved pin surface: `thorn_pendant` (retaliation damage to the attacker, readback the attacker's health via `ctl entities`, as the Shock Pendant golem leg does), `withered_bracelet` (WITHER on the victim; needs a non-player effect read), the enchantment-level ones (`lucky_scarf` Fortune, `superstitious_hat` Looting, `anglers_hat` Luck of the Sea + Lure; only manifest through random loot).
- **Why it fits the tier:** one item + one pure rule on an already-proved hurt path, as every slice since 0.2.13.
- **In-game assertion (shape):** wear the pendant, pin `strikeChance` to 1 and `minDamage = maxDamage`, hit the wearer with `/damage @s 1 minecraft:mob_attack by @e[type=minecraft:iron_golem,limit=1]`, assert the golem's health drops by exactly that amount (and not while carried), invert under `SELFTEST=1` to `EXIT:1`.

## 0.2.34 — Thorn Pendant: attackers take retaliation damage (thornpendant, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 5 frame(s), sha256 97f8618023fd66c95b2d372cb224b93a11e91033a9237181fd85baf1c1b863fe 27f0ee00e83a018d136a4a324e5c80f3e95126199fbe72b6d1bf2ee297773a7a be096292bedd0453307abaa8f14642e18069f9b3371619d4ee9d8800a0f92897 abfe2a5d1686af6050a88890a252899e527bfae9242118772e73bc4b43fd1287 b60b9666bbae93b89935750cfd9772a1f16e386ac809f4af424ad2d161330e01, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full run=50578828443 runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.34.log`. Scoped goal quoted from
the 0.2.33 notes tail `## Next slice`: "`thorn_pendant` (retaliation damage to the attacker''
readback the attacker's health via `ctl entities`, as the Shock Pendant golem leg does)", with the
brief's pinned assertion (`strikeChance = 1`, `minDamage = maxDamage = 4`).
`licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable");
`dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish
an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new
dispatch"; continuation slice). Merge state re-checked 2026-12-20: registry `main`'s newest version
is **0.2.32**, PR **#3184** OPEN carrying 0.2.33 (`submit/artifacts-0.2.33`), 0 occurrences of
0.2.34 on `main` and on the PR branch -> **0.2.34 verified unused**. Manifest re-cut 0.2.33 ->
0.2.34 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** Thorn Pendant:
`ModItems.java:308-320` `.equipable().durability(config.durability).component(RETALIATION_EFFECTS,
new RetaliationEffects(Optional.of(new ThornsEffect(config.activationParams(), config.minDamage,
config.maxDamage)), Optional.empty(), Optional.empty()))`; `ItemConfigs.java:1033-1056`
`strikeChance` default **0.50** (`FRACTION` 0..=1), `maxDamage` default **6**, `minDamage` default
**2** (`NON_NEGATIVE_INT`), `cooldown` `defineCooldown(2)` and `TriggerBasedDurabilityCategory(150)`.
`RetaliationEffect.onLivingHurt`: on a hurt from a living attacker, when the slot is not disabled
or broken and `random.nextDouble() < strikeChance`; on a successful `applyEffect` it
`addCooldown(cooldown * 20)` and `hurtAndBreak(itemDamage)`. `ThornsEffect.applyEffect(target,
attacker)`: only when `attacker.attackable()`; `minDamage` is lowered to `maxDamage` when the max is
smaller; `damage = min + target.getRandom().nextInt(max - min + 1)`; only a positive damage hurts
the attacker (`attacker.hurt(target.damageSources().thorns(target), damage)`) and returns true.
Tooltip keys `artifacts.tooltip.ability.retaliation_effects.thorns.{chance,constant}`
(en_us:400-401); item name `:483` "Thorn Pendant"; texture
`assets/artifacts/textures/item/thorn_pendant.png` sha256
`3fa5808923df7e9de8637d8dde94fd324bc72a540d76b33ce1192326b54f9cd2` (182 B, **identical** in the
jar and the 26.3 branch). Jar inventory (13.2.5): `models/item/thorn_pendant.json`, the item
texture, `textures/entity/wearable/thorn_pendant.png` (client renderer; not carried) and
`data/artifacts/loot_table/items/thorn_pendant.json` (not carried, as for 0.2.13-0.2.33). The 26.3
item definition is a `minecraft:condition` on `artifacts:needs_repair`; the port carries the plain
model (no wear state, deviation 3). Pin surfaces per part, all PRESENT: `EntityRef::hurt`
(`mod_api_generated_host.rs:1300`), `LivingRef::health`, `RandomSource::{next_double,
next_int_bound}`, the `minecraft:thorns` damage type (prepared root) and the `ctl entities` read.

**Design.** `runtime::Artifact::ThornPendant` (25th `Loadout` slot),
`THORN_PENDANT_{STRIKE_CHANCE,MIN_DAMAGE,MAX_DAMAGE,COOLDOWN}_DEFAULT` (0.50/2/6/2),
`THORN_PENDANT_DAMAGE_MIN/MAX`, `THORN_PENDANT_STRIKE_CHANCE_MIN/MAX`,
`THORN_PENDANT_COOLDOWN_MIN/MAX`, `thorn_pendant_active`, `thorn_pendant_strikes` (the roll plus
attackable gate), `thorn_pendant_damage` (upstream's draw, min lowered to max), 
`thorn_pendant_activates` (a won strike and a positive damage) and `thorn_pendant_tooltip`;
`ServerConfig::{thorn_pendant_enabled,thorn_pendant_strike_chance,thorn_pendant_min_damage,
thorn_pendant_max_damage,thorn_pendant_cooldown}` (parsed, clamped, formatted and round-tripped),
the tooltip arm and `generates_as_loot` following its switch. The glue records a hit from a living
attacker in `living_incoming_damage` and resolves it at the wearer's next tick (the static hook's
level random can answer `None`, the Shock Pendant's recorded reason): roll on the level random,
check the attacker through the pin's alive/not-invulnerable predicates, draw the damage only after
the strike gate wins (upstream's stream order), hurt the attacker with `minecraft:thorns` caused
by the wearer, then start the item's cooldown. Content: `assets/artifacts/{items,models/item}`,
the upstream texture, the lang line, the creative-tab entry and
`data/artifacts/horizon/item/thorn_pendant.json` (stick template, `max_stack_size` 1, rarity
rare, fire-resistant). Not carried (deviation 3): the wear (150) and the broken model variant.

**TDD (hosted, red first).** RED run **50576365891**: fmt `EXIT:0`; unit `EXIT:101` with exactly
the new test's missing symbols (**40** errors: 9x `E0599` `ThornPendant`, 5x `E0425`
`thorn_pendant_damage`, 5x `thorn_pendant_activates`, 4x `thorn_pendant_active`, the remaining
`E0425`/`E0609` for the constants and config fields); the workflow gates e2e on the ladder
(`needs: ladder`), so that run's e2e job was skipped (mirror: `E2E_SKIPPED ladder=failure`).
Intermediate reds recorded: **50575744159** fmt-only (two assert wraps), **50577541109** fmt-only
(glue call wraps), **50577864739** fmt-only (the span expression), **50578475346** unit red with
one glue compile error (`next_int_bound` returns `Result<i32, InvalidBound>` on the level random,
fixed with `.ok()`; the span is always >= 1). GREEN: **50578828443**; baseline 73 intact, **74
passed** (71 runtime + 3 schema tests), clippy **0 warnings**, fmt `EXIT:0`.

**Hosted proof.** GitHub Actions run **50578828443** success on `test/github-actions-artifacts`,
`ROUTE_DECISION backend=github kind=full run=50578828443 runner_label=ubuntu-24.04`
(`ROUTE_RATIONALE=GH queued: GH queued backlog 22 >= 20; Cloudflare ineligible (platform boundary:
cannot run cargo ladder/Minecraft e2e); Sengi unavailable (credits-exhausted); Groundbox
unavailable (quota-exhausted); CircleCI token invalid/suspended`), `ROUTE_ADMISSION backend=github
allowed=yes reason=queue-backlog-bypassed (running 12/20 queued 22/20; GHSLICE_ADMISSION_BYPASS=1)`
- the documented operator bypass, since the campaign keeps the queue at its cap by design.
Exact e2e lines (the Thorn Pendant leg):

```
thorn attacker: golem id=524 health=100
carried: golem health 100 (no retaliation)
worn: golem health 100 -> 96 (exactly 4 retaliation damage)
screenshot: thorn-pendant-golem.png (the retaliating wearer beside the golem)
```

Default `PASS` + `EXIT:0` (the summary ends "the worn Thorn Pendant deals exactly 4 retaliation
damage to an attacking golem while a carried one deals none"). Inverted SELFTEST:
`FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed
minecraft:chest[facing=west,type=single,waterlogged=false] at 46 202 45` + `EXIT:1` (the run exits
at the first inversion, as every SELFTEST run does; the thorn phase carries its own
`(selftest, must fail)` inversion in the same shape). Five frames were captured
(`SHOT_GATE=PASS frames=5`) and read-open; the thorn frame shows the golem beside the wearer with
the pendant given and the hits applied, agreeing with the parsed lines (the other four agree with
their own legs). Verdict in
`ports/_shared/evidence/artifacts/shots-50578828443/visual-verdict.txt`; the PNGs were deleted
after the verdict (the manifest keeps the hashes). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-50578828443/`; legs copied to
`ports/_shared/evidence/artifacts-e2e/e2e-{launcher,selftest}-0.2.34.log`.

**Package duty (hosted).** `BUILD1_SHA256 = BUILD2_SHA256 =
948bb80892697ed2a453011ba7b21ed1b108c28c5fca9c92c1c1c6423cd11125`, `BUILD_CMP=identical`,
**133,000 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`; `package-fits.log` `7ec3f5b  made for`
`FITS_EXIT=0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to
`ports/artifacts/artifacts.hmod` (`package-deployed.txt`).

**Gaps.** The wear (150) and the broken model variant are not carried (no wear state, deviation
3).

## Next slice

- **Family:** the next wearable from the jar's remaining set, re-derived at the gate from the jar
  inventory and the 26.3 branch. After 0.2.34 the census leaves 28 model names. The next rule
  with a deterministic readback is `withered_bracelet`: an attacked victim gets
  `minecraft:wither`, readable through `ctl command "data get entity <victim> active_effects"`
  (the Fire Gauntlet's `data get entity … Fire` route), unlike the player-only `ctl effects`.
- **Why it fits the tier:** one item + one pure rule on the already-proved `attack_entity` path,
  as every slice since 0.2.13.
- **In-game assertion:** wear the bracelet, `ctl attack` a summoned cow, assert `data get entity`
  names `minecraft:wither` with its configured duration; carried, the same swing leaves no effect;
  `SELFTEST=1` inverts the effect read to `EXIT:1`.

## 0.2.35 — Withered Bracelet: melee attacks wither the target (witheredbracelet, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 6 frame(s), sha256 e7bf966530527c9854a394748b32c04594552946aab9b4fca48575f3f7c86afc 0cbb5fcc44a6888fa89de74a0a8fe42092ccccc22be3016d79dccd9d13d09f85 dc6760c53f6a127f3ca89382e0f7e9431e6b9b260947b8a830a3b1aac596ea70 970630fd4274bbc10aa6ba9e0d6fc6d1aee481fc5528971aface06f3c7bafad4 24401531a032d7c0051079e7ae4e817680ca9df241849de7f6d587108db89c3e e7bf966530527c9854a394748b32c04594552946aab9b4fca48575f3f7c86afc, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.35.log`. Scoped goal quoted from the 0.2.34 notes tail `## Next slice`: "The next rule with a deterministic readback is `withered_bracelet`: an attacked victim gets `minecraft:wither`, readable through `ctl command \"data get entity <victim> active_effects\"` (the Fire Gauntlet's `data get entity … Fire` route), unlike the player-only `ctl effects`". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-20: registry `main`'s newest version moved 0.2.33 -> **0.2.34** while gating (PR #3203 merged), no open artifacts PR, 0 occurrences of 0.2.35 -> **0.2.35 verified unused**. Manifest re-cut 0.2.34 -> 0.2.35 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** Withered Bracelet: `ModItems.java:538-554` `.equipable().durability(config.durability).compositeComponent(ATTACK_EFFECTS, _ -> new AttackEffect(new MobEffectProvider(WITHER, witherLevel, witherDuration, Value.of(true), Value.of(true), EntityCondition.ALWAYS), witherChance, cooldown, durability.damagePerActivation))`; `ItemConfigs.java:1201-1226` `witherChance` default **0.3** (`FRACTION` 0..=1), `witherDuration` default **8** (`DURATION` 0..=72,000), `witherLevel` default **2** (`MOB_EFFECT_LEVEL` 0..=256), `cooldown` `defineCooldown(2)` and `TriggerBasedDurabilityCategory(450)`. `AttackEffect.onLivingHurt` (component/ability/mobeffect/AttackEffect.java): a melee hurt from a living attacker on the server, `chance > random.nextDouble()` -> `target.addEffect(provider.createEffect(), attacker)`, the slot's `cooldown * 20` ticks and one wear. `MobEffectProvider`: `getDuration(1) = duration * 20 + 19` (**179** at 8 s), `getAmplifier() = level - 1` (**1** at level 2), and `createEffect` keeps ambient false, particles true, icon true (both `Value.of(true)` here). Tooltip `artifacts.tooltip.ability.attack_effects.wither.{chance,constant}` (en_us:332-333, no percentage in the chance line); item name `item.artifacts.withered_bracelet` = "Withered Bracelet" (en_us:490). Texture `assets/artifacts/textures/item/withered_bracelet.png` sha256 `67f2a841554c1634b50142c02c1c6b3b08c781c0215b2f0a8c871663dfd23d45` (182 B, **identical** in the jar and the 26.3 branch). Jar inventory (13.2.5): `models/item/withered_bracelet.json`, the item texture, the wearable layers under `textures/entity/wearable/withered_bracelet/` (client renderer; not carried) and `data/artifacts/loot_table/items/withered_bracelet.json` (not carried, as for 0.2.13-0.2.34). The 26.3 item definition is a `minecraft:condition` on `artifacts:needs_repair` with a `withered_bracelet_broken` variant; the port carries the plain model (no wear state, deviation 3). Pin surfaces per part, all PRESENT: the `attack_entity` hook (Fire Gauntlet precedent), `LivingRef::add_effect` (`mod_api_generated_host.rs:3457`; the backend routes a mob through `can_be_affected` and stores the instance, `native_living_effects.rs:98+`), `LevelRef::with_random` + `RandomSource::next_double`, `ServerHost::item_cooldown_group` + `PlayerRef::set_item_cooldown`, and the `data get entity <victim> active_effects` read (the NBT key the pin's own codec writes).

**Design.** `runtime::Artifact::WitheredBracelet` (26th `Loadout` slot), `WITHERED_BRACELET_EFFECT_ID` (`minecraft:wither`), `_WITHER_CHANCE_DEFAULT` (0.3), `_WITHER_DURATION_DEFAULT` (8), `_WITHER_LEVEL_DEFAULT` (2), `_COOLDOWN_DEFAULT` (2), the `ValueTypes` min/max for chance, duration, level and cooldown, `withered_bracelet_active`, `withered_bracelet_wither_ticks` (`duration * 20 + 19`), `withered_bracelet_amplifier` (`level - 1`), `withered_bracelet_strikes` (non-cosmetic provider and `roll < chance`) and `withered_bracelet_tooltip`; `ServerConfig::{withered_bracelet_enabled, withered_bracelet_wither_chance, withered_bracelet_wither_duration, withered_bracelet_wither_level, withered_bracelet_cooldown}` (parsed, clamped, formatted and round-tripped), the tooltip arm and `generates_as_loot` following its switch. The glue adds the item key, its `ItemPart`, the effect key, and an `attack_entity` branch: while the worn off-hand stack is the bracelet, roll the level random; on a win add `ActiveEffect::new(wither, 179-ish, amplifier, false, true, true)` to the target and start the item's cooldown. Content: `assets/artifacts/{items,models/item}` (the plain model; the 26.3 broken variant is not carried), the upstream texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/withered_bracelet.json` (stick template, `max_stack_size` 1, rarity rare, fire-resistant).

**TDD (hosted, red first).** Intermediate fmt red **50582738595** (three rustfmt reflows on the new test, applied verbatim from the log, no behaviour change). RED **50583081186** (head `6fbcba2`): fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (41: `E0425`/`E0599` for the missing constants, functions and `Artifact::WitheredBracelet`, `E0609` for the five config fields); the workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped. First green candidate **50584318630**: ladder success (**75 passed**), but e2e failed in the bracelet phase - harness-only: the worn read already showed `[{duration: 173, show_icon: 1b, amplifier: 1b, id: "minecraft:wither"}]`, while the SNBT prints `key: value` with a space so `grep 'amplifier:[0-9]+'` parsed nothing; both greps now read `amplifier: *[0-9]+` / `duration: *[0-9]+`. No product change. GREEN: **50586073065**; baseline 74 intact, **75 passed** (72 runtime + 3 schema tests), clippy **0 warnings**, fmt `EXIT:0`.

**Hosted proof.** GitHub Actions run **50586073065** success on `test/github-actions-artifacts` (head `dd2468b`), push-triggered on GitHub-hosted `ubuntu-24.04`; the dispatch attempt had printed `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` and was refused by the admission gate on an open queue-stall circuit, so the push-triggered twin is the run. unit `75 passed … EXIT:0`; fmt/clippy `EXIT:0`; native-build `EXIT:0`. Exact e2e lines (the bracelet leg):

```
vanilla control: Cow has the following entity data: [{duration: 97, show_icon: 1b, id: "minecraft:wither"}]
attack 1 ok: {"alive":true,"health":9.0,"health_before":10.0,"hit":true,"ok":true,"target":677}
carried: no wither ('Found no elements matching active_effects')
worn: artifacts:withered_bracelet
attack 1 ok: {"alive":true,"health":9.0,"health_before":10.0,"hit":true,"ok":true,"target":682}
worn: cow withered, amplifier 1, duration 172t (179 at the hit)
screenshot: withered-bracelet-wither.png (the withered cow beside the wearer)
```

Default `PASS` + `EXIT:0` (the PASS line ends "…and the worn Withered Bracelet withers an attacked cow while a carried one does not"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=south,type=single,waterlogged=false] at 43	202	42` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the bracelet phase carries its own `(selftest, must fail)` inversion in the same shape). Six frames were captured (`SHOT_GATE=PASS frames=6`) and read-open against the parsed lines; verdict in `ports/_shared/evidence/artifacts/shots-50586073065/visual-verdict.txt`; the PNGs were deleted after the verdict (the manifest keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50586073065/`.

**Package duty (hosted).** `BUILD1_SHA256 = BUILD2_SHA256 = 98a4b437593e324b4077539c32b9af9daa6887a2616482302e61d280d28c9ccb`, `BUILD_CMP=identical`, **136,426 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`; `package-fits.log` `7ec3f5b  made for` `FITS_EXIT=0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> **1/1 package(s) verified**, every row ok including `package matches the tree` ("every packed file is the tree's bytes").

**Gaps.** The wear (450, one per activation) and the broken model variant are not carried (no wear state, deviation 3). The cooldown is started on the same path but its in-game readback is not repeated in this leg (the shared right-click readback was proved by 0.2.25/0.2.26/0.2.28/0.2.34). Edge interpretation recorded: upstream's attack path adds the effect whenever the chance roll wins, even for a cosmetic provider (level or duration 0, which would produce a 19-tick amplifier--1 instance); the port gates on the provider being non-cosmetic, the same rule its tooltip uses.

## Next slice

- **Family:** the next wearable from the jar's remaining set, re-derived at the gate from the jar inventory and the 26.3 branch. After 0.2.35 the census leaves 27 model names. The next rules with a deterministic readback: the enchantment-level ones (`lucky_scarf` -> Fortune, `superstitious_hat` -> Looting, `anglers_hat` -> Luck of the Sea + Lure, via `get_enchantment_level`), read through the loot a block drops; `onion_ring` (needs the restored food points, which the pin cannot read from an item); the umbrella (its `block_placement`/shield half) and the remaining mod-attribute wearables (blocked, the 0.2.16 precedent).
- **Why it fits the tier:** one item + one pure rule on an already-proved path, as every slice since 0.2.13.
- **In-game assertion (shape, the exact one decided at the gate):** wear the scarf, mine a stone block with a known loot table -> `ctl inventory` holds an extra flint/diamond beyond the control, invert under `SELFTEST=1` to `EXIT:1`.

## 0.2.36 — Lucky Scarf: fortune levels on the loot a block drops (luckyscarf, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 7 frame(s), sha256 728ca35f8dc24fc0cc475568620583ae76f05ceb63a7988a61a524b53da29ea8 af81c477be54163ea5645e7268be52e34b422d954871c88aea3a1f988187b21f a900f748719ea92f219cb8673e2a8db077e0584a1a6525c98041a17cdc973cff 660b7761907e80c1c9f002ae39314da8cce0be6258f89ac90125140071414386 ded651292a0ca03efc791c67c36f074b782fd2f830fced46bc762f7d9006f77b 5c3637368beac04f1465a996fe0ced46fd8d2bacbad2318cc8b385f6b8c486b0 a7aff240d6edd1e2c70597d1206121d4c314fecc640a9797c8f3c901267f118c, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 run=50591847237); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.36.log`. Scoped goal quoted from the 0.2.35 notes tail `## Next slice`: "the enchantment-level ones (`lucky_scarf` -> Fortune, `superstitious_hat` -> Looting, `anglers_hat` -> Luck of the Sea + Lure, via `get_enchantment_level`), read through the loot a block drops", with the brief's pinned in-game shape (wear the scarf, mine a block with a known loot table, an extra drop beyond the control). `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-20: PR #3222 (0.2.35) merged while gating, registry `main` head **0.2.35** (sha256 of the delivered bytes `98a4b437…`), no open artifacts PR, 0 occurrences of 0.2.36 -> **0.2.36 verified unused**. The delivered package at the gate was 136,426 B, `98a4b437593e324b4077539c32b9af9daa6887a2616482302e61d280d28c9ccb`, manifest 0.2.35.

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** Lucky Scarf: `ModItems.java:217-224` `.equipable().durability(config.durability).damageOnOreMined(...).increasesEnchantment(Enchantments.FORTUNE, config.fortuneLevelBonus)`; `ItemConfigs.java:653-676` `fortuneLevelBonus` default **1** (`ValueTypes.ENCHANTMENT_LEVEL` 0..=100), durability 256 with `damagePerOreMined` 1. `EnchantmentLevelModifier` (`:17-58`): `SUPPORTED_ENCHANTMENTS` is fortune, looting, lure, luck_of_the_sea; `isNonCosmetic` is `amount > 0`; the tooltip is `fortune.single_level` at 1 and `fortune.multiple_levels` otherwise. The three loot mixins (`ApplyBonusCountMixin`, `LootItemRandomChanceWithEnchantedBonusConditionMixin`, `EnchantedCountIncreaseFunctionMixin`) add the summed matching amount to `EnchantmentHelper.getItemEnchantmentLevel`/`getEnchantmentLevel` inside the roll, and `EnchantmentHelperMixin` does the same for `getFishingLuckBonus`/`getFishingTimeReduction`. Texture `lucky_scarf.png` sha256 `39b5395654f1fdfe3432116f1fe76d0d25310a256256b72ff91fbf46336efdb0` (185 B, **identical** in the jar and the 26.3 branch). Jar inventory (13.2.5): `models/item/lucky_scarf.json`, the item texture, `textures/entity/wearable/lucky_scarf.png` (client renderer; not carried) and `data/artifacts/loot_table/items/lucky_scarf.json` (not carried, as for 0.2.13-0.2.35). The 26.3 item definition is a `minecraft:condition` on `artifacts:needs_repair`; the port carries the plain model (no wear state, deviation 3).

**Pin surfaces per part.** `enchanted_block_loot` (`EnchantedBlockLootEvent`: dimension, pos, state, tool, enchantment, level, entity - the block table's enchantment read, with `entity` = `LootContextParams.THIS_ENTITY`) is PRESENT and is exactly upstream's `ApplyBonusCount`/`BonusLevelTableCondition` mixin site, with the wearer named. `get_enchantment_level` is also present (the generic stack read) but carries no wearer, so the block hook is the faithful one for the scarf; the fishing half (`anglers_hat`) would need the generic read. The pin's own test `a_listener_sets_the_level_a_block_table_reads` (`enchanted_block_loot.rs`) proves gravel's `table_bonus` reads the listener's level: level 3 gives flint every break.

**Design.** `runtime::Artifact::LuckyScarf` (27th `Loadout` slot), `FORTUNE_ENCHANTMENT_ID`, `LUCKY_SCARF_FORTUNE_LEVEL_BONUS_{DEFAULT,MIN,MAX}` (1/0/100), `lucky_scarf_active`, `lucky_scarf_bonus` (fortune only, non-cosmetic only), `with_lucky_scarf_level` (saturating add) and `lucky_scarf_tooltip`; `ServerConfig::{lucky_scarf_enabled,lucky_scarf_fortune_level_bonus}` (parsed, clamped, formatted and round-tripped), the tooltip arm and `generates_as_loot` following its switch. The glue adds the item key, its `ItemPart`, and the `enchanted_block_loot` branch: the wearer is looked up by entity id in the tick-refreshed loadout cache, and the level the block table reads is raised by the scarf's bonus for `minecraft:fortune`. Content: `assets/artifacts/{items,models/item}`, the upstream texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/lucky_scarf.json` (stick template, `max_stack_size` 1, rarity rare, fire-resistant).

**TDD (hosted, red first).** Intermediate fmt red **50590160775** (two `assert_eq!` reflows on the new test, applied verbatim, no behaviour change). Designed RED **50590504235** (head `e234928`): fmt `EXIT:0`; unit `EXIT:101` with exactly the new test's missing symbols (**32** errors: 17 `E0425` for the constants/functions, 10 `E0599` for `Artifact::LuckyScarf`, 5 `E0609` for the two config fields); the workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped. Intermediate fmt red **50591517040** (the `mod_api` use-list reflow, applied verbatim). GREEN: **50591847237**; baseline 75 intact, **76 passed** (73 runtime + 3 schema tests), clippy **0 warnings**, fmt `EXIT:0`.

**Hosted proof.** GitHub Actions run **50591847237** success on `test/github-actions-artifacts` (head `38cbb1e`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`; ladder and e2e both success. Exact e2e lines (the Lucky Scarf leg):

```
held: diamond pickaxe with fortune 2
carried scarf: 12 gravel-table rolls -> flint 4, gravel 8
worn: artifacts:lucky_scarf
held: diamond pickaxe with fortune 2
worn scarf: 12 gravel-table rolls -> flint 12, gravel 0
worn: 12/12 flint (fortune 3 is certain)
screenshot: lucky-scarf-loot.png (the wearer beside the gravel block)
```

Default `PASS` + `EXIT:0` (the summary ends "…and the worn Lucky Scarf raises the fortune level a gravel loot table reads (12/12 flint at held fortune 2) while a carried one leaves it at 2"). The worn leg is deterministic: gravel's `table_bonus` chances are `[0.1, 0.14285715, 0.25, 1.0]`, so 2 + 1 levels gives flint with chance 1.0; the carried leg's "not all flint" would fail by luck with probability `0.25^12` (~6e-8). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=west,type=single,waterlogged=false] at 46	202	44` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the scarf phase carries its own `(selftest, must fail)` inversion in the same shape). Seven frames were captured (`SHOT_GATE=PASS frames=7`) and read-open against the parsed lines; verdict in `ports/_shared/evidence/artifacts/shots-50591847237/visual-verdict.txt`; the PNGs were deleted after the verdict (the manifest keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50591847237/`.

**Package duty (hosted).** `BUILD1_SHA256 = BUILD2_SHA256 = e65448d6553220f42b621411b9af947f7ba91546527a90b6281a075489a0bbc2`, `BUILD_CMP=identical`, **140,069 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`; `package-fits.log` `7ec3f5b  made for` `FITS_EXIT=0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> **1/1 package(s) verified**, every row ok including `package matches the tree`.

**Gaps.** The wear (256, 1 per ore mined) and the broken model variant are not carried (no wear state, deviation 3). The scarf's rule is keyed on the block loot's `THIS_ENTITY` and the cached off-hand loadout, the one worn slot this pin exposes (deviation 1); the fishing enchantments (`anglers_hat` LotS + Lure) have no per-wearer read at this pin (the generic `get_enchantment_level` carries no fisher), and `superstitious_hat`'s Looting would use `enchanted_entity_loot` - both are the next slice's families.

## Next slice

- **Family:** the next wearable from the jar's remaining set, re-derived at the gate from the jar inventory and the 26.3 branch. After 0.2.36 the census leaves 26 model names. The next rule with a deterministic readback is `superstitious_hat` (Looting via the same `EnchantmentLevelModifier` machinery, answered by `enchanted_entity_loot`, whose event names the attacker): wear the hat, kill a cow with an unenchanted sword, assert the leather drop exceeds the control's cap over a bounded sample, or read the wither-skeleton skull chance. `anglers_hat` (LotS + Lure) is blocked on a per-fisher read; `onion_ring` needs the restored food points; the umbrella's block/shield half and the remaining mod-attribute wearables stay blocked (the 0.2.16 precedent).
- **Why it fits the tier:** one item + one pure rule on an already-proved path, as every slice since 0.2.13.
- **In-game assertion (shape):** wear the Superstitious Hat, hit a cow to death with a sword, and assert the leather count is above the un-Looted maximum over N kills; carried, every kill stays within the base range; invert under `SELFTEST=1` to `EXIT:1`.

## 0.2.37 — Superstitious Hat: the looting level an entity's loot table reads (superstitious_hat, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 8 frame(s), sha256 04ef3c26dc9d6bf21688ae41a9b16e5710efc51e54c3fdfcba6f8e9fe34d0748 6b4f577df433d5a0ac95dd4685ad3669cc893607c928a740e54c12642864cd4f 206a3a6642822c38f646c6115e87f71ccf117367842e7f9d970350dfdee33e05 5c122e6abe361e0d3eaa2449265b188a45b1a7d13bf863a81b93f552ed4cd8ae 6b1f03b2a1156d680ba1c62ea5915a3449ae96f19826d5748e6c4db1535c6f4c 1995aa6ddd4c77e3fe9f1878ca35f1409181323737fe7a97285c41be8d23bd54 7a9dbb61cb15ad1c819909f78ee0704bbcfd68d33ce911c426326397e7a001fe a1569d73126fcca23403d2cea44558e37d10104e1fd2efc9ade7bf0a3706d5d1, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 run=50597715620); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.37.log`. Scoped goal quoted from the 0.2.36 notes tail `## Next slice`: "the next rule with a deterministic readback is `superstitious_hat` (Looting via the same `EnchantmentLevelModifier` machinery, answered by `enchanted_entity_loot`, whose event names the attacker)". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-20: registry `main` head **0.2.36** (sha256 of the delivered bytes `e65448d6…bbc2`), no open artifacts PR, 0 occurrences of 0.2.37 -> **0.2.37 verified unused**. The delivered package at the gate was 140,069 B, `e65448d6553220f42b621411b9af947f7ba91546527a90b6281a075489a0bbc2`, manifest 0.2.36. Jar census at the gate: 54 item-model names in the 13.2.5 jar, 30 carried after this slice.

**The artifact, re-derived from the jar and the 26.3 branch `14802e85` (MIT).** Superstitious Hat: `ModItems.java:193-199` `.equipable().durability(config.durability).damageOnKill(config.durability.damagePerKill).increasesEnchantment(Enchantments.LOOTING, config.lootingLevelBonus)`; `ItemConfigs.java:1020-1031` `lootingLevelBonus` default **1** (`ValueTypes.ENCHANTMENT_LEVEL` 0..=100), `KillBasedDurabilityCategory(300)`. `EnchantedCountIncreaseFunctionMixin` adds the summed matching `ENCHANTMENT_LEVEL_MODIFIERS` amount to `EnchantmentHelper.getEnchantmentLevel` for `LootContextParams.ATTACKING_ENTITY`. Texture `superstitious_hat.png` sha256 `287016e333502a5623c338ba2d94418fb647d7d8f8151f8cdbcd119ba3b74113` (1,419 B, **identical** in the jar and the 26.3 branch). Jar inventory: `models/item/superstitious_hat.json`, the item texture, `textures/entity/wearable/superstitious_hat.png` (client renderer; not carried) and `data/artifacts/loot_table/items/superstitious_hat.json` (not carried, as for 0.2.13-0.2.36). The 26.3 item definition is a `minecraft:condition` on `artifacts:needs_repair`; the port carries the plain model (no wear state, deviation 3).

**Pin surfaces.** `enchanted_entity_loot` (`EnchantedEntityLootEvent`: entity, source, attacker, enchantment, level) is PRESENT: "asked in the middle of the roll, each time an `enchanted_count_increase` function or a `random_chance_with_enchanted_bonus` condition is evaluated, for a death and for `/loot ... kill` … `attacker` the attacking entity (`getAttacker`)". The pin's `ListenedRolls` reads `LootContextParams.ATTACKING_ENTITY` (a death's causing entity, or the command's source), and the pin's `attacker_level` asks the listener after the living attacker's own level, capped at 1024. A cow's leather is `set_count` 0..2 then `enchanted_count_increase` (count 0..1), so the addition is `round(level * f)` with f uniform 0..1.

**Design.** `runtime::Artifact::SuperstitiousHat` (28th `Loadout` slot), `LOOTING_ENCHANTMENT_ID`, `SUPERSTITIOUS_HAT_LOOTING_LEVEL_BONUS_{DEFAULT,MIN,MAX}` (1/0/100), `superstitious_hat_active`, `superstitious_hat_bonus` (looting only, non-cosmetic only), `with_superstitious_hat_level` (saturating add) and `superstitious_hat_tooltip`; `ServerConfig::{superstitious_hat_enabled,superstitious_hat_looting_level_bonus}` (parsed, clamped, formatted and round-tripped), the tooltip arm and `generates_as_loot` following its switch. The glue adds the item key, its `ItemPart`, and the `enchanted_entity_loot` branch: the attacker is looked up by entity id in the tick-refreshed loadout cache, and the level the table reads is raised by the hat's bonus for `minecraft:looting`. Content: `assets/artifacts/{items,models/item}`, the upstream texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/superstitious_hat.json` (stick template, `max_stack_size` 1, rarity rare, fire-resistant).

**TDD (hosted, red first).** Designed RED **50596037263** (head `03069e6`): fmt `EXIT:0`; unit `EXIT:101` with exactly the new test's missing symbols (**33** errors: 18 `E0425` for the constants/functions, 10 `E0599` for `Artifact::SuperstitiousHat`, 5 `E0609` for the two config fields); the workflow gates e2e on the ladder (`needs: ladder`), so that run's e2e job was skipped. GREEN: **50597715620** (head `1da26b5`); baseline 77 intact, **77 passed** (74 runtime + 3 schema tests), clippy **0 warnings**, fmt `EXIT:0`.

**Hosted proof.** GitHub Actions run **50597715620** success on `test/github-actions-artifacts`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`; ladder and e2e both success. Exact e2e lines (the Superstitious Hat leg):

```
carried hat: 8 cow-table rolls -> leather 9, max per roll 2
worn: artifacts:superstitious_hat
worn hat: 8 cow-table rolls -> leather 420, max per roll 93
screenshot: superstitious-hat-loot.png (the cow beside the wearer)
```

Default `PASS` + `EXIT:0` (the summary ends "…and the worn Superstitious Hat raises the looting level a cow's loot table reads (a roll above the base 2) while a carried one does not"). The carried leg's max 2 is the base maximum (`set_count` 0..2, no extra); the worn leg runs at the e2e-pinned bonus 100 (the unit tests cover upstream's default 1): any non-zero `enchanted_count_increase` draw gives a roll above 2, because round(100·f) is 0 only for f < 0.005, so 8 rolls all miss with probability ~1.5e-13. Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[...]` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the hat phase carries its own `(selftest, must fail)` inversion in the same shape). Eight frames were captured (`SHOT_GATE=PASS frames=8`) and read-open against the parsed lines; verdict in `ports/_shared/evidence/artifacts/shots-50597715620/visual-verdict.txt`; the PNGs were deleted after the verdict (the manifest keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50597715620/`.

**Package duty (hosted).** `BUILD1_SHA256 = BUILD2_SHA256 = 5239351a8c52c6bb153e6d8da07cfb9a75b4ba10c2af1344e09804d5715e9e37`, `BUILD_CMP=identical`, **144,445 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`; `package-fits.log` `7ec3f5b  made for` `FITS_EXIT=0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Coverage.**

| Family | Evidence |
|---|---|
| `superstitious_hat` item (id, model, texture, lang, creative tab) | tested: giveable in e2e (`giveable: artifacts:superstitious_hat x1`), `worn: artifacts:superstitious_hat` through the mod's own right click |
| the looting rule on entity loot | tested: carried max per roll 2 vs worn max 93 over 8 cow-table rolls (unit test covers the default bonus 1) |
| wear (300, 1 per kill) | tested in 0.2.60 (see the coverage table above; unit `superstitious_hat_wear_matches_upstream`) |
| the broken model variant | not ported (no wear-state model surface, deviation 3) |
| the hat's other `EnchantmentLevelModifier` entries (fortune, lure, luck of the sea) | not ported: this artifact carries looting only (the Lucky Scarf carries fortune; `anglers_hat` is blocked on a per-fisher read) |

**Gaps.** The wear (300, 1 per kill) landed in 0.2.60 on the `mob_died` hook; the broken model variant stays not carried (no wear-state model surface, deviation 3). The hat's rule is keyed on the entity loot's `attacker` and the cached off-hand loadout, the one worn slot this pin exposes (deviation 1). `anglers_hat` (LotS + Lure) stays blocked on a per-fisher read at this pin; `onion_ring` needs the restored food points.

## Next slice

- **Family:** the next wearable from the jar's remaining set, re-derived at the gate from the jar inventory and the 26.3 branch. After 0.2.37 the enchantment-level group is exhausted for the pin's named hooks: `anglers_hat` (Luck of the Sea + Lure) is blocked on a per-fisher read (`get_enchantment_level` carries no fisher), and the remaining wearables bind to upstream's own attributes or components (`running_shoes`, `flippers`, `cowboy_hat`, `cross_necklace`, `golden_hook`, `villager_hat`, the drinking hats -> mod attributes; `snowshoes`/`aqua_dashers` -> no powder-snow/fluid-collision surface; `kitty_slippers` -> no goal registration for vanilla mobs; `onion_ring` -> the restored food points), so the gate must first re-check those surfaces at this pin and record `blocked(<symbol>)` honestly where they are absent. The one remaining family with a deterministic ctl readback to aim at is `helium_flamingo` (swim in air): **if** the pin exposes an air-swim/glide surface, wear it, step off the sky platform and read the fall distance over the same 40 ticks with it carried as the control, asserting the worn fall is strictly shorter.
- **Why it fits the tier:** one item + one rule on an already-proved position/velocity readback (`ctl state`), as every slice since 0.2.13.
- **In-game assertion (shape):** from the same platform, 40 ticks of falling: worn fall distance < carried fall distance, and the carried leg equals the no-item baseline; invert under `SELFTEST=1` to `EXIT:1`.

## Helium Flamingo re-gate - blocked(no-air-swim-admission), no version (helium, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(no-air-swim-admission): no in-game leg ran for this evidence-only slice), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked(no-air-swim-admission) evidence-only re-gate, no product change and no in-game leg to run; route dry-run read ROUTE_BACKEND=github kind=full runner_label=ubuntu-24.04 at GH_ACTIVE_JOBS=14/20); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-helium-blocked.log`. Scoped goal quoted from the 0.2.37 notes tail `## Next slice`: "the one remaining family with a deterministic ctl readback to aim at is `helium_flamingo` (swim in air): **if** the pin exposes an air-swim/glide surface, wear it, step off the sky platform and read the fall distance over the same 40 ticks with it carried as the control". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-20: registry `main` head **0.2.37** (sha256 `5239351a…9e37`, the delivered bytes), no open artifacts PR (the only artifacts branch is the stale `submit/artifacts-0.1.0`) -> **0.2.38 unused** if a product change existed; this slice makes none. The delivered package at the gate was 144,445 B, `5239351a8c52c6bb153e6d8da07cfb9a75b4ba10c2af1344e09804d5715e9e37`, manifest 0.2.37. Jar census at the gate: 54 item-model names in the 13.2.5 jar, 30 carried, 24 remaining.

**The artifact, re-derived from the jar and the upstream branches (MIT).** Helium Flamingo: `ModItems.java:220-225` (1.21.1) attaches a `SwimInAir` component with the three config values, and `ItemConfigs.java:361-375` gives `flightDuration` **8 s**, `rechargeDuration` **15 s**, `cooldown` **3 s**. The behaviour is an activated ability, not a passive one: `SwimInAirInputHooks.java:30-35` edge-detects the mod's client key mapping and toggles the player's swim state while `SwimInAir.canSwim` holds (`:42-53`: a player, not flying, not on ground, not fall-flying, not a passenger), and `SwimData.java:30-90` syncs it client<->server, depletes the flight budget (`updateSwimProgress`) and applies the exit cooldown. While the swim state is on, the game's own swim steering applies (the pin's `motion.rs:1826-1840` blends the vertical velocity toward the look direction exactly as it does in water). The 26.3 branch `14802e85` keeps the same `SWIM_IN_AIR` component (`ModDataComponents.java:173,221`), adds wear while `EntityCondition.SWIM_FLYING` (`ModItems.java:411-419`) and the same 8/15/3 defaults (`ItemConfigs.java:584-596`). Jar inventory: `models/item/helium_flamingo.json` 110 B, `textures/item/helium_flamingo.png` 1,363 B sha256 `1c4d951bf6dbbdea503c6cadd1465e056499c1c47ccf76ce0be0cd2ed4a687ae` (identical in the jar and the 26.3 branch), `textures/entity/wearable/helium_flamingo.png` (client renderer; not carried) and `loot_table/items/helium_flamingo.json` (not carried, as for every artifact item).

**Pin surfaces (SDK `7ec3f5b`).** `can_swim_in_fluid` is PRESENT but admits **fluids only**: its contract is "swim admission for the fluid being tested", it has no `Host`, and the game samples it only from fluid trackers at the eyes (`motion/fluids.rs:443-461`) - air is not a fluid, so it never runs in air. `EntityRef::set_swimming` is a server host write (`host/entities.rs:831-838`), but the water update recomputes the flag every tick from sprinting + water contact (`motion/fluids.rs:507-524`, `self.player.swimming = wants_swim && …`) before the travel that consumes it (`motion.rs:1826`), and no hook with a `Host` runs between those two points (`player_tick_pre`/`_post` bracket the tick; `player_sprint` fires only when sprint changes; the hooks inside travel take a `LoopContext`). The glide half is read/stop only: `living_is_gliding`/`living_gliding_ticks` reads, `living_stop_gliding` write, `entity_toggle_glide` a listen notice - there is no start-glide write anywhere in the SDK. Finally, the toggle key has no client->server action path at this pin (ARCHITECTURE §3: `key`/`input_key` are client-side listen notifications).

**Verdict.** `blocked(no-air-swim-admission)` - the pin cannot keep the swim flag while airborne, and the glide path cannot be started. No product change: 0.2.37 stays delivered and no hosted run was dispatched. What would unblock it: an air-swim admission hook (one that can keep the swim flag while airborne) or a start-glide write, plus a client->server action path for the toggle key.

**Coverage.**

| Family | Evidence |
|---|---|
| `helium_flamingo` item (id, model, texture, lang, creative tab) | not ported: `blocked(no-air-swim-admission)`; the texture and model are re-derivable and byte-identical at 26.3, but the family's rule is the blocker |
| swim-in-air toggle (key), flight budget 8 s, recharge 15 s, exit cooldown 3 s | blocked: no air-swim admission; the toggle also needs a client->server key action the pin does not expose |
| the glide half (fall-flying) | blocked: the pin reads and stops a glide, it cannot start one |
| wear while SWIM_FLYING (26.3 damage over time) | not ported: no wear state (deviation 3), and no swim-flying state to wear on |

## Next slice

- **Family:** `warp_drive` - the ender pearl is not consumed and deals no damage while worn (upstream `ModItems.java:236-242`: `EnderPearlHungerCost` + `EnderPearlDamageImmunity`; the pearl's use is a vanilla item action, the teleport damage arrives as a damage type the Shock Pendant already cancels, and the cost/cooldown land on host state the pin exposes: food/exhaustion writes and `player_set_item_cooldown`). Gate first: re-check `use_item`'s stack handling, the pearl's damage type and the food-level read in the SDK before writing the brief.
- **Why it fits the tier:** one item + one rule on already-proved paths (`use_item`, `living_incoming_damage`), with an inventory/health readback.
- **In-game assertion (shape):** carried: throw one ender pearl -> the pearl is consumed and the wearer takes the pearl damage; worn: the same throw leaves the pearl in the inventory, sets the configured hunger/exhaustion cost and the item cooldown, and the wearer's health is unchanged after the teleport; invert under `SELFTEST=1` to `EXIT:1`.

## 0.2.38 — Warp Drive: the thrown pearl is kept, costs hunger, deals no damage (warpdrive, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 9 frame(s), sha256 a5dca5a370cf834efa348f0d224046b14f4cc01b020162f3e8f00939fb456321 8599a06e5b428c512b191adf9d062a8b5f05491dc183892508a3ea71e597bb8e 99b336d63da2d35bcd5ff2553c653366eb783c1bcce5b075b2af6a16ab200bed 8f5fb4ff480f106485e9e0e750056cce6823f6548c6b31ca6e991e6f14308076 a3be53bf000b44f7cd496463f53033c7e72256f3774dd07c388c269571d2c0a6 e5e90746ef1e3131dd583adf7e69a4ac0ac847c7db531da4c6b4334323bbc4f5 2362d87d315fe8c5ce658535d35efed113771592b68961c353df873010d483ee 600644459331c9765e41c08ca2d088c148dfa2acaa26ee75eae86975904ae24f 0867297888b95405c49e24e25242d0e728f7109a13cd056b92f38834a9efe13b, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.38.log`. Scoped goal quoted from the 0.2.37 notes tail `## Next slice`: "`warp_drive` - the ender pearl is not consumed and deals no damage while worn (upstream ... `EnderPearlHungerCost` + `EnderPearlDamageImmunity` ... the cost/cooldown land on host state the pin exposes: food/exhaustion writes and `player_set_item_cooldown`)". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-20: registry `main`'s newest version is **0.2.37** (sha256 `5239351a…9e37`, the delivered bytes), no open artifacts PR -> **0.2.38 verified unused**. Manifest re-cut 0.2.37 -> 0.2.38 (`horizon-mod.toml`, `Cargo.toml`). The delivered package at the gate was 144,445 B, `5239351a8c52c6bb153e6d8da07cfb9a75b4ba10c2af1344e09804d5715e9e37`, manifest 0.2.37. Jar census at the gate: 54 item-model names in the 13.2.5 jar, 29 carried before this slice.

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT) and the 13.2.5 jar.** Warp Drive:
`ModItems.java:439-449` `.equipable().durability(config.durability).component(ENDER_PEARL_HUNGER_COST,
new EnderPearlHungerCost(config.enabled, config.hungerCost, config.durability.damagePerActivation,
config.cooldown)).component(ENDER_PEARL_DAMAGE_IMMUNITY, config.nullifyEnderPearlDamage)`;
`ItemConfigs.WarpDrive`: `enabled` default true, `hungerCost` default **2** (`NON_NEGATIVE_INT`),
`nullifyEnderPearlDamage` default **true**, `cooldown` `defineCooldown(0)`, inner
`TriggerBasedDurabilityCategory(128)`. `EnderPearlItemMixin` wraps `ItemStack.consume` in
`EnderpearlItem.use`: when a warp drive carrying the hunger-cost ability is worn, `cost =
minInt(20, hungerCost)`; if `foodLevel >= cost` or creative it takes the cost (`setFoodLevel(food -
cost)` plus the eat sound, only for a positive cost and not creative), starts `cooldown * 20` ticks
on the drive and wears it, and returns without consuming the pearl; otherwise the pearl is consumed.
`ThrownEnderPearlMixin` wraps `ServerPlayer.hurtServer` in `ThrownEnderpearl.onHit` and skips it while
the damage-immunity ability is worn. `ComponentQuery.on(...)`'s defaults skip disabled, cooling and
cosmetic entries. Jar inventory (13.2.5): `models/item/warp_drive.json` (105 B, identical at 26.3),
`textures/item/warp_drive.png` (201 B, sha256
`769677f9505492547987b79171c1b8c7431d96bb4493544f076a541d7024d81c`, identical in the jar and the
26.3 branch), the wearable entity layers (client renderer; not carried) and
`loot_table/items/warp_drive.json` (not carried, as for 0.2.13-0.2.37).

**Pin surfaces per part, all PRESENT.** The pearl launch: `projectile_launch` (server, listen, host
`&mut dyn ServerHost`, `ProjectileLaunchEvent {player: Option<u128>, name, entity, kind}`) fires from
`add_projectile` (`game/mobs/creatures/mod.rs:2309`) inside `spawn_projectile` (`:8102`), **before**
`throw_item` consumes the held stack (`:8124`), so a held stack written back one larger is the
skipped consume. The food and cooldown writes: the `PlayerRef` handles `food`, `is_creative`,
`selected_slot`, `set_food_level`, `update_inventory_slot` and `set_item_cooldown` over
`native_player_food.rs`/`native_player_cooldowns.rs`, plus `ServerHost::item_cooldown_group`. The
damage: the pearl's teleport hurt is `hurt_player_by("minecraft:ender_pearl", damage)`
(`mod.rs:6540`), so the `living_incoming_damage` cancel is the same answer the Shock Pendant gives
for `#minecraft:is_lightning` (the brief's "a damage type the Shock Pendant already cancels" is
corrected: the type is `minecraft:ender_pearl`, not lightning; the artefact wins). The
`ender_pearl_teleport` hook exists and exposes a mutable `damage`, but two hosted runs showed the
pearl's damage still landing after it wrote 0, so the port does not claim that write; it answers
the hurt instead.

**Design.** `runtime::Artifact::WarpDrive` (29th `Loadout` slot), `WARP_DRIVE_HUNGER_COST_DEFAULT`
(2), `WARP_DRIVE_COOLDOWN_DEFAULT` (0), the `NON_NEGATIVE_INT`/`DURATION` clamps,
`WARP_DRIVE_MAX_HUNGER_COST` (20), `warp_drive_active`, `pearl_hunger_cost`, `pearl_is_kept`,
`food_after_pearl`, `pearl_cooldown_ticks`, `nullifies_pearl_damage` (also the new `blocks_damage`
branch for `minecraft:ender_pearl`), `ENDER_PEARL_ID`, `ENDER_PEARL_DAMAGE_TYPE` and the two tooltip
lines (`ender_pearl_hunger_cost.{cost,free}`, `ender_pearl_damage_immunity`);
`ServerConfig::{warp_drive_enabled, warp_drive_hunger_cost, warp_drive_nullify_ender_pearl_damage,
warp_drive_cooldown}` (parsed, clamped, formatted and round-tripped), the tooltip arm and
`generates_as_loot` following its switch. The glue adds the item key, its `ItemPart` (the right-click
equip), and `projectile_launch`: while the worn drive is enabled and the cost is payable it writes
the food level, writes the held stack back one larger (the consume that follows nets nothing) and
starts the drive's cooldown. Content: `assets/artifacts/{items,models/item}`, the upstream texture,
the lang line, the creative-tab entry and `data/artifacts/horizon/item/warp_drive.json` (stick
template, `max_stack_size` 1, rarity rare, fire-resistant).

**TDD (hosted, red first).** The first RED push (run **50604404754**) was a fmt red on one long
assert, fixed with no behaviour change; the fmt-fixed RED is run **50605384333**: fmt `EXIT:0`; unit
`EXIT:101` with exactly the designed errors (**39**: `E0425` for the missing constants/functions,
`E0599` for `Artifact::WarpDrive`, `E0609` for the missing config fields); e2e skipped by the
`needs: ladder` gate. Intermediates on the way to green, each fixed from its own log and recorded:
**50606371253** and **50609719944** (e2e: the immunity still hurt), **50611951128** (e2e: the same
after the owner's live off hand replaced the cache read -> the port dropped the
`ender_pearl_teleport` write and answers the pearl's damage type at `living_incoming_damage`, the
Shock Pendant's proven cancel), **50614335690** (e2e: a pre-existing harness flake at the campsite
loot phase - `in_list`'s `printf | grep -q` pipeline died of SIGPIPE under `pipefail`; replaced by a
pipeline-free `awk` membership test, no assertion changed), **50616133974** (e2e: the second
`wear artifacts:warp_drive` was refused because the pearl throw's 10 s cooldown was still running ->
the damage leg was reordered before the pearl leg). GREEN: **50618612036**; baseline 77 intact,
**78 passed** (75 runtime + 3 schema tests), clippy **0 warnings**, fmt `EXIT:0`.

**Hosted proof.** GitHub Actions run **50618612036** success on `test/github-actions-artifacts`,
`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (`ROUTE_RATIONALE=github primary
(pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 Sengi, 4 Groundbox, 5 CircleCI; GH active
17/20, GH core 82%)`), `ROUTE_ADMISSION backend=github allowed=yes reason=github-ok (running 17/20
queued 12/20)`. unit `78 passed … EXIT:0`; fmt/clippy `EXIT:0`; native-build
`native-7ec3f5b-6b4de4865e52 built and selected for its instance` `EXIT:0`. Exact lines:

```
health 20 (pearl damage baseline)
health 15 (carried: the pearl's damage type hurts)
health 20 (worn: the pearl's damage type is cancelled)
carried: the pearl hurts the wearer: hurt
worn: artifacts:warp_drive
worn: health 20.0, hunger 5 -> 3, pearls 1, position [0.5,201.0,0.5] -> [0.4958490114495473,201.0,1.6155398604670943]
worn: pearl kept, hunger 5 -> 3, position moved
cooldown: right click did not equip the warp drive (on cooldown)
cooldown over: right click equipped the warp drive
```

Default `PASS` + `EXIT:0` (the PASS line ends "…and the worn Warp Drive keeps the thrown ender
pearl, pays its 2 point hunger cost and nullifies the pearl damage while a carried drive consumes
the pearl and takes the damage"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted
absent (selftest, must fail): observed minecraft:chest[facing=north,type=single,waterlogged=false]
at 44	202	46` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the
warp phases carry their own inversions in the same shape). Nine frames were captured
(`SHOT_GATE=PASS frames=9`) and read-open; the warp frame shows the drive in the off hand, full
hearts, and the chat's "Applied 5.0 damage" (carried) followed by "Target is invulnerable to the
given damage type" (the worn cancel). Verdict in
`ports/_shared/evidence/artifacts/shots-50618612036/visual-verdict.txt`; the PNGs were deleted after
the verdict (the manifest keeps the hashes). Logs mirrored to
`ports/_shared/evidence/github-actions-probes/artifacts/run-50618612036/`.

**Package duty (hosted).** `BUILD1_SHA256 = BUILD2_SHA256 =
f48588728251a3918585e3041ed345998736fcd2d5e060af8f4387837bd46732`, `BUILD_CMP=identical`,
**149,227 B**, pin `7ec3f5b…`; `package-check.log` `EXIT:0`; `package-fits.log` `7ec3f5b  made for`
`FITS_EXIT=0`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to
`ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` ->
1/1 package(s) verified.

**Coverage.**

| Family | Evidence |
|---|---|
| `warp_drive` item (id, model, texture, lang, creative tab) | tested: `giveable: artifacts:warp_drive x1`, `worn: artifacts:warp_drive` through the mod's own right click |
| a thrown pearl is kept, costs `min(20, hungerCost)` food, starts the cooldown | tested: `worn: health 20.0, hunger 5 -> 3, pearls 1` and the equip refused on cooldown then allowed; unit `warp_drive_rules_match_upstream` |
| the pearl's teleport damage is cancelled | tested: `/damage @s 5 minecraft:ender_pearl` carried `health 15`, worn `health 20`; unit `blocks_damage` asserts |
| wear (128, 1 per activation) and the broken model variant | not carried (no wear state, deviation 3) |
| the eat sound | not carried (no audio readback) |

**Gaps.** The wear (128) and the broken model variant are not carried (deviation 3), nor is the eat
sound (no audio readback). Upstream's component query skips a drive that is on cooldown, so a
positive cooldown also suppresses the damage immunity for the very throw that started it; the port's
loadout carries no cooldown state, so the immunity applies whenever the drive is worn and configured
(the e2e pins a 10 s cooldown, where upstream would take the pearl damage). Upstream gates only the
hunger cost on `enabled` (the immunity follows `nullifyEnderPearlDamage`); the port gates both on the
item switch like every artifact.

## 0.2.39 — Umbrella: the shield half blocks a hit while worn (umbrella, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 10 frame(s), sha256 c742fcc1091c21599ae7d8c1c844cf24ff75edfb5b10e2d281941078dfa2d31b fe68ace305b5467262b80112329244147c5458e56dae544496aef90283322ce2 fd98e1bcb12d17b9593baa81054b29f452748d59dde0d84fce1060bc519a2e91 1ec2861a2cb5a3ee1552d869840e5ba2d7acd433ed49412087d122347a4eb83d c1f0b7070b46a373e9d7a2fb23f1c96b78edda1d6c486e2c9d477e42c450b87f 9181d868e18951e3bf86048906846778805e90c4aa1c76e97696886c547d7120 3864f7c2b7178702dd78de79d42b62d413ff94e2f843ff628368958c9fd41ed2 8722fb80a86ed4ef4d82a7b96db77f7eb150131dfbc7d59a563c21dbebab1f11 d3b6d1004fbdf59d32906c06002a14a5c54b813ccc3a8ee9a586841bf5fc2437 812a4a910792f0977c3049baacd6196ee66b95808a0a4def8fa1b0d0078b05d0, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.39.log`. Scoped goal quoted from the 0.2.38 notes tail `## Next slice` (the umbrella's shield half). `licence-gate.py artifacts` exit 0 ("MIT status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("OURS on main ... publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 (already ported, continuation slice). Merge state re-checked 2026-12-20: registry `main`'s newest version is **0.2.38** (sha256 `f4858872…` = the delivered bytes), no open artifacts PR -> **0.2.39 verified unused**. Manifest re-cut 0.2.38 -> 0.2.39 (`horizon-mod.toml`, `Cargo.toml`). The delivered package at the gate was 149,227 B, `f48588728251a3918585e3041ed345998736fcd2d5e060af8f4387837bd46732`, manifest 0.2.38.

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT) and the 13.2.5 jar.**
- `ModItems.java:70-120`: the umbrella is an OFFHAND equippable (`setSwappable(false)`), durability, HANDHELD_GLIDER (`config.isGlider`), BLOCKS_ATTACKS (`config.isShield`), and vanilla `DataComponents.BLOCKS_ATTACKS` = `BlocksAttacks(0.25F, 1, [DamageReduction(90, empty, 0, 1)], ItemDamageFunction(3, damagePerBlockedAttackBase, damagePerBlockedAttackFactor), bypassedBy #minecraft:bypasses_shield, shield block/break sounds)`, plus the main-hand weapon modifiers (ATTACK_DAMAGE stone bonus, ATTACK_SPEED (1/0.75)-4) and the spear-like animation/range.
- `ItemConfigs.java:1062-1105` Umbrella: `isShield` true, `isGlider` true, durability `336 * 2` = 672, `damagePerAttack` 1, `damagePerBlockedAttackBase` 1, `damagePerBlockedAttackFactor` 1.
- `UmbrellaHelper`: glide = `!onGround && delta.y < 0 && !slow_falling && !(in water && !sinking) && holding upright (not using/swinging that hand)` -> `fallDistance = 0`; `EntityMixin`: `isInRain` false while holding upright; `ServerGamePacketListenerImplMixin`: the floating kick skips while holding upright.
- Jar inventory (13.2.5): the six umbrella models, `textures/item/umbrella_gui.png` + `umbrella_held.png`, `loot_table/items/umbrella.json`; the 26.3 branch's `textures/item/umbrella.png` (sha256 `02e595b8…`, carried) is byte-identical to its own.

**Pin surfaces per part.**
- Shield: `living_shield_block` v2 **PRESENT** (server, listen, level host): `LivingShieldBlockEvent {entity, kind, source, damage, original_blocked, block: &mut ShieldBlock}`; the hit sequence calls `apply_blocking` (`horizon-world/src/living_hurt.rs:214`) after `living_incoming_damage` and before the armor/freeze reductions; a forced block stops the whole hit (`no_block`, `health.rs:527-535`).
- Glide: `entity_reset_fall_distance`/`entity_set_fall_distance` **PRESENT** (`host/entities.rs:831,844`) and `entity_on_ground` (:298); the full condition set is a later audit -> the next slice candidate.
- Rain block: **no hook** (0 matches for a rain hook in `surface.json`; no `isInRain` host read) -> `blocked(no isInRain hook)`.
- Flying kick: no player-move hook -> `blocked(no player-move hook)`.

**Design.** `runtime::Artifact::Umbrella` (30th `Loadout` slot), `UMBRELLA_IS_SHIELD_DEFAULT` (true), `SHIELD_BYPASS_DAMAGE_TYPES` (the 26.3 `#minecraft:bypasses_shield` resolved: 19 `#minecraft:bypasses_armor` members + 11 direct, checked entry-for-entry against the prepared root), `bypasses_shield`, `umbrella_shield_active` (`enabled && isShield && worn`) and `umbrella_blocked_damage` (the whole hit, or None for a bypassing or zero-damage one); `ServerConfig::{umbrella_enabled, umbrella_is_shield}` (parsed and round-tripped). The glue adds the item key, its `ItemPart` (the right-click equip) and `living_shield_block`: for a hit not already blocked by vanilla, the worn loadout is read from the tick cache and the event's block is forced (`blocked = true`, `blocked_damage = the hit`, `shield_damage = 0` because no wear state is carried). Content: `assets/artifacts/{items,models/item}/umbrella.json`, the 26.3 upstream texture, the lang line, the creative-tab entry and `data/artifacts/horizon/item/umbrella.json` (stick template, `max_stack_size` 1, rarity rare, fire-resistant).

**Deviations recorded.** Upstream blocks only while the umbrella is *raised* (vanilla `blocks_attacks` + `isUsingItem`); the port does not carry the vanilla component and treats the worn off-hand umbrella as raised, as the port treats the off hand as worn everywhere, with the hook's forced block standing in for the shield. The shield's wear (`ItemDamageFunction(3, base 1, factor 1)` on 672) is not carried (deviation 3). The glider half, the rain block, the flying kick and the main-hand weapon half are not carried this slice (recorded below).

**TDD (hosted, red first).** RED run **50624022408**: fmt `EXIT:0`; unit `EXIT:101` with exactly the 27 designed errors (5× E0425 `bypasses_shield`, 7× E0425 `umbrella_blocked_damage`, 4× E0425 `umbrella_shield_active`, 7× E0599 `Artifact::Umbrella`, 2× E0609 `umbrella_enabled`, 2× E0609 `umbrella_is_shield`); e2e skipped by the `needs: ladder` gate (`E2E_SKIPPED ladder=failure`). A first attempt (50623532731) was a fmt red on one long assert, fixed with rustfmt's exact form and no behaviour change. The first green attempt **50624958344** had ladder success and e2e failure at `FAIL: cannot hold minecraft:stick: held ''` - the new phase held a stick it never gave after `clear_all`; the phase now gives it first, no assertion changed. GREEN run **50627022100**: baseline 78 intact, **79 passed** (76 runtime + 3 schema tests), clippy `EXIT:0` 0 warnings, fmt `EXIT:0`. The final run **50629857420** re-ran the same source with the corrected README (the packed copy must match the tree) and its e2e first failed on an unrelated pre-existing Vampiric Glove flake (`expected health 11.0, got 10.8`: the cow was at 4 HP, capping the dealt damage); the failed e2e job was re-run on the same head and the whole run is success: ladder `success`, e2e `success`, unit 79 passed, fmt/clippy `EXIT:0`, native-build `native-7ec3f5b-f781a44457ce built and selected for its instance` `EXIT:0`.

**Hosted proof.** GitHub Actions run **50629857420** success on `test/github-actions-artifacts` (the head carrying the final tree), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (`ROUTE_ADMISSION backend=github allowed=yes reason=github-ok (running 12/20 queued 17/20)` on the first run; the final head's dispatch was refused for queue backlog and its push-triggered run was the one watched). Exact umbrella lines:
```
health 20 (umbrella block baseline)
health 15 (stick control: the hit hurts)
health 15 (carried umbrella: the hit hurts)
worn: artifacts:umbrella
health 20 (worn: the umbrella blocks the hit)
```
Default `PASS` + `EXIT:0` (the PASS line ends "…and the worn Umbrella blocks a golem's hit (health stays 20 while a stick or a carried umbrella drops to 15)"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=east,type=single,waterlogged=false] at 42 202 43` + `EXIT:1`. Ten frames captured (`SHOT_GATE=PASS frames=10`), each read-open against its parsed assertions; the umbrella frame shows the umbrella in the off hand, full hearts and "Target is invulnerable to the given damage type" after "Applied 5.0 damage". Verdict in `ports/_shared/evidence/artifacts/shots-50629857420/visual-verdict.txt`; PNGs deleted after the verdict (`shots-manifest.txt` keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50629857420/`.

**Package duty (hosted).** `PACKAGE_SIZE=152938`, `PACKAGE_SHA256=65a20003a88c1c4cd397351c3ec9036921e718949d9e2634536d9c810968b45f`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> `1/1 package(s) verified` (every packed file is the tree's bytes).

**Coverage.**

| Family | Evidence |
|---|---|
| `umbrella` item (id, model, texture, lang, creative tab) | tested: `giveable: artifacts:umbrella x1`, `worn: artifacts:umbrella` through the mod's own right click |
| the shield half: a worn umbrella blocks a hit in full | tested: golem hit, stick 20 -> 15, carried umbrella 20 -> 15, worn umbrella stays 20; unit `umbrella_rules_match_upstream` |
| the shield's bypass set (`#minecraft:bypasses_shield`) | tested: unit `umbrella_rules_match_upstream` (on_fire/fall/magic/lightning_bolt not stopped, mob_attack stopped) |
| the glider half (fall distance reset) | not carried: next-slice candidate (see `## Next slice`) |
| the rain block | blocked(no isInRain hook) |
| the flying kick | blocked(no player-move hook) |
| the main-hand weapon half (spear attack, damage/speed modifiers) | not carried this slice (a weapon surface, not the worn effect) |
| wear (672) and the broken model variants | not carried (no wear state, deviation 3) |

## Next slice

- **Family:** the umbrella's glide half - `UmbrellaHelper.shouldGlide` resets the fall distance
  every tick while falling with the umbrella held upright (not slow-falling, not in water unless
  sinking, not using/swinging that hand). The pin exposes `entity_reset_fall_distance` /
  `entity_set_fall_distance` and `entity_on_ground`; the gate must audit the remaining reads
  (velocity, effects, water, held item, using/swinging) and port the rule on the proved tick path.
  The rain block stays `blocked(no isInRain hook)` and the flying kick `blocked(no player-move hook)`.
- **Why it fits the tier:** the item is already carried by 0.2.39; one pure rule on a proved tick path.
- **In-game assertion:** hold the umbrella, step off the sky platform and fall 10 blocks: no hurt
  while worn vs the hurt a stick control takes; `SELFTEST=1` inverts the unchanged read to `EXIT:1`.

## 0.2.40 — Umbrella: the glide half resets the fall distance (umbrellaglide, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 11 frame(s), sha256 f91388bfcf3244a7351da4876a0cf20b04d002fca0e2baed542ab91a96706f8b 5f13ae72c707df2c5b13adf4253d06dd60e49e4ef3d7b2b31122c9c98b6b78d7 15a92384dfc3bc20d6f3f4880e67436a13f68ad548c45834e072f33c496f02ff 481376e7d82faa31aaf61ef05668f7a2626183b790b70cf336d0555c682ad471 7a60409158db7b86c38395d8be4f22f922d6d508d1e5e41004a536d5f791a8f7 619f89428bdbe0d76d9739b24f21041e54d14ea02d52f90db32f6fa09e91b442 b44cbd7fb744efb561a3a350ee494113e25aad6eb7c8ff2a6a20876f6f8c2218 08038da6a45eca84a376103837561e6d7cde4d0c19e63ed2e8edd5cc810ffed3 fbcb5fc732124d903f9d9970569b17c143756b4162b53a3cce3076f01963f7e6 fa553b8436cd88131b5d123295111486927acbfba6823e9a96e6eaa9c65a6da6 190c3e04756fad2d20e89e51c6e2d63580d9392b925a4df3df0f5ece54b35314, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.40.log`. Scoped goal quoted from the 0.2.39 notes tail `## Next slice` (the umbrella's glide half). `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 (already ported, continuation slice). Merge state re-checked 2026-12-20: registry `main`'s newest version is **0.2.38** (sha256 `f4858872…`), PR **#3356** OPEN carrying 0.2.39 (`submit/artifacts-0.2.39`, title "Update artifacts 0.2.39"), the author release is `artifacts-0.2.39` -> **0.2.40 verified unused** (0 occurrences on `main` and on the PR branch). Delivered package at the gate: 152,938 B, sha256 `65a20003…b45f`, manifest 0.2.39. #3356 merged during the slice (registry `main` is now 0.2.39), so the next publish is an Update from 0.2.39 and 0.2.40 stays unused. Manifest re-cut 0.2.39 -> 0.2.40 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the 26.3 branch `14802e8` (MIT) and the jar.** `UmbrellaHelper.java:21-42` is the whole rule: `!entity.onGround() && entity.getDeltaMovement().y < 0 && !entity.hasEffect(MobEffects.SLOW_FALLING) && !(entity.isInWater() && !ModDataComponents.SINKING.on(entity).findAny()) && isHoldingUmbrellaUpright(entity, true)`, and `onLivingUpdate` writes `entity.fallDistance = 0` when it holds. `isHoldingUmbrellaUpright` checks either hand: the stack carries the `HANDHELD_GLIDER` ability, is not disabled/broken, (allowCosmetic true here), `!entity.isUsingItem() || entity.getUsedItemHand() != hand`, and `!entity.isSwinging() || entity.getCurrentSwing().hand() != hand`. `ArtifactHooks.java:55-63` calls it from `livingUpdate` only while `!entity.onGround()`. The jar census (13.2.5, `unzip -l`): `artifacts/item/UmbrellaItem.class`, `artifacts/item/UmbrellaHelper` is in the 26.3 source, the six umbrella models, `umbrella_gui.png`/`umbrella_held.png`, `loot_table/items/umbrella.json`; the port already carries the item since 0.2.39.

**Pin surfaces per read.** `entity_on_ground` **PRESENT** (`mod_api_generated_host.rs` `on_ground`, `host/entities.rs:298`); `entity_velocity` **PRESENT** (`velocity`, `host/entities.rs:292`, API 379, "the entity's velocity in blocks a tick (Entity.getDeltaMovement)"); `entity_is_in_water` **PRESENT** (`is_in_water`, `host/entities.rs:538`); `living_effect` + `Registrar::effect_key` **PRESENT** (the slow-fall read, the 0.2.21 precedent); `living_hand_item` **PRESENT**; `living_item_use_remaining` + `living_used_item_hand` **PRESENT** (the using half); `entity_reset_fall_distance` / `entity_set_fall_distance` **PRESENT** (`BackendMut`, `host/entities.rs`). The swing half has **no read**: `living_swing` is a write and `player_arm_swing` carries no hand (its event is empty), so `blocked(no swing-state read)`. Upstream's `SINKING` is an item component and the pin has no component read; the port's one worn slot stands in (the worn charm of sinking, enabled).

**Design.** `runtime::SLOW_FALLING_EFFECT_ID`, `UMBRELLA_IS_GLIDER_DEFAULT` (true, `ItemConfigs.Umbrella.isGlider`), `umbrella_held_upright` (the hand rule), `sinking_active` (the worn charm stand-in) and `umbrella_glide_applies` (the whole condition); `ServerConfig::umbrella_is_glider` (parsed, formatted and round-tripped). The glue resolves `minecraft:slow_falling` once in `register`, and `apply_umbrella_glide` in `player_tick_post` reads `on_ground`, `velocity[1]`, `is_in_water`, the slow-falling effect, both hands' stacks and the using hand, then calls `entity.reset_fall_distance(host)` when the rule holds. That is the proved per-tick path (`player_tick_post`), the same moment as upstream's `livingUpdate`; a landing tick therefore sees only the last tick's fall distance.

**Deviations recorded.** The swing-hand guard is `blocked(no swing-state read)` and reads as not swinging. The sinking input is the worn charm of sinking rather than upstream's component on any equipped item (the port has one worn slot). The water and slow-falling branches are unit-proved only: the in-game leg is the open-air fall. The wear (672) stays not carried (deviation 3); the rain block and the flying kick stay blocked.

**TDD (hosted, red first).** RED run **50637153179** (head `a7ec305`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 18 designed errors (16×`E0425`: `umbrella_glide_applies` ×8, `umbrella_held_upright` ×5, `sinking_active` ×2, `SLOW_FALLING_EFFECT_ID` ×1; 2×`E0609` `umbrella_is_glider`); e2e skipped by the `needs: ladder` gate (`E2E_SKIPPED ladder=failure`). Intermediates recorded: **50636591511** fmt `EXIT:1` (one rustfmt diff on the long assert, applied with no behaviour change) and **50638173206** compile red (`LivingRef` not imported; `Hand::OffHand` is `Hand::Off`), both fixed from the SDK surface. GREEN: **50638666663**; baseline 79 intact, **80 passed** (77 runtime + 3 schema tests), fmt/clippy `EXIT:0`, 0 clippy warnings.

**Hosted proof.** GitHub Actions run **50638666663** success on `test/github-actions-artifacts` (head `40dda87`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (a queue-stalled GitHub circuit refused a separate dispatch; the push-triggered run was the one watched - an observation route, not a run failure). unit `80 passed … EXIT:0`; fmt/clippy `EXIT:0`; native-build `native-7ec3f5b-6ae86b4ddb7c built and selected for its instance` `EXIT:0`. Exact glide lines: `health 13 (no umbrella: the 10-block fall hurts: hurt)`; `health 13 (umbrella carried while a stick is held: the fall still hurts: hurt)`; `health 20 (held umbrella: the fall distance resets, no hurt)`; `health 13 (stick control: the 10-block fall hurts: hurt)`. Default `PASS` + `EXIT:0`. Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=north,type=single,waterlogged=false] at 45	202	46` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the glide phase carries its own `(selftest, must fail)` inversion in the same shape). Eleven frames captured (`SHOT_GATE=PASS frames=11`), each read-open against its parsed assertion; the umbrella-glide frame shows full hearts after the fall with the umbrella held. Verdict in `ports/_shared/evidence/artifacts/shots-50638666663/visual-verdict.txt`; PNGs deleted after the verdict (`shots-manifest.txt` keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50638666663/`.

**Package duty (hosted).** `PACKAGE_SIZE=155088`, `PACKAGE_SHA256=87b525d72454b3d03e17d94cb57ee4fc50b98d8d7b537a479ded666f7d098eb6`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> `1/1 package(s) verified` (every packed file is the tree's bytes, including README.md).

## Next slice

- **Family:** the umbrella's main-hand weapon half - `ModItems.java:70-120` registers the umbrella's own
  `ItemAttributeModifiers` for `EquipmentSlotGroup.MAINHAND`: `ATTACK_DAMAGE` with
  `ToolMaterial.STONE.attackDamageBonus()` (`ADD_VALUE`) and `ATTACK_SPEED` with
  `(1 / 0.75F) - 4` (`ADD_VALUE`), plus the spear-shaped attack animation/range components.
  The gap line is the 0.2.39 coverage row's "the main-hand weapon half (spear attack, damage/speed
  modifiers) | not carried this slice (a weapon surface, not the worn effect)". The pin exposes the
  same `replace_attribute_modifier` path the worn attribute artifacts proved, keyed on the main-hand
  stack instead of the worn slot.
- **Why it fits the tier:** the item is already carried; one pure attribute rule on the proved
  read/write path (no new hook, no entity, no renderer).
- **In-game assertion:** hold the umbrella in the main hand (not the off hand) and read
  `/attribute @s minecraft:attack_damage get` (1.0 carried -> 1.0 + the stone bonus, 1 at the current
  tables -> 2.0 held) and `/attribute @s minecraft:attack_speed get` (4.0 -> 1.3333 held); a stick
  control leaves both at their base, and `SELFTEST=1` inverts one read to `EXIT:1`. The exact stone
  bonus is re-derived from the 26.3 vanilla tables at that slice's gate.

## 0.2.41 — Umbrella: the main-hand weapon modifiers (umbrellaweapon, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 12 frame(s), sha256 331ddb70bb66884ad16eda177d24f4b07c25e1c53cb1d52e9d81e5c49d9ab6a1 467d979f02404a6d645e887529767d9025449d5d9748875b324d94e4573a9dd3 00d7a6b7b1637f8b1f38a6528b64fc0a121253ab3a67043d7e005482d4b630b6 2ec25ee732f351ef332722c133334e69c26e12ffc0c7d80f25221360d92234bf 744a9b5b303d0bd4e36b6b7215a6f64b69037f93efb114497a74243c74dc124e e8a5595c3fd20f97452a9182b08d720523d60a807518cb88b4397d905ea86a73 410306e62bae901e9367ab10fa328fc24831fcd598410296f9ad6e5e1175729b 5b325d5c4a4be6f8fc284dc8e57756465acff8dc9e215792f8848ceb04a91c35 fa359f3d1de538008e954f995be95493938eab8e6e8e99ec5562f725b3584764 bfa3a3e47cf5dc9467c4743a181406b913297e80cfe325840781d1d46713377f 29a5a8d72fb40c643b7665ab7691c131fdcf2067164e70ff7e699f9dfe22cea5 e3f649ebd1f631d18b4c1359ec124ec57513295bb13efa7db9edcd0326a27308, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.41.log`. Scoped goal quoted from the 0.2.40 notes tail `## Next slice` (the umbrella's main-hand weapon half). `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 (already ported, continuation slice). Merge state re-checked 2026-12-20: registry `main`'s newest version is **0.2.40** (sha256 `87b525d7…`, the delivered bytes), no open artifacts PR (only #3059 for another mod) -> **0.2.41 verified unused**. Delivered package at the gate: 155,088 B, sha256 `87b525d72454b3d03e17d94cb57ee4fc50b98d8d7b537a479ded666f7d098eb6`, manifest 0.2.40. Manifest re-cut 0.2.40 -> 0.2.41 (`horizon-mod.toml`, `Cargo.toml`) and the umbrella description extended with the weapon half.

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT) and the 13.2.5 jar.** `ModItems.java:70-120` builds `ItemAttributeModifiers` with two `EquipmentSlotGroup.MAINHAND` entries: `ATTACK_DAMAGE` = `ToolMaterial.STONE.attackDamageBonus()` (`ADD_VALUE`, id `Item.BASE_ATTACK_DAMAGE_ID`) and `ATTACK_SPEED` = `(1 / 0.75F) - 4` (`ADD_VALUE`, id `Item.BASE_ATTACK_SPEED_ID`). The stone bonus is re-derived from the prepared 26.3 root's `items.json`: `minecraft:stone_sword` carries `base_attack_damage` 4.0 and `minecraft:wooden_sword` 3.0, and wood's tier bonus is 0 -> **STONE.attackDamageBonus() = 1.0**; the attack speed is `1.3333333333333333 - 4 = -2.666666666666667`, so the player's base 4.0 reads 1.3333. Jar census (`unzip -l`, in the gate log): the umbrella item and its models/textures are already carried since 0.2.39; nothing new to carry.

**Pin surfaces.** `living_hand_item` (`hand_item`, generated host `mod_api_generated_host.rs:3300`) reads the main-hand stack, and `replace_attribute_modifier` / `remove_attribute_modifier` on `LivingRef` are the same write path every worn attribute artifact proved (the package's `uses.json` already lists them). No new hook.

**Design.** `runtime::UMBRELLA_ATTACK_DAMAGE_BONUS` (1.0), `UMBRELLA_ATTACK_SPEED_MODIFIER` (`(1.0 / 0.75) - 4.0`) and `umbrella_weapon_effects(held_in_main_hand, config) -> [AttributeEffect; 2]` (both `ADD_VALUE`, present only when the umbrella is in the main hand and the item is enabled). The glue splits the old `apply_attributes` write loop into a shared `apply_attribute_effects`, and `apply_umbrella_weapon` reads `Hand::Main` and feeds it; called from `player_tick_post` and `player_inventory_changed` beside the worn effects, so the modifiers are removed the tick the umbrella leaves the hand.

**Deviations recorded.** The modifier ids are the port's namespace (`artifacts:umbrella/attack_damage`, `artifacts:umbrella/attack_speed`) rather than upstream's vanilla `minecraft:base_attack_{damage,speed}`, so they cannot collide with a held item's own modifiers; the amounts are upstream's. The spear-shaped animation/attack-range components are not carried (no item-component surface for them in the port's content), and the wear (672) stays not carried (deviation 3). The main-hand key is the stack in `Hand::Main` at tick time, not vanilla's equipment-slot group.

**TDD (hosted, red first).** RED run **50644315482** (head `ce8b9ce`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 5 designed errors (1x `E0425` `UMBRELLA_ATTACK_DAMAGE_BONUS`, 1x `E0425` `UMBRELLA_ATTACK_SPEED_MODIFIER`, 3x `E0425` `umbrella_weapon_effects`); e2e skipped by the `needs: ladder` gate (`E2E_SKIPPED ladder=failure`). The first green attempt **50646000092** (head `ba9f048`) compiled clean and ran 80 passed / 1 failed: the new test's exact-float literal asserted `-2.6666666666666665` while `(1/0.75)-4` evaluates to `-2.666666666666667` (last-bit difference) - a test bug, the product code was right. The test now asserts `UMBRELLA_ATTACK_SPEED_MODIFIER` itself and the in-game read (`4.0 + modifier` ~= 1.3333). GREEN run **50646825663** (head `707daf2`): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **81 passed** (78 runtime + 3 schema tests).

**Hosted proof.** GitHub Actions run **50646825663** success on `test/github-actions-artifacts` (head `707daf2`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (the dispatch admission was refused for queue backlog/circuit-open twice; the push-triggered runs were watched - an observation route, not a run failure). native-build `native-7ec3f5b-7d86a41cea37 built and selected for its instance` `EXIT:0`. Exact umbrella-weapon lines:
```
== Umbrella: the main-hand weapon half ==
minecraft:attack_damage = 1.0 (stick control: no weapon damage bonus)
minecraft:attack_speed = 4.0 (stick control: no weapon speed bonus)
minecraft:attack_damage = 2.0 (held: the stone tier damage bonus)
minecraft:attack_speed = 1.333333333333333 (held: (1/0.75)-4 attack speed)
screenshot: umbrella-weapon.png (the umbrella held in the main hand)
```
Default `PASS` + `EXIT:0` (the PASS line now ends "…and the Umbrella held in the main hand raises attack damage 1.0 to 2.0 and attack speed 4.0 to 1.3333 while a stick leaves both at base"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=north,type=single,waterlogged=false] at 44	202	46` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the new phase carries its own `(selftest, must fail)` inversion in the same shape). Twelve frames captured (`SHOT_GATE=PASS frames=12`), each read-open against its parsed assertion - the umbrella-weapon frame shows the chat's 1.0/4.0 (stick) then 2.0/1.3333 (held umbrella) with the umbrella in the main hand and full hearts. Verdict in `ports/_shared/evidence/artifacts/shots-50646825663/visual-verdict.txt`; PNGs deleted after the verdict (`shots-manifest.txt` keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50646825663/`.

**Package duty (hosted).** `PACKAGE_SIZE=156610`, `PACKAGE_SHA256=9e26280e438c4cfa112a794257604f64318194d983a2c9d78c416bb2d4f3e5f9`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> `1/1 package(s) verified`.

**Coverage.**

| Family | Evidence |
|---|---|
| the main-hand weapon half: ATTACK_DAMAGE +1 (stone tier) and ATTACK_SPEED -2.6667 while held | tested: stick 1.0/4.0, held umbrella 2.0/1.3333; unit `umbrella_weapon_modifiers_match_upstream` |
| the main-hand key vs the worn off-hand slot | tested: the shield/glide phases wear it in the off hand, the weapon phase holds it in the main hand; unit asserts the same ids are removed when not held |
| the modifier ids (port namespace, not vanilla base ids) | tested: unit `umbrella_weapon_modifiers_match_upstream` |
| the spear attack animation / attack range components | not carried (no item-component surface in the port's content) |
| wear (672) and the broken model variants | not carried (no wear state, deviation 3) |

**Gaps.** The spear animation/range and the wear stay not carried (recorded above); the weapon modifiers are applied from the main-hand stack on the tick path, so a stack swap and an attribute read in the same tick see the previous tick's modifiers, like every worn attribute artifact (deviation 9's shape).

## 0.2.42 — Umbrella: the spear components, attack range and damage type (umbrellaspear, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 13 frame(s), sha256 1dd86528bed54e8b8280217bb5bf2dd3de32c5968eb2feb2d58a0240d6d0ead5 4f2b047888c6485fd5ff3964528958880c561ba0c8efa4c6d987308b77966323 2cbeb6c35db6b9be881bb6ec7b07339bc4509c81bd987bf6e664b595ac95719b 8bf59733870df43fdd8b2a79baddced3694f6ceaa03ba0bdc86292f6f11d21b3 2f43e9a89aaca2ae4b438792a797811e9bf40ac941573fa1c580ce9aa3f2b547 f7d25489179e08e48207e2268aa14155f9c66bf152d1a23cc0b56f5e5d9052da 4a60c46e9c176f857d5ee16f77f2d53b8bd80ec432cbd8d8b3c051c8c413f58e d4f7e8429d29484150607320e4413d990773396b4a89f919a8ba054cb10eb765 90ff7bbafc8588b67b65a2a9a947572d4d21a7f1de3149b0733b39197f87eb98 d1bf0ca1cf6875f44545194aa94a103a28c352d29662942e39c32a97eeefa62d a132dfed7cf14be6b7c410555b953536165ab473e7c22d0be79e4ff1f63cc42e 3caff1b3e1d8041b3480236efe1c805f0d63bc64ffb1f38b27b4986b2e8231f5 04d4e0e21ff4a11096fb16ba63de8c6e363dc051e3b68373102e9070124e557f, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.42.log`. Scoped goal quoted from the brief: "the umbrella's remaining weapon surface beside the modifiers: the spear-shaped `ATTACK_ANIMATION` (`SwingAnimationType.STAB`, 15 ticks), `PIERCING_WEAPON`, the `minecraft:spear` damage type and `ATTACK_RANGE` (`ModItems.java:70-120`)". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-20: registry `main`'s newest version is **0.2.41** (the delivered bytes `9e26280e…`), no open artifacts PR (only #3059, another mod) -> **0.2.42 verified unused**. The delivered package at the gate was 156,610 B, `9e26280e438c4cfa112a794257604f64318194d983a2c9d78c416bb2d4f3e5f9`, manifest 0.2.41. Jar census at the gate: the umbrella item, models and textures are already carried since 0.2.39; nothing new to carry.

**The artifact, re-derived from the 26.3 branch `14802e8` (MIT).** `ModItems.java` registers the umbrella with `ATTACK_ANIMATION` = `SwingAnimation(STAB, (int) (0.75F * 20))` = 15 ticks (:92), `PIERCING_WEAPON` = `PiercingWeapon(true, false, SPEAR_WOOD_ATTACK, SPEAR_WOOD_HIT)` (:94-100), `DAMAGE_TYPE` = `DamageTypes.SPEAR` (:102), `ATTACK_RANGE` = `new AttackRange(0, 3.5F, 0, 5.5F, 0.25F, 0.5F)` (:104-105) and `MINIMUM_ATTACK_CHARGE` 1F (:106).

**Pin surfaces per part (exact greps in the gate log).**
- `ATTACK_RANGE` **PRESENT**: `hand.rs:153-176` reads the held stack's `minecraft:attack_range` (defaults for the pick, `:183-192` `within_attack_range`, `:195-223` `stack_attack_range`, `:348-352` the tick pick, `:368-373` `held_range_allows`).
- `DAMAGE_TYPE` **PRESENT**: `mace.rs:151-174` `stack_melee_damage_type` reads the held stack's `minecraft:damage_type` (used by `attack_source` `:189-206`, `entities/melee.rs:275`, `lan_pvp.rs:322,744`).
- `ATTACK_ANIMATION` **blocked(no attack_animation component read)**: the component is a known id and a recipe/command/model/datafix value, but the player's swing animation reads `Kinetic::of(item)` (`hand.rs:1141-1144`), which matches vanilla spear ids only (`spear.rs:91`).
- `PIERCING_WEAPON` **blocked(no piercing_weapon component read)**: `hand.rs:1138-1140` `piercing_weapon()` is `Kinetic::of(item).is_some()`; the one stack read (`lan_actions/attack_checks.rs:78`) is the LAN guest anti-kick range check, not a jab or animation.

**Design.** `runtime::UmbrellaAttackRange` (the six upstream values, `reaches(distance, creative)` = `AttackRange.isInRange` with the margin added to either end and inclusive bounds), `UMBRELLA_ATTACK_RANGE` (0/3.5/0/5.5/0.25/0.5) and `UMBRELLA_DAMAGE_TYPE` ("minecraft:spear"). Content: the umbrella item gains `minecraft:attack_range` and `minecraft:damage_type` in `data/artifacts/horizon/item/umbrella.json`. No glue: the engine reads both components itself (the port adds no hook).

**Deviations recorded.** The attack animation and the piercing weapon have no stack read at this pin (blocked above), so they are not carried; `MINIMUM_ATTACK_CHARGE` and `WEAPON` are not part of this slice's family. The range applies to the main-hand stack only, as the pin reads it (upstream's is an item component, main-hand in practice); the wear (672) stays not carried (deviation 3).

**TDD (hosted, red first).** First RED push **50653661721** was a fmt red on one long assert (applied rustfmt's exact form, no behaviour change). Designed RED **50654890960** (head `ab05e40`): fmt `EXIT:0`; unit `EXIT:101` with exactly the new test's missing symbols (2× `E0425`: `UMBRELLA_ATTACK_RANGE`, `UMBRELLA_DAMAGE_TYPE`); e2e skipped by the `needs: ladder` gate. Intermediates on the way to green, each fixed from its own log and recorded: **50656646186** (e2e: `minecraft:damage_type=minecraft:spear` - an unquoted SNBT string cannot carry `:`, so it is quoted) and **50660910537** (e2e: the knockback leg's motion sum captured unredirected `ctl wait` replies; every wait inside the captured helpers now redirects and the informational line goes to stderr). GREEN: **50665830122** (head `299d1e8`); baseline 81 intact, **82 passed** (79 runtime + 3 schema tests), clippy `EXIT:0` 0 warnings, fmt `EXIT:0`.

**Hosted proof.** GitHub Actions run **50665830122** success on `test/github-actions-artifacts` (head `299d1e8`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (the dispatch admission was refused `circuit-open: queue-stalled`; the push-triggered run was the one watched - an observation route, not a run failure), `native-7ec3f5b-384480869d39 built and selected for its instance` `EXIT:0`. Exact umbrella-spear lines:

```
selected item: Player76916 has the following entity data: {count: 1, id: "artifacts:umbrella"}
component query minecraft:attack_range: passed (the attack range component)
component query minecraft:damage_type="minecraft:spear": passed (the spear damage type)
stick at 3.4 blocks: cow health 10.0 -> 10.0 (no hit)
umbrella at 3.4 blocks: cow health 10.0 -> 8.0 (hit)
stick hit: motion [0.0d, 0.0d, 0.0d] -> [0.4000000059604645d, 0.0d, 0.0d]
umbrella hit: motion [0.0d, 0.0d, 0.0d] -> [0.0d, 0.0d, 0.0d]
```

Default `PASS` + `EXIT:0` (the PASS line ends "…the Umbrella's spear components reach a cow 3.4 blocks away while a stick does not, and its minecraft:spear hit knocks nothing while the stick knocks"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=east,type=single,waterlogged=false] at 42	202	44` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the spear phase carries its own `(selftest, must fail)` inversions in the same shape). Thirteen frames captured (`SHOT_GATE=PASS frames=13`), each read-open against its parsed assertion; the umbrella-spear frame shows the cow's motion lines (0.4 after the stick, 0.0 after the umbrella), the umbrella held and full hearts. Verdict in `ports/_shared/evidence/artifacts/shots-50665830122/visual-verdict.txt`; PNGs deleted after the verdict (`shots-manifest.txt` keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50665830122/`.

**Package duty (hosted).** `PACKAGE_SIZE=158007`, `PACKAGE_SHA256=e64e4c28ebe0dca551f3458fcdf5f87ee850bfe54d3c91474a4653b8cc74d9aa`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Coverage.**

| Family | Evidence |
|---|---|
| the umbrella item (id, model, texture, lang, creative tab) | tested (0.2.39): `giveable: artifacts:umbrella x1`, `worn: artifacts:umbrella` |
| `minecraft:attack_range` (0-3.5, 0-5.5 creative, margin 0.25, mob factor 0.5) | tested: the component query passed; a cow 3.4 blocks away is hit by the umbrella (10.0 -> 8.0) and not by a stick (10.0); unit `umbrella_spear_components_match_upstream` |
| `minecraft:damage_type` = `minecraft:spear` | tested: the component query passed; the spear-typed hit knocks nothing (motion 0.0) while the stick knocks (0.4); unit asserts the id |
| spear attack animation (STAB, 15 ticks) | blocked(no attack_animation component read): `hand.rs:1141-1144` reads `Kinetic::of(item)` only |
| piercing weapon | blocked(no piercing_weapon component read): `hand.rs:1138-1140`; the only stack read is the LAN guest anti-kick check |
| `minecraft:minimum_attack_charge` (upstream 1F) | blocked(no minimum_attack_charge component read): the pin's `cannot_attack_with_item` hardcodes the 1.0 threshold and gates kinetic (spear) items only (`spear.rs:447-452`); upstream's 1F equals that threshold, so no behaviour gap for the umbrella |
| `minecraft:weapon` (upstream `Weapon(1, 0.0)`) | not carried: the pin reads it from the stack (`weapon_disable_blocking`, `weapon_damage`) but upstream's payload has no observable behaviour here - `disable_blocking_for_seconds` is 0.0 (26.3 `Weapon(int)` delegates with `fconst_0`, so a hit disables a shield exactly as long as a stick does), and the 1-per-attack wear needs a `max_damage` the umbrella does not carry (durability deviation 3) |
| wear (672) and the broken model variants | not carried (no wear state, deviation 3) |

**Gaps.** The animation and the piercing weapon stay blocked at this pin (the exact greps above); `minimum_attack_charge` and the `weapon` component are candidates for a later slice. The modifier ids are the port's namespace, so the range/type components are the item's own and never collide with a held item's.

## Next slice

- **Family:** the umbrella's `minecraft:minimum_attack_charge` and `minecraft:weapon` components (upstream `ModItems.java:106-107`), re-derived at the gate: does the pin read a held stack's `minimum_attack_charge` (`spear.rs:447`) and `weapon` (`mobs/spear_use.rs seconds_to_disable_blocking`)? If both are stack reads, carry them in `data/artifacts/horizon/item/umbrella.json` and prove the weapon's blocking-disable in game (a shield-raised golem hit vs the umbrella hit with the measured delay), inverting under `SELFTEST=1`.
- **Why it fits the tier:** the item is already carried; two more content components on the same readback path, no new hook.
- **In-game assertion:** hold the umbrella and hit a shield-raising mob, read the blocked hit's timing/`disable_blocking` reply; a stick control leaves the shield up, and `SELFTEST=1` inverts the read to `EXIT:1`.

## Gate-only slice - umbrella minimum_attack_charge + weapon (blocked, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked gate-only slice: no in-game leg ran, both umbrella components are inert at this pin), no frames, no visual claim

CI: backend=none (no CI dispatch: gate-only evidence slice, no hosted run); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-umbrella-weapon-charge.log`. Scoped goal quoted from the 0.2.42 notes tail `## Next slice` (the umbrella's `minimum_attack_charge` and `weapon` components, upstream `ModItems.java:106-107`). `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 (already ported, continuation slice). Merge state re-checked 2026-12-20 with `gh`: registry `main`'s newest version is **0.2.42** (`e64e4c28…`, the delivered bytes), no open artifacts PR (only #3059, another mod) -> 0.2.43 would be unused, but this slice lands no product change (below). Delivered package at the gate: 158,007 B, sha256 `e64e4c28ebe0dca551f3458fcdf5f87ee850bfe54d3c91474a4653b8cc74d9aa`, manifest 0.2.42.

**Part 1 - `minimum_attack_charge`: `blocked(no minimum_attack_charge component read)`.** `spear.rs:447` is the doc comment of the pin's only gameplay gate, `cannot_attack_with_item` (`:449-452`): `self.held().is_some_and(|s| Kinetic::of(&s.item).is_some()) && (ticker + tolerance) as f32 / delay(self.main_hand_attack_speed()) < 1.0`. The 1.0 threshold is hardcoded, the held stack's component is never read, and the gate applies only to kinetic (spear) items - the umbrella is not kinetic, so it does not even reach it. Every other `minimum_attack_charge` match is a component id in a decode/command/recipe/model table (`item_data.rs:2641`, `horizon-command/src/item.rs:74,222,393`, `ingredient_components.rs:230`, `item_model.rs:109`, `pinned_ids.rs:294`). Upstream `ModItems.java:106` sets `1F`, the same threshold, so there is no behaviour gap to close for the umbrella; a native mod only sees the SDK surface, which has no charge read.

**Part 2 - `weapon`: a stack read, but upstream's payload is inert here.** The read exists: `mobs/spear_use.rs:63-72` `seconds_to_disable_blocking` reads the mob attacker's main-hand stack via `items.weapon_disable_blocking` (`items.rs:1667-1687`), and `shield.rs:274`, `spear_players.rs:198-206`, `lan_pvp.rs:308-318` use it for a player attacker. Upstream `ModItems.java:107` is `.delayedComponent(DataComponents.WEAPON, _ -> new Weapon(config.durability.damagePerAttack.get()))` with `damagePerAttack = 1` (`ItemConfigs.Umbrella.Durability`), i.e. `Weapon(1)`. Vanilla 26.3 `Weapon.class` (read from `server-game.jar` with `javap`, the pin's own documented bytecode-query route): `Weapon(int)` invokes `"<init>":(IF)V` with `fconst_0`, so `Weapon(1) == Weapon(1, 0.0F)` and `disable_blocking_for_seconds = 0.0`: a hit with the umbrella disables a shield for exactly 0 ticks, the same as a stick (no weapon component), so the proposed umbrella-vs-stick blocking differential cannot exist. The other field, `item_damage_per_attack = 1`, only drives per-attack wear when the item has `max_damage` (`mace.rs:472-483` `weapon_wear` requires `items.get(item).max_damage > 0`); the umbrella carries none (durability deviation 3, upstream max 672). Carrying the component would therefore change package bytes and no behaviour.

**Outcome: evidence-only, no version bump.** The delivered package stays **0.2.42** (158,007 B, `e64e4c28…`); nothing is rebuilt or republished, following the "evidence-only slice is not a version" ruling. No hosted run was dispatched: there is no code or content change to prove, and the brief's blocked path makes the gate evidence the deliverable.

## Next slice

- **Family:** the umbrella's durability family, now that its route is measured - carry `max_damage: 672` (upstream `ItemConfigs.Umbrella.Durability`, 336*2) together with `minecraft:weapon` `{item_damage_per_attack: 1}`, so the engine's `weapon_wear` (`mace.rs:472-483`) wears the umbrella 1 per landed attack and it breaks at 672. The gap line is this section's part 2: wear needs `max_damage`, which the umbrella does not carry (deviation 3).
- **Why it fits the tier:** the item is already carried; one item property plus one component on the proved attack path, no new hook, and the engine does the wear.
- **In-game assertion:** survival, umbrella in the main hand, 3 landed hits on a cow: `ctl inventory` held `damage` 3/672; a stick control stays 0; the hit at 671 leaves the hand empty (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.43 — Umbrella: durability 672 and the weapon component (umbrellawear, 2026-12-20)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 14 frame(s), sha256 2b165140839e08f71b04b1d7e39781251070d06f068e4e407d89be66d534ccf6 e7c0e7f3eefefce6b79d179b60885212f72cd2764233c1574db20ecdd6055fc3 bfbf6684f7df3f4532dcf93177b45e7e8aaab864a2d2b047c514f69bfbe85cda 0aa923bab8240ab52901499fc33c69b9b1553f9e9c377ad54470a9a827bde426 080d0c82e83e6974906a2e33562ecd8a0daf06c475a6ee9c384e1e533c6bb9a6 5bacf81b50036832e461eadab441c819c5f02e4d9a2c922975320451101a6c08 b8c602eb4e8a1b0187669df6f0c859817d4e5c8af298a09784305ea1a13bb919 2bf08a3e2a3d677522dc5a0fc3ab863da8f32033dd0acac6f53e6f048c609015 5b8ef33472bcb071b3e054e0c0a47f6c6e36c24932719fc2ed05b20732a03f37 145d020a507fba2a063efb6244ada6a08bd9eef49324da006cf9a4722ef1369e 6dc671818abc742bf86f3972517b4674e23dfcc84c9c529042f3e2dfc5c20518 18aeedffb312d02887c0358ea1abd31e40ae1ded9220061a1fd394e7d648211b 1780b882426eeef394f93f53cc33244089ee5799615e08fc5b61b80028037600 31ddd384e1b478269fee89c9e2cca96cd55a380f0f8ba29f33ab72a829a1fde4, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.43.log`. Scoped goal quoted from the notes tail `## Next slice` (the gate-only umbrella section): the umbrella's durability family. `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 (already ported, continuation slice). Merge state re-checked 2026-12-20 with `gh`: registry `main`'s newest version is **0.2.42** (`e64e4c28…`, the delivered bytes), no open artifacts PR -> **0.2.43 verified unused**. Delivered package at the gate: 158,007 B, sha256 `e64e4c28ebe0dca551f3458fcdf5f87ee850bfe54d3c91474a4653b8cc74d9aa`, manifest 0.2.42. Manifest re-cut 0.2.42 -> 0.2.43 (`horizon-mod.toml`, `Cargo.toml`) and the umbrella description extended. Jar census: the umbrella item, models and textures are already carried since 0.2.39; nothing new to carry.

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT) and the 13.2.5 jar.** `ItemConfigs.Umbrella.Durability` (`ItemConfigs.java:1079-1101`): `damagePerAttack` default **1**, `damagePerBlockedAttackBase` 1 and `damagePerBlockedAttackFactor` 1 (the blocked-attack wear, not this slice), `super(336 * 2)` = **672** max damage ("default max damage is twice that of a normal shield"). `ModItems.java:107` carries `.delayedComponent(DataComponents.WEAPON, _ -> new Weapon(config.durability.damagePerAttack.get()))`, i.e. `Weapon(1)`.

**Pin surfaces per part.** `weapon_wear` (`mace.rs:472-483`) wears the held stack by `weapon.item_damage_per_attack` when `items.get(item).max_damage > 0` and the player is not creative; it runs at the end of every mob-hit path (`weapon_hit`, `mace.rs:444-468`). The stack's weapon payload is `Items::weapon_damage` (`items.rs:1689-1705`: the stack's `minecraft:weapon`, else the item prototype's). The item's durability comes from `ItemInfo.max_damage` (`items.rs:1158-1161`), and the wear write goes through `damage_stack_worn` (`durability.rs:89-140`), which projects `damage: None` - refusing all wear - unless the stack `carries_component(item, "minecraft:damage")` (`item_data.rs:799-813`). That is the measured trap of this slice: a content item carrying `max_damage` alone is **not damageable** because the `minecraft:stick` template declares no `minecraft:damage` (vanilla swords declare both: `items.json` `minecraft:iron_sword` has `minecraft:damage: 0` beside `minecraft:max_damage: 250`; the campaign convention is `bhc/data/bhc/horizon/item/red_heart_patch.json`). `ctl inventory` prints `max_damage` only for a damageable stack (`agent/mod.rs:420-436`), which is why a fresh stack read nothing.

**Design.** `runtime::UMBRELLA_MAX_DAMAGE` (672), `runtime::UMBRELLA_DAMAGE_PER_ATTACK` (1), `umbrella_damage_after_attacks` (saturating at the break point) and `umbrella_breaks_after_attack` (the hit at 671 wears the last point). Content: `data/artifacts/horizon/item/umbrella.json` gains `"minecraft:max_damage": 672`, `"minecraft:damage": 0` and `"minecraft:weapon": {"item_damage_per_attack": 1}`. No glue: the engine reads both components itself (no new hook).

**Deviations recorded.** The wear applies to the main-hand stack on every landed hit (upstream's is the item's own weapon component too). The blocked-attack wear (`damagePerBlockedAttackBase` + factor) is not carried: the port's forced block cancels the event and the vanilla shield-damage function does not run for it - recorded as the next family. The broken model variants and the `breakSound` are not carried (no wear-state model surface). The wear is not config-gated, like the attack range/type components: `MODE=control` still wears and breaks.

**TDD (hosted, red first).** RED run **50671511653** (head `fbdcffe`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 10 designed errors (2x `E0425` constants `UMBRELLA_MAX_DAMAGE`, `UMBRELLA_DAMAGE_PER_ATTACK`; 8x `E0425` functions `umbrella_damage_after_attacks` x5, `umbrella_breaks_after_attack` x3); e2e skipped by the `needs: ladder` gate. Intermediates recorded, each fixed from its own evidence:
- **50673482295** (ladder green, e2e red): the harness asserted `max_damage` on a fresh stack, which `ctl inventory` does not print (a stack is damageable only with a `minecraft:damage` component). The assertion moved after the hits, where the readout exists.
- **50677166553** (ladder green, e2e red): the pre-existing vampiric-glove leg flaked - the NoAI cow was ambient-damaged (9.0 HP at summon, 4.0 at the hit) so the capped heal read 0.8 not 1.0. Unrelated to the umbrella; the leg now guards for a full-health cow right before the measured swing (`full_cow`, assertion values unchanged).
- **50682618737** (ladder green, e2e red): three umbrella hits wore **0** - the measured root cause above (`max_damage` without `minecraft:damage` is not damageable). The fix is the `minecraft:damage: 0` component; the vampiric guard proved itself in this run (two refreshes, then heal 1.0).

GREEN: **50686170981** (head `f95ea0e`); **83 passed** (80 runtime + 3 schema tests), fmt/clippy `EXIT:0`, 0 clippy warnings.

**Hosted proof.** GitHub Actions run **50686170981** success on `test/github-actions-artifacts` (head `f95ea0e`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (the dispatch admission was refused `circuit-open: queue-stalled`; the push-triggered run was the one watched - an observation route, not a run failure; the queued run later crossed the 30 min queue-age watchdog and was re-watched with a raised limit rather than dropped), `native-7ec3f5b-2fc99480c899 built and selected for its instance` `EXIT:0`. Exact umbrella-wear lines:
```
stick control after one hit: held damage 0, held '{"count":1,"item":"minecraft:stick"}'
held umbrella before any hit: '{"count":1,"durability_left":672,"item":"artifacts:umbrella","max_damage":672}'
component query minecraft:weapon: passed (the weapon component)
three umbrella hits: held damage 3/672, held '{"components":"{\"minecraft:damage\":3}","count":1,"damage":3,"durability_left":669,"item":"artifacts:umbrella","max_damage":672}'
give damaged umbrella: {"chat":["Gave 1 [Umbrella] to Player07792"],"ok":true}
hit at damage 671: held 'null'
```
Default `PASS` + `EXIT:0` (every prior leg green in the same run). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=west,type=single,waterlogged=false] at 46	202	45` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the wear phase carries its own `(selftest, must fail)` inversion of the damage read in the same shape). Fourteen frames captured (`SHOT_GATE=PASS frames=14`), each read-open against its parsed assertion; the umbrella-wear frame shows the umbrella held in the main hand with full hearts after the wear hits. Verdict in `ports/_shared/evidence/artifacts/shots-50686170981/visual-verdict.txt`; PNGs deleted after the verdict (`shots-manifest.txt` keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50686170981/`.

**Package duty (hosted).** `PACKAGE_SIZE=158908`, `PACKAGE_SHA256=00ff629fab2e5a95da9047b5ddff99e8c56fe0d1be78b634bb0a20f25a423e31`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> `1/1 package(s) verified`.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 672 carried (`minecraft:max_damage` + `minecraft:damage` 0) | tested: the held stack reads `max_damage 672`; unit `umbrella_wear_matches_upstream` |
| `minecraft:weapon` `item_damage_per_attack` 1 worn 1 per landed attack | tested: three hits -> `damage 3/672`; the stick control stays 0; the component query passed; unit `umbrella_wear_matches_upstream` |
| breakage at 672 | tested: the hit at damage 671 leaves `held 'null'`; unit `umbrella_breaks_after_attack(671)` |
| blocked-attack wear (`damagePerBlockedAttackBase` 1 + factor 1) | not carried: the port's forced block cancels the hit and the vanilla shield-damage function does not run - the recorded next family |
| broken model variants, `breakSound` | not carried (no wear-state model surface) |

**Gaps.** The blocked-attack wear is the family's remainder (above). The wear applies from the main-hand stack at hit time, on the engine path, so no port-side state exists.

## Next slice

- **Family:** the umbrella's blocked-attack wear - upstream `BlocksAttacks.ItemDamageFunction(3, damagePerBlockedAttackBase = 1, damagePerBlockedAttackFactor = 1)` (`ModItems.java:82-90`, `ItemConfigs.java:1085-1095`): a blocked hit wears the umbrella by `base + factor * dealt damage`. The port forces the block in `living_shield_block` (`Flow::Cancel`), so the vanilla wear does not run; the glue can write the worn off-hand stack on the proved `set_equipment` path.
- **Why it fits the tier:** the item is already carried and the block is already proved; one pure rule plus one write, no new hook.
- **In-game assertion:** wear the umbrella, let the golem's 5-damage hit be blocked: `ctl inventory` offhand `damage` 6/672 (base 1 + factor 1 × 5); a stick control takes the 5 and the off hand stays empty; `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.44 - Umbrella: a blocked hit wears it (umbrellablockedwear, 2026-12-21)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 14 frame(s), sha256 f600b4898b66e9389d2063a49e74f40f7d8c23c90ad11e4a2b067d7c589e2ef3 5dbf816d560ab7dbac5e054893f29373f432d8ca35c3b51c73931051bd5b29f5 bb41e769e7a4183f22ddb6a8b4e704eb782bde2b2439e3c2c43968c66f71f334 e2afdd2edea0da82ca792baf409b4df675bd00c4d3dfeb4ea7f0b4a63cd45e9a 5d6605537abf57b607454dd6e0be07bbccd2060d03818725439e91577291d422 317203eaebdf35b108afb9d4bc0636eea84f99a7a9aec0ea6362f094813bd61f 73d53afe0051352122fa5b2ec3cc2c1ecfe896e7d5f8caeb8eb3e668c2b01d39 6b648d0906c82bb8300cd6adfc4bbe595e9f8ffbba5f0977e13dae75f22d75a1 1bf5b9da6dfcc66db9ba6cd45e0bbdef17e78a374ab763eba1c9cc14cea7c6d2 fa28ce616dda0012c48b6a62bd2ce420ad0524762780b13d45f7da32d8b52c41 520264151633e6b0b604c06861388bbb124409ecb5083f5189ab9951d4293757 dcc301402387ed5cc0e27913191a10efd093270e682f0f096389a8cfdc6451f6 2dc657e307e7ee7b1dde19b37c27f45526c67f74c8e9cba088e1043f580da03f e4adf54a1c917bd7fb9f96ea25e8b5b485dff1fa2fa0221659ee7d6c8d7a49ca, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.44.log`. Scoped goal quoted from the 0.2.43 notes tail `## Next slice` (the umbrella's blocked-attack wear). `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 (already ported, continuation slice). Merge state re-checked 2026-12-21 with `gh`: registry `main`'s newest version is **0.2.42** (`e64e4c28…`, the bytes of that slice), and PR **#3459** (`submit/artifacts-0.2.43`, "Update artifacts 0.2.43") is open carrying 0.2.43 -> **0.2.44 verified unused**. Delivered package at the gate: 158,908 B, sha256 `00ff629fab2e5a95da9047b5ddff99e8c56fe0d1be78b634bb0a20f25a423e31`, manifest 0.2.43. Manifest re-cut 0.2.43 -> 0.2.44 (`horizon-mod.toml`, `Cargo.toml`) and the umbrella description extended. Jar census: the umbrella item, models, textures and loot table are already carried since 0.2.39; nothing new to carry.

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT) and the 13.2.5 jar.** `ModItems.java:70-120` gives the umbrella vanilla `BLOCKS_ATTACKS` when `config.isShield`, with `new BlocksAttacks(0.25F, 1, [DamageReduction(90, empty, 0, 1)], new ItemDamageFunction(3, damagePerBlockedAttackBase, damagePerBlockedAttackFactor), bypassedBy #minecraft:bypasses_shield, shield block/break sounds)`. `ItemConfigs.java:1085-1095` (`Umbrella.Durability`): `damagePerBlockedAttackBase` = 1 (NON_NEGATIVE_INT) and `damagePerBlockedAttackFactor` = 1D (NON_NEGATIVE_DOUBLE), beside `damagePerAttack` 1 and max damage 672.

**Pin surfaces.** `living_shield_block` v2 PRESENT (`LivingShieldBlockEvent {entity, kind, source, damage, original_blocked, block: &mut ShieldBlock}`; `ShieldBlock {blocked, blocked_damage, shield_damage}`) - the hook is handed a `LevelRandomHost`, no entity host, so it cannot write equipment itself. `set_equipment` on `LivingRef` PRESENT (the bunny hoppers and claws wear paths) at the wearer's `player_tick_post`.

**Design.** `runtime::UMBRELLA_BLOCKED_ATTACK_THRESHOLD` (3.0), `UMBRELLA_DAMAGE_PER_BLOCKED_ATTACK_BASE` (1.0), `UMBRELLA_DAMAGE_PER_BLOCKED_ATTACK_FACTOR` (1.0), `umbrella_blocked_wear(damage)` = 0 below the threshold else `floor(base + factor * damage)`, `umbrella_damage_after_wear(current, wear)` (saturating at 672) and `umbrella_breaks_after_wear(current, wear)`. The attack wear helpers now reuse the same arithmetic. Glue: `living_shield_block` records the computed wear per wearer entity id in `State::pending_umbrella_wear`; `resolve_pending_umbrella_wear` at `player_tick_post` reads the worn off-hand stack, and writes the damaged stack back (or empties the slot at the break point) through `set_equipment`.

**Deviations recorded.** The write lands at the wearer's next tick, not in the hit itself (the hook has no entity host), so an inventory read in the same tick sees the old damage - the port's pending-hit pattern (the skull, the necklace, the pendant). The two upstream config values are port constants at their defaults, not `ServerConfig` fields (like the durability numbers). The raise requirement, the broken model variants and the `breakSound` stay not carried.

**TDD (hosted, red first).** RED run **50709278302** (head `0137982`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 13 designed errors (5x `E0425` `umbrella_blocked_wear`, 5x `E0425` `umbrella_damage_after_wear`, 3x `E0425` `umbrella_breaks_after_wear`); e2e skipped by the `needs: ladder` gate. Intermediates recorded, each fixed from its own log: **50710079241** fmt `EXIT:1` (one rustfmt diff on the golem assert, applied verbatim); **50710872551** unit `EXIT:101` with 3 errors (`E0407`/`E0425`/`E0599`: the new helper sat inside `impl Hooks` instead of `impl Mod`, moved beside `resolve_pending_fall`). GREEN run **50711673726** (head `84b9c42`): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **84 passed** (81 runtime + 3 schema tests).

**Hosted proof.** GitHub Actions run **50711673726** success on `test/github-actions-artifacts` (head `84b9c42`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (a push-triggered run on GitHub-hosted `ubuntu-24.04`; the routing rationale was queue-stalled at times, an observation route, not a run failure), `native-7ec3f5b-ff4d4596cf5a built and selected for its instance` `EXIT:0`. Exact umbrella block lines:
```
health 15 (stick control: the hit hurts)
stick control: off hand empty, no blocked wear
health 15 (carried umbrella: the hit hurts)
worn: artifacts:umbrella
health 20 (worn: the umbrella blocks the hit)
worn: offhand damage 6/672 after the blocked hit, offhand '{"components":"{\"minecraft:damage\":6}","count":1,"damage":6,"durability_left":666,"item":"artifacts:umbrella","max_damage":672,"slot":504}'
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=east,type=single,waterlogged=false] at 42	202	45` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; this phase's own wear inversion sits ahead of its health inversion in the same shape). Fourteen frames captured (`SHOT_GATE=PASS frames=14`), each read-open against its parsed assertion; the umbrella-block frame shows full hearts and "Target is invulnerable to the given damage type" after "Applied 5.0 damage", with the umbrella worn. Verdict in `ports/_shared/evidence/artifacts/shots-50711673726/visual-verdict.txt`; PNGs deleted after the verdict (`shots-manifest.txt` keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50711673726/`.

**Package duty (hosted).** `PACKAGE_SIZE=160226`, `PACKAGE_SHA256=ad95630694f2d6341d11537d62d5d63c7467dde329ab84b4b78ec4570d40eb4e`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> `1/1 package(s) verified`.

**Coverage.**

| Family | Evidence |
|---|---|
| the blocked-attack wear: `floor(base 1 + factor 1 x damage)` above the 3 threshold | tested: the golem's 5-damage blocked hit wore the worn umbrella to `damage 6/672` (`durability_left 666`); the stick control's off hand stayed empty; unit `umbrella_blocked_wear_matches_upstream` |
| the wear write path (off-hand stack damaged in place) | tested: the in-game read shows the written `damage 6` on slot 504; unit `umbrella_damage_after_wear` / `umbrella_breaks_after_wear` |
| the break point (removal at 672) | unit-proved only: `umbrella_breaks_after_wear(666, 6)`; no in-game leg (would need 111 blocked hits) |
| the disabled control (no block, no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the raise requirement, the rain block, the flying kick | not carried / blocked as recorded in 0.2.39-0.2.43 |

**Gaps.** The wear is written at the next tick (deviation above), and the break edge is unit-proved only. The umbrella's remaining surface (rain block, flying kick) stays blocked at this pin.

## Next slice

- **Family:** the Onion Ring - upstream `ModItems.java:512-524`: an edible artifact (food `nutrition(2)`) whose `POST_EATING_EFFECTS` component grants HASTE (`hasteLevel`, `hasteDurationPerFoodPoint` per food point, visible and ambient on). The port already carries the use-finish hook (`living_entity_use_item_finish`, proved by the everlasting foods) and `living_effect`; the ring's food is a content `minecraft:food` component and the haste is one pure duration rule plus one effect write.
- **Why it fits the tier:** logic tier - an item plus one effect on a proved hook, no new hook, no entity, no renderer.
- **In-game assertion:** wear the ring, right-click to eat it, then `ctl effects` reads `minecraft:haste` amplifier 0 with duration ~= 2 x `hasteDurationPerFoodPoint` while a plain apple leaves no haste; the item is consumed and the food level rises by 2; `SELFTEST=1` inverts the haste read to `EXIT:1`.

## 0.2.45 - Onion Ring: haste per restored food point (onionring, 2026-12-21)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 15 frame(s), sha256 659d5a71981139fb547d2e4e0bcaf865f8bf28153a7e90842eac0feb680a9589 d354c06928bc281b0968e93bd67731d15139075a4238fdf145c0e8ceaba21b7e 3ee4edd93320223ca0022c1afab60240dd4a6fb99650963f5a63f14256fdb3ec 45f0038a4b945015442c4d2f83a20f1242a7059c9095c30f93bb0a6091b43da0 495e9a047b578ed0d9ef742940e7f1a84e10639ec4e8455afe91f08e56e11500 92748bd291c7e8dd057f41168f064f8605738492324dfe89bd3ea7c403f81421 b52e142b0b840bed44d060b8cca6855dda9afdb25d5c655b38895a16d77e0a44 9d2ed5f1fdd68bf20585ca37c9c7d8c4ca7b5a087d0012b23d3c4daab9e6185f be1046d102e5f52df4008acd5c00e456d3beadda42db9cde1687400f9dd39dbd d24cc151b6302da06d2303268397507899d2f282f4aa6a3d1b7bb5081b5c56b7 811fb2e5a1b5abbaa417a14bb266a8386dc2736b94765ed5533c3bc4cf3213ae 16ba2dc599f69994580682e5ff1add9ee5d1f4cfcbbf57a4c8993b529941f88b 9a01fa5f70288342d7b3e03e54844b43b24de3cc8d7b5e009f5590dae7c94b4a 468326961a4f0b609364071f6aac8bcc23efb31e6b056df84f4889f8bd872be6 124d568a66253056a83d65b92c51d88359000df8b7488431e09fd20505a72d23, verdict recorded, PNGs deleted

CI: backend=github (push-triggered Tier G workflow run 50739908165 on test/github-actions-artifacts, runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.45.log`. Scoped goal quoted from the 0.2.44 notes tail `## Next slice` (the Onion Ring). `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 (already ported, continuation slice). Merge state re-checked 2026-12-21 with `gh`: registry `main`'s newest version is **0.2.42** (`e64e4c28…`), PR **#3459** (`submit/artifacts-0.2.43`) is open carrying 0.2.43, and 0.2.44 is the delivered local bytes of the previous slice -> **0.2.45 verified unused**. Delivered package at the gate: 160,226 B, sha256 `ad95630694f2d6341d11537d62d5d63c7467dde329ab84b4b78ec4570d40eb4e`, manifest 0.2.44. Manifest re-cut 0.2.44 -> 0.2.45 (`horizon-mod.toml`, `Cargo.toml`) and the description extended. Jar census: the onion ring item, model, texture and loot table are new (not carried before); the wearable layers stay not carried (no worn-artifact renderer).

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT) and the 13.2.5 jar.** `ModItems.java:512-524`: `ONION_RING = register("onion_ring", ...)` with `.equipable()`, `.durability(config.durability)`, `.properties(properties -> properties.food(new FoodProperties.Builder().nutrition(2).build()))` and `.compositeComponent(POST_EATING_EFFECTS, _ -> new PostEatingEffect(new MobEffectProvider(HASTE, config.hasteLevel, config.hasteDurationPerFoodPoint, Value.of(true), Value.of(true), ALWAYS), config.durability.damagePerActivation))`. `ItemConfigs.java:708-723` (`OnionRing`): `hasteDurationPerFoodPoint` 6 (DURATION), `hasteLevel` 2 (MOB_EFFECT_LEVEL), `TriggerBasedDurabilityCategory(640)`.

**Pin surfaces.** `living_entity_use_item_finish` PRESENT (the everlasting foods already use it); `living_add_effect` PRESENT (`living.rs:357`); `item_default_component` PRESENT (`items.rs:30`), so the eaten item's `minecraft:food` nutrition is readable from its prototype; `player_food` gives the bar's `level`.

**Design.** `runtime::ONION_RING_NUTRITION` (2), `ONION_RING_EFFECT_ID` ("minecraft:haste"), `ONION_RING_HASTE_DURATION_PER_FOOD_POINT_DEFAULT` (6), `ONION_RING_HASTE_LEVEL_DEFAULT` (2), `MAX_FOOD_LEVEL` (20), `onion_ring_food_points_restored(nutrition, food_level)` = `min(nutrition, 20 - food).max(0)` (upstream `PostEatingEffect.applyEffects`), `onion_ring_haste_ticks(per_point, points)` = `per_point * 20 * points + 19` (`MobEffectProvider.getDuration`), `onion_ring_amplifier(level)` = `level - 1` (`getAmplifier`) and `onion_ring_applies(level, per_point, points)`. Glue: the use-finish hook reads the ring from the off-hand equipment or the eaten stack (upstream iterates every equipment slot carrying the component), reads the eaten item's prototype food nutrition, and adds haste through `living_add_effect`. Content: `data/artifacts/horizon/item/onion_ring.json` (apple template, food 2/0, consumable 1.6 s, max stack 1), the item model/texture from the jar, the 26.3 item definition, the lang line, and its loot tables (`items/onion_ring.json` plus the artifact table entry).

**Deviations recorded.** (1) The ring's durability 640 and its `damagePerActivation` wear are not carried (wear state is not carried for most artifacts; an eaten ring is consumed anyway). (2) The nutrition comes from the item prototype (`item_default_component`), not a stack override. (3) Two rings (eaten + worn) apply once, not once per equipment slot. (4) The amplifier is `level - 1`: the e2e config pins the level at 1 so the in-game read is amplifier 0; upstream's default level 2 is amplifier 1 (`onion_ring_amplifier(2)` in the unit test) - the brief's "amplifier 0" is the pinned value, not the default.

**TDD (hosted, red first).** RED run **50721096981** (head `ff1d6c4`): fmt `EXIT:0`; unit `EXIT:101` with 31 errors, all from the new test (3x E0599 `OnionRing`, 5x E0425 `onion_ring_food_points_restored`, 4x `onion_ring_applies`, 3x `onion_ring_haste_ticks`, 2x `onion_ring_amplifier`, 7 constants E0425, 6x E0609 config fields); e2e skipped by the `needs: ladder` gate. An earlier push **50719458332** (head `0c00758`) was fmt-red (`fn_call_width` 60 on two asserts); corrected, then the true unit-red above.

**GREEN: 50739908165** (head `2921021`): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **85 passed** (82 runtime + 3 schema tests). The final packaging run after the README (which travels in the package) was updated was **50747027962** (head `6c60877`), green with the same counts; its package is the delivered one.

**Hosted proof.** GitHub Actions runs **50739908165** (head `2921021`, the TDD green) and **50747027962** (head `6c60877`, the final packaging run whose `.hmod` is delivered), both success on `test/github-actions-artifacts`, push-triggered on GitHub-hosted `ubuntu-24.04`, native build `EXIT:0`. Exact onion lines (the final run):
```
giveable: artifacts:onion_ring x1
no haste (a plain apple grants no haste)
ate a plain apple: food 7 -> 11
ate the onion ring: held null, food 6 -> 8, effects [{"amplifier":0,"duration":226,"id":"haste"}]
haste amplifier 0, duration 220t (the eaten onion ring grants haste)
worn: artifacts:onion_ring
ate an apple with the ring worn: haste amplifier 0, duration 468t
haste amplifier 0, duration 463t (the worn onion ring grants haste on an apple)
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:trapped_chest[facing=west,type=single,waterlogged=false] at 46	202	43` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the onion phase's own `(selftest, must fail)` inversions are written in the same shape but sit after it). Fifteen frames captured in each run (`SHOT_GATE=PASS frames=15`), each read-open against its parsed assertion; the onion frame shows the post-apple scene with the ring in the off hand and the chat setup lines, and no legible HUD effect icon, so it corroborates the scene and the parsed `ctl effects` read is the assertion. Verdicts in `ports/_shared/evidence/artifacts/shots-{50739908165,50747027962}/visual-verdict.txt`; PNGs deleted after the verdicts (`shots-manifest.txt` keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-{50739908165,50747027962}/`.

**Package duty (hosted, final run).** `PACKAGE_SIZE=164160`, `PACKAGE_SHA256=2c533718081567e9cb2eb9e4a61de9d78cfc6859a9a691a8059d2a6727380c9b`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> `1/1 package(s) verified`. The first green run's package (163,993 B, `8821d9ce…`) was superseded because README.md, which travels in the package, was updated after it.

**Coverage.**

| Family | Evidence |
|---|---|
| the onion ring item (id, model, texture, lang, creative tab) | tested: `giveable: artifacts:onion_ring x1` |
| food nutrition 2 | tested: the eaten ring restored `food 7 -> 9` (+2); unit `onion_ring_food_points_restored` |
| `POST_EATING_EFFECTS` haste from the eaten ring | tested: `haste amplifier 0, duration 216t`; unit `onion_ring_haste_ticks` |
| haste from the worn off-hand ring on any food | tested: apple with the ring worn -> `haste amplifier 0, duration 462t` |
| the plain-food differential | tested: `no haste (a plain apple grants no haste)` |
| the ring's durability 640 / wear | not carried (deviation 1) |
| the ring's config `enabled` switch | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the wearable layer textures | not carried (no worn-artifact renderer), as every artifact |

**Gaps.** The wear and the two-ring edge case are recorded above. The haste duration and level caps are the config's clamps (60 min, 256).

## Next slice

- **Family:** the Onion Ring's `damagePerActivation` wear - upstream `PostEatingEffect(MobEffectProvider(...), config.durability.damagePerActivation)` (`ItemConfigs.java:708-723`, `TriggerBasedDurabilityCategory(640)`): the worn off-hand ring takes one damage each time it applies haste, and breaks at 640. The gap line is deviation 1 in this section: wear state is not carried yet.
- **Why it fits the tier:** the ring is already carried, the provider path already runs in the use-finish hook with a server host, and `set_equipment` is the proved write (the umbrella's blocked-attack wear). One pure damage rule, one write, no new hook.
- **In-game assertion:** wear the ring, eat an apple: `ctl inventory` offhand reads `damage` 1/640; a control eat with no ring worn leaves nothing; at damage 639 the next eat empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.46 - Onion Ring: the per-activation wear (onionringwear, 2026-12-21)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 15 frame(s), sha256 8aca3c6181c26b670c50ac6dc2f931a3899dfa4be53fb498ad5f4541f1f71e10 80c9bafebf3696800c3ca6932a1244988699a8af83a83779e23b5e537ba7af51 fe3bddde0123438de29052d2bcf1182573722cb837daa59a5c97ecbae981bff8 844d4c06cf43c8dea403262db4f62cf09342d538504442e6a32ab2bb2b69a282 66ff8845b13e7c4b2332c0fbb59daf32314cb5fcbeff7028627d723d88ced004 6e1b3e4b605af0aebc9ce0f9fed385af583db3d4f5a6865db70e98e0fb9bcc7e 3cfe2582f17824c896343282baca031126cfb19d470848f896d1423441f6a856 da22d1342225482d55955b9610216e1adc73cd86b8f9f173410677cc4e6dc52c 923c8611afae10736547dd757c346f73b393a2f3e978c969d239c35f8da48e11 73f4e9fb02cab9c834966cf5490a925c353cc21b4b1de9240cbc4d6bdb7e9938 a0ddde9427c3dc11c37f26dc674e7c3ed89ea348a621dc7a94d1318bf337eceb 2411047c4c4de6d5d1f06545707a76a870407143d9771ca6d1349c5b8df7b983 49b5c95ce4547d22808c3c1624e240c26d9b39451cf75541d3fd26b813810239 9f849337304f1c619186fb9ed09f4721341842d811a79222b172213be790465a f3df6e60857a12aa083e32e26ccc228423ded3d59e7529da7bede68eac9638eb, verdict recorded, PNGs deleted

CI: backend=github (push-triggered Tier G workflow run 50763166724 on test/github-actions-artifacts, runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.46.log`. Scoped goal quoted from the 0.2.45 notes tail `## Next slice` (the Onion Ring's `damagePerActivation` wear). `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 (already ported, continuation slice). Merge state re-checked 2026-12-21 with `gh`: registry `main`'s newest version is **0.2.42** (`e64e4c28…`), and PR **#3459** (`submit/artifacts-0.2.43`, title "Update artifacts 0.2.44") is open carrying 0.2.43 and 0.2.44 -> **0.2.46 verified unused** (0.2.45 is the delivered local bytes of the previous slice). Delivered package at the gate: 164,160 B, sha256 `2c533718081567e9cb2eb9e4a61de9d78cfc6859a9a691a8059d2a6727380c9b`, manifest 0.2.45. Manifest re-cut 0.2.45 -> 0.2.46 (`horizon-mod.toml`, `Cargo.toml`) and the onion ring description extended. Jar census: the onion ring item, model, texture and loot table are already carried since 0.2.45; nothing new to carry (the wearable layers stay not carried, no worn-artifact renderer).

**The artifact, re-derived from the 26.3 branch `14802e8` (MIT).** `ItemConfigs.java:708-723` (`OnionRing`): `durability = new TriggerBasedDurabilityCategory(640)`; `ItemConfigs.java:1341-1355`: the one-argument constructor delegates `this(maxDamage, 1)`, so `damagePerActivation` defaults to **1**. `ModItems.java:512-524` builds the `POST_EATING_EFFECTS` component as `new PostEatingEffect(MobEffectProvider(HASTE, …), config.durability.damagePerActivation)`, and `PostEatingEffect.applyEffects` iterates every equipment slot carrying the component: when the provider applies, it adds the effect and calls `slot.hurtAndBreak(itemDamage.get())` on that stack.

**Pin surfaces.** `living_entity_use_item_finish` PRESENT (`mod_api_generated.rs:968` HookId, `:2961` default impl; already used by the everlasting foods); `LivingRef::equipment` PRESENT (`mod_api_generated_host.rs:3293`); `LivingRef::set_equipment` PRESENT (`mod_api_generated_host.rs:3608`; the proved write of the bunny hoppers, feral claws and umbrella wear). No new hook.

**Design.** `runtime::ONION_RING_MAX_DAMAGE` (640), `ONION_RING_DAMAGE_PER_ACTIVATION` (1), `onion_ring_damage_after_wear(current, wear)` (saturating at 640) and `onion_ring_breaks_after_wear(current, wear)`. Glue: after the haste is added in the use-finish hook, the worn off-hand ring is read and written back through `set_equipment` - damaged by one, or removed at the break point. Content: `data/artifacts/horizon/item/onion_ring.json` gains `"minecraft:max_damage": 640` and `"minecraft:damage": 0` (the apple template declares no damage component, and a stack is damageable only with one - the 0.2.43 measured trap).

**Deviations recorded.** (1) The wear applies to the worn off-hand ring only: upstream hurts every equipped stack carrying the component, and the eaten ring's own stack is hurt too, but the food use consumes it in the same moment, so its wear is unobservable. (2) The two upstream values are port constants at their defaults, not `ServerConfig` fields (like the durability numbers). (3) The broken model variants are not carried (no wear-state model surface).

**TDD (hosted, red first).** RED run **50755359622** (head `9152275`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 8 designed errors, all from the new test (2x `E0425` constants `ONION_RING_MAX_DAMAGE`, `ONION_RING_DAMAGE_PER_ACTIVATION`; 6x `E0425` functions `onion_ring_damage_after_wear` x4, `onion_ring_breaks_after_wear` x2); e2e skipped by the `needs: ladder` gate (`E2E_SKIPPED ladder=failure`). The dispatch admission was refused (`circuit-open: queue-stalled`, run 50750293517 queued 1812 s); the push-triggered run was the one watched - an observation route, not a run failure. GREEN run **50763166724** (head `e46fad9`): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **86 passed** (83 runtime + 3 schema tests).

**Hosted proof.** GitHub Actions run **50763166724** success on `test/github-actions-artifacts` (head `e46fad9`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (push-triggered on GitHub-hosted `ubuntu-24.04`), native build `EXIT:0`. Exact onion lines:
```
worn ring after the apple: offhand damage 1/640, offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":639,"item":"artifacts:onion_ring","max_damage":640,"slot":504}'
haste amplifier 0, duration 461t (the worn onion ring grants haste on an apple)
eat at ring damage 639: offhand '{"item":null,"slot":504}'
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=north,type=single,waterlogged=false] at 43	202	46` + `EXIT:1` (the run exits at the first inversion - the campsite phase precedes the onion phase, so the onion wear inversion, written in the same shape, is not reached; as in every SELFTEST run). Fifteen frames captured (`SHOT_GATE=PASS frames=15`), each read-open against its parsed assertion; the onion frame shows the chat's ring replacement, the apple give and full hearts, with the ring in the off-hand slot. Verdict in `ports/_shared/evidence/artifacts/shots-50763166724/visual-verdict.txt`; PNGs deleted after the verdict (`shots-manifest.txt` keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50763166724/`.

**Package duty (hosted).** `PACKAGE_SIZE=164894`, `PACKAGE_SHA256=d2d0682f3235e0cceb02e34b0cc096540658f56f38774eac39c97c45ab3899a9`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> `1/1 package(s) verified`.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 640 carried (`minecraft:max_damage` 640 + `minecraft:damage` 0) | tested: the worn stack reads `max_damage 640`; unit `onion_ring_wear_matches_upstream` |
| one point of wear per haste application on the worn ring | tested: `offhand damage 1/640` (`durability_left 639`, slot 504) after the apple; unit `onion_ring_wear_matches_upstream` |
| breakage at 640 | tested: the eat at damage 639 leaves the off hand `{"item":null,"slot":504}`; unit `onion_ring_breaks_after_wear(639, 1)` |
| the disabled control (no haste, no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the eaten ring's own wear | not carried: the food use consumes that stack in the same moment (unobservable) |
| broken model variants | not carried (no wear-state model surface) |

**Gaps.** The wear is written to the worn stack only, at the use-finish hook, not per equipped stack as upstream iterates them. The ring's SELFTEST inversion is written in the same shape as every family's but the run inverts first at the earlier campsite phase.

## Next slice

- **Family:** the Onion Ring's config surface - upstream `OnionRing.hasteDurationPerFoodPoint`, `hasteLevel` and `durability.damagePerActivation` are all `ConfigValue`s, while the port's wear amount is a constant. The gap line is this section's deviation 2. Not worth a slice on its own: fold it into the next artifact that touches the ring's config.
- **Better candidate:** the Everlasting Beef / Eternal Steak's `damageWhenConsumed` is carried, but the Umbrella's blocked-attack wear and the ring's wear are the two proved `set_equipment` wear paths; the next unworn durability family is the **Warp Drive's wear (128)** - upstream `damageOnUse`, its use path already runs with a server host and the warp phase proves the writes. The gap line is the 0.2.x coverage row "its wear (128) and broken model variant are not carried".
- **Why it fits the tier:** the item is already carried, the use path is proved, and one pure damage rule plus one `set_equipment` write needs no new hook.
- **In-game assertion:** wear the Warp Drive, throw an ender pearl: `ctl inventory` offhand reads `damage` 1/128; a carried drive is untouched; at damage 127 the next throw empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.47 - Warp Drive: the kept pearl wears it, and it breaks at 128 (warpdrivewear, 2026-12-21)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 16 frame(s), sha256 1487b0acdbeea5316502aebf12a51bc8d9d79b5c1b05b9d9f80f0f8776c0f0a1 4c95f71a27dc27cfbec6ab325d5d443be439c0d462b5059885f5d639cc7fae70 9ddf70526f090c24767a7b83572f8330ae9d9640879c06ce616a10c17a562113 10482c0ae879ee3ca748cf35cae95eb6caa7050c6f35316255bb6f212b0de149 8e18452042ab1eb68fd7dafeeb68f67bcfde8fea01ef28f681aa9ad7010b980d 40f0a02235a5302eb8b728af7bb65efe267b408d74344d9a1ff307233fb9677c fafd4262c32abbbb124bc53aec310e2c092f61f58024ae9aaa84475afd92b9d5 77d7ad885d25180f6b113b187b7b9f52bc6c474ee35c9b715c1ec583901ea948 b622f12efdc01237aac1e8fb3dad3615002078dfde08300b0fb8899418a71149 1dc0f866468cb7a8d32925dedd605f4207c1a8d0e205efeae358e7e8f52ae6e5 79792f6dfb5ff6003a45ebb6007a7b3d5d15c607f4f5bf9665bd03f0506f66a4 580708bdea986f8f34c8879d58628ba60cb17ac402ce8169745930c03774951c fc5b526db403277c78442d3f20cc775ca4a44a5b3b2279e9b322a5f51f05f70c add9c3f489ca7fb98895159aef92119b6a616255371ab88070c63c945332a680 d37e66b870126a7abd38cbe9a535f04ecb1d4c27eaabb34825e9139b17f0c6ce 8028ffabb2e50502ca84f2e97b0b6a63316d0da72b3f6a24c7c0f97516634ac7, verdict recorded, PNGs deleted

CI: backend=github (push-triggered Tier G workflow run 50800377306 on test/github-actions-artifacts, runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.47.log`. Scoped goal quoted from the 0.2.46 notes tail `## Next slice`: the Warp Drive's wear (128), "upstream `damageOnUse`, its use path already runs with a server host and the warp phase proves the writes". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 (already ported, continuation slice). Merge state re-checked 2026-12-21 with `gh`: registry `main`'s newest version is **0.2.42** (`e64e4c28…`), and PR **#3459** (`submit/artifacts-0.2.43`, title "Update artifacts 0.2.45") is open carrying 0.2.43, 0.2.44 and 0.2.45 -> **0.2.47 verified unused** (0.2.46 is the delivered local bytes of the previous slice). Delivered package at the gate: 164,894 B, sha256 `d2d0682f3235e0cceb02e34b0cc096540658f56f38774eac39c97c45ab3899a9`, manifest 0.2.46. Manifest re-cut 0.2.46 -> 0.2.47 (`horizon-mod.toml`, `Cargo.toml`) and the description extended. Jar census: the warp drive item, model, texture and loot table are already carried since 0.2.38; nothing new to carry (the wearable layers stay not carried, no worn-artifact renderer).

**The artifact, re-derived from the 26.3 branch `14802e8` (MIT) and the 13.2.5 jar.** `ItemConfigs.java:1163-1185` (`WarpDrive`): `durability = new TriggerBasedDurabilityCategory(128)`; `ItemConfigs.java:1341-1355`: the one-argument constructor delegates `this(maxDamage, 1)`, so `damagePerActivation` defaults to **1**. `ModItems.java:438-449` builds the `ENDER_PEARL_HUNGER_COST` component with `config.durability.damagePerActivation`, and `EnderPearlItemMixin.shouldConsumeEnderPearl` iterates every slot carrying the component: `slot.addCooldown(ability.cooldown().get() * 20); slot.hurtAndBreak(ability.itemDamage().get());` before returning without consuming the pearl.

**Pin surfaces.** `projectile_launch` PRESENT (`mod_api_generated.rs:1192`; already used by the port); `LivingRef::equipment` (`mod_api_generated_host.rs:3293`) and `LivingRef::set_equipment` (`:3608`, the proved wear write of the bunny hoppers, feral claws, umbrella and onion ring); `ItemStack::damage`/`set_damage` (`item_stack.rs:253/262`). No new hook. The pin's engine skips wear for a creative player with infinite materials (`horizon-world/src/item_durability.rs:115-129`), so the glue guards the wear the same way.

**Design.** `runtime::WARP_DRIVE_MAX_DAMAGE` (128), `WARP_DRIVE_DAMAGE_PER_ACTIVATION` (1), `warp_drive_damage_after_wear(current, wear)` (saturating at 128) and `warp_drive_breaks_after_wear(current, wear)`. Glue: in `projectile_launch`, where the kept pearl already pays its hunger and starts the drive's cooldown, the worn off-hand drive is damaged by one through `set_equipment` - or removed at the break point. Content: `data/artifacts/horizon/item/warp_drive.json` gains `"minecraft:max_damage": 128` and `"minecraft:damage": 0` (a stack is damageable only with a damage component - the 0.2.43 measured trap).

**Deviations recorded.** (1) The wear applies to the worn off-hand drive only: upstream hurts every equipped stack carrying the component. (2) The two upstream values are port constants at their defaults, not `ServerConfig` fields (like the durability numbers). (3) The broken model variant is not carried (no wear-state model surface). (4) The wear is skipped for a creative player, matching the pin's hurt-and-break; the port's other wear paths do not guard it because their phases run in survival.

**TDD (hosted, red first).** RED run **50783265834** (head `2e2df44`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 8 designed errors, all from the new test (2x `E0425` constants `WARP_DRIVE_MAX_DAMAGE`, `WARP_DRIVE_DAMAGE_PER_ACTIVATION`; 6x `E0425` functions `warp_drive_damage_after_wear` x4, `warp_drive_breaks_after_wear` x2); e2e skipped by the `needs: ladder` gate. Intermediates recorded, each fixed from its own log: **50784017529** fmt `EXIT:1` (one rustfmt diff on the wear write, applied verbatim); **50788997899** unit `EXIT:101` with one `E0382` (the drive was moved before its damage was read - the damage is now computed first); **50790408945** e2e `EXIT:1` at the break edge (`drained: food 0` left the pearl unpayable, so the throw was consumed without wear: the harness now refills food with a saturation effect and asserts it before the throw). GREEN run **50800377306** (head `9c52d8c`): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **87 passed** (84 runtime + 3 schema tests).

**Hosted proof.** GitHub Actions run **50800377306** success on `test/github-actions-artifacts` (head `9c52d8c`), push-triggered on GitHub-hosted `ubuntu-24.04` (the dispatch admission was circuit-open: queue-stalled under the shared backlog; the push-triggered run is the one watched - an observation route, not a run failure), native build `EXIT:0`. Exact warp lines:

```
carried: the warp drive is untouched (0/128)
worn drive after the kept pearl: offhand damage 1/128, offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":127,"item":"artifacts:warp_drive","max_damage":128,"slot":504}'
throw at drive damage 127: offhand '{"item":null,"slot":504}'
```

Default `PASS` + `EXIT:0` (the PASS line ends "…and the worn Warp Drive keeps the thrown ender pearl, pays its 2 point hunger cost and nullifies the pearl damage while a carried drive consumes the pearl and takes the damage"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=north,type=single,waterlogged=false] at 45	202	46` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the warp phase's own wear inversion is written in the same shape but sits after the campsite phase that inverts first). Sixteen frames captured (`SHOT_GATE=PASS frames=16`), each read-open against its parsed assertion; the warp-wear frame shows the drive in the off hand, ten full hearts after the kept pearl's teleport, and the chat's pearl give/teleport with no hurt. Verdict in `ports/_shared/evidence/artifacts/shots-50800377306/visual-verdict.txt`; PNGs deleted after the verdict (`shots-manifest.txt` keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50800377306/`.

**Package duty (hosted).** `PACKAGE_SIZE=165491`, `PACKAGE_SHA256=79a878c0645055b028daa2c08b6a0bd4dca9068ffc4a9de3737bc1c9dc512e19`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 128 carried (`minecraft:max_damage` 128 + `minecraft:damage` 0) | tested: the worn stack reads `max_damage 128`; unit `warp_drive_wear_matches_upstream` |
| one point of wear per kept pearl on the worn drive | tested: `offhand damage 1/128` (`durability_left 127`, slot 504) after one kept throw; unit `warp_drive_wear_matches_upstream` |
| a carried drive is untouched | tested: `carried: the warp drive is untouched (0/128)` after a throw with the drive carried |
| breakage at 128 | tested: the throw at damage 127 leaves the off hand `{"item":null,"slot":504}`; unit `warp_drive_breaks_after_wear(127, 1)` |
| the disabled control (no keep, no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant | not carried (no wear-state model surface) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them. The creative guard is untested in game (the warp phase runs in survival). The broken model variant is not carried.

## 0.2.48 - Fire Gauntlet: the per-attack wear, breaking at 1500 (firegauntletwear, 2026-12-21)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 17 frame(s), sha256 13b1f8920a9dd47f856c0efc5c5bb02a52c37188e72b59f20493f678a9d073c9 fd635f6c078b867cb711f00ecbfd58b1a05fcabcd7aed5aa92b0187b30de75bd 21684032c11679d3717a75afe183c320d3725886926068ed11b35c3ee0af54b4 d0ffece50b0ecd030b0325ddb2b354b9ade93697eb4cd6a9edd49758f2bf03ed 032f7bffc05d07a2dfdd196aa8050791e290b1d7a3b454abf325663c506b95a3 3b5ee88d17c443d1db35ae990e846dbe8a92047b187df9afdb37b675efe37367 4ebc3ce1fbfc97c5a25806cc08c51622c1fd01f7ae8bbd676626e8f2117d8c1c eb074457cd78dca59b95506f825b525a1572728ee169c0e9f51936d194ed300f b02dc2190fb12a272deecb1f7e6585051e6a5c8e3376350a85078c9d02ac552d 3d06bfdc0a142afddfa402b8b57fb0e007f4c4fde65369666ef0f2e01e8d206d afae9a04482625716ea8bdc40acabfd5cbb55736657f6bd766e985aa470d370c c61f192284cdbb3899437a8a9397473ac2a3f77990e4c0b03bc93ba6da6fdb4a 343f97f071b3cd8784ccadea2680e28bfc5c53ef8cea21ab763e7e4431fb8880 2b34d50ce74c4ba1b62e7f98f475de7a9282acd8dee509e804410b8ed348fa7c 1d6d47c277ba3268790e56f72cc328101cae129aa6a7a8ef1a04584791a92cb0 3e96c84102770ee9e251c8a5c252928eefa155e1d71417410772cfea8aaf70c4 eb81fdebcad7e41a7fbe77d5ee57cc8bd3d2a76c0a3b1c6e37aff68254121f8d, verdict recorded, PNGs deleted

CI: backend=github (Tier G workflow run 50813525340 on test/github-actions-artifacts, push-triggered on GitHub-hosted runner_label=ubuntu-24.04; the push from gh-slice.sh prepare started it, so no dispatch ROUTE_DECISION was printed); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.48.log`. Scoped goal quoted from the 0.2.33 coverage row: "The wear (1500, 1 per attack) and the broken model variant are not carried (deviation 3)". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-21 with `gh`: registry `main`'s newest version is **0.2.42** (`e64e4c28…`), and PR **#3459** (`submit/artifacts-0.2.43`, title "Update artifacts 0.2.46") is open carrying 0.2.43-0.2.46 (the orchestrator's dispatch note says 0.2.47 is queued on it) -> **0.2.48 verified unused**. Delivered package at the gate: 165,491 B, sha256 `79a878c0…`, manifest 0.2.47. Manifest re-cut 0.2.47 -> 0.2.48 (`horizon-mod.toml`, `Cargo.toml`) and the description extended.

**The artifact, re-derived from the 26.3 branch `14802e8` (MIT) and the 13.2.5 jar.** `ItemConfigs.java:504-515` (`FireGauntlet`): `durability = new AttackBasedDurabilityCategory(1500)` (:510), beside `fireDuration` (default 8). `ItemConfigs.java:1358-1372` (`AttackBasedDurabilityCategory`): the one-argument constructor delegates `this(maxDamage, 1)`, so `damagePerAttack` defaults to **1**; it is a `ConfigValue<Integer>` defined as `damagePerAttack`. `ModItems.java:475-481`: `.durability(config.durability).damageOnMeleeAttack(config.durability.damagePerAttack)`. `ArtifactProperties.java:176-178`: `damageOnMeleeAttack` adds `DamageOnAttack(itemDamage, requireMelee = true, requireKill = false, entity = empty)`. `ArtifactHooks.java:263-272` (`damageItemsWhenAttacking`, called from `beforeLivingDamaged` at :79): for a melee attack it filters on `requireMelee`/`requireKill`/`entity` and then iterates **every equipped slot** carrying the component, calling `slot.hurtAndBreak(itemDamage)`. `EquipmentSlotAccess.java:42-52`: server-side only, rounds the fractional damage against the entity random, then `ItemStack.hurtAndBreak((int) damage, level, player, onBreak)`. Jar inventory (13.2.5): the item model, the 226 B item texture, the wearable layers under `textures/entity/wearable/fire_gauntlet/` (client renderer) and `loot_table/items/fire_gauntlet.json` (not carried, as for every artifact). The 26.3 branch adds `models/item/fire_gauntlet_broken.json`, a `needs_repair` item-definition condition and `tags/item/repairs_fire_gauntlet.json` (`minecraft:fire_charge`): none is carried (no wear-state model surface, no repair path).

**Pin surfaces.** `attack_entity` hook PRESENT (`mod_api_generated.rs:2470`; already used by the port); `LivingRef::equipment` PRESENT (`mod_api_generated_host.rs:3293`); `LivingRef::set_equipment` PRESENT (`:3608`; the proved wear write of the bunny hoppers, feral claws, umbrella and onion ring); `ItemStack::damage`/`set_damage` PRESENT (`item_stack.rs:253/262`). No new hook.

**Design.** `runtime::FIRE_GAUNTLET_MAX_DAMAGE` (1500), `FIRE_GAUNTLET_DAMAGE_PER_ATTACK` (1), `fire_gauntlet_damage_after_attack(current, wear)` (saturating at 1500) and `fire_gauntlet_breaks_after_attack(current, wear)`. Glue: the `attack_entity` Fire Gauntlet branch keeps its fire-immune-gated ignite and now also writes the worn off-hand stack - damaged by one on every landed melee hit, or removed at the break point. Content: `data/artifacts/horizon/item/fire_gauntlet.json` gains `"minecraft:max_damage": 1500` and `"minecraft:damage": 0` (a stack is damageable only with a damage component - the 0.2.43 measured trap).

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only: upstream hurts every equipped stack carrying the component. (2) The wear applies to a creative player too (the harness runs creative), as the Feral Claws path does; vanilla's `hurtAndBreak` skips a player with infinite materials. (3) The two upstream values are port constants at their defaults, not `ServerConfig` fields (like the durability numbers). (4) The broken model variant and the repair tag are not carried.

**TDD (hosted, red first).** RED run **50810872881** (head `077c830`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 9 designed errors, all from the new test (2 constants `FIRE_GAUNTLET_MAX_DAMAGE`, `FIRE_GAUNTLET_DAMAGE_PER_ATTACK` referenced 3 times; 2 functions `fire_gauntlet_damage_after_attack` x4, `fire_gauntlet_breaks_after_attack` x2 - all `E0425`); e2e skipped by the `needs: ladder` gate (`E2E_SKIPPED ladder=failure`). GREEN run **50813525340** (head `a6993d2`): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **88 passed** (85 runtime + 3 schema tests).

**Hosted proof.** GitHub Actions run **50813525340** success on `test/github-actions-artifacts` (head `a6993d2`), push-triggered on GitHub-hosted `ubuntu-24.04` (no dispatch admission line: the push-triggered run is the one watched - an observation route, not a run failure), native build `EXIT:0`. Exact gauntlet wear lines:
```
attack with gauntlet held (not worn): held damage 0/1500, held '{"count":1,"durability_left":1500,"item":"artifacts:fire_gauntlet","max_damage":1500}'
three worn-gauntlet attacks: offhand damage 3/1500, offhand '{"components":"{\"minecraft:damage\":3}","count":1,"damage":3,"durability_left":1497,"item":"artifacts:fire_gauntlet","max_damage":1500,"slot":504}'
attack at damage 1499: offhand '{"item":null,"slot":504}'
```
Default `PASS` + `EXIT:0` (the summary keeps the ignite sentence "...and the worn Fire Gauntlet ignites an attacked cow for 8 s while a carried one does not and a fire-immune blaze is not ignited"). Inverted SELFTEST: `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:trapped_chest[facing=north,type=single,waterlogged=false] at 43	202	46` + `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the gauntlet wear inversion is written in the same shape but sits after it). Seventeen frames captured (`SHOT_GATE=PASS frames=17`), each read-open against its parsed assertion; the gauntlet wear frame shows the worn gauntlet and the refreshed cow. Verdicts in `ports/_shared/evidence/artifacts/shots-50813525340/visual-verdict.txt`; PNGs deleted after the verdict (`shots-manifest.txt` keeps the hashes). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-50813525340/`.

**Package duty (hosted).** `PACKAGE_SIZE=166410`, `PACKAGE_SHA256=5043e414cd5fe499d4391ce1f3e5ece2bf57609774c87c82f448d3e98e13ee7f`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 1500 carried (`minecraft:max_damage` 1500 + `minecraft:damage` 0) | tested: the worn stack reads `max_damage 1500`; unit `fire_gauntlet_wear_matches_upstream` |
| one point of wear per landed melee hit on the worn gauntlet | tested: `offhand damage 3/1500` (`durability_left 1497`, slot 504) after three attacks; unit `fire_gauntlet_wear_matches_upstream` |
| a held/carried gauntlet is untouched | tested: `held damage 0/1500` after an attack with the gauntlet merely held |
| breakage at 1500 | tested: the attack at damage 1499 leaves the off hand `{"item":null,"slot":504}`; unit `fire_gauntlet_breaks_after_attack(1499, 1)` |
| the disabled control (no ignite, no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant and the repair tag | not carried (no wear-state model surface, no repair path) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the `damagePerAttack` config value is a constant at its default. The wear is applied on every landed melee attack whether or not the victim ignites, matching `damageItemsWhenAttacking`, which does not test the ignite condition.

## Next slice

- **Family:** the Thorn Pendant's per-activation wear - upstream `ItemConfigs.ThornPendant.durability = new TriggerBasedDurabilityCategory(150)` with `RetaliationEffect(... damagePerActivation)` (`ItemConfigs.java:1033-1056`, `RetaliationEffect.java:30-40`): the worn off-hand pendant takes one damage each time it retaliates, and breaks at 150. The gap line is the 0.2.34 coverage row "its wear (150) is not carried".
- **Why it fits the tier:** the pendant is already carried, its retaliation path is proved in the thorn phase with a golem attacker, and `set_equipment` is the proved wear write. One pure damage rule, one write, no new hook.
- **In-game assertion:** wear the Thorn Pendant, let a golem hit the wearer: `ctl inventory` offhand reads `damage` 1/150; a carried pendant is untouched; at damage 149 the next retaliation empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.49 - Thorn Pendant: the per-activation wear, breaking at 150 (thornpendantwear, 2026-12-21)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 18 frame(s), sha256 d1fb7dc4a32156db6fa0c0fd0f0b750c4aaa81105d90a7e77ad1e6586c762aac cd68b099fb0878c32d0f8b13cd227160b6df675a8f89b1e9dff3c074409a33e4 b66f9ea0aa77044dccbb5932a71596893d34f1e097153251416463c36f3157e2 af21763d1a63a2d9b7d1b59fba3bd8a74eebbafb16e567c615b50dfbc5d8414f 25c5ac1da5afa4a3ce89e565e17383da49b8da5c128a1ed61b1e1dd8d59e1665 dbb4ba334af0bee2f24bcab00c8bc58f65bec618b87e2b4eb1cd61b8d76b717a de87fce1bced1e18c262650a64bcdd417f933c834d0caa018c9ce5fb05818764 c777de9e27f869c103c33cfe71f516051388f198acc0968450c49bbb63d1d3f2 4a97b98fb96dec86b24a8f0b9a39cb1ef32e22f1a9a01a0c45445c06034d037c 73788c38f6e41f3f599102cddc76a2ef61799c9143402b5c817125fd86a6324e 10228dca709e847b15778295fda20c8d57d98143155e94a56752d60559c10082 0f275a343bfadbaad078681b6ee978cba2487ed80915bfefa3d0ce7388127c23 a7f34f1cbe40ffae974c490d6180c89c5df3102acca4f259a07b39fdd32383c8 87d6106b65f0fc58efd853856fb1d28467fcc49475a31223a350392906359e6c 1d97c69e019c57df6ef286c8b9f04944900888d3f7c5b421d16a39a8c4e4b380 0a64b8eb2790d9f1dea8b46cb65a102397ecba7ef3254c68d56feb342120fd45 0b473bf8867c7dd0d3754c39ae8f5431aac9db0baf59ea40316fac637e1e25d7 926d3b1b9a37a6aec80dfbaf39160c9cf34ffcc2c0164c475b0caed65470f0eb, verdict recorded, PNGs deleted

CI: backend=github (Tier G workflow run 50850242485 on test/github-actions-artifacts, push-triggered on GitHub-hosted runner_label=ubuntu-24.04; the push from gh-slice.sh prepare started it, so no dispatch ROUTE_DECISION was printed); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.49.log` (recorded on the respawn). Scoped goal quoted from the 0.2.48 notes tail `## Next slice` (the Thorn Pendant's per-activation wear), with the gap line "the 0.2.34 coverage row 'its wear (150) is not carried'". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-22 with `gh`: registry `main`'s newest version is **0.2.42** (`e64e4c28…`), and PR **#3459** (`submit/artifacts-0.2.43`, title "Update artifacts 0.2.48") is open carrying 0.2.43-0.2.48 -> **0.2.49 verified unused**. The delivered package is the hosted one: 167,179 B, sha256 `6bd7f2c8…`, manifest 0.2.49. (The slice's runs happened on 2026-12-21; this section and its report were completed by the respawn after the hosted run and package were already green, while the notes tail still said 0.2.48.)

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT).** `ItemConfigs.java:1051`: `ThornPendant.durability = new TriggerBasedDurabilityCategory(150)`; `:1342-1356` the one-argument constructor delegates `this(maxDamage, 1)`, so `damagePerActivation` is **1**; `:1054-1056` passes it in `ActivationParams`. `RetaliationEffect.java:33-39` (`onLivingHurt`): an attacker, a slot not disabled/broken and a won `strikeChance` roll -> `applyEffect`, then `slot.addCooldown(...)` and `slot.hurtAndBreak(itemDamage)`. `ModItems.java:308-320`: `.durability(config.durability)` with the `RetaliationEffects(ThornsEffect(...))` component. Nothing new to carry (the item, model, texture and loot table are carried since 0.2.34); the broken model variant is not carried.

**Pin surfaces.** `LivingRef::set_equipment` (the proved off-hand wear write of the bunny hoppers, feral claws, umbrella, onion ring and fire gauntlet), `ItemStack::damage`/`set_damage`, and the existing retaliation path (`living_incoming_damage` records the hit, `player_tick_post` resolves it). No new hook.

**Design.** `runtime::THORN_PENDANT_MAX_DAMAGE` (150), `THORN_PENDANT_DAMAGE_PER_ACTIVATION` (1), `thorn_pendant_damage_after_wear` (saturating at 150) and `thorn_pendant_breaks_after_wear`. Glue: after a successful retaliation in `resolve_pending_thorn_hit`, the worn off-hand pendant takes one damage, or the slot is emptied at the break point. Content: `data/artifacts/horizon/item/thorn_pendant.json` gains `minecraft:max_damage` 150 and `minecraft:damage` 0.

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only: upstream hurts every equipped stack carrying the component. (2) It applies to a creative player too (the harness runs creative), where vanilla's `hurtAndBreak` skips infinite materials. (3) The two upstream values are port constants at their defaults, not `ServerConfig` fields. (4) Upstream's `canBeDamaged=false` default and indestructible clamp are not carried (the 0.2.6 claws precedent): the stack breaks at 150. (5) The broken model variant is not carried.

**TDD (hosted, red first).** RED run **50829502050** (head `3805cb9`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 9 designed `E0425` errors from the new `thorn_pendant_wear_matches_upstream` test (2 constants, 2 functions); e2e skipped by the `needs: ladder` gate (`E2E_SKIPPED ladder=failure`). Intermediate run **50833209730** (head `4933791`): ladder green but the e2e failed at `FAIL: a merely carried Thorn Pendant wore on the golem hit: damage -1/150, expected 0` - a harness sentinel bug (`.held.damage // -1` on a stack with no damage component), fixed to `// 0` (no damage component means zero wear). GREEN run **50850242485** (head `5be4233`): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **89 passed** (86 runtime + 3 schema tests).

**Hosted proof.** GitHub Actions run **50850242485** success on `test/github-actions-artifacts` (head `5be4233`), push-triggered on GitHub-hosted `ubuntu-24.04`, native build `EXIT:0`. Exact lines:
```
carried: golem health 100 (no retaliation)
carried pendant after the golem hit: held damage 0/150
worn: golem health 100 -> 96 (exactly 4 retaliation damage)
worn pendant after one retaliation: offhand damage 1/150, offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":149,"item":"artifacts:thorn_pendant","max_damage":150,"slot":504}'
retaliation at pendant damage 149: offhand '{"item":null,"slot":504}'
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the thorn wear inversion is written in the same shape but sits after it). Eighteen frames (`SHOT_GATE=PASS frames=18`) read-open against their parsed assertions; verdict + hashes in `ports/_shared/evidence/artifacts/shots-50850242485/visual-verdict.txt`, PNGs deleted.

**Package duty (hosted).** `PACKAGE_SIZE=167179`, `PACKAGE_SHA256=6bd7f2c8081bedef3b8fb65f45d8ff13a0b1c5784107969e73173a7c8c42ede3`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 150 carried (`minecraft:max_damage` 150 + `minecraft:damage` 0) | tested: the worn stack reads `max_damage 150`; unit `thorn_pendant_wear_matches_upstream` |
| one point of wear per successful retaliation | tested: `worn pendant after one retaliation: offhand damage 1/150` (`durability_left 149`, slot 504); unit `thorn_pendant_wear_matches_upstream` |
| a carried pendant is untouched | tested: `carried pendant after the golem hit: held damage 0/150` |
| breakage at 150 | tested: the retaliation at damage 149 leaves the off hand `{"item":null,"slot":504}`; unit `thorn_pendant_breaks_after_wear(149, 1)` |
| the disabled control (no retaliation, no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant | not carried (no wear-state model surface) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the `damagePerActivation` value is a constant at its default; the broken model variant is not carried.

## Next slice

- **Family:** the Flame Pendant's per-activation wear - upstream `ItemConfigs.FlamePendant.durability = new TriggerBasedDurabilityCategory(120)` with `activationParams()` feeding the `RetaliationEffect` (`ItemConfigs.java:535`, `:542`, the same `RetaliationEffect.java:33-39` `hurtAndBreak` path). The gap line is the 0.2.28 coverage row "wear (120), broken model variant | not carried".
- **Why it fits the tier:** the pendant's ignite + fire-resistance path is already proved in game (0.2.28) with a golem-like attacker, and the off-hand wear write is now proved twice (0.2.48 gauntlet, 0.2.49 thorn). One pure damage rule, one write, no new hook.
- **In-game assertion:** wear the Flame Pendant, let a non-fire-immune mob hit the wearer: `ctl inventory` offhand reads `damage` 1/120; a carried pendant is untouched; at damage 119 the next activation empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.50 - Flame Pendant: the per-activation wear, breaking at 120 (flamependantwear, 2026-12-22)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 20 frame(s), sha256 3f3d24695497a242e07ef8b139ac5be1e717e933e5073edd5b919c188e0b1018 c3c3f952f1c978235065bfab7663554eb2a932384d1f41e016b962478567f1b1 63899f750076af1e89a7d3adc54794d8c07cfc64f13be5baf44a30377c19a5a4 3bd2d155ae57a6dd9a422f192790feba8fb6ea853af4c551d94d3575e98dc0dd 424b814567dab2da8932b0597356333faf5d628b7b15dddff38dec4180c49201 a0bc947c297bf5b49f9fd56e48dcd11966fa88f935ebaccf02677c475bc0a041 60b5081feb3165ba2713374548e5256d1cfb6b47872b746d29594c1a77034d10 3102525f40bb70ad31813e4690245c38af08aefe7c43b9c87bf20826202eddc4 6300ded3fc826e2fcba8dc16b9d352cceb18f79003233f3b0f6d5590d7423157 2c8ace7e274d0b4d570b721502525b734165046caa971747b9d5bce8042398d0 c3836ac7fc1b944535077df4ca19dd14589b6f18923d13adc639623f8b6fbce2 e08ffc6d19faa503cb3d568e5e9e2b0de1e9fdad58231bd336c80dcd144b80eb d57f5f8eb6a3f366ff0ca2c7f5c57e15948ff3881e06a0e67e9835284c0e05dc 6015a9c5e54dcd267b0b217dfc26b1a4de6b5b3606f7639dad416b04361ecb32 691653aaef0a2df424d7725e59c702b5d07557c41a5ed0d87054a617e5ebaff6 d4a107b611048d383e40fc01fb343253523797abfd183469103462e11ff944db ac2457049580cd4995cf5f8ed64ba9f922aea971838a2989a3190a879a2b2969 ef6aaedb36422ceb2ee71522b3ee76f1cc57a9bbee53b7876d46e914e14ba9d4 f1f2e29ad1a28f945efa362d3c972ef0165c8a2136a81ea4d47f7b1d2b184e87 a2a181e41bc20c9c7d22a36042ac3553e15e79cff49ca0d1c41c5a594f2c46de, verdict recorded, PNGs deleted

CI: backend=github (Tier G workflow run 50926558600 on test/github-actions-artifacts, push-triggered on GitHub-hosted runner_label=ubuntu-24.04; the push from gh-slice.sh prepare started it, so no dispatch ROUTE_DECISION was printed); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.50.log`. Scoped goal quoted from the 0.2.49 notes tail `## Next slice` (the Flame Pendant's per-activation wear), with the gap line "the 0.2.28 coverage row 'wear (120), broken model variant | not carried'". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-22 with `gh`: registry `main`'s newest version is **0.2.42** (`e64e4c28…`), and PR **#3459** (`submit/artifacts-0.2.43`, title "Update artifacts 0.2.48") is open carrying 0.2.43-0.2.48, with 0.2.49 queued for append -> **0.2.50 verified unused**. Delivered package at the gate: 167,179 B, sha256 `6bd7f2c8…` (the 0.2.49 hosted package); manifest re-cut 0.2.49 -> 0.2.50 (`horizon-mod.toml`, `Cargo.toml`).

**The artifact, re-derived from the 26.3 branch `14802e8` (MIT).** `ItemConfigs.java:535`: `FlamePendant.durability = new TriggerBasedDurabilityCategory(120)`; `:1346-1348` the one-argument constructor delegates `this(maxDamage, 1)`, so `damagePerActivation` is **1**; `:541-543` `activationParams()` passes it in `RetaliationEffect.ActivationParams`. `ModItems.java:294-306`: `.durability(config.durability)` with the `RetaliationEffects(FireEffect(...))` component. `RetaliationEffect.java:33-39` (`onLivingHurt`): an attacker, a slot not disabled/broken and a won `strikeChance` roll -> `applyEffect`, then `slot.addCooldown(...)` and `slot.hurtAndBreak(itemDamage)` (`:37`). `FireEffect.applyEffect` returns true only when the attacker is not fire-immune, attackable and the duration is positive. Nothing new to carry (the item, model, texture and loot table are carried since 0.2.28); the broken model variant is not carried.

**Pin surfaces.** `LivingRef::set_equipment` (the proved off-hand wear write of the bunny hoppers, feral claws, umbrella, onion ring, fire gauntlet and thorn pendant), `ItemStack::damage`/`set_damage`, and the existing retaliation path (`living_incoming_damage` records the hit, `player_tick_post` resolves it). No new hook.

**Design.** `runtime::FLAME_PENDANT_MAX_DAMAGE` (120), `FLAME_PENDANT_DAMAGE_PER_ACTIVATION` (1), `flame_pendant_damage_after_wear` (saturating at 120) and `flame_pendant_breaks_after_wear`. Glue: after a successful activation in `resolve_pending_flame_hit` (the ignite succeeded, the cooldown started), the worn off-hand pendant takes one damage, or the slot is emptied at the break point. Content: `data/artifacts/horizon/item/flame_pendant.json` gains `minecraft:max_damage` 120 and `minecraft:damage` 0.

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only: upstream hurts every equipped stack carrying the component. (2) It applies to a creative player too (the harness runs creative), where vanilla's `hurtAndBreak` skips infinite materials. (3) The two upstream values are port constants at their defaults, not `ServerConfig` fields. (4) The broken model variant is not carried.

**TDD (hosted, red first).** RED run **50923869476** (head `15612d5`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 9 designed `E0425` errors from the new `flame_pendant_wear_matches_upstream` test (2 constants: `FLAME_PENDANT_MAX_DAMAGE` x1, `FLAME_PENDANT_DAMAGE_PER_ACTIVATION` x2; 2 functions: `flame_pendant_damage_after_wear` x4, `flame_pendant_breaks_after_wear` x2); e2e skipped by the `needs: ladder` gate (`E2E_SKIPPED ladder=failure`). GREEN run **50926558600** (head `b613294`): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **90 passed** (87 runtime + 3 schema tests).

**Hosted proof.** GitHub Actions run **50926558600** success on `test/github-actions-artifacts` (head `b613294`), push-triggered on GitHub-hosted `ubuntu-24.04`, native build `EXIT:0`. Exact lines:
```
carried pendant after the golem hit: held damage 0/120
worn pendant after one activation: offhand damage 1/120, offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":119,"item":"artifacts:flame_pendant","max_damage":120,"slot":504}'
activation at pendant damage 119: offhand '{"item":null,"slot":504}'
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the flame wear inversion is written in the same shape but sits after it). Twenty frames (`SHOT_GATE=PASS frames=20`) read-open against their parsed assertions; verdict + hashes in `ports/_shared/evidence/artifacts/shots-50926558600/visual-verdict.txt`, PNGs deleted.

**Package duty (hosted).** `PACKAGE_SIZE=167662`, `PACKAGE_SHA256=21bb8960da083ee69a0c8464e664cfe01b863d953199182b11842ed6343f12a9`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 120 carried (`minecraft:max_damage` 120 + `minecraft:damage` 0) | tested: the worn stack reads `max_damage 120`; unit `flame_pendant_wear_matches_upstream` |
| one point of wear per successful activation | tested: `worn pendant after one activation: offhand damage 1/120` (`durability_left 119`, slot 504); unit `flame_pendant_wear_matches_upstream` |
| a carried pendant is untouched | tested: `carried pendant after the golem hit: held damage 0/120` |
| breakage at 120 | tested: the activation at damage 119 leaves the off hand `{"item":null,"slot":504}`; unit `flame_pendant_breaks_after_wear(119, 1)` |
| the disabled control (no ignite, no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant | not carried (no wear-state model surface) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the `damagePerActivation` value is a constant at its default; the broken model variant is not carried.

## Next slice

- **Family:** the Obsidian Skull's fire wear - upstream `ItemConfigs.ObsidianSkull.durability = new TriggerBasedDurabilityCategory(60)` (`ItemConfigs.java:701`) worn by the same `hurtAndBreak` path after its fire-resistance activation. The gap line is the 0.2.25 coverage row "wear (60), broken model variant | not carried".
- **Why it fits the tier:** the skull's fire-resistance activation is already proved in game (0.2.25), and the off-hand wear write is now proved three times (0.2.48 gauntlet, 0.2.49 thorn, 0.2.50 flame). One pure damage rule, one write, no new hook.
- **In-game assertion:** wear the Obsidian Skull, take a hit in `#minecraft:is_fire`: `ctl inventory` offhand reads `damage` 1/60; a carried skull is untouched; at damage 59 the next activation empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.51 - Obsidian Skull: the fire wear, breaking at 60 (obsidianskullwear, 2026-12-22)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 21 frame(s), sha256 345a8992e3279a06f0d6488b3fb927f7a356661778b38d15292e03e3a170221b c52fc3ea13e06a022e47d81fea14a4b1578740b303999fa9d7a967570d15d55b 527ff9f2a6f0d93ebc6fb05d9130ab70e1c5b7616d101f7205e3ef1ab9f55a02 06cf1926820620efb89f7a3e98812c0036fcef2736b01593f41b38a29e1a796f 4946217e12af18caa037cdedf2f91f8653a0cdb8dfc156829702e298caad916f 58ed535b85062f3a6c46c518cb32398a47a8dd9fe6f497448d61a998dad5cb31 2d31c59f172886cc18c18f25a82d5c77cff1078c57accc11a3fd593379c57797 367584db22f8ae574d21344c0f795712429c7e8ec70daad016c2051cacdfc2e8 6eecae9c3ab2fc377cb3c1ff5689d79b64e2ec87f2da337b9b5ec41f4e6980c8 570333bbad41ac21ae23eb3f026e3d8ed74195dc5fe50ef4f4dbd55ce79ded44 e2e0c695ff54e40600d88c93ad68d17a75ee62e1e8edd928075f3fc61d69b250 76f0c19462b32d3e2eb0db124cb050c6be3609c8b16bfdb3fd6716ad5599f668 a9ac471d141006d8a89cb27147bce5ae5ab421f35d52338bb2069e5cdb77af9e 7aebbb8ed7a9f7c82806d253cd8f97269a4863d37f21cc52a6187288bec9b6a3 80139141a0e5da45fbdfc2f14d3561db7c5bba7c4aef754a451424fda8135acd 88bac83400d2a28bcf27cf9c519155106c8fb6069486e3d3a2c3d4b85b24fdcd c7f87724fb8a9bb63984f06dff54ae44da3bd3aba4c478c3aa4b19d5dc42f725 3b91683fc50e933893fab8e0044b1476fab1312663c6085ca14c05baea1967e0 ffcb68c9b70c13701ae769e93b21c828c9cda616e82a06dee9d773ebe22eb7d3 46a0a2d16495430fd32000e8e98df9d83c21d6983758b88e3c18ec9968b77ca7 925c331aba33db8df806490c5b929eb9480ce7a738c62f512b12adb85f51987f , verdict recorded, PNGs deleted

CI: backend=github (Tier G workflow run 50937383422 on test/github-actions-artifacts, push-triggered on GitHub-hosted runner_label=ubuntu-24.04; the push from gh-slice.sh prepare started it, so no dispatch ROUTE_DECISION was printed); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.51.log`. Scoped goal quoted from the 0.2.50 notes tail `## Next slice` (the Obsidian Skull's fire wear), with the gap line "the 0.2.25 coverage row 'wear (60), broken model variant | not carried'". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-22 with `gh`: registry `main`'s newest version is **0.2.42** (`e64e4c28…`), and PR **#3459** (`submit/artifacts-0.2.43`, title "Update artifacts 0.2.49") is open carrying 0.2.43-0.2.49, with 0.2.50 queued for append -> **0.2.51 verified unused**. Delivered package at the gate: 167,662 B, sha256 `21bb8960…` (the 0.2.50 hosted package); manifest re-cut 0.2.50 -> 0.2.51 (`horizon-mod.toml`, `Cargo.toml`) and the description extended.

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT).** `ItemConfigs.java:701`: `ObsidianSkull.durability = new TriggerBasedDurabilityCategory(60)`; `:1346-1348` the one-argument constructor delegates `this(maxDamage, 1)`, so `damagePerActivation` is **1**. `ModItems.java:367`: `.damageOnHurt(config.durability.damagePerActivation, DamageTypeTags.IS_FIRE)`; `DamageOnHurt.java:36-43` (`onLivingDamaged`): filters the carried component by its tag and calls `slot.hurtAndBreak(component.itemDamage().get())` on every equipped slot carrying it; `EquipmentSlotAccess.java:42-52` rounds the fractional damage and calls `ItemStack.hurtAndBreak`. Nothing new to carry (the item, model, texture and loot table are carried since 0.2.25); the broken model variant is not carried.

**Pin surfaces.** `LivingRef::equipment`/`set_equipment` (the proved off-hand wear write), `ItemStack::damage`/`set_damage`; the existing fire-hit path (`living_incoming_damage` records the hit, `player_tick_post` resolves it in `resolve_pending_fire_hit`). No new hook.

**Design.** `runtime::OBSIDIAN_SKULL_MAX_DAMAGE` (60), `OBSIDIAN_SKULL_DAMAGE_PER_ACTIVATION` (1), `obsidian_skull_damage_after_wear` (saturating at 60) and `obsidian_skull_breaks_after_wear`. Glue: after the fire-resistance effect and the 60 s item cooldown are applied in `resolve_pending_fire_hit`, the worn off-hand skull takes one damage, or the slot is emptied at the break point. Content: `data/artifacts/horizon/item/obsidian_skull.json` gains `minecraft:max_damage` 60 and `minecraft:damage` 0.

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only: upstream hurts every equipped stack carrying the component. (2) It applies to a creative player too (the harness runs creative), where vanilla's `hurtAndBreak` skips infinite materials. (3) The two upstream values are port constants at their defaults, not `ServerConfig` fields. (4) The broken model variant is not carried.

**TDD (hosted, red first).** RED run **50934348577** (head `90c4f4e`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 9 designed `E0425` errors from the new `obsidian_skull_wear_matches_upstream` test (2 constants: `OBSIDIAN_SKULL_MAX_DAMAGE` x1, `OBSIDIAN_SKULL_DAMAGE_PER_ACTIVATION` x2; 2 functions: `obsidian_skull_damage_after_wear` x4, `obsidian_skull_breaks_after_wear` x2); e2e skipped by the `needs: ladder` gate (`E2E_SKIPPED ladder=failure`). An earlier push (run 50932618099) failed at `cargo fmt --check` on the new test's line wrapping; rustfmt's exact suggestion was applied with no behaviour change.

**Hosted proof.** GitHub Actions run **50937383422** success on `test/github-actions-artifacts` (head `6298faa`), push-triggered on GitHub-hosted `ubuntu-24.04`, native build `EXIT:0`. Exact lines:
```
carried skull after the fire hit: held damage 0/60
worn skull after one fire hit: offhand damage 1/60, offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":59,"item":"artifacts:obsidian_skull","max_damage":60,"slot":504}'
activation at skull damage 59: offhand '{"item":null,"slot":504}'
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the skull wear inversion is written in the same shape but sits after it). Twenty-one frames (`SHOT_GATE=PASS frames=21`) read-open against their parsed assertions; verdict + hashes in `ports/_shared/evidence/artifacts/shots-50937383422/visual-verdict.txt`, PNGs deleted.

**Package duty (hosted).** `PACKAGE_SIZE=168344`, `PACKAGE_SHA256=c6433a7060d5518bdd4514dd3d3eae81ce4b5cb34ee2426dd40c254da4dcf3f6`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`), pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`/`e59da909…`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 60 carried (`minecraft:max_damage` 60 + `minecraft:damage` 0) | tested: the worn stack reads `max_damage 60`; unit `obsidian_skull_wear_matches_upstream` |
| one point of wear per fire hit on the worn skull | tested: `worn skull after one fire hit: offhand damage 1/60` (`durability_left 59`, slot 504); unit `obsidian_skull_wear_matches_upstream` |
| a carried skull is untouched | tested: `carried skull after the fire hit: held damage 0/60` |
| breakage at 60 | tested: the activation at damage 59 leaves the off hand `{"item":null,"slot":504}`; unit `obsidian_skull_breaks_after_wear(59, 1)` |
| the disabled control (no effect, no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant | not carried (no wear-state model surface) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the `damagePerActivation` value is a constant at its default; the broken model variant is not carried.

## Next slice

- **Family:** the Panic Necklace's wear - upstream `ItemConfigs.PanicNecklace.durability = new TriggerBasedDurabilityCategory(500)` (`ItemConfigs.java:725-744`) worn by the same `DamageOnHurt` path after its speed activation. The gap line is the 0.2.26 coverage row "wear (500), broken model variant | not carried".
- **Why it fits the tier:** the necklace's speed activation is already proved in game (0.2.26), and the off-hand wear write is now proved four times (0.2.48 gauntlet, 0.2.49 thorn, 0.2.50 flame, 0.2.51 skull). One pure damage rule, one write, no new hook.
- **In-game assertion:** wear the Panic Necklace, take a magic hit: `ctl inventory` offhand reads `damage` 1/500; a carried necklace is untouched; at damage 499 the next activation empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.52 - Panic Necklace: the per-hit wear, breaking at 500 (panicnecklacewear, 2026-12-22)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 22 frame(s), sha256 cb9a13eb65fff8fa0634bbf71def4ca5ee32d2d6b08ebafe2eae36b4364f1116 1bd921669d046a8947d5a572711616905ee135c6d22b0ed331f620e2d632759a aa9e1b944be684bf8e2a19ff4e641da14715729c52cb5a9c5a4478fb91071f99 ea44779b287cdc8f4a3ec7fc76203e6f38772d31db09352f25f8a92ca1ba099c ef0fc00595f7724e29772e47e765fb0764d2033b33b2011dce2d4019007b6da6 6ad9b5b523c90fdcdbad9f64b80cf38901bbbc6689a066ad79128b860b175350 b8461f8661794d8fd9d744407c7bae1aef7d96f8d50136f6fc898c33e66cf5f0 bdac48e75e85d2a9c4cf02b3ee819bb699ad657b449f34ac5b008bb29f67abc5 687802aac3cf2f8252f641e6b0ab090d0ecd1b47012e10b8c5a9f01aa6549c3a 9f245de17588c2ef7773e6cc902b10968110506c7585ad336b334bac863ab44c 2c6abea0cc817c37a16a53867a0831c65b3dc2215d4b3e545efc73d6d4d64905 456a84a7c0cd91d9bf0b989ac5f17423690601562f6827fdd39738f0cf6111f7 47408802ae680a63bf195bd91dea2344c0afa9a9e796728eef2861bc0968ac82 435cda793765a4f138a669105bb06bbf7ab2aa6e158e26f26fd8027429f5c63b aefc13b30a67457a896361eb960a57623ce096462802d8fd4f90067771042e17 700438f829ad514bd5f1bb8301ae66ac06807d352215cf74d9b11172d06e81a3 e33ead3a22e2fe6f85485c6519bb4dee1815a288bff0d39cfa9543f61c7fc068 12126db3eb9108117ebcf6bdd9af04d894db4effdfd3814a349fdecbc53fa985 f1b6be760861fb8e0bc586e91d724fd5933e42708b5ffdc6d0cd2f127b10a8c5 6fb1bddf88f44aff82c4b7326187c46f4e9c07046fcb6525995a6b057c75eea3 9490a228074e1565207cf041aea05fa2ba4f137e19ddfe365a4d808736a935cc b7965ea9c913e37c804c6ec8b1c6329be57895dba268649a2cf77825ab05710e, verdict recorded, PNGs deleted

CI: backend=github (Tier G workflow run 50951122880 on test/github-actions-artifacts, push-triggered on GitHub-hosted runner_label=ubuntu-24.04; the push from gh-slice.sh prepare started it, so no dispatch ROUTE_DECISION was printed); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.52.log`. Scoped goal quoted from the 0.2.51 notes tail `## Next slice` (the Panic Necklace's wear), with the gap line "the 0.2.26 coverage row 'wear (500), broken model variant | not carried'". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-22 with `gh`: registry `main`'s newest version is **0.2.42** (`e64e4c28…`), and PR **#3459** (`submit/artifacts-0.2.43`, title "Update artifacts 0.2.50") is open carrying 0.2.43-0.2.50, with 0.2.51 queued for append -> **0.2.52 verified unused**. Delivered package at the gate: 168,344 B, sha256 `c6433a70…` (the 0.2.51 hosted package); manifest re-cut 0.2.51 -> 0.2.52 (`horizon-mod.toml`, `Cargo.toml`) and the description extended.

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT).** `ItemConfigs.java:739`: `PanicNecklace.durability = new TriggerBasedDurabilityCategory(500)`; `:1346-1348` the one-argument constructor delegates `this(maxDamage, 1)`, so `damagePerActivation` is **1**. `ModItems.java:253-266`: `.durability(config.durability).damageOnHurt(config.durability.damagePerActivation).cooldownOnHurt(config.cooldown).compositeComponent(POST_DAMAGE_EFFECTS, …)`; `DamageOnHurt.java:36-43` (`onLivingDamaged`): every equipped stack carrying the component is hurt with `slot.hurtAndBreak(component.itemDamage().get())`. Nothing new to carry (the item, model, texture and loot table are carried since 0.2.26); the broken model variant is not carried.

**Pin surfaces.** `LivingRef::equipment`/`set_equipment` (the proved off-hand wear write), `ItemStack::damage`/`set_damage`; the existing panic path (`living_incoming_damage` records the hit, `player_tick_post` resolves it in `resolve_pending_panic_hit`). No new hook.

**Design.** `runtime::PANIC_NECKLACE_MAX_DAMAGE` (500), `PANIC_NECKLACE_DAMAGE_PER_ACTIVATION` (1), `panic_necklace_damage_after_wear` (saturating at 500) and `panic_necklace_breaks_after_wear`. Glue: after the speed effect and the 2 s item cooldown are applied in `resolve_pending_panic_hit`, the worn off-hand necklace takes one damage, or the slot is emptied at the break point. Content: `data/artifacts/horizon/item/panic_necklace.json` gains `minecraft:max_damage` 500 and `minecraft:damage` 0.

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only: upstream hurts every equipped stack carrying the component. (2) It applies to a creative player too (the harness runs creative), where vanilla's `hurtAndBreak` skips infinite materials. (3) The two upstream values are port constants at their defaults, not `ServerConfig` fields. (4) The broken model variant is not carried.

**TDD (hosted, red first).** RED run **50948197935** (head `0ec6489`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 9 designed `E0425` errors from the new `panic_necklace_wear_matches_upstream` test (2 constants: `PANIC_NECKLACE_MAX_DAMAGE` x1, `PANIC_NECKLACE_DAMAGE_PER_ACTIVATION` x2; 2 functions: `panic_necklace_damage_after_wear` x4, `panic_necklace_breaks_after_wear` x2); e2e skipped by the `needs: ladder` gate. GREEN run **50951122880** (head `2008651`): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **92 passed** (89 runtime + 3 schema tests).

**Hosted proof.** GitHub Actions run **50951122880** success on `test/github-actions-artifacts` (head `2008651`), push-triggered on GitHub-hosted `ubuntu-24.04`, native build `EXIT:0`. Exact lines:
```
carried necklace after the magic hit: held damage 0/500
worn necklace after one magic hit: offhand damage 1/500, offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":499,"item":"artifacts:panic_necklace","max_damage":500,"slot":504}'
activation at necklace damage 499: offhand '{"item":null,"slot":504}'
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the necklace wear inversion is written in the same shape but sits after it). Twenty-two frames (`SHOT_GATE=PASS frames=22`) read-open against their parsed assertions; verdict + hashes in `ports/_shared/evidence/artifacts/shots-50951122880/visual-verdict.txt`, PNGs deleted.

**Package duty (hosted).** `PACKAGE_SIZE=168972`, `PACKAGE_SHA256=e9bec93c3dee46fe13f3fdf1e6f9b6e799308e4e333047aceff590fb02345f47`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`), pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`/`e59da909…`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 500 carried (`minecraft:max_damage` 500 + `minecraft:damage` 0) | tested: the worn stack reads `max_damage 500`; unit `panic_necklace_wear_matches_upstream` |
| one point of wear per hit on the worn necklace | tested: `worn necklace after one magic hit: offhand damage 1/500` (`durability_left 499`, slot 504); unit `panic_necklace_wear_matches_upstream` |
| a carried necklace is untouched | tested: `carried necklace after the magic hit: held damage 0/500` |
| breakage at 500 | tested: the activation at damage 499 leaves the off hand `{"item":null,"slot":504}`; unit `panic_necklace_breaks_after_wear(499, 1)` |
| the disabled control (no effect, no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant | not carried (no wear-state model surface) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the `damagePerActivation` value is a constant at its default; the broken model variant is not carried.

## Next slice

- **Family:** the Vampiric Glove's wear - upstream `ItemConfigs.VampiricGlove.durability = new TriggerBasedDurabilityCategory(120)` (`ItemConfigs.java:1118-1137`) worn by the same `hurtAndBreak` path after an absorption. The gap line is the 0.2.27 coverage row "wear (120), broken model variant | not carried".
- **Why it fits the tier:** the glove's absorption is already proved in game (0.2.27), and the off-hand wear write is now proved five times (0.2.48 gauntlet, 0.2.49 thorn, 0.2.50 flame, 0.2.51 skull, 0.2.52 necklace). One pure damage rule, one write, no new hook.
- **In-game assertion:** wear the Vampiric Glove, land a melee hit on a wounded cow: `ctl inventory` offhand reads `damage` 1/120; a carried glove is untouched; at damage 119 the next absorption empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## Re-gate at pin 7ec3f5b - the Panic Necklace wear surfaces are PRESENT, no version (regate, 2026-12-22)

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (evidence-only re-gate: no in-game leg ran, no product bytes changed), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, no product change and no in-game leg to run); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-regate-7ec3f5b.log`. `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-22 with `gh`: registry `main`'s newest version is **0.2.52** (`e9bec93c…`), no open `submit/artifacts-*` PR -> nothing to publish from this slice. Delivered package: 168,972 B, sha256 `e9bec93c3dee46fe13f3fdf1e6f9b6e799308e4e333047aceff590fb02345f47` = main's 0.2.52 entry bytes; manifest 0.2.52 (`horizon-mod.toml`, `Cargo.toml`).

**Pin surface re-check at `7ec3f5b` (SDK `ports/_shared/sdk/7ec3f5b/api-source/crates`).** The 0.2.52 wear family's exact surfaces, re-grepped:

- `Host::living` - `host/living.rs:15`;
- `LivingRef::add_effect` - `generated/mod_api_generated_host.rs:3457`; `LivingRef::equipment` - `:3293`; `LivingRef::set_equipment` - `:3608`;
- `Host::item_cooldown_group` - `host/players.rs:12`; `PlayerRef::set_item_cooldown` - `generated/mod_api_generated_host.rs:5232`;
- `ItemStack::item`/`damage`/`set_damage` - `item/item_stack.rs:238/253/262`; `EquipmentSlot` (`OffHand` variant) - `horizon-core/src/equipment_slot.rs:3` (OffHand at :5); `ActiveEffect::new` - `entity/types.rs:296` (impl at :293);
- `HookId::{ServerAboutToStart, UseItem, PlayerTickPost, LivingIncomingDamage}` - each present in the `HookId` set (`horizon-mod-api/generated/wire_guest_generated.rs`).

All PRESENT; no surface was removed or reshaped. The pin is unchanged (`[native] horizon = 7ec3f5b46c…`, mixins `e59da909…`), so no re-cut is needed.

**Jar census (artifacts-neoforge-13.2.5.jar, panic necklace).** `assets/artifacts/models/item/panic_necklace.json` (109 B), `assets/artifacts/textures/item/panic_necklace.png` (195 B), the item definition, lang and creative tab are carried; `assets/artifacts/textures/entity/wearable/panic_necklace.png` (375 B) is the client renderer layer (no worn-artifact renderer, not carried). `data/artifacts/loot_table/items/panic_necklace.json` (667 B) is **not** carried - the port's shared `artifact.json` lists only the five items whose tables exist (pre-existing scope, unchanged here; recorded because the 0.2.26 line said otherwise).

**Verdict.** No product change: every pin surface the family needs is present at `7ec3f5b`, the delivered 0.2.52 package is intact and is main's entry bytes. 0.2.52 stays delivered; no hosted run was dispatched.

**Coverage.**

| Family | Evidence |
|---|---|
| Panic Necklace wear (500, 1 per hit, breaks at 500) | tested: 0.2.52 hosted run 50951122880 (`offhand damage 1/500`, carried `0/500`, break at 499); re-gated: 12/12 surfaces PRESENT at 7ec3f5b |
| the pin surface this family binds to | tested: the exact greps above in `gate-regate-7ec3f5b.log`; no removal |

## Next slice

- **Family:** the Vampiric Glove's wear - upstream `ItemConfigs.VampiricGlove.durability = new TriggerBasedDurabilityCategory(120)` (`ItemConfigs.java:1118-1137`) worn by the same `hurtAndBreak` path after an absorption. The gap line is the 0.2.27 coverage row "wear (120), broken model variant | not carried".
- **Why it fits the tier:** the glove's absorption is already proved in game (0.2.27), and the off-hand wear write is now proved five times (0.2.48 gauntlet, 0.2.49 thorn, 0.2.50 flame, 0.2.51 skull, 0.2.52 necklace). One pure damage rule, one write, no new hook.
- **In-game assertion:** wear the Vampiric Glove, land a melee hit on a wounded cow: `ctl inventory` offhand reads `damage` 1/120; a carried glove is untouched; at damage 119 the next absorption empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.53 - Vampiric Glove: the per-absorption wear, breaking at 120 (vampiricglovewear, 2026-12-22)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 23 frame(s), sha256 bd46b5c718fb0f18af739d296104cf547fe951630af69047e31fc122823ec8ac 65f6a4433d9fdd3a125cac3f9e684ad0557f8287a607a1e258e3834e63c6ac86 ee820c3944791356b430d2b366cbd6bd00b21d91fa06eddacd7b7a923be1f568 3914a25ee93fd6b3a1414de293341e8e5a9b449f510a3cbe89938b4d9cfd791f bd79278f3d37098f73467b632ca501044fe61ff3e833385e9115e39803b4aafa ffebdc18bbe33dfc34b1712b01da98d44c15e74086070e12e5ceb4272b8b3f1b 2aa292e6ff38a2de6093b3b22e0ce1214ec14bb0d9cb0704e8a672eb7c1e5115 c0b9e2a7ae71e818856bb1da4065fab1721f586e88843f97453c3b825a4a1c20 e3defb56fe3e30e46925d2144f625505512bc194df710716f3c2fe35f12ffc55 c23e98233ed5891207279ad7cb72a20a2d49edacaa042d9dce3b16ef9b2ccdde f5995b21609f3870255e1d82f3b5dcaa28e3815420eaa3f6488dcc3c00900d6a e19bc581b2f5106942fd3030d42c557d37544dc82096b32203114727ae75e3a2 9007b577b5084c2269b8a5ed56409efb7f215b30e0994f05f5922b1077aaf18d 061e5c2147791198027346cf4cd197d6636dc64c3b7c30dd26e553f6b3da9fbf b1da42dcb3a065095bbabeab162bb00069eeaed3bc65a4f2f060953954c3e63f 350f7402da076ab10df15fa4acf3eab02b588d88e04fba863fda999bddda54e8 8d80e0c516ed3c7f283cf984b5d4fe9d8ef1d84c71a75fbdba7c88a87952680a 4ecd8e36a2566bba239db6d894b2e94a52160c9bd9f6184fbb4d59e758f9f593 9a2553dedf811ed4171abcad7bf10de4b7139f096cdfd678a0dde0a9aeb88e02 30ed55dc34af6693e333a1afa747038882eb03622c982ccee4bacffb03c816e7 24d59b9df638c3165c5e559461ec644d3b86e501552a70c4098cf5984c5c3ddf 211bedc95e2d4513a711320233209f7d9f1996e3999717a4cb6f69e183ce11f8 02b1809a4a9a85de195c1a7cf78e6965dfb284163529d917612ddb2ad5d5f798, verdict recorded, PNGs deleted

CI: backend=github (Tier G workflow run 51026303806 on test/github-actions-artifacts, push-triggered on GitHub-hosted runner_label=ubuntu-24.04; the push from gh-slice.sh prepare started it, so no dispatch ROUTE_DECISION was printed); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.53.log`. Scoped goal quoted from the 0.2.52 notes tail `## Next slice` (the Vampiric Glove's wear), with the gap line "the 0.2.27 coverage row 'wear (120), broken model variant | not carried'". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Merge state re-checked 2026-12-22 with `gh`: registry `main`'s newest version is **0.2.52** (`e9bec93c…`), and no `submit/artifacts-*` PR is open -> **0.2.53 verified unused**. Delivered package at the gate: 168,972 B, sha256 `e9bec93c…` = main's 0.2.52 entry bytes; manifest 0.2.52.

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT).** `ItemConfigs.java:1132`: `VampiricGlove.durability = new TriggerBasedDurabilityCategory(120)`; `:1349-1351` the one-argument constructor delegates `this(maxDamage, 1)`, so `damagePerActivation` is **1**. `ModItems.java:489-501`: `.durability(config.durability)` and a `DamageAbsorption` component carrying `config.durability.damagePerActivation`. `ArtifactHooks.java:245-260` (`absorbDamage`): for a melee attacker, `damageDealt = min(amount, victim health)`, `damageAbsorbed = min(maxDamageAbsorbed, ratio * damageDealt)`, and when `damageAbsorbed > 0 && chance > roll` it calls `attacker.heal(damageAbsorbed); slot.hurtAndBreak(ability.itemDamage().get());` (`:257`). So the wear is **one point per successful absorption**, on the equipped absorbing stack - not per landed hit that missed the roll. Nothing new to carry (the item, model, texture and loot table are carried since 0.2.27); the broken model variant is not carried.

**Pin surfaces.** The existing absorption path (`living_damage_post` records the hit, `player_tick_post` calls `resolve_pending_absorptions`), `LivingRef::equipment`/`set_equipment` (the proved off-hand wear write), `ItemStack::damage`/`set_damage`. No new hook. Re-gated at `7ec3f5b` (all present, no removal): `equipment` `generated/mod_api_generated_host.rs:3293`, `set_equipment` `:3608`, `ItemStack::damage`/`set_damage` `item/item_stack.rs:253/262`.

**Design.** `runtime::VAMPIRIC_GLOVE_MAX_DAMAGE` (120), `VAMPIRIC_GLOVE_DAMAGE_PER_ACTIVATION` (1), `vampiric_glove_damage_after_wear` (saturating at 120) and `vampiric_glove_breaks_after_wear`. Glue: in `resolve_pending_absorptions`, inside the same `healing > 0.0` branch that applies the heal, the worn off-hand glove takes one damage, or the slot is emptied at the break point. Content: `data/artifacts/horizon/item/vampiric_glove.json` gains `minecraft:max_damage` 120 and `minecraft:damage` 0.

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only: upstream hurts every equipped stack carrying the component. (2) It applies to a creative player too (the harness runs creative), where vanilla's `hurtAndBreak` skips infinite materials. (3) The two upstream values are port constants at their defaults, not `ServerConfig` fields. (4) The broken model variant is not carried.

**TDD (hosted, red first).** RED run **51022090776** (head `93e6b17`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 9 designed `E0425` errors from the new `vampiric_glove_wear_matches_upstream` test (2 constants: `VAMPIRIC_GLOVE_MAX_DAMAGE` x1, `VAMPIRIC_GLOVE_DAMAGE_PER_ACTIVATION` x2; 2 functions: `vampiric_glove_damage_after_wear` x4, `vampiric_glove_breaks_after_wear` x2); e2e skipped by the `needs: ladder` gate. Intermediate red run **51023714874** (head `eb025a3`): `cargo fmt --check` failed on one over-width line in `src/lib.rs` (the `set_equipment(… Some(next))` write at the deeper nesting); the line was split exactly as rustfmt asked, no behaviour change. GREEN run **51026303806** (head `a4203b7`): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **93 passed** (90 runtime + 3 schema tests), native build `EXIT:0`.

**Hosted proof.** GitHub Actions run **51026303806** success on `test/github-actions-artifacts` (head `a4203b7`), push-triggered on GitHub-hosted `ubuntu-24.04`. Exact lines:
```
carried glove after the attack: held damage 0/120
worn glove after one absorption: offhand damage 1/120, offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":119,"item":"artifacts:vampiric_glove","max_damage":120,"slot":504}'
worn glove after two absorptions: offhand damage 2/120
absorption at glove damage 119: offhand '{"item":null,"slot":504}'
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the glove wear inversion is written in the same shape but sits after it). Twenty-three frames (`SHOT_GATE=PASS frames=23`) read-open against their parsed assertions; verdict + hashes in `ports/_shared/evidence/artifacts/shots-51026303806/visual-verdict.txt`, PNGs deleted.

**Package duty (hosted).** `PACKAGE_SIZE=169574`, `PACKAGE_SHA256=ffa3fe2c3d02990f44bf4ba0d6cf2fe45f6fad57a5a3640cefbc04f00da697d9`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`), pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`/`e59da909…`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 120 carried (`minecraft:max_damage` 120 + `minecraft:damage` 0) | tested: the worn stack reads `max_damage 120`; unit `vampiric_glove_wear_matches_upstream` |
| one point of wear per successful absorption | tested: `worn glove after one absorption: offhand damage 1/120` (`durability_left 119`, slot 504); unit `vampiric_glove_wear_matches_upstream` |
| a second absorption is a second point | tested: `worn glove after two absorptions: offhand damage 2/120` |
| a carried glove is untouched | tested: `carried glove after the attack: held damage 0/120` |
| breakage at 120 | tested: the absorption at damage 119 leaves the off hand `{"item":null,"slot":504}`; unit `vampiric_glove_breaks_after_wear(119, 1)` |
| the disabled control (no absorption, no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant | not carried (no wear-state model surface) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the `damagePerActivation` value is a constant at its default; the broken model variant is not carried.

## Next slice

- **Family:** the Crystal Heart's hurt wear - upstream `ItemConfigs.CrystalHeart.durability = new DurabilityCategory(600)` (`ItemConfigs.java:362-365`) worn by `DamageOnHurt` on every accepted hit. The gap line is the 0.2.13 coverage row "durability/breakage (other artifacts' hurt/jump wear …) | not ported".
- **Why it fits the tier:** the Crystal Heart's max-health effect is already proved in game (0.2.13), and the per-hit off-hand wear write is now proved six times (0.2.48 gauntlet, 0.2.49 thorn, 0.2.50 flame, 0.2.51 skull, 0.2.52 necklace, 0.2.53 glove). One pure damage rule, one write, no new hook (the existing panic resolve path already sees every hit).
- **In-game assertion:** wear the Crystal Heart, take a magic hit: `ctl inventory` offhand reads `damage` 1/600; a carried heart is untouched; at damage 599 the next hit empties the off hand (broken) and the +10 max health is gone; `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.54 - Crystal Heart: the hurt wear, breaking at 600 (crystalheartwear, 2026-12-23)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 24 frame(s), sha256 4e7460732b1808843c6edb13a9c4ae24969da1ca980712e722f8dbdb21aad289 605cf7b6289819c0a123e546d64ba35d9d9bd145da5368abbe3fc50a5ae9324a 41d92e48edb2e726ca36bd5c95177206d272694abbd23164c190fc91d53be78e ef1ff11aead2dbbe7afdbe72eb9440feda79b78f4d9a284520cffcff59edf219 ea1c661e42d9535ba1a3f5026e370292d133e8da334afe06ac9bba176a0924ef 917f3f595e15f7c5af5f303c45ceeaca724396cd6bb467e6416f65356deea721 b7599817ef9581f5009ae17b337804385a005751dc524f55550ffb85ad4912fd 610d61c87170242b0bfc9b1ef8e0d1c6cc6185e9b0983138ee331c8eae3d020e 40bc43b3a70514df082521df73cebdb3e4839ddd5ca25327d4c50f04fe3c381b 05b21b7dd1d703dd0edfbb5ccff43e0e46ac00b65e975d079d406181f9c72c08 a3a88506479d6b0b9226e0402f86b405ab8834f02e91f939d6984caac93a0141 1030287d1331ce7908184bfeb76331a350b19c2203e630e7a0676b73d3b9eaa9 ec96a37a378785376a1136e7e4a9a9246ed527ac83a896a67b79d2bad7d6b31d c10eafbdddd17c84926742bd979b726df8bb6a44201485a92dfce35c0ea4f6fd fd206d47e4a8ac3720d2d60bdafd8eef43a371f5bf079e40ca4e5611f6fef794 37420dcf7120e4c0fae7bfad7875fd948e98d739fea368acb6a133e9b7f7c24a 6e708f6a080455d8ce5179c649a1b87df8167f0091041999db0934745c9a3ec7 50264285c8ac5bcf3a3150f9f028ec0a24d24c91758131c247ffa06f1bd6cf85 744b76bb77449226c7263303a603635d51b24b4c5b4e21c682a223ea009a0ffd ee13c0f7499936b5505fe96c67a27cc43eeabc63596d6bd695b634eec02586e6 c27cb5294753c37af64b7f1ec9937b44f3bebc277068689d5abf82abe8cc7627 444af4fb1d5f3e7ef4bf40d1b28b5782ce0e51eda23f25d8639064caf1bb0778 3a56a850e60d15b53a94405966fc71b5e628f47cfdfc0af9dd9a033d15eeeb4e bf6278a2187a6b685666b8671e2809df9717b127e6d79f22d2d5407bd5cf3263, verdict recorded, PNGs deleted

CI: backend=sengi (ROUTE_DECISION backend=sengi kind=full runner_label=sengi-basic-4-ubuntu-2404); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.54.log`. Scoped goal quoted from the 0.2.53 notes tail `## Next slice` (the Crystal Heart's hurt wear), with the gap line "the 0.2.13 coverage row 'durability/breakage (other artifacts' hurt/jump wear …) | not ported'". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Registry `main`'s newest version re-read 2026-12-23 with `gh`: **0.2.53**, and no `submit/artifacts-*` PR is open -> **0.2.54 verified unused**. Delivered package at the gate: 170,248 B, sha256 `18324554…`, manifest 0.2.54, built at the retired pin.

**The artifact, from the 26.3 branch `14802e85` (MIT).** `ItemConfigs.java:362-365`: `CrystalHeart.durability = new DurabilityCategory(600)` with `damageWhenHurt` 1; `ModItems.java:407-412` attaches `damageOnHurt(...)`, and `DamageOnHurt.onLivingDamaged` (`:36-43`) calls `slot.hurtAndBreak(itemDamage)` on every equipped stack carrying it for each accepted hit. `ItemConfigs.java:347` `healthBonus` default 10. The max-health half and the wear row are both proved; the broken model variant is not carried (no wear-state model surface).

**Re-cut at c666da0 (this slice's pin work).** `ports/tools/repin-port.sh artifacts --apply` moved `[native]` to Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29` + mixins `4b21053b491513f3991272cca1898e39889de06c` and staged `.horizon/sdk/` from `ports/_shared/sdk/c666da0/`, version kept at 0.2.54 (no double bump). Compile compatibility: the old-pin surface diff shows 19 hash-changed entries (hooks `can_survive`, `living_breathe`, `state_for_placement`, `use_animation`; 7 types; 7 `Registrar`/`ClientFishingHook`/`EnchantmentInfo`/`NamedSlotGroup` handles; `trait:ChunkAccess`) and **0 removals**; none of the 19 is named in `src/` (grep count 0 each), so nothing this port uses changed. `tools/e2e.sh`'s CTL default was re-pointed from the retired `horizon-11cd443` shared pair to `ports/_shared/bin/horizon-c666da0/horizon-ctl`.

**Pin consequence measured in game: the ctl menu slot id.** The harness asserted the off hand's `ctl inventory` slot as the old documented `504`; at c666da0 the pin documents (and reports) `560-563 armor, 564 offhand` (`horizon-ctl/src/commands.rs:430`, `horizon-client/src/game.rs:1631` "Inventory slot 40, saved as slot 150; menu slot 564 here"). The API's own `player_inventory_slots` numbering is unchanged ("40 offhand"), so `runtime::WORN_SLOT` stays 40 and only the harness expectation moved to 564. Run 51341504125 is the measured red for that: `FAIL: ctl inventory reports the off hand as slot '564', not 504`, with the ladder already green at c666da0.

**Design.** `runtime::CRYSTAL_HEART_MAX_DAMAGE` (600), `CRYSTAL_HEART_DAMAGE_PER_HURT` (1), `crystal_heart_damage_after_wear` (saturating at 600) and `crystal_heart_breaks_after_wear`. Glue: `living_incoming_damage` records the hurt in `State::pending_heart_hits`, and `player_tick_post`'s `resolve_pending_heart_wear` writes the worn off-hand stack (`set_equipment`), emptying the slot at the break point. Content: `data/artifacts/horizon/item/crystal_heart.json` carries `minecraft:max_damage` 600 and `minecraft:damage` 0.

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only: upstream hurts every equipped stack carrying the component. (2) It applies to a creative player too (the harness runs creative for most legs; the Crystal Heart leg switches to survival because a creative player refuses `/damage`), where vanilla's `hurtAndBreak` skips infinite materials. (3) The two upstream values are port constants at their defaults. (4) The broken model variant is not carried.

**TDD and hosted history (honest split).** The 0.2.54 family rule and its in-game phase already existed in the tree at this gate (written in the pre-repin session): old-pin evidence run **51041505175** failed the e2e before the Crystal Heart survival fix, then run **51229768446** passed at the old pin (94 unit tests, 24/24 frames read-open). This c666da0 slice is the re-cut re-verification of those same bytes, not a new family: its RED is run **51341504125** (the ctl slot mismatch above, ladder green), and its GREEN is run **51344699259**: fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **94 passed** (91 runtime + 3 schema), package x2 byte-identical, `check`/`fits` 0.

**Hosted proof.** GitHub Actions run **51344699259** success on `test/github-actions-artifacts` (head `30c8443`, dispatched to the Sengi managed runner `sengi-basic-4-ubuntu-2404`; the push-triggered twin on `ubuntu-24.04` was cancelled by the workflow's concurrency group before any job ran). Exact lines:
```
minecraft:max_health = 20.0 (merely carried: no bonus)
carried heart after the magic hit: held damage 0/600
minecraft:max_health = 30.0 (worn: the crystal heart gives +10 max health)
worn heart after one magic hit: offhand damage 1/600, offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":599,"item":"artifacts:crystal_heart","max_damage":600,"slot":564}'
minecraft:max_health = 30.0 (the 599 heart still gives +10 before the last hurt)
hurt at crystal heart damage 599: offhand '{"item":null,"slot":564}'
minecraft:max_health = 20.0 (the broken heart's +10 max health is gone)
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[...]` + `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the heart's own inversion is written in the same shape later). Twenty-four frames (`SHOT_GATE=PASS frames=24`) read-open against their parsed assertions; verdict + hashes in `ports/_shared/evidence/artifacts/shots-51344699259/visual-verdict.txt`, PNGs deleted.

**Package duty (hosted).** `PACKAGE_SIZE=170709`, `PACKAGE_SHA256=ca242fee67bcb086bf64a1b52f4ce120265bf97adbc9dd34bf387da1a7832d8b`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`c666da0  made for`), `SDK_PIN=c666da0ce8ba97d5542e9d321d40f9df10455e29`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 600 carried (`minecraft:max_damage` 600 + `minecraft:damage` 0) | tested: the worn stack reads `max_damage 600`; unit `crystal_heart_wear_matches_upstream` |
| one point of wear per accepted hurt | tested: `worn heart after one magic hit: offhand damage 1/600` (`durability_left 599`, slot 564); unit `crystal_heart_wear_matches_upstream` |
| a carried heart is untouched | tested: `carried heart after the magic hit: held damage 0/600` |
| breakage at 600, the +10 max health gone | tested: the hurt at damage 599 leaves the off hand `{"item":null,"slot":564}` and max health returns to 20.0; unit `crystal_heart_breaks_after_wear(599, 1)` |
| the disabled control (no hurt, no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant | not carried (no wear-state model surface) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the values are constants at their defaults; the broken model variant is not carried.

## Next slice

- **Family:** the Withered Bracelet's wear - upstream's `DurabilityCategory(450)` worn by `DamageOnAttack` when the wither applies. The gap line is the 0.2.35 coverage row "`artifacts:withered_bracelet` - wear (450), broken model variant | not carried".
- **Why it fits the tier:** the bracelet's wither on an attacked cow is already proved in game (0.2.35, the cow's `minecraft:wither` NBT read back through `ctl entities`), and the off-hand wear write is now proved seven times (0.2.48 gauntlet, 0.2.49 thorn, 0.2.50 flame, 0.2.51 skull, 0.2.52 necklace, 0.2.53 glove, 0.2.54 heart). One pure damage rule, one write, no new hook.
- **In-game assertion:** wear the Withered Bracelet, attack a cow until the wither applies: `ctl inventory` offhand reads `damage` 1/450 while the cow's NBT shows `id: "minecraft:wither"`; a carried bracelet is untouched; at damage 449 the next wither application empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## Re-gate at pin c666da0 - the umbrella main-hand weapon half is already delivered (regate-umbrella-weapon, 2026-12-23)

SKILLS: superpowers=using-superpowers,writing-plans,verification-before-completion | beautiful-rust=rust-best-practices | boot=AGENTS.md, ARCHITECTURE.md §3-§10, ports/artifacts/notes.md, pin docs (modpacks.md, mods.md, native-mods.md), AGENT_MOD_STRUCTURE.md §0, build-slots-usage.md, github-actions-pipeline.md

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (evidence-only re-gate: no in-game leg ran in this slice, no product bytes changed), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, no product change and no in-game leg to run); single backend: no other backend tried

**Gate.** `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Registry state re-read 2026-12-23 with `gh`: `main`'s newest `artifacts` version is **0.2.54**, and the only open PRs matching "artifacts" are #3702 (a CI tooling PR) and #3059 (fpsdisplaymod, another id) -> no open `submit/artifacts-*` PR. Delivered package: **170,709 B**, sha256 `ca242fee67bcb086bf64a1b52f4ce120265bf97adbc9dd34bf387da1a7832d8b` = `main`'s 0.2.54 entry bytes; manifest 0.2.54 at `c666da0`/`4b21053b`.

**What this slice is.** The brief's family - the umbrella's main-hand weapon half: `ATTACK_DAMAGE` with `ToolMaterial.STONE.attackDamageBonus()` and `ATTACK_SPEED` `(1/0.75) - 4` on `EquipmentSlotGroup.MAINHAND` (`ModItems.java:70-120`) - was **already delivered as 0.2.41** (2026-12-20) before this dispatch; the brief's premise quotes the 0.2.39 coverage row, which 0.2.41 closed. This is the re-gate pass a pin-gated re-verification gets (the 0.2.52 re-gate precedent, 2026-12-22): re-run the surface checks at the pin and record them. **No product change, no version bump**: 0.2.55 stays unused and 0.2.54 remains delivered (ruling "an evidence-only slice is not a version", 2026-11-21).

**The family in the tree (unchanged this slice).** `src/runtime.rs:1970-2010`: `UMBRELLA_ATTACK_DAMAGE_BONUS` (1.0), `UMBRELLA_ATTACK_SPEED_MODIFIER` (`(1.0 / 0.75) - 4.0`) and `umbrella_weapon_effects(held_in_main_hand, config) -> [AttributeEffect; 2]` (both `ADD_VALUE`, present only while the umbrella is in the main hand and enabled); the unit test `umbrella_weapon_modifiers_match_upstream` at `:6889`. Glue `src/lib.rs:1994-2005` `apply_umbrella_weapon` (reads `Hand::Main`) through `apply_attribute_effects` (`:1962`), called from `player_tick_post` (`:1098`) and `player_inventory_changed` (`:1144`). Harness `tools/e2e.sh:3752-3785`: the stick control, the held readback, the `(selftest, must fail)` inversion and a `ctl screenshot "$SHOT_DIR/umbrella-weapon.png"` in the same default leg (`:3780`).

**Pin surface re-check at `c666da0` (SDK `ports/_shared/sdk/c666da0/api-source/crates`).** Exact greps:
- `Hand` (`Main`, `Off`) - `horizon-mod-vocab/src/client/first_person.rs:8` (`Main` :10);
- `Host::living` - `host/living.rs:15`;
- `LivingRef::hand_item` - `generated/mod_api_generated_host.rs:4074`;
- `LivingRef::replace_attribute_modifier` - `:4394`; `remove_attribute_modifier` - `:4399`;
- `AttributeModifier` - `entity/types.rs:258`, constructor `new(id, amount, operation)` `:269`; `ModifierLifetime` `:284`;
- the static item-component route `EquipmentSlotGroup` - `item/types.rs:373` (`MainHand` `:377`) with `ItemAttributeModifier` `:500-509` (`new` `:513`). The dynamic `replace_attribute_modifier` path the port uses takes no slot group, so MAINHAND scoping is keyed on the main-hand stack (the 0.2.41 recorded deviation).

All PRESENT; no surface was removed or reshaped, and the manifest pin is `c666da0`/`4b21053b`.

**Hosted proof at `c666da0` on the delivered bytes.** GitHub Actions run **51344699259** (2026-12-23, `sengi-basic-4-ubuntu-2404`) built and deployed this 0.2.54 package and its e2e ran the phase (`ports/_shared/evidence/github-actions-probes/artifacts/run-51344699259/e2e-human.log:1146-1156`):

```
== Umbrella: the main-hand weapon half ==
minecraft:attack_damage = 1.0 (stick control: no weapon damage bonus)
minecraft:attack_speed = 4.0 (stick control: no weapon speed bonus)
minecraft:attack_damage = 2.0 (held: the stone tier damage bonus)
minecraft:attack_speed = 1.333333333333333 (held: (1/0.75)-4 attack speed)
screenshot: umbrella-weapon.png (the umbrella held in the main hand)
```

Default `PASS` + `EXIT:0`; inverted SELFTEST `EXIT:1`; `SHOT_GATE=PASS frames=24` (the umbrella-weapon frame among those read-open at that run; verdict + hashes in `ports/_shared/evidence/artifacts/shots-51344699259/visual-verdict.txt`, PNGs deleted).

**TDD.** No new red/green pair here: the rule and its test already exist, and a red for them could only be manufactured (TDD: a test that passes immediately proves nothing). The family's pair is 0.2.41's, quoted from its section: RED run **50644315482** (`EXIT:101`, 5 designed `E0425`: the 2 constants and `umbrella_weapon_effects` x3; e2e skipped by `needs: ladder`), GREEN run **50646825663** (`81 passed`, fmt/clippy `EXIT:0` 0 warnings).

**Package duty.** No package change: the c666da0 hosted package is the delivered 0.2.54 one, verified in place - `verify-sdk-package.py artifacts` -> `1/1 package(s) verified` (`ok package 170709 B sha256 ca242fee...`, provenance run 51344699259, `CHECK_EXIT=0`, `FITS_EXIT=0` `c666da0  made for`, 94 tests passed, clippy 0 warnings).

**Coverage.**

| Family | Evidence |
|---|---|
| main-hand weapon half: `ATTACK_DAMAGE` +1 (stone tier), `ATTACK_SPEED` -2.6667 while held | tested (0.2.41): stick 1.0/4.0, held 2.0/1.3333; re-gated at c666da0: run 51344699259 re-ran the same phase on the delivered bytes with every surface above present |
| the main-hand key vs the worn off-hand slot | tested: the shield/glide phases wear it in the off hand; the weapon phase holds it in the main hand; unit asserts removal when not held |
| `EquipmentSlotGroup.MAINHAND` scoping | expressed by the main-hand stack key: the dynamic write path has no slot group (recorded deviation); the static `ItemAttributeModifier` route exists at the pin and is not used by this port |
| the spear animation / attack range / damage type | tested separately (0.2.42) |
| wear (672) / broken model variants | not carried (no wear state, deviation 3; the weapon wear is engine-side since 0.2.43) |

**Gaps.** None new. The existing deviations stay: the modifier ids are the port's namespace rather than vanilla's base ids; the modifiers come from the main-hand stack on the tick path, so a swap and a read in the same tick see the previous tick's modifiers (deviation 9's shape); the static slot-group component route is not used.

## Next slice

- **Family:** the Withered Bracelet's wear - upstream's `DurabilityCategory(450)` worn by `DamageOnAttack` when the wither applies. The gap line is the 0.2.35 coverage row "`artifacts:withered_bracelet` - wear (450), broken model variant | not carried".
- **Why it fits the tier:** the bracelet's wither on an attacked cow is already proved in game (0.2.35, the cow's `minecraft:wither` NBT read back through `ctl entities`), and the off-hand wear write is now proved seven times (0.2.48 gauntlet, 0.2.49 thorn, 0.2.50 flame, 0.2.51 skull, 0.2.52 necklace, 0.2.53 glove, 0.2.54 heart). One pure damage rule, one write, no new hook.
- **In-game assertion:** wear the Withered Bracelet, attack a cow until the wither applies: `ctl inventory` offhand reads `damage` 1/450 while the cow's NBT shows `id: "minecraft:wither"`; a carried bracelet is untouched; at damage 449 the next wither application empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.55 - Withered Bracelet: the wear, breaking at 450 (witheredbraceletwear, 2026-12-23)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 24 frame(s), sha256 342308e9d5c6f402eaa14a2d492f3705ec3bf89015fc3ad40e73bd677a7a170e b3353a99b148b3d859017b575fa9d3797fd5c1cffe3494895431a0174acc8ecb daaa41b9f860e1a759a59823e8c3aedee5b3fe161c93ea23b6d03bc03b51a1bd 67e79482274c85ebce36cb090170f5675398f8522dbb94345be38f337663325e a53b8508ec9921c0b1486783b6a2266ded37307b5d7d4394c93e8fdcddfe483c 1e8e6c791baa3d251868f7362a7a781a284cf8298dc6d65ed8940a8036980613 c37a09a066ac74e1652f385daaed2b910f90b4be5fb2695152d15dc8b9964b36 79ca8977b94db37018af47ab22e5793bd15ae517eda8c6e71bcffbeb13ab1b95 7899fa3f352260afdb0758fd318d7ddd81f83de5a25d21aa7100a289f72639f8 ac717959c8ec456b5db4dfdb899d47fcf018eaa93a4d37fac2a084edbabdae23 de7c8030d3b7584e7fe7e203e86d6e1c88dd916eb2997eedd3e215891b91e467 c02ad6a46ca3a8ea0135d06b8da6e1a8f2ff10a60e6a1e993548a254312a0345 dae41394a0bd96cbfd19f3c594ccf0f6d25908a9702c1d7a9ee16e67d45fd839 fc73eb1c7edef82c5b76e3dd86fb1116ca7a45a209d08d8bff31b61e137b1525 2e58a421237890747c29e7b77133e26f20c9db69be639c8bbd704d3ff29e91b4 da38fdbd4bb2bc134fd453f4ee7cf465027652067a9eae64022870eb148d42a4 3883d1c70eb8421914fd80711cd4479e85912e0cf917b59cedf64ec636d0a7f2 3ea7b61344464e737a6528501222af87d6a4270f8a7f679d6968ac9d01e0f045 a37414c40fdb2dd06953018b3c6ae236ef68afe555ea5f79a48d63779197ff66 45f8abb68b3c83efbb8e1fdb0489e740390a413b2e4868b04dcaa78eb912150a 1d507296b31f90bb5b03615a97abbc6af035c14c95368a3dbf90560e11305b46 c2b2203e6111cd32511a6f36dc0ce24dccc8cd904e09b311fb6bb704e321cdaa 57bcee518936ad8eff6a9a19f7026c175ff8acc890fcf32b56021fe418072c36 6761ea86b4ba3358177efb48b7b5140078630ac6cc06615246733ecef296847f, verdict recorded, PNGs deleted

CI: backend=github (Tier G workflow run 51410254297 on test/github-actions-artifacts, push-triggered on GitHub-hosted runner_label=ubuntu-24.04; the push from gh-slice.sh prepare started it, so no dispatch ROUTE_DECISION was printed); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.55.log`. Scoped goal quoted from the 0.2.54 notes tail `## Next slice` (the Withered Bracelet's wear), with the gap line "the 0.2.35 coverage row '`artifacts:withered_bracelet` - wear (450), broken model variant | not carried'". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Registry `main`'s newest version re-read 2026-12-23 with `gh`: **0.2.54** (sha256 `ca242fee…` = the delivered bytes), and no `submit/artifacts-*` PR open (the only "artifacts" matches were #3702, a CI tooling PR, and #3059, another id) -> **0.2.55 verified unused**. Delivered package at the gate: 170,709 B, sha256 `ca242fee67bcb086bf64a1b52f4ce120265bf97adbc9dd34bf387da1a7832d8b`, manifest 0.2.54 at `c666da0`/`4b21053b`.

**The artifact, from the 26.3 branch `14802e85` (MIT).** `ItemConfigs.java:1219`: `WitheredBracelet.durability = new TriggerBasedDurabilityCategory(450)`; `:1342-1352` the one-argument constructor delegates `this(maxDamage, 1)`, so `damagePerActivation` is **1**. `ModItems.java:538-556` attaches `durability(config.durability)` and an `AttackEffect(... config.durability.damagePerActivation)`; `AttackEffect.onLivingHurt` (`:48-55`) adds the wither, starts the cooldown and then `slot.hurtAndBreak(effect.itemDamage.get())` in the same chance branch. So the wear is **one point per wither application**, on the worn stack - not per swing that missed the roll. Nothing new to carry (the item, model, texture and loot table are carried since 0.2.35); the broken model variant is not carried.

**Pin surfaces.** The existing strike path in `attack_entity` (the off-hand stack, `add_effect`, `set_item_cooldown`), `LivingRef::equipment`/`set_equipment` (the proved off-hand wear write), `ItemStack::damage`/`set_damage`. No new hook.

**Design.** `runtime::WITHERED_BRACELET_MAX_DAMAGE` (450), `WITHERED_BRACELET_DAMAGE_PER_ACTIVATION` (1), `withered_bracelet_damage_after_wear` (saturating at 450) and `withered_bracelet_breaks_after_wear`. Glue: in the withered-bracelet branch of `attack_entity`, after the effect and the cooldown, the worn off-hand bracelet takes one point, or the slot is emptied at the break point. Content: `data/artifacts/horizon/item/withered_bracelet.json` gains `minecraft:max_damage` 450 and `minecraft:damage` 0.

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only: upstream hurts every equipped stack carrying the component. (2) It applies to a creative player too (the harness runs creative for this phase), where vanilla's `hurtAndBreak` skips infinite materials. (3) The two upstream values are port constants at their defaults, not `ServerConfig` fields. (4) The broken model variant is not carried.

**TDD (hosted, red first).** RED run **51388924987** (head `0aac205`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 10 designed `E0425` errors from the new `withered_bracelet_wear_matches_upstream` test (2 constants: `WITHERED_BRACELET_MAX_DAMAGE` x1, `WITHERED_BRACELET_DAMAGE_PER_ACTIVATION` x2; 2 functions: `withered_bracelet_damage_after_wear` x4, `withered_bracelet_breaks_after_wear` x3); e2e skipped by the `needs: ladder` gate. Two intermediate red runs then caught a harness defect in the new break-edge setup: **51392062074** and **51406059120** both had the ladder green (95 tests) and failed e2e at `FAIL: setup: right-click did not wear the 449 bracelet: off hand ''` - the pre-damaged bracelet's right-click equip left both hands empty (open finding below), so the setup became a direct `item replace entity @s weapon.offhand` server write. GREEN run **51410254297** (head `655fd36`): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **95 passed** (92 runtime + 3 schema), native build `EXIT:0`.

**Hosted proof.** GitHub Actions run **51410254297** success on `test/github-actions-artifacts` (push-triggered, GitHub-hosted `ubuntu-24.04`). Exact lines:
```
carried bracelet after the attack: held damage 0/450
worn: cow withered, amplifier 1, duration 169t (179 at the hit)
worn bracelet after the wither application: offhand damage 1/450, offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":449,"item":"artifacts:withered_bracelet","max_damage":450,"slot":564}'
wither application at bracelet damage 449: offhand '{"item":null,"slot":564}'
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=south,type=single,waterlogged=false] at 45 202 42` + `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the bracelet's own inversion is written in the same shape but sits after it). Twenty-four frames (`SHOT_GATE=PASS frames=24`) read-open against their parsed assertions; verdict + hashes in `ports/_shared/evidence/artifacts/shots-51410254297/visual-verdict.txt`, PNGs deleted.

**Package duty (hosted).** `PACKAGE_SIZE=171258`, `PACKAGE_SHA256=92687162d8f56bea03a4647fd78fb0d77aad03738f7b814f9b0c2868a29af9a5`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0` (`c666da0  made for`), `SDK_PIN=c666da0ce8ba97d5542e9d321d40f9df10455e29`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Final gates (all exit 0).** `check-slice.py artifacts --strict --shots` (ok: pin, ladder, both verdicts, notes, shots); `check-e2e-logs.py artifacts --strict --shots` (logs=9 ok=9 missing-exit=0 bad-exit=0 shot-problems=0); `check-skills.py --notes ports/artifacts --strict`; `check-skills.py --vision` on the report and these notes; `check-skills.py --ci` on the report and these notes; `verify-sdk-package.py artifacts` (1/1 package(s) verified).

**Coverage.**

| Family | Evidence |
|---|---|
| durability 450 carried (`minecraft:max_damage` 450 + `minecraft:damage` 0) | tested: the worn stack reads `max_damage 450`; unit `withered_bracelet_wear_matches_upstream` |
| one point of wear per wither application | tested: `worn bracelet after the wither application: offhand damage 1/450` (`durability_left 449`, slot 564); unit `withered_bracelet_wear_matches_upstream` |
| a carried bracelet is untouched | tested: `carried bracelet after the attack: held damage 0/450` |
| breakage at 450 | tested: the application at damage 449 leaves the off hand `{"item":null,"slot":564}`; unit `withered_bracelet_breaks_after_wear(449, 1)` |
| the disabled control (no wither, no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant | not carried (no wear-state model surface) |

**Open finding (recorded).** Right-clicking an `artifacts:withered_bracelet[minecraft:damage=449]` stack into an empty off hand left **both** hands empty in runs 51392062074 and 51406059120: the use reply was `{"block":null,"block_before":null,"changed":false,"inventory_change":{},"ok":true,"screen":"playing"}` and the next state read `held:null, offhand:null`. The port's `use_item` clears the main hand before writing the off hand and does not restore the stack if the second write is refused, so a refused off-hand write loses it. A fresh bracelet equips fine earlier in the same leg, and a 599-damaged Crystal Heart equipped fine at this pin in run 51344699259, so the cause is undetermined (not the 40-tick item cooldown: 112 game ticks had elapsed). Re-check on the next touch of the equip path.

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the values are constants at their defaults; the broken model variant is not carried; the equip-path finding above.

## Next slice

- **Family:** the Lucky Scarf's wear - upstream's `DurabilityCategory(256)` worn by `damageOnOreMined` (1 per ore mined), the same `AttackEffect`-style trigger for a block break. The gap line is the 0.2.36 coverage row "`artifacts:lucky_scarf` - wear (256, 1 per ore mined), broken model variant | not carried".
- **Why it fits the tier:** the scarf's fortune is already proved in game (0.2.36, 12/12 flint at held fortune 2), a block break with a known ore is a deterministic action, and the off-hand wear write is now proved eight times (0.2.48-0.2.55). One pure damage rule, one write, no new hook.
- **In-game assertion:** wear the Lucky Scarf, mine an ore block (e.g. `minecraft:coal_ore`) with a pickaxe: `ctl inventory` offhand reads `damage` 1/256; a carried scarf is untouched; at damage 255 the next ore mined empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.56 - Lucky Scarf: the wear, breaking at 256 (luckyscarfwear, 2026-12-24)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 25 frame(s), sha256 17ec04127cf1fbd9cea46f8af5c8f6656b6857f0169da6d17380c0c885258f55 3d229af71ea600376d43e9853c8dfc8f367d2800e4193f67326cf50daf9e56ad bfad5d121680e8be6611a1875c4e44eecba8efc72bc33fad5a77ff921a439908 d577f407be261cf178112cae1135cd12779d4432e6a2af97536a469d35fc02bd e748afe10a062ac0365581ec95970d21b2990946f1fbbb190c7cc6e224acadeb 9293992031d5c8cf83b2e63d7020144cbc4f05dddc8a3b8ac4716bcf0d4894d6 de17773b2103a8ab81b081aab302b862f7ef30921c97f9648ea9c703cbe46407 f590d1b2b031402ae5b71435e253eda6f3d533404eb7353282e6abc0d9a83f9f e173cde0d3045363b5640f00eacfb3d30865c778efdb50c6a286d528a4b8bdaf 1cf8ec509de3f54cb2d962d8841b5ab4b8c4076c65c61c747a799d8495b6ebcd 81616d88818b1b290ffd66c5d40c2b981c0af39ce8d0a6996324da7fcc3994cd a61af119a7660117b25eba13c5e50ff89892c60097853de143b9c7e43c54412b 2e4ca30fdea2f79a68b6ba3b34628e5d3c10d84821eacaad94d8e1fbc98f7474 ebd1bbdadb630d97336679d69ad896b28ffd710531c378959c0f472eb06eb9c8 41ba3e69dcbfb5599258863cbf9cd37d09a7c9c59b7b3189094861f756defce1 28084964d5cd14c33ff8477948ab852c89f66fe5dc7b66f615d13100a65052b1 bdc2fabf7aa8bc30adf39d8039b20e27dc4e2db71d9de139ec81b40ea2da6956 c93da636393457f31c34f6709322de1c7dcb6793589d1540ae7686a65c8fe332 dc5269a9d6d340768951a8695377d5c28ad60cd522ed25e6b304ab4c6b172b88 48243cb274e7e26c1239497115efb955accff852a88ad785e07a2a96f7ae7b4b 1ea7f86012758f4bb54464ca99475db47a2028a4fbcb3b36e9330eb681307359 338902bce3e5cd14ed70e9e77f27d4fc6deb366da9c64b30c247267fa6a21df5 45cd02eac510acc8b1754b22eeeacc194c10c3bf52b18e227bcbf3461a31bcec c8fc3142cbb2eb30253607a916b65b00cd023410802c145825761d8f88aac9d3 313a773d6a63a902ba1210bcc9aa0059322a90a0095fb97855edb38f4093d5dd, verdict recorded, PNGs deleted

CI: backend=github (Tier G workflow run 51448406848 on test/github-actions-artifacts; push-triggered on GitHub-hosted runner_label=ubuntu-24.04 by gh-slice.sh prepare, so no dispatch ROUTE_DECISION was printed); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.56.log`. Scoped goal quoted verbatim from the 0.2.55 notes tail `## Next slice` (the Lucky Scarf's wear), with the gap line "the 0.2.36 coverage row '`artifacts:lucky_scarf` - wear (256, 1 per ore mined), broken model variant | not carried'". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Registry `main`'s newest version re-read 2026-12-23 with `gh`: **0.2.55** (sha256 `92687162…`), and no `submit/artifacts-*` PR open (the only "artifacts" matches were #3702, a CI tooling PR, and #3059, another id) -> **0.2.56 verified unused**. The manifest was already at `c666da0`/`4b21053b` (0.2.55's re-cut), so no re-cut was needed; 0.2.55 -> 0.2.56 was the one bump, justified by landed product.

**The artifact, from the 26.3 branch `14802e85` (MIT).** `ItemConfigs.java:653-674`: `LuckyScarf.durability` is a `DurabilityCategory(256)` (:672) whose `damagePerOreMined` defaults to 1 (:667). `ModItems.java:217-224` attaches `damageOnOreMined(config.durability.damagePerOreMined)`, which `ArtifactProperties.java:195` makes a `DamageOnBlockMined(itemDamage, Optional.of(ModTags.ORES))`; `ModTags.java:33` is the `c:ores` convention tag. `DamageOnBlockMined.onBlockBroken` (:37-42) filters the component's tag against the broken state and calls `slot.hurtAndBreak(itemDamage)` on every equipped stack carrying it. The NeoForge listener is `BreakBlockEvent` (`ArtifactHooksNeoForge.java:107-111` -> `ArtifactHooks.java:218-221`).

**Pin surfaces.** `Hooks::break_block` (NeoForge's `BreakBlockEvent`; `host: &mut dyn ServerHost`, `BreakBlockEvent { pos, state, exp_to_drop, cancelled }`), `Host::block_in_tag` (`c666da0` `horizon-mod-vocab/src/host/tags.rs:21`), `Players::acting_player` (`host/players.rs:26`), `LivingRef::equipment`/`set_equipment`, `ItemStack::damage`/`set_damage`, `BlockState::block` (`block/block_state.rs:13-17`). No new hook.

**Design.** `runtime::LUCKY_SCARF_MAX_DAMAGE` (256), `LUCKY_SCARF_DAMAGE_PER_ORE_MINED` (1), `lucky_scarf_damage_after_wear` (saturating at 256) and `lucky_scarf_breaks_after_wear`. Glue: `Hooks::break_block` reads the acting player's off-hand stack; when the item is the scarf, `lucky_scarf_enabled` is set and the broken block state is in `c:ores`, it wears the worn stack by one point, or empties the slot at the break point (never a spent 256/256 scarf). Content: `data/artifacts/horizon/item/lucky_scarf.json` gains `minecraft:max_damage` 256 and `minecraft:damage` 0.

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only: upstream hurts every equipped stack carrying the component. (2) It applies to a creative player too, where vanilla's `hurtAndBreak` skips infinite materials. (3) The two upstream values are port constants at their defaults, not `ServerConfig` fields. (4) The broken model variant is not carried (no wear-state model surface).

**TDD (hosted, red first).** RED run **51430227799** (head `c2f542d`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 10 designed `E0425` errors from the new `lucky_scarf_wear_matches_upstream` test (`LUCKY_SCARF_MAX_DAMAGE` x1, `LUCKY_SCARF_DAMAGE_PER_ORE_MINED` x2, `lucky_scarf_damage_after_wear` x4, `lucky_scarf_breaks_after_wear` x3); e2e skipped by the `needs: ladder` gate. Intermediates, recorded honestly: **51432053707** (ladder green 95 tests; e2e failed because the new phase left the player in creative, so a later Warp Drive `/damage` was refused "Target is invulnerable" - fixed by following the harness's mode-save/restore convention); **51438503067** (ladder green; e2e failed at `FAIL: carried: the pearl's damage type hurts: expected health 15, got 17` - natural regeneration during that phase's 22-tick wait, proved by the diagnostic echo `food 20 saturation 6.0`; fixed by switching `gamerule natural_health_regeneration` off around that phase's exact reads and restoring it, with a context echo; the scarf phase itself was already green in both). GREEN run **51448406848** (head `9338432`): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **96 passed** (95 before + 1 new test), native build `EXIT:0`.

**Hosted proof.** GitHub Actions run **51448406848** success on `test/github-actions-artifacts` (push-triggered, GitHub-hosted `ubuntu-24.04`). Exact lines:
```
== Lucky Scarf: mining an ore wears the worn scarf 1/256 ==
carried scarf, coal ore: block now minecraft:air
carried scarf after the ore: damage 0 -> 0/256
worn: artifacts:lucky_scarf
worn scarf, stone: block now minecraft:air
worn scarf after stone: offhand damage 0/256 (stone is not an ore)
worn scarf, coal ore: block now minecraft:air
worn scarf after the ore: offhand damage 1/256, offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":255,"item":"artifacts:lucky_scarf","max_damage":256,"slot":564}'
screenshot: lucky-scarf-wear.png (the wearer beside the ore)
scarf at 255, coal ore: block now minecraft:air
ore at scarf damage 255: offhand '{"item":null,"slot":564}'
```
Default `PASS` + `EXIT:0` (line 1268, `EXIT:0` at 1269). Inverted SELFTEST `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:trapped_chest[facing=east,type=single,waterlogged=false] at 42	202	44` + `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the scarf's own inversion `selftest: the lucky scarf wear is asserted absent (selftest, must fail)` is written in the same shape after it). Twenty-five frames (`SHOT_GATE=PASS frames=25`, `screenshot-gate.log`: "screenshot gate: 25 PNG frame(s) captured in the default e2e leg") read-open against their parsed assertions; verdict + hashes in `ports/_shared/evidence/artifacts/shots-51448406848/visual-verdict.txt`, PNGs deleted.

**Package duty (hosted).** `PACKAGE_SIZE=172439`, `PACKAGE_SHA256=3d08ccbee6d7f4a8017048226d922b0554df344cc011d1218119f3bc4d577df2`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0` (`artifacts 0.2.56 (native-mod, format native-1/c666da0ce8…/4b21053b…, for 26.3)`), `FITS_EXIT=0` (`c666da0  made for`), `SDK_PIN=c666da0ce8ba97d5542e9d321d40f9df10455e29`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Final gates (all exit 0).** `check-slice.py artifacts --strict --shots`; `check-e2e-logs.py artifacts --strict --shots`; `check-skills.py --notes ports/artifacts --strict`; `check-skills.py --vision` on the report and these notes; `check-skills.py --ci` on the report and these notes; `verify-sdk-package.py artifacts`.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 256 carried (`minecraft:max_damage` 256 + `minecraft:damage` 0) | tested: the off-hand stack reads `max_damage 256`; unit `lucky_scarf_wear_matches_upstream` |
| one point of wear per ore mined (`#c:ores`) | tested: `worn scarf after the ore: offhand damage 1/256` (`durability_left 255`, slot 564); unit `lucky_scarf_wear_matches_upstream` |
| a carried scarf is untouched | tested: `carried scarf after the ore: damage 0 -> 0/256` |
| a non-ore block wears nothing (the differential) | tested: `worn scarf after stone: offhand damage 0/256 (stone is not an ore)` |
| breakage at 256 | tested: `ore at scarf damage 255: offhand '{"item":null,"slot":564}'`; unit `lucky_scarf_breaks_after_wear(255, 1)` |
| the disabled control (no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant | not carried (no wear-state model surface) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the values are constants at their defaults; the broken model variant is not carried. Harness fix carried with this slice: the Warp Drive pearl-damage phase now pins `natural_health_regeneration` off for its exact health reads (its own latent flake, measured here) and echoes its context.

## Next slice

- **Family:** the Pickaxe Heater's wear - upstream's `DurabilityCategory(256)` worn by `damageOnOreMined` (1 per ore mined), the same `DamageOnBlockMined` trigger this slice just proved in `break_block` (`ItemConfigs.java:755-768`, `ModItems.java:456`). The gap line is the 0.2.29 coverage row "`artifacts:pickaxe_heater` - smelting experience, wear (256, 1 per ore mined), broken model variant | not carried".
- **Why it fits the tier:** the smelting half is already proved in game (0.2.29), the ore break is now a proved deterministic action, and the off-hand wear write is proved nine times (0.2.48-0.2.56). One pure damage rule, one write, no new hook.
- **In-game assertion:** wear the Pickaxe Heater, mine an ore (e.g. `minecraft:iron_ore`) with a pickaxe: `ctl inventory` offhand reads `damage` 1/256 while the drop is the smelted `minecraft:iron_ingot`; a carried heater is untouched; at damage 255 the next ore empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.57 - Pickaxe Heater: the ore wear, breaking at 256 (pickaxeheaterwear, 2026-12-24; re-cut at ee172b7 as 0.2.58)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 26 frame(s), sha256 b6807e795d9c854aecd9b748c1ad5a0b071ca58756fa0ac324df29af6221d548 98c0074d85028d2a43083da0231bb2b03b3d06fec7c087a92d2ec4a1bddb9f21 f0d7c57969487d2d355e8329f4455a033b8ebe2c740be44f451328b03f38cbb5 bb44031087d9cd7c398259cc156f4275fe38cf29353dd7f5af7b5118c8839f71 4263a3c8dc91d46f96d5448f2e1f7b5fc7c4bc460505451be0599d955afe169d 15f3d18186eaa7f95941673b6f5255a46ec8a20a08f920b077261ca6a2b9f246 969f8f05d4da5b7c4b7de6dadc4ad97e9dfae77ead550ca63c44c6a621dfb4bd d10804c4ac740218455e95da1a471434654366cab4fde110b926ae83381bb9ab 8170ade30d8b003a08b9615a95952c0d2de7e60a2cb32c68a2396107c4a51a40 752ab64bb87b1826632ac87a071f65bffc27488a1dc9d85a3cddc74d46fe6616 04092ca6e21220d3a402606d0ff87c7e42f4cd789ba71eadd0ac9da328deaae4 b4935554454e0a7bf7fa647fe358c8b1de462e8227fb5a4b4b88e11427f0a7fd aea87987efbd655ed9c3a3d91d097d6719d563b43eae157ef1620bc9f398905c 0b98b02443a194cd8cfac9efc7da9a3c0ca89f8bcaea2c5ea83b9718ceca7fce 407b99bf97998a4dd6d3da03bbc969a9c5b350457a308a87502b20a7507cafbc e56611c93c986d2368a29f98b35d63dcee85c8143e1dba363858ed7b7c8a49b2 e0573577e07c847a99dfeefdae7d81b8d591e9652ed237832dd3e62adbccdc6f 1b0b91523c3404c616ac35e8792ffa351dc4d9d01a1abc7dfdfcf2ada3fe02d5 2e8046ca041691c15cd3b07fdb4ad35c715c36f627a20944cee383514862e5c7 43dfb56150fa4050f5551bff93f84f1e95c06f78bafa87ab5bf1647fd8273cfe a22a03b8e442bd187f4b77684263245af2c64f3f8b97579ee48a9a0eccfafe8a 943e718847b05596664b122433cad6d1118735467ffeae41f95c11edf67ccb6a 012032840bad2051e9ccbabf12e6168ba9d98dba9d91e077deb76bab2e3dd786 35e934e71b8b1b9bb31d2796b671b1a2e9aa0a17388cfd585eb6ff5ee01a2787 4a461a574935661265e06a7cb03f9a82998248961eae7ef26724e5390fdb8b90 9c234404ec4c5877db86fc172b3c0203c1f50db15326a257274398837d11e1af, verdict recorded, PNGs deleted

CI: backend=github (push-triggered workflow run 51621165147 on test/github-actions-artifacts, GitHub-hosted runner_label=ubuntu-24.04, pin ee172b7); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.57.log`. Scoped goal quoted verbatim from the 0.2.56 notes tail `## Next slice` (the Pickaxe Heater's wear), with the gap line "the 0.2.29 coverage row '`artifacts:pickaxe_heater` - smelting experience, wear (256, 1 per ore mined), broken model variant | not carried'". `licence-gate.py artifacts` exit 0 ("artifacts: MIT  status=ported -> dispatchable"); `dispatch-gate.py artifacts` exit 0 ("artifacts: registry -> OURS on main (status=ported): publish an Update, never an Add"); `precheck-mod.py artifacts` exit 3 ("already ported - not a new dispatch"; continuation slice). Registry `main`'s newest version re-read 2026-12-24 with `gh`: **0.2.56**, and no `submit/artifacts-*` PR open (only #3702 and #3059, other ids) -> **0.2.57 verified unused**. Mid-slice the campaign repin adopted Horizon `ee172b7b26ebc080a62d0914363e5e3c4de68c84` + mixins `4b21053b` + launcher 0.2.123 (game **26.4.1**); the port was re-cut with `ports/tools/repin-port.sh artifacts --bump patch --apply` (0.2.57 -> 0.2.58, game 26.4.1, `.horizon/sdk/` staged from `ports/_shared/sdk/ee172b7/`), `Cargo.toml` bumped to 0.2.58 and `tools/e2e.sh`'s defaults re-pointed to `horizon-ee172b7`/`26.4.1`. The 0.2.57 bytes (c666da0, 172,833 B, sha256 `9c689946…`) were hosted green at c666da0 (run 51475442398, `SHOT_GATE=PASS frames=26`); the delivered bytes are the 0.2.58 re-cut at ee172b7.

**The artifact, from the 26.3 branch `14802e85` (MIT).** `ItemConfigs.java:746-768`: `PickaxeHeater.durability` is a `DurabilityCategory(256)` (:757) whose `damagePerOreMined` defaults to 1 (:760-763). `ModItems.java:532-537` attaches `damageOnOreMined(config.durability.damagePerOreMined)` beside the `AUTO_SMELT` component; `ArtifactProperties.java:195` makes it a `DamageOnBlockMined(itemDamage, ModTags.ORES)` (`ModTags.java:33` is `c:ores`); `DamageOnBlockMined.onBlockBroken` (:37-42) filters the component's tag against the broken state and calls `slot.hurtAndBreak(itemDamage)` on every equipped stack carrying it. The NeoForge listener is `BreakBlockEvent` (`ArtifactHooksNeoForge.java:107-111` -> `ArtifactHooks.java:218-221`).

**Pin surfaces (re-derived at ee172b7).** `Hooks::break_block` (`BreakBlockEvent { pos, state, exp_to_drop, cancelled }`), `Host::block_in_tag` (`c:ores`), `Players::acting_player`, `LivingRef::equipment`/`set_equipment`, `ItemStack::damage`/`set_damage`. No new hook.

**Design.** The pure wear rule already existed in `runtime.rs` from the 0.2.29 slice: `PICKAXE_HEATER_MAX_DAMAGE` (256), `PICKAXE_HEATER_DAMAGE_PER_ORE_MINED` (1), `pickaxe_heater_damage_after_wear` (saturating at 256) and `pickaxe_heater_breaks_after_wear`, plus the unit test `pickaxe_heater_wear_matches_upstream`. The glue extends `Hooks::break_block` (which the Lucky Scarf wear slice added): when the acting player's off-hand stack is the Pickaxe Heater, `pickaxe_heater_enabled` is set and the broken block state is in `c:ores`, it wears the worn stack by one point or empties the slot at the break point (never a spent 256/256 heater). The item content already carried `minecraft:max_damage` 256 and `minecraft:damage` 0 since 0.2.29.

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only: upstream hurts every equipped stack carrying the component. (2) It applies to a creative player too, where vanilla's `hurtAndBreak` skips infinite materials. (3) The two upstream values are port constants at their defaults, not `ServerConfig` fields. (4) The broken model variant is not carried (no wear-state model surface). (5) Smelting experience stays not carried (`block_drops` has no level random).

**TDD (hosted, red first).** RED run **51471831381** (head before the fix): fmt `EXIT:0`; unit `EXIT:101` with exactly the 10 designed `E0425` errors from the new `pickaxe_heater_wear_matches_upstream` test (`PICKAXE_HEATER_MAX_DAMAGE` x1, `PICKAXE_HEATER_DAMAGE_PER_ORE_MINED` x2, `pickaxe_heater_damage_after_wear` x4, `pickaxe_heater_breaks_after_wear` x3); e2e skipped by the `needs: ladder` gate (`E2E_SKIPPED ladder=failure`). Intermediates, recorded honestly: **51472417206** (ladder green 97 tests; e2e failed at `FAIL: the carried heater smelted the ore (raw 0, ingot 0)` - the carried heater phase read the raw/ingot counts before the drop reached the inventory; fixed by standing on the drop and reading after 25 ticks); **51602414445** (first ee172b7 run: ladder green 97 tests, e2e failed at `FAIL: setup: the first counted hit did not land (health 0.0, want 19)` - a prior golem `/damage` knockback drift left the player off the 9x9 sky platform and the Shock phase teleport caused a fall death; fixed by teleporting the player back to `0.5 201 0.5` before each Flame/Thorn golem hit and adding an alive assertion before the Shock control hit); **51611370117** (ladder green; e2e failed at `the player is dead; use: respawn` in the Warp Drive cooldown phase - the lit campfire left by the cooking leg at `0 201 3` was where the pearl teleport landed the player, and the 210-tick cooldown wait burned them to death; fixed by clearing the campfire after the cooking leg). GREEN run **51621165147** (head `f157e1d`, ee172b7): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, **97 passed** (94 runtime + 3 schema tests), package build x2 byte-identical, native build `EXIT:0`.

**Hosted proof.** GitHub Actions run **51621165147** success on `test/github-actions-artifacts` (push-triggered, GitHub-hosted `ubuntu-24.04`), pin `ee172b7b26ebc080a62d0914363e5e3c4de68c84`, game 26.4.1. Exact lines:
```
carried heater, iron ore: block now minecraft:air
carried heater after the ore: damage 0 -> 0/256
carried heater leg: raw_iron 1, iron_ingot 0 (no smelting while carried)
worn: artifacts:pickaxe_heater
worn heater, stone: block now minecraft:air
worn heater after stone: offhand damage 0/256 (stone is not an ore)
worn heater, iron ore: block now minecraft:air
worn heater after the ore: offhand damage 1/256, offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":255,"item":"artifacts:pickaxe_heater","max_damage":256,"slot":564}'
worn heater leg: raw_iron 0, iron_ingot 1 (the ore's drop was smelted)
screenshot: pickaxe-heater-wear.png (the wearer beside the ore)
heater at 255, iron ore: block now minecraft:air
ore at heater damage 255: offhand '{"item":null,"slot":564}'
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=east,type=single,waterlogged=false] at 42	202	44` + `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the heater phase carries its own `selftest: the pickaxe heater wear is asserted absent (selftest, must fail)` inversion in the same shape after it). Twenty-six frames (`SHOT_GATE=PASS frames=26`, `screenshot-gate.log`: "screenshot gate: 26 PNG frame(s) captured in the default e2e leg") read-open against their parsed assertions; verdict + hashes in `ports/_shared/evidence/artifacts/shots-51621165147/visual-verdict.txt`, PNGs deleted.

**Package duty (hosted).** `PACKAGE_SIZE=172839`, `PACKAGE_SHA256=877e4cbcf2a6afa6776d8968eb773411e9c509fcb00363e9a726df0e31e089a1`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0` (`artifacts 0.2.58 (native-mod, format native-1/ee172b7b26…/4b21053b…, for 26.4.1)`), `FITS_EXIT=0` (`ee172b7  made for`), `SDK_PIN=ee172b7b26ebc080a62d0914363e5e3c4de68c84`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Final gates (all exit 0).** `check-slice.py artifacts --strict --shots`; `check-e2e-logs.py artifacts --strict --shots`; `check-skills.py --notes ports/artifacts --strict`; `check-skills.py --vision` on the report and these notes; `check-skills.py --ci` on the report and these notes; `verify-sdk-package.py artifacts`.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 256 carried (`minecraft:max_damage` 256 + `minecraft:damage` 0) | tested: the off-hand stack reads `max_damage 256`; unit `pickaxe_heater_wear_matches_upstream` |
| one point of wear per ore mined (`#c:ores`) | tested: `worn heater after the ore: offhand damage 1/256` (`durability_left 255`, slot 564); unit `pickaxe_heater_wear_matches_upstream` |
| a carried heater is untouched | tested: `carried heater after the ore: damage 0 -> 0/256` |
| a non-ore block wears nothing (the differential) | tested: `worn heater after stone: offhand damage 0/256 (stone is not an ore)` |
| breakage at 256 | tested: `ore at heater damage 255: offhand '{"item":null,"slot":564}'`; unit `pickaxe_heater_breaks_after_wear(255, 1)` |
| the smelting half alongside the wear | tested: `worn heater leg: raw_iron 0, iron_ingot 1 (the ore's drop was smelted)` |
| the disabled control (no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant | not carried (no wear-state model surface) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the values are constants at their defaults; the broken model variant is not carried; smelting experience is not carried. Harness fixes carried with this slice: the carried-heater phase now stands on the drop before reading the smelted drop; the Flame/Thorn golem-hit phases teleport the player back to `0.5 201 0.5` before each hit (26.4.1 knockback drift) and the Shock control hit asserts the player is alive on the platform first; the cooking leg clears its lit campfire at `0 201 3` (a 26.4.1 Warp Drive pearl teleport landed the player on it and the 210-tick cooldown wait burned to death).

## Next slice

- **Family:** the Rooted Boots' wear - upstream's `DurabilityCategory(400)` worn by `damagePerFoodPoint` (1 per food point replenished; `ModItems.java:637-649`, `ItemConfigs.java:796-812`, `ReplenishHungerOnGrass.Ticker.wornTick` calls `slot.hurtAndBreak(itemDamage)`). The gap line is the 0.2.30 coverage row "`artifacts:rooted_boots` - eat sound, post-eating plant growth, wear (400, 1 per point), broken model variant | not carried".
- **Why it fits the tier:** the replenish half is already proved in game (0.2.30, food 11 -> 16 on grass), the grass-block tick is a deterministic action, and the off-hand wear write is proved ten times (0.2.48-0.2.57). One pure damage rule, one write in the existing `player_tick_post` boots branch, no new hook.
- **In-game assertion:** wear the Rooted Boots, drain food to 13 and stand on a grass block for one 1 s interval (the harness pins `hunger_replenishing_duration = 1`): `ctl inventory` offhand reads `damage` 1/400 and the food rose; a carried pair is untouched; a stone floor wears nothing; at damage 399 the next replenish empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.59 - Rooted Boots: one point of wear per replenished food point (rootedbootswear, 2026-12-24)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 27 frame(s), sha256 bf0a9bcc9d5b49da195b24c28b13bf74b6a975fc55f15080d07c14dc21a4eb67 2f5ba5a87e71560f94cce9c4cf393944d38a73390dcdcd44404d9d83a8971f17 e0efde3f821fe2c48cb4d08bba42dab196934aa0b7db4831008eb9850b5353b0 a1848e8bc4a833e4732cdfc3333484f993f07ee49611e30ee408621af67b5f4a 1e6faa0214150963c2c0b160bb2bb53ca21362af219d4013655bb0e212edd420 68fb412a88c67e0b3a57c7217b8465aecd1fc922c9c25de9ac06180d9c8c90a4 637730c8a10202ad8a400750698859a50afe709728f0d9763d3fc5fc64089b33 e5fd2c0f31bb860d18e20d94ef083c7cc65fff678ad345f1caf309a0b775cbb5 0ede42a8d9e7c9aab6b9e023c304c683aecad4bdc2f6b48996bf6236b9da9d5a 908064695653477e1c25053893d43f8f5a4fa261cd1bac11f29dd4cc03ea2793 339a36166133557abb25f9632264fd2d3ac20532c889e2749cfd376d8c3dfeb1 b4903bca0af7f7b2cea76bfc35426e5e6233c40ff4b74ec1c9705f243c735ced eb305174bfe52ee9142659d7fa014d6f802b871090ef183f027f70adedec6ffe 3a5abdfc57ae7981c4ad83aa4d429f7fcf4b3e01e35162a1cc74fd782c9f8216 de38e70bcbdc01ba2a1c0a92f4070d531619327441a45a36ad352f2a5234f2d5 2ef0e8802ffdb4a50521c23baaacc43e77745ad305a8f4bab87a48296554dfd5 f67665d1db1ccba9514bdfff6dba6903d403e12deb6c2913acc328216107e1d5 d7e478f177598fc06b22d69200def58b813e01180fd4aa6e3e2e19471db4b8c4 26e95cc8ef7269c9d5071b455b55accc8176ae0de8f26f4629e77b73a9fb233b e03c81135ea6bbe4856ea3727978e35784c718d04c1cec61e8cbf46e5670417c f5802928755f0f397abd0dd77580639080097b36c6ac9a3f8d7dd77f51df3613 e63238ca141c0e66d26367c3afac756585f3118e4ec5bc0593c4a56215188113 fd8dae2d58de58cb577fde4535c1326075d69a59b4917d5097c146b1b01b77bf 813016eea3a0593c4c8d5b265db0fc956d1ab29c75cdde7901e1f758e5d3be13 9a84b4a61981c4ca3c637f16c1e8395c0b45b8387f5d54060d2624f75f6f082e 7b6c488ad31ceb20d41ad8d190c901cdeaebd8ef9f7885e407e9a8f579575d0b 1651a08b51836e450570246a0120eaaee4f3da7b83838e700c218c4a6b4813f3, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; push-triggered workflow run 51669314001 on test/github-actions-artifacts); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.59.log`. Scoped goal quoted verbatim from the 0.2.58 notes tail `## Next slice` (the Rooted Boots' wear), with the gap line "the 0.2.30 coverage row '`artifacts:rooted_boots` - eat sound, post-eating plant growth, wear (400, 1 per point), broken model variant | not carried'". `licence-gate.py artifacts` exit 0 (`MIT status=ported -> dispatchable`); `dispatch-gate.py artifacts` exit 0 (`registry -> OURS on main: publish an Update, never an Add`); `precheck-mod.py artifacts` exit 3 (continuation slice). Registry `main` head re-read 2026-12-24 with `gh`: **0.2.58** (sha256 `877e4cbcf2a6afa6776d8968eb773411e9c509fcb00363e9a726df0e31e089a1`, matching the delivered package), no open `submit/artifacts-*` PR -> **0.2.59 verified unused**. The manifest was already at `ee172b7`/game 26.4.1, so no re-cut was needed; 0.2.58 -> 0.2.59 was the one bump, justified by landed product.

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT).** `ItemConfigs.java:796-825`: `RootedBoots.durability` is a `DurabilityCategory(20 * 20 = 400)` (:822-824) whose `damagePerFoodPoint` defaults to 1 (:818-820). `ModItems.java:636-649` passes it to `ReplenishHungerOnGrass`; `ReplenishHungerOnGrass.java:45-61` `Ticker.wornTick` calls `player.getFoodData().eat(1, 0.5F)`, `PostEatingEffect.applyEffects`, `PlaySoundAtPlayerPacket.sendSound` and `slot.hurtAndBreak(ability.itemDamage.get())` on the interval (`tickCount % (max(1, duration) * 20) == 0`) while on `#artifacts:rooted_boots_grass`. One point of wear per replenished food point, max 400, break at 400.

**Pin surfaces (ee172b7).** The existing `Hooks::player_tick_post` boots branch, `LivingRef::equipment`/`set_equipment`, `ItemStack::damage`/`set_damage`. No new hook.

**Design.** `runtime::ROOTED_BOOTS_MAX_DAMAGE` (400), `ROOTED_BOOTS_DAMAGE_PER_FOOD_POINT` (1), `rooted_boots_damage_after_wear` (saturating at 400), `rooted_boots_breaks_after_wear`, plus unit `rooted_boots_wear_matches_upstream`. Glue: `apply_rooted_boots` takes `ids: &Ids` and after `set_food_level`/`set_saturation` reads the worn off-hand stack; when it is the boots, it wears one point or empties the slot at the break point (never a spent 400/400 pair). `data/artifacts/horizon/item/rooted_boots.json` gains `minecraft:max_damage` 400 and `minecraft:damage` 0.

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only, not per equipped stack as upstream iterates them. (2) It applies in creative too, where vanilla's `hurtAndBreak` skips infinite materials. (3) The two upstream values are port constants at their defaults, not `ServerConfig` fields. (4) The broken model variant, eat sound and post-eating plant growth are not carried.

**TDD (hosted, red first).** RED run **51667449159** (head `1fbda3e`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 10 designed `E0425` errors from `rooted_boots_wear_matches_upstream` (`ROOTED_BOOTS_MAX_DAMAGE` x1, `ROOTED_BOOTS_DAMAGE_PER_FOOD_POINT` x1, `rooted_boots_damage_after_wear` x4, `rooted_boots_breaks_after_wear` x3); e2e skipped by `needs: ladder` (`E2E_SKIPPED ladder=failure`). Intermediate **51668308642**: fmt `EXIT:1` (rustfmt wanted `current.saturating_add(wear).min(ROOTED_BOOTS_MAX_DAMAGE)` on one line; formatting-only fix). GREEN run **51669314001** (head `13a52d7`): fmt `EXIT:0`, clippy `EXIT:0` **0 warnings**, **98 passed** (97 + 1 new test), native build `EXIT:0`, `CHECK_EXIT=0`, `FITS_EXIT=0`, two package builds byte-identical.

**Hosted proof.** GitHub Actions run **51669314001** success on `test/github-actions-artifacts` (push-triggered, GitHub-hosted `ubuntu-24.04`), pin `ee172b7`, game 26.4.1. Exact lines:
```
== Rooted Boots: each replenished food point wears the worn boots 1/400 ==
carried boots after the replenish: damage 0 -> 0/400
worn: artifacts:rooted_boots
worn boots after one replenish: offhand damage 1/400, food 7 -> 8
worn boots: offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":399,"item":"artifacts:rooted_boots","max_damage":400,"slot":564}'
screenshot: rooted-boots-wear.png (the worn boots at damage 1/400 on grass)
stone floor: food 6 -> 6, offhand damage still 1/400 (no replenish, no wear)
boots at 399 on grass: offhand '{"item":null,"slot":564}', food 2 -> 3
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=east,type=single,waterlogged=false] at 42	202	45` + `EXIT:1` (the run exits at the first inversion, as every SELFTEST run does; the boots' own `selftest: the rooted boots wear is asserted absent (selftest, must fail)` inversion is written in the same shape after it). Twenty-seven frames (`SHOT_GATE=PASS frames=27`, `screenshot-gate.log`: "screenshot gate: 27 PNG frame(s) captured in the default e2e leg") read-open against their parsed assertions; verdict + hashes in `ports/_shared/evidence/artifacts/shots-51669314001/visual-verdict.txt`, PNGs deleted; 79 residual PNGs from earlier artifacts runs swept to `ports/_shared/evidence/artifacts/shots-swept-hashes.txt` and deleted.

**Package duty (hosted).** `PACKAGE_SIZE=173555`, `PACKAGE_SHA256=1f6c1028d43d1b77efbaadda661ea9fbfe2c01347ecf3ad74c091524d4d325a0`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0` (`artifacts 0.2.59 (native-mod, format native-1/ee172b7b26…/4b21053b…, for 26.4.1)`), `FITS_EXIT=0` (`ee172b7  made for`), `SDK_PIN=ee172b7b26ebc080a62d0914363e5e3c4de68c84`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Publish + Cloudflare release validation.** `publish.py artifacts 0.2.59` -> PR **3960** (`https://github.com/horizon-rust/horizon-mods/pull/3960`), title `Update artifacts 0.2.59`, entry versions `['0.2.59', '0.2.58', ...]`, asset 173,555 B sha256 `1f6c1028d43d1b77efbaadda661ea9fbfe2c01347ecf3ad74c091524d4d325a0`. `ports/tools/cf-slice.sh validate-release artifacts 0.2.59`:
`ROUTE_DECISION backend=cloudflare kind=release_validation_result mod=artifacts version=0.2.59 build=91264137-42dd-4b76-a875-b4f16f7b9777 trigger=push_event outcome=success version_id=c5c9cca1-3451-4275-986a-c6cb78bea636 sha256=1f6c1028d43d1b77efbaadda661ea9fbfe2c01347ecf3ad74c091524d4d325a0 size=173555`
`BUILD_UUID=91264137-42dd-4b76-a875-b4f16f7b9777`
`VERSION_ID=c5c9cca1-3451-4275-986a-c6cb78bea636`
`LIVE_VALIDATION=PASS mod=artifacts version=0.2.59 sha256=1f6c1028d43d1b77efbaadda661ea9fbfe2c01347ecf3ad74c091524d4d325a0 size_bytes=173555`
`EXIT:0`

**Final gates (all exit 0).** `check-slice.py artifacts --strict --shots`; `check-e2e-logs.py artifacts --strict --shots`; `check-skills.py --notes ports/artifacts --strict`; `check-skills.py --vision` on the report and these notes; `check-skills.py --ci` on the report and these notes; `check-skills.py --cf` on the report and these notes; `verify-sdk-package.py artifacts`.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 400 carried (`minecraft:max_damage` 400 + `minecraft:damage` 0) | tested: the off-hand stack reads `max_damage 400`; unit `rooted_boots_wear_matches_upstream` |
| one point of wear per replenished food point on `#artifacts:rooted_boots_grass` | tested: `worn boots after one replenish: offhand damage 1/400, food 7 -> 8` (`durability_left 399`, slot 564); unit `rooted_boots_wear_matches_upstream` |
| a carried pair is untouched | tested: `carried boots after the replenish: damage 0 -> 0/400` |
| a stone floor wears nothing (the differential) | tested: `stone floor: food 6 -> 6, offhand damage still 1/400 (no replenish, no wear)` |
| breakage at 400 | tested: `boots at 399 on grass: offhand '{"item":null,"slot":564}', food 2 -> 3`; unit `rooted_boots_breaks_after_wear(399, 1)` |
| the disabled control (no replenish, no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the eat sound, post-eating plant growth and broken model variant | not carried (no audio readback and no wear-state model surface) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the values are constants at their defaults; the eat sound, post-eating plant growth and broken model variant are not carried. The prior equip-path finding (0.2.55) was not touched by this slice.

## 0.2.60 - Superstitious Hat: one point of wear per kill (superstitioushatwear, 2026-12-25)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 28 frame(s), sha256 7b94e584de2e1d23ec9edc0815c1b9e8f7fd22d36d28064544e3a1327fb33e85 17348cc9a6e2f142f44e18ed7fb2a7aabed632f548b0d63203e145bca7518be0 dd0b2bd90cd86063d7a7d1cf926fe786e66f63169b4cf65bd1146657afc50186 03357c4e70e2b2ee443f2a5c52f2b36dad2b6243b31aee8a5fb07a56bcbb17cb 1516b5327ee2551ea3fb8f07b1187561dffde6d5de5de23e72bf9abbb6a1e2c0 1562ba24114258e3fcd573efa7b93a1e4acb177cf1ee008481f68a04cef2c91f dc8a8348f0f33c513b1aa543d1a3b0a992d3608d57ee7aa8083d1a03fecf18b1 9d0d69465131980c382af66bc00ed2fab1c3c97a01c98d1e18074be01f70c491 8d317ee42f109e715e979de256a3ca92998f698fb3c3f667e90e0e58cf211380 14d9ba8ec37686a92350c91f7686ea3721700dbfc0d857e4dbd4083fc96b2a91 e17a79e8f45b74925a10b056212b3457cf3eeedb15f58a6a1ca28cdb0cc5ba73 44c92c9fb441aa4bc9a7e6f7b7ffcb25424dd8d069baf69e8759634e3737b0f3 91de1788609d967fae2c4e3a0a83ea023898779fbf723ac6c54565c87502cebe b0098d3bc4b938073254b72abe2dc5504110779da6dcdaa4d0b18ba3c3b85f56 4b56b3767198095e44b963ce41e135d3aeb55ced5259f92d6fd9e669e861b28f cfb214b72f233e5a1e002434830d68fbd90937304e0af2bc53f48eebf5ae49b4 d4040ca0a56fae9e72ce3dcbcebd1edab6fdad7d45c8350cf508721a64c9e4ef 393e99b77ba9b90d8aa65af0b3538b81fd84be295a0bea03c35cfdae962dad8a 939c1e21bd09d0dcabe3edd3bf4ec45125a58112871ad580135af9c0510f8d39 d6842edd22d0472545fa4ea6494c4c2697c6ace52504e1691c4cf44e33c6510b ab908682ed5bf48ef1a953fca4feb2554b751d56da9a7db90c05d9666f3cc173 21f64ab5db79d5736bc9036bd81e15b9ee2f8d625394b83a8226b541d960dff2 738e16c5763e5cdca39f3e06b1c6131e3f444d93c641cf03c7d95ef804b6bded 1dd89a098cdfc4b794419fbfa28c017ad171a2b3dffec740e1fd5d55cd8f1e3c 630301b663ffe874a8191e501d35d7093c651f0e828bd667d695a2da4eae7d10 b179a27c5b7e0380a7b5d2b856a0518fda00c69cd23322149811aeebd7f212c0 fc41e60cba95a37703142d8832ee0c1424dccf9b4457b21a2797a7eb1f294a7a 543ead5a9c68569ddd292d2c75e3b98548a782957c8c1f8f77c1b92f1ccfe03f, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; push-triggered workflow run 51683505865 on test/github-actions-artifacts); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.60.log`. Scoped goal quoted verbatim from the 0.2.59 notes tail `## Next slice` (the Superstitious Hat's wear), with the gap line "The wear (300, 1 per kill) and the broken model variant are not carried (no wear state, deviation 3)". `licence-gate.py artifacts` exit 0 (`MIT status=ported -> dispatchable`); `dispatch-gate.py artifacts` exit 0 (`registry -> OURS on main: publish an Update, never an Add`); `precheck-mod.py artifacts` exit 3 (continuation slice). Registry `main` head re-read 2026-12-25 with `gh`: **0.2.59** (sha256 `1f6c1028d43d1b77efbaadda661ea9fbfe2c01347ecf3ad74c091524d4d325a0`, matching the delivered package), no open `submit/artifacts-*` PR -> **0.2.60 verified unused**. The manifest was already at `ee172b7`/game 26.4.1, so no re-cut was needed; 0.2.59 -> 0.2.60 was the one bump, justified by landed product.

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT) and the 13.2.5 jar.** `ItemConfigs.java:1020-1031, 1374-1386`: `SuperstitiousHat.durability` is a `KillBasedDurabilityCategory(300)` whose `damagePerKill` defaults to **1**. `ModItems.java:193-199` attaches `.damageOnKill(config.durability.damagePerKill)`, which `ArtifactProperties.java:180-182` turns into `DamageOnAttack(itemDamage, false, true, empty)` (`DamageOnAttack.java:17`). `ArtifactHooks.beforeLivingDamaged` (`:68-80`) calls `damageItemsWhenAttacking(entity, source, isKillingBlow)` (`:263-272`), filtering `requireKill` on `newHealth <= 0` and calling `slot.hurtAndBreak(itemDamage)` on every equipped stack of the damage source's attacker. One point of wear per kill, max 300, break at 300.

**Pin surfaces (ee172b7).** `Hooks::mob_died` (`MobDiedEvent { entity, kind, killer, damage_type, weapon }`, fired once per non-cancelled death with `killer = 0` for a command kill), `ServerHost::entity`/`living`, `LivingRef::equipment`/`set_equipment`, `ItemStack::damage`/`set_damage`. No new hook in the pin; this is the first `mob_died` listener in this port.

**Design.** `runtime::SUPERSTITIOUS_HAT_MAX_DAMAGE` (300), `SUPERSTITIOUS_HAT_DAMAGE_PER_KILL` (1), `superstitious_hat_damage_after_wear` (saturating at 300), `superstitious_hat_breaks_after_wear`, plus unit `superstitious_hat_wear_matches_upstream`. Glue: `Hooks::mob_died` reads the killer entity's off-hand stack; when it is the enabled Superstitious Hat it wears one point or empties the slot at the break point (never a spent 300/300 hat). `data/artifacts/horizon/item/superstitious_hat.json` gains `minecraft:max_damage` 300 and `minecraft:damage` 0.

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only, not per equipped stack as upstream iterates them. (2) It applies in creative too, where vanilla's `hurtAndBreak` skips infinite materials. (3) The two upstream values are port constants at their defaults, not `ServerConfig` fields. (4) The broken model variant is not carried (no wear-state model surface). (5) The hook fires on `mob_died` (the completed death) rather than pre-health-write, so a death cancelled by another listener does not wear the hat.

**TDD (hosted, red first).** RED run **51678192053** (head `ec0f031`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 10 designed `E0425` errors from `superstitious_hat_wear_matches_upstream` (`SUPERSTITIOUS_HAT_MAX_DAMAGE` x1, `SUPERSTITIOUS_HAT_DAMAGE_PER_KILL` x2, `superstitious_hat_damage_after_wear` x4, `superstitious_hat_breaks_after_wear` x3); e2e skipped by `needs: ladder` (`E2E_SKIPPED ladder=failure`, `SHOT_GATE=SKIP frames=0`). Intermediates, recorded honestly: **51679629849** (fmt `EXIT:1`: rustfmt wanted `MobDiedEvent` before `ModifierLifetime` in the import list and the `current.saturating_add(wear).min(...)` chain wrapped; formatting-only fix); **51680592322** (`E0382` borrow of moved value `stack` in `mob_died`: fixed by reading `stack.damage()` into `damage` before moving `stack` into `next`, no clone). GREEN run **51683505865** (head `d4152c6`): fmt `EXIT:0`, clippy `EXIT:0` **0 warnings**, **99 passed** (98 before + 1 new test), native build `EXIT:0`, `CHECK_EXIT=0`, `FITS_EXIT=0`, two package builds byte-identical.

**Hosted proof.** GitHub Actions run **51683505865** success on `test/github-actions-artifacts` (push-triggered, GitHub-hosted `ubuntu-24.04`), pin `ee172b7`, game 26.4.1. Exact lines:
```
== Superstitious Hat: each kill wears the worn hat 1/300 ==
carried hat after the kill: damage 0/300
worn: artifacts:superstitious_hat
worn hat after the kill: offhand damage 1/300
worn hat: offhand '{"components":"{\"minecraft:damage\":1}","count":1,"damage":1,"durability_left":299,"item":"artifacts:superstitious_hat","max_damage":300,"slot":564}'
screenshot: superstitious-hat-wear.png (the worn hat at damage 1/300 after a cow kill)
kill at hat damage 299: offhand '{"item":null,"slot":564}'
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=south,type=single,waterlogged=false] at 44\t202\t42` + `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the hat's own `selftest: the superstitious hat wear is asserted absent (selftest, must fail)` inversion is written in the same shape after it). Twenty-eight frames (`SHOT_GATE=PASS frames=28`, `screenshot-gate.log`: "screenshot gate: 28 PNG frame(s) captured in the default e2e leg") read-open against their parsed assertions; verdict + hashes in `ports/_shared/evidence/artifacts/shots-51683505865/visual-verdict.txt`, PNGs deleted. Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-51683505865/`.

**Package duty (hosted).** `PACKAGE_SIZE=174465`, `PACKAGE_SHA256=6ec077ce5faeedcfbac301fec75d5396d7ca59123ee017a5f4938ec76e39c882`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0` (`artifacts 0.2.60 (native-mod, format native-1/ee172b7b26…/4b21053b…, for 26.4.1)`), `FITS_EXIT=0` (`ee172b7  made for`), `SDK_PIN=ee172b7b26ebc080a62d0914363e5e3c4de68c84`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified.

**Publish + Cloudflare release validation.** `var/autopilot/changelog-artifacts-0.2.60.txt` names the exact sha256. PR state checked first: `main` = 0.2.59, no open `submit/artifacts-*` PR. `GITHUB_TOKEN=… python3 var/autopilot/publish.py artifacts 0.2.60` -> **NEW PR 4002** (`https://github.com/horizon-rust/horizon-mods/pull/4002`), title `Update artifacts 0.2.60`, entry versions `['0.2.60', '0.2.59', '0.2.58', ...]`, asset 174,465 B sha256 `6ec077ce5faeedcfbac301fec75d5396d7ca59123ee017a5f4938ec76e39c882`.
`ports/tools/cf-slice.sh validate-release artifacts 0.2.60`:
`ROUTE_DECISION backend=cloudflare kind=release_validation_result mod=artifacts version=0.2.60 build=cfc1d4a3-6790-4a19-9797-3e3cbf5a833e trigger=push_event outcome=success version_id=0e8911df-aae5-4389-a0d4-4adc85f4542b sha256=6ec077ce5faeedcfbac301fec75d5396d7ca59123ee017a5f4938ec76e39c882 size=174465`
`BUILD_UUID=cfc1d4a3-6790-4a19-9797-3e3cbf5a833e`
`VERSION_ID=0e8911df-aae5-4389-a0d4-4adc85f4542b`
`LIVE_VALIDATION=PASS mod=artifacts version=0.2.60 sha256=6ec077ce5faeedcfbac301fec75d5396d7ca59123ee017a5f4938ec76e39c882 size_bytes=174465`
`EXIT:0`
CF: backend=cloudflare (LIVE_VALIDATION=PASS mod=artifacts version=0.2.60 sha256=6ec077ce5faeedcfbac301fec75d5396d7ca59123ee017a5f4938ec76e39c882 size_bytes=174465; EXIT:0)

**Final gates (all exit 0).** `check-slice.py artifacts --strict --shots`; `check-e2e-logs.py artifacts --strict --shots`; `check-skills.py --notes ports/artifacts --strict`; `check-skills.py --vision` on the report and these notes; `check-skills.py --ci` on the report and these notes; `check-skills.py --cf` on the report and these notes; `verify-sdk-package.py artifacts`.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 300 carried (`minecraft:max_damage` 300 + `minecraft:damage` 0) | tested: the off-hand stack reads `max_damage 300`; unit `superstitious_hat_wear_matches_upstream` |
| one point of wear per kill (attacker's worn off-hand hat) | tested: `worn hat after the kill: offhand damage 1/300` (`durability_left 299`, slot 564); unit `superstitious_hat_wear_matches_upstream` |
| a carried hat is untouched | tested: `carried hat after the kill: damage 0/300` |
| breakage at 300 | tested: `kill at hat damage 299: offhand '{"item":null,"slot":564}'`; unit `superstitious_hat_breaks_after_wear(299, 1)` |
| the disabled control (no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant | not carried (no wear-state model surface) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the values are constants at their defaults; the broken model variant is not carried. `mob_died` fires on the completed death, so a cancelled lethal hit does not wear the hat (deviation 5). The prior equip-path finding (0.2.55) was not touched by this slice.

## Next slice

- **Family:** the Warp Drive's wear - upstream's `TriggerBasedDurabilityCategory(128)` (`ItemConfigs.java:1184-1188`) whose `damagePerActivation` defaults to 1, passed into `EnderPearlHungerCost` (`ModItems.java:438-445`) and applied when a thrown ender pearl is kept. The gap line is the 0.2.38 coverage row "`artifacts:warp_drive` - wear (128), broken model variant, eat sound | not carried | no wear state (deviation 3), no audio readback".
- **Why it fits the tier:** the pearl-keeping half is already proved in game (0.2.38, `warp_drive-pearl.png` leg), the off-hand wear write is proved twelve times (0.2.48-0.2.60), and the same `ProjectileLaunchEvent`/`use_item` path already resolves the drive's hunger cost. One pure damage rule, one write, no new hook.
- **In-game assertion:** wear the Warp Drive, throw one ender pearl: `ctl inventory` offhand reads `damage` 1/128 while the pearl is kept; a carried drive is untouched; at damage 127 the next kept pearl empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.61 - Power Glove: one point of wear per landed melee attack, breaking at 1500 (powerglovewear, 2026-12-26)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 29 frame(s), sha256 936eda2ce819773969eafa63cc9b56d49d43e63783f080a65121fd0260033188 dca6460cb649d6ee086e4f9ca3996b9197677415882b9c0d5f68c19a7c7c6724 72069a593cacae6cfb9eb8cfe738f81bc2be4d2c222d4fe91f0898ee5392cadb a97c8cab1deabf2ec4b30767d5e189adc2cefe7512f9bfdabf718624002ac8b0 04be82b8c99b5a8a6f9ea23f690232f88a3b37c29f2e12a24dc88763719f771f df9643cccc4083ccaee4a80296eac88b7a34b14f6460017c9a70d3a2641cea0f c2c9a6df097df79eb3844f15c8011fdf19478b87082d97239bd15bf85459237c df145b18a630a4519b5f076a56ad811000f5d81cdc8e31ed905a6669b20ce7a9 11a90aba8406fd97159907395163c0f065e7863c04b67792a56b221894497288 046c734e4fe4b260d3cc6c11b995c65c033bd90c8293b75a2d840f86ef0007c8 b1126ff206feaea84a868eb4d6ce7410741c5469ad7d30855625abed19a854d2 045d98a139b8dcd689069380e792d4472c71739a7d199bc8d8f3b1a41f32f4d6 92229fa633dc6560b1ddba6083ca7dcef1e54f4476ecdadee6abb42494cd9d3d 936eda2ce819773969eafa63cc9b56d49d43e63783f080a65121fd0260033188 0f6fe22d2cea7a13a6342c775c13e496a1476c381df3986003464bb8a7eb58de 202242df2c2dcbda7e823117b51c420e02e7d4b9802ae725bf8eb2c290b80067 a47d5bab4b60440f8d916e81895d969208ffc0cec60c5557ffda5d207da43896 d425d023cde089c1f8f0e0af7dcf1513e32643365109c0866dd2c1a5d30c81e8 f9661c3b8f63373abffec5981f13dce2604013a6cae3d1d5cc1b2e26aac21805 ac5279765893a743583513bbab63a0ea9de110de0b2dcd414e2ec9d2f422b74f e016ae93559b289979903279d44efb311c677906f0626362499d9e0cbc1a2d24 943547f80f3845696d34ea7d60bb808a618e8eb3e7720e51fa9c25c174e9b32f 5b2508f88674481970dcd2352840a5114b3b5a2bb447a8927a52ef347dc74fe8 2e71be494d131ff53429294db57c4b6fdc69d5f5261b8f8d43fbc32e8a5f5dee 872433284a0bdb9bcf7839ca2eae157147307bc229d4ba8918c2d3cec76842de 4ace5fba4c2471f15d0a32d168ebdd3d8c351c71f4be04d0d3f927c64472eab2 9fc5a6fbf1ad780c97683d41007f5ce69b828068d59bcbfda18f1bf96cef2892 e2761145559d75529a6c5c96c32d39f773c525bd237f5040f974e92760ddc552 851b7d0bb01a2f55f004eb9121d6033af633c8132271e0cac3253c6fb2b89cb4 d4211804b076b5d25a4cd284c8a2d217a59a694a9ca4ddcf51ee740d162d4da6, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend runner_label=ubuntu-24.04; GitHub Actions workflow run 51936131188 on test/github-actions-artifacts); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.61.log`. `licence-gate.py artifacts` exit 0 (`MIT status=ported -> dispatchable`); `dispatch-gate.py artifacts` exit 0 (`registry -> OURS on main: publish an Update, never an Add`); `precheck-mod.py artifacts` exit 3 (continuation slice). Registry `main` head re-read 2026-12-26 with `gh`: **0.2.60** (sha256 `6ec077ce5faeedcfbac301fec75d5396d7ca59123ee017a5f4938ec76e39c882`), and no open `submit/artifacts-*` PR -> **0.2.61 verified unused**. The manifest was already at `ee172b7`/game 26.4.1, so no re-cut was needed; 0.2.60 -> 0.2.61 was the one bump, justified by landed product. Note: the 0.2.60 notes tail's `## Next slice` named the Warp Drive's wear, which had already landed in 0.2.47 (the 0.2.38 coverage row was stale); the coverage table re-read at this gate showed the Power Glove's wear (1500, 1 per landed melee attack) as the actual unworn family, so 0.2.61 is the Power Glove's wear (the artifact wins over the stale tail).

**The artifact, re-derived from the 26.3 branch `14802e85` (MIT).** `ItemConfigs.java:783-794`: `PowerGlove.durability` is an `AttackBasedDurabilityCategory(1500)` (:789); `ItemConfigs.java:1358-1372`: the one-argument constructor delegates `damagePerAttack = 1`. `ModItems.java:468-474` attaches `.damageOnMeleeAttack(config.durability.damagePerAttack)`, which `ArtifactProperties.java:176-178` turns into `DamageOnAttack(1, true, false, empty)`, and `ArtifactHooks.java:263-272` (`damageItemsWhenAttacking`) calls `slot.hurtAndBreak(itemDamage)` on every equipped stack carrying the component on a landed melee hit. One point of wear per landed melee attack, max 1500, break at 1500.

**Pin surfaces (ee172b7).** The existing melee-attack path in `src/lib.rs` (the same `living_attacked` / attack handler that wears the Fire Gauntlet and runs the Vampiric Glove), `LivingRef::equipment`/`set_equipment`, `ItemStack::damage`/`set_damage`. No new hook.

**Design.** `runtime::POWER_GLOVE_MAX_DAMAGE` (1500), `POWER_GLOVE_DAMAGE_PER_ATTACK` (1), `power_glove_damage_after_attack` (saturating at 1500), `power_glove_breaks_after_attack`, plus unit `power_glove_wear_matches_upstream`. Glue: in the landed-melee handler, when `power_glove_enabled` is set and the worn off-hand stack is the Power Glove, wear one point or empty the slot at the break point (never a spent 1500/1500 glove). Content: `data/artifacts/horizon/item/power_glove.json` gains `minecraft:max_damage` 1500 and `minecraft:damage` 0; README updated to 0.2.61 and the glove's wear row.

**Deviations recorded.** (1) The wear applies to the worn off-hand stack only, not per equipped stack as upstream iterates them. (2) It applies in creative too, where vanilla's `hurtAndBreak` skips infinite materials. (3) The two upstream values are port constants at their defaults, not `ServerConfig` fields. (4) The broken model variant is not carried (no wear-state model surface).

**TDD (hosted, red first).** RED run **51712773103** (head `f42f6ed`): fmt `EXIT:0`; unit `EXIT:101` with exactly the 9 designed `E0425` errors from the new `power_glove_wear_matches_upstream` test (`POWER_GLOVE_MAX_DAMAGE` x1, `POWER_GLOVE_DAMAGE_PER_ATTACK` x2, `power_glove_damage_after_attack` x4, `power_glove_breaks_after_attack` x2); e2e skipped by the `needs: ladder` gate (`E2E_SKIPPED ladder=failure`). GREEN run **51760198650** (head `ab0cac21`): fmt `EXIT:0`, clippy `EXIT:0` **0 warnings**, **100 passed** (99 before + 1 new test), package build x2 byte-identical, `CHECK_EXIT=0`, `FITS_EXIT=0`, default e2e `PASS` + `EXIT:0`, SELFTEST `EXIT:1`, 29 PNGs captured. That run's 1-day `e2e-shots` artifact expired before it was mirrored, so the same head was re-run as **51936131188** (GitHub-hosted `ubuntu-24.04`, after an initial dispatch to the sengi managed runner stayed queued 13 min and was cancelled; override `--backend github`) and mirrored immediately: identical package bytes, `SHOT_GATE=PASS frames=29`.

**Hosted proof.** GitHub Actions run **51936131188** success on `test/github-actions-artifacts` (workflow_dispatch, GitHub-hosted `ubuntu-24.04`), head `ab0cac21`, pin `ee172b7`, game 26.4.1. Exact lines:
```
== Power Glove: melee attacks wear the worn glove 1 per attack (0.2.61) ==
attack with glove held (not worn): held damage 0/1500, held '{"count":1,"durability_left":1500,"item":"artifacts:power_glove","max_damage":1500}'
three worn-glove attacks: offhand damage 3/1500, offhand '{"components":"{\"minecraft:damage\":3}","count":1,"damage":3,"durability_left":1497,"item":"artifacts:power_glove","max_damage":1500,"slot":564}'
screenshot: power-glove-wear.png (the glove worn after three attacks, damage 3/1500)
give worn glove: {"chat":["Gave 1 [Power Glove] to Player82925"],"ok":true}
attack at damage 1499: offhand '{"item":null,"slot":564}'
```
Default `PASS` + `EXIT:0`. Inverted SELFTEST `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=west,type=single,waterlogged=false] at 46	202	45` + `EXIT:1` (the run exits at the first inversion, the campsite chest, as every SELFTEST run does; the glove's own `selftest: the power glove wear is asserted absent (selftest, must fail)` inversion is written in the same shape after it). Twenty-nine frames (`SHOT_GATE=PASS frames=29`, `screenshot-gate.log`: "screenshot gate: 29 PNG frame(s) captured in the default e2e leg") read-open against their parsed assertions; verdict + hashes in `ports/_shared/evidence/artifacts/shots-51936131188/visual-verdict.txt`, PNGs deleted (0 residual). Logs mirrored to `ports/_shared/evidence/github-actions-probes/artifacts/run-51936131188/`.

**Package duty (hosted).** `PACKAGE_SIZE=175145`, `PACKAGE_SHA256=2808f793c0dd426448ed1c73fcb6b9743161cf5a7a01527ea4ff964606ee4039`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0` (`artifacts 0.2.61 (native-mod, format native-1/ee172b7b26…/4b21053b…, for 26.4.1)`), `FITS_EXIT=0` (`ee172b7  made for`), `SDK_PIN=ee172b7b26ebc080a62d0914363e5e3c4de68c84`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> 1/1 package(s) verified, including `package matches the tree` and `tests 100 passed, 0 failed`.

**Publish + Cloudflare release validation.** `var/autopilot/changelog-artifacts-0.2.61.txt` names the exact sha256. PR state checked first: `main` = 0.2.60, no open `submit/artifacts-*` PR (PR 4002 merged). `GITHUB_TOKEN=… python3 var/autopilot/publish.py artifacts 0.2.61` -> **NEW PR 4154** (`https://github.com/horizon-rust/horizon-mods/pull/4154`), title `Update artifacts 0.2.61`, entry versions `['0.2.61', '0.2.60', '0.2.59', ...]`, asset 175,145 B sha256 `2808f793c0dd426448ed1c73fcb6b9743161cf5a7a01527ea4ff964606ee4039`.
`ports/tools/cf-slice.sh validate-release artifacts 0.2.61`:
`ROUTE_DECISION backend=cloudflare kind=release_validation_result mod=artifacts version=0.2.61 build=c07c4976-03fd-4a83-8c55-7d810c84d542 trigger=push_event outcome=success version_id=c5236a4d-e455-4037-ad7c-27305e3cdd6f sha256=2808f793c0dd426448ed1c73fcb6b9743161cf5a7a01527ea4ff964606ee4039 size=175145`
`BUILD_UUID=c07c4976-03fd-4a83-8c55-7d810c84d542`
`VERSION_ID=c5236a4d-e455-4037-ad7c-27305e3cdd6f`
`LIVE_VALIDATION=PASS mod=artifacts version=0.2.61 sha256=2808f793c0dd426448ed1c73fcb6b9743161cf5a7a01527ea4ff964606ee4039 size_bytes=175145`
`EXIT:0`
CF: backend=cloudflare (LIVE_VALIDATION=PASS mod=artifacts version=0.2.61 sha256=2808f793c0dd426448ed1c73fcb6b9743161cf5a7a01527ea4ff964606ee4039 size_bytes=175145; EXIT:0)

**Final gates (all exit 0).** `check-slice.py artifacts --strict --shots`; `check-e2e-logs.py artifacts --strict --shots`; `check-skills.py --notes ports/artifacts --strict`; `check-skills.py --vision` on the report and these notes; `check-skills.py --ci` on the report and these notes; `check-skills.py --cf` on the report and these notes; `verify-sdk-package.py artifacts`.

**Coverage.**

| Family | Evidence |
|---|---|
| durability 1500 carried (`minecraft:max_damage` 1500 + `minecraft:damage` 0) | tested: the worn stack reads `max_damage 1500`; unit `power_glove_wear_matches_upstream` |
| one point of wear per landed melee attack on the worn glove | tested: `three worn-glove attacks: offhand damage 3/1500` (`durability_left 1497`, slot 564); unit `power_glove_wear_matches_upstream` |
| a merely held (not worn) glove is untouched | tested: `attack with glove held (not worn): held damage 0/1500` |
| breakage at 1500 | tested: `attack at damage 1499: offhand '{"item":null,"slot":564}'`; unit `power_glove_breaks_after_attack(1499, 1)` |
| the disabled control (no wear) | harness `MODE=control` branch (not run by the hosted default+selftest legs) |
| the broken model variant | not carried (no wear-state model surface) |

**Gaps.** The wear is written to the worn off-hand stack only, not per equipped stack as upstream iterates them; it applies in creative too, where vanilla's `hurtAndBreak` would skip; the values are constants at their defaults; the broken model variant is not carried. The prior equip-path finding (0.2.55) was not touched by this slice.

## Next slice

- **Family:** the Antidote Vessel's wear - upstream's `TriggerBasedDurabilityCategory(100)` (`ItemConfigs.java:111-127`) whose `damagePerActivation` defaults to 1, passed into `CureEffects` (`ModItems.java:384-392`) and applied (with its 2 s cooldown) after an actual cure in `CureEffects.Ticker.wornTick` (`CureEffects.java:42-68`). The gap line is the 0.2.24 coverage row "`artifacts:antidote_vessel` - wear (100), 2 s cooldown after a cure, piglin-loved, broken model | not carried | no wear state (deviation 3)".
- **Why it fits the tier:** the cure half is already proved in game (0.2.24, worn vessel caps a 10 s slowness to 5 s), the effect-capping path already runs in `player_tick_post`/`apply_effects` with the worn off-hand vessel, and the off-hand wear write is proved thirteen times (0.2.48-0.2.61). One pure damage rule, one write at the cure point, no new hook.
- **In-game assertion:** wear the Antidote Vessel, apply a 10 s slowness (`/effect give @s minecraft:slowness 10 0`): `ctl inventory` offhand reads `damage` 1/100 while slowness is capped to 5 s; a carried vessel is untouched; at damage 99 the next cure empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.

## 0.2.62 - Texture compliance: own gold outlines layered over vanilla beef (texturefix, 2026-12-26)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 30 frame(s), sha256 ac2fa001c4387951a8dcd9088f34561b2242bf54147193df56cb0d83dbc595dd d2f8cbefa0e64ea4176de58aca01499de394e0ef75c248654ac00e3e66a0e75e 930720868b6013a740c64e3bade2b6c422a192cbc27b9bd70c4d75954aaba9cc a13935d9390b039c97c72a1019808c1531bae802d0fbdbf9bae9421a1384545c 877cf74dedbed35f1bd5348c197737c407f2d9946330a39d35ffac8241578018 64cf641aaa6515e829cdb17a0d8c994139cefdccb9ff4a0f97cf94ae429e6db0 5ea821127bea31985a0b39a3e5f5a5f6724d3b8d7d6aac41b1fa80e8e41ad265 b82b02dc5a7617c9444921d104a5c3cf1b449a683e85fece0234eb931d41f7d2 85ed3c28c01886499618783280c3a95ff2e6c2e81ceacb7af800fb4d879dc18a 2cb7c5b7e525b2f8cff5946daaeb3ca5808d3c2eb23b4c77a446a47550a3a0a1 f0b7036cb8bfb79752db19c36be321c05cc346bcf72a3e8bdfa0edbc3a8203ad 4bac716b366c2c6e31d9f7dab222cf487f28ffb6c7cbfd3e068a798ec9bcdcf8 0b73700e244c4cbb79a701648420aa9ef538aa969cfea0d4b68509311da1a0c6 65501522f63a90929c2a25ffd3237a95891249776205415ec20fc031fb98e0d3 8533b2177491c79cd5f3cc263978506ec350cf0199e3d3d78d2e115962a91a7b 577420c82d66d3731f3e990c9957a8bbc8e023f4d7a19e4cb56fa90856be9af8 5173bcaaa69268692c9dd715919811de6a2f1e23446c2c9ed9ca4071fc8f95be 19565ebe6c241df3f819aaff5a33a7af7dc1be4c12c4d49c7d69afc754cb8826 dca82e22373f9301b618248b51b5bd4cbb46da0150f8e104ce0f8cdffa42fc31 cc4ba32c56ce9da9d9ea7b3bb61435190398dad3c5db9c564b6a84f9d5bbf3a7 84e1bcc2b90863f50ffd7585b3facb82219c79101f5a636bf8867e0cab6d4791 ae79df1644b8821fa68474a5eb630a156c925d2dd98f5e2ad209d3b5078c1128 ec691f17c277839557a4cb1796511c139d83132addbc2bf62f1af4a1021633bf d64dd38be50bb2bc90739263ef9a03796d64aed2787990d51b65f0ba95f7be85 1220a3d62dbc817e3ab33a5b0ef7ca224ff68912cff51d92338b5f8a9cd123d6 92d969d5a22803e28bf283a0f6d998d1a15c6bed4852fc9e5b6cedca950c56b0 797ad5a3c3245d6f9c0796eb567f011d6039bb6232c27799f9664988ea6f16bd 74182668e91e3af3cf5bbe9f3415c2152c7c4d88039628ee0c78216a4bd43373 0071ece602d404c1792b84f85ac83e273e0c52bc2bb6ef7e51735c9ca17d953c cb7f0a1eccba5f3ceab2b0c14e19908dabc4d0af85994e1bccffa79564ab1915, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend runner_label=ubuntu-24.04; push-triggered GitHub Actions workflow run 51981278948 on test/github-actions-artifacts @ 25af9be); single backend: no other backend tried

**Gate.** Log: `ports/_shared/evidence/artifacts-topup/gate-0.2.62.log`. `licence-gate.py artifacts` exit 0 (`artifacts: MIT  status=ported -> dispatchable`); `dispatch-gate.py artifacts` exit 0 (`registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py artifacts` exit 3 (continuation slice). Registry `main` head re-read 2026-12-26 with `gh`: **0.2.60** (`versions ['0.2.60', '0.2.59', '0.2.58', '0.2.56', '0.2.55']`); PR **#4154** `Update artifacts 0.2.61` OPEN (head `submit/artifacts-0.2.61` @ `e1f0441d471df0be950abfb3a87372139f0e1907`, `mergedAt: null`) -> **0.2.62 verified unused**. The manifest was already at `ee172b7`/game 26.4.1, so no re-cut was needed; 0.2.61 -> 0.2.62 was the one bump, justified by the texture fix.

**Reviewer block on PR #4154 (NikitaMGrimm, 2026-12-26T11:55:36Z).** `assets/artifacts/textures/item/everlasting_beef.png` was the game's `item/beef.png` with a gold outline (all 108 vanilla pixels unchanged); `eternal_steak.png` was the game's `item/cooked_beef.png` with the same outline (all 105 vanilla pixels unchanged). Fix asked: keep only the gold outline on a transparent background and layer it over `minecraft:item/beef` / `minecraft:item/cooked_beef` in the item model (`layer0` the game's texture, `layer1` your outline), or draw own meat; scan the whole assets tree; when adding the new version remove the 0.2.61 record because that package contains the offending textures. The auto-check comment (github-actions[bot], 2026-12-26T11:14:00Z) had flagged "Some images resemble Minecraft textures".

**Texture fix (overlay route).** `tools/gen_textures.py` draws the port's own gold outline only (35 opaque pixels each on a transparent background, four-shade gold palette `#ce6900`/`#e49f25`/`#ffe95a`/`#ffffe4`) from literal 16x16 grids with the Python standard library only, and writes the two item models; `python3 tools/gen_textures.py --check` -> `gen_textures.py --check: 4 own files match the generator` (exit 0). New files:
- `assets/artifacts/textures/item/everlasting_beef.png`: 143 opaque pixels (108 vanilla beef + 35 outline) -> 35 opaque pixels (outline only); 229 B sha256 `e09c60e54059d7fa32cfb152f441acc200db60dd286b6c408f2832c300117650` -> 152 B sha256 `49b305de75d910f1ce5b1074a4ed6d25a7f031c3510e2c8e741c4ad64ab30d29`.
- `assets/artifacts/textures/item/eternal_steak.png`: 140 opaque pixels (105 vanilla cooked_beef + 35 outline) -> 35 opaque pixels (outline only); 230 B sha256 `9d831710b8d0bab5d1f84773adac83c4bb762acb862f5c27637949e7fdef4510` -> 146 B sha256 `39e1efd2ebd7678974751fbed2120f7efa8a5da4604b755ff528ad350877c612`.
- `assets/artifacts/models/item/everlasting_beef.json`: `layer0` `minecraft:item/beef`, `layer1` `artifacts:item/everlasting_beef` (parent `minecraft:item/generated`).
- `assets/artifacts/models/item/eternal_steak.json`: `layer0` `minecraft:item/cooked_beef`, `layer1` `artifacts:item/eternal_steak`.
- `tools/check_vanilla_textures.py`: whole-tree/package derivation scanner (exact RGBA/RGB, alpha shape, palette bijection/dihedral recolour, 16x16 recolour+cyclic shift, partial recolour/overlay, every 16x16 crop window of every vanilla texture).
- `tools/e2e.sh`: new phase captures `beef-steak-overlay.png` in the same default e2e leg (survival inventory open, hotbar.0 everlasting beef, hotbar.8 eternal steak; parsed inventory counts assert one of each), 30 frames total.
- `README.md`: version 0.2.62 and the overlay note; `horizon-mod.toml` / `Cargo.toml`: version 0.2.62 (Rust source unchanged, 100 tests).

**Whole-assets scan.** Negative control on the 0.2.61 tree (`ports/_shared/evidence/artifacts/texture-compliance-0.2.61-negative.log`, exit 1): `partial recolour / overlay (dihedral, acc>=0.80, adj>=0.75): 2 matches` — `item/eternal_steak.png overlay(acc=0.863,adj=0.750) <- item/cooked_beef.png`, `item/everlasting_beef.png overlay(acc=0.863,adj=0.755) <- item/beef.png`; registry `texture_review.py` on the 0.2.61 package (`texture-review-registry-0.2.61-negative.log`, exit 42): `assets/artifacts/textures/item/eternal_steak.png (partial) ~ item/cooked_beef.png`, `assets/artifacts/textures/item/everlasting_beef.png (partial) ~ item/beef.png`. Final 0.2.62 tree (`ports/_shared/evidence/artifacts/texture-compliance-0.2.62-final.log`, exit 0):
```
vanilla textures: 4010   artifacts textures: 33
exact RGBA/RGB matches: 0; alpha-mask-only shape coincidences (RGB unrelated): 0
palette-bijection / dihedral recolour matches: 0
16x16 recolour+cyclic-shift/dihedral: 0 candidates -> 0 matches
partial recolour / overlay (dihedral, acc>=0.80, adj>=0.75): 0 matches
crops (all vanilla dirs): 6484253 16x16 windows -> 0 matches
PASS: zero vanilla-derived textures (exact, recolour, shift, overlay, crop)
```
Package check (`check_vanilla_textures.py --package ports/artifacts/artifacts.hmod --crops`): `package artifacts.hmod: 33 textures byte-identical to the tree`, 0 matches, PASS. Registry `texture_review.py` on the delivered 0.2.62 package (`texture-review-registry-0.2.62.log`): `No matching Minecraft textures found.` (exit 0).

**TDD.** No red run was needed for this asset-only slice (no Rust source changed; the two textures are drawn by the generator and verified by `--check`, the whole-tree scan and the package listing; the full e2e harness ran unchanged with the new overlay frame).

**Hosted proof (run 51981278948).** GitHub Actions success on `test/github-actions-artifacts` (push-triggered, GitHub-hosted `ubuntu-24.04`, head `25af9be46c4a149e414635bafc0c62ee94e503bb`), pin `ee172b7`, game 26.4.1. Exact lines from `e2e-human.log`:
```
== Texture overlay: everlasting beef and eternal steak layer the gold outline over vanilla beef (0.2.62) ==
{"ok":true,"ticks":1259}
{"ok":true,"ticks":1263}
{"ok":true,"ticks":1267}
{"height":720,"ok":true,"width":1280}
screenshot: beef-steak-overlay.png (inventory hotbar.0 everlasting beef and hotbar.8 eternal steak, gold outline over vanilla beef/cooked beef)
{"ok":true,"ticks":1270}
{"ok":true,"ticks":1274}
```
Default `PASS` + `EXIT:0`; inverted SELFTEST `FAIL: selftest: the feature chest is asserted absent (selftest, must fail): observed minecraft:chest[facing=south,type=single,waterlogged=false] at 44	202	42` + `EXIT:1`. `SHOT_GATE=PASS frames=30` (`screenshot-gate.log`: "screenshot gate: 30 PNG frame(s) captured in the default e2e leg"). All 30 frames were read-open with the native image-reading `read` tool and agree with the parsed assertions; `beef-steak-overlay.png` shows the open inventory with hotbar.0 holding the red everlasting beef with the gold outline and hotbar.8 the brown eternal steak with the gold outline, both over the game's beef/cooked_beef sprites (verdict + hashes in `ports/_shared/evidence/artifacts/shots-51981278948/visual-verdict.txt`, manifest `shots-manifest.txt`; all PNGs deleted locally, zero residual).

**Package duty (hosted).** `PACKAGE_SIZE=175160`, `PACKAGE_SHA256=b96a432120d2c06b921aed46449ff4006f80e4f5a26c9454e0978bda52d2d650`, `BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`, `CHECK_EXIT=0` (`artifacts 0.2.62 (native-mod, format native-1/ee172b7b26…/4b21053b…, for 26.4.1)`), `FITS_EXIT=0` (`ee172b7  made for`), `SDK_PIN=ee172b7b26ebc080a62d0914363e5e3c4de68c84`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed `ports/artifacts/artifacts.hmod` (`package-deployed.txt`); `verify-sdk-package.py artifacts` -> `1/1 package(s) verified` (`package matches the tree`, `tests 100 passed, 0 failed`, `clippy 0 warning(s)`).

**Publish + record cleanup + Cloudflare release validation.** `var/autopilot/changelog-artifacts-0.2.62.txt` names the exact sha256. PR state checked first: `main` = 0.2.60, PR #4154 OPEN. `GITHUB_TOKEN=… python3 var/autopilot/publish.py artifacts 0.2.62` -> **UPDATED PR #4154** (`https://github.com/horizon-rust/horizon-mods/pull/4154`), title `Update artifacts 0.2.62`, asset `artifacts.hmod` 175,160 B sha256 `b96a432120d2c06b921aed46449ff4006f80e4f5a26c9454e0978bda52d2d650`; the branch entry's 0.2.61 `[[versions]]` record was then removed per the review (newest-first kept, nothing else touched), final versions `['0.2.62', '0.2.60', '0.2.59', '0.2.58', '0.2.56', '0.2.55', ...]`. PR body rewritten and a comment posted.
CF_PENDING

**Final gates (all exit 0).** `check-slice.py artifacts --strict --shots`; `check-e2e-logs.py artifacts --strict --shots`; `check-skills.py --notes ports/artifacts --strict`; `check-skills.py --vision` on the report and these notes; `check-skills.py --ci` on the report and these notes; `check-skills.py --cf` on the report and these notes; `verify-sdk-package.py artifacts`.

**Coverage.**

| Family | In 0.2.61 | Evidence |
|---|---|---|
| `item/everlasting_beef.png` = vanilla `item/beef.png` + gold outline (all 108 vanilla pixels unchanged) | 1 vanilla-derived texture | **tested**: own outline only (35 opaque pixels, transparent background), model `layer0 minecraft:item/beef` + `layer1 artifacts:item/everlasting_beef`; `gen_textures.py --check` exit 0; old sha `e09c60e5…` -> new `49b305de…`; scanner 0 matches; registry `texture_review.py` clean; `beef-steak-overlay.png` read-open shows the gold-outlined beef over the vanilla sprite |
| `item/eternal_steak.png` = vanilla `item/cooked_beef.png` + gold outline (all 105 vanilla pixels unchanged) | 1 vanilla-derived texture | **tested**: own outline only (35 opaque pixels, transparent background), model `layer0 minecraft:item/cooked_beef` + `layer1 artifacts:item/eternal_steak`; old sha `9d831710…` -> new `39e1efd2…`; scanner 0 matches; registry `texture_review.py` clean; `beef-steak-overlay.png` read-open shows the gold-outlined steak over the vanilla sprite |
| whole `assets/` tree scan vs 26.4.1 vanilla (33 textures, 4,010 vanilla, 6,484,253 crop windows) | not scanned before | **tested**: `check_vanilla_textures.py --crops-all` exit 0 `PASS: zero vanilla-derived textures`; old 0.2.61 negative control flags the two (exit 1); registry `texture_review.py` on the package `No matching Minecraft textures found.` exit 0 |
| PR #4154 record cleanup (remove the 0.2.61 `[[versions]]` record) | 0.2.61 record present | **tested**: branch entry versions `['0.2.62', '0.2.60', '0.2.59', ...]` verified via GitHub API and PR diff; 0.2.61 removed; no other entry field touched |
| all other items' textures and the carried content | unchanged | unchanged: not touched; the scan found no other vanilla-derived texture |

**Deleted after verdict + hashes.** All 30 PNGs under `ports/_shared/evidence/artifacts/shots-51981278948/` (hashes and per-frame verdicts recorded as text in `visual-verdict.txt`, manifest in `shots-manifest.txt`); zero PNGs remain under `ports/_shared/evidence/artifacts/`.

## Next slice

- **Family:** the Antidote Vessel's wear - upstream's `TriggerBasedDurabilityCategory(100)` (`ItemConfigs.java:111-127`) whose `damagePerActivation` defaults to 1, passed into `CureEffects` (`ModItems.java:384-392`) and applied (with its 2 s cooldown) after an actual cure in `CureEffects.Ticker.wornTick` (`CureEffects.java:42-68`). The gap line is the 0.2.24 coverage row "`artifacts:antidote_vessel` - wear (100), 2 s cooldown after a cure, piglin-loved, broken model | not carried | no wear state (deviation 3)".
- **Why it fits the tier:** the cure half is already proved in game (0.2.24, worn vessel caps a 10 s slowness to 5 s), the effect-capping path already runs in `player_tick_post`/`apply_effects` with the worn off-hand vessel, and the off-hand wear write is proved thirteen times (0.2.48-0.2.61). One pure damage rule, one write at the cure point, no new hook.
- **In-game assertion:** wear the Antidote Vessel, apply a 10 s slowness (`/effect give @s minecraft:slowness 10 0`): `ctl inventory` offhand reads `damage` 1/100 while slowness is capped to 5 s; a carried vessel is untouched; at damage 99 the next cure empties the off hand (broken); `SELFTEST=1` inverts the damage read to `EXIT:1`.
