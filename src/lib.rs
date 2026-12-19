//! Artifacts for Horizon — the SDK package: code and carried content in one `.hmod`.
//!
//! Ported from Artifacts 15.1.3 (ochotonida/artifacts, MIT); see `notes.md` and
//! `FINDINGS.md` for the behaviour and its evidence. The pure rules live in [`runtime`]
//! and are unit-tested by `cargo test`; this file is the glue — the one `impl Hooks`,
//! the artifact equipment [`ItemPart`] and the item keys the rules are translated from.
//!
//! Upstream equips artifacts in its own slots (Curios on 1.21.1) and only a worn artifact
//! grants its effect. The port's one worn slot is the off hand; an artifact merely carried
//! in the inventory grants nothing. Four moments:
//!
//! - `server_about_to_start`: read `config/artifacts.conf`, writing the defaults when it
//!   is absent.
//! - `player_tick_post`: read the server player's worn off hand, apply the three artifacts'
//!   attribute modifiers and cache the loadout the damage hook reads.
//! - `player_inventory_changed`: the same refresh at the moment the player's
//!   inventory actually changes (and at their first check after joining), so
//!   the cache the damage hook reads is not a full tick stale; the tick path
//!   stays, because re-applying every tick also repairs a modifier a respawn
//!   dropped.
//! - the three artifact items' `use_item`: a right click moves the stack into an empty
//!   off hand, the port's one worn slot.
//! - `living_incoming_damage`: the Shock Pendant cancels a lightning hit.
//!
//! The content (`assets/`, `data/`) is declared by this same package, so a requested item
//! key resolves against the mod's own items; the retired bundle's embedded-content
//! injection has no job left.
pub mod runtime;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::OnceLock;

use mod_api::{
    self, ActiveEffect, AttackEntityEvent, AttributeModifier, AttributeOperation, BlockDropsEvent,
    BlockKey, BlockState, BlockUpdateFlags, ConfigFileError, ConfigFiles, ConfigPath,
    DatapackEntry, DatapackField, DatapackFieldKind, DatapackValue, EffectKey, EquipmentSlot,
    FeatureContext, FeatureError, FeatureType, Flow, Hand, Hooks, HostSide, Identifier,
    InteractionResult, ItemKey, ItemPart, ItemStack, LevelHost, LevelRandomHost,
    LivingDamagePostEvent, LivingEntityUseItemFinishEvent, LivingFallEvent,
    LivingIncomingDamageEvent, LoopContext, LootConditionEvent, ModifierLifetime,
    PlayerInventoryChangedEvent, PlayerLoggedOutEvent, PlayerRef, PlayerTickPostEvent, Registrar,
    RegistrationContext, ServerAboutToStartEvent, ServerHost, UseItemEvent,
};

/// The keys the runtime's ids translate to, resolved once at registration.
///
/// The runtime names items by their registry id (`artifacts:feral_claws`), which is what
/// makes it testable without a game; the API identifies a stack's item by [`ItemKey`],
/// which is what a stack answers. This is the translation table, and it is why the worn
/// loadout below only converts the three ids the rules know.
struct Ids {
    bunny_hoppers: ItemKey,
    feral_claws: ItemKey,
    shock_pendant: ItemKey,
    crystal_heart: ItemKey,
    power_glove: ItemKey,
    pocket_piston: ItemKey,
    steadfast_spikes: ItemKey,
    digging_claws: ItemKey,
    cloud_in_a_bottle: ItemKey,
    charm_of_shrinking: ItemKey,
    charm_of_sinking: ItemKey,
    night_vision_goggles: ItemKey,
    scarf_of_invisibility: ItemKey,
    snorkel: ItemKey,
    antidote_vessel: ItemKey,
    obsidian_skull: ItemKey,
    panic_necklace: ItemKey,
    vampiric_glove: ItemKey,
    flame_pendant: ItemKey,
    pickaxe_heater: ItemKey,
    rooted_boots: ItemKey,
    /// The auto-smelt table resolved: (raw material, smelting result) in the
    /// runtime table's order, so an index finds both keys and the result count.
    pickaxe_smelting: [(ItemKey, ItemKey); runtime::PICKAXE_HEATER_SMELTING.len()],
    /// The vanilla effect the goggles grant, resolved once at registration.
    night_vision: EffectKey,
    /// The vanilla effect the scarf grants, resolved once at registration.
    invisibility: EffectKey,
    /// The vanilla effect the snorkel refreshes, resolved once at registration.
    water_breathing: EffectKey,
    /// `#artifacts:antidote_vessel_cancellable` resolved in the runtime list's
    /// order, so the vessel's index matches its effect name.
    antidote_cancellable: [EffectKey; runtime::ANTIDOTE_VESSEL_CANCELLABLE.len()],
    /// The vanilla effect the skull grants after a fire hit.
    fire_resistance: EffectKey,
    /// The vanilla effect the necklace grants after any hit.
    speed: EffectKey,
    everlasting_beef: ItemKey,
    eternal_steak: ItemKey,
}

static IDS: OnceLock<Ids> = OnceLock::new();

impl Ids {
    /// The artifact `key` names, or `None` for any other item.
    fn artifact(&self, key: ItemKey) -> Option<runtime::Artifact> {
        if key == self.bunny_hoppers {
            Some(runtime::Artifact::BunnyHoppers)
        } else if key == self.feral_claws {
            Some(runtime::Artifact::FeralClaws)
        } else if key == self.shock_pendant {
            Some(runtime::Artifact::ShockPendant)
        } else if key == self.crystal_heart {
            Some(runtime::Artifact::CrystalHeart)
        } else if key == self.power_glove {
            Some(runtime::Artifact::PowerGlove)
        } else if key == self.pocket_piston {
            Some(runtime::Artifact::PocketPiston)
        } else if key == self.steadfast_spikes {
            Some(runtime::Artifact::SteadfastSpikes)
        } else if key == self.digging_claws {
            Some(runtime::Artifact::DiggingClaws)
        } else if key == self.cloud_in_a_bottle {
            Some(runtime::Artifact::CloudInABottle)
        } else if key == self.charm_of_shrinking {
            Some(runtime::Artifact::CharmOfShrinking)
        } else if key == self.charm_of_sinking {
            Some(runtime::Artifact::CharmOfSinking)
        } else if key == self.night_vision_goggles {
            Some(runtime::Artifact::NightVisionGoggles)
        } else if key == self.scarf_of_invisibility {
            Some(runtime::Artifact::ScarfOfInvisibility)
        } else if key == self.snorkel {
            Some(runtime::Artifact::Snorkel)
        } else if key == self.antidote_vessel {
            Some(runtime::Artifact::AntidoteVessel)
        } else if key == self.obsidian_skull {
            Some(runtime::Artifact::ObsidianSkull)
        } else if key == self.panic_necklace {
            Some(runtime::Artifact::PanicNecklace)
        } else if key == self.vampiric_glove {
            Some(runtime::Artifact::VampiricGlove)
        } else if key == self.flame_pendant {
            Some(runtime::Artifact::FlamePendant)
        } else if key == self.pickaxe_heater {
            Some(runtime::Artifact::PickaxeHeater)
        } else if key == self.rooted_boots {
            Some(runtime::Artifact::RootedBoots)
        } else {
            None
        }
    }

    /// Whether `key` names one of the two everlasting foods, whose eating
    /// wears the stack instead of using it up.
    fn is_everlasting_food(&self, key: ItemKey) -> bool {
        key == self.everlasting_beef || key == self.eternal_steak
    }
}

/// A fall landing recorded by `living_fall` (which is handed no host) for
/// the tick glue to resolve once the landing's damage outcome is known.
struct PendingFall {
    distance: f64,
    multiplier: f32,
    /// Set at the first tick after recording; resolved at the second, so a
    /// fall-damage event from the landing tick is already on record.
    ready: bool,
}

/// The server settings in force and the loadout cache the static damage hook reads.
#[derive(Default)]
struct State {
    config: runtime::ServerConfig,
    /// Which artifacts each player wears, keyed by the entity id the damage hook names.
    /// Refreshed at the end of every server player tick.
    worn: BTreeMap<i32, runtime::Loadout>,
    /// Landings awaiting resolution, keyed by entity id.
    pending_falls: BTreeMap<i32, PendingFall>,
    /// Entities that took fall damage since their last resolution.
    fall_hurt: BTreeSet<i32>,
    /// Retaliation cooldown ticks left per wearer entity id.
    retaliation_cooldown: BTreeMap<i32, i32>,
    /// Struck attackers awaiting execution at the wearer's next tick:
    /// wearer entity id -> attacker entity id.
    pending_strikes: BTreeMap<i32, i32>,
    /// Wearers hurt by fire since their last tick, awaiting the
    /// Obsidian Skull resolution (the damage hook is handed no entity host).
    pending_fire_hits: BTreeSet<i32>,
    /// Wearers hurt since their last tick, awaiting the Panic Necklace
    /// resolution (the same no-entity-host reason).
    pending_panic_hits: BTreeSet<i32>,
    /// Vampiric Glove absorptions awaiting the wearer's next tick: wearer
    /// entity id -> the damage each landed hit dealt (the heal and its roll
    /// are resolved there, where a level random is available).
    pending_absorptions: BTreeMap<i32, Vec<f32>>,
    /// The victim's health just before a wearer's swing, keyed by
    /// (attacker, victim) entity id: `attack_entity` is where both the target
    /// and a host that can read its health are in hand, and the absorption
    /// clamps the hit's damage to the health it actually took.
    attack_health: BTreeMap<(i32, i32), f32>,
    /// Wearers hit by a living attacker since their last tick, awaiting the
    /// Flame Pendant resolution (the damage hook is handed no entity host):
    /// wearer entity id -> attacker entity id.
    pending_flame_hits: BTreeMap<i32, i32>,
    /// Flame Pendant cooldown ticks left per wearer entity id.
    flame_cooldown: BTreeMap<i32, i32>,
}

/// The one mod instance: the macro boxes one `Default` for the session, and `Hooks` is
/// `Send + Sync`, so the state is behind a `Mutex`.
#[derive(Default)]
struct Mod {
    state: Mutex<State>,
}

impl Mod {
    /// Record a retaliation candidate for one hit this hook did not cancel:
    /// a player wearing the pendant, hurt by another living entity (the
    /// source's causing id). The roll itself happens in `player_tick_post`
    /// (`execute_pending_strike`): this hook's level random can answer
    /// `None` where the hit level is not authoritative, which would silently
    /// skip every roll; the tick's `LevelRef` random is the server stream.
    fn maybe_roll_retaliation(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &LivingIncomingDamageEvent<'_>,
        worn: &runtime::Loadout,
        config: &runtime::ServerConfig,
    ) {
        if event.kind != "minecraft:player"
            || !config.shock_pendant_enabled
            || !worn.has(runtime::Artifact::ShockPendant)
        {
            return;
        }
        let attacker = event.source.causing;
        if attacker == 0 || attacker == event.entity {
            return;
        }
        self.state()
            .pending_strikes
            .entry(event.entity)
            .or_insert(attacker);
    }

    /// The state, for one short read or write that calls no host method.
    fn state(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .expect("the artifacts state lock is held for one short read or write")
    }

    /// Resolve one recorded landing for `key`: two ticks after `living_fall`
    /// saw it, wear the worn Bunny Hoppers iff the fall was survived
    /// undamaged past the upstream threshold (`runtime::fall_wear_applies`),
    /// breaking the stack at max damage. The two-phase wait means a
    /// fall-damage event from the landing tick is already on record.
    fn resolve_pending_fall(
        &self,
        host: &mut dyn ServerHost,
        ids: &Ids,
        player: PlayerRef,
        key: i32,
    ) {
        let resolved = {
            let mut state = self.state();
            match state.pending_falls.get_mut(&key) {
                None => {
                    state.fall_hurt.remove(&key);
                    None
                }
                Some(pending) if !pending.ready => {
                    pending.ready = true;
                    None
                }
                Some(_) => state
                    .pending_falls
                    .remove(&key)
                    .map(|pending| (pending.distance, pending.multiplier)),
            }
        };
        let Some((distance, multiplier)) = resolved else {
            return;
        };
        if self.state().fall_hurt.remove(&key) {
            return;
        }
        let config = self.state().config.clone();
        if !config.bunny_hoppers_enabled {
            return;
        }
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        let Some(stack) = living.equipment(&*host, EquipmentSlot::OffHand) else {
            return;
        };
        if stack.item() != ids.bunny_hoppers {
            return;
        }
        let safe_fall = living
            .attribute_value(&*host, "minecraft:safe_fall_distance")
            .unwrap_or(
                runtime::VANILLA_SAFE_FALL_DISTANCE + config.bunny_hoppers_safe_fall_distance_bonus,
            );
        let fall_multiplier = living
            .attribute_value(&*host, "minecraft:fall_damage_multiplier")
            .unwrap_or(1.0 + config.bunny_hoppers_fall_damage_multiplier);
        if !runtime::fall_wear_applies(distance, safe_fall, multiplier, fall_multiplier, false) {
            return;
        }
        if runtime::breaks_after_fall(stack.damage()) {
            let _ = living.set_equipment(host, EquipmentSlot::OffHand, None);
        } else {
            let mut next = stack.clone();
            next.set_damage(runtime::damage_after_fall(stack.damage()));
            let _ = living.set_equipment(host, EquipmentSlot::OffHand, Some(next));
        }
    }

    /// Apply the Obsidian Skull's effect for one fire hit recorded by
    /// `living_incoming_damage` (which is handed no entity host): upstream's
    /// `PostDamageEffect` adds FIRE_RESISTANCE (level 1, `fireResistanceDuration`)
    /// after a hit in `#minecraft:is_fire`, and `PostDamageCooldown` starts the
    /// item's 60 s cooldown, both while the skull is worn. The pin's use path
    /// skips an item on cooldown, so the in-game leg reads the cooldown through
    /// a right click.
    fn resolve_pending_fire_hit(
        &self,
        host: &mut dyn ServerHost,
        ids: &Ids,
        player: PlayerRef,
        key: i32,
        worn: &runtime::Loadout,
    ) {
        if !self.state().pending_fire_hits.remove(&key) {
            return;
        }
        let config = self.state().config.clone();
        if !runtime::obsidian_skull_active(worn, &config) {
            return;
        }
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        let effect = ActiveEffect::new(
            ids.fire_resistance,
            runtime::fire_resistance_duration_ticks(config.obsidian_skull_fire_resistance_duration),
            runtime::OBSIDIAN_SKULL_AMPLIFIER,
            false,
            true,
            true,
        );
        let _ = living.add_effect(host, &effect);
        let Some(stack) = living.equipment(&*host, EquipmentSlot::OffHand) else {
            return;
        };
        if stack.item() != ids.obsidian_skull {
            return;
        }
        let group = host.item_cooldown_group(&stack);
        let _ = player.set_item_cooldown(
            &mut *host,
            &group,
            runtime::hurt_cooldown_ticks(config.obsidian_skull_cooldown),
        );
    }

    /// Apply the Panic Necklace's effect for one hit recorded by
    /// `living_incoming_damage` (which is handed no entity host): upstream's
    /// `PostDamageEffect` adds SPEED (level `speedLevel`, `speedDuration`)
    /// after any damage, and `PostDamageCooldown` starts the item's 2 s
    /// cooldown, both while the necklace is worn. The pin's use path skips an
    /// item on cooldown, so the in-game leg reads the cooldown through a
    /// right click.
    fn resolve_pending_panic_hit(
        &self,
        host: &mut dyn ServerHost,
        ids: &Ids,
        player: PlayerRef,
        key: i32,
        worn: &runtime::Loadout,
    ) {
        if !self.state().pending_panic_hits.remove(&key) {
            return;
        }
        let config = self.state().config.clone();
        if !runtime::panic_necklace_active(worn, &config) {
            return;
        }
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        if runtime::panic_necklace_grants_speed(worn, &config) {
            let effect = ActiveEffect::new(
                ids.speed,
                runtime::panic_necklace_speed_duration_ticks(config.panic_necklace_speed_duration),
                runtime::panic_necklace_speed_amplifier(config.panic_necklace_speed_level),
                false,
                true,
                true,
            );
            let _ = living.add_effect(host, &effect);
        }
        let Some(stack) = living.equipment(&*host, EquipmentSlot::OffHand) else {
            return;
        };
        if stack.item() != ids.panic_necklace {
            return;
        }
        let group = host.item_cooldown_group(&stack);
        let _ = player.set_item_cooldown(
            &mut *host,
            &group,
            runtime::panic_necklace_hurt_cooldown_ticks(config.panic_necklace_cooldown),
        );
    }

    /// Resolve one Flame Pendant hit recorded by `living_incoming_damage`:
    /// upstream's `RetaliationEffect` rolls `strikeChance`, then
    /// `FireEffect.applyEffect` ignites a non-fire-immune, attackable attacker
    /// for `fireDuration` seconds and (when enabled) grants the wearer
    /// FIRE_RESISTANCE for the same duration, after which the item goes on its
    /// cooldown. Deferred to the wearer's tick for the Shock Pendant's reason
    /// (the static hook's level random can answer `None`). The wear
    /// (`TriggerBasedDurabilityCategory(120)`) is not carried: deviation 3.
    fn resolve_pending_flame_hit(
        &self,
        host: &mut dyn ServerHost,
        ids: &Ids,
        player: PlayerRef,
        key: i32,
        worn: &runtime::Loadout,
    ) {
        {
            let mut state = self.state();
            if let Some(cooldown) = state.flame_cooldown.get_mut(&key) {
                *cooldown = (*cooldown - 1).max(0);
            }
            if state.flame_cooldown.get(&key) == Some(&0) {
                state.flame_cooldown.remove(&key);
            }
        }
        let Some(attacker_id) = self.state().pending_flame_hits.remove(&key) else {
            return;
        };
        if self.state().flame_cooldown.contains_key(&key) {
            return;
        }
        let config = self.state().config.clone();
        if !runtime::flame_pendant_active(worn, &config) {
            return;
        }
        let Some(level) = player.level(&*host) else {
            return;
        };
        let Some(roll) = level.with_random(host, |random| {
            use mod_api::RandomSource;
            random.next_double()
        }) else {
            return;
        };
        let Ok(attacker_u32) = u32::try_from(attacker_id) else {
            return;
        };
        let Some(attacker) = host.entity(attacker_u32) else {
            return;
        };
        let Some(attacker_living) = host.living(attacker) else {
            return;
        };
        // Upstream's `attacker.attackable()` is "alive and not invulnerable";
        // `fireImmune` is the pin's own predicate.
        let fire_immune = attacker.fire_immune(&*host).unwrap_or(true);
        let attackable = attacker_living.alive(&*host).unwrap_or(false)
            && !attacker.permanently_invulnerable(&*host).unwrap_or(false);
        if !runtime::flame_pendant_ignites(
            roll,
            config.flame_pendant_strike_chance,
            fire_immune,
            attackable,
            config.flame_pendant_fire_duration,
        ) {
            return;
        }
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        let Some(stack) = living.equipment(&*host, EquipmentSlot::OffHand) else {
            return;
        };
        if stack.item() != ids.flame_pendant {
            return;
        }
        let ticks = runtime::flame_pendant_fire_ticks(config.flame_pendant_fire_duration);
        if config.flame_pendant_grant_fire_resistance {
            let effect = ActiveEffect::new(
                ids.fire_resistance,
                ticks,
                runtime::FLAME_PENDANT_AMPLIFIER,
                false,
                false,
                true,
            );
            let _ = living.add_effect(host, &effect);
        }
        if attacker.set_remaining_fire_ticks(&mut *host, ticks) {
            let cooldown = runtime::flame_pendant_cooldown_ticks(config.flame_pendant_cooldown);
            self.state().flame_cooldown.insert(key, cooldown);
            // Upstream's `slot.addCooldown(cooldown * 20)`: the item's own
            // cooldown, read in game through the right-click equip path.
            let group = host.item_cooldown_group(&stack);
            let _ = player.set_item_cooldown(&mut *host, &group, cooldown);
        }
    }

    /// Resolve the Vampiric Glove hits recorded for one wearer by
    /// `living_damage_post`: roll each hit against `absorptionChance` on the
    /// wearer's level random and heal `min(maxHealingPerHit,
    /// absorptionRatio * damage dealt)`. Upstream rolls the victim's random
    /// and heals in the same moment it absorbs (`ArtifactHooks.absorbDamage`);
    /// the roll is deferred here for the retaliation strike's reason (the
    /// static damage hook's level random can answer `None`, the tick's level
    /// random is the server stream), and the heal follows the recorded,
    /// already-landed hit rather than the current loadout.
    fn resolve_pending_absorptions(&self, host: &mut dyn ServerHost, player: PlayerRef, key: i32) {
        let Some(hits) = self.state().pending_absorptions.remove(&key) else {
            return;
        };
        let config = self.state().config.clone();
        let Some(level) = player.level(&*host) else {
            return;
        };
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        for dealt in hits {
            let Some(roll) = level.with_random(host, |random| {
                use mod_api::RandomSource;
                random.next_double()
            }) else {
                return;
            };
            if !runtime::absorption_fires(roll, config.vampiric_glove_absorption_chance) {
                continue;
            }
            let healing = runtime::healing_for(
                dealt,
                config.vampiric_glove_absorption_ratio,
                config.vampiric_glove_max_healing_per_hit,
            );
            if healing > 0.0 {
                let _ = living.heal(host, healing);
            }
        }
    }

    /// Tick the wearer's retaliation cooldown down one player tick, roll a
    /// recorded strike candidate against it, and execute on a win:
    /// lightning at the attacker, the 40-tick cooldown, then 1 wear on the
    /// worn pendant (breaking it at max damage) — upstream's activation
    /// (`RetaliationEffect.java:32-40`, `LightningEffect.java:27-38`). A
    /// candidate that loses the roll, lands on cooldown, or cannot be
    /// applied (pendant or attacker gone, level refuses the strike) wears
    /// nothing and sets no cooldown, as upstream only cools down and
    /// damages the item when the effect applied.
    fn execute_pending_strike(
        &self,
        host: &mut dyn ServerHost,
        ids: &Ids,
        player: PlayerRef,
        key: i32,
    ) {
        {
            let mut state = self.state();
            if let Some(cooldown) = state.retaliation_cooldown.get_mut(&key) {
                *cooldown = (*cooldown - 1).max(0);
            }
            if state.retaliation_cooldown.get(&key) == Some(&0) {
                state.retaliation_cooldown.remove(&key);
            }
        }
        let Some(attacker_id) = self.state().pending_strikes.remove(&key) else {
            return;
        };
        if self.state().retaliation_cooldown.contains_key(&key) {
            return;
        }
        if !self.state().config.shock_pendant_enabled {
            return;
        }
        let Some(level) = player.level(&*host) else {
            return;
        };
        let Some(mut random) = level.random(host) else {
            return;
        };
        use mod_api::RandomSource;
        let roll = random.next_double();
        let _ = level.set_random(host, random);
        if !runtime::retaliation_fires(roll, 0) {
            return;
        }
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        let Some(stack) = living.equipment(&*host, EquipmentSlot::OffHand) else {
            return;
        };
        if stack.item() != ids.shock_pendant {
            return;
        }
        let Ok(attacker_u32) = u32::try_from(attacker_id) else {
            return;
        };
        let Some(attacker) = host.entity(attacker_u32) else {
            return;
        };
        let Some(pos) = attacker.position(&*host) else {
            return;
        };
        let point = [pos[0].floor() + 0.5, pos[1].floor(), pos[2].floor() + 0.5];
        if !level.strike_lightning(host, point, false) {
            return;
        }
        self.state()
            .retaliation_cooldown
            .insert(key, runtime::SHOCK_PENDANT_COOLDOWN_TICKS);
        if runtime::breaks_after_activation(stack.damage()) {
            let _ = living.set_equipment(host, EquipmentSlot::OffHand, None);
        } else {
            let mut next = stack.clone();
            next.set_damage(runtime::damage_after_activation(stack.damage()));
            let _ = living.set_equipment(host, EquipmentSlot::OffHand, Some(next));
        }
    }
}

/// The artifact's own behaviour: attached to each of the three items as a Part, so the
/// game calls it only for a stack of one of them (the retired bundle's global `use_item`
/// helper had to compare the stack itself).
struct ArtifactPart;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Resolve the three item keys and attach the equipment Part to each item. The items
    /// are declared by this same package, and a requested key is validated after all
    /// declarations, so a missing item refuses the mod instead of failing silently.
    fn register(&self, r: &mut dyn Registrar, _context: &RegistrationContext) {
        let ids = Ids {
            bunny_hoppers: r.item_key(runtime::Artifact::BunnyHoppers.item_id()),
            feral_claws: r.item_key(runtime::Artifact::FeralClaws.item_id()),
            shock_pendant: r.item_key(runtime::Artifact::ShockPendant.item_id()),
            crystal_heart: r.item_key(runtime::Artifact::CrystalHeart.item_id()),
            power_glove: r.item_key(runtime::Artifact::PowerGlove.item_id()),
            pocket_piston: r.item_key(runtime::Artifact::PocketPiston.item_id()),
            steadfast_spikes: r.item_key(runtime::Artifact::SteadfastSpikes.item_id()),
            digging_claws: r.item_key(runtime::Artifact::DiggingClaws.item_id()),
            cloud_in_a_bottle: r.item_key(runtime::Artifact::CloudInABottle.item_id()),
            charm_of_shrinking: r.item_key(runtime::Artifact::CharmOfShrinking.item_id()),
            charm_of_sinking: r.item_key(runtime::Artifact::CharmOfSinking.item_id()),
            night_vision_goggles: r.item_key(runtime::Artifact::NightVisionGoggles.item_id()),
            scarf_of_invisibility: r.item_key(runtime::Artifact::ScarfOfInvisibility.item_id()),
            snorkel: r.item_key(runtime::Artifact::Snorkel.item_id()),
            antidote_vessel: r.item_key(runtime::Artifact::AntidoteVessel.item_id()),
            obsidian_skull: r.item_key(runtime::Artifact::ObsidianSkull.item_id()),
            panic_necklace: r.item_key(runtime::Artifact::PanicNecklace.item_id()),
            vampiric_glove: r.item_key(runtime::Artifact::VampiricGlove.item_id()),
            flame_pendant: r.item_key(runtime::Artifact::FlamePendant.item_id()),
            pickaxe_heater: r.item_key(runtime::Artifact::PickaxeHeater.item_id()),
            rooted_boots: r.item_key(runtime::Artifact::RootedBoots.item_id()),
            pickaxe_smelting: runtime::PICKAXE_HEATER_SMELTING
                .map(|(raw, result, _)| (r.item_key(raw), r.item_key(result))),
            night_vision: r.effect_key(runtime::NIGHT_VISION_GOGGLES_EFFECT_ID),
            invisibility: r.effect_key(runtime::SCARF_OF_INVISIBILITY_EFFECT_ID),
            water_breathing: r.effect_key(runtime::SNORKEL_EFFECT_ID),
            antidote_cancellable: runtime::ANTIDOTE_VESSEL_CANCELLABLE.map(|id| r.effect_key(id)),
            fire_resistance: r.effect_key(runtime::OBSIDIAN_SKULL_EFFECT_ID),
            speed: r.effect_key(runtime::PANIC_NECKLACE_EFFECT_ID),
            everlasting_beef: r.item_key(runtime::EVERLASTING_BEEF_ID),
            eternal_steak: r.item_key(runtime::ETERNAL_STEAK_ID),
        };
        r.item_part(ids.bunny_hoppers, ArtifactPart);
        r.item_part(ids.feral_claws, ArtifactPart);
        r.item_part(ids.shock_pendant, ArtifactPart);
        r.item_part(ids.crystal_heart, ArtifactPart);
        r.item_part(ids.power_glove, ArtifactPart);
        r.item_part(ids.pocket_piston, ArtifactPart);
        r.item_part(ids.steadfast_spikes, ArtifactPart);
        r.item_part(ids.digging_claws, ArtifactPart);
        r.item_part(ids.cloud_in_a_bottle, ArtifactPart);
        r.item_part(ids.charm_of_shrinking, ArtifactPart);
        r.item_part(ids.charm_of_sinking, ArtifactPart);
        r.item_part(ids.night_vision_goggles, ArtifactPart);
        r.item_part(ids.scarf_of_invisibility, ArtifactPart);
        r.item_part(ids.snorkel, ArtifactPart);
        r.item_part(ids.antidote_vessel, ArtifactPart);
        r.item_part(ids.obsidian_skull, ArtifactPart);
        r.item_part(ids.panic_necklace, ArtifactPart);
        r.item_part(ids.vampiric_glove, ArtifactPart);
        r.item_part(ids.flame_pendant, ArtifactPart);
        r.item_part(ids.pickaxe_heater, ArtifactPart);
        r.item_part(ids.rooted_boots, ArtifactPart);
        let _ = IDS.set(ids);

        // The campsite feature type: every block its carried config names is
        // resolved once here, because a placement cannot turn a string into a
        // key. The schema is what the game decodes campsite.json against.
        let keys = CAMPSITE_BLOCKS
            .iter()
            .map(|id| (*id, r.block_key(id)))
            .collect();
        r.register_feature_type(
            runtime::CAMPSITE_FEATURE_NAME,
            campsite_schema(),
            Campsite { keys },
        );
    }

    /// The server is about to open its worlds: read `config/artifacts.conf`, writing the
    /// upstream defaults when the file is absent.
    fn server_about_to_start(
        &self,
        host: &mut dyn ServerHost,
        _event: &mut ServerAboutToStartEvent,
    ) {
        let config = load_config(host.config_files());
        self.state().config = config;
    }

    /// The end of a player's server tick: rebuild the loadout from the inventory they
    /// carry, set or remove each artifact's attribute modifiers, and remember the loadout
    /// for `living_incoming_damage`, which is handed the level only and cannot read an
    /// inventory.
    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        // The hook runs on both logical sides; only the server owns the inventory and may
        // write an attribute, so a client-side tick has nothing to do.
        let HostSide::Server(host) = host else {
            return;
        };
        let Some(ids) = IDS.get() else {
            return;
        };
        let player = event.player;
        let worn = worn(host, ids, player);
        let config = self.state().config.clone();
        apply_attributes(host, player, &worn, &config);
        apply_effects(host, player, &worn, &config);
        apply_rooted_boots(host, player, &worn, &config);
        // The damage hook names the entity as an `i32`; a handle's id is the same number.
        if let Ok(key) = i32::try_from(player.entity().id()) {
            self.state().worn.insert(key, worn);
            self.execute_pending_strike(host, ids, player, key);
            self.resolve_pending_fall(host, ids, player, key);
            self.resolve_pending_fire_hit(host, ids, player, key, &worn);
            self.resolve_pending_panic_hit(host, ids, player, key, &worn);
            self.resolve_pending_flame_hit(host, ids, player, key, &worn);
            self.resolve_pending_absorptions(host, player, key);
        }
    }

    /// The player's inventory changed (the 41 `Inventory` slots, heard at
    /// vanilla's inventory-change check and at their first check after
    /// joining): refresh the worn loadout, the attribute modifiers and the
    /// damage hook's cache now, instead of at the next tick. The modifiers
    /// are still re-applied every tick, so a modifier lost to a respawn is
    /// repaired there; this hook only removes the cache's stale window.
    fn player_inventory_changed(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerInventoryChangedEvent<'_>,
    ) {
        let Some(ids) = IDS.get() else {
            return;
        };
        let Some(player) = host.player(event.player) else {
            return;
        };
        let worn = runtime::worn_from_inventory_changed(
            event.stacks.iter().enumerate().filter_map(|(slot, stack)| {
                let stack = stack.as_ref()?;
                let slot = u32::try_from(slot).ok()?;
                ids.artifact(stack.item())
                    .map(|artifact| (slot, artifact, stack.count()))
            }),
        );
        let config = self.state().config.clone();
        apply_attributes(host, player, &worn, &config);
        apply_effects(host, player, &worn, &config);
        if let Ok(key) = i32::try_from(player.entity().id()) {
            self.state().worn.insert(key, worn);
        }
    }

    /// An item use ran its time (`LivingEntityUseItemEvent.Finish`): for the
    /// everlasting foods, upstream eats the food without using the stack up
    /// (`INFINITE_CONSUMABLE`), wears it by `damageWhenConsumed` (1) and puts
    /// it on its 15 s use cooldown (26.3 `ModItems.java:131-147`,
    /// `ItemConfigs.EverlastingFood`). The finish hook's `result` is what the
    /// engine hands back, so replacing it with the worn stack is the
    /// infinite-consumable write; the game skips a use whose item is on
    /// cooldown, which refuses the next eat until the cooldown runs out.
    fn living_entity_use_item_finish(
        &self,
        host: HostSide,
        event: &mut LivingEntityUseItemFinishEvent<'_>,
    ) {
        let HostSide::Server(host) = host else {
            return;
        };
        // Only a player eats; a mob's use has no everlasting food in it.
        if event.entity.is_some() {
            return;
        }
        let Some(ids) = IDS.get() else {
            return;
        };
        if !ids.is_everlasting_food(event.stack.item()) {
            return;
        }
        let mut next = event.stack.clone();
        next.set_damage(runtime::damage_after_eating(event.stack.damage()));
        // The eat that wears the last point breaks the stack (durability
        // 320): the hand is left empty, not holding a spent 320/320 stack.
        *event.result = if runtime::breaks_after_eating(event.stack.damage()) {
            None
        } else {
            Some(next)
        };
        if let Some(player) = host.players().acting_player() {
            let group = host.item_cooldown_group(event.stack);
            let _ =
                player.set_item_cooldown(&mut *host, &group, runtime::EVERLASTING_COOLDOWN_TICKS);
        }
    }

    /// The acting player attacks an entity (`AttackEntityEvent`, once in
    /// reach): while the Feral Claws are worn in the off hand they take
    /// `damagePerAttack` (1) durability per landed melee attack
    /// (`ModItems.java:465`, `ItemConfigs.java:497,1362-1368`), and the blow
    /// that wears the last point breaks them — the off hand is emptied, never
    /// left holding a spent 1500/1500 stack. A merely held or carried claws
    /// stack is not worn and takes nothing. Recorded deviation: upstream's
    /// `canBeDamaged=false` default and indestructible clamp-at-1499 are not
    /// carried (see notes.md). While the Vampiric Glove is worn, the same
    /// swing records the target's health for the absorption clamp: this is
    /// the only hit-side hook that is handed both the target and a host that
    /// can read it.
    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        if event.cancelled {
            return Flow::Continue;
        }
        let Some(ids) = IDS.get() else {
            return Flow::Continue;
        };
        let Some(player) = host.players().acting_player() else {
            return Flow::Continue;
        };
        let Some(living) = host.living(player.entity()) else {
            return Flow::Continue;
        };
        let Some(stack) = living.equipment(&*host, EquipmentSlot::OffHand) else {
            return Flow::Continue;
        };
        let config = self.state().config.clone();
        if config.feral_claws_enabled && stack.item() == ids.feral_claws {
            if runtime::breaks_after_attack(stack.damage()) {
                let _ = living.set_equipment(host, EquipmentSlot::OffHand, None);
            } else {
                let mut next = stack.clone();
                next.set_damage(runtime::damage_after_attack(stack.damage()));
                let _ = living.set_equipment(host, EquipmentSlot::OffHand, Some(next));
            }
        }
        if config.vampiric_glove_enabled
            && stack.item() == ids.vampiric_glove
            && let (Ok(target), Ok(attacker)) = (
                u32::try_from(event.entity),
                i32::try_from(player.entity().id()),
            )
            && let Some(target) = host.entity(target)
            && let Some(target) = host.living(target)
            && let Some(health) = target.health(&*host)
        {
            self.state()
                .attack_health
                .insert((attacker, event.entity), health);
        }
        Flow::Continue
    }

    /// A hit landed with its final values (`LivingDamageEvent.Post`): record
    /// a Vampiric Glove absorption for a wearer whose melee attack dealt it.
    /// Upstream absorbs just before the health write
    /// (`ArtifactHooks.beforeLivingDamaged` -> `absorbDamage`), clamping the
    /// damage to the health the victim had left; the static damage hook is
    /// handed no entity host, so the heal itself is resolved at the wearer's
    /// next tick (see `resolve_pending_absorptions`).
    fn living_damage_post(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePostEvent<'_>,
    ) {
        let source = event.source;
        if !runtime::is_melee_attack(source.damage_type, source.direct, source.causing) {
            return;
        }
        let attacker = source.causing;
        if attacker == event.entity {
            return;
        }
        let worn = self
            .state()
            .worn
            .get(&attacker)
            .copied()
            .unwrap_or_default();
        let config = self.state().config.clone();
        if !runtime::vampiric_glove_active(&worn, &config) {
            return;
        }
        let health_before = self.state().attack_health.remove(&(attacker, event.entity));
        let dealt = runtime::damage_dealt(
            event.container.health_damage(),
            health_before.unwrap_or(event.container.health_damage()),
        );
        if dealt <= 0.0 {
            return;
        }
        self.state()
            .pending_absorptions
            .entry(attacker)
            .or_default()
            .push(dealt);
    }

    /// A living entity is about to handle a fall: record a player's landing
    /// (distance and multiplier as this hook observes them) for
    /// `player_tick_post` to resolve. The hook is handed no host, so nothing
    /// is worn here; a cancelled fall records nothing.
    fn living_fall(&self, _context: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        if event.cancelled || event.kind != "minecraft:player" {
            return Flow::Continue;
        }
        if let Ok(key) = i32::try_from(event.entity) {
            self.state().pending_falls.insert(
                key,
                PendingFall {
                    distance: event.distance,
                    multiplier: event.multiplier,
                    ready: false,
                },
            );
        }
        Flow::Continue
    }

    /// A hit is about to land on `event.entity`: cancel a lightning hit on a player whose
    /// loadout has the Shock Pendant. Upstream makes the wearer invulnerable to
    /// `#minecraft:is_lightning` (`LivingEntityMixin.java:14-20`), which is what a cancel
    /// does here — no damage, hurt sound, knockback, cooldown or statistics.
    fn living_incoming_damage(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        if event.cancelled {
            return Flow::Continue;
        }
        // A fall that dealt damage was not survived: the tick resolution of
        // the recorded landing reads this mark and wears nothing.
        if event.source.damage_type == "minecraft:fall" {
            self.state().fall_hurt.insert(event.entity);
        }
        let worn = self
            .state()
            .worn
            .get(&event.entity)
            .copied()
            .unwrap_or_default();
        let config = self.state().config.clone();
        if runtime::obsidian_skull_active(&worn, &config)
            && runtime::is_fire(event.source.damage_type)
        {
            self.state().pending_fire_hits.insert(event.entity);
        }
        let blocks = runtime::blocks_damage(&worn, event.kind, event.source.damage_type, &config);
        if !blocks {
            // Upstream applies the post-damage abilities only when the hit
            // lands (ArtifactHooks.beforeLivingDamaged), so a cancelled hit
            // neither grants the speed nor starts the necklace's cooldown.
            if runtime::panic_necklace_active(&worn, &config) {
                self.state().pending_panic_hits.insert(event.entity);
            }
            if runtime::flame_pendant_active(&worn, &config) {
                let attacker = event.source.causing;
                if attacker != 0 && attacker != event.entity {
                    self.state()
                        .pending_flame_hits
                        .insert(event.entity, attacker);
                }
            }
            self.maybe_roll_retaliation(level, event, &worn, &config);
        }
        if blocks { Flow::Cancel } else { Flow::Continue }
    }

    /// A player left: drop the whole loadout cache. A later player can be given the entity
    /// id of one who left, and the next tick of everyone still online refills it.
    fn player_logged_out(&self, _host: &mut dyn ServerHost, _event: &mut PlayerLoggedOutEvent<'_>) {
        self.state().worn.clear();
        self.state().pending_falls.clear();
        self.state().fall_hurt.clear();
        self.state().retaliation_cooldown.clear();
        self.state().pending_strikes.clear();
        self.state().pending_fire_hits.clear();
        self.state().pending_panic_hits.clear();
        self.state().pending_absorptions.clear();
        self.state().attack_health.clear();
        self.state().pending_flame_hits.clear();
        self.state().flame_cooldown.clear();
    }

    /// A loot table rolls a condition of a mod's own kind (`loot_condition`,
    /// the pin's `native_loot_condition`): answer upstream's
    /// `artifacts:config_value`, the per-item generate-as-loot switch the
    /// carried artifact tables gate their entries on. Any other kind keeps the
    /// pin's default (an unclaimed condition fails), which is why the
    /// campsite chest's `artifacts:artifact_rarity_adjusted_chance` pool drops
    /// nothing (notes: blocked, its adjustment has no public spec).
    fn loot_condition(&self, event: &mut LootConditionEvent<'_>) {
        if event.kind != runtime::CONFIG_VALUE_CONDITION {
            return;
        }
        let Some(value) = event.data["value"].as_str() else {
            return;
        };
        let config = self.state().config.clone();
        event.holds = runtime::generates_as_loot(value, &config);
    }

    /// A block broke: when the breaking entity wears an enabled Pickaxe Heater,
    /// an ore's raw-material drops become their smelting result
    /// (`ArtifactHooks.applySmeltOresAbility`, the AUTO_SMELT component). The
    /// wearer is read from the loadout cache the player tick refreshes, keyed
    /// by the breaker entity id, because this hook is handed no inventory. The
    /// smelting experience upstream adds to the block's dropped experience is
    /// not carried: the port's carried recipe table has no level random here.
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        let Some(ids) = IDS.get() else {
            return Flow::Continue;
        };
        let Some(breaker) = event.breaker_entity else {
            return Flow::Continue;
        };
        let Ok(key) = i32::try_from(breaker.id()) else {
            return Flow::Continue;
        };
        let (worn, config) = {
            let state = self.state();
            (state.worn.get(&key).copied(), state.config.clone())
        };
        let Some(worn) = worn else {
            return Flow::Continue;
        };
        if !runtime::pickaxe_heater_active(&worn, &config) {
            return Flow::Continue;
        }
        let block = event.state.block();
        let conventional_ore = level.block_in_tag(block, "c:ores").unwrap_or(false);
        let vanilla_ore = level.block_in_tag(block, "minecraft:ores").unwrap_or(false);
        if !conventional_ore && !vanilla_ore {
            return Flow::Continue;
        }
        for drop in event.drops.iter_mut() {
            let Some(index) = ids
                .pickaxe_smelting
                .iter()
                .position(|(raw, _)| *raw == drop.stack.item())
            else {
                continue;
            };
            let result_count = runtime::PICKAXE_HEATER_SMELTING[index].2;
            if let Some(smelted) = ItemStack::new(
                ids.pickaxe_smelting[index].1,
                runtime::auto_smelted_count(result_count, drop.stack.count()),
            ) {
                drop.stack = smelted;
            }
        }
        Flow::Continue
    }
}

#[mod_api::horizon_part]
impl ItemPart for ArtifactPart {
    /// A player right-clicked this artifact in the main hand: move it into an empty off
    /// hand, the port's one worn slot (`tryEquipFromUse`, audit A2). An occupied off hand
    /// is never replaced and the off hand's own use never moves the main-hand stack, so
    /// nothing is silently overwritten.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let ids = IDS.get()?;
        let artifact = ids.artifact(event.stack.item())?;
        let player = host.player(event.player)?;
        let living = host.living(player.entity())?;
        let off_hand_occupied = living.equipment(&*host, EquipmentSlot::OffHand).is_some();
        if !runtime::equips_from_use(artifact.item_id(), off_hand_occupied) {
            return None;
        }
        // Clear the main hand first: if that write is refused nothing has moved yet, and
        // the off hand was empty a moment ago, so the second write cannot replace a stack.
        if living
            .set_equipment(host, EquipmentSlot::MainHand, None)
            .is_err()
        {
            return None;
        }
        if living
            .set_equipment(host, EquipmentSlot::OffHand, Some(event.stack.clone()))
            .is_err()
        {
            return None;
        }
        Some(InteractionResult::SuccessServer)
    }
}

/// Read `config/artifacts.conf` through the mod's own checked config service, writing the
/// upstream defaults when the file is absent. A refused read keeps the defaults, which is
/// what upstream starts with.
fn load_config(files: &dyn ConfigFiles) -> runtime::ServerConfig {
    let Ok(path) = ConfigPath::new(runtime::CONFIG_FILE) else {
        return runtime::ServerConfig::default();
    };
    match files.read(&path) {
        Ok(bytes) => runtime::parse_config(&String::from_utf8_lossy(&bytes)),
        Err(ConfigFileError::NotFound) => {
            let config = runtime::ServerConfig::default();
            let _ = files.write(&path, runtime::format_config(&config).as_bytes());
            config
        }
        Err(_) => runtime::ServerConfig::default(),
    }
}

/// The artifacts one server player wears: the off hand only, so the same artifact carried in
/// the main inventory or worn in an armour slot grants nothing (`runtime::is_worn_slot`).
fn worn(host: &mut dyn ServerHost, ids: &Ids, player: PlayerRef) -> runtime::Loadout {
    let Some(slots) = player.inventory_slots(host) else {
        return runtime::Loadout::new();
    };
    runtime::worn_from_slots(slots.into_iter().filter_map(|(slot, stack)| {
        ids.artifact(stack.item())
            .map(|artifact| (slot, artifact, stack.count()))
    }))
}

/// Set or remove each artifact's attribute modifier. The pin's modifiers are transient and
/// re-applied every tick, so an artifact taken off or disabled loses its modifier on the next
/// one.
fn apply_attributes(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    worn: &runtime::Loadout,
    config: &runtime::ServerConfig,
) {
    let effects = runtime::attribute_effects(worn, config);
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    for effect in effects {
        // The runtime's ids are the mod's own constants, so a refusal here is a bug in
        // them, not a runtime condition: skip that one modifier and keep the others.
        let Ok(id) = Identifier::parse(effect.id) else {
            continue;
        };
        if effect.present {
            let modifier = AttributeModifier::new(id, effect.amount, operation(effect.operation));
            let _ = living.replace_attribute_modifier(
                host,
                effect.attribute,
                modifier,
                ModifierLifetime::Transient,
            );
        } else {
            let _ = living.remove_attribute_modifier(host, effect.attribute, &id);
        }
    }
}

/// The pin's modifier operation for the runtime's.
fn operation(operation: runtime::Operation) -> AttributeOperation {
    match operation {
        runtime::Operation::AddValue => AttributeOperation::AddValue,
        runtime::Operation::AddMultipliedBase => AttributeOperation::AddMultipliedBase,
        runtime::Operation::AddMultipliedTotal => AttributeOperation::AddMultipliedTotal,
    }
}

/// Grant or withdraw the artifacts' mob effects. While worn and enabled an
/// effect is refreshed every tick at upstream's own parameters (amplifier 0,
/// 219 ticks, no particles, icon on); once it is not, only an instance that
/// matches those parameters and a short remainder is removed, so a potion's
/// effect is left alone (upstream's `onUnequip` rule). The Night Vision
/// Goggles grant night vision, the Scarf of Invisibility invisibility, and the
/// Snorkel water breathing while its `REPLENISHING_AIR` condition holds.
fn apply_effects(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    worn: &runtime::Loadout,
    config: &runtime::ServerConfig,
) {
    let Some(ids) = IDS.get() else {
        return;
    };
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    if runtime::grants_night_vision(worn, config) {
        let effect = ActiveEffect::new(
            ids.night_vision,
            runtime::NIGHT_VISION_GOGGLES_DURATION_TICKS,
            runtime::NIGHT_VISION_GOGGLES_AMPLIFIER,
            false,
            false,
            true,
        );
        let _ = living.add_effect(host, &effect);
    } else {
        let active = living.effect(&*host, ids.night_vision);
        if active.is_some_and(|active| {
            runtime::owns_night_vision_effect(
                active.amplifier,
                active.visible,
                active.show_icon,
                active.duration,
            )
        }) {
            let _ = living.remove_effect(host, ids.night_vision);
        }
    }
    if runtime::grants_invisibility(worn, config) {
        let effect = ActiveEffect::new(
            ids.invisibility,
            runtime::SCARF_OF_INVISIBILITY_DURATION_TICKS,
            runtime::SCARF_OF_INVISIBILITY_AMPLIFIER,
            false,
            false,
            true,
        );
        let _ = living.add_effect(host, &effect);
    } else {
        let active = living.effect(&*host, ids.invisibility);
        if active.is_some_and(|active| {
            runtime::owns_invisibility_effect(
                active.amplifier,
                active.visible,
                active.show_icon,
                active.duration,
            )
        }) {
            let _ = living.remove_effect(host, ids.invisibility);
        }
    }
    // `REPLENISHING_AIR` is upstream's `canBreathe`: without its Origins compat,
    // the player must not be under water. The read is the pin's eye-in-water test.
    let under_water = player.entity().is_under_water(&*host).unwrap_or(false);
    if runtime::grants_water_breathing(worn, config, under_water) {
        let effect = ActiveEffect::new(
            ids.water_breathing,
            runtime::snorkel_duration_ticks(config.snorkel_water_breathing_duration),
            runtime::SNORKEL_AMPLIFIER,
            false,
            false,
            true,
        );
        let _ = living.add_effect(host, &effect);
    } else if !runtime::snorkel_active(worn, config) {
        // While the snorkel is worn under water the effect is meant to tick
        // down, so only an unequip or a disable may withdraw it.
        let active = living.effect(&*host, ids.water_breathing);
        if active.is_some_and(|active| {
            runtime::owns_water_breathing_effect(
                config,
                active.amplifier,
                active.visible,
                active.show_icon,
                active.duration,
            )
        }) {
            let _ = living.remove_effect(host, ids.water_breathing);
        }
    }
    // CureEffects.Ticker.wornTick: every cancellable effect longer than
    // maxEffectDuration is re-applied at the cap with its own flags; a cap of
    // 0 means it is only removed. Its wear and 2 s cooldown are wear-side
    // behaviours the port does not carry (notes deviation 3).
    if runtime::antidote_active(worn, config) {
        let max = config.antidote_vessel_max_effect_duration;
        for effect in living.effects(&*host).unwrap_or_default() {
            let Some(index) = ids
                .antidote_cancellable
                .iter()
                .position(|key| *key == effect.id)
            else {
                continue;
            };
            let Some(duration) = runtime::capped_effect_duration(
                runtime::ANTIDOTE_VESSEL_CANCELLABLE[index],
                effect.duration,
                max,
            ) else {
                continue;
            };
            let _ = living.remove_effect(host, effect.id);
            if duration > 0 {
                let capped = ActiveEffect::new(
                    effect.id,
                    duration,
                    effect.amplifier,
                    effect.ambient,
                    effect.visible,
                    effect.show_icon,
                );
                let _ = living.add_effect(host, &capped);
            }
        }
    }
}

/// Rooted Boots: while worn and enabled, on the ground, needing food, every
/// `max(1, duration) * 20` ticks and standing on a block of
/// `#artifacts:rooted_boots_grass`, replenish one food point and its
/// saturation (`FoodData.eat(1, 0.5F)`), exactly upstream's
/// `ReplenishHungerOnGrass` worn tick. The sound and the post-eating plant
/// growth are not carried (notes.md).
fn apply_rooted_boots(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    worn: &runtime::Loadout,
    config: &runtime::ServerConfig,
) {
    let active = runtime::rooted_boots_active(worn, config);
    if !active {
        return;
    }
    let entity = player.entity();
    let Some(on_ground) = host.entity_on_ground(entity) else {
        return;
    };
    let Some(needs_food) = player.needs_food(&*host) else {
        return;
    };
    let Some(food) = player.food(&*host) else {
        return;
    };
    let Some(tick_count) = host.entity_tick_count(entity) else {
        return;
    };
    let Some(position) = host.entity_position(entity) else {
        return;
    };
    let Some(level) = host.entity_level(entity) else {
        return;
    };
    // `Entity.getBlockStateOn`: the block at the feet, floored just below
    // the position (vanilla's `getOnPos` reads `y - 1.0E-5`).
    let on = [
        position[0].floor() as i32,
        (position[1] - 1.0e-5).floor() as i32,
        position[2].floor() as i32,
    ];
    let on_grass = host
        .level_block_state(level, on)
        .and_then(|state| host.block_in_tag(state.block(), runtime::ROOTED_BOOTS_GRASS_TAG))
        .unwrap_or(false);
    if !runtime::rooted_boots_replenishes(
        active,
        on_ground,
        needs_food,
        on_grass,
        tick_count,
        config.rooted_boots_hunger_replenishing_duration,
    ) {
        return;
    }
    let (food, saturation) = runtime::after_rooted_boots_eat(food.level, food.saturation);
    let _ = player.set_food_level(host, food);
    let _ = player.set_saturation(host, saturation);
}

// ---------- the campsite worldgen feature ----------
//
// `artifacts:campsite` is a feature type of the mod's own (the pin registers
// them since 7ec3f5b). The carried `data/artifacts/worldgen/feature/campsite.json`
// names it; the game decodes that JSON against the schema below and calls
// `place`; this code builds the campsite block by block.
//
// Blocked parts, recorded in notes.md: the chest and barrel loot tables
// (FeatureContext::block_entity is not backed at this pin), the Mimic entity
// (a feature cannot spawn entities), the modded-chest tag pick (a feature
// cannot list a tag's contents) and the placed-feature placement modifiers
// (the SDK registers no placement modifier).

/// Every block id the campsite names, in the carried config or in the layout
/// itself. A placement cannot turn a config string into a [`BlockKey`]
/// ([`Registrar::block_key`] exists at registration only), so the feature
/// resolves this fixed set once, in `register`.
const CAMPSITE_BLOCKS: &[&str] = &[
    // The carried data/artifacts/worldgen/feature/campsite.json.
    "minecraft:anvil",
    "minecraft:black_bed",
    "minecraft:blast_furnace",
    "minecraft:blue_bed",
    "minecraft:brewing_stand",
    "minecraft:brown_bed",
    "minecraft:campfire",
    "minecraft:candle",
    "minecraft:candle_cake",
    "minecraft:cartography_table",
    "minecraft:chipped_anvil",
    "minecraft:cobbled_deepslate_wall",
    "minecraft:cobblestone_wall",
    "minecraft:crafting_table",
    "minecraft:cyan_bed",
    "minecraft:damaged_anvil",
    "minecraft:deepslate_brick_wall",
    "minecraft:fletching_table",
    "minecraft:furnace",
    "minecraft:gray_bed",
    "minecraft:green_bed",
    "minecraft:lantern",
    "minecraft:light_blue_bed",
    "minecraft:light_gray_bed",
    "minecraft:lime_bed",
    "minecraft:magenta_bed",
    "minecraft:oak_planks",
    "minecraft:orange_bed",
    "minecraft:pink_bed",
    "minecraft:potted_bamboo",
    "minecraft:potted_dead_bush",
    "minecraft:potted_red_tulip",
    "minecraft:purple_bed",
    "minecraft:red_bed",
    "minecraft:smithing_table",
    "minecraft:smoker",
    "minecraft:soul_campfire",
    "minecraft:soul_lantern",
    "minecraft:stone_brick_wall",
    "minecraft:white_bed",
    "minecraft:yellow_bed",
    // The layout's own blocks.
    "minecraft:barrel",
    "minecraft:cave_air",
    "minecraft:chest",
    "minecraft:cobbled_deepslate",
    "minecraft:cobblestone",
    "minecraft:trapped_chest",
    "minecraft:tnt",
];

/// The properties a carried campsite block state may set. The pin decodes an
/// object against exactly the fields declared, so the set is the union of the
/// property names the carried JSON uses; one it does not declare leaves that
/// whole feature undecoded (logged by the game).
const CAMPSITE_PROPERTIES: &[&str] = &["candles", "facing", "lit", "signal_fire", "waterlogged"];

/// A block state the campsite config names: a block id and the properties its
/// entry sets.
struct StateSpec {
    id: String,
    properties: Vec<(String, String)>,
}

/// One entry of a weighted block-state provider.
struct WeightedEntry {
    state: StateSpec,
    weight: u32,
}

/// The chest settings the feature reads. `chest_loot_table` is decoded (the
/// schema requires it) but not used: a feature cannot write block entity data
/// at this pin, so the chest is placed without its table (notes: blocked).
struct ChestConfig {
    trapped_chance: f32,
}

/// The campsite's decoded config: every provider, the floor and the chest.
struct CampsiteConfig {
    beds: Vec<WeightedEntry>,
    chest: ChestConfig,
    crafting_stations: Vec<WeightedEntry>,
    decorations: Vec<WeightedEntry>,
    floor: StateSpec,
    furnace_chimneys: Vec<WeightedEntry>,
    furnaces: Vec<WeightedEntry>,
    light_sources: Vec<WeightedEntry>,
    lit_campfires: Vec<WeightedEntry>,
    unlit_campfires: StateSpec,
    unlit_light_sources: Vec<WeightedEntry>,
}

/// The pin's [`FeatureType`] for `artifacts:campsite`.
struct Campsite {
    keys: BTreeMap<&'static str, BlockKey>,
}

impl Campsite {
    /// The block state `spec` names: the default state, or the default with
    /// the entry's properties applied (a property the block lacks, or an
    /// empty value, keeps the default).
    fn resolve(&self, context: &dyn FeatureContext, spec: &StateSpec) -> Option<BlockState> {
        let block = *self.keys.get(spec.id.as_str())?;
        if spec.properties.is_empty() {
            return Some(context.state(block));
        }
        let properties: Vec<(&str, &str)> = spec
            .properties
            .iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        Some(context.state_with(block, &properties))
    }

    /// The default state of `id`, when the carried config names it.
    fn state(&self, context: &dyn FeatureContext, id: &str) -> Option<BlockState> {
        self.keys.get(id).map(|block| context.state(*block))
    }

    /// One weighted draw from `entries`, or `None` when the provider is empty.
    fn weighted(
        &self,
        context: &mut dyn FeatureContext,
        entries: &[WeightedEntry],
    ) -> Option<BlockState> {
        let weights: Vec<u32> = entries.iter().map(|entry| entry.weight).collect();
        let total = i32::try_from(runtime::total_weight(&weights)).ok()?;
        if total < 1 {
            return None;
        }
        let roll = u32::try_from(context.random().next_int_bound(total)).ok()?;
        let index = runtime::weighted_index(&weights, roll)?;
        self.resolve(context, &entries[index].state)
    }

    /// Write one block with the flags a vanilla feature writes.
    fn set(&self, context: &mut dyn FeatureContext, pos: [i32; 3], state: BlockState) -> bool {
        context.set_block(
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        )
    }

    /// The state with its `facing` property set, when the block has one.
    fn with_facing(
        &self,
        context: &dyn FeatureContext,
        state: BlockState,
        facing: runtime::Facing,
    ) -> BlockState {
        match state.property(context.metadata(), "facing") {
            Ok(Some(_)) => state
                .with(context.metadata(), "facing", facing.name())
                .unwrap_or(state),
            _ => state,
        }
    }

    /// Clear the ring around and above the origin to cave air
    /// (`CampsiteFeature.place`'s first loop).
    fn clear_ring(&self, context: &mut dyn FeatureContext, origin: [i32; 3]) -> bool {
        let Some(cave_air) = self.state(context, "minecraft:cave_air") else {
            return false;
        };
        for dy in 0..=2 {
            for pos in runtime::campsite_ring(origin, dy) {
                let Some(state) = context.block(pos) else {
                    return false;
                };
                if !context.is_air(state) {
                    self.set(context, pos, cave_air);
                }
            }
        }
        true
    }

    /// The floor pass (`placeFloor`): floor on non-sturdy ground, cobbled
    /// deepslate/cobblestone on won coin flips over deepslate/stone.
    fn place_floor(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
        config: &CampsiteConfig,
    ) -> bool {
        for pos in runtime::campsite_ring(origin, -1) {
            let Some(state) = context.block(pos) else {
                return false;
            };
            let ground = if context.is_air(state) {
                runtime::FloorGround::Air
            } else {
                match context.metadata().name(state.block()) {
                    Ok("minecraft:deepslate") => runtime::FloorGround::Deepslate,
                    Ok("minecraft:stone") => runtime::FloorGround::Stone,
                    _ => runtime::FloorGround::Other,
                }
            };
            let roll = ground != runtime::FloorGround::Air && context.random().next_boolean();
            match runtime::floor_action(ground, roll) {
                runtime::FloorAction::PlaceFloor => {
                    if let Some(floor) = self.resolve(context, &config.floor) {
                        self.set(context, pos, floor);
                    }
                }
                runtime::FloorAction::ReplaceDeepslate => {
                    if let Some(state) = self.state(context, "minecraft:cobbled_deepslate") {
                        self.set(context, pos, state);
                    }
                }
                runtime::FloorAction::ReplaceStone => {
                    if let Some(state) = self.state(context, "minecraft:cobblestone") {
                        self.set(context, pos, state);
                    }
                }
                runtime::FloorAction::Keep => {}
            }
        }
        true
    }

    /// The campfire at the origin (`placeCampfire`), lit on a 10 % roll.
    fn place_campfire(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
        config: &CampsiteConfig,
    ) -> bool {
        let Some(mut campfire) = self.resolve(context, &config.unlit_campfires) else {
            return false;
        };
        if runtime::roll_below(
            context.random().next_float(),
            runtime::CAMPSITE_LIT_CAMPFIRE_CHANCE,
        ) && let Some(lit) = self.weighted(context, &config.lit_campfires)
        {
            campfire = lit;
        }
        self.set(context, origin, campfire);
        true
    }

    /// A barrel (`placeBarrel`): a random facing, and upstream's loot table
    /// left unwritten (blocked).
    fn place_barrel(&self, context: &mut dyn FeatureContext, pos: [i32; 3]) -> bool {
        let Some(barrel) = self.state(context, "minecraft:barrel") else {
            return false;
        };
        let barrel = if context.random().next_boolean() {
            barrel
                .with(context.metadata(), "facing", "up")
                .unwrap_or(barrel)
        } else {
            let facing = runtime::Facing::from_index(context.random().next_int_bound(4));
            self.with_facing(context, barrel, facing)
        };
        self.set(context, pos, barrel);
        true
    }

    /// The light source above a barrel (`placeLightSource`): nothing on half
    /// the rolls, the unlit provider otherwise, lit on a further 30 % roll.
    fn place_light_source(
        &self,
        context: &mut dyn FeatureContext,
        pos: [i32; 3],
        config: &CampsiteConfig,
    ) {
        if !runtime::roll_below(context.random().next_float(), 0.5) {
            return;
        }
        let Some(mut light) = self.weighted(context, &config.unlit_light_sources) else {
            return;
        };
        if runtime::roll_below(
            context.random().next_float(),
            runtime::CAMPSITE_LIT_LIGHT_SOURCE_CHANCE,
        ) && let Some(lit) = self.weighted(context, &config.light_sources)
        {
            light = lit;
        }
        self.set(context, pos, light);
    }

    /// The bed (`CampsiteFeature.place`'s else branch): head at `pos`, foot
    /// one step back, a barrel beside and a light source above it.
    fn place_bed(
        &self,
        context: &mut dyn FeatureContext,
        pos: [i32; 3],
        direction: runtime::Facing,
        config: &CampsiteConfig,
    ) -> bool {
        let bed_direction = if context.random().next_boolean() {
            direction.clockwise()
        } else {
            direction.counter_clockwise()
        };
        let Some(bed) = self.weighted(context, &config.beds) else {
            return false;
        };
        let head = self
            .with_facing(context, bed, bed_direction)
            .with(context.metadata(), "part", "head")
            .unwrap_or(bed);
        self.set(context, pos, head);
        let foot = self
            .with_facing(context, bed, bed_direction)
            .with(context.metadata(), "part", "foot")
            .unwrap_or(bed);
        self.set(
            context,
            offset(pos, bed_direction.opposite().offset()),
            foot,
        );
        let beside = offset(pos, bed_direction.offset());
        self.place_barrel(context, beside);
        self.place_light_source(context, above(beside), config);
        true
    }

    /// A crafting station (`placeCraftingStation`), faced away from the
    /// origin, with a decoration above on one roll in three.
    fn place_crafting_station(
        &self,
        context: &mut dyn FeatureContext,
        pos: [i32; 3],
        facing: runtime::Facing,
        config: &CampsiteConfig,
    ) -> bool {
        let Some(station) = self.weighted(context, &config.crafting_stations) else {
            return false;
        };
        let station = self.with_facing(context, station, facing);
        self.set(context, pos, station);
        if context.random().next_int_bound(3) == 0
            && let Some(decoration) = self.weighted(context, &config.decorations)
        {
            self.set(context, above(pos), decoration);
        }
        true
    }

    /// A furnace (`placeFurnace`), faced away from the origin, with a chimney
    /// above on half the rolls.
    fn place_furnace(
        &self,
        context: &mut dyn FeatureContext,
        pos: [i32; 3],
        facing: runtime::Facing,
        config: &CampsiteConfig,
    ) -> bool {
        let Some(furnace) = self.weighted(context, &config.furnaces) else {
            return false;
        };
        let furnace = furnace
            .with(context.metadata(), "facing", facing.name())
            .unwrap_or(furnace);
        self.set(context, pos, furnace);
        if context.random().next_boolean()
            && let Some(chimney) = self.weighted(context, &config.furnace_chimneys)
        {
            self.set(context, above(pos), chimney);
        }
        true
    }

    /// The chest (`placeChest`): TNT under it and a trapped chest on the
    /// trapped roll, a plain chest otherwise. Upstream's loot-table write and
    /// its modded-chest tag pick are blocked at this pin (recorded in notes).
    fn place_chest(
        &self,
        context: &mut dyn FeatureContext,
        pos: [i32; 3],
        facing: runtime::Facing,
        config: &CampsiteConfig,
    ) -> bool {
        if runtime::roll_below(context.random().next_float(), config.chest.trapped_chance) {
            if let Some(tnt) = self.state(context, "minecraft:tnt") {
                self.set(context, below(pos), tnt);
            }
            // Upstream draws a random facing for the trapped chest and then
            // overwrites it with the campsite's own; the draw is kept.
            let _drawn = runtime::Facing::from_index(context.random().next_int_bound(4));
            let Some(chest) = self.state(context, "minecraft:trapped_chest") else {
                return false;
            };
            let chest = self.with_facing(context, chest, facing);
            self.set(context, pos, chest);
            return true;
        }
        let Some(chest) = self.state(context, "minecraft:chest") else {
            return false;
        };
        let chest = self.with_facing(context, chest, facing);
        self.set(context, pos, chest);
        true
    }

    /// The whole campsite (`CampsiteFeature.place`).
    fn build(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
        config: &CampsiteConfig,
    ) -> bool {
        if !self.clear_ring(context, origin)
            || !self.place_floor(context, origin, config)
            || !self.place_campfire(context, origin, config)
        {
            return false;
        }

        // The bed-or-barrels line, two blocks out.
        let direction = runtime::Facing::from_index(context.random().next_int_bound(4));
        let pos = direction.move_from(origin, 2);
        if context.random().next_int_bound(3) == 0 {
            // Upstream walks the whole perpendicular line inclusively, so the
            // middle position gets a barrel too, not only the two ends.
            for barrel in runtime::line_positions(
                offset(pos, direction.clockwise().offset()),
                offset(pos, direction.counter_clockwise().offset()),
            ) {
                self.place_barrel(context, barrel);
                if context.random().next_int_bound(3) == 0 {
                    self.place_barrel(context, above(barrel));
                }
            }
        } else {
            self.place_bed(context, pos, direction, config);
        }

        // The machines line: turn, then fill a shuffled three-position line.
        let direction = if context.random().next_boolean() {
            direction.clockwise()
        } else {
            direction.counter_clockwise()
        };
        let pos = direction.move_from(origin, 2);
        let mut positions = runtime::line_positions(
            offset(pos, direction.clockwise().offset()),
            offset(pos, direction.counter_clockwise().offset()),
        );
        runtime::shuffle(&mut positions, |bound| {
            usize::try_from(context.random().next_int_bound(bound as i32)).unwrap_or(0)
        });
        if positions.len() != 3 {
            return false;
        }
        let facing = direction.opposite();
        self.place_crafting_station(context, positions[0], facing, config)
            && self.place_furnace(context, positions[1], facing, config)
            && self.place_chest(context, positions[2], facing, config)
    }
}

impl FeatureType for Campsite {
    /// Place one campsite at `origin`, reading the decoded config.
    ///
    /// # Errors
    /// Never: a config part this port cannot read places nothing
    /// (`Ok(false)`), as a vanilla feature that fails to place does.
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let Some(config) = CampsiteConfig::read(context.config()) else {
            return Ok(false);
        };
        Ok(self.build(context, origin, &config))
    }
}

impl CampsiteConfig {
    /// Decode the parts of the feature's config this port reads. The schema
    /// guarantees the shape; a missing part still answers `None` rather than
    /// panicking.
    fn read(config: &DatapackEntry) -> Option<Self> {
        let chest = object(config.get("chest")?)?;
        let trapped_chance = match field(chest, "trapped_chest_chance") {
            Some(DatapackValue::Float(value)) => *value as f32,
            _ => 0.0,
        };
        Some(Self {
            beds: weighted(config, "beds")?,
            chest: ChestConfig { trapped_chance },
            crafting_stations: weighted(config, "crafting_stations")?,
            decorations: weighted(config, "decorations")?,
            floor: state_spec(config.get("floor")?)?,
            furnace_chimneys: weighted(config, "furnace_chimneys")?,
            furnaces: weighted(config, "furnaces")?,
            light_sources: weighted(config, "light_sources")?,
            lit_campfires: weighted(config, "lit_campfires")?,
            unlit_campfires: state_spec(config.get("unlit_campfires")?)?,
            unlit_light_sources: weighted(config, "unlit_light_sources")?,
        })
    }
}

/// The fields of a decoded JSON object.
fn object(value: &DatapackValue) -> Option<&[(String, DatapackValue)]> {
    match value {
        DatapackValue::Object(fields) => Some(fields),
        _ => None,
    }
}

/// One named field of a decoded object.
fn field<'a>(fields: &'a [(String, DatapackValue)], name: &str) -> Option<&'a DatapackValue> {
    fields
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

/// The block state a decoded state value names.
fn state_spec(value: &DatapackValue) -> Option<StateSpec> {
    let fields = object(value)?;
    let Some(DatapackValue::Text(id)) = field(fields, "id") else {
        return None;
    };
    let mut properties = Vec::new();
    if let Some(DatapackValue::Object(entries)) = field(fields, "properties") {
        for (name, value) in entries {
            if let DatapackValue::Text(value) = value {
                properties.push((name.clone(), value.clone()));
            }
        }
    }
    Some(StateSpec {
        id: id.clone(),
        properties,
    })
}

/// One weighted provider of the config: its entries, in file order.
fn weighted(config: &DatapackEntry, name: &str) -> Option<Vec<WeightedEntry>> {
    let entries = field(object(config.get(name)?)?, "entries")?;
    let DatapackValue::List(entries) = entries else {
        return None;
    };
    let mut out = Vec::with_capacity(entries.len());
    for entry in entries {
        let fields = object(entry)?;
        let state = state_spec(field(fields, "data")?)?;
        let DatapackValue::Int(weight) = field(fields, "weight")? else {
            return None;
        };
        out.push(WeightedEntry {
            state,
            weight: u32::try_from(*weight).ok()?,
        });
    }
    (!out.is_empty()).then_some(out)
}

/// The config schema the game decodes `campsite.json` against: one field per
/// top-level key, every block state as `{id, properties?}`, every provider as
/// `{type, entries: [{data, weight}]}`.
fn campsite_schema() -> Vec<DatapackField> {
    vec![
        DatapackField::required("beds", weighted_kind()),
        DatapackField::required(
            "chest",
            DatapackFieldKind::Object {
                fields: vec![
                    DatapackField::required("chest_loot_table", DatapackFieldKind::Identifier),
                    DatapackField::with_default(
                        "trapped_chest_chance",
                        DatapackFieldKind::Float { min: 0.0, max: 1.0 },
                        DatapackValue::Float(0.0),
                    ),
                ],
                max_len: 512,
            },
        ),
        DatapackField::required("crafting_stations", weighted_kind()),
        DatapackField::required("decorations", weighted_kind()),
        DatapackField::required("floor", state_kind()),
        DatapackField::required("furnace_chimneys", weighted_kind()),
        DatapackField::required("furnaces", weighted_kind()),
        DatapackField::required("light_sources", weighted_kind()),
        DatapackField::required("lit_campfires", weighted_kind()),
        DatapackField::required("unlit_campfires", state_kind()),
        DatapackField::required("unlit_light_sources", weighted_kind()),
    ]
}

/// `{id, properties?}`: the one block-state shape the carried JSON uses.
fn state_kind() -> DatapackFieldKind {
    DatapackFieldKind::Object {
        fields: vec![
            DatapackField::required("id", DatapackFieldKind::Identifier),
            DatapackField::with_default(
                "properties",
                properties_kind(),
                DatapackValue::Object(Vec::new()),
            ),
        ],
        max_len: 512,
    }
}

/// `{<property>: <value>}` over the property names the carried JSON sets.
fn properties_kind() -> DatapackFieldKind {
    DatapackFieldKind::Object {
        fields: CAMPSITE_PROPERTIES
            .iter()
            .map(|name| {
                DatapackField::with_default(
                    name,
                    DatapackFieldKind::Text { max_len: 32 },
                    DatapackValue::Text(String::new()),
                )
            })
            .collect(),
        max_len: 256,
    }
}

/// `{type, entries: [{data, weight}]}`: a weighted block-state provider.
fn weighted_kind() -> DatapackFieldKind {
    DatapackFieldKind::Object {
        fields: vec![
            DatapackField::required("type", DatapackFieldKind::Text { max_len: 64 }),
            DatapackField::required(
                "entries",
                DatapackFieldKind::List {
                    element: Box::new(DatapackFieldKind::Object {
                        fields: vec![
                            DatapackField::required("data", state_kind()),
                            DatapackField::required(
                                "weight",
                                DatapackFieldKind::Int { min: 1, max: 1024 },
                            ),
                        ],
                        max_len: 1024,
                    }),
                    max_len: 64,
                },
            ),
        ],
        max_len: 8192,
    }
}

/// `pos` moved by one block offset.
fn offset(pos: [i32; 3], by: [i32; 3]) -> [i32; 3] {
    [pos[0] + by[0], pos[1] + by[1], pos[2] + by[2]]
}

/// The position one block above.
fn above(pos: [i32; 3]) -> [i32; 3] {
    offset(pos, [0, 1, 0])
}

/// The position one block below.
fn below(pos: [i32; 3]) -> [i32; 3] {
    offset(pos, [0, -1, 0])
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARRIED_CAMPSITE: &str = include_str!("../data/artifacts/worldgen/feature/campsite.json");

    /// The carried `campsite.json` is the gate's subject: every field of it
    /// decodes against the schema the feature registers.
    #[test]
    fn the_carried_campsite_config_decodes_against_the_registered_schema() {
        let config =
            mod_api::__private::decode_feature_config(&campsite_schema(), CARRIED_CAMPSITE)
                .expect("the carried campsite.json decodes against its schema");
        let Some(DatapackValue::Object(chest)) = config.get("chest") else {
            panic!("the chest field did not decode as an object");
        };
        assert!(field(chest, "chest_loot_table").is_some());
        assert!(field(chest, "trapped_chest_chance").is_some());
    }

    /// An unknown key is refused, as the game refuses a feature whose config
    /// it cannot read (upstream's `mimic_chance` is one this port does not
    /// declare).
    #[test]
    fn a_campsite_config_with_an_unknown_key_is_refused() {
        let json = CARRIED_CAMPSITE.replace(
            "\"chest_loot_table\"",
            "\"mimic_chance\": 0.1, \"chest_loot_table\"",
        );
        assert!(
            mod_api::__private::decode_feature_config(&campsite_schema(), &json).is_err(),
            "an undeclared key must fail the decode"
        );
    }

    /// The carried JSON spells every block state as `{id, properties?}` because
    /// the pin has no untagged union: upstream's bare string form does not
    /// decode, which is why the carry normalizes it.
    #[test]
    fn a_string_block_state_is_not_expressible() {
        let json = CARRIED_CAMPSITE.replace(
            "\"data\": {\n          \"id\": \"minecraft:white_bed\"\n        }",
            "\"data\": \"minecraft:white_bed\"",
        );
        assert_ne!(json, CARRIED_CAMPSITE, "the mutation applied");
        assert!(
            mod_api::__private::decode_feature_config(&campsite_schema(), &json).is_err(),
            "a string block state has no DatapackFieldKind"
        );
    }
}
