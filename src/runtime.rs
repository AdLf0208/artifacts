// Artifacts for Horizon — the pure effect core.
//
// Ported from Artifacts (ochotonida/artifacts, MIT), upstream read at the
// 1.21.1 branch (13.2.5) and checked against the 26.1/26.3 branches. This is a
// clean-room Rust rewrite of the behaviour, not a translation of the Java.
//
// Slice 1 carries three artifacts whose effects fit the pin:
//
// - `artifacts:bunny_hoppers` — jump strength +40 %, fall damage multiplier
//   unchanged (upstream default 0), safe fall distance +10 blocks.
// - `artifacts:feral_claws` — attack speed +30 % (ADD_MULTIPLIED_BASE).
// - `artifacts:shock_pendant` — lightning damage is cancelled while worn.
//
// Upstream equips artifacts in its own slots (Curios on 1.21.1) and only a
// worn artifact adds its modifiers. This port has one worn slot the pin
// exposes — the off hand — and a carried artifact grants nothing: the effect
// source is the worn slot, not the whole inventory. Each artifact counts at
// most once, like one equipment slot.

/// Where the glue keeps the server settings (upstream uses a NeoForge config).
pub const CONFIG_FILE: &str = "artifacts.conf";

/// The one worn slot this port has: `Inventory`'s off-hand number, as
/// `player_inventory_slots` numbers slots (0 to 35 main, 36 to 39 armour,
/// 40 off hand, 41 body, 42 saddle).
pub const WORN_SLOT: u32 = 40;

/// Whether an `Inventory` slot number is the port's worn slot. Only the off
/// hand is worn; everything else is merely carried.
#[must_use]
pub fn is_worn_slot(slot: u32) -> bool {
    slot == WORN_SLOT
}

/// Upstream's config defaults (`ItemConfigs.java:152-173,491-501,880-903`).
pub const BUNNY_HOPPERS_FALL_DAMAGE_MULTIPLIER_DEFAULT: f64 = 0.0;
pub const BUNNY_HOPPERS_SAFE_FALL_DISTANCE_BONUS_DEFAULT: f64 = 10.0;
pub const BUNNY_HOPPERS_JUMP_STRENGTH_BONUS_DEFAULT: f64 = 0.40;
pub const FERAL_CLAWS_ATTACK_SPEED_BONUS_DEFAULT: f64 = 0.30;
/// Fire Gauntlet's burning seconds (`ItemConfigs.FireGauntlet.fireDuration`,
/// default 8; upstream adds it to its own `ATTACK_BURNING_DURATION`
/// attribute, which this pin cannot register).
pub const FIRE_GAUNTLET_FIRE_DURATION_DEFAULT: f64 = 8.0;
/// Power Glove's extra attack damage (`ItemConfigs.java:783-790`
/// `attackDamageBonus`, default 4).
pub const POWER_GLOVE_ATTACK_DAMAGE_BONUS_DEFAULT: f64 = 4.0;
/// Crystal Heart's extra health (`ItemConfigs.java:347` `healthBonus` 10).
pub const CRYSTAL_HEART_HEALTH_BONUS_DEFAULT: f64 = 10.0;
/// The Crystal Heart's durability (`CrystalHeart.durability` is a
/// `DurabilityCategory(600)`, `ItemConfigs.java:362-365`), carried as
/// `minecraft:max_damage`.
pub const CRYSTAL_HEART_MAX_DAMAGE: u32 = 600;
/// Durability lost per hurt (`damageWhenHurt` default 1, `ItemConfigs.java:362-364`):
/// `ModItems.java:407-412` attaches `damageOnHurt(damageWhenHurt)`, and
/// `DamageOnHurt.onLivingDamaged` (`:36-43`) calls `slot.hurtAndBreak(itemDamage)`
/// on every equipped stack carrying it.
pub const CRYSTAL_HEART_DAMAGE_PER_HURT: u32 = 1;

/// The heart's damage after `wear` more points, saturating at
/// [`CRYSTAL_HEART_MAX_DAMAGE`].
#[must_use]
pub fn crystal_heart_damage_after_wear(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(CRYSTAL_HEART_MAX_DAMAGE)
}

/// Whether `wear` more points reach the heart's break point: the glue empties
/// the off hand, never leaving a spent 600/600 heart.
#[must_use]
pub fn crystal_heart_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= CRYSTAL_HEART_MAX_DAMAGE
}

/// Pocket Piston's extra attack knockback (`ItemConfigs.java:770-778`
/// `attackKnockbackBonus`, default 0.75).
pub const POCKET_PISTON_ATTACK_KNOCKBACK_BONUS_DEFAULT: f64 = 0.75;
/// Steadfast Spikes' knockback resistance (`ItemConfigs.java:963-977`
/// `knockbackResistance`, default 1.0).
pub const STEADFAST_SPIKES_KNOCKBACK_RESISTANCE_DEFAULT: f64 = 1.0;
/// Digging Claws' mining-speed bonus (`ItemConfigs.java:369-404`
/// `blockBreakSpeedBonus`, default 0.30), applied as ADD_MULTIPLIED_BASE
/// (`ModItems.java:452-460` `modifiesAttributeBase`).
pub const DIGGING_CLAWS_BLOCK_BREAK_SPEED_BONUS_DEFAULT: f64 = 0.30;
/// Cloud in a Bottle's safe fall distance bonus (`ItemConfigs.java:277-279`
/// `safeFallDistanceBonus`, default 3), applied as ADD_VALUE
/// (`ModItems.java:350-362` `increasesAttribute`): base 3 becomes 6.
pub const CLOUD_IN_A_BOTTLE_SAFE_FALL_DISTANCE_BONUS_DEFAULT: f64 = 3.0;
/// Charm of Shrinking's scale modifier (`ItemConfigs.java:194-208`
/// `scaleModifier`, default -0.50), applied as ADD_MULTIPLIED_TOTAL
/// (`ModItems.java:340-348` `modifiesAttributeTotal`): base 1 becomes 0.5.
pub const CHARM_OF_SHRINKING_SCALE_MODIFIER_DEFAULT: f64 = -0.50;
/// Charm of Sinking's oxygen bonus (`ItemConfigs.java:222-224`
/// `oxygenBonus`, default 1.5), applied as ADD_VALUE
/// (`ModItems.java:321-338` `addAttributeModifier`): base 0 becomes 1.5.
pub const CHARM_OF_SINKING_OXYGEN_BONUS_DEFAULT: f64 = 1.5;
/// Night Vision Goggles' effect (`ModItems.java:178-185` on the 26.3
/// branch: `mobEffect(MobEffects.NIGHT_VISION, …)`): the one vanilla mob
/// effect a remaining artifact grants unconditionally.
pub const NIGHT_VISION_GOGGLES_EFFECT_ID: &str = "minecraft:night_vision";
/// The effect's amplifier: upstream's level 1 is amplifier 0
/// (`MobEffectProvider.getAmplifier`, `level - 1`).
pub const NIGHT_VISION_GOGGLES_AMPLIFIER: i32 = 0;
/// The refresh duration in ticks: upstream's `MobEffectProvider.getDuration`
/// for its 10 s default is `duration * 20 + 19`.
pub const NIGHT_VISION_GOGGLES_DURATION_TICKS: i32 = 10 * 20 + 19;
/// The longest remainder the unequip rule treats as its own instance:
/// upstream's `EquipmentMobEffect.Ticker.onUnequip` compares
/// `endsWithin(getDuration(1) * 20 + 19)`, converting its 219-tick duration a
/// second time.
pub const NIGHT_VISION_GOGGLES_OWNED_MAX_REMAINING_TICKS: i32 =
    NIGHT_VISION_GOGGLES_DURATION_TICKS * 20 + 19;
/// Scarf of Invisibility's effect (`ModItems.java:224-231` on the 26.3
/// branch: `mobEffect(MobEffects.INVISIBILITY, …)`).
pub const SCARF_OF_INVISIBILITY_EFFECT_ID: &str = "minecraft:invisibility";
/// The effect's amplifier: upstream's level 1 is amplifier 0
/// (`MobEffectProvider.getAmplifier`, `level - 1`).
pub const SCARF_OF_INVISIBILITY_AMPLIFIER: i32 = 0;
/// The refresh duration in ticks: upstream's `MobEffectProvider.getDuration`
/// for its 10 s default is `duration * 20 + 19`.
pub const SCARF_OF_INVISIBILITY_DURATION_TICKS: i32 = 10 * 20 + 19;
/// The longest remainder the unequip rule treats as its own instance:
/// upstream's `EquipmentMobEffect.Ticker.onUnequip` compares
/// `endsWithin(getDuration(1) * 20 + 19)`, converting its 219-tick duration a
/// second time.
pub const SCARF_OF_INVISIBILITY_OWNED_MAX_REMAINING_TICKS: i32 =
    SCARF_OF_INVISIBILITY_DURATION_TICKS * 20 + 19;
/// The Snorkel's effect (`ModItems.java:165-176` on the 26.3 branch:
/// `mobEffect(MobEffects.WATER_BREATHING, …)`).
pub const SNORKEL_EFFECT_ID: &str = "minecraft:water_breathing";
/// The effect's amplifier: upstream's level 1 is amplifier 0
/// (`MobEffectProvider.getAmplifier`, `level - 1`).
pub const SNORKEL_AMPLIFIER: i32 = 0;
/// The default refresh duration in seconds, upstream's
/// `waterBreathingDuration` (`ItemConfigs.java:905-930`, default 30).
pub const SNORKEL_WATER_BREATHING_DURATION_DEFAULT: i32 = 30;
/// The accepted range for the configured duration, in seconds. Upstream's
/// duration type accepts large values; the cap only keeps a typo from
/// producing an absurd effect.
pub const SNORKEL_DURATION_MIN: i32 = 0;
pub const SNORKEL_DURATION_MAX: i32 = 3600;

/// The Antidote Vessel's cap on negative effect durations, upstream's
/// `maxEffectDuration` (`ItemConfigs.java:111-127`, `ValueTypes.DURATION`,
/// default 5 s).
pub const ANTIDOTE_VESSEL_MAX_EFFECT_DURATION_DEFAULT: i32 = 5;
/// Upstream's `ValueTypes.DURATION` range, in seconds
/// (`0 .. 60 * 60 * 20`), the clamp for the configured cap.
pub const ANTIDOTE_VESSEL_MAX_EFFECT_DURATION_MIN: i32 = 0;
pub const ANTIDOTE_VESSEL_MAX_EFFECT_DURATION_MAX: i32 = 60 * 60 * 20;
/// `#artifacts:antidote_vessel_cancellable`, the jar's
/// `data/artifacts/tags/mob_effect/antidote_vessel_cancellable.json` in file
/// order: the effects the vessel may shorten. Carried as a list because the
/// pin exposes no effect-tag read.
pub const ANTIDOTE_VESSEL_CANCELLABLE: [&str; 9] = [
    "minecraft:blindness",
    "minecraft:nausea",
    "minecraft:mining_fatigue",
    "minecraft:hunger",
    "minecraft:levitation",
    "minecraft:slowness",
    "minecraft:poison",
    "minecraft:weakness",
    "minecraft:wither",
];

/// The vanilla `#minecraft:is_fire` damage-type tag, the set the Obsidian
/// Skull's post-damage effect and hurt cooldown are filtered by
/// (`ModItems.java:363-382` `.damageOnHurt(…, DamageTypeTags.IS_FIRE)`
/// `.cooldownOnHurt(…, IS_FIRE)`, `PostDamageEffect` `Optional.of(IS_FIRE)`).
/// 26.3's `data/minecraft/tags/damage_type/is_fire.json`, in file order: the
/// pin exposes no tag read, so the set is carried as the file lists it.
pub const FIRE_DAMAGE_TYPES: [&str; 8] = [
    "minecraft:in_fire",
    "minecraft:campfire",
    "minecraft:on_fire",
    "minecraft:lava",
    "minecraft:hot_floor",
    "minecraft:sulfur_cube_hot",
    "minecraft:unattributed_fireball",
    "minecraft:fireball",
];

/// Whether a damage type is in `#minecraft:is_fire`.
#[must_use]
pub fn is_fire(damage_type: &str) -> bool {
    FIRE_DAMAGE_TYPES.contains(&damage_type)
}

/// The Obsidian Skull's effect (`ModItems.java:363-382` on the 26.3 branch:
/// a `PostDamageEffect` of `MobEffects.FIRE_RESISTANCE` after a fire hit).
pub const OBSIDIAN_SKULL_EFFECT_ID: &str = "minecraft:fire_resistance";
/// The effect's amplifier: upstream's level 1 is amplifier 0
/// (`MobEffectProvider.getAmplifier`, `level - 1`).
pub const OBSIDIAN_SKULL_AMPLIFIER: i32 = 0;
/// The default fire-resistance duration in seconds
/// (`ItemConfigs.java:703-713` `fireResistanceDuration`, 30 s).
pub const OBSIDIAN_SKULL_FIRE_RESISTANCE_DURATION_DEFAULT: i32 = 30;
/// The default hurt cooldown in seconds (`defineCooldown(60)`).
pub const OBSIDIAN_SKULL_COOLDOWN_DEFAULT: i32 = 60;
/// Upstream's `ValueTypes.DURATION` range, in seconds, shared by the two
/// duration settings (`0 .. 60 * 60 * 20`).
pub const OBSIDIAN_SKULL_DURATION_MIN: i32 = 0;
pub const OBSIDIAN_SKULL_DURATION_MAX: i32 = 60 * 60 * 20;

/// The fire-resistance refresh duration in ticks: upstream's
/// `MobEffectProvider.getDuration` is `duration * 20 + 19`.
#[must_use]
pub fn fire_resistance_duration_ticks(seconds: i32) -> i32 {
    seconds * 20 + 19
}

/// The hurt cooldown in ticks: upstream starts the item cooldown for
/// `cooldown * 20` ticks (`PostDamageCooldown.onLivingDamaged`).
#[must_use]
pub fn hurt_cooldown_ticks(seconds: i32) -> i32 {
    seconds * 20
}

/// Whether the Obsidian Skull is worn and enabled: the post-damage effect's
/// provider is non-cosmetic and its condition `ALWAYS`, so the worn slot and
/// the port's enable switch decide.
#[must_use]
pub fn obsidian_skull_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.obsidian_skull_enabled && worn.has(Artifact::ObsidianSkull)
}

/// The Obsidian Skull's durability (`ObsidianSkull.durability` is a
/// `TriggerBasedDurabilityCategory(60)`, `ItemConfigs.java:701`), carried as
/// `minecraft:max_damage`.
pub const OBSIDIAN_SKULL_MAX_DAMAGE: u32 = 60;
/// Durability lost per activation (`damagePerActivation`, the one-argument
/// `TriggerBasedDurabilityCategory`'s default 1, `:1346-1348`):
/// `ModItems.java:367` attaches `damageOnHurt(damagePerActivation, IS_FIRE)`,
/// and `DamageOnHurt.onLivingDamaged` (`:36-43`) calls
/// `slot.hurtAndBreak(itemDamage)` on every equipped stack carrying it.
pub const OBSIDIAN_SKULL_DAMAGE_PER_ACTIVATION: u32 = 1;

/// The skull's damage after `wear` more points, saturating at
/// [`OBSIDIAN_SKULL_MAX_DAMAGE`].
#[must_use]
pub fn obsidian_skull_damage_after_wear(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(OBSIDIAN_SKULL_MAX_DAMAGE)
}

/// Whether `wear` more points reach the skull's break point: the glue
/// empties the off hand, never leaving a spent 60/60 skull.
#[must_use]
pub fn obsidian_skull_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= OBSIDIAN_SKULL_MAX_DAMAGE
}

/// The Panic Necklace's effect (`ModItems.java:253-266` on the 26.3 branch: a
/// `PostDamageEffect` of `MobEffects.SPEED` after any damage, no tag filter).
pub const PANIC_NECKLACE_EFFECT_ID: &str = "minecraft:speed";
/// The default speed level (`ItemConfigs.java:727-729`,
/// `ValueTypes.MOB_EFFECT_LEVEL`).
pub const PANIC_NECKLACE_SPEED_LEVEL_DEFAULT: i32 = 1;
/// The default speed duration in seconds (`ItemConfigs.java:731-733`).
pub const PANIC_NECKLACE_SPEED_DURATION_DEFAULT: i32 = 8;
/// The default hurt cooldown in seconds (`ItemConfigs.java:735-737`,
/// `defineCooldown(2)`).
pub const PANIC_NECKLACE_COOLDOWN_DEFAULT: i32 = 2;
/// Upstream's `ValueTypes.MOB_EFFECT_LEVEL` range.
pub const PANIC_NECKLACE_SPEED_LEVEL_MIN: i32 = 0;
pub const PANIC_NECKLACE_SPEED_LEVEL_MAX: i32 = 256;
/// Upstream's `ValueTypes.DURATION` range, in seconds, shared by the speed
/// duration and the hurt cooldown (`0 .. 60 * 60 * 20`).
pub const PANIC_NECKLACE_DURATION_MIN: i32 = 0;
pub const PANIC_NECKLACE_DURATION_MAX: i32 = 60 * 60 * 20;

/// The speed refresh duration in ticks: upstream's
/// `MobEffectProvider.getDuration` is `duration * 20 + 19`.
#[must_use]
pub fn panic_necklace_speed_duration_ticks(seconds: i32) -> i32 {
    seconds * 20 + 19
}

/// The hurt cooldown in ticks: upstream starts the item cooldown for
/// `cooldown * 20` ticks (`PostDamageCooldown.onLivingDamaged`).
#[must_use]
pub fn panic_necklace_hurt_cooldown_ticks(seconds: i32) -> i32 {
    seconds * 20
}

/// The speed amplifier: upstream's level 1 is amplifier 0
/// (`MobEffectProvider.getAmplifier`, `level - 1`).
#[must_use]
pub fn panic_necklace_speed_amplifier(level: i32) -> i32 {
    level - 1
}

/// Whether the Panic Necklace is worn and enabled: the post-damage effect's
/// condition is `ALWAYS`, so the worn slot and the port's enable switch decide.
#[must_use]
pub fn panic_necklace_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.panic_necklace_enabled && worn.has(Artifact::PanicNecklace)
}

/// Whether a worn necklace applies its speed effect: upstream's
/// `MobEffectProvider.canApply` is `isNonCosmetic` (a level and a duration
/// above zero) and the condition. The hurt cooldown applies either way.
#[must_use]
pub fn panic_necklace_grants_speed(worn: &Loadout, config: &ServerConfig) -> bool {
    panic_necklace_active(worn, config)
        && config.panic_necklace_speed_level > 0
        && config.panic_necklace_speed_duration > 0
}

/// The Panic Necklace's durability (`PanicNecklace.durability` is a
/// `TriggerBasedDurabilityCategory(500)`, `ItemConfigs.java:739`), carried as
/// `minecraft:max_damage`.
pub const PANIC_NECKLACE_MAX_DAMAGE: u32 = 500;
/// Durability lost per activation (`damagePerActivation`, the one-argument
/// `TriggerBasedDurabilityCategory`'s default 1, `:1346-1348`):
/// `ModItems.java:253-266` attaches `damageOnHurt(damagePerActivation)`, and
/// `DamageOnHurt.onLivingDamaged` (`:36-43`) calls `slot.hurtAndBreak(itemDamage)`
/// on every equipped stack carrying it.
pub const PANIC_NECKLACE_DAMAGE_PER_ACTIVATION: u32 = 1;

/// The necklace's damage after `wear` more points, saturating at
/// [`PANIC_NECKLACE_MAX_DAMAGE`].
#[must_use]
pub fn panic_necklace_damage_after_wear(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(PANIC_NECKLACE_MAX_DAMAGE)
}

/// Whether `wear` more points reach the necklace's break point: the glue
/// empties the off hand, never leaving a spent 500/500 necklace.
#[must_use]
pub fn panic_necklace_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= PANIC_NECKLACE_MAX_DAMAGE
}

/// The Vampiric Glove's defaults (`ItemConfigs.java:1118-1137`): the ratio of
/// melee damage dealt that is absorbed, the chance a hit absorbs at all, and
/// the most one hit can heal.
pub const VAMPIRIC_GLOVE_ABSORPTION_RATIO_DEFAULT: f64 = 0.20;
pub const VAMPIRIC_GLOVE_ABSORPTION_CHANCE_DEFAULT: f64 = 1.0;
pub const VAMPIRIC_GLOVE_MAX_HEALING_PER_HIT_DEFAULT: i32 = 6;

/// The port's accepted ranges: upstream's `NON_NEGATIVE_DOUBLE` for the ratio,
/// `FRACTION` (0..=1) for the chance and `NON_NEGATIVE_INT` for the cap. The
/// ratio's upper bound only keeps a typo from producing an absurd heal.
pub const VAMPIRIC_GLOVE_ABSORPTION_RATIO_MIN: f64 = 0.0;
pub const VAMPIRIC_GLOVE_ABSORPTION_RATIO_MAX: f64 = 1024.0;
pub const VAMPIRIC_GLOVE_ABSORPTION_CHANCE_MIN: f64 = 0.0;
pub const VAMPIRIC_GLOVE_ABSORPTION_CHANCE_MAX: f64 = 1.0;
pub const VAMPIRIC_GLOVE_MAX_HEALING_MIN: i32 = 0;
pub const VAMPIRIC_GLOVE_MAX_HEALING_MAX: i32 = 1024;

/// The Vampiric Glove's durability (`VampiricGlove.durability` is a
/// `TriggerBasedDurabilityCategory(120)`, `ItemConfigs.java:1132`), carried as
/// `minecraft:max_damage`.
pub const VAMPIRIC_GLOVE_MAX_DAMAGE: u32 = 120;
/// Durability lost per absorption (`damagePerActivation`, the one-argument
/// `TriggerBasedDurabilityCategory`'s default 1, `:1349-1351`):
/// `ModItems.java:489-501` puts it in the `DamageAbsorption` component, and
/// `ArtifactHooks.absorbDamage` (`:245-260`) calls `slot.hurtAndBreak` on the
/// absorbing stack after the heal.
pub const VAMPIRIC_GLOVE_DAMAGE_PER_ACTIVATION: u32 = 1;

/// The glove's damage after `wear` more points, saturating at
/// [`VAMPIRIC_GLOVE_MAX_DAMAGE`].
#[must_use]
pub fn vampiric_glove_damage_after_wear(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(VAMPIRIC_GLOVE_MAX_DAMAGE)
}

/// Whether `wear` more points reach the glove's break point: the glue empties
/// the off hand, never leaving a spent 120/120 glove.
#[must_use]
pub fn vampiric_glove_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= VAMPIRIC_GLOVE_MAX_DAMAGE
}

/// `#artifacts:is_melee`, the damage types the glove's absorption accepts
/// (`DamageSourceHelper.isMeleeAttack` tests `source.is(ModTags.IS_MELEE)`).
/// 26.3's tag file lists `mob_attack`, `mob_attack_no_aggro`, `spear`,
/// `#minecraft:is_player_attack` (`player_attack`, `spear`, `mace_smash`) and
/// `#minecraft:mace_smash`, expanded here and in first-seen order because the
/// pin exposes no damage-type tag read.
pub const MELEE_DAMAGE_TYPES: [&str; 5] = [
    "minecraft:mob_attack",
    "minecraft:mob_attack_no_aggro",
    "minecraft:spear",
    "minecraft:player_attack",
    "minecraft:mace_smash",
];

/// Whether a damage type is in `#artifacts:is_melee`.
#[must_use]
pub fn is_melee_damage(damage_type: &str) -> bool {
    MELEE_DAMAGE_TYPES.contains(&damage_type)
}

/// Whether a hit is a melee attack, upstream's
/// `DamageSourceHelper.isMeleeAttack`: the source is direct (its direct entity
/// is the causing one) and its type is in `#artifacts:is_melee`. `direct` and
/// `causing` are the pin's `HurtSource` entity ids, 0 for none.
#[must_use]
pub fn is_melee_attack(damage_type: &str, direct: i32, causing: i32) -> bool {
    causing != 0 && direct == causing && is_melee_damage(damage_type)
}

/// Whether the Vampiric Glove is worn and enabled: the absorption ability's
/// condition is the worn slot, and the port's enable switch gates it.
#[must_use]
pub fn vampiric_glove_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.vampiric_glove_enabled && worn.has(Artifact::VampiricGlove)
}

/// The damage a hit actually dealt, upstream's
/// `damageDealt = entity.getHealth() - Math.max(0, newHealth)`: the amount
/// clamped to the victim's remaining health, so a killing blow counts only the
/// health that was left. `amount` is the hit's final health damage and
/// `health_before` the victim's health before it.
#[must_use]
pub fn damage_dealt(amount: f32, health_before: f32) -> f32 {
    (health_before - (health_before - amount).max(0.0)).max(0.0)
}

/// The health one landed hit absorbs, upstream's
/// `min(maxHealingPerHit, absorptionRatio * damageDealt)` as a float.
#[must_use]
pub fn healing_for(dealt: f32, ratio: f64, max_healing: i32) -> f32 {
    let absorbed = (ratio * f64::from(dealt)).min(f64::from(max_healing));
    if absorbed > 0.0 { absorbed as f32 } else { 0.0 }
}

/// Whether an absorption roll succeeds: upstream tests
/// `absorptionChance > entity.getRandom().nextDouble()`, so the roll must be
/// strictly under the chance (a chance of 0 never absorbs, 1 always does).
#[must_use]
pub fn absorption_fires(roll: f64, chance: f64) -> bool {
    chance > roll
}

/// The Vampiric Glove's ability line, or None for a cosmetic ability:
/// `DamageAbsorption.addToTooltip` writes only when the ratio, the chance and
/// the cap are all above zero, and spells the chance out unless it is
/// exactly 1 (`constant`).
#[must_use]
pub fn vampiric_glove_tooltip(config: &ServerConfig) -> Option<String> {
    if config.vampiric_glove_absorption_ratio <= 0.0
        || config.vampiric_glove_absorption_chance <= 0.0
        || config.vampiric_glove_max_healing_per_hit <= 0
    {
        return None;
    }
    if config.vampiric_glove_absorption_chance == 1.0 {
        Some("Causes the wearer's melee attacks to absorb health".to_string())
    } else {
        let chance = (config.vampiric_glove_absorption_chance * 100.0).round() as i64;
        Some(format!(
            "The wearer's melee attacks have a {chance}% chance to absorb health"
        ))
    }
}

/// Feral Claws durability (26.3 `ItemConfigs.java:497`
/// `AttackBasedDurabilityCategory(1500)`): max damage 1500, worn by 1 per
/// melee attack (`damagePerAttack` default 1, `:1362-1368`;
/// `ModItems.java:465` `damageOnMeleeAttack`).
pub const FERAL_CLAWS_MAX_DAMAGE: u32 = 1500;

/// Durability lost per landed melee attack while worn, upstream's
/// `damagePerAttack` default.
pub const FERAL_CLAWS_DAMAGE_PER_ATTACK: u32 = 1;

/// The worn claws' damage after one landed melee attack, saturating so the
/// value never wraps past the break point.
#[must_use]
pub fn damage_after_attack(current: u32) -> u32 {
    current.saturating_add(FERAL_CLAWS_DAMAGE_PER_ATTACK)
}

/// Whether one attack at `current` wears the claws to their break point:
/// the worn stack is gone, not left at max damage.
#[must_use]
pub fn breaks_after_attack(current: u32) -> bool {
    damage_after_attack(current) >= FERAL_CLAWS_MAX_DAMAGE
}

/// Bunny Hoppers durability (26.3 `ItemConfigs.java:172-190`): the inner
/// `Durability` category is constructed `super(200)`, so max damage is 200.
pub const BUNNY_HOPPERS_MAX_DAMAGE: u32 = 200;

/// Durability lost per fall survived undamaged beyond the effective
/// threshold (`damagePerFallSurvived`, default 1).
pub const BUNNY_HOPPERS_DAMAGE_PER_FALL_SURVIVED: u32 = 1;

/// Vanilla's base safe fall distance, the 3 the upstream effective fall
/// distance is measured from (`ArtifactHooks.java:339-344` wear trigger).
pub const VANILLA_SAFE_FALL_DISTANCE: f64 = 3.0;

/// Fall damage for one landing, the pin's formula
/// (`horizon-world living_fall`): the floor of `(distance - safe)` scaled
/// by the event multiplier and the fall-damage-multiplier attribute.
#[must_use]
pub fn fall_damage_for(
    distance: f64,
    safe_fall_distance: f64,
    multiplier: f32,
    fall_multiplier: f64,
) -> i32 {
    ((distance + 1.0e-6 - safe_fall_distance) * f64::from(multiplier) * fall_multiplier).floor()
        as i32
}

/// Whether a landing wears the hoppers: upstream damages the worn item
/// when the fall damage is ≤ 0 and the effective fall distance (beyond
/// vanilla's base safe 3) exceeds 3, for entities not immune to fall
/// damage (`ArtifactHooks.java:339-344`).
#[must_use]
pub fn fall_wear_applies(
    distance: f64,
    safe_fall_distance: f64,
    multiplier: f32,
    fall_multiplier: f64,
    fall_immune: bool,
) -> bool {
    !fall_immune
        && fall_damage_for(distance, safe_fall_distance, multiplier, fall_multiplier) <= 0
        && distance - VANILLA_SAFE_FALL_DISTANCE > 3.0
}

/// The worn hoppers' damage after one survived fall, saturating.
#[must_use]
pub fn damage_after_fall(current: u32) -> u32 {
    current.saturating_add(BUNNY_HOPPERS_DAMAGE_PER_FALL_SURVIVED)
}

/// Whether one survived fall at `current` wears the hoppers to their break
/// point: the worn stack is gone, not left at max damage.
#[must_use]
pub fn breaks_after_fall(current: u32) -> bool {
    damage_after_fall(current) >= BUNNY_HOPPERS_MAX_DAMAGE
}

/// The hoppers' hurt sound (`ModItems.java:582-584`):
/// `SoundEvents.RABBIT_HURT` while worn and enabled, played additively
/// over the vanilla hurt sound (`ArtifactHooks.java:179-184`).
pub const BUNNY_HOPPERS_HURT_SOUND: &str = "minecraft:entity.rabbit.hurt";

/// The hurt sound to play for a hit on a wearer, if any: the rabbit hurt
/// sound while the hoppers are worn and enabled, else none. (Upstream's
/// `modifyHurtSounds` toggle is not carried; see notes deviation 5.)
#[must_use]
pub fn hurt_sound_for(worn: &Loadout, config: &ServerConfig) -> Option<&'static str> {
    if config.bunny_hoppers_enabled && worn.has(Artifact::BunnyHoppers) {
        Some(BUNNY_HOPPERS_HURT_SOUND)
    } else {
        None
    }
}

/// The port's accepted ranges for the four numeric settings. Upstream's
/// `ValueTypes.ATTRIBUTE_MODIFIER` accepts large values; these caps only keep
/// a typo from producing an absurd attribute. `-1` is valid for the
/// `ADD_MULTIPLIED_BASE` bonuses (it cancels the base value).
pub const FALL_DAMAGE_MULTIPLIER_MIN: f64 = -10.0;
pub const FALL_DAMAGE_MULTIPLIER_MAX: f64 = 10.0;
pub const SAFE_FALL_DISTANCE_MIN: f64 = -1024.0;
pub const SAFE_FALL_DISTANCE_MAX: f64 = 1024.0;
pub const JUMP_STRENGTH_MIN: f64 = -1.0;
pub const JUMP_STRENGTH_MAX: f64 = 32.0;
pub const ATTACK_SPEED_MIN: f64 = -1.0;
pub const ATTACK_SPEED_MAX: f64 = 32.0;
pub const HEALTH_BONUS_MIN: f64 = -1024.0;
pub const HEALTH_BONUS_MAX: f64 = 1024.0;
pub const ATTACK_DAMAGE_BONUS_MIN: f64 = -1024.0;
pub const ATTACK_DAMAGE_BONUS_MAX: f64 = 1024.0;
pub const ATTACK_KNOCKBACK_BONUS_MIN: f64 = -1024.0;
pub const ATTACK_KNOCKBACK_BONUS_MAX: f64 = 1024.0;
pub const KNOCKBACK_RESISTANCE_MIN: f64 = -1024.0;
pub const KNOCKBACK_RESISTANCE_MAX: f64 = 1024.0;
pub const BLOCK_BREAK_SPEED_BONUS_MIN: f64 = -1024.0;
pub const BLOCK_BREAK_SPEED_BONUS_MAX: f64 = 1024.0;
pub const SCALE_MODIFIER_MIN: f64 = -1024.0;
pub const SCALE_MODIFIER_MAX: f64 = 1024.0;
pub const OXYGEN_BONUS_MIN: f64 = -1024.0;
pub const OXYGEN_BONUS_MAX: f64 = 1024.0;
/// The Fire Gauntlet's fire duration range: upstream's
/// `ATTACK_BURNING_DURATION` attribute is declared `0..60` seconds
/// (`ModAttributes.java:23`).
pub const FIRE_GAUNTLET_FIRE_DURATION_MIN: f64 = 0.0;
pub const FIRE_GAUNTLET_FIRE_DURATION_MAX: f64 = 60.0;
/// Ticks per second: vanilla's `igniteForSeconds` multiplies by 20.
pub const FIRE_GAUNTLET_TICKS_PER_SECOND: i32 = 20;
/// The Fire Gauntlet's durability (`FireGauntlet.durability` is an
/// `AttackBasedDurabilityCategory(1500)`, `ItemConfigs.java:504-515`), carried
/// as `minecraft:max_damage`.
pub const FIRE_GAUNTLET_MAX_DAMAGE: u32 = 1500;
/// Durability lost per landed melee attack (`damagePerAttack`, the one-argument
/// `AttackBasedDurabilityCategory`'s default 1, `ItemConfigs.java:1358-1372`):
/// `ModItems.java:475-481` declares `damageOnMeleeAttack`, and
/// `ArtifactHooks.damageItemsWhenAttacking` (`:263-272`) hurts the stack
/// carrying the component on every melee hit.
pub const FIRE_GAUNTLET_DAMAGE_PER_ATTACK: u32 = 1;

/// The Power Glove's durability (`PowerGlove.durability` is an
/// `AttackBasedDurabilityCategory(1500)`, `ItemConfigs.java:783-794` at :789),
/// carried as `minecraft:max_damage`.
pub const POWER_GLOVE_MAX_DAMAGE: u32 = 1500;
/// Durability lost per landed melee attack (`damagePerAttack`, the one-argument
/// `AttackBasedDurabilityCategory`'s default 1, `ItemConfigs.java:1358-1372`):
/// `ModItems.java:468-474` declares `damageOnMeleeAttack`, and
/// `ArtifactHooks.damageItemsWhenAttacking` (`:263-272`) hurts the stack
/// carrying the component on every melee hit.
pub const POWER_GLOVE_DAMAGE_PER_ATTACK: u32 = 1;

/// The damage type tag upstream's Shock Pendant protects against
/// (`ModItems.java:286-292`). 26.3's `#minecraft:is_lightning` holds exactly
/// this one entry.
pub const LIGHTNING_DAMAGE_TYPE: &str = "minecraft:lightning_bolt";

/// The `artifacts:config_value` loot condition's id, as the carried 26.3
/// tables write it (`artifact.json`, `items/*.json`).
pub const CONFIG_VALUE_CONDITION: &str = "artifacts:config_value";

/// The name part of an item id (`artifacts:feral_claws` -> `feral_claws`).
fn item_name(id: &str) -> &str {
    id.split_once(':').map_or(id, |(_, name)| name)
}

/// Whether upstream's per-item `generateAsLoot` config value holds here,
/// answering the `artifacts:config_value` loot condition: a registered
/// wearable follows its own switch, the everlasting foods always generate
/// (the port has no switch for them), and any other item never does (it is
/// not registered, so its table could not give it).
#[must_use]
pub fn generates_as_loot(value: &str, config: &ServerConfig) -> bool {
    let Some(name) = value
        .strip_prefix("items.")
        .and_then(|rest| rest.strip_suffix(".generateAsLoot"))
    else {
        return false;
    };
    match Artifact::from_name(name) {
        Some(Artifact::BunnyHoppers) => config.bunny_hoppers_enabled,
        Some(Artifact::FeralClaws) => config.feral_claws_enabled,
        Some(Artifact::ShockPendant) => config.shock_pendant_enabled,
        Some(Artifact::CrystalHeart) => config.crystal_heart_enabled,
        Some(Artifact::PowerGlove) => config.power_glove_enabled,
        Some(Artifact::PocketPiston) => config.pocket_piston_enabled,
        Some(Artifact::SteadfastSpikes) => config.steadfast_spikes_enabled,
        Some(Artifact::DiggingClaws) => config.digging_claws_enabled,
        Some(Artifact::CloudInABottle) => config.cloud_in_a_bottle_enabled,
        Some(Artifact::CharmOfShrinking) => config.charm_of_shrinking_enabled,
        Some(Artifact::CharmOfSinking) => config.charm_of_sinking_enabled,
        Some(Artifact::NightVisionGoggles) => config.night_vision_goggles_enabled,
        Some(Artifact::ScarfOfInvisibility) => config.scarf_of_invisibility_enabled,
        Some(Artifact::Snorkel) => config.snorkel_enabled,
        Some(Artifact::AntidoteVessel) => config.antidote_vessel_enabled,
        Some(Artifact::ObsidianSkull) => config.obsidian_skull_enabled,
        Some(Artifact::PanicNecklace) => config.panic_necklace_enabled,
        Some(Artifact::VampiricGlove) => config.vampiric_glove_enabled,
        Some(Artifact::FlamePendant) => config.flame_pendant_enabled,
        Some(Artifact::PickaxeHeater) => config.pickaxe_heater_enabled,
        Some(Artifact::RootedBoots) => config.rooted_boots_enabled,
        Some(Artifact::ChorusTotem) => config.chorus_totem_enabled,
        Some(Artifact::StriderShoes) => config.strider_shoes_enabled,
        Some(Artifact::FireGauntlet) => config.fire_gauntlet_enabled,
        Some(Artifact::ThornPendant) => config.thorn_pendant_enabled,
        Some(Artifact::WitheredBracelet) => config.withered_bracelet_enabled,
        Some(Artifact::LuckyScarf) => config.lucky_scarf_enabled,
        Some(Artifact::SuperstitiousHat) => config.superstitious_hat_enabled,
        Some(Artifact::WarpDrive) => config.warp_drive_enabled,
        Some(Artifact::Umbrella) => config.umbrella_enabled,
        Some(Artifact::OnionRing) => config.onion_ring_enabled,
        None => item_name(EVERLASTING_BEEF_ID) == name || item_name(ETERNAL_STEAK_ID) == name,
    }
}

/// The slice-1 artifacts (`ModItems.java:462-467,572-587`, plus
/// `:275-293`), the Crystal Heart (`:407-412`), the Power Glove
/// (`:468-474`), the Pocket Piston (`:482-487`), the Steadfast Spikes
/// (`:622-627`), the Digging Claws (`:452-460`), the Cloud in a Bottle
/// (`:350-362`), the Charm of Shrinking (`:340-348`), the Charm of Sinking
/// (`:321-338`), the Night Vision Goggles (`:178-185`), the Scarf of
/// Invisibility (`:224-231`), the Snorkel (`:165-176`), the Antidote
/// Vessel (`:384-392`), the Obsidian Skull (`:363-382`), the Panic
/// Necklace (`:253-266`), the Vampiric Glove (`:489-501`), the Pickaxe
/// Heater (`:531-537`), the Rooted Boots (`:636-649`) and the Chorus Totem
/// (`:423-437`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Artifact {
    BunnyHoppers,
    FeralClaws,
    ShockPendant,
    CrystalHeart,
    PowerGlove,
    PocketPiston,
    SteadfastSpikes,
    DiggingClaws,
    CloudInABottle,
    CharmOfShrinking,
    CharmOfSinking,
    NightVisionGoggles,
    ScarfOfInvisibility,
    Snorkel,
    AntidoteVessel,
    ObsidianSkull,
    PanicNecklace,
    VampiricGlove,
    FlamePendant,
    PickaxeHeater,
    RootedBoots,
    ChorusTotem,
    StriderShoes,
    FireGauntlet,
    ThornPendant,
    WitheredBracelet,
    LuckyScarf,
    SuperstitiousHat,
    WarpDrive,
    Umbrella,
    OnionRing,
}

impl Artifact {
    /// Every artifact this port registers.
    pub const ALL: [Artifact; 31] = [
        Artifact::BunnyHoppers,
        Artifact::FeralClaws,
        Artifact::ShockPendant,
        Artifact::CrystalHeart,
        Artifact::PowerGlove,
        Artifact::PocketPiston,
        Artifact::SteadfastSpikes,
        Artifact::DiggingClaws,
        Artifact::CloudInABottle,
        Artifact::CharmOfShrinking,
        Artifact::CharmOfSinking,
        Artifact::NightVisionGoggles,
        Artifact::ScarfOfInvisibility,
        Artifact::Snorkel,
        Artifact::AntidoteVessel,
        Artifact::ObsidianSkull,
        Artifact::PanicNecklace,
        Artifact::VampiricGlove,
        Artifact::FlamePendant,
        Artifact::PickaxeHeater,
        Artifact::RootedBoots,
        Artifact::ChorusTotem,
        Artifact::StriderShoes,
        Artifact::FireGauntlet,
        Artifact::ThornPendant,
        Artifact::WitheredBracelet,
        Artifact::LuckyScarf,
        Artifact::SuperstitiousHat,
        Artifact::WarpDrive,
        Artifact::Umbrella,
        Artifact::OnionRing,
    ];

    /// The registry id of this artifact.
    #[must_use]
    pub fn item_id(self) -> &'static str {
        match self {
            Artifact::BunnyHoppers => "artifacts:bunny_hoppers",
            Artifact::FeralClaws => "artifacts:feral_claws",
            Artifact::ShockPendant => "artifacts:shock_pendant",
            Artifact::CrystalHeart => "artifacts:crystal_heart",
            Artifact::PowerGlove => "artifacts:power_glove",
            Artifact::PocketPiston => "artifacts:pocket_piston",
            Artifact::SteadfastSpikes => "artifacts:steadfast_spikes",
            Artifact::DiggingClaws => "artifacts:digging_claws",
            Artifact::CloudInABottle => "artifacts:cloud_in_a_bottle",
            Artifact::CharmOfShrinking => "artifacts:charm_of_shrinking",
            Artifact::CharmOfSinking => "artifacts:charm_of_sinking",
            Artifact::NightVisionGoggles => "artifacts:night_vision_goggles",
            Artifact::ScarfOfInvisibility => "artifacts:scarf_of_invisibility",
            Artifact::Snorkel => "artifacts:snorkel",
            Artifact::AntidoteVessel => "artifacts:antidote_vessel",
            Artifact::ObsidianSkull => "artifacts:obsidian_skull",
            Artifact::PanicNecklace => "artifacts:panic_necklace",
            Artifact::VampiricGlove => "artifacts:vampiric_glove",
            Artifact::FlamePendant => "artifacts:flame_pendant",
            Artifact::PickaxeHeater => "artifacts:pickaxe_heater",
            Artifact::RootedBoots => "artifacts:rooted_boots",
            Artifact::ChorusTotem => "artifacts:chorus_totem",
            Artifact::StriderShoes => "artifacts:strider_shoes",
            Artifact::FireGauntlet => "artifacts:fire_gauntlet",
            Artifact::ThornPendant => "artifacts:thorn_pendant",
            Artifact::WitheredBracelet => "artifacts:withered_bracelet",
            Artifact::LuckyScarf => "artifacts:lucky_scarf",
            Artifact::SuperstitiousHat => "artifacts:superstitious_hat",
            Artifact::WarpDrive => "artifacts:warp_drive",
            Artifact::Umbrella => "artifacts:umbrella",
            Artifact::OnionRing => "artifacts:onion_ring",
        }
    }

    /// The artifact a registry id names, or None for any other item.
    #[must_use]
    pub fn from_item(item: &str) -> Option<Artifact> {
        Artifact::ALL
            .into_iter()
            .find(|artifact| artifact.item_id() == item)
    }

    /// The artifact whose registry name (the part after `artifacts:`) is
    /// `name`, or None: the spelling a loot table's `config_value` uses
    /// (`items.<name>.generateAsLoot`).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Artifact> {
        Artifact::ALL
            .into_iter()
            .find(|artifact| item_name(artifact.item_id()) == name)
    }

    /// The artifact's index in [`Artifact::ALL`].
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Artifact::BunnyHoppers => 0,
            Artifact::FeralClaws => 1,
            Artifact::ShockPendant => 2,
            Artifact::CrystalHeart => 3,
            Artifact::PowerGlove => 4,
            Artifact::PocketPiston => 5,
            Artifact::SteadfastSpikes => 6,
            Artifact::DiggingClaws => 7,
            Artifact::CloudInABottle => 8,
            Artifact::CharmOfShrinking => 9,
            Artifact::CharmOfSinking => 10,
            Artifact::NightVisionGoggles => 11,
            Artifact::ScarfOfInvisibility => 12,
            Artifact::Snorkel => 13,
            Artifact::AntidoteVessel => 14,
            Artifact::ObsidianSkull => 15,
            Artifact::PanicNecklace => 16,
            Artifact::VampiricGlove => 17,
            Artifact::FlamePendant => 18,
            Artifact::PickaxeHeater => 19,
            Artifact::RootedBoots => 20,
            Artifact::ChorusTotem => 21,
            Artifact::StriderShoes => 22,
            Artifact::FireGauntlet => 23,
            Artifact::ThornPendant => 24,
            Artifact::WitheredBracelet => 25,
            Artifact::LuckyScarf => 26,
            Artifact::SuperstitiousHat => 27,
            Artifact::WarpDrive => 28,
            Artifact::Umbrella => 29,
            Artifact::OnionRing => 30,
        }
    }
}

/// The artifacts a player wears. Upstream has one slot per artifact kind, so a
/// second copy adds nothing; the port records presence, not count, and only the
/// worn slot contributes (see [`worn_from_slots`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Loadout {
    present: [bool; 31],
}

impl Loadout {
    /// No artifact worn.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record one worn stack of `artifact`. A zero-count stack wears nothing.
    fn wear(&mut self, artifact: Artifact, count: u32) {
        if count > 0 {
            self.present[artifact.index()] = true;
        }
    }

    /// Whether this artifact is worn.
    #[must_use]
    pub fn has(self, artifact: Artifact) -> bool {
        self.present[artifact.index()]
    }
}

/// Build the worn loadout from `(Inventory slot, artifact, stack count)` rows:
/// only the off hand counts, so the same artifact in the main inventory or in
/// an armour slot grants nothing.
#[must_use]
pub fn worn_from_slots(slots: impl IntoIterator<Item = (u32, Artifact, u32)>) -> Loadout {
    let mut worn = Loadout::new();
    for (slot, artifact, count) in slots {
        if is_worn_slot(slot) {
            worn.wear(artifact, count);
        }
    }
    worn
}

/// Build the worn loadout from the rows `player_inventory_changed` reports:
/// the 41 `Inventory` slots in the same numbering as [`worn_from_slots`]
/// (40 is the off hand), so the event path and the per-tick path agree on
/// what "worn" means.
#[must_use]
pub fn worn_from_inventory_changed(
    slots: impl IntoIterator<Item = (u32, Artifact, u32)>,
) -> Loadout {
    worn_from_slots(slots)
}

/// A vanilla attribute modifier operation, named as the pin's
/// `PlayerMotion::set_modifier` takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    AddValue,
    AddMultipliedBase,
    AddMultipliedTotal,
}

impl Operation {
    /// The operation's pin name.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Operation::AddValue => "add_value",
            Operation::AddMultipliedBase => "add_multiplied_base",
            Operation::AddMultipliedTotal => "add_multiplied_total",
        }
    }
}

/// One attribute modifier the glue should set or remove.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeEffect {
    /// The vanilla attribute id (`minecraft:attack_speed`).
    pub attribute: &'static str,
    /// The modifier id, upstream's `<mod>/<item>/<attribute path>` shape
    /// (`ArtifactProperties.java:106-111`).
    pub id: &'static str,
    /// The modifier amount; ignored when `present` is false.
    pub amount: f64,
    pub operation: Operation,
    /// Whether the artifact is worn and enabled. False means the glue must
    /// remove the modifier (it may be left from an earlier tick).
    pub present: bool,
}

/// Every attribute modifier the three artifacts can apply, in a fixed order.
/// The glue calls `set_modifier` for each one with `present`, so an artifact
/// taken off or disabled removes its modifier on the next tick.
#[must_use]
pub fn attribute_effects(worn: &Loadout, config: &ServerConfig) -> Vec<AttributeEffect> {
    vec![
        AttributeEffect {
            attribute: "minecraft:attack_speed",
            id: "artifacts:feral_claws/attack_speed",
            amount: config.feral_claws_attack_speed_bonus,
            operation: Operation::AddMultipliedBase,
            present: config.feral_claws_enabled && worn.has(Artifact::FeralClaws),
        },
        AttributeEffect {
            attribute: "minecraft:jump_strength",
            id: "artifacts:bunny_hoppers/jump_strength",
            amount: config.bunny_hoppers_jump_strength_bonus,
            operation: Operation::AddMultipliedBase,
            present: config.bunny_hoppers_enabled && worn.has(Artifact::BunnyHoppers),
        },
        AttributeEffect {
            attribute: "minecraft:fall_damage_multiplier",
            id: "artifacts:bunny_hoppers/fall_damage_multiplier",
            amount: config.bunny_hoppers_fall_damage_multiplier,
            operation: Operation::AddMultipliedBase,
            present: config.bunny_hoppers_enabled && worn.has(Artifact::BunnyHoppers),
        },
        AttributeEffect {
            attribute: "minecraft:safe_fall_distance",
            id: "artifacts:bunny_hoppers/safe_fall_distance",
            amount: config.bunny_hoppers_safe_fall_distance_bonus,
            operation: Operation::AddValue,
            present: config.bunny_hoppers_enabled && worn.has(Artifact::BunnyHoppers),
        },
        AttributeEffect {
            attribute: "minecraft:max_health",
            id: "artifacts:crystal_heart/max_health",
            amount: config.crystal_heart_health_bonus,
            operation: Operation::AddValue,
            present: config.crystal_heart_enabled && worn.has(Artifact::CrystalHeart),
        },
        AttributeEffect {
            attribute: "minecraft:attack_damage",
            id: "artifacts:power_glove/attack_damage",
            amount: config.power_glove_attack_damage_bonus,
            operation: Operation::AddValue,
            present: config.power_glove_enabled && worn.has(Artifact::PowerGlove),
        },
        AttributeEffect {
            attribute: "minecraft:attack_knockback",
            id: "artifacts:pocket_piston/attack_knockback",
            amount: config.pocket_piston_attack_knockback_bonus,
            operation: Operation::AddValue,
            present: config.pocket_piston_enabled && worn.has(Artifact::PocketPiston),
        },
        AttributeEffect {
            attribute: "minecraft:knockback_resistance",
            id: "artifacts:steadfast_spikes/knockback_resistance",
            amount: config.steadfast_spikes_knockback_resistance,
            operation: Operation::AddValue,
            present: config.steadfast_spikes_enabled && worn.has(Artifact::SteadfastSpikes),
        },
        AttributeEffect {
            attribute: "minecraft:block_break_speed",
            id: "artifacts:digging_claws/block_break_speed",
            amount: config.digging_claws_block_break_speed_bonus,
            operation: Operation::AddMultipliedBase,
            present: config.digging_claws_enabled && worn.has(Artifact::DiggingClaws),
        },
        AttributeEffect {
            attribute: "minecraft:safe_fall_distance",
            id: "artifacts:cloud_in_a_bottle/safe_fall_distance",
            amount: config.cloud_in_a_bottle_safe_fall_distance_bonus,
            operation: Operation::AddValue,
            present: config.cloud_in_a_bottle_enabled && worn.has(Artifact::CloudInABottle),
        },
        AttributeEffect {
            attribute: "minecraft:scale",
            id: "artifacts:charm_of_shrinking/scale",
            amount: config.charm_of_shrinking_scale_modifier,
            operation: Operation::AddMultipliedTotal,
            present: config.charm_of_shrinking_enabled && worn.has(Artifact::CharmOfShrinking),
        },
        AttributeEffect {
            attribute: "minecraft:oxygen_bonus",
            id: "artifacts:charm_of_sinking/oxygen_bonus",
            amount: config.charm_of_sinking_oxygen_bonus,
            operation: Operation::AddValue,
            present: config.charm_of_sinking_enabled && worn.has(Artifact::CharmOfSinking),
        },
    ]
}

/// Whether the Night Vision Goggles are worn and enabled: upstream's
/// equipment effect runs on `EntityCondition.ALWAYS` while the slot is not
/// disabled (`EquipmentMobEffect.Ticker.wornTick`).
#[must_use]
pub fn grants_night_vision(worn: &Loadout, config: &ServerConfig) -> bool {
    config.night_vision_goggles_enabled && worn.has(Artifact::NightVisionGoggles)
}

/// Whether an active night vision instance is the one the goggles applied, so
/// taking them off may remove it: upstream's `onUnequip` removes only an
/// instance whose amplifier, particles and icon match the provider's and whose
/// remaining duration is short (a refreshed instance, never a potion's long or
/// infinite one).
#[must_use]
pub fn owns_night_vision_effect(
    amplifier: i32,
    visible: bool,
    show_icon: bool,
    duration_ticks: i32,
) -> bool {
    amplifier == NIGHT_VISION_GOGGLES_AMPLIFIER
        && !visible
        && show_icon
        && (0..=NIGHT_VISION_GOGGLES_OWNED_MAX_REMAINING_TICKS).contains(&duration_ticks)
}

/// Whether the Scarf of Invisibility is worn and enabled: upstream's
/// equipment effect runs while `config.enabled` is true
/// (`ModItems.java:224-231` picks `EntityCondition.ALWAYS` then, `NEVER`
/// otherwise) and the slot is not disabled
/// (`EquipmentMobEffect.Ticker.wornTick`).
#[must_use]
pub fn grants_invisibility(worn: &Loadout, config: &ServerConfig) -> bool {
    config.scarf_of_invisibility_enabled && worn.has(Artifact::ScarfOfInvisibility)
}

/// Whether an active invisibility instance is the one the scarf applied, so
/// taking it off may remove it: upstream's `onUnequip` removes only an
/// instance whose amplifier, particles and icon match the provider's and whose
/// remaining duration is short (a refreshed instance, never a potion's long or
/// infinite one).
#[must_use]
pub fn owns_invisibility_effect(
    amplifier: i32,
    visible: bool,
    show_icon: bool,
    duration_ticks: i32,
) -> bool {
    amplifier == SCARF_OF_INVISIBILITY_AMPLIFIER
        && !visible
        && show_icon
        && (0..=SCARF_OF_INVISIBILITY_OWNED_MAX_REMAINING_TICKS).contains(&duration_ticks)
}

/// The refresh duration in ticks for a configured duration in seconds:
/// upstream's `MobEffectProvider.getDuration` is `duration * 20 + 19`.
#[must_use]
pub fn snorkel_duration_ticks(seconds: i32) -> i32 {
    seconds * 20 + 19
}

/// The longest remainder the unequip rule treats as its own instance:
/// upstream's `EquipmentMobEffect.Ticker.onUnequip` compares
/// `endsWithin(getDuration(1) * 20 + 19)`, converting its own duration a
/// second time.
#[must_use]
pub fn snorkel_owned_max_remaining_ticks(config: &ServerConfig) -> i32 {
    snorkel_duration_ticks(config.snorkel_water_breathing_duration) * 20 + 19
}

/// Whether the Snorkel is worn and enabled.
#[must_use]
pub fn snorkel_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.snorkel_enabled && worn.has(Artifact::Snorkel)
}

/// Whether the worn Snorkel refreshes water breathing this tick: upstream's
/// condition is `ALWAYS` when `isInfinite`, else `REPLENISHING_AIR`
/// (`canBreathe`: not under water without its Origins compat).
#[must_use]
pub fn grants_water_breathing(worn: &Loadout, config: &ServerConfig, under_water: bool) -> bool {
    snorkel_active(worn, config) && (config.snorkel_is_infinite || !under_water)
}

/// Whether an active water breathing instance is the one the Snorkel applied,
/// so taking it off may remove it: upstream's `onUnequip` removes only an
/// instance whose amplifier, particles and icon match the provider's and whose
/// remaining duration is short (a refreshed instance, never a potion's long or
/// infinite one).
#[must_use]
pub fn owns_water_breathing_effect(
    config: &ServerConfig,
    amplifier: i32,
    visible: bool,
    show_icon: bool,
    duration_ticks: i32,
) -> bool {
    amplifier == SNORKEL_AMPLIFIER
        && !visible
        && show_icon
        && (0..=snorkel_owned_max_remaining_ticks(config)).contains(&duration_ticks)
}

/// Whether the Antidote Vessel is worn and enabled (`CureEffects.enabled`):
/// the same off-hand worn slot as every artifact.
#[must_use]
pub fn antidote_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.antidote_vessel_enabled && worn.has(Artifact::AntidoteVessel)
}

/// The duration the worn vessel rewrites an active effect to, or None to
/// leave it alone: upstream caps only effects in the cancellable tag whose
/// duration is finite and over `maxEffectDuration * 20` (`endsWithin`). A cap
/// of 0 means the effect is removed and not re-added
/// (`CureEffects.Ticker.wornTick`).
#[must_use]
pub fn capped_effect_duration(effect: &str, duration: i32, max_seconds: i32) -> Option<i32> {
    if !ANTIDOTE_VESSEL_CANCELLABLE.contains(&effect) {
        return None;
    }
    // Vanilla's infinite duration is -1: never touched (`isInfiniteDuration`).
    if duration < 0 {
        return None;
    }
    let max = max_seconds.saturating_mul(20);
    (duration > max).then_some(max)
}

/// Whether a damage type is in `#minecraft:is_lightning`
/// (`DamageImmunity.java:17-41`).
#[must_use]
pub fn is_lightning(damage_type: &str) -> bool {
    damage_type == LIGHTNING_DAMAGE_TYPE
}

/// The damage type tag upstream's Strider Shoes protect against
/// (`ModItems.java:650-663` on the 26.3 branch: `DamageImmunity(
/// config.cancelHotFloorDamage, DamageTypeTags.BURN_FROM_STEPPING,
/// EntityCondition.ALWAYS)`). 26.3's `#minecraft:burn_from_stepping` holds
/// exactly these entries (the prepared root's
/// `data/minecraft/tags/damage_type/burn_from_stepping.json`).
pub const HOT_FLOOR_DAMAGE_TYPES: [&str; 3] = [
    "minecraft:campfire",
    "minecraft:hot_floor",
    "minecraft:sulfur_cube_hot",
];

/// Whether a damage type is in `#minecraft:burn_from_stepping`.
#[must_use]
pub fn is_hot_floor(damage_type: &str) -> bool {
    HOT_FLOOR_DAMAGE_TYPES.contains(&damage_type)
}

/// Whether the Strider Shoes are worn and enabled (`ItemConfigs.StriderShoes`).
#[must_use]
pub fn strider_shoes_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.strider_shoes_enabled && worn.has(Artifact::StriderShoes)
}

/// Whether a worn artifact cancels this hit. Upstream makes the wearer
/// invulnerable to a damage type tag (`LivingEntityMixin.java:14-20` for the
/// Shock Pendant's `#minecraft:is_lightning` and the Strider Shoes'
/// `#minecraft:burn_from_stepping`); the port answers the same question at
/// `living_incoming_damage`.
#[must_use]
pub fn blocks_damage(worn: &Loadout, kind: &str, damage_type: &str, config: &ServerConfig) -> bool {
    kind == "minecraft:player"
        && ((config.shock_pendant_enabled
            && config.shock_pendant_cancel_lightning_damage
            && worn.has(Artifact::ShockPendant)
            && is_lightning(damage_type))
            || (config.strider_shoes_enabled
                && config.strider_shoes_cancel_hot_floor_damage
                && worn.has(Artifact::StriderShoes)
                && is_hot_floor(damage_type))
            || (nullifies_pearl_damage(worn, config) && damage_type == ENDER_PEARL_DAMAGE_TYPE))
}

/// Whether the Fire Gauntlet is worn and enabled. Upstream has no `enabled`
/// switch on it; the port's per-item switch is the same shape as every other
/// artifact's (`ItemConfigs.FireGauntlet`).
#[must_use]
pub fn fire_gauntlet_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.fire_gauntlet_enabled && worn.has(Artifact::FireGauntlet)
}

/// The fire ticks one hit sets: `fireDuration` seconds at 20 ticks per
/// second, truncated like upstream's `(int)` cast of the attribute value.
#[must_use]
pub fn fire_gauntlet_fire_ticks(fire_duration: f64) -> i32 {
    (fire_duration * f64::from(FIRE_GAUNTLET_TICKS_PER_SECOND)) as i32
}

/// Whether one melee hit ignites its target. Upstream's
/// `ArtifactHooks.onAttackBurningLivingHurt` skips a fire-immune victim and
/// otherwise calls `igniteForSeconds((int) ATTACK_BURNING_DURATION)`, which
/// does nothing at 0; the gauntlet's attribute is the mod's own, which this
/// pin cannot register, so the port applies the same duration directly.
#[must_use]
pub fn fire_gauntlet_ignites(active: bool, fire_immune: bool, fire_duration: f64) -> bool {
    active && !fire_immune && fire_gauntlet_fire_ticks(fire_duration) > 0
}

/// The gauntlet's damage after `wear` more points, saturating at
/// [`FIRE_GAUNTLET_MAX_DAMAGE`].
#[must_use]
pub fn fire_gauntlet_damage_after_attack(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(FIRE_GAUNTLET_MAX_DAMAGE)
}

/// Whether `wear` more points reach the gauntlet's break point: the glue
/// empties the worn slot at max damage, never leaving a spent 1500/1500 stack.
#[must_use]
pub fn fire_gauntlet_breaks_after_attack(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= FIRE_GAUNTLET_MAX_DAMAGE
}

/// The Power Glove's damage after `wear` more points, saturating at
/// [`POWER_GLOVE_MAX_DAMAGE`].
#[must_use]
pub fn power_glove_damage_after_attack(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(POWER_GLOVE_MAX_DAMAGE)
}

/// Whether `wear` more points reach the Power Glove's break point: the glue
/// empties the worn slot at max damage, never leaving a spent 1500/1500 glove.
#[must_use]
pub fn power_glove_breaks_after_attack(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= POWER_GLOVE_MAX_DAMAGE
}

/// Shock Pendant retaliation durability (26.3 `ItemConfigs.java:880-903`):
/// `TriggerBasedDurabilityCategory(50)` gives max damage 50; each
/// activation costs `damagePerActivation` (default 1, `:1346-1352`).
pub const SHOCK_PENDANT_MAX_DAMAGE: u32 = 50;

/// Durability lost per retaliation activation (`damagePerActivation`).
pub const SHOCK_PENDANT_DAMAGE_PER_ACTIVATION: u32 = 1;

/// Chance an attacker hit triggers a strike (`strikeChance`, default 0.25).
pub const SHOCK_PENDANT_STRIKE_CHANCE: f64 = 0.25;

/// Cooldown after an activation, in ticks (`defineCooldown(2)` seconds).
pub const SHOCK_PENDANT_COOLDOWN_TICKS: i32 = 40;

/// Whether one attacker hit strikes: upstream rolls only off cooldown
/// (`EquipmentSlotManager` skips on-cooldown slots) and fires when the
/// roll is under the strike chance (`RetaliationEffect.java:32-40`).
#[must_use]
pub fn retaliation_fires(roll: f64, cooldown_ticks: i32) -> bool {
    cooldown_ticks <= 0 && roll < SHOCK_PENDANT_STRIKE_CHANCE
}

/// The worn pendant's damage after one activation, saturating.
#[must_use]
pub fn damage_after_activation(current: u32) -> u32 {
    current.saturating_add(SHOCK_PENDANT_DAMAGE_PER_ACTIVATION)
}

/// Whether one activation at `current` wears the pendant to its break
/// point: the worn stack is gone, not left at max damage.
#[must_use]
pub fn breaks_after_activation(current: u32) -> bool {
    damage_after_activation(current) >= SHOCK_PENDANT_MAX_DAMAGE
}

/// The Flame Pendant's retaliation effect (`ModItems.java:294-306` on the
/// 26.3 branch: a `FireEffect` inside `RetaliationEffects`).
pub const FLAME_PENDANT_EFFECT_ID: &str = "minecraft:fire_resistance";
/// The effect's amplifier: the `FireEffect` builds its instance at level 0.
pub const FLAME_PENDANT_AMPLIFIER: i32 = 0;
/// The default probability one hit taken from a living attacker activates
/// (`ItemConfigs.FlamePendant.strikeChance`, a `FRACTION`, 0.40).
pub const FLAME_PENDANT_STRIKE_CHANCE_DEFAULT: f64 = 0.40;
/// The default fire duration in seconds (`fireDuration`, a `DURATION`, 10):
/// the attacker burns for it and the wearer's fire resistance lasts it.
pub const FLAME_PENDANT_FIRE_DURATION_DEFAULT: i32 = 10;
/// The default cooldown in seconds (`defineCooldown(2)`).
pub const FLAME_PENDANT_COOLDOWN_DEFAULT: i32 = 2;
/// Upstream's `ValueTypes.DURATION` range, in seconds, shared by the fire
/// duration and the cooldown (`0 .. 60 * 60 * 20`).
pub const FLAME_PENDANT_DURATION_MIN: i32 = 0;
pub const FLAME_PENDANT_DURATION_MAX: i32 = 60 * 60 * 20;
/// Upstream's `ValueTypes.FRACTION` range, for the strike chance.
pub const FLAME_PENDANT_STRIKE_CHANCE_MIN: f64 = 0.0;
pub const FLAME_PENDANT_STRIKE_CHANCE_MAX: f64 = 1.0;
/// The Flame Pendant's durability (`FlamePendant.durability` is a
/// `TriggerBasedDurabilityCategory(120)`, `ItemConfigs.java:517-545`),
/// carried as `minecraft:max_damage`.
pub const FLAME_PENDANT_MAX_DAMAGE: u32 = 120;
/// Durability lost per activation (`damagePerActivation`, the one-argument
/// `TriggerBasedDurabilityCategory`'s default 1): `activationParams()`
/// passes it into the `RetaliationEffects`, and
/// `RetaliationEffect.onLivingHurt` (`:30-40`) calls
/// `hurtAndBreak(itemDamage)` after a successful activation.
pub const FLAME_PENDANT_DAMAGE_PER_ACTIVATION: u32 = 1;

/// The fire ticks `FireEffect` applies: `igniteForSeconds` is
/// `setRemainingFireTicks(seconds * 20)`, and its own fire-resistance
/// instance uses exactly that duration (unlike `MobEffectProvider`'s +19).
#[must_use]
pub fn flame_pendant_fire_ticks(seconds: i32) -> i32 {
    seconds * 20
}

/// The cooldown in ticks: `RetaliationEffect` starts `cooldown * 20`.
#[must_use]
pub fn flame_pendant_cooldown_ticks(seconds: i32) -> i32 {
    seconds * 20
}

/// Whether the Flame Pendant is worn and enabled.
#[must_use]
pub fn flame_pendant_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.flame_pendant_enabled && worn.has(Artifact::FlamePendant)
}

/// Whether one Flame Pendant hit activates (`FireEffect.applyEffect`): the
/// strike roll is under the chance, the attacker is not fire immune and is
/// attackable, and the configured duration is positive.
#[must_use]
pub fn flame_pendant_ignites(
    roll: f64,
    chance: f64,
    attacker_fire_immune: bool,
    attacker_attackable: bool,
    fire_duration: i32,
) -> bool {
    roll < chance && !attacker_fire_immune && attacker_attackable && fire_duration > 0
}

/// The pendant's damage after `wear` more points, saturating at
/// [`FLAME_PENDANT_MAX_DAMAGE`].
#[must_use]
pub fn flame_pendant_damage_after_wear(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(FLAME_PENDANT_MAX_DAMAGE)
}

/// Whether `wear` more points reach the pendant's break point: the glue
/// empties the off hand, never leaving a spent 120/120 pendant.
#[must_use]
pub fn flame_pendant_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= FLAME_PENDANT_MAX_DAMAGE
}

/// The Thorn Pendant's retaliation (`ModItems.java:308-320` on the 26.3
/// branch: a `ThornsEffect` inside `RetaliationEffects`, `minDamage` and
/// `maxDamage` from `ItemConfigs.ThornPendant`).
/// The default probability one hit taken from a living attacker activates
/// (`ThornPendant.strikeChance`, a `FRACTION`, 0.50).
pub const THORN_PENDANT_STRIKE_CHANCE_DEFAULT: f64 = 0.50;
/// The default damage bounds (`minDamage` 2, `maxDamage` 6,
/// `NON_NEGATIVE_INT`).
pub const THORN_PENDANT_MIN_DAMAGE_DEFAULT: i32 = 2;
pub const THORN_PENDANT_MAX_DAMAGE_DEFAULT: i32 = 6;
/// The default cooldown in seconds (`defineCooldown(2)`).
pub const THORN_PENDANT_COOLDOWN_DEFAULT: i32 = 2;
/// The accepted bounds for the configured damage: non-negative, capped like
/// the other integer settings so a typo cannot ask for an absurd hit.
pub const THORN_PENDANT_DAMAGE_MIN: i32 = 0;
pub const THORN_PENDANT_DAMAGE_MAX: i32 = 1024;
/// Upstream's `ValueTypes.FRACTION` range, for the strike chance.
pub const THORN_PENDANT_STRIKE_CHANCE_MIN: f64 = 0.0;
pub const THORN_PENDANT_STRIKE_CHANCE_MAX: f64 = 1.0;
/// Upstream's `ValueTypes.DURATION` range, in seconds, for the cooldown.
pub const THORN_PENDANT_COOLDOWN_MIN: i32 = 0;
pub const THORN_PENDANT_COOLDOWN_MAX: i32 = 60 * 60 * 20;
/// The Thorn Pendant's durability (`ThornPendant.durability` is a
/// `TriggerBasedDurabilityCategory(150)`, `ItemConfigs.java:1033-1056`),
/// carried as `minecraft:max_damage`.
pub const THORN_PENDANT_MAX_DAMAGE: u32 = 150;
/// Durability lost per activation (`damagePerActivation`, the one-argument
/// `TriggerBasedDurabilityCategory`'s default 1): `ModItems.java:308-320`
/// passes `durability.damagePerActivation` into the `RetaliationEffects`
/// activation params, and `RetaliationEffect.onLivingHurt` (`:30-40`) calls
/// `hurtAndBreak(itemDamage)` after a successful retaliation.
pub const THORN_PENDANT_DAMAGE_PER_ACTIVATION: u32 = 1;

/// Whether the Thorn Pendant is worn and enabled.
#[must_use]
pub fn thorn_pendant_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.thorn_pendant_enabled && worn.has(Artifact::ThornPendant)
}

/// The damage one activation deals, upstream's `ThornsEffect.applyEffect`:
/// `minDamage + random.nextInt(maxDamage - minDamage + 1)`, with
/// `minDamage` lowered to `maxDamage` when the configured max is the smaller
/// one. `roll` is that draw, an integer in `0..max-min`.
#[must_use]
pub fn thorn_pendant_damage(min_damage: i32, max_damage: i32, roll: i32) -> i32 {
    let min_damage = min_damage.min(max_damage);
    let span = max_damage - min_damage + 1;
    min_damage + roll.clamp(0, span - 1)
}

/// Whether the strike roll wins for an attackable attacker: upstream's
/// `RetaliationEffect.onLivingHurt` gate (`random.nextDouble() <
/// strikeChance`) and `ThornsEffect.applyEffect`'s `attacker.attackable()`.
#[must_use]
pub fn thorn_pendant_strikes(roll: f64, chance: f64, attacker_attackable: bool) -> bool {
    roll < chance && attacker_attackable
}

/// Whether one hit activates the pendant (`RetaliationEffect.onLivingHurt`
/// then `ThornsEffect.applyEffect`): a won strike and a positive damage.
#[must_use]
pub fn thorn_pendant_activates(
    roll: f64,
    chance: f64,
    attacker_attackable: bool,
    damage: i32,
) -> bool {
    thorn_pendant_strikes(roll, chance, attacker_attackable) && damage > 0
}

/// The Thorn Pendant's ability line (`RetaliationEffect.addToTooltip`):
/// `thorns.constant` at a chance equal to 1, else `thorns.chance` with the
/// rounded percentage. A cosmetic ability (zero chance or zero max damage,
/// `ThornsEffect.isNonCosmetic`) adds nothing.
#[must_use]
pub fn thorn_pendant_tooltip(config: &ServerConfig) -> Vec<String> {
    if config.thorn_pendant_strike_chance <= 0.0 || config.thorn_pendant_max_damage <= 0 {
        return Vec::new();
    }
    if (config.thorn_pendant_strike_chance - 1.0).abs() < 1.0e-5 {
        vec!["Attacking entities are damaged as well".to_string()]
    } else {
        let chance = (config.thorn_pendant_strike_chance * 100.0).round() as i64;
        vec![format!("Has a {chance}% chance to damage attackers")]
    }
}

/// The pendant's damage after `wear` more points, saturating at
/// [`THORN_PENDANT_MAX_DAMAGE`].
#[must_use]
pub fn thorn_pendant_damage_after_wear(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(THORN_PENDANT_MAX_DAMAGE)
}

/// Whether `wear` more points reach the pendant's break point: the glue
/// empties the off hand, never leaving a spent 150/150 pendant.
#[must_use]
pub fn thorn_pendant_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= THORN_PENDANT_MAX_DAMAGE
}

/// The Withered Bracelet's attack effect (`ModItems.java:538-554` on the 26.3
/// branch: an `AttackEffect` carrying a
/// `MobEffectProvider(WITHER, witherLevel, witherDuration)`), added to a melee
/// target on a chance roll (`ItemConfigs.java:1201-1226`).
pub const WITHERED_BRACELET_EFFECT_ID: &str = "minecraft:wither";
/// The default probability one landed melee hit withers its target
/// (`WitheredBracelet.witherChance`, a `FRACTION`, 0.3).
pub const WITHERED_BRACELET_WITHER_CHANCE_DEFAULT: f64 = 0.3;
/// The default wither duration in seconds (`witherDuration`, a `DURATION`,
/// 8).
pub const WITHERED_BRACELET_WITHER_DURATION_DEFAULT: i32 = 8;
/// The default effect level (`witherLevel`, a `MOB_EFFECT_LEVEL`, 2): the
/// amplifier is one less.
pub const WITHERED_BRACELET_WITHER_LEVEL_DEFAULT: i32 = 2;
/// The default cooldown in seconds (`defineCooldown(2)`).
pub const WITHERED_BRACELET_COOLDOWN_DEFAULT: i32 = 2;
/// Upstream's `ValueTypes.FRACTION` range, for the wither chance.
pub const WITHERED_BRACELET_WITHER_CHANCE_MIN: f64 = 0.0;
pub const WITHERED_BRACELET_WITHER_CHANCE_MAX: f64 = 1.0;
/// Upstream's `ValueTypes.DURATION` range, in seconds, for the wither
/// duration.
pub const WITHERED_BRACELET_WITHER_DURATION_MIN: i32 = 0;
pub const WITHERED_BRACELET_WITHER_DURATION_MAX: i32 = 60 * 60 * 20;
/// Upstream's `ValueTypes.MOB_EFFECT_LEVEL` range.
pub const WITHERED_BRACELET_WITHER_LEVEL_MIN: i32 = 0;
pub const WITHERED_BRACELET_WITHER_LEVEL_MAX: i32 = 256;
/// Upstream's `ValueTypes.DURATION` range, in seconds, for the cooldown.
pub const WITHERED_BRACELET_COOLDOWN_MIN: i32 = 0;
pub const WITHERED_BRACELET_COOLDOWN_MAX: i32 = 60 * 60 * 20;

/// The Withered Bracelet's durability (`WitheredBracelet.durability` is a
/// `TriggerBasedDurabilityCategory(450)`, `ItemConfigs.java:1219`), carried as
/// `minecraft:max_damage`.
pub const WITHERED_BRACELET_MAX_DAMAGE: u32 = 450;
/// Durability lost per activation (`damagePerActivation` default 1,
/// `ItemConfigs.java:1342-1352`): `ModItems.java:538-556` carries it on the
/// `AttackEffect`, and `AttackEffect.onLivingHurt` (`:48-55`) hurts the worn
/// stack whenever its chance roll passes.
pub const WITHERED_BRACELET_DAMAGE_PER_ACTIVATION: u32 = 1;

/// The bracelet's damage after `wear` more points, saturating at
/// [`WITHERED_BRACELET_MAX_DAMAGE`].
#[must_use]
pub fn withered_bracelet_damage_after_wear(current: u32, wear: u32) -> u32 {
    current
        .saturating_add(wear)
        .min(WITHERED_BRACELET_MAX_DAMAGE)
}

/// Whether `wear` more points reach the bracelet's break point: the glue
/// empties the off hand, never leaving a spent 450/450 bracelet.
#[must_use]
pub fn withered_bracelet_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= WITHERED_BRACELET_MAX_DAMAGE
}

/// Whether the Withered Bracelet is worn and enabled (the port's per-item
/// switch; upstream has no `enabled` on it).
#[must_use]
pub fn withered_bracelet_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.withered_bracelet_enabled && worn.has(Artifact::WitheredBracelet)
}

/// The effect's duration: `MobEffectProvider.getDuration(1)` is
/// `duration * 20 + 19` (the 19 is vanilla's display remainder).
#[must_use]
pub fn withered_bracelet_wither_ticks(duration: i32) -> i32 {
    duration * 20 + 19
}

/// The effect's amplifier: `MobEffectProvider.getAmplifier` is `level - 1`.
#[must_use]
pub fn withered_bracelet_amplifier(level: i32) -> i32 {
    level - 1
}

/// Whether one landed melee hit withers its target: the provider is
/// non-cosmetic (`level > 0`, `duration > 0`,
/// `MobEffectProvider.isNonCosmetic`) and the roll is under the chance
/// (`AttackEffect.onLivingHurt`'s `chance > random.nextDouble()`).
#[must_use]
pub fn withered_bracelet_strikes(roll: f64, chance: f64, level: i32, duration: i32) -> bool {
    chance > 0.0 && level > 0 && duration > 0 && roll < chance
}

/// The Withered Bracelet's ability line (`AttackEffect.addToTooltip`):
/// `attack_effects.wither.constant` at a chance equal to 1, else
/// `attack_effects.wither.chance` (the lang line carries no percentage). A
/// cosmetic ability (zero chance, or a provider that cannot apply) adds
/// nothing.
#[must_use]
pub fn withered_bracelet_tooltip(config: &ServerConfig) -> Vec<String> {
    if config.withered_bracelet_wither_chance <= 0.0
        || config.withered_bracelet_wither_level <= 0
        || config.withered_bracelet_wither_duration <= 0
    {
        return Vec::new();
    }
    if (config.withered_bracelet_wither_chance - 1.0).abs() < 1.0e-5 {
        vec!["Causes the wearer's melee attacks to inflict a wither effect".to_string()]
    } else {
        vec!["Melee attacks have a chance to inflict a wither effect".to_string()]
    }
}

/// The Onion Ring's food value (`new FoodProperties.Builder().nutrition(2)`,
/// `ModItems.java:512-524` on the 26.3 branch), carried as the item's
/// `minecraft:food` component.
pub const ONION_RING_NUTRITION: i32 = 2;
/// `minecraft:haste`, the effect the ring's `POST_EATING_EFFECTS` carries.
pub const ONION_RING_EFFECT_ID: &str = "minecraft:haste";
/// The default haste duration in seconds per restored food point
/// (`OnionRing.hasteDurationPerFoodPoint`, a `DURATION`, 6).
pub const ONION_RING_HASTE_DURATION_PER_FOOD_POINT_DEFAULT: i32 = 6;
/// The default effect level (`OnionRing.hasteLevel`, a `MOB_EFFECT_LEVEL`,
/// 2): the amplifier is one less.
pub const ONION_RING_HASTE_LEVEL_DEFAULT: i32 = 2;
/// Upstream's `ValueTypes.DURATION` range, in seconds.
pub const ONION_RING_HASTE_DURATION_PER_FOOD_POINT_MIN: i32 = 0;
pub const ONION_RING_HASTE_DURATION_PER_FOOD_POINT_MAX: i32 = 60 * 60 * 20;
/// Upstream's `ValueTypes.MOB_EFFECT_LEVEL` range.
pub const ONION_RING_HASTE_LEVEL_MIN: i32 = 0;
pub const ONION_RING_HASTE_LEVEL_MAX: i32 = 256;
/// The full food bar (`FoodData.MAX_FOOD`).
pub const MAX_FOOD_LEVEL: i32 = 20;

/// The food points a consumed food actually restores:
/// `PostEatingEffect.applyEffects`'s `min(nutrition, 20 - foodLevel)`, never
/// negative (a full bar restores nothing).
#[must_use]
pub fn onion_ring_food_points_restored(nutrition: i32, food_level: i32) -> i32 {
    nutrition.min(MAX_FOOD_LEVEL - food_level).max(0)
}

/// The haste duration in ticks for the points a food restored:
/// `MobEffectProvider.getDuration(points)` is
/// `duration * 20 * points + 19` (the 19 is vanilla's display remainder).
#[must_use]
pub fn onion_ring_haste_ticks(duration_per_food_point: i32, food_points_restored: i32) -> i32 {
    duration_per_food_point * 20 * food_points_restored + 19
}

/// The effect's amplifier: `MobEffectProvider.getAmplifier` is `level - 1`.
#[must_use]
pub fn onion_ring_amplifier(level: i32) -> i32 {
    level - 1
}

/// Whether the provider applies at all: `MobEffectProvider.isNonCosmetic`
/// (a positive level and duration) with at least one restored point.
#[must_use]
pub fn onion_ring_applies(
    level: i32,
    duration_per_food_point: i32,
    food_points_restored: i32,
) -> bool {
    level > 0 && duration_per_food_point > 0 && food_points_restored > 0
}

/// The ring's durability (`OnionRing.durability` is a
/// `TriggerBasedDurabilityCategory(640)`, `ItemConfigs.java:708-723`), carried
/// as `minecraft:max_damage`.
pub const ONION_RING_MAX_DAMAGE: u32 = 640;

/// Durability lost per haste application (`damagePerActivation`, the
/// one-argument `TriggerBasedDurabilityCategory`'s default 1,
/// `ItemConfigs.java:1341-1355`): `PostEatingEffect.applyEffects` hurts the
/// stack carrying the component by this amount every time the provider applies.
pub const ONION_RING_DAMAGE_PER_ACTIVATION: u32 = 1;

/// The ring's damage after `wear` more points, saturating at
/// [`ONION_RING_MAX_DAMAGE`].
#[must_use]
pub fn onion_ring_damage_after_wear(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(ONION_RING_MAX_DAMAGE)
}

/// Whether `wear` more points reach the ring's break point: the glue empties
/// the worn slot at max damage, never leaving a spent 640/640 stack.
#[must_use]
pub fn onion_ring_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= ONION_RING_MAX_DAMAGE
}

/// `minecraft:fortune`, the one enchantment the Lucky Scarf raises
/// (`EnchantmentLevelModifier.SUPPORTED_ENCHANTMENTS` also names looting, lure
/// and luck_of_the_sea; the Superstitious Hat carries looting).
pub const FORTUNE_ENCHANTMENT_ID: &str = "minecraft:fortune";

/// The Lucky Scarf's extra fortune levels (`LuckyScarf.fortuneLevelBonus`,
/// `ItemConfigs.java:653-657`, a `ValueTypes.ENCHANTMENT_LEVEL`, 0..=100).
pub const LUCKY_SCARF_FORTUNE_LEVEL_BONUS_DEFAULT: i32 = 1;
/// `ValueTypes.ENCHANTMENT_LEVEL`'s range, the clamp for the configured bonus.
pub const LUCKY_SCARF_FORTUNE_LEVEL_BONUS_MIN: i32 = 0;
pub const LUCKY_SCARF_FORTUNE_LEVEL_BONUS_MAX: i32 = 100;

/// Whether the Lucky Scarf is worn and enabled.
#[must_use]
pub fn lucky_scarf_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.lucky_scarf_enabled && worn.has(Artifact::LuckyScarf)
}

/// The extra levels the scarf grants `enchantment`: upstream's
/// `EnchantmentLevelModifier` sums the wearer's abilities whose enchantment
/// matches and `isNonCosmetic` skips an amount of 0. Only fortune is carried.
#[must_use]
pub fn lucky_scarf_bonus(worn: &Loadout, config: &ServerConfig, enchantment: &str) -> u32 {
    if enchantment != FORTUNE_ENCHANTMENT_ID || !lucky_scarf_active(worn, config) {
        return 0;
    }
    u32::try_from(config.lucky_scarf_fortune_level_bonus).unwrap_or(0)
}

/// The level a block's loot table reads after the scarf: the level it started
/// with plus the scarf's bonus, saturating (a `u32` cannot be negative, and the
/// pin counts a level above 1024 as 1024).
#[must_use]
pub fn with_lucky_scarf_level(
    level: u32,
    worn: &Loadout,
    config: &ServerConfig,
    enchantment: &str,
) -> u32 {
    level.saturating_add(lucky_scarf_bonus(worn, config, enchantment))
}

/// The Lucky Scarf's durability (`LuckyScarf.durability` is a
/// `DurabilityCategory(256)`, `ItemConfigs.java:664-674`), carried as
/// `minecraft:max_damage`.
pub const LUCKY_SCARF_MAX_DAMAGE: u32 = 256;
/// Durability lost per ore mined (`damagePerOreMined` default 1,
/// `ItemConfigs.java:667-669`): `ArtifactProperties.damageOnOreMined` (`:195`)
/// carries a `DamageOnBlockMined` gated on `ModTags.ORES` (`#c:ores`), and
/// `DamageOnBlockMined.onBlockBroken` (`:37-42`) hurts every equipped stack
/// carrying it.
pub const LUCKY_SCARF_DAMAGE_PER_ORE_MINED: u32 = 1;

/// The scarf's damage after `wear` more points, saturating at
/// [`LUCKY_SCARF_MAX_DAMAGE`].
#[must_use]
pub fn lucky_scarf_damage_after_wear(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(LUCKY_SCARF_MAX_DAMAGE)
}

/// Whether `wear` more points reach the scarf's break point: the glue empties
/// the off hand, never leaving a spent 256/256 scarf.
#[must_use]
pub fn lucky_scarf_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= LUCKY_SCARF_MAX_DAMAGE
}

/// The Lucky Scarf's ability lines (`EnchantmentLevelModifier.addToTooltip`):
/// the single-level line at exactly 1, the counted one otherwise, nothing for
/// a cosmetic amount.
fn lucky_scarf_tooltip(config: &ServerConfig) -> Vec<String> {
    if config.lucky_scarf_fortune_level_bonus <= 0 {
        return Vec::new();
    }
    if config.lucky_scarf_fortune_level_bonus == 1 {
        vec!["Applies an extra level of fortune to mined blocks".to_string()]
    } else {
        vec![format!(
            "Applies {} extra levels of fortune to mined blocks",
            config.lucky_scarf_fortune_level_bonus
        )]
    }
}

/// `minecraft:looting`, the one enchantment the Superstitious Hat raises
/// (`EnchantmentLevelModifier.SUPPORTED_ENCHANTMENTS` also names fortune, lure
/// and luck_of_the_sea; this artifact carries looting).
pub const LOOTING_ENCHANTMENT_ID: &str = "minecraft:looting";

/// The Superstitious Hat's extra looting levels
/// (`SuperstitiousHat.lootingLevelBonus`, `ItemConfigs.java:1022-1024`, a
/// `ValueTypes.ENCHANTMENT_LEVEL`, 0..=100).
pub const SUPERSTITIOUS_HAT_LOOTING_LEVEL_BONUS_DEFAULT: i32 = 1;
/// `ValueTypes.ENCHANTMENT_LEVEL`'s range, the clamp for the configured bonus.
pub const SUPERSTITIOUS_HAT_LOOTING_LEVEL_BONUS_MIN: i32 = 0;
pub const SUPERSTITIOUS_HAT_LOOTING_LEVEL_BONUS_MAX: i32 = 100;

/// Whether the Superstitious Hat is worn and enabled.
#[must_use]
pub fn superstitious_hat_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.superstitious_hat_enabled && worn.has(Artifact::SuperstitiousHat)
}

/// The extra levels the hat grants `enchantment`: upstream's
/// `EnchantmentLevelModifier` sums the wearer's abilities whose enchantment
/// matches and `isNonCosmetic` skips an amount of 0. Only looting is carried.
#[must_use]
pub fn superstitious_hat_bonus(worn: &Loadout, config: &ServerConfig, enchantment: &str) -> u32 {
    if enchantment != LOOTING_ENCHANTMENT_ID || !superstitious_hat_active(worn, config) {
        return 0;
    }
    u32::try_from(config.superstitious_hat_looting_level_bonus).unwrap_or(0)
}

/// The level an entity's loot table reads after the hat: the level it started
/// with plus the hat's bonus, saturating (a `u32` cannot be negative, and the
/// pin counts a level above 1024 as 1024).
#[must_use]
pub fn with_superstitious_hat_level(
    level: u32,
    worn: &Loadout,
    config: &ServerConfig,
    enchantment: &str,
) -> u32 {
    level.saturating_add(superstitious_hat_bonus(worn, config, enchantment))
}

/// The Superstitious Hat's ability lines (`EnchantmentLevelModifier.addToTooltip`):
/// the single-level line at exactly 1, the counted one otherwise, nothing for
/// a cosmetic amount.
fn superstitious_hat_tooltip(config: &ServerConfig) -> Vec<String> {
    if config.superstitious_hat_looting_level_bonus <= 0 {
        return Vec::new();
    }
    if config.superstitious_hat_looting_level_bonus == 1 {
        vec!["Applies an extra level of looting to killed entities".to_string()]
    } else {
        vec![format!(
            "Applies {} extra levels of looting to killed entities",
            config.superstitious_hat_looting_level_bonus
        )]
    }
}

/// The Warp Drive's hunger cost (`WarpDrive.hungerCost`, 26.3 branch
/// `ItemConfigs.java`, a `ValueTypes.NON_NEGATIVE_INT` defaulting to 2).
pub const WARP_DRIVE_HUNGER_COST_DEFAULT: i32 = 2;
/// The cooldown a kept pearl throw starts on the drive, in seconds
/// (`WarpDrive.cooldown`, `defineCooldown(0)`).
pub const WARP_DRIVE_COOLDOWN_DEFAULT: i32 = 0;
/// `ValueTypes.NON_NEGATIVE_INT`'s range, the clamp for the configured cost.
pub const WARP_DRIVE_HUNGER_COST_MIN: i32 = 0;
pub const WARP_DRIVE_HUNGER_COST_MAX: i32 = i32::MAX;
/// `ValueTypes.DURATION`'s range in seconds, the clamp for the cooldown.
pub const WARP_DRIVE_COOLDOWN_MIN: i32 = 0;
pub const WARP_DRIVE_COOLDOWN_MAX: i32 = 60 * 60 * 20;
/// The most one kept pearl may cost, however the config is set:
/// `EnderPearlItemMixin`'s `minInt(20, foodCost)`.
pub const WARP_DRIVE_MAX_HUNGER_COST: i32 = 20;
/// Ticks in one second, for the cooldown conversion.
pub const WARP_DRIVE_TICKS_PER_SECOND: i32 = 20;
/// The thrown item the drive discounts (`EnderpearlItem`).
pub const ENDER_PEARL_ID: &str = "minecraft:ender_pearl";
/// The damage type of the pearl's teleport hurt (the pin:
/// `hurt_player_by("minecraft:ender_pearl", damage)`).
pub const ENDER_PEARL_DAMAGE_TYPE: &str = "minecraft:ender_pearl";

/// Whether the Warp Drive is worn and enabled.
#[must_use]
pub fn warp_drive_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.warp_drive_enabled && worn.has(Artifact::WarpDrive)
}

/// The food points one kept pearl costs: upstream's `minInt(20, hungerCost)`.
#[must_use]
pub fn pearl_hunger_cost(config: &ServerConfig) -> i32 {
    config
        .warp_drive_hunger_cost
        .clamp(0, WARP_DRIVE_MAX_HUNGER_COST)
}

/// Whether a pearl throw is kept instead of consuming the pearl: the drive is
/// worn, and the cost is payable (enough food, or creative).
#[must_use]
pub fn pearl_is_kept(
    worn: &Loadout,
    config: &ServerConfig,
    food_level: i32,
    creative: bool,
) -> bool {
    warp_drive_active(worn, config) && (creative || food_level >= pearl_hunger_cost(config))
}

/// The food level after a kept throw: the cost taken unless creative, never
/// below zero (`FoodData.setFoodLevel`).
#[must_use]
pub fn food_after_pearl(food_level: i32, cost: i32, creative: bool) -> i32 {
    if creative {
        food_level
    } else {
        food_level.saturating_sub(cost).max(0)
    }
}

/// The cooldown in ticks a kept throw starts: `cooldown * 20`.
#[must_use]
pub fn pearl_cooldown_ticks(seconds: i32) -> i32 {
    seconds.max(0).saturating_mul(WARP_DRIVE_TICKS_PER_SECOND)
}

/// Whether the drive nullifies the pearl's teleport damage
/// (`ThrownEnderPearlMixin`: the immunity component skips `hurtServer`).
#[must_use]
pub fn nullifies_pearl_damage(worn: &Loadout, config: &ServerConfig) -> bool {
    warp_drive_active(worn, config) && config.warp_drive_nullify_ender_pearl_damage
}

/// The drive's durability (`WarpDrive.durability` is a
/// `TriggerBasedDurabilityCategory(128)`, `ItemConfigs.java:1163-1185`), carried
/// as `minecraft:max_damage`.
pub const WARP_DRIVE_MAX_DAMAGE: u32 = 128;

/// Durability lost per kept pearl (`damagePerActivation`, the one-argument
/// `TriggerBasedDurabilityCategory`'s default 1, `ItemConfigs.java:1341-1355`):
/// `EnderPearlItemMixin` hurts the stack carrying the component by this amount
/// every time the pearl is kept.
pub const WARP_DRIVE_DAMAGE_PER_ACTIVATION: u32 = 1;

/// The drive's damage after `wear` more points, saturating at
/// [`WARP_DRIVE_MAX_DAMAGE`].
#[must_use]
pub fn warp_drive_damage_after_wear(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(WARP_DRIVE_MAX_DAMAGE)
}

/// Whether `wear` more points reach the drive's break point: the glue empties
/// the worn slot at max damage, never leaving a spent 128/128 stack.
#[must_use]
pub fn warp_drive_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= WARP_DRIVE_MAX_DAMAGE
}

/// The Warp Drive's two upstream ability lines
/// (`ender_pearl_hunger_cost.{cost,free}` and `ender_pearl_damage_immunity`).
fn warp_drive_tooltip(config: &ServerConfig) -> Vec<String> {
    let mut lines = Vec::new();
    if config.warp_drive_hunger_cost == 0 {
        lines.push("Ender Pearls are not consumed when thrown".to_string());
    } else {
        lines.push("Ender Pearls are not consumed, but cost hunger instead".to_string());
    }
    if config.warp_drive_nullify_ender_pearl_damage {
        lines.push("Ender Pearls deal no damage".to_string());
    }
    lines
}

/// The umbrella's shield switch (`ItemConfigs.Umbrella.isShield`, default
/// true): upstream gives the item vanilla `BLOCKS_ATTACKS` only when it is on.
pub const UMBRELLA_IS_SHIELD_DEFAULT: bool = true;

/// `#minecraft:bypasses_shield` at 26.3, the umbrella's `BlocksAttacks`
/// `bypassedBy` set (the prepared root's
/// `data/minecraft/tags/damage_type/bypasses_shield.json`: its own entries plus
/// `#minecraft:bypasses_armor`, expanded). A hit in it is never blocked.
pub const SHIELD_BYPASS_DAMAGE_TYPES: [&str; 30] = [
    // #minecraft:bypasses_armor
    "minecraft:on_fire",
    "minecraft:in_wall",
    "minecraft:cramming",
    "minecraft:drown",
    "minecraft:fly_into_wall",
    "minecraft:generic",
    "minecraft:wither",
    "minecraft:dragon_breath",
    "minecraft:starve",
    "minecraft:fall",
    "minecraft:ender_pearl",
    "minecraft:freeze",
    "minecraft:stalagmite",
    "minecraft:magic",
    "minecraft:indirect_magic",
    "minecraft:out_of_world",
    "minecraft:generic_kill",
    "minecraft:sonic_boom",
    "minecraft:outside_border",
    // the tag's own entries
    "minecraft:cactus",
    "minecraft:campfire",
    "minecraft:dry_out",
    "minecraft:falling_anvil",
    "minecraft:falling_stalactite",
    "minecraft:hot_floor",
    "minecraft:sulfur_cube_hot",
    "minecraft:in_fire",
    "minecraft:lava",
    "minecraft:lightning_bolt",
    "minecraft:sweet_berry_bush",
];

/// Whether a damage type is in `#minecraft:bypasses_shield`.
#[must_use]
pub fn bypasses_shield(damage_type: &str) -> bool {
    SHIELD_BYPASS_DAMAGE_TYPES.contains(&damage_type)
}

/// Whether the umbrella's shield half is active: the item enabled, its
/// `isShield` switch on, and the umbrella worn in the off hand.
#[must_use]
pub fn umbrella_shield_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.umbrella_enabled && config.umbrella_is_shield && worn.has(Artifact::Umbrella)
}

/// What a worn umbrella stops of a hit, or `None` to leave the event alone:
/// the whole hit. Upstream's shield reduction takes a 90-degree angle with
/// base 0 and factor 1, and the pin stops all of a forced block ("a block
/// forced on a hit vanilla lets through stops all of it"). A type in
/// `#minecraft:bypasses_shield` is never stopped, as the component's
/// `bypassedBy`, and a zero-damage hit has nothing to stop.
#[must_use]
pub fn umbrella_blocked_damage(
    worn: &Loadout,
    config: &ServerConfig,
    damage_type: &str,
    damage: f32,
) -> Option<f32> {
    (umbrella_shield_active(worn, config) && !bypasses_shield(damage_type) && damage > 0.0)
        .then_some(damage)
}

/// The umbrella's glider switch (`ItemConfigs.Umbrella.isGlider`, default
/// true): upstream gives the item its `HANDHELD_GLIDER` ability only when it
/// is on.
pub const UMBRELLA_IS_GLIDER_DEFAULT: bool = true;

/// `minecraft:slow_falling`, the effect that cancels the umbrella's glide
/// (`UmbrellaHelper.shouldGlide`: `!entity.hasEffect(MobEffects.SLOW_FALLING)`).
pub const SLOW_FALLING_EFFECT_ID: &str = "minecraft:slow_falling";

/// Whether one hand holds the umbrella upright
/// (`UmbrellaHelper.isHoldingUmbrellaUpright`): the umbrella in it, the
/// glider ability on, and that hand not being used or swung.
#[must_use]
pub fn umbrella_held_upright(
    is_umbrella: bool,
    glider_enabled: bool,
    using_that_hand: bool,
    swinging_that_hand: bool,
) -> bool {
    is_umbrella && glider_enabled && !using_that_hand && !swinging_that_hand
}

/// Whether the wearer counts as "sinking": upstream reads its SINKING
/// component on an equipped item (the charm of sinking carries it at its
/// `enabled` config value). The port's one worn slot stands in: the worn
/// charm of sinking, enabled.
#[must_use]
pub fn sinking_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.charm_of_sinking_enabled && worn.has(Artifact::CharmOfSinking)
}

/// The glide rule, upstream's `UmbrellaHelper.shouldGlide`: airborne,
/// descending, without slow falling, not in water unless sinking, and
/// holding the umbrella upright. When it holds, upstream zeroes
/// `fallDistance` every tick.
#[must_use]
pub fn umbrella_glide_applies(
    on_ground: bool,
    velocity_y: f64,
    has_slow_falling: bool,
    in_water: bool,
    sinking: bool,
    holding_upright: bool,
) -> bool {
    !on_ground
        && velocity_y < 0.0
        && !has_slow_falling
        && !(in_water && !sinking)
        && holding_upright
}

/// `ToolMaterial.STONE.attackDamageBonus()` at 26.3, the umbrella's main-hand
/// `ATTACK_DAMAGE` bonus (`ModItems.java:70-120`, operation `ADD_VALUE`). The
/// vanilla sword tables read it as stone 4.0 - wood 3.0 = 1.0.
pub const UMBRELLA_ATTACK_DAMAGE_BONUS: f64 = 1.0;

/// `(1 / 0.75F) - 4`, the umbrella's main-hand `ATTACK_SPEED` modifier
/// (`ModItems.java:70-120`, operation `ADD_VALUE`): the player's base 4.0
/// reads 1.3333.
pub const UMBRELLA_ATTACK_SPEED_MODIFIER: f64 = (1.0 / 0.75) - 4.0;

/// The umbrella's main-hand weapon modifiers: while it is held in the main
/// hand, upstream's `ItemAttributeModifiers` add `ATTACK_DAMAGE` +1 (the stone
/// tier's bonus) and `ATTACK_SPEED` -2.6667, both `ADD_VALUE` on
/// `EquipmentSlotGroup.MAINHAND` (`ModItems.java:70-120`). The port keys them
/// on the main-hand stack, not the worn off-hand slot, and names the modifier
/// ids in its own namespace instead of vanilla's
/// `minecraft:base_attack_{damage,speed}` so they never collide with a held
/// item's own modifiers; the amounts are upstream's.
#[must_use]
pub fn umbrella_weapon_effects(
    held_in_main_hand: bool,
    config: &ServerConfig,
) -> [AttributeEffect; 2] {
    let present = config.umbrella_enabled && held_in_main_hand;
    [
        AttributeEffect {
            attribute: "minecraft:attack_damage",
            id: "artifacts:umbrella/attack_damage",
            amount: UMBRELLA_ATTACK_DAMAGE_BONUS,
            operation: Operation::AddValue,
            present,
        },
        AttributeEffect {
            attribute: "minecraft:attack_speed",
            id: "artifacts:umbrella/attack_speed",
            amount: UMBRELLA_ATTACK_SPEED_MODIFIER,
            operation: Operation::AddValue,
            present,
        },
    ]
}

/// The umbrella's `minecraft:attack_range` component (`ModItems.java:70-120`:
/// `new AttackRange(0, 3.5F, 0, 5.5F, 0.25F, 0.5F)`): the player's reach in
/// survival and in creative, the hitbox margin and the factor a mob's reach is
/// scaled by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UmbrellaAttackRange {
    pub min_reach: f32,
    pub max_reach: f32,
    pub min_creative_reach: f32,
    pub max_creative_reach: f32,
    pub hitbox_margin: f32,
    pub mob_factor: f32,
}

impl UmbrellaAttackRange {
    /// `AttackRange.isInRange` for a player: the eye's distance to the target
    /// box against the player range (creative's pair in creative mode), the
    /// hitbox margin added to either end (the SDK's `ItemAttackRange::contains`
    /// with no server buffer). The bounds are inclusive.
    #[must_use]
    pub fn reaches(self, distance: f64, creative: bool) -> bool {
        let (min, max) = if creative {
            (self.min_creative_reach, self.max_creative_reach)
        } else {
            (self.min_reach, self.max_reach)
        };
        let margin = f64::from(self.hitbox_margin);
        distance >= f64::from(min) - margin && distance <= f64::from(max) + margin
    }
}

/// Upstream's attack range: `AttackRange(0, 3.5, 0, 5.5, 0.25, 0.5)`, carried
/// as `minecraft:attack_range` on the umbrella item.
pub const UMBRELLA_ATTACK_RANGE: UmbrellaAttackRange = UmbrellaAttackRange {
    min_reach: 0.0,
    max_reach: 3.5,
    min_creative_reach: 0.0,
    max_creative_reach: 5.5,
    hitbox_margin: 0.25,
    mob_factor: 0.5,
};

/// The umbrella's melee damage type: upstream sets `DataComponents.DAMAGE_TYPE`
/// to `DamageTypes.SPEAR` (`ModItems.java:70-120`), so its hits are
/// `minecraft:spear` (in `#minecraft:no_knockback` and
/// `#minecraft:is_player_attack`) instead of `minecraft:player_attack`. The
/// pin reads a held stack's `minecraft:damage_type` for the melee source
/// (`stack_melee_damage_type`, `mace.rs`), so the component is the whole rule.
pub const UMBRELLA_DAMAGE_TYPE: &str = "minecraft:spear";

/// The umbrella's durability (`ItemConfigs.Umbrella.Durability` on the 26.3
/// branch: `super(336 * 2)` - "twice that of a normal shield" - so max damage
/// 672), carried as `minecraft:max_damage`.
pub const UMBRELLA_MAX_DAMAGE: u32 = 672;

/// Durability lost per landed attack (`damagePerAttack`, default 1), carried
/// as `minecraft:weapon`'s `item_damage_per_attack`
/// (`ModItems.java:107` `delayedComponent(WEAPON, _ -> new Weapon(…))`).
pub const UMBRELLA_DAMAGE_PER_ATTACK: u32 = 1;

/// The held umbrella's damage after `attacks` landed hits, saturating at
/// [`UMBRELLA_MAX_DAMAGE`]: the engine's `weapon_wear` wears a held weapon by
/// its `minecraft:weapon` `item_damage_per_attack` per hit while the item has
/// max damage (`mace.rs:472-483`). This is the arithmetic the in-game leg
/// reads back from `ctl inventory`.
#[must_use]
pub fn umbrella_damage_after_attacks(attacks: u32) -> u32 {
    umbrella_damage_after_wear(0, attacks.saturating_mul(UMBRELLA_DAMAGE_PER_ATTACK))
}

/// Whether the hit at `current` wears the umbrella to its break point: the
/// engine empties the main hand at max damage, never leaving a spent
/// 672/672 stack.
#[must_use]
pub fn umbrella_breaks_after_attack(current: u32) -> bool {
    umbrella_breaks_after_wear(current, UMBRELLA_DAMAGE_PER_ATTACK)
}

/// The blocked-attack wear's threshold: upstream's
/// `BlocksAttacks.ItemDamageFunction(3, …)` costs a shield nothing for a hit
/// it stops below 3 damage.
pub const UMBRELLA_BLOCKED_ATTACK_THRESHOLD: f32 = 3.0;

/// The constant wear of a blocked hit (`damagePerBlockedAttackBase`,
/// default 1 in `ItemConfigs.Umbrella.Durability`).
pub const UMBRELLA_DAMAGE_PER_BLOCKED_ATTACK_BASE: f32 = 1.0;

/// The fraction of the stopped damage added to the wear
/// (`damagePerBlockedAttackFactor`, default 1).
pub const UMBRELLA_DAMAGE_PER_BLOCKED_ATTACK_FACTOR: f32 = 1.0;

/// The wear one blocked hit costs the umbrella, upstream's
/// `ItemDamageFunction(3, base, factor)` applied to the damage the shield
/// stopped: nothing below the threshold, else `floor(base + factor * damage)`.
/// The port forces the block in `living_shield_block`, where the vanilla
/// `BlocksAttacks` wear never runs, so the glue applies this rule itself.
#[must_use]
pub fn umbrella_blocked_wear(damage: f32) -> u32 {
    if damage < UMBRELLA_BLOCKED_ATTACK_THRESHOLD {
        return 0;
    }
    let base = UMBRELLA_DAMAGE_PER_BLOCKED_ATTACK_BASE;
    let factor = UMBRELLA_DAMAGE_PER_BLOCKED_ATTACK_FACTOR;
    (base + factor * damage).floor() as u32
}

/// The umbrella's damage after `wear` more points, saturating at
/// [`UMBRELLA_MAX_DAMAGE`].
#[must_use]
pub fn umbrella_damage_after_wear(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(UMBRELLA_MAX_DAMAGE)
}

/// Whether `wear` more points reach the umbrella's break point: the engine
/// empties the slot at max damage, never leaving a spent 672/672 stack.
#[must_use]
pub fn umbrella_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= UMBRELLA_MAX_DAMAGE
}

/// The Pickaxe Heater's auto-smelt rule (`ModItems.java:531-537` on the 26.3
/// branch: the `AUTO_SMELT` component carries `config.enabled`;
/// `ArtifactHooks.applySmeltOresAbility` smelts a raw-material drop of a mined
/// ore through the smelting recipe and multiplies the result's count by the
/// drop's). The port carries the recipe table vanilla ships, one row per raw
/// material: (drop, smelting result, the recipe's result count).
pub const PICKAXE_HEATER_SMELTING: [(&str, &str, u32); 3] = [
    ("minecraft:raw_iron", "minecraft:iron_ingot", 1),
    ("minecraft:raw_gold", "minecraft:gold_ingot", 1),
    ("minecraft:raw_copper", "minecraft:copper_ingot", 1),
];

/// Whether the Pickaxe Heater is worn and enabled.
#[must_use]
pub fn pickaxe_heater_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.pickaxe_heater_enabled && worn.has(Artifact::PickaxeHeater)
}

/// The Pickaxe Heater's durability (`PickaxeHeater.durability` is a
/// `DurabilityCategory(256)`, `ItemConfigs.java:746-768`), carried as
/// `minecraft:max_damage`.
pub const PICKAXE_HEATER_MAX_DAMAGE: u32 = 256;
/// Durability lost per ore mined (`damagePerOreMined` default 1,
/// `ItemConfigs.java:760-763`): `ArtifactProperties.damageOnOreMined` (`:195`)
/// carries a `DamageOnBlockMined` gated on `ModTags.ORES` (`#c:ores`), and
/// `DamageOnBlockMined.onBlockBroken` (`:37-42`) hurts every equipped stack
/// carrying it.
pub const PICKAXE_HEATER_DAMAGE_PER_ORE_MINED: u32 = 1;

/// The heater's damage after `wear` more points, saturating at
/// [`PICKAXE_HEATER_MAX_DAMAGE`].
#[must_use]
pub fn pickaxe_heater_damage_after_wear(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(PICKAXE_HEATER_MAX_DAMAGE)
}

/// Whether `wear` more points reach the heater's break point: the glue empties
/// the off hand, never leaving a spent 256/256 heater.
#[must_use]
pub fn pickaxe_heater_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= PICKAXE_HEATER_MAX_DAMAGE
}

/// The smelting result of one raw-material drop: its result id and the
/// recipe's result count, or None for an item no carried recipe smelts.
#[must_use]
pub fn smelted_drop(item: &str) -> Option<(&'static str, u32)> {
    PICKAXE_HEATER_SMELTING
        .iter()
        .find(|(raw, _, _)| *raw == item)
        .map(|(_, result, count)| (*result, *count))
}

/// The count a smelted drop stack becomes: the recipe's result count times the
/// dropped stack's count (`smeltingResult.copyWithCount(resultCount *
/// original.getCount())`), saturating rather than wrapping.
#[must_use]
pub fn auto_smelted_count(result_count: u32, drop_count: u32) -> u32 {
    result_count.saturating_mul(drop_count)
}

/// The Rooted Boots' replenish interval default in seconds
/// (`ItemConfigs.RootedBoots.hungerReplenishingDuration`, 26.3 branch).
pub const ROOTED_BOOTS_HUNGER_REPLENISHING_DURATION_DEFAULT: i32 = 10;
/// `ValueTypes.DURATION`'s range in seconds, the clamp for the configured
/// duration (the same `0 .. 60 * 60 * 20` the other duration settings use).
pub const ROOTED_BOOTS_HUNGER_REPLENISHING_DURATION_MIN: i32 = 0;
pub const ROOTED_BOOTS_HUNGER_REPLENISHING_DURATION_MAX: i32 = 60 * 60 * 20;
/// `#artifacts:rooted_boots_grass`, the block tag the replenish requires
/// (`ModTags.ROOTED_BOOTS_GRASS`): grass block, moss block, moss carpet, dirt
/// path and podzol. The carried tag file is the set; the pin tests membership.
pub const ROOTED_BOOTS_GRASS_TAG: &str = "artifacts:rooted_boots_grass";
/// `FoodData.eat(1, 0.5F)`'s nutrition and saturation modifier.
pub const ROOTED_BOOTS_NUTRITION: i32 = 1;
pub const ROOTED_BOOTS_SATURATION_MODIFIER: f32 = 0.5;

/// Whether the Rooted Boots are worn and enabled.
#[must_use]
pub fn rooted_boots_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.rooted_boots_enabled && worn.has(Artifact::RootedBoots)
}

/// The replenish interval in ticks: `max(1, duration) * 20` (a zero duration
/// still waits one second, upstream's `Math.max(1, …)`).
#[must_use]
pub fn rooted_boots_interval_ticks(seconds: i32) -> i32 {
    seconds.max(1) * 20
}

/// Whether this tick is a replenish tick: `tickCount % interval == 0`.
///
/// The count is the level's game time, not the wearer's `tickCount`: the
/// pin's `entity_tick_count` answers only mobs, item entities, orbs and
/// minecarts, `None` for a player (`native_entity_state.rs:525-535`), so the
/// same 20-ticks-per-second clock is read from the level instead. The period
/// is identical; only the phase offset differs from upstream's per-entity
/// count.
#[must_use]
pub fn rooted_boots_ticks_on_interval(tick_count: i64, seconds: i32) -> bool {
    tick_count % i64::from(rooted_boots_interval_ticks(seconds)) == 0
}

/// The whole `wornTick` condition, every part of it: the boots worn and
/// enabled, the player on the ground, needing food, on the interval and
/// standing on a block of the grass tag.
#[must_use]
pub fn rooted_boots_replenishes(
    active: bool,
    on_ground: bool,
    needs_food: bool,
    on_grass: bool,
    tick_count: i64,
    seconds: i32,
) -> bool {
    active
        && on_ground
        && needs_food
        && rooted_boots_ticks_on_interval(tick_count, seconds)
        && on_grass
}

/// `FoodData.eat(nutrition, saturationModifier)` for one replenish: food grows
/// by one to at most 20, saturation by `nutrition * modifier * 2` (1.0) to at
/// most the new food level.
#[must_use]
pub fn after_rooted_boots_eat(food: i32, saturation: f32) -> (i32, f32) {
    let food = (food + ROOTED_BOOTS_NUTRITION).clamp(0, 20);
    let saturation = (saturation
        + ROOTED_BOOTS_NUTRITION as f32 * ROOTED_BOOTS_SATURATION_MODIFIER * 2.0)
        .clamp(0.0, food as f32);
    (food, saturation)
}

/// The Rooted Boots' maximum durability (`ItemConfigs.RootedBoots.Durability`,
/// `super(20 * 20)`, 26.3 branch).
pub const ROOTED_BOOTS_MAX_DAMAGE: u32 = 400;
/// The Rooted Boots' wear per replenished food point
/// (`ItemConfigs.RootedBoots.Durability.damagePerFoodPoint`).
pub const ROOTED_BOOTS_DAMAGE_PER_FOOD_POINT: u32 = 1;

/// The worn off-hand stack's damage after a replenish, saturating at
/// [`ROOTED_BOOTS_MAX_DAMAGE`] (`ReplenishHungerOnGrass.Ticker.wornTick` calls
/// `slot.hurtAndBreak(itemDamage)` after `FoodData.eat`).
#[must_use]
pub fn rooted_boots_damage_after_wear(current: u32, wear: u32) -> u32 {
    current.saturating_add(wear).min(ROOTED_BOOTS_MAX_DAMAGE)
}

/// Whether a replenish wears the worn stack to its break point
/// (`ItemStack.hurtAndBreak` empties the slot at max damage).
#[must_use]
pub fn rooted_boots_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= ROOTED_BOOTS_MAX_DAMAGE
}

/// The Superstitious Hat's maximum durability (`ItemConfigs.SuperstitiousHat.durability`,
/// `KillBasedDurabilityCategory(300)`, 26.3 branch).
pub const SUPERSTITIOUS_HAT_MAX_DAMAGE: u32 = 300;
/// The Superstitious Hat's wear per kill
/// (`ItemConfigs.SuperstitiousHat.durability.damagePerKill`, default 1).
pub const SUPERSTITIOUS_HAT_DAMAGE_PER_KILL: u32 = 1;

/// The worn off-hand stack's damage after a kill, saturating at
/// [`SUPERSTITIOUS_HAT_MAX_DAMAGE`] (`ArtifactHooks.damageItemsWhenAttacking` calls
/// `slot.hurtAndBreak(component.itemDamage().get())` on the killing blow).
#[must_use]
pub fn superstitious_hat_damage_after_wear(current: u32, wear: u32) -> u32 {
    current
        .saturating_add(wear)
        .min(SUPERSTITIOUS_HAT_MAX_DAMAGE)
}

/// Whether a kill wears the worn stack to its break point
/// (`ItemStack.hurtAndBreak` empties the slot at max damage).
#[must_use]
pub fn superstitious_hat_breaks_after_wear(current: u32, wear: u32) -> bool {
    current.saturating_add(wear) >= SUPERSTITIOUS_HAT_MAX_DAMAGE
}

/// The Chorus Totem's restored health default
/// (`ItemConfigs.ChorusTotem.healthRestored`).
pub const CHORUS_TOTEM_HEALTH_RESTORED_DEFAULT: i32 = 9;
/// `ValueTypes.NON_NEGATIVE_INT`'s range, the clamp for the configured restore.
pub const CHORUS_TOTEM_HEALTH_RESTORED_MIN: i32 = 0;
pub const CHORUS_TOTEM_HEALTH_RESTORED_MAX: i32 = i32::MAX;

/// `#minecraft:bypasses_invulnerability`'s damage types at 26.3 (the prepared
/// root's `damage-tags.json`): a hit of one of these kills through every death
/// protection. Upstream's guard is
/// `!killingDamage.is(DamageTypeTags.BYPASSES_INVULNERABILITY)`.
pub const BYPASSES_INVULNERABILITY: [&str; 2] =
    ["minecraft:out_of_world", "minecraft:generic_kill"];

/// Whether `damage_type` is in `#minecraft:bypasses_invulnerability`.
#[must_use]
pub fn bypasses_invulnerability(damage_type: &str) -> bool {
    BYPASSES_INVULNERABILITY.contains(&damage_type)
}

/// Whether the Chorus Totem is worn and enabled.
#[must_use]
pub fn chorus_totem_active(worn: &Loadout, config: &ServerConfig) -> bool {
    config.chorus_totem_enabled && worn.has(Artifact::ChorusTotem)
}

/// Whether a death is replaced by the Chorus Totem: the totem worn in the off
/// hand, enabled, and a killing blow that does not bypass invulnerability
/// (`LivingEntityMixin.checkTotemDeathProtection`).
#[must_use]
pub fn chorus_totem_protects(enabled: bool, worn_totem: bool, damage_type: &str) -> bool {
    enabled && worn_totem && !bypasses_invulnerability(damage_type)
}

/// The health after a Chorus Totem activation: upstream sets it to 1 and then
/// applies `HealConsumeEffect(healthRestored)`, so 1 + the configured amount
/// (the write itself caps at the maximum health).
#[must_use]
pub fn after_chorus_totem(health_restored: i32) -> f32 {
    1.0 + health_restored.max(0) as f32
}

/// The teleport diameter upstream's item definition passes
/// (`TeleportRandomlyConsumeEffect(32, …)`).
pub const CHORUS_TOTEM_TELEPORT_DIAMETER: f32 = 32.0;
/// Vanilla's attempts before giving up (`TeleportRandomlyConsumeEffect.apply`:
/// `for (int i = 0; i < 16; i++)`).
pub const CHORUS_TOTEM_TELEPORT_ATTEMPTS: i32 = 16;

/// One teleport attempt's target point: the wearer's position offset by up to
/// half the diameter on each axis, in vanilla's draw order (x, y, z;
/// `horizon-world/src/teleport_consume.rs` `(random - 0.5) * diameter`). The
/// pin's `LivingRef::random_teleport` then runs vanilla's landing search
/// around this point.
#[must_use]
pub fn teleport_target(position: [f64; 3], rolls: [f64; 3]) -> [f64; 3] {
    let diameter = f64::from(CHORUS_TOTEM_TELEPORT_DIAMETER);
    [
        position[0] + (rolls[0] - 0.5) * diameter,
        position[1] + (rolls[1] - 0.5) * diameter,
        position[2] + (rolls[2] - 0.5) * diameter,
    ]
}

/// The tooltip ability lines for one artifact item, upstream's lang texts
/// (26.3 `en_us.json` `artifacts.tooltip.ability.*`) gated on the same
/// config switches that gate the effects. The fall-damage line appears
/// only when the configured multiplier actually reduces fall damage.
/// Generation only: the client glue (`ItemPart::tooltip`) is not wired
/// until a ctl readback route exists (see notes deviation 8).
#[must_use]
pub fn tooltip_lines(item: &str, config: &ServerConfig) -> Vec<String> {
    let mut lines = Vec::new();
    match Artifact::from_item(item) {
        Some(Artifact::FeralClaws) if config.feral_claws_enabled => {
            lines.push("Increases the wearer's attack speed".into());
        }
        Some(Artifact::BunnyHoppers) if config.bunny_hoppers_enabled => {
            lines.push("Increases the wearer's jump height".into());
            lines.push("Increases the wearer's maximum safe fall distance".into());
            if config.bunny_hoppers_fall_damage_multiplier < 0.0 {
                lines.push("Reduces fall damage taken by the wearer".into());
            }
        }
        Some(Artifact::ShockPendant) if config.shock_pendant_enabled => {
            if config.shock_pendant_cancel_lightning_damage {
                lines.push("Grants protection against lightning strikes".into());
            }
            let chance = (SHOCK_PENDANT_STRIKE_CHANCE * 100.0).round() as i64;
            lines.push(format!(
                "Has a {chance}% chance to strike attackers with lightning"
            ));
        }
        Some(Artifact::CrystalHeart) if config.crystal_heart_enabled => {
            lines.push("Increases the wearer's maximum health".into());
        }
        Some(Artifact::PowerGlove) if config.power_glove_enabled => {
            lines.push("Increases damage dealt by the wearer".into());
        }
        Some(Artifact::PocketPiston) if config.pocket_piston_enabled => {
            lines.push("Increases knockback dealt by the wearer".into());
        }
        Some(Artifact::SteadfastSpikes) if config.steadfast_spikes_enabled => {
            lines.push("Grants immunity to knockback".into());
        }
        Some(Artifact::DiggingClaws) if config.digging_claws_enabled => {
            lines.push("Increases the wearer's mining speed".into());
        }
        Some(Artifact::CloudInABottle) if config.cloud_in_a_bottle_enabled => {
            lines.push("Increases the wearer's maximum safe fall distance".into());
        }
        Some(Artifact::CharmOfShrinking) if config.charm_of_shrinking_enabled => {
            lines.push("Shrinks the wearer".into());
        }
        Some(Artifact::CharmOfSinking) if config.charm_of_sinking_enabled => {
            lines.push("Increases the time the wearer can stay underwater".into());
        }
        Some(Artifact::NightVisionGoggles) if config.night_vision_goggles_enabled => {
            // Upstream's TooltipHelper picks `night_vision.partial` below a
            // 0.5 strength (the default is 0.15) and `.full` at or above it.
            lines.push("Allows the wearer to see in the dark slightly".into());
        }
        Some(Artifact::ScarfOfInvisibility) if config.scarf_of_invisibility_enabled => {
            lines.push("Turns the wearer invisible".into());
        }
        Some(Artifact::Snorkel) if config.snorkel_enabled => {
            // Upstream gates the line on the effect's condition: `ALWAYS`
            // (isInfinite) reads as unlimited, `REPLENISHING_AIR` as limited.
            lines.push(if config.snorkel_is_infinite {
                "Allows the wearer to breathe underwater".into()
            } else {
                "Allows the wearer to breathe underwater for a limited amount of time".into()
            });
        }
        Some(Artifact::AntidoteVessel) if config.antidote_vessel_enabled => {
            lines.push("Greatly reduces the duration of negative effects".into());
        }
        Some(Artifact::ObsidianSkull) if config.obsidian_skull_enabled => {
            lines
                .push("Applies a temporary fire resistance effect after taking fire damage".into());
        }
        Some(Artifact::PanicNecklace) if config.panic_necklace_enabled => {
            lines.push("Increases the wearer's movement speed after taking damage".into());
        }
        Some(Artifact::VampiricGlove) if config.vampiric_glove_enabled => {
            lines.extend(vampiric_glove_tooltip(config));
        }
        Some(Artifact::FlamePendant) if config.flame_pendant_enabled => {
            lines.extend(flame_pendant_tooltip(config));
        }
        Some(Artifact::PickaxeHeater) if config.pickaxe_heater_enabled => {
            // `artifacts.tooltip.ability.auto_smelt` (en_us: "Automatically
            // smelts mined ores"), the AUTO_SMELT component's description.
            lines.push("Automatically smelts mined ores".into());
        }
        Some(Artifact::RootedBoots) if config.rooted_boots_enabled => {
            // `artifacts.tooltip.ability.replenish_hunger_on_grass` (en_us:
            // "Slowly replenishes hunger while walking on grass").
            lines.push("Slowly replenishes hunger while walking on grass".into());
        }
        Some(Artifact::ChorusTotem) if config.chorus_totem_enabled => {
            // `artifacts.tooltip.ability.equipable_totem.teleport` (en_us:
            // "A fatal hit teleports you somewhere else instead"), added when
            // the death protection carries a random teleport.
            lines.push("A fatal hit teleports you somewhere else instead".into());
        }
        Some(Artifact::StriderShoes)
            if config.strider_shoes_enabled && config.strider_shoes_cancel_hot_floor_damage =>
        {
            // `artifacts.tooltip.ability.damage_immunity.burn_from_stepping`
            // (en_us: "Grants protection against hot floor damage").
            lines.push("Grants protection against hot floor damage".into());
        }
        Some(Artifact::FireGauntlet) if config.fire_gauntlet_enabled => {
            // `artifacts.tooltip.ability.attack_burning` (en_us: "Causes the
            // wearer's melee attacks to deal fire damage"), the
            // ATTACK_BURNING_DURATION attribute's description.
            lines.push("Causes the wearer's melee attacks to deal fire damage".into());
        }
        Some(Artifact::ThornPendant) if config.thorn_pendant_enabled => {
            lines.extend(thorn_pendant_tooltip(config));
        }
        Some(Artifact::WitheredBracelet) if config.withered_bracelet_enabled => {
            lines.extend(withered_bracelet_tooltip(config));
        }
        Some(Artifact::LuckyScarf) if config.lucky_scarf_enabled => {
            lines.extend(lucky_scarf_tooltip(config));
        }
        Some(Artifact::SuperstitiousHat) if config.superstitious_hat_enabled => {
            lines.extend(superstitious_hat_tooltip(config));
        }
        Some(Artifact::WarpDrive) if config.warp_drive_enabled => {
            lines.extend(warp_drive_tooltip(config));
        }
        _ => {}
    }
    lines
}

/// The Flame Pendant's ability lines (`FireEffect.addToTooltip`): the
/// constant line at a chance equal to 1 (`Mth.equal`), else the chance line
/// with the rounded percentage; the fire-resistance line when it is
/// granted. A cosmetic ability (zero chance or zero duration) adds nothing.
fn flame_pendant_tooltip(config: &ServerConfig) -> Vec<String> {
    if config.flame_pendant_strike_chance <= 0.0 || config.flame_pendant_fire_duration <= 0 {
        return Vec::new();
    }
    let mut lines = Vec::new();
    if (config.flame_pendant_strike_chance - 1.0).abs() < 1.0e-5 {
        lines.push("Attacking entities are lit on fire".into());
    } else {
        let chance = (config.flame_pendant_strike_chance * 100.0).round() as i64;
        lines.push(format!("Has a {chance}% chance to light attackers on fire"));
    }
    if config.flame_pendant_grant_fire_resistance {
        lines.push("Grants fire resistance after lighting an attacker on fire".into());
    }
    lines
}

/// The raw ingredient of the mod's only recipes: dropped rarely by cows and
/// mooshrooms upstream (`ItemConfigs.EverlastingBeef.dropRate` 1/500).
pub const EVERLASTING_BEEF_ID: &str = "artifacts:everlasting_beef";

/// The cooked result: the beef after any of the three cooking recipes.
pub const ETERNAL_STEAK_ID: &str = "artifacts:eternal_steak";

/// One way to cook everlasting beef, named by its recipe type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CookingKind {
    Smelting,
    Smoking,
    CampfireCooking,
}

/// One carried cooking recipe: everlasting beef in, eternal steak out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CookingRecipe {
    pub kind: CookingKind,
    /// The `minecraft:` recipe type id the data file declares.
    pub recipe_type: &'static str,
    pub ingredient: &'static str,
    pub result: &'static str,
    pub result_count: u32,
    pub cooking_ticks: u32,
    pub experience: f64,
}

/// The recipe for one cooking kind (upstream's three, 26.3 branch).
#[must_use]
pub const fn cooking_recipe(kind: CookingKind) -> CookingRecipe {
    let (recipe_type, cooking_ticks, experience) = match kind {
        CookingKind::Smelting => ("minecraft:smelting", 200, 0.1),
        CookingKind::Smoking => ("minecraft:smoking", 100, 0.35),
        CookingKind::CampfireCooking => ("minecraft:campfire_cooking", 600, 0.35),
    };
    CookingRecipe {
        kind,
        recipe_type,
        ingredient: EVERLASTING_BEEF_ID,
        result: ETERNAL_STEAK_ID,
        result_count: 1,
        cooking_ticks,
        experience,
    }
}

/// Every carried cooking recipe, in furnace/smoker/campfire order.
pub const ETERNAL_STEAK_RECIPES: [CookingRecipe; 3] = [
    cooking_recipe(CookingKind::Smelting),
    cooking_recipe(CookingKind::Smoking),
    cooking_recipe(CookingKind::CampfireCooking),
];

/// Everlasting-food durability (`ItemConfigs.EverlastingFood.Durability`,
/// 26.3 branch): `super(64 * 5)` max damage, shared by both foods.
pub const EVERLASTING_MAX_DAMAGE: u32 = 320;

/// Durability lost per eat (`damageWhenConsumed`, default 1).
pub const EVERLASTING_DAMAGE_PER_EAT: u32 = 1;

/// Use cooldown after eating, in seconds (`defineCooldown(15)`).
pub const EVERLASTING_COOLDOWN_SECONDS: u32 = 15;

/// [`EVERLASTING_COOLDOWN_SECONDS`] in ticks, the unit the pin's item
/// cooldowns take.
pub const EVERLASTING_COOLDOWN_TICKS: i32 = (EVERLASTING_COOLDOWN_SECONDS * 20) as i32;

/// Whether `item` is one of the two everlasting foods (`ModItems.java:131-147`
/// on the 26.3 branch): both take damage when consumed instead of being used
/// up, and both go on the same use cooldown after being eaten.
#[must_use]
pub fn is_everlasting_food(item: &str) -> bool {
    item == EVERLASTING_BEEF_ID || item == ETERNAL_STEAK_ID
}

/// The held stack's damage after one eat: upstream's `damageWhenConsumed`
/// (1), saturating so the value never wraps past the break point.
#[must_use]
pub fn damage_after_eating(current: u32) -> u32 {
    current.saturating_add(EVERLASTING_DAMAGE_PER_EAT)
}

/// Whether one eat at `current` wears the stack to its break point: the
/// worn stack is gone (upstream durability), not left at max damage.
#[must_use]
pub fn breaks_after_eating(current: u32) -> bool {
    damage_after_eating(current) >= EVERLASTING_MAX_DAMAGE
}

/// Whether a use cooldown with `ticks_left` still refuses the next use. At
/// zero the food may be eaten again.
#[must_use]
pub const fn everlasting_cooldown_active(ticks_left: i32) -> bool {
    ticks_left > 0
}

/// Whether a right click on `item` moves it to the off hand: only an artifact,
/// and only when the off hand is empty. Upstream's `tryEquipFromUse` equips
/// into its own slot; the port's one worn slot is the off hand, so an occupied
/// off hand is never replaced and a non-artifact is never moved.
#[must_use]
pub fn equips_from_use(item: &str, off_hand_occupied: bool) -> bool {
    !off_hand_occupied && Artifact::from_item(item).is_some()
}

/// The server settings this slice understands. Defaults are upstream's.
#[derive(Clone, Debug, PartialEq)]
pub struct ServerConfig {
    pub bunny_hoppers_enabled: bool,
    pub bunny_hoppers_fall_damage_multiplier: f64,
    pub bunny_hoppers_safe_fall_distance_bonus: f64,
    pub bunny_hoppers_jump_strength_bonus: f64,
    pub feral_claws_enabled: bool,
    pub feral_claws_attack_speed_bonus: f64,
    pub shock_pendant_enabled: bool,
    pub shock_pendant_cancel_lightning_damage: bool,
    pub crystal_heart_enabled: bool,
    pub crystal_heart_health_bonus: f64,
    pub power_glove_enabled: bool,
    pub power_glove_attack_damage_bonus: f64,
    pub pocket_piston_enabled: bool,
    pub pocket_piston_attack_knockback_bonus: f64,
    pub steadfast_spikes_enabled: bool,
    pub steadfast_spikes_knockback_resistance: f64,
    pub digging_claws_enabled: bool,
    pub digging_claws_block_break_speed_bonus: f64,
    pub cloud_in_a_bottle_enabled: bool,
    pub cloud_in_a_bottle_safe_fall_distance_bonus: f64,
    pub charm_of_shrinking_enabled: bool,
    pub charm_of_shrinking_scale_modifier: f64,
    pub charm_of_sinking_enabled: bool,
    pub charm_of_sinking_oxygen_bonus: f64,
    pub night_vision_goggles_enabled: bool,
    pub scarf_of_invisibility_enabled: bool,
    pub snorkel_enabled: bool,
    pub snorkel_is_infinite: bool,
    /// The water breathing refresh duration in seconds.
    pub snorkel_water_breathing_duration: i32,
    pub antidote_vessel_enabled: bool,
    /// The longest a negative effect may keep, in seconds
    /// (`CureEffects.maxEffectDuration`).
    pub antidote_vessel_max_effect_duration: i32,
    pub obsidian_skull_enabled: bool,
    /// The fire-resistance duration after a fire hit, in seconds
    /// (`ObsidianSkull.fireResistanceDuration`).
    pub obsidian_skull_fire_resistance_duration: i32,
    /// The hurt cooldown after a fire hit, in seconds
    /// (`ObsidianSkull.cooldown`).
    pub obsidian_skull_cooldown: i32,
    pub panic_necklace_enabled: bool,
    /// The applied speed level (`PanicNecklace.speedLevel`, level 1 ->
    /// amplifier 0).
    pub panic_necklace_speed_level: i32,
    /// The speed duration after a hit, in seconds
    /// (`PanicNecklace.speedDuration`).
    pub panic_necklace_speed_duration: i32,
    /// The hurt cooldown after a hit, in seconds
    /// (`PanicNecklace.cooldown`).
    pub panic_necklace_cooldown: i32,
    pub vampiric_glove_enabled: bool,
    /// The proportion of melee damage dealt that is absorbed
    /// (`VampiricGlove.absorptionRatio`).
    pub vampiric_glove_absorption_ratio: f64,
    /// The probability one hit absorbs at all
    /// (`VampiricGlove.absorptionChance`).
    pub vampiric_glove_absorption_chance: f64,
    /// The most one hit can heal (`VampiricGlove.maxHealingPerHit`).
    pub vampiric_glove_max_healing_per_hit: i32,
    pub flame_pendant_enabled: bool,
    /// The probability one hit taken activates the retaliation
    /// (`FlamePendant.strikeChance`).
    pub flame_pendant_strike_chance: f64,
    /// How long the attacker burns and the wearer's fire resistance lasts,
    /// in seconds (`FlamePendant.fireDuration`).
    pub flame_pendant_fire_duration: i32,
    /// Whether igniting the attacker also grants the wearer fire resistance
    /// (`FlamePendant.grantFireResistance`).
    pub flame_pendant_grant_fire_resistance: bool,
    /// The cooldown after an activation, in seconds
    /// (`FlamePendant.cooldown`).
    pub flame_pendant_cooldown: i32,
    /// Whether the Pickaxe Heater smelts mined ores (`PickaxeHeater.enabled`).
    pub pickaxe_heater_enabled: bool,
    /// Whether the Rooted Boots replenish hunger on grass
    /// (`RootedBoots.enabled`).
    pub rooted_boots_enabled: bool,
    /// The seconds between two replenished food points
    /// (`RootedBoots.hungerReplenishingDuration`).
    pub rooted_boots_hunger_replenishing_duration: i32,
    /// Whether the Chorus Totem prevents the wearer's death
    /// (`ChorusTotem.enabled`).
    pub chorus_totem_enabled: bool,
    /// The health restored after the totem activates
    /// (`ChorusTotem.healthRestored`).
    pub chorus_totem_health_restored: i32,
    /// Whether the Strider Shoes are enabled (`StriderShoes.enabled`).
    pub strider_shoes_enabled: bool,
    /// Whether the Strider Shoes cancel hot floor damage
    /// (`StriderShoes.cancelHotFloorDamage`).
    pub strider_shoes_cancel_hot_floor_damage: bool,
    /// Whether the Fire Gauntlet ignites attacked entities (the port's
    /// per-item switch; upstream has no `enabled` on it).
    pub fire_gauntlet_enabled: bool,
    /// How long an attacked entity burns, in seconds
    /// (`FireGauntlet.fireDuration`, added upstream to its own
    /// `ATTACK_BURNING_DURATION` attribute).
    pub fire_gauntlet_fire_duration: f64,
    /// Whether the Thorn Pendant retaliates against attackers
    /// (`ThornPendant` has no own switch upstream; the port's per-item one).
    pub thorn_pendant_enabled: bool,
    /// The probability one hit taken activates the retaliation
    /// (`ThornPendant.strikeChance`).
    pub thorn_pendant_strike_chance: f64,
    /// The damage bounds one activation draws between
    /// (`ThornPendant.minDamage` / `maxDamage`).
    pub thorn_pendant_min_damage: i32,
    pub thorn_pendant_max_damage: i32,
    /// The cooldown after an activation, in seconds
    /// (`ThornPendant.cooldown`).
    pub thorn_pendant_cooldown: i32,
    /// Whether the Withered Bracelet is enabled (the port's per-item switch;
    /// upstream has no `enabled` on it).
    pub withered_bracelet_enabled: bool,
    /// The probability one landed melee hit withers its target
    /// (`WitheredBracelet.witherChance`).
    pub withered_bracelet_wither_chance: f64,
    /// The wither duration in seconds (`witherDuration`).
    pub withered_bracelet_wither_duration: i32,
    /// The wither level (`witherLevel`), the amplifier one less.
    pub withered_bracelet_wither_level: i32,
    /// The cooldown after an application, in seconds
    /// (`WitheredBracelet.cooldown`).
    pub withered_bracelet_cooldown: i32,
    /// Whether the Lucky Scarf is enabled (the port's per-item switch;
    /// upstream has no `enabled` on it).
    pub lucky_scarf_enabled: bool,
    /// The extra fortune levels the scarf grants while worn
    /// (`LuckyScarf.fortuneLevelBonus`).
    pub lucky_scarf_fortune_level_bonus: i32,
    /// Whether the Superstitious Hat is enabled (the port's per-item switch;
    /// upstream has no `enabled` on it).
    pub superstitious_hat_enabled: bool,
    /// The extra looting levels the hat grants while worn
    /// (`SuperstitiousHat.lootingLevelBonus`).
    pub superstitious_hat_looting_level_bonus: i32,
    /// Whether the Warp Drive is enabled (`WarpDrive.enabled`).
    pub warp_drive_enabled: bool,
    /// The hunger points a kept pearl costs (`WarpDrive.hungerCost`).
    pub warp_drive_hunger_cost: i32,
    /// Whether the pearl's teleport damage is nullified
    /// (`WarpDrive.nullifyEnderPearlDamage`).
    pub warp_drive_nullify_ender_pearl_damage: bool,
    /// The cooldown a kept throw starts on the drive, in seconds
    /// (`WarpDrive.cooldown`).
    pub warp_drive_cooldown: i32,
    /// Whether the umbrella is enabled (the port's per-item switch; upstream
    /// has no top-level `enabled` on it).
    pub umbrella_enabled: bool,
    /// Whether the umbrella's shield half is on (`Umbrella.isShield`).
    pub umbrella_is_shield: bool,
    /// Whether the umbrella's glider half is on (`Umbrella.isGlider`).
    pub umbrella_is_glider: bool,
    pub onion_ring_enabled: bool,
    pub onion_ring_haste_level: i32,
    pub onion_ring_haste_duration_per_food_point: i32,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bunny_hoppers_enabled: true,
            bunny_hoppers_fall_damage_multiplier: BUNNY_HOPPERS_FALL_DAMAGE_MULTIPLIER_DEFAULT,
            bunny_hoppers_safe_fall_distance_bonus: BUNNY_HOPPERS_SAFE_FALL_DISTANCE_BONUS_DEFAULT,
            bunny_hoppers_jump_strength_bonus: BUNNY_HOPPERS_JUMP_STRENGTH_BONUS_DEFAULT,
            feral_claws_enabled: true,
            feral_claws_attack_speed_bonus: FERAL_CLAWS_ATTACK_SPEED_BONUS_DEFAULT,
            shock_pendant_enabled: true,
            shock_pendant_cancel_lightning_damage: true,
            crystal_heart_enabled: true,
            crystal_heart_health_bonus: CRYSTAL_HEART_HEALTH_BONUS_DEFAULT,
            power_glove_enabled: true,
            power_glove_attack_damage_bonus: POWER_GLOVE_ATTACK_DAMAGE_BONUS_DEFAULT,
            pocket_piston_enabled: true,
            pocket_piston_attack_knockback_bonus: POCKET_PISTON_ATTACK_KNOCKBACK_BONUS_DEFAULT,
            steadfast_spikes_enabled: true,
            steadfast_spikes_knockback_resistance: STEADFAST_SPIKES_KNOCKBACK_RESISTANCE_DEFAULT,
            digging_claws_enabled: true,
            digging_claws_block_break_speed_bonus: DIGGING_CLAWS_BLOCK_BREAK_SPEED_BONUS_DEFAULT,
            cloud_in_a_bottle_enabled: true,
            cloud_in_a_bottle_safe_fall_distance_bonus:
                CLOUD_IN_A_BOTTLE_SAFE_FALL_DISTANCE_BONUS_DEFAULT,
            charm_of_shrinking_enabled: true,
            charm_of_shrinking_scale_modifier: CHARM_OF_SHRINKING_SCALE_MODIFIER_DEFAULT,
            charm_of_sinking_enabled: true,
            charm_of_sinking_oxygen_bonus: CHARM_OF_SINKING_OXYGEN_BONUS_DEFAULT,
            night_vision_goggles_enabled: true,
            scarf_of_invisibility_enabled: true,
            snorkel_enabled: true,
            snorkel_is_infinite: false,
            snorkel_water_breathing_duration: SNORKEL_WATER_BREATHING_DURATION_DEFAULT,
            antidote_vessel_enabled: true,
            antidote_vessel_max_effect_duration: ANTIDOTE_VESSEL_MAX_EFFECT_DURATION_DEFAULT,
            obsidian_skull_enabled: true,
            obsidian_skull_fire_resistance_duration:
                OBSIDIAN_SKULL_FIRE_RESISTANCE_DURATION_DEFAULT,
            obsidian_skull_cooldown: OBSIDIAN_SKULL_COOLDOWN_DEFAULT,
            panic_necklace_enabled: true,
            panic_necklace_speed_level: PANIC_NECKLACE_SPEED_LEVEL_DEFAULT,
            panic_necklace_speed_duration: PANIC_NECKLACE_SPEED_DURATION_DEFAULT,
            panic_necklace_cooldown: PANIC_NECKLACE_COOLDOWN_DEFAULT,
            vampiric_glove_enabled: true,
            vampiric_glove_absorption_ratio: VAMPIRIC_GLOVE_ABSORPTION_RATIO_DEFAULT,
            vampiric_glove_absorption_chance: VAMPIRIC_GLOVE_ABSORPTION_CHANCE_DEFAULT,
            vampiric_glove_max_healing_per_hit: VAMPIRIC_GLOVE_MAX_HEALING_PER_HIT_DEFAULT,
            flame_pendant_enabled: true,
            flame_pendant_strike_chance: FLAME_PENDANT_STRIKE_CHANCE_DEFAULT,
            flame_pendant_fire_duration: FLAME_PENDANT_FIRE_DURATION_DEFAULT,
            flame_pendant_grant_fire_resistance: true,
            flame_pendant_cooldown: FLAME_PENDANT_COOLDOWN_DEFAULT,
            pickaxe_heater_enabled: true,
            rooted_boots_enabled: true,
            rooted_boots_hunger_replenishing_duration:
                ROOTED_BOOTS_HUNGER_REPLENISHING_DURATION_DEFAULT,
            chorus_totem_enabled: true,
            chorus_totem_health_restored: CHORUS_TOTEM_HEALTH_RESTORED_DEFAULT,
            strider_shoes_enabled: true,
            strider_shoes_cancel_hot_floor_damage: true,
            fire_gauntlet_enabled: true,
            fire_gauntlet_fire_duration: FIRE_GAUNTLET_FIRE_DURATION_DEFAULT,
            thorn_pendant_enabled: true,
            thorn_pendant_strike_chance: THORN_PENDANT_STRIKE_CHANCE_DEFAULT,
            thorn_pendant_min_damage: THORN_PENDANT_MIN_DAMAGE_DEFAULT,
            thorn_pendant_max_damage: THORN_PENDANT_MAX_DAMAGE_DEFAULT,
            thorn_pendant_cooldown: THORN_PENDANT_COOLDOWN_DEFAULT,
            withered_bracelet_enabled: true,
            withered_bracelet_wither_chance: WITHERED_BRACELET_WITHER_CHANCE_DEFAULT,
            withered_bracelet_wither_duration: WITHERED_BRACELET_WITHER_DURATION_DEFAULT,
            withered_bracelet_wither_level: WITHERED_BRACELET_WITHER_LEVEL_DEFAULT,
            withered_bracelet_cooldown: WITHERED_BRACELET_COOLDOWN_DEFAULT,
            lucky_scarf_enabled: true,
            lucky_scarf_fortune_level_bonus: LUCKY_SCARF_FORTUNE_LEVEL_BONUS_DEFAULT,
            superstitious_hat_enabled: true,
            superstitious_hat_looting_level_bonus: SUPERSTITIOUS_HAT_LOOTING_LEVEL_BONUS_DEFAULT,
            warp_drive_enabled: true,
            warp_drive_hunger_cost: WARP_DRIVE_HUNGER_COST_DEFAULT,
            warp_drive_nullify_ender_pearl_damage: true,
            warp_drive_cooldown: WARP_DRIVE_COOLDOWN_DEFAULT,
            umbrella_enabled: true,
            umbrella_is_shield: UMBRELLA_IS_SHIELD_DEFAULT,
            umbrella_is_glider: UMBRELLA_IS_GLIDER_DEFAULT,
            onion_ring_enabled: true,
            onion_ring_haste_level: ONION_RING_HASTE_LEVEL_DEFAULT,
            onion_ring_haste_duration_per_food_point:
                ONION_RING_HASTE_DURATION_PER_FOOD_POINT_DEFAULT,
        }
    }
}

/// Parse `config/artifacts.conf`: `key = value` lines, `#` comments. Unknown
/// keys and badly typed values keep their defaults; numbers are clamped and a
/// non-finite value keeps the default.
#[must_use]
pub fn parse_config(text: &str) -> ServerConfig {
    let mut config = ServerConfig::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "bunny_hoppers_enabled" => {
                config.bunny_hoppers_enabled =
                    value.parse().unwrap_or(config.bunny_hoppers_enabled);
            }
            "bunny_hoppers_fall_damage_multiplier" => {
                config.bunny_hoppers_fall_damage_multiplier = number(
                    value,
                    config.bunny_hoppers_fall_damage_multiplier,
                    FALL_DAMAGE_MULTIPLIER_MIN,
                    FALL_DAMAGE_MULTIPLIER_MAX,
                );
            }
            "bunny_hoppers_safe_fall_distance_bonus" => {
                config.bunny_hoppers_safe_fall_distance_bonus = number(
                    value,
                    config.bunny_hoppers_safe_fall_distance_bonus,
                    SAFE_FALL_DISTANCE_MIN,
                    SAFE_FALL_DISTANCE_MAX,
                );
            }
            "bunny_hoppers_jump_strength_bonus" => {
                config.bunny_hoppers_jump_strength_bonus = number(
                    value,
                    config.bunny_hoppers_jump_strength_bonus,
                    JUMP_STRENGTH_MIN,
                    JUMP_STRENGTH_MAX,
                );
            }
            "feral_claws_enabled" => {
                config.feral_claws_enabled = value.parse().unwrap_or(config.feral_claws_enabled);
            }
            "feral_claws_attack_speed_bonus" => {
                config.feral_claws_attack_speed_bonus = number(
                    value,
                    config.feral_claws_attack_speed_bonus,
                    ATTACK_SPEED_MIN,
                    ATTACK_SPEED_MAX,
                );
            }
            "shock_pendant_enabled" => {
                config.shock_pendant_enabled =
                    value.parse().unwrap_or(config.shock_pendant_enabled);
            }
            "shock_pendant_cancel_lightning_damage" => {
                config.shock_pendant_cancel_lightning_damage = value
                    .parse()
                    .unwrap_or(config.shock_pendant_cancel_lightning_damage);
            }
            "crystal_heart_enabled" => {
                config.crystal_heart_enabled =
                    value.parse().unwrap_or(config.crystal_heart_enabled);
            }
            "crystal_heart_health_bonus" => {
                config.crystal_heart_health_bonus = number(
                    value,
                    config.crystal_heart_health_bonus,
                    HEALTH_BONUS_MIN,
                    HEALTH_BONUS_MAX,
                );
            }
            "power_glove_enabled" => {
                config.power_glove_enabled = value.parse().unwrap_or(config.power_glove_enabled);
            }
            "power_glove_attack_damage_bonus" => {
                config.power_glove_attack_damage_bonus = number(
                    value,
                    config.power_glove_attack_damage_bonus,
                    ATTACK_DAMAGE_BONUS_MIN,
                    ATTACK_DAMAGE_BONUS_MAX,
                );
            }
            "pocket_piston_enabled" => {
                config.pocket_piston_enabled =
                    value.parse().unwrap_or(config.pocket_piston_enabled);
            }
            "pocket_piston_attack_knockback_bonus" => {
                config.pocket_piston_attack_knockback_bonus = number(
                    value,
                    config.pocket_piston_attack_knockback_bonus,
                    ATTACK_KNOCKBACK_BONUS_MIN,
                    ATTACK_KNOCKBACK_BONUS_MAX,
                );
            }
            "steadfast_spikes_enabled" => {
                config.steadfast_spikes_enabled =
                    value.parse().unwrap_or(config.steadfast_spikes_enabled);
            }
            "steadfast_spikes_knockback_resistance" => {
                config.steadfast_spikes_knockback_resistance = number(
                    value,
                    config.steadfast_spikes_knockback_resistance,
                    KNOCKBACK_RESISTANCE_MIN,
                    KNOCKBACK_RESISTANCE_MAX,
                );
            }
            "digging_claws_enabled" => {
                config.digging_claws_enabled =
                    value.parse().unwrap_or(config.digging_claws_enabled);
            }
            "digging_claws_block_break_speed_bonus" => {
                config.digging_claws_block_break_speed_bonus = number(
                    value,
                    config.digging_claws_block_break_speed_bonus,
                    BLOCK_BREAK_SPEED_BONUS_MIN,
                    BLOCK_BREAK_SPEED_BONUS_MAX,
                );
            }
            "cloud_in_a_bottle_enabled" => {
                config.cloud_in_a_bottle_enabled =
                    value.parse().unwrap_or(config.cloud_in_a_bottle_enabled);
            }
            "cloud_in_a_bottle_safe_fall_distance_bonus" => {
                config.cloud_in_a_bottle_safe_fall_distance_bonus = number(
                    value,
                    config.cloud_in_a_bottle_safe_fall_distance_bonus,
                    SAFE_FALL_DISTANCE_MIN,
                    SAFE_FALL_DISTANCE_MAX,
                );
            }
            "charm_of_shrinking_enabled" => {
                config.charm_of_shrinking_enabled =
                    value.parse().unwrap_or(config.charm_of_shrinking_enabled);
            }
            "charm_of_shrinking_scale_modifier" => {
                config.charm_of_shrinking_scale_modifier = number(
                    value,
                    config.charm_of_shrinking_scale_modifier,
                    SCALE_MODIFIER_MIN,
                    SCALE_MODIFIER_MAX,
                );
            }
            "charm_of_sinking_enabled" => {
                config.charm_of_sinking_enabled =
                    value.parse().unwrap_or(config.charm_of_sinking_enabled);
            }
            "charm_of_sinking_oxygen_bonus" => {
                config.charm_of_sinking_oxygen_bonus = number(
                    value,
                    config.charm_of_sinking_oxygen_bonus,
                    OXYGEN_BONUS_MIN,
                    OXYGEN_BONUS_MAX,
                );
            }
            "night_vision_goggles_enabled" => {
                config.night_vision_goggles_enabled =
                    value.parse().unwrap_or(config.night_vision_goggles_enabled);
            }
            "scarf_of_invisibility_enabled" => {
                config.scarf_of_invisibility_enabled = value
                    .parse()
                    .unwrap_or(config.scarf_of_invisibility_enabled);
            }
            "snorkel_enabled" => {
                config.snorkel_enabled = value.parse().unwrap_or(config.snorkel_enabled);
            }
            "snorkel_is_infinite" => {
                config.snorkel_is_infinite = value.parse().unwrap_or(config.snorkel_is_infinite);
            }
            "snorkel_water_breathing_duration" => {
                config.snorkel_water_breathing_duration = value
                    .parse::<i32>()
                    .map(|duration| duration.clamp(SNORKEL_DURATION_MIN, SNORKEL_DURATION_MAX))
                    .unwrap_or(config.snorkel_water_breathing_duration);
            }
            "antidote_vessel_enabled" => {
                config.antidote_vessel_enabled =
                    value.parse().unwrap_or(config.antidote_vessel_enabled);
            }
            "antidote_vessel_max_effect_duration" => {
                config.antidote_vessel_max_effect_duration = value
                    .parse::<i32>()
                    .map(|duration| {
                        duration.clamp(
                            ANTIDOTE_VESSEL_MAX_EFFECT_DURATION_MIN,
                            ANTIDOTE_VESSEL_MAX_EFFECT_DURATION_MAX,
                        )
                    })
                    .unwrap_or(config.antidote_vessel_max_effect_duration);
            }
            "obsidian_skull_enabled" => {
                config.obsidian_skull_enabled =
                    value.parse().unwrap_or(config.obsidian_skull_enabled);
            }
            "obsidian_skull_fire_resistance_duration" => {
                config.obsidian_skull_fire_resistance_duration = value
                    .parse::<i32>()
                    .map(|duration| {
                        duration.clamp(OBSIDIAN_SKULL_DURATION_MIN, OBSIDIAN_SKULL_DURATION_MAX)
                    })
                    .unwrap_or(config.obsidian_skull_fire_resistance_duration);
            }
            "obsidian_skull_cooldown" => {
                config.obsidian_skull_cooldown = value
                    .parse::<i32>()
                    .map(|cooldown| {
                        cooldown.clamp(OBSIDIAN_SKULL_DURATION_MIN, OBSIDIAN_SKULL_DURATION_MAX)
                    })
                    .unwrap_or(config.obsidian_skull_cooldown);
            }
            "panic_necklace_enabled" => {
                config.panic_necklace_enabled =
                    value.parse().unwrap_or(config.panic_necklace_enabled);
            }
            "panic_necklace_speed_level" => {
                config.panic_necklace_speed_level = value
                    .parse::<i32>()
                    .map(|level| {
                        level.clamp(
                            PANIC_NECKLACE_SPEED_LEVEL_MIN,
                            PANIC_NECKLACE_SPEED_LEVEL_MAX,
                        )
                    })
                    .unwrap_or(config.panic_necklace_speed_level);
            }
            "panic_necklace_speed_duration" => {
                config.panic_necklace_speed_duration = value
                    .parse::<i32>()
                    .map(|duration| {
                        duration.clamp(PANIC_NECKLACE_DURATION_MIN, PANIC_NECKLACE_DURATION_MAX)
                    })
                    .unwrap_or(config.panic_necklace_speed_duration);
            }
            "panic_necklace_cooldown" => {
                config.panic_necklace_cooldown = value
                    .parse::<i32>()
                    .map(|cooldown| {
                        cooldown.clamp(PANIC_NECKLACE_DURATION_MIN, PANIC_NECKLACE_DURATION_MAX)
                    })
                    .unwrap_or(config.panic_necklace_cooldown);
            }
            "vampiric_glove_enabled" => {
                config.vampiric_glove_enabled =
                    value.parse().unwrap_or(config.vampiric_glove_enabled);
            }
            "vampiric_glove_absorption_ratio" => {
                config.vampiric_glove_absorption_ratio = number(
                    value,
                    config.vampiric_glove_absorption_ratio,
                    VAMPIRIC_GLOVE_ABSORPTION_RATIO_MIN,
                    VAMPIRIC_GLOVE_ABSORPTION_RATIO_MAX,
                );
            }
            "vampiric_glove_absorption_chance" => {
                config.vampiric_glove_absorption_chance = number(
                    value,
                    config.vampiric_glove_absorption_chance,
                    VAMPIRIC_GLOVE_ABSORPTION_CHANCE_MIN,
                    VAMPIRIC_GLOVE_ABSORPTION_CHANCE_MAX,
                );
            }
            "vampiric_glove_max_healing_per_hit" => {
                config.vampiric_glove_max_healing_per_hit = value
                    .parse::<i32>()
                    .map(|max| {
                        max.clamp(
                            VAMPIRIC_GLOVE_MAX_HEALING_MIN,
                            VAMPIRIC_GLOVE_MAX_HEALING_MAX,
                        )
                    })
                    .unwrap_or(config.vampiric_glove_max_healing_per_hit);
            }
            "flame_pendant_enabled" => {
                config.flame_pendant_enabled =
                    value.parse().unwrap_or(config.flame_pendant_enabled);
            }
            "flame_pendant_strike_chance" => {
                config.flame_pendant_strike_chance = number(
                    value,
                    config.flame_pendant_strike_chance,
                    FLAME_PENDANT_STRIKE_CHANCE_MIN,
                    FLAME_PENDANT_STRIKE_CHANCE_MAX,
                );
            }
            "flame_pendant_fire_duration" => {
                config.flame_pendant_fire_duration = value
                    .parse::<i32>()
                    .map(|duration| {
                        duration.clamp(FLAME_PENDANT_DURATION_MIN, FLAME_PENDANT_DURATION_MAX)
                    })
                    .unwrap_or(config.flame_pendant_fire_duration);
            }
            "flame_pendant_grant_fire_resistance" => {
                config.flame_pendant_grant_fire_resistance = value
                    .parse()
                    .unwrap_or(config.flame_pendant_grant_fire_resistance);
            }
            "flame_pendant_cooldown" => {
                config.flame_pendant_cooldown = value
                    .parse::<i32>()
                    .map(|cooldown| {
                        cooldown.clamp(FLAME_PENDANT_DURATION_MIN, FLAME_PENDANT_DURATION_MAX)
                    })
                    .unwrap_or(config.flame_pendant_cooldown);
            }
            "pickaxe_heater_enabled" => {
                config.pickaxe_heater_enabled =
                    value.parse().unwrap_or(config.pickaxe_heater_enabled);
            }
            "rooted_boots_enabled" => {
                config.rooted_boots_enabled = value.parse().unwrap_or(config.rooted_boots_enabled);
            }
            "rooted_boots_hunger_replenishing_duration" => {
                config.rooted_boots_hunger_replenishing_duration = value
                    .parse::<i32>()
                    .map(|duration| {
                        duration.clamp(
                            ROOTED_BOOTS_HUNGER_REPLENISHING_DURATION_MIN,
                            ROOTED_BOOTS_HUNGER_REPLENISHING_DURATION_MAX,
                        )
                    })
                    .unwrap_or(config.rooted_boots_hunger_replenishing_duration);
            }
            "chorus_totem_enabled" => {
                config.chorus_totem_enabled = value.parse().unwrap_or(config.chorus_totem_enabled);
            }
            "chorus_totem_health_restored" => {
                config.chorus_totem_health_restored = value
                    .parse::<i32>()
                    .map(|health| {
                        health.clamp(
                            CHORUS_TOTEM_HEALTH_RESTORED_MIN,
                            CHORUS_TOTEM_HEALTH_RESTORED_MAX,
                        )
                    })
                    .unwrap_or(config.chorus_totem_health_restored);
            }
            "strider_shoes_enabled" => {
                config.strider_shoes_enabled =
                    value.parse().unwrap_or(config.strider_shoes_enabled);
            }
            "strider_shoes_cancel_hot_floor_damage" => {
                config.strider_shoes_cancel_hot_floor_damage = value
                    .parse()
                    .unwrap_or(config.strider_shoes_cancel_hot_floor_damage);
            }
            "fire_gauntlet_enabled" => {
                config.fire_gauntlet_enabled =
                    value.parse().unwrap_or(config.fire_gauntlet_enabled);
            }
            "fire_gauntlet_fire_duration" => {
                config.fire_gauntlet_fire_duration = number(
                    value,
                    config.fire_gauntlet_fire_duration,
                    FIRE_GAUNTLET_FIRE_DURATION_MIN,
                    FIRE_GAUNTLET_FIRE_DURATION_MAX,
                );
            }
            "thorn_pendant_enabled" => {
                config.thorn_pendant_enabled =
                    value.parse().unwrap_or(config.thorn_pendant_enabled);
            }
            "thorn_pendant_strike_chance" => {
                config.thorn_pendant_strike_chance = number(
                    value,
                    config.thorn_pendant_strike_chance,
                    THORN_PENDANT_STRIKE_CHANCE_MIN,
                    THORN_PENDANT_STRIKE_CHANCE_MAX,
                );
            }
            "thorn_pendant_min_damage" => {
                config.thorn_pendant_min_damage = value
                    .parse::<i32>()
                    .map(|damage| damage.clamp(THORN_PENDANT_DAMAGE_MIN, THORN_PENDANT_DAMAGE_MAX))
                    .unwrap_or(config.thorn_pendant_min_damage);
            }
            "thorn_pendant_max_damage" => {
                config.thorn_pendant_max_damage = value
                    .parse::<i32>()
                    .map(|damage| damage.clamp(THORN_PENDANT_DAMAGE_MIN, THORN_PENDANT_DAMAGE_MAX))
                    .unwrap_or(config.thorn_pendant_max_damage);
            }
            "thorn_pendant_cooldown" => {
                config.thorn_pendant_cooldown = value
                    .parse::<i32>()
                    .map(|cooldown| {
                        cooldown.clamp(THORN_PENDANT_COOLDOWN_MIN, THORN_PENDANT_COOLDOWN_MAX)
                    })
                    .unwrap_or(config.thorn_pendant_cooldown);
            }
            "withered_bracelet_enabled" => {
                config.withered_bracelet_enabled =
                    value.parse().unwrap_or(config.withered_bracelet_enabled);
            }
            "withered_bracelet_wither_chance" => {
                config.withered_bracelet_wither_chance = number(
                    value,
                    config.withered_bracelet_wither_chance,
                    WITHERED_BRACELET_WITHER_CHANCE_MIN,
                    WITHERED_BRACELET_WITHER_CHANCE_MAX,
                );
            }
            "withered_bracelet_wither_duration" => {
                config.withered_bracelet_wither_duration = value
                    .parse::<i32>()
                    .map(|duration| {
                        duration.clamp(
                            WITHERED_BRACELET_WITHER_DURATION_MIN,
                            WITHERED_BRACELET_WITHER_DURATION_MAX,
                        )
                    })
                    .unwrap_or(config.withered_bracelet_wither_duration);
            }
            "withered_bracelet_wither_level" => {
                config.withered_bracelet_wither_level = value
                    .parse::<i32>()
                    .map(|level| {
                        level.clamp(
                            WITHERED_BRACELET_WITHER_LEVEL_MIN,
                            WITHERED_BRACELET_WITHER_LEVEL_MAX,
                        )
                    })
                    .unwrap_or(config.withered_bracelet_wither_level);
            }
            "withered_bracelet_cooldown" => {
                config.withered_bracelet_cooldown = value
                    .parse::<i32>()
                    .map(|cooldown| {
                        cooldown.clamp(
                            WITHERED_BRACELET_COOLDOWN_MIN,
                            WITHERED_BRACELET_COOLDOWN_MAX,
                        )
                    })
                    .unwrap_or(config.withered_bracelet_cooldown);
            }
            "lucky_scarf_enabled" => {
                config.lucky_scarf_enabled = value.parse().unwrap_or(config.lucky_scarf_enabled);
            }
            "lucky_scarf_fortune_level_bonus" => {
                config.lucky_scarf_fortune_level_bonus = value
                    .parse::<i32>()
                    .map(|bonus| {
                        bonus.clamp(
                            LUCKY_SCARF_FORTUNE_LEVEL_BONUS_MIN,
                            LUCKY_SCARF_FORTUNE_LEVEL_BONUS_MAX,
                        )
                    })
                    .unwrap_or(config.lucky_scarf_fortune_level_bonus);
            }
            "superstitious_hat_enabled" => {
                config.superstitious_hat_enabled =
                    value.parse().unwrap_or(config.superstitious_hat_enabled);
            }
            "superstitious_hat_looting_level_bonus" => {
                config.superstitious_hat_looting_level_bonus = value
                    .parse::<i32>()
                    .map(|bonus| {
                        bonus.clamp(
                            SUPERSTITIOUS_HAT_LOOTING_LEVEL_BONUS_MIN,
                            SUPERSTITIOUS_HAT_LOOTING_LEVEL_BONUS_MAX,
                        )
                    })
                    .unwrap_or(config.superstitious_hat_looting_level_bonus);
            }
            "warp_drive_enabled" => {
                config.warp_drive_enabled = value.parse().unwrap_or(config.warp_drive_enabled);
            }
            "warp_drive_hunger_cost" => {
                config.warp_drive_hunger_cost = value
                    .parse::<i32>()
                    .map(|cost| cost.clamp(WARP_DRIVE_HUNGER_COST_MIN, WARP_DRIVE_HUNGER_COST_MAX))
                    .unwrap_or(config.warp_drive_hunger_cost);
            }
            "warp_drive_nullify_ender_pearl_damage" => {
                config.warp_drive_nullify_ender_pearl_damage = value
                    .parse()
                    .unwrap_or(config.warp_drive_nullify_ender_pearl_damage);
            }
            "warp_drive_cooldown" => {
                config.warp_drive_cooldown = value
                    .parse::<i32>()
                    .map(|cooldown| {
                        cooldown.clamp(WARP_DRIVE_COOLDOWN_MIN, WARP_DRIVE_COOLDOWN_MAX)
                    })
                    .unwrap_or(config.warp_drive_cooldown);
            }
            "umbrella_enabled" => {
                config.umbrella_enabled = value.parse().unwrap_or(config.umbrella_enabled);
            }
            "umbrella_is_shield" => {
                config.umbrella_is_shield = value.parse().unwrap_or(config.umbrella_is_shield);
            }
            "umbrella_is_glider" => {
                config.umbrella_is_glider = value.parse().unwrap_or(config.umbrella_is_glider);
            }
            "onion_ring_enabled" => {
                config.onion_ring_enabled = value.parse().unwrap_or(config.onion_ring_enabled);
            }
            "onion_ring_haste_level" => {
                config.onion_ring_haste_level = whole(
                    value,
                    config.onion_ring_haste_level,
                    ONION_RING_HASTE_LEVEL_MIN,
                    ONION_RING_HASTE_LEVEL_MAX,
                );
            }
            "onion_ring_haste_duration_per_food_point" => {
                config.onion_ring_haste_duration_per_food_point = whole(
                    value,
                    config.onion_ring_haste_duration_per_food_point,
                    ONION_RING_HASTE_DURATION_PER_FOOD_POINT_MIN,
                    ONION_RING_HASTE_DURATION_PER_FOOD_POINT_MAX,
                );
            }
            _ => {}
        }
    }
    config
}

/// A finite `value` clamped to `min..=max`, or `default` when it is missing or
/// not a finite number.
fn number(value: &str, default: f64, min: f64, max: f64) -> f64 {
    value
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .map_or(default, |value| value.clamp(min, max))
}

/// A whole `value` clamped to `min..=max`, or `default` when it is missing or
/// not a number.
fn whole(value: &str, default: i32, min: i32, max: i32) -> i32 {
    let Ok(value) = value.parse::<i32>() else {
        return default;
    };
    value.clamp(min, max)
}

/// Write the config in the format `parse_config` reads.
#[must_use]
pub fn format_config(config: &ServerConfig) -> String {
    format!(
        "# Artifacts (Horizon) — server settings.\n\
         # Upstream's defaults; -1 cancels an ADD_MULTIPLIED_BASE bonus.\n\
         bunny_hoppers_enabled = {}\n\
         bunny_hoppers_fall_damage_multiplier = {}\n\
         bunny_hoppers_safe_fall_distance_bonus = {}\n\
         bunny_hoppers_jump_strength_bonus = {}\n\
         feral_claws_enabled = {}\n\
         feral_claws_attack_speed_bonus = {}\n\
         shock_pendant_enabled = {}\n\
         shock_pendant_cancel_lightning_damage = {}\n\
         crystal_heart_enabled = {}\n\
         crystal_heart_health_bonus = {}\n\
         power_glove_enabled = {}\n\
         power_glove_attack_damage_bonus = {}\n\
         pocket_piston_enabled = {}\n\
         pocket_piston_attack_knockback_bonus = {}\n\
         steadfast_spikes_enabled = {}\n\
         steadfast_spikes_knockback_resistance = {}\n\
         digging_claws_enabled = {}\n\
         digging_claws_block_break_speed_bonus = {}\n\
         cloud_in_a_bottle_enabled = {}\n\
         cloud_in_a_bottle_safe_fall_distance_bonus = {}\n\
         charm_of_shrinking_enabled = {}\n\
         charm_of_shrinking_scale_modifier = {}\n\
         charm_of_sinking_enabled = {}\n\
         charm_of_sinking_oxygen_bonus = {}\n\
         night_vision_goggles_enabled = {}\n\
         scarf_of_invisibility_enabled = {}\n\
         snorkel_enabled = {}\n\
         snorkel_is_infinite = {}\n\
         snorkel_water_breathing_duration = {}\n\
         antidote_vessel_enabled = {}\n\
         antidote_vessel_max_effect_duration = {}\n\
         obsidian_skull_enabled = {}\n\
         obsidian_skull_fire_resistance_duration = {}\n\
         obsidian_skull_cooldown = {}\n\
         panic_necklace_enabled = {}\n\
         panic_necklace_speed_level = {}\n\
         panic_necklace_speed_duration = {}\n\
         panic_necklace_cooldown = {}\n\
         vampiric_glove_enabled = {}\n\
         vampiric_glove_absorption_ratio = {}\n\
         vampiric_glove_absorption_chance = {}\n\
         vampiric_glove_max_healing_per_hit = {}\n\
         flame_pendant_enabled = {}\n\
         flame_pendant_strike_chance = {}\n\
         flame_pendant_fire_duration = {}\n\
         flame_pendant_grant_fire_resistance = {}\n\
         flame_pendant_cooldown = {}\n\
         pickaxe_heater_enabled = {}\n\
         rooted_boots_enabled = {}\n\
         rooted_boots_hunger_replenishing_duration = {}\n\
         chorus_totem_enabled = {}\n\
         chorus_totem_health_restored = {}\n\
         strider_shoes_enabled = {}\n\
         strider_shoes_cancel_hot_floor_damage = {}\n\
         fire_gauntlet_enabled = {}\n\
         fire_gauntlet_fire_duration = {}\n\
         thorn_pendant_enabled = {}\n\
         thorn_pendant_strike_chance = {}\n\
         thorn_pendant_min_damage = {}\n\
         thorn_pendant_max_damage = {}\n\
         thorn_pendant_cooldown = {}\n\
         withered_bracelet_enabled = {}\n\
         withered_bracelet_wither_chance = {}\n\
         withered_bracelet_wither_duration = {}\n\
         withered_bracelet_wither_level = {}\n\
         withered_bracelet_cooldown = {}\n\
         lucky_scarf_enabled = {}\n\
         lucky_scarf_fortune_level_bonus = {}\n\
         superstitious_hat_enabled = {}\n\
         superstitious_hat_looting_level_bonus = {}\n\
         warp_drive_enabled = {}\n\
         warp_drive_hunger_cost = {}\n\
         warp_drive_nullify_ender_pearl_damage = {}\n\
         warp_drive_cooldown = {}\n\
         umbrella_enabled = {}\n\
         umbrella_is_shield = {}\n\
         umbrella_is_glider = {}\n\
         onion_ring_enabled = {}\n\
         onion_ring_haste_level = {}\n\
         onion_ring_haste_duration_per_food_point = {}\n",
        config.bunny_hoppers_enabled,
        config.bunny_hoppers_fall_damage_multiplier,
        config.bunny_hoppers_safe_fall_distance_bonus,
        config.bunny_hoppers_jump_strength_bonus,
        config.feral_claws_enabled,
        config.feral_claws_attack_speed_bonus,
        config.shock_pendant_enabled,
        config.shock_pendant_cancel_lightning_damage,
        config.crystal_heart_enabled,
        config.crystal_heart_health_bonus,
        config.power_glove_enabled,
        config.power_glove_attack_damage_bonus,
        config.pocket_piston_enabled,
        config.pocket_piston_attack_knockback_bonus,
        config.steadfast_spikes_enabled,
        config.steadfast_spikes_knockback_resistance,
        config.digging_claws_enabled,
        config.digging_claws_block_break_speed_bonus,
        config.cloud_in_a_bottle_enabled,
        config.cloud_in_a_bottle_safe_fall_distance_bonus,
        config.charm_of_shrinking_enabled,
        config.charm_of_shrinking_scale_modifier,
        config.charm_of_sinking_enabled,
        config.charm_of_sinking_oxygen_bonus,
        config.night_vision_goggles_enabled,
        config.scarf_of_invisibility_enabled,
        config.snorkel_enabled,
        config.snorkel_is_infinite,
        config.snorkel_water_breathing_duration,
        config.antidote_vessel_enabled,
        config.antidote_vessel_max_effect_duration,
        config.obsidian_skull_enabled,
        config.obsidian_skull_fire_resistance_duration,
        config.obsidian_skull_cooldown,
        config.panic_necklace_enabled,
        config.panic_necklace_speed_level,
        config.panic_necklace_speed_duration,
        config.panic_necklace_cooldown,
        config.vampiric_glove_enabled,
        config.vampiric_glove_absorption_ratio,
        config.vampiric_glove_absorption_chance,
        config.vampiric_glove_max_healing_per_hit,
        config.flame_pendant_enabled,
        config.flame_pendant_strike_chance,
        config.flame_pendant_fire_duration,
        config.flame_pendant_grant_fire_resistance,
        config.flame_pendant_cooldown,
        config.pickaxe_heater_enabled,
        config.rooted_boots_enabled,
        config.rooted_boots_hunger_replenishing_duration,
        config.chorus_totem_enabled,
        config.chorus_totem_health_restored,
        config.strider_shoes_enabled,
        config.strider_shoes_cancel_hot_floor_damage,
        config.fire_gauntlet_enabled,
        config.fire_gauntlet_fire_duration,
        config.thorn_pendant_enabled,
        config.thorn_pendant_strike_chance,
        config.thorn_pendant_min_damage,
        config.thorn_pendant_max_damage,
        config.thorn_pendant_cooldown,
        config.withered_bracelet_enabled,
        config.withered_bracelet_wither_chance,
        config.withered_bracelet_wither_duration,
        config.withered_bracelet_wither_level,
        config.withered_bracelet_cooldown,
        config.lucky_scarf_enabled,
        config.lucky_scarf_fortune_level_bonus,
        config.superstitious_hat_enabled,
        config.superstitious_hat_looting_level_bonus,
        config.warp_drive_enabled,
        config.warp_drive_hunger_cost,
        config.warp_drive_nullify_ender_pearl_damage,
        config.warp_drive_cooldown,
        config.umbrella_enabled,
        config.umbrella_is_shield,
        config.umbrella_is_glider,
        config.onion_ring_enabled,
        config.onion_ring_haste_level,
        config.onion_ring_haste_duration_per_food_point,
    )
}

// ---------- the campsite worldgen feature ----------
//
// The pin registers a mod's own feature type (`Registrar::register_feature_type`,
// FeatureType/FeaturesRegistrar since 7ec3f5b). The campsite is one such type:
// `data/artifacts/worldgen/feature/campsite.json` names `artifacts:campsite`,
// the game decodes its config against the schema this port declares, and the
// code below plans where each campsite block goes. The rules are here, pure;
// the glue in lib.rs reads the decoded config and writes the blocks.

/// The registered feature type's name, owned by this mod's namespace.
pub const CAMPSITE_FEATURE_NAME: &str = "campsite";

/// Upstream's chance a campsite campfire is lit, when light sources are on
/// (`CampsiteFeature.placeCampfire`, `random.nextFloat() < 0.10`).
pub const CAMPSITE_LIT_CAMPFIRE_CHANCE: f32 = 0.10;

/// Upstream's chance a light source is lit, after it was chosen at all
/// (`CampsiteFeature.placeLightSource`, `random.nextFloat() < 0.30`).
pub const CAMPSITE_LIT_LIGHT_SOURCE_CHANCE: f32 = 0.30;

/// The config key gating lit campfires and light sources (upstream
/// `general.campsite.allowLightSources`, default true).
pub const CAMPSITE_ALLOW_LIGHT_SOURCES_KEY: &str = "campsite_allow_light_sources";

/// One of the four horizontal directions, named as the block-state property
/// spells it (`north`, `east`, `south`, `west`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    North,
    East,
    South,
    West,
}

impl Facing {
    /// The direction of a four-way draw. Order north, east, south, west; the
    /// order only decides which campsite a given seed builds.
    #[must_use]
    pub fn from_index(index: i32) -> Self {
        match index.rem_euclid(4) {
            0 => Self::North,
            1 => Self::East,
            2 => Self::South,
            _ => Self::West,
        }
    }

    /// This direction's index in [`Facing::from_index`]'s order.
    #[must_use]
    pub fn index(self) -> i32 {
        match self {
            Self::North => 0,
            Self::East => 1,
            Self::South => 2,
            Self::West => 3,
        }
    }

    /// The next direction clockwise on the map (north → east → south → west),
    /// vanilla's `Direction.getClockWise` for horizontal directions.
    #[must_use]
    pub fn clockwise(self) -> Self {
        Self::from_index(self.index() + 1)
    }

    /// The next direction counter-clockwise (north → west → south → east).
    #[must_use]
    pub fn counter_clockwise(self) -> Self {
        Self::from_index(self.index() + 3)
    }

    /// The direction facing back.
    #[must_use]
    pub fn opposite(self) -> Self {
        Self::from_index(self.index() + 2)
    }

    /// The block offset of one step in this direction.
    #[must_use]
    pub fn offset(self) -> [i32; 3] {
        match self {
            Self::North => [0, 0, -1],
            Self::East => [1, 0, 0],
            Self::South => [0, 0, 1],
            Self::West => [-1, 0, 0],
        }
    }

    /// `pos` moved `distance` blocks in this direction.
    #[must_use]
    pub fn move_from(self, pos: [i32; 3], distance: i32) -> [i32; 3] {
        let [dx, dy, dz] = self.offset();
        [
            pos[0] + dx * distance,
            pos[1] + dy * distance,
            pos[2] + dz * distance,
        ]
    }

    /// The property value block states use.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::East => "east",
            Self::South => "south",
            Self::West => "west",
        }
    }
}

/// The 21 positions of the campsite's 5×5 ring in the layer `dy` above
/// `origin`: the square without its four corners, upstream's
/// `betweenClosedStream(origin±2)` filtered by `|dx| < 2 || |dz| < 2`.
#[must_use]
pub fn campsite_ring(origin: [i32; 3], dy: i32) -> Vec<[i32; 3]> {
    let mut positions = Vec::with_capacity(21);
    for dx in -2i32..=2 {
        for dz in -2i32..=2 {
            if dx.abs() < 2 || dz.abs() < 2 {
                positions.push([origin[0] + dx, origin[1] + dy, origin[2] + dz]);
            }
        }
    }
    positions
}

/// Every position of the box between `from` and `to`, both included, walked
/// from the lower corner in x, then y, then z. Upstream's
/// `BlockPos.betweenClosedStream`; the order only feeds the shuffle.
#[must_use]
pub fn line_positions(from: [i32; 3], to: [i32; 3]) -> Vec<[i32; 3]> {
    let mut positions = Vec::new();
    for x in from[0].min(to[0])..=from[0].max(to[0]) {
        for y in from[1].min(to[1])..=from[1].max(to[1]) {
            for z in from[2].min(to[2])..=from[2].max(to[2]) {
                positions.push([x, y, z]);
            }
        }
    }
    positions
}

/// A Fisher–Yates shuffle drawn like `Collections.shuffle`: for each `i`
/// from the top down, swap `i` with `draw(i + 1)` (a value in `0..=i`).
pub fn shuffle<T>(items: &mut [T], mut draw: impl FnMut(usize) -> usize) {
    for i in (1..items.len()).rev() {
        let j = draw(i + 1).min(i);
        items.swap(i, j);
    }
}

/// The sum of a weighted provider's weights.
#[must_use]
pub fn total_weight(weights: &[u32]) -> u32 {
    weights
        .iter()
        .fold(0u32, |sum, weight| sum.saturating_add(*weight))
}

/// The entry a weighted provider picks for `roll` in `0..total`, walking the
/// weights in order (`WeightedStateProvider.getState`). `None` for an empty
/// list or a roll past the total.
#[must_use]
pub fn weighted_index(weights: &[u32], roll: u32) -> Option<usize> {
    let mut remaining = roll;
    for (index, weight) in weights.iter().enumerate() {
        if remaining < *weight {
            return Some(index);
        }
        remaining -= weight;
    }
    None
}

/// The ground a campsite floor position stands on, as the port can read it:
/// air (not sturdy), or one of the blocks the floor pass respells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloorGround {
    Air,
    Deepslate,
    Stone,
    Other,
}

/// What the campsite floor pass does at one position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloorAction {
    /// The ground is not sturdy upward: put the config's floor block here.
    PlaceFloor,
    /// Sturdy deepslate and the roll won: cobbled deepslate.
    ReplaceDeepslate,
    /// Sturdy stone and the roll won: cobblestone.
    ReplaceStone,
    Keep,
}

/// The floor pass at one position (`CampsiteFeature.placeFloor`): air is not
/// face-sturdy upward, so the floor block goes there; a sturdy deepslate or
/// stone block is respelled on a won coin flip. The pin's feature context
/// cannot answer face sturdiness, so a non-air ground is treated as sturdy
/// (recorded semantic difference: a non-solid non-air block is kept here,
/// where upstream would floor it).
#[must_use]
pub fn floor_action(ground: FloorGround, roll: bool) -> FloorAction {
    match ground {
        FloorGround::Air => FloorAction::PlaceFloor,
        FloorGround::Deepslate if roll => FloorAction::ReplaceDeepslate,
        FloorGround::Stone if roll => FloorAction::ReplaceStone,
        _ => FloorAction::Keep,
    }
}

/// Whether a chance roll in `[0, 1)` is below `chance`, upstream's
/// `random.nextFloat() < chance` (a chance of 0 never holds, 1 always does).
#[must_use]
pub fn roll_below(roll: f32, chance: f32) -> bool {
    roll < chance
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ServerConfig {
        ServerConfig::default()
    }

    fn effect<'a>(effects: &'a [AttributeEffect], attribute: &str) -> &'a AttributeEffect {
        effects
            .iter()
            .find(|effect| effect.attribute == attribute)
            .unwrap_or_else(|| panic!("no effect for {attribute}"))
    }

    /// A loadout with these artifacts worn in the off hand.
    fn worn(artifacts: impl IntoIterator<Item = Artifact>) -> Loadout {
        worn_from_slots(
            artifacts
                .into_iter()
                .map(|artifact| (WORN_SLOT, artifact, 1)),
        )
    }

    #[test]
    fn artifact_ids_match_upstream() {
        assert_eq!(Artifact::BunnyHoppers.item_id(), "artifacts:bunny_hoppers");
        assert_eq!(Artifact::FeralClaws.item_id(), "artifacts:feral_claws");
        assert_eq!(Artifact::ShockPendant.item_id(), "artifacts:shock_pendant");
        assert_eq!(Artifact::CrystalHeart.item_id(), "artifacts:crystal_heart");
        assert_eq!(Artifact::PowerGlove.item_id(), "artifacts:power_glove");
        assert_eq!(Artifact::PocketPiston.item_id(), "artifacts:pocket_piston");
        assert_eq!(
            Artifact::SteadfastSpikes.item_id(),
            "artifacts:steadfast_spikes"
        );
        assert_eq!(Artifact::DiggingClaws.item_id(), "artifacts:digging_claws");
        assert_eq!(
            Artifact::CloudInABottle.item_id(),
            "artifacts:cloud_in_a_bottle"
        );
        assert_eq!(Artifact::Snorkel.item_id(), "artifacts:snorkel");
        assert_eq!(
            Artifact::PanicNecklace.item_id(),
            "artifacts:panic_necklace"
        );
        for artifact in Artifact::ALL {
            assert_eq!(Artifact::from_item(artifact.item_id()), Some(artifact));
        }
    }

    #[test]
    fn an_artifact_equips_only_into_an_empty_off_hand() {
        assert!(
            equips_from_use("artifacts:feral_claws", false),
            "an artifact moves into an empty off hand"
        );
        assert!(
            !equips_from_use("artifacts:feral_claws", true),
            "an occupied off hand is never replaced"
        );
        assert!(
            !equips_from_use("minecraft:stick", false),
            "a non-artifact is never moved"
        );
        assert!(
            !equips_from_use("minecraft:stick", true),
            "a non-artifact in an occupied off hand is never moved"
        );
    }

    #[test]
    fn non_artifacts_are_ignored() {
        for other in [
            "minecraft:stick",
            "artifacts:bunny_hoppers_broken",
            "artifacts:running_shoes",
            "artifacts:bunny_hoppers2",
            "",
        ] {
            assert_eq!(Artifact::from_item(other), None, "{other}");
        }
    }

    #[test]
    fn defaults_match_upstream() {
        let c = config();
        assert!(c.bunny_hoppers_enabled);
        assert_eq!(c.bunny_hoppers_fall_damage_multiplier, 0.0);
        assert_eq!(c.bunny_hoppers_safe_fall_distance_bonus, 10.0);
        assert_eq!(c.bunny_hoppers_jump_strength_bonus, 0.40);
        assert!(c.feral_claws_enabled);
        assert_eq!(c.feral_claws_attack_speed_bonus, 0.30);
        assert!(c.shock_pendant_enabled);
        assert!(c.shock_pendant_cancel_lightning_damage);
        assert!(c.crystal_heart_enabled);
        assert_eq!(c.crystal_heart_health_bonus, 10.0);
        assert!(c.power_glove_enabled);
        assert_eq!(c.power_glove_attack_damage_bonus, 4.0);
        assert!(c.digging_claws_enabled);
        assert_eq!(c.digging_claws_block_break_speed_bonus, 0.30);
        assert!(c.cloud_in_a_bottle_enabled);
        assert_eq!(c.cloud_in_a_bottle_safe_fall_distance_bonus, 3.0);
        assert!(c.snorkel_enabled);
        assert!(!c.snorkel_is_infinite);
        assert_eq!(c.snorkel_water_breathing_duration, 30);
        assert!(c.antidote_vessel_enabled);
        assert_eq!(c.antidote_vessel_max_effect_duration, 5);
    }

    #[test]
    fn config_parses_and_clamps() {
        let c = parse_config(
            "# server settings\n\
             bunny_hoppers_enabled = false\n\
             bunny_hoppers_safe_fall_distance_bonus = 5000\n\
             bunny_hoppers_jump_strength_bonus = -100\n\
             bunny_hoppers_fall_damage_multiplier = -5\n\
             feral_claws_attack_speed_bonus = 2.5\n\
             cloud_in_a_bottle_safe_fall_distance_bonus = 5000\n\
             shock_pendant_cancel_lightning_damage = false\n\
             snorkel_water_breathing_duration = 999999\n\
             antidote_vessel_max_effect_duration = 999999\n\
             obsidian_skull_fire_resistance_duration = 999999\n\
             obsidian_skull_cooldown = -5\n\
             unknown = 9\n",
        );
        assert!(!c.bunny_hoppers_enabled);
        assert_eq!(c.bunny_hoppers_safe_fall_distance_bonus, 1024.0);
        assert_eq!(c.cloud_in_a_bottle_safe_fall_distance_bonus, 1024.0);
        assert_eq!(c.bunny_hoppers_jump_strength_bonus, -1.0);
        assert_eq!(c.bunny_hoppers_fall_damage_multiplier, -5.0);
        assert_eq!(c.feral_claws_attack_speed_bonus, 2.5);
        assert!(!c.shock_pendant_cancel_lightning_damage);
        assert_eq!(c.snorkel_water_breathing_duration, 3600, "clamped");
        assert_eq!(
            c.antidote_vessel_max_effect_duration, ANTIDOTE_VESSEL_MAX_EFFECT_DURATION_MAX,
            "clamped to upstream's DURATION range"
        );
        assert_eq!(
            c.obsidian_skull_fire_resistance_duration, OBSIDIAN_SKULL_DURATION_MAX,
            "clamped to upstream's DURATION range"
        );
        assert_eq!(c.obsidian_skull_cooldown, 0, "a negative cooldown is 0");

        let d = parse_config(
            "bunny_hoppers_enabled = maybe\n\
             bunny_hoppers_safe_fall_distance_bonus = nope\n\
             feral_claws_attack_speed_bonus = -100\n\
             snorkel_is_infinite = maybe\n\
             snorkel_water_breathing_duration = nope\n\
             antidote_vessel_max_effect_duration = nope\n\
             obsidian_skull_fire_resistance_duration = nope\n",
        );
        assert!(d.bunny_hoppers_enabled);
        assert_eq!(d.bunny_hoppers_safe_fall_distance_bonus, 10.0);
        assert_eq!(d.feral_claws_attack_speed_bonus, -1.0);
        assert!(!d.snorkel_is_infinite);
        assert_eq!(d.snorkel_water_breathing_duration, 30);
        assert_eq!(d.antidote_vessel_max_effect_duration, 5);
        assert_eq!(d.obsidian_skull_fire_resistance_duration, 30);
    }

    #[test]
    fn config_round_trips() {
        let c = ServerConfig::default();
        assert_eq!(parse_config(&format_config(&c)), c);
        let c = parse_config(
            "bunny_hoppers_enabled = false\n\
             feral_claws_attack_speed_bonus = 0.75\n\
             shock_pendant_enabled = false\n",
        );
        assert_eq!(parse_config(&format_config(&c)), c);
    }

    #[test]
    fn feral_claws_adds_attack_speed() {
        let worn = worn([Artifact::FeralClaws]);
        let effects = attribute_effects(&worn, &config());
        let attack = effect(&effects, "minecraft:attack_speed");
        assert!(attack.present);
        assert_eq!(attack.id, "artifacts:feral_claws/attack_speed");
        assert_eq!(attack.amount, 0.30);
        assert_eq!(attack.operation, Operation::AddMultipliedBase);
    }

    #[test]
    fn feral_claws_wear_matches_upstream() {
        // 26.3 ItemConfigs:497 AttackBasedDurabilityCategory(1500) gives
        // maxDamage 1500 (:1296); damagePerAttack defaults to 1 (:1362-1368);
        // ModItems:465 damageOnMeleeAttack(damagePerAttack).
        assert_eq!(FERAL_CLAWS_MAX_DAMAGE, 1500);
        assert_eq!(FERAL_CLAWS_DAMAGE_PER_ATTACK, 1);
        assert_eq!(
            damage_after_attack(0),
            1,
            "one melee attack wears one point"
        );
        assert_eq!(damage_after_attack(2), 3);
        assert_eq!(damage_after_attack(1499), 1500);
        // The breakage edge: the attack that wears the last point breaks the
        // claws (the glue writes `None`, never a spent 1500/1500 stack).
        assert!(
            breaks_after_attack(1499),
            "1499 + 1 reaches max damage 1500"
        );
        assert!(
            !breaks_after_attack(1498),
            "1498 + 1 = 1499 still has a point left"
        );
        assert!(!breaks_after_attack(0));
    }

    #[test]
    fn bunny_hoppers_fall_wear_matches_upstream() {
        // 26.3 ItemConfigs:172-190: Durability super(200) -> maxDamage 200,
        // damagePerFallSurvived 1, damagePerJump 0. Upstream trigger
        // (ArtifactHooks.java:339-344): wear iff the entity type is not
        // fall-damage-immune, the fall damage is <= 0 and the effective
        // fall distance exceeds 3.
        assert_eq!(BUNNY_HOPPERS_MAX_DAMAGE, 200);
        assert_eq!(BUNNY_HOPPERS_DAMAGE_PER_FALL_SURVIVED, 1);
        // The pin's fall-damage formula: floor((distance - safe) * mults).
        assert_eq!(fall_damage_for(10.0, 13.0, 1.0, 1.0), -3);
        assert_eq!(fall_damage_for(10.0, 3.0, 1.0, 1.0), 7);
        // Survived with the hoppers' +10 safe fall (13): the harness fall wears.
        assert!(fall_wear_applies(10.0, 13.0, 1.0, 1.0, false));
        // Effective distance (distance - vanilla 3) not over 3: no wear.
        assert!(!fall_wear_applies(5.0, 13.0, 1.0, 1.0, false));
        // A fall that hurts is not survived, however far it was.
        assert!(!fall_wear_applies(10.0, 3.0, 1.0, 1.0, false));
        // Fall-immune entity types never wear.
        assert!(!fall_wear_applies(10.0, 13.0, 1.0, 1.0, true));
        assert_eq!(damage_after_fall(0), 1, "one survived fall wears one point");
        assert_eq!(damage_after_fall(198), 199);
        // The breakage edge mirrors the other wear rules: reach max -> gone.
        assert!(breaks_after_fall(199), "199 + 1 reaches max damage 200");
        assert!(
            !breaks_after_fall(198),
            "198 + 1 = 199 still has a point left"
        );
    }

    #[test]
    fn bunny_hoppers_adds_three_modifiers() {
        let worn = worn([Artifact::BunnyHoppers]);
        let effects = attribute_effects(&worn, &config());

        let jump = effect(&effects, "minecraft:jump_strength");
        assert!(jump.present);
        assert_eq!(jump.id, "artifacts:bunny_hoppers/jump_strength");
        assert_eq!(jump.amount, 0.40);
        assert_eq!(jump.operation, Operation::AddMultipliedBase);

        let fall = effect(&effects, "minecraft:fall_damage_multiplier");
        assert!(fall.present);
        assert_eq!(fall.amount, 0.0);
        assert_eq!(fall.operation, Operation::AddMultipliedBase);

        let safe = effect(&effects, "minecraft:safe_fall_distance");
        assert!(safe.present);
        assert_eq!(safe.amount, 10.0);
        assert_eq!(safe.operation, Operation::AddValue);
    }

    #[test]
    fn an_empty_loadout_removes_every_modifier() {
        let effects = attribute_effects(&Loadout::new(), &config());
        assert_eq!(effects.len(), 12);
        assert!(effects.iter().all(|effect| !effect.present));
    }

    #[test]
    fn disabled_artifacts_are_absent() {
        let c = parse_config(
            "bunny_hoppers_enabled = false\n\
             feral_claws_enabled = false\n\
             shock_pendant_enabled = false\n\
             crystal_heart_enabled = false\n\
             power_glove_enabled = false\n\
             pocket_piston_enabled = false\n\
             steadfast_spikes_enabled = false\n\
             digging_claws_enabled = false\n\
             cloud_in_a_bottle_enabled = false\n\
             charm_of_shrinking_enabled = false\n\
             charm_of_sinking_enabled = false\n",
        );
        let worn = worn(Artifact::ALL);
        let effects = attribute_effects(&worn, &c);
        assert!(effects.iter().all(|effect| !effect.present));
    }

    #[test]
    fn modifier_ids_are_unique() {
        let worn = worn(Artifact::ALL);
        let effects = attribute_effects(&worn, &config());
        let mut ids: Vec<&str> = effects.iter().map(|effect| effect.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), effects.len());
    }

    #[test]
    fn operations_have_the_pin_names() {
        assert_eq!(Operation::AddValue.as_str(), "add_value");
        assert_eq!(Operation::AddMultipliedBase.as_str(), "add_multiplied_base");
    }

    #[test]
    fn lightning_tag_is_exact() {
        assert!(is_lightning("minecraft:lightning_bolt"));
        for other in [
            "minecraft:lightning",
            "lightning_bolt",
            "minecraft:generic",
            "minecraft:on_fire",
            "",
        ] {
            assert!(!is_lightning(other), "{other}");
        }
    }

    #[test]
    fn shock_pendant_blocks_lightning() {
        let worn = worn([Artifact::ShockPendant]);
        assert!(blocks_damage(
            &worn,
            "minecraft:player",
            "minecraft:lightning_bolt",
            &config()
        ));
    }

    #[test]
    fn shock_pendant_retaliation_matches_upstream() {
        // 26.3 ItemConfigs:880-903: strikeChance 0.25, cooldown 2 s after
        // an activation, TriggerBasedDurabilityCategory(50) max damage with
        // damagePerActivation 1 (:894, :1346-1352). Upstream trigger
        // (RetaliationEffect.java:32-40): attacker present, slot off
        // cooldown and not broken, roll < strikeChance -> strike, then
        // cooldown and 1 wear.
        assert_eq!(SHOCK_PENDANT_MAX_DAMAGE, 50);
        assert_eq!(SHOCK_PENDANT_DAMAGE_PER_ACTIVATION, 1);
        assert_eq!(SHOCK_PENDANT_COOLDOWN_TICKS, 40);
        assert!(retaliation_fires(0.0, 0), "a zero roll fires off cooldown");
        assert!(retaliation_fires(0.24, 0), "just under the chance fires");
        assert!(!retaliation_fires(0.25, 0), "at the chance does not fire");
        assert!(!retaliation_fires(0.0, 1), "on cooldown never fires");
        assert_eq!(damage_after_activation(0), 1, "one strike wears one point");
        assert_eq!(damage_after_activation(48), 49);
        assert!(breaks_after_activation(49), "49 + 1 reaches max damage 50");
        assert!(
            !breaks_after_activation(48),
            "48 + 1 = 49 still has a point"
        );
    }

    #[test]
    fn bunny_hoppers_hurt_sound_matches_upstream() {
        // 26.3 ModItems.java:582-584: the hoppers carry a HurtSound of
        // SoundEvents.RABBIT_HURT gated by modifyHurtSounds (default true,
        // ItemConfigs.java:154); ArtifactHooks.java:179-184 plays it
        // additively at playHurtSound for worn enabled slots.
        assert_eq!(BUNNY_HOPPERS_HURT_SOUND, "minecraft:entity.rabbit.hurt");
        let worn = worn([Artifact::BunnyHoppers]);
        assert_eq!(
            hurt_sound_for(&worn, &config()),
            Some("minecraft:entity.rabbit.hurt")
        );
        assert_eq!(hurt_sound_for(&Loadout::new(), &config()), None);
        let mut off = config();
        off.bunny_hoppers_enabled = false;
        assert_eq!(hurt_sound_for(&worn, &off), None);
    }

    #[test]
    fn tooltip_lines_match_upstream_lang() {
        // Upstream ability lines (26.3 en_us): attack_speed "Increases the
        // wearer's attack speed", jump_strength "Increases the wearer's
        // jump height", safe_fall_distance "Increases the wearer's maximum
        // safe fall distance", fall_damage_multiplier "Reduces fall damage
        // taken by the wearer", damage_immunity.is_lightning "Grants
        // protection against lightning strikes", retaliation lightning
        // "Has a %s%% chance to strike attackers with lightning".
        let claws = tooltip_lines(Artifact::FeralClaws.item_id(), &config());
        assert_eq!(claws, ["Increases the wearer's attack speed"]);

        let mut off = config();
        off.feral_claws_enabled = false;
        assert!(tooltip_lines(Artifact::FeralClaws.item_id(), &off).is_empty());

        let hoppers = tooltip_lines(Artifact::BunnyHoppers.item_id(), &config());
        assert_eq!(
            hoppers,
            [
                "Increases the wearer's jump height",
                "Increases the wearer's maximum safe fall distance",
            ],
            "no fall-damage line at the default 0 multiplier"
        );
        let mut reducing = config();
        reducing.bunny_hoppers_fall_damage_multiplier = -1.0;
        assert_eq!(
            tooltip_lines(Artifact::BunnyHoppers.item_id(), &reducing).len(),
            3,
            "a reducing multiplier adds the fall-damage line"
        );

        let pendant = tooltip_lines(Artifact::ShockPendant.item_id(), &config());
        assert_eq!(
            pendant,
            [
                "Grants protection against lightning strikes",
                "Has a 25% chance to strike attackers with lightning",
            ]
        );

        let glove = tooltip_lines(Artifact::PowerGlove.item_id(), &config());
        assert_eq!(glove, ["Increases damage dealt by the wearer"]);
        let claws = tooltip_lines(Artifact::DiggingClaws.item_id(), &config());
        assert_eq!(claws, ["Increases the wearer's mining speed"]);
        let cloud = tooltip_lines(Artifact::CloudInABottle.item_id(), &config());
        assert_eq!(cloud, ["Increases the wearer's maximum safe fall distance"]);
        let mut no_cancel = config();
        no_cancel.shock_pendant_cancel_lightning_damage = false;
        assert_eq!(
            tooltip_lines(Artifact::ShockPendant.item_id(), &no_cancel),
            ["Has a 25% chance to strike attackers with lightning"]
        );

        for other in [EVERLASTING_BEEF_ID, ETERNAL_STEAK_ID, "minecraft:stick", ""] {
            assert!(
                tooltip_lines(other, &config()).is_empty(),
                "no ability lines for {other}"
            );
        }
    }

    #[test]
    fn shock_pendant_needs_the_item() {
        assert!(!blocks_damage(
            &Loadout::new(),
            "minecraft:player",
            "minecraft:lightning_bolt",
            &config()
        ));
    }

    #[test]
    fn shock_pendant_respects_both_switches() {
        let worn = worn([Artifact::ShockPendant]);
        let off = parse_config("shock_pendant_cancel_lightning_damage = false\n");
        assert!(!blocks_damage(
            &worn,
            "minecraft:player",
            "minecraft:lightning_bolt",
            &off
        ));
        let disabled = parse_config("shock_pendant_enabled = false\n");
        assert!(!blocks_damage(
            &worn,
            "minecraft:player",
            "minecraft:lightning_bolt",
            &disabled
        ));
    }

    #[test]
    fn shock_pendant_ignores_other_damage() {
        let worn = worn([Artifact::ShockPendant]);
        for other in [
            "minecraft:fall",
            "minecraft:on_fire",
            "minecraft:in_fire",
            "minecraft:generic",
        ] {
            assert!(
                !blocks_damage(&worn, "minecraft:player", other, &config()),
                "{other}"
            );
        }
    }

    #[test]
    fn shock_pendant_does_not_protect_mobs() {
        let worn = worn([Artifact::ShockPendant]);
        assert!(!blocks_damage(
            &worn,
            "minecraft:zombie",
            "minecraft:lightning_bolt",
            &config()
        ));
    }

    #[test]
    fn bonus_values_can_be_negative_to_cancel() {
        let c = parse_config(
            "bunny_hoppers_fall_damage_multiplier = -1\n\
             feral_claws_attack_speed_bonus = -1\n",
        );
        let worn = worn([Artifact::BunnyHoppers, Artifact::FeralClaws]);
        let effects = attribute_effects(&worn, &c);
        assert_eq!(
            effect(&effects, "minecraft:fall_damage_multiplier").amount,
            -1.0
        );
        assert_eq!(effect(&effects, "minecraft:attack_speed").amount, -1.0);
    }

    #[test]
    fn the_worn_slot_is_the_inventory_off_hand() {
        assert_eq!(WORN_SLOT, 40, "Inventory's off-hand number");
        assert!(is_worn_slot(WORN_SLOT));
        assert!(!is_worn_slot(39), "head is not worn");
        assert!(!is_worn_slot(41), "body is not worn");
    }

    #[test]
    fn only_the_off_hand_is_worn() {
        let worn = worn_from_slots([(WORN_SLOT, Artifact::FeralClaws, 1)]);
        assert!(worn.has(Artifact::FeralClaws), "the off hand is worn");

        // 0 to 35 are the main inventory (0 to 8 the hotbar), 36 to 39 the
        // armour, 41 body and 42 saddle: carried, not worn.
        for slot in [0, 1, 8, 9, 35, 36, 37, 38, 39, 41, 42] {
            let carried = worn_from_slots([(slot, Artifact::FeralClaws, 1)]);
            assert!(
                !carried.has(Artifact::FeralClaws),
                "slot {slot} is carried, not worn"
            );
        }
    }

    #[test]
    fn inventory_changed_stacks_use_the_same_worn_slot() {
        // `player_inventory_changed` hands the glue the 41 `Inventory` slots
        // directly; slot 40 is the off hand there exactly as in the tick rows.
        let changed = worn_from_inventory_changed([
            (0, Artifact::FeralClaws, 1),
            (WORN_SLOT, Artifact::ShockPendant, 1),
        ]);
        assert!(changed.has(Artifact::ShockPendant), "the off hand is worn");
        assert!(
            !changed.has(Artifact::FeralClaws),
            "a carried artifact grants nothing"
        );
        assert!(blocks_damage(
            &changed,
            "minecraft:player",
            "minecraft:lightning_bolt",
            &config()
        ));
    }

    #[test]
    fn eternal_steak_recipes_match_upstream() {
        // The jar's and the 26.3 branch's only recipes: everlasting beef
        // cooked three ways into eternal steak.
        assert_eq!(EVERLASTING_BEEF_ID, "artifacts:everlasting_beef");
        assert_eq!(ETERNAL_STEAK_ID, "artifacts:eternal_steak");
        let smelting = cooking_recipe(CookingKind::Smelting);
        assert_eq!(smelting.recipe_type, "minecraft:smelting");
        assert_eq!(smelting.ingredient, EVERLASTING_BEEF_ID);
        assert_eq!(smelting.result, ETERNAL_STEAK_ID);
        assert_eq!(smelting.result_count, 1);
        assert_eq!(smelting.cooking_ticks, 200);
        assert_eq!(smelting.experience, 0.1);
        let smoking = cooking_recipe(CookingKind::Smoking);
        assert_eq!(smoking.recipe_type, "minecraft:smoking");
        assert_eq!(smoking.cooking_ticks, 100);
        assert_eq!(smoking.experience, 0.35);
        let campfire = cooking_recipe(CookingKind::CampfireCooking);
        assert_eq!(campfire.recipe_type, "minecraft:campfire_cooking");
        assert_eq!(campfire.cooking_ticks, 600);
        assert_eq!(campfire.experience, 0.35);
        for recipe in ETERNAL_STEAK_RECIPES {
            assert_eq!(recipe.ingredient, EVERLASTING_BEEF_ID);
            assert_eq!(recipe.result, ETERNAL_STEAK_ID);
            assert_eq!(recipe.result_count, 1);
        }
    }

    #[test]
    fn everlasting_food_rules_match_upstream() {
        // 26.3 ModItems.java:131-147 + ItemConfigs EverlastingFood: both foods
        // share durability 64*5=320, damageWhenConsumed 1, useCooldown 15s.
        assert_eq!(EVERLASTING_MAX_DAMAGE, 320);
        assert_eq!(EVERLASTING_DAMAGE_PER_EAT, 1);
        assert_eq!(EVERLASTING_COOLDOWN_SECONDS, 15);
        assert_eq!(EVERLASTING_COOLDOWN_TICKS, 300);
        for food in [EVERLASTING_BEEF_ID, ETERNAL_STEAK_ID] {
            assert!(is_everlasting_food(food), "{food}");
        }
        for other in ["minecraft:stick", "artifacts:feral_claws", ""] {
            assert!(!is_everlasting_food(other), "{other}");
        }
        assert_eq!(damage_after_eating(0), 1, "one eat wears one point");
        assert_eq!(damage_after_eating(1), 2);
        assert_eq!(damage_after_eating(319), 320);
        // The breakage edge (0.2.5): the eat that wears the last point breaks
        // the stack; every earlier eat leaves it in hand.
        assert!(breaks_after_eating(319), "319 + 1 reaches max damage 320");
        assert!(
            !breaks_after_eating(318),
            "318 + 1 = 319 still has a point left"
        );
        assert!(!breaks_after_eating(0));
        // The cooldown edge: any ticks left refuse the next use; at zero the
        // food may be eaten again.
        assert!(everlasting_cooldown_active(300));
        assert!(everlasting_cooldown_active(1));
        assert!(!everlasting_cooldown_active(0));
    }

    #[test]
    fn a_worn_stack_counts_once_and_a_zero_count_is_not_worn() {
        let worn = worn_from_slots([
            (WORN_SLOT, Artifact::BunnyHoppers, 1),
            (WORN_SLOT, Artifact::BunnyHoppers, 1),
        ]);
        assert!(worn.has(Artifact::BunnyHoppers));
        assert!(!worn.has(Artifact::FeralClaws));

        let empty = worn_from_slots([(WORN_SLOT, Artifact::BunnyHoppers, 0)]);
        assert!(!empty.has(Artifact::BunnyHoppers));
    }

    #[test]
    fn a_carried_artifact_grants_nothing_while_the_worn_one_does() {
        let carried = worn_from_slots([(0, Artifact::FeralClaws, 1)]);
        let effects = attribute_effects(&carried, &config());
        assert!(
            effects.iter().all(|effect| !effect.present),
            "a carried artifact changes no attribute"
        );

        let worn = worn_from_slots([(WORN_SLOT, Artifact::FeralClaws, 1)]);
        let effects = attribute_effects(&worn, &config());
        assert!(effect(&effects, "minecraft:attack_speed").present);
    }

    #[test]
    fn the_pendant_only_protects_when_worn() {
        let carried = worn_from_slots([(0, Artifact::ShockPendant, 1)]);
        assert!(!blocks_damage(
            &carried,
            "minecraft:player",
            "minecraft:lightning_bolt",
            &config()
        ));
        let worn = worn_from_slots([(WORN_SLOT, Artifact::ShockPendant, 1)]);
        assert!(blocks_damage(
            &worn,
            "minecraft:player",
            "minecraft:lightning_bolt",
            &config()
        ));
    }

    #[test]
    fn loot_config_value_follows_the_registered_items_and_switches() {
        // Upstream's `artifacts:config_value` loot condition, spelled as its
        // carried tables write it: `items.<name>.generateAsLoot` (26.3
        // artifact.json and items/*.json).
        assert_eq!(CONFIG_VALUE_CONDITION, "artifacts:config_value");
        let defaults = ServerConfig::default();
        for name in [
            "bunny_hoppers",
            "feral_claws",
            "shock_pendant",
            "crystal_heart",
            "power_glove",
            "pocket_piston",
            "steadfast_spikes",
            "digging_claws",
        ] {
            assert!(
                generates_as_loot(&format!("items.{name}.generateAsLoot"), &defaults),
                "{name} generates at its default switch"
            );
        }
        // The everlasting foods have no generation switch: upstream's default
        // (generate) is the only state the port has.
        assert!(generates_as_loot(
            "items.everlasting_beef.generateAsLoot",
            &defaults
        ));

        // A disabled artifact does not generate; the others are unaffected.
        let off = ServerConfig {
            bunny_hoppers_enabled: false,
            ..ServerConfig::default()
        };
        assert!(!generates_as_loot(
            "items.bunny_hoppers.generateAsLoot",
            &off
        ));
        assert!(generates_as_loot("items.feral_claws.generateAsLoot", &off));
        assert!(generates_as_loot(
            "items.shock_pendant.generateAsLoot",
            &off
        ));
        assert!(generates_as_loot(
            "items.crystal_heart.generateAsLoot",
            &off
        ));
        assert!(generates_as_loot("items.power_glove.generateAsLoot", &off));

        // An item this port does not register never generates (upstream's
        // other ~41 artifacts), and neither does a value of another shape.
        assert!(!generates_as_loot(
            "items.running_shoes.generateAsLoot",
            &defaults
        ));
        assert!(!generates_as_loot("anglers_hat.generateAsLoot", &defaults));
        assert!(!generates_as_loot("items.bunny_hoppers", &defaults));
        assert!(!generates_as_loot("", &defaults));
    }

    #[test]
    fn the_campsite_ring_is_the_five_by_five_square_without_corners() {
        let ring = campsite_ring([10, 64, -3], -1);
        assert_eq!(ring.len(), 21);
        assert!(ring.contains(&[10, 63, -3]), "the centre is in");
        assert!(ring.contains(&[8, 63, -3]), "an edge middle is in");
        assert!(
            ring.contains(&[12, 63, -4]),
            "a point with one axis at 2 is in"
        );
        assert!(!ring.contains(&[8, 63, -5]), "the corners are excluded");
        assert!(!ring.contains(&[12, 63, -1]), "the corners are excluded");
    }

    #[test]
    fn a_campsite_line_is_the_inclusive_walk_between_its_ends() {
        assert_eq!(
            line_positions([-1, 201, 2], [1, 201, 2]),
            vec![[-1, 201, 2], [0, 201, 2], [1, 201, 2]]
        );
        // Any corner order walks the whole box: 3 x 1 x 2 positions.
        assert_eq!(line_positions([1, 201, 3], [-1, 201, 2]).len(), 6);
    }

    #[test]
    fn the_shuffle_is_fisher_yates_over_the_given_draws() {
        let mut items = [0, 1, 2];
        let mut draws = [0, 1].into_iter();
        shuffle(&mut items, |_| draws.next().unwrap());
        // i=2: j=0 swaps 2 and 0; i=1: j=1 keeps. Vanilla's Collections.shuffle.
        assert_eq!(items, [2, 1, 0]);
    }

    #[test]
    fn a_weighted_pick_walks_the_weights_in_order() {
        let weights = [5, 2, 1];
        assert_eq!(total_weight(&weights), 8);
        assert_eq!(weighted_index(&weights, 0), Some(0));
        assert_eq!(weighted_index(&weights, 4), Some(0));
        assert_eq!(weighted_index(&weights, 5), Some(1));
        assert_eq!(weighted_index(&weights, 6), Some(1));
        assert_eq!(weighted_index(&weights, 7), Some(2));
        assert_eq!(
            weighted_index(&weights, 8),
            None,
            "a roll past the total picks nothing"
        );
        assert_eq!(weighted_index(&[], 0), None);
    }

    #[test]
    fn the_campsite_floor_follows_upstreams_air_and_stone_rules() {
        assert_eq!(
            floor_action(FloorGround::Air, false),
            FloorAction::PlaceFloor
        );
        assert_eq!(
            floor_action(FloorGround::Air, true),
            FloorAction::PlaceFloor
        );
        assert_eq!(
            floor_action(FloorGround::Deepslate, true),
            FloorAction::ReplaceDeepslate
        );
        assert_eq!(
            floor_action(FloorGround::Deepslate, false),
            FloorAction::Keep
        );
        assert_eq!(
            floor_action(FloorGround::Stone, true),
            FloorAction::ReplaceStone
        );
        assert_eq!(floor_action(FloorGround::Stone, false), FloorAction::Keep);
        assert_eq!(floor_action(FloorGround::Other, true), FloorAction::Keep);
    }

    #[test]
    fn the_four_facings_rotate_clockwise_like_the_map() {
        assert_eq!(Facing::North.clockwise(), Facing::East);
        assert_eq!(Facing::East.clockwise(), Facing::South);
        assert_eq!(Facing::South.clockwise(), Facing::West);
        assert_eq!(Facing::West.clockwise(), Facing::North);
        assert_eq!(Facing::North.counter_clockwise(), Facing::West);
        assert_eq!(Facing::North.opposite(), Facing::South);
        assert_eq!(Facing::South.offset(), [0, 0, 1]);
        assert_eq!(Facing::East.move_from([2, 3, 4], 2), [4, 3, 4]);
        assert_eq!(Facing::from_index(0), Facing::North);
        assert_eq!(Facing::from_index(3), Facing::West);
        assert_eq!(Facing::from_index(4), Facing::North);
        assert_eq!(Facing::West.name(), "west");
    }

    #[test]
    fn a_campsite_chance_roll_is_below_the_declared_chance() {
        assert!(roll_below(0.0, 0.125));
        assert!(roll_below(0.124, 0.125));
        assert!(!roll_below(0.125, 0.125));
        assert!(!roll_below(0.9, 0.125));
        assert!(!roll_below(0.0, 0.0));
        assert!(roll_below(0.99, 1.0));
    }

    #[test]
    fn crystal_heart_adds_max_health() {
        // 26.3 ModItems.java:407-412: `.increasesAttribute(Attributes.MAX_HEALTH,
        // config.healthBonus)`; ItemConfigs.CrystalHeart.healthBonus defaults to
        // 10 (:347), and increasesAttribute is ADD_VALUE
        // (ArtifactProperties.java:95). The same worn-slot path as the other
        // carried attributes: only the off hand counts.
        let worn = worn([Artifact::CrystalHeart]);
        let effects = attribute_effects(&worn, &config());
        let health = effect(&effects, "minecraft:max_health");
        assert!(health.present);
        assert_eq!(health.id, "artifacts:crystal_heart/max_health");
        assert_eq!(health.amount, 10.0);
        assert_eq!(health.operation, Operation::AddValue);

        // Carried in the inventory is not worn: the same heart changes nothing.
        let carried = worn_from_slots([(0, Artifact::CrystalHeart, 1)]);
        let effects = attribute_effects(&carried, &config());
        assert!(!effect(&effects, "minecraft:max_health").present);

        // Its switch and its value are the config's, like every other artifact.
        let off = parse_config("crystal_heart_enabled = false\n");
        assert!(!effect(&attribute_effects(&worn, &off), "minecraft:max_health").present);
        let tuned = parse_config("crystal_heart_health_bonus = 4\n");
        assert_eq!(
            effect(&attribute_effects(&worn, &tuned), "minecraft:max_health").amount,
            4.0
        );
    }

    #[test]
    fn crystal_heart_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:362-365: CrystalHeart.durability is a
        // DurabilityCategory(600) whose damageWhenHurt defaults to 1.
        // ModItems.java:407-412 attaches damageOnHurt(damageWhenHurt), and
        // DamageOnHurt.onLivingDamaged (:36-43) hurts every equipped stack
        // carrying the component on every accepted hit. The port's one worn
        // slot is the off hand, and the hurt that wears the last point breaks
        // the stack (the glue empties the slot, never leaving a spent
        // 600/600 heart).
        assert_eq!(CRYSTAL_HEART_MAX_DAMAGE, 600);
        assert_eq!(CRYSTAL_HEART_DAMAGE_PER_HURT, 1);
        assert_eq!(
            crystal_heart_damage_after_wear(0, CRYSTAL_HEART_DAMAGE_PER_HURT),
            1,
            "one hurt wears one point"
        );
        assert_eq!(crystal_heart_damage_after_wear(2, 1), 3);
        assert_eq!(crystal_heart_damage_after_wear(599, 1), 600);
        assert_eq!(
            crystal_heart_damage_after_wear(599, 5),
            600,
            "saturates at max damage"
        );
        assert!(
            !crystal_heart_breaks_after_wear(598, 1),
            "598 + 1 = 599 still has a point left"
        );
        assert!(
            crystal_heart_breaks_after_wear(599, 1),
            "599 + 1 reaches max damage 600"
        );
    }

    #[test]
    fn power_glove_adds_attack_damage() {
        // 26.3 ModItems.java:468-474: `.increasesAttribute(Attributes.ATTACK_DAMAGE,
        // config.attackDamageBonus)`; ItemConfigs.PowerGlove.attackDamageBonus
        // defaults to 4 (:783-790), and increasesAttribute is ADD_VALUE
        // (ArtifactProperties.java:95). The same worn-slot path as the others.
        let worn = worn([Artifact::PowerGlove]);
        let effects = attribute_effects(&worn, &config());
        let attack = effect(&effects, "minecraft:attack_damage");
        assert!(attack.present);
        assert_eq!(attack.id, "artifacts:power_glove/attack_damage");
        assert_eq!(attack.amount, POWER_GLOVE_ATTACK_DAMAGE_BONUS_DEFAULT);
        assert_eq!(attack.operation, Operation::AddValue);
        assert_eq!(config().power_glove_attack_damage_bonus, 4.0);
        assert!(config().power_glove_enabled);

        // Carried in the inventory is not worn: the same glove changes nothing.
        let carried = worn_from_slots([(0, Artifact::PowerGlove, 1)]);
        let effects = attribute_effects(&carried, &config());
        assert!(!effect(&effects, "minecraft:attack_damage").present);

        // Its switch and its value are the config's, like every other artifact.
        let off = parse_config("power_glove_enabled = false\n");
        assert!(!effect(&attribute_effects(&worn, &off), "minecraft:attack_damage").present);
    }

    #[test]
    fn power_glove_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:783-794: PowerGlove.durability is an
        // AttackBasedDurabilityCategory(1500) (:789); ItemConfigs.java:1358-1372:
        // the one-argument constructor delegates damagePerAttack = 1;
        // ModItems.java:468-474 declares damageOnMeleeAttack(damagePerAttack),
        // which ArtifactProperties.java:176-178 turns into DamageOnAttack(1,
        // true, false, empty), and ArtifactHooks.damageItemsWhenAttacking
        // (:263-272) hurts every equipped stack carrying the component on a
        // melee hit. The port's one worn slot is the off hand, and the hit that
        // wears the last point breaks the stack (the glue empties the slot,
        // never leaving a spent 1500/1500 glove).
        assert_eq!(POWER_GLOVE_MAX_DAMAGE, 1500);
        assert_eq!(POWER_GLOVE_DAMAGE_PER_ATTACK, 1);
        assert_eq!(
            power_glove_damage_after_attack(0, POWER_GLOVE_DAMAGE_PER_ATTACK),
            1,
            "one melee attack wears one point"
        );
        assert_eq!(power_glove_damage_after_attack(2, 1), 3);
        assert_eq!(power_glove_damage_after_attack(1499, 1), 1500);
        assert_eq!(
            power_glove_damage_after_attack(1499, 5),
            1500,
            "saturates at max damage"
        );
        assert!(
            !power_glove_breaks_after_attack(1498, 1),
            "1498 + 1 = 1499 still has a point left"
        );
        assert!(
            power_glove_breaks_after_attack(1499, 1),
            "1499 + 1 reaches max damage 1500"
        );
    }

    #[test]
    fn pocket_piston_adds_attack_knockback() {
        // 26.3 ModItems.java:482-487: `.increasesAttribute(Attributes.ATTACK_KNOCKBACK,
        // config.attackKnockbackBonus)`; ItemConfigs.PocketPiston.attackKnockbackBonus
        // defaults to 0.75 (:770-778), and increasesAttribute is ADD_VALUE
        // (ArtifactProperties.java:95). The same worn-slot path as the others.
        let worn = worn([Artifact::PocketPiston]);
        let effects = attribute_effects(&worn, &config());
        let knockback = effect(&effects, "minecraft:attack_knockback");
        assert!(knockback.present);
        assert_eq!(knockback.id, "artifacts:pocket_piston/attack_knockback");
        assert_eq!(
            knockback.amount,
            POCKET_PISTON_ATTACK_KNOCKBACK_BONUS_DEFAULT
        );
        assert_eq!(knockback.operation, Operation::AddValue);
        assert_eq!(config().pocket_piston_attack_knockback_bonus, 0.75);
        assert!(config().pocket_piston_enabled);

        // Carried in the inventory is not worn: the same piston changes nothing.
        let carried = worn_from_slots([(0, Artifact::PocketPiston, 1)]);
        let effects = attribute_effects(&carried, &config());
        assert!(!effect(&effects, "minecraft:attack_knockback").present);

        // Its switch and its value are the config's, like every other artifact.
        let off = parse_config("pocket_piston_enabled = false\n");
        assert!(
            !effect(
                &attribute_effects(&worn, &off),
                "minecraft:attack_knockback"
            )
            .present
        );
        let tuned = parse_config("pocket_piston_attack_knockback_bonus = 1.5\n");
        assert_eq!(
            effect(
                &attribute_effects(&worn, &tuned),
                "minecraft:attack_knockback"
            )
            .amount,
            1.5
        );
    }

    #[test]
    fn steadfast_spikes_adds_knockback_resistance() {
        // 26.3 ModItems.java:622-627: `.increasesAttribute(Attributes.KNOCKBACK_RESISTANCE,
        // config.knockbackResistance)`; ItemConfigs.SteadfastSpikes.knockbackResistance
        // defaults to 1.0 (:963-977), and increasesAttribute is ADD_VALUE
        // (ArtifactProperties.java:95). The same worn-slot path as the others.
        // Its second attribute, ModAttributes.SLIP_RESISTANCE, is the mod's own:
        // the pin registers no mod attributes, so it is not carried.
        let worn = worn([Artifact::SteadfastSpikes]);
        let effects = attribute_effects(&worn, &config());
        let resistance = effect(&effects, "minecraft:knockback_resistance");
        assert!(resistance.present);
        assert_eq!(
            resistance.id,
            "artifacts:steadfast_spikes/knockback_resistance"
        );
        assert_eq!(
            resistance.amount,
            STEADFAST_SPIKES_KNOCKBACK_RESISTANCE_DEFAULT
        );
        assert_eq!(resistance.operation, Operation::AddValue);
        assert_eq!(config().steadfast_spikes_knockback_resistance, 1.0);
        assert!(config().steadfast_spikes_enabled);

        // Carried in the inventory is not worn: the same spikes change nothing.
        let carried = worn_from_slots([(0, Artifact::SteadfastSpikes, 1)]);
        let effects = attribute_effects(&carried, &config());
        assert!(!effect(&effects, "minecraft:knockback_resistance").present);

        // Its switch and its value are the config's, like every other artifact.
        let off = parse_config("steadfast_spikes_enabled = false\n");
        assert!(
            !effect(
                &attribute_effects(&worn, &off),
                "minecraft:knockback_resistance"
            )
            .present
        );
        let tuned = parse_config("steadfast_spikes_knockback_resistance = 0.5\n");
        assert_eq!(
            effect(
                &attribute_effects(&worn, &tuned),
                "minecraft:knockback_resistance"
            )
            .amount,
            0.5
        );
    }

    #[test]
    fn digging_claws_adds_block_break_speed() {
        // 26.3 ModItems.java:452-460: `.modifiesAttributeBase(Attributes.BLOCK_BREAK_SPEED,
        // config.blockBreakSpeedBonus)`; ItemConfigs.DiggingClaws.blockBreakSpeedBonus
        // defaults to 0.30 (:369-404), and modifiesAttributeBase is ADD_MULTIPLIED_BASE
        // (ArtifactProperties.java:99-101). The same worn-slot path as the others.
        let worn = worn([Artifact::DiggingClaws]);
        let effects = attribute_effects(&worn, &config());
        let speed = effect(&effects, "minecraft:block_break_speed");
        assert!(speed.present);
        assert_eq!(speed.id, "artifacts:digging_claws/block_break_speed");
        assert_eq!(speed.amount, DIGGING_CLAWS_BLOCK_BREAK_SPEED_BONUS_DEFAULT);
        assert_eq!(speed.operation, Operation::AddMultipliedBase);
        assert_eq!(config().digging_claws_block_break_speed_bonus, 0.30);
        assert!(config().digging_claws_enabled);

        // Carried in the inventory is not worn: the same claws change nothing.
        let carried = worn_from_slots([(0, Artifact::DiggingClaws, 1)]);
        let effects = attribute_effects(&carried, &config());
        assert!(!effect(&effects, "minecraft:block_break_speed").present);

        // Its switch and its value are the config's, like every other artifact.
        let off = parse_config("digging_claws_enabled = false\n");
        assert!(
            !effect(
                &attribute_effects(&worn, &off),
                "minecraft:block_break_speed"
            )
            .present
        );
        let tuned = parse_config("digging_claws_block_break_speed_bonus = 0.5\n");
        assert_eq!(
            effect(
                &attribute_effects(&worn, &tuned),
                "minecraft:block_break_speed"
            )
            .amount,
            0.5
        );
    }

    #[test]
    fn cloud_in_a_bottle_adds_safe_fall_distance() {
        // 26.3 ModItems.java:350-362: `.increasesAttribute(Attributes.SAFE_FALL_DISTANCE,
        // config.safeFallDistanceBonus)`; ItemConfigs.CloudInABottle.safeFallDistanceBonus
        // defaults to 3 (:277-279), and increasesAttribute is ADD_VALUE
        // (ArtifactProperties.java:95-97). The same worn-slot path as the others.
        // Its double-jump component (DOUBLE_JUMP: motion writes, durability) is a
        // separate behaviour and is not carried.
        let worn = worn([Artifact::CloudInABottle]);
        let effects = attribute_effects(&worn, &config());
        // The attribute is shared with the Bunny Hoppers' +10, so the lookup is
        // by modifier id, not by attribute name.
        fn cloud(effects: &[AttributeEffect]) -> &AttributeEffect {
            effects
                .iter()
                .find(|effect| effect.id == "artifacts:cloud_in_a_bottle/safe_fall_distance")
                .unwrap_or_else(|| panic!("no cloud safe-fall effect"))
        }
        let safe = cloud(&effects);
        assert!(safe.present);
        assert_eq!(safe.attribute, "minecraft:safe_fall_distance");
        assert_eq!(
            safe.amount,
            CLOUD_IN_A_BOTTLE_SAFE_FALL_DISTANCE_BONUS_DEFAULT
        );
        assert_eq!(safe.operation, Operation::AddValue);
        assert_eq!(config().cloud_in_a_bottle_safe_fall_distance_bonus, 3.0);
        assert!(config().cloud_in_a_bottle_enabled);

        // Carried in the inventory is not worn: the same bottle changes nothing.
        let carried = worn_from_slots([(0, Artifact::CloudInABottle, 1)]);
        let effects = attribute_effects(&carried, &config());
        assert!(!cloud(&effects).present);

        // Its switch and its value are the config's, like every other artifact.
        let off = parse_config("cloud_in_a_bottle_enabled = false\n");
        assert!(!cloud(&attribute_effects(&worn, &off)).present);
        let tuned = parse_config("cloud_in_a_bottle_safe_fall_distance_bonus = 5.5\n");
        assert_eq!(cloud(&attribute_effects(&worn, &tuned)).amount, 5.5);
    }

    #[test]
    fn charm_of_shrinking_scales_the_wearer() {
        // 26.3 ModItems.java:340-348: `.modifiesAttributeTotal(Attributes.SCALE,
        // config.scaleModifier)`; ItemConfigs.CharmOfShrinking.scaleModifier defaults
        // to -0.50 (:194-208), and modifiesAttributeTotal is ADD_MULTIPLIED_TOTAL
        // (ArtifactProperties.java:103-104): base 1 becomes 0.5. The same worn-slot
        // path as the others. Its toggle key and durability are not carried.
        let worn = worn([Artifact::CharmOfShrinking]);
        let effects = attribute_effects(&worn, &config());
        let scale = effect(&effects, "minecraft:scale");
        assert!(scale.present);
        assert_eq!(scale.id, "artifacts:charm_of_shrinking/scale");
        assert_eq!(scale.amount, CHARM_OF_SHRINKING_SCALE_MODIFIER_DEFAULT);
        assert_eq!(scale.operation, Operation::AddMultipliedTotal);
        assert_eq!(
            Operation::AddMultipliedTotal.as_str(),
            "add_multiplied_total"
        );
        assert_eq!(config().charm_of_shrinking_scale_modifier, -0.50);
        assert!(config().charm_of_shrinking_enabled);

        // Carried in the inventory is not worn: the same charm changes nothing.
        let carried = worn_from_slots([(0, Artifact::CharmOfShrinking, 1)]);
        let effects = attribute_effects(&carried, &config());
        assert!(!effect(&effects, "minecraft:scale").present);

        // Its switch and its value are the config's, like every other artifact.
        let off = parse_config("charm_of_shrinking_enabled = false\n");
        assert!(!effect(&attribute_effects(&worn, &off), "minecraft:scale").present);
        let tuned = parse_config("charm_of_shrinking_scale_modifier = -0.25\n");
        assert_eq!(
            effect(&attribute_effects(&worn, &tuned), "minecraft:scale").amount,
            -0.25
        );
    }

    #[test]
    fn charm_of_sinking_adds_oxygen_bonus() {
        // 26.3 ModItems.java:321-338: `.addAttributeModifier(Attributes.OXYGEN_BONUS,
        // config.oxygenBonus, AttributeModifier.Operation.ADD_VALUE, config.enabled,
        // true)`; ItemConfigs.CharmOfSinking.oxygenBonus defaults to 1.5 (:222-224).
        // The attribute's base is 0.0 at the pin, so worn is 1.5. The same worn-slot
        // path as the others. Its sinking, underwater fall immunity, toggle key and
        // durability are not carried.
        let worn = worn([Artifact::CharmOfSinking]);
        let effects = attribute_effects(&worn, &config());
        let oxygen = effect(&effects, "minecraft:oxygen_bonus");
        assert!(oxygen.present);
        assert_eq!(oxygen.id, "artifacts:charm_of_sinking/oxygen_bonus");
        assert_eq!(oxygen.amount, CHARM_OF_SINKING_OXYGEN_BONUS_DEFAULT);
        assert_eq!(oxygen.operation, Operation::AddValue);
        assert_eq!(config().charm_of_sinking_oxygen_bonus, 1.5);
        assert!(config().charm_of_sinking_enabled);

        // Carried in the inventory is not worn: the same charm changes nothing.
        let carried = worn_from_slots([(0, Artifact::CharmOfSinking, 1)]);
        let effects = attribute_effects(&carried, &config());
        assert!(!effect(&effects, "minecraft:oxygen_bonus").present);

        // Its switch and its value are the config's, like every other artifact.
        let off = parse_config("charm_of_sinking_enabled = false\n");
        assert!(!effect(&attribute_effects(&worn, &off), "minecraft:oxygen_bonus").present);
        let tuned = parse_config("charm_of_sinking_oxygen_bonus = 2.5\n");
        assert_eq!(
            effect(&attribute_effects(&worn, &tuned), "minecraft:oxygen_bonus").amount,
            2.5
        );
    }

    #[test]
    fn night_vision_goggles_grant_night_vision() {
        // 26.3 ModItems.java:178-185: `.mobEffect(MobEffects.NIGHT_VISION,
        // Value.of(1), Value.of(10), () -> EntityCondition.ALWAYS)`;
        // MobEffectProvider: level 1 -> amplifier 0, duration 10 s ->
        // getDuration = 10 * 20 + 19 = 219 ticks, particles off
        // (EquipmentMobEffect's codec(false)) and icon on
        // (ArtifactProperties.mobEffect passes showIcon true). The same
        // worn-slot path as the attribute artifacts: only the off hand counts.
        assert_eq!(NIGHT_VISION_GOGGLES_EFFECT_ID, "minecraft:night_vision");
        assert_eq!(NIGHT_VISION_GOGGLES_DURATION_TICKS, 219);
        assert_eq!(NIGHT_VISION_GOGGLES_AMPLIFIER, 0);
        let worn = worn([Artifact::NightVisionGoggles]);
        assert!(grants_night_vision(&worn, &config()));
        let mut off = config();
        off.night_vision_goggles_enabled = false;
        assert!(!grants_night_vision(&worn, &off));
        let carried = worn_from_slots([(0, Artifact::NightVisionGoggles, 1)]);
        assert!(!grants_night_vision(&carried, &config()));

        // The unequip rule removes only the instance this artifact applied:
        // upstream matches amplifier, particles, icon and a short remainder
        // (EquipmentMobEffect.Ticker.onUnequip).
        assert!(owns_night_vision_effect(
            0,
            false,
            true,
            NIGHT_VISION_GOGGLES_DURATION_TICKS
        ));
        assert!(owns_night_vision_effect(
            0,
            false,
            true,
            NIGHT_VISION_GOGGLES_OWNED_MAX_REMAINING_TICKS
        ));
        assert!(
            !owns_night_vision_effect(0, false, true, -1),
            "an infinite effect is not removed"
        );
        assert!(
            !owns_night_vision_effect(
                0,
                false,
                true,
                NIGHT_VISION_GOGGLES_OWNED_MAX_REMAINING_TICKS + 1
            ),
            "a longer effect is not removed"
        );
        assert!(
            !owns_night_vision_effect(1, false, true, 219),
            "a stronger effect is not removed"
        );
        assert!(
            !owns_night_vision_effect(0, true, true, 219),
            "a visible (potion) effect is not removed"
        );
        assert!(
            !owns_night_vision_effect(0, false, false, 219),
            "a hidden-icon effect is not removed"
        );
    }

    #[test]
    fn scarf_of_invisibility_grants_invisibility() {
        // 26.3 ModItems.java:224-231: `.mobEffect(MobEffects.INVISIBILITY,
        // Value.of(1), Value.of(10), () -> config.enabled.get() ?
        // EntityCondition.ALWAYS : EntityCondition.NEVER)`;
        // MobEffectProvider: level 1 -> amplifier 0, duration 10 s ->
        // getDuration = 10 * 20 + 19 = 219 ticks, particles off
        // (EquipmentMobEffect's codec(false)) and icon on
        // (ArtifactProperties.mobEffect passes showIcon true). The same
        // worn-slot path as the night vision goggles: only the off hand counts.
        assert_eq!(SCARF_OF_INVISIBILITY_EFFECT_ID, "minecraft:invisibility");
        assert_eq!(SCARF_OF_INVISIBILITY_DURATION_TICKS, 219);
        assert_eq!(SCARF_OF_INVISIBILITY_AMPLIFIER, 0);
        let worn = worn([Artifact::ScarfOfInvisibility]);
        assert!(grants_invisibility(&worn, &config()));
        let mut off = config();
        off.scarf_of_invisibility_enabled = false;
        assert!(!grants_invisibility(&worn, &off));
        let carried = worn_from_slots([(0, Artifact::ScarfOfInvisibility, 1)]);
        assert!(!grants_invisibility(&carried, &config()));

        // The unequip rule removes only the instance this artifact applied:
        // upstream matches amplifier, particles, icon and a short remainder
        // (EquipmentMobEffect.Ticker.onUnequip).
        assert!(owns_invisibility_effect(
            0,
            false,
            true,
            SCARF_OF_INVISIBILITY_DURATION_TICKS
        ));
        assert!(owns_invisibility_effect(
            0,
            false,
            true,
            SCARF_OF_INVISIBILITY_OWNED_MAX_REMAINING_TICKS
        ));
        assert!(
            !owns_invisibility_effect(0, false, true, -1),
            "an infinite effect is not removed"
        );
        assert!(
            !owns_invisibility_effect(
                0,
                false,
                true,
                SCARF_OF_INVISIBILITY_OWNED_MAX_REMAINING_TICKS + 1
            ),
            "a longer effect is not removed"
        );
        assert!(
            !owns_invisibility_effect(1, false, true, 219),
            "a stronger effect is not removed"
        );
        assert!(
            !owns_invisibility_effect(0, true, true, 219),
            "a visible (potion) effect is not removed"
        );
        assert!(
            !owns_invisibility_effect(0, false, false, 219),
            "a hidden-icon effect is not removed"
        );
    }

    #[test]
    fn snorkel_grants_water_breathing_only_while_air_replenishes() {
        // 26.3 ModItems.java:165-176: `.mobEffect(MobEffects.WATER_BREATHING,
        // Value.of(1), config.waterBreathingDuration,
        // () -> config.isInfinite.get() ? EntityCondition.ALWAYS
        //     : EntityCondition.REPLENISHING_AIR)`; ItemConfigs.java:905-930
        // has isInfinite false and waterBreathingDuration 30 s by default.
        // MobEffectProvider: level 1 -> amplifier 0, 30 s ->
        // getDuration = 30 * 20 + 19 = 619 ticks, particles off
        // (EquipmentMobEffect's codec(false)) and icon on
        // (ArtifactProperties.mobEffect passes showIcon true).
        // REPLENISHING_AIR is upstream's canBreathe: without its Origins
        // compat, "not under water". The same worn-slot path as the other
        // artifacts: only the off hand counts.
        assert_eq!(SNORKEL_EFFECT_ID, "minecraft:water_breathing");
        assert_eq!(SNORKEL_AMPLIFIER, 0);
        assert_eq!(snorkel_duration_ticks(30), 619);
        let worn = worn([Artifact::Snorkel]);
        assert!(snorkel_active(&worn, &config()));
        assert!(grants_water_breathing(&worn, &config(), false));
        assert!(
            !grants_water_breathing(&worn, &config(), true),
            "under water the effect is not refreshed (REPLENISHING_AIR is false)"
        );
        let mut infinite = config();
        infinite.snorkel_is_infinite = true;
        assert!(
            grants_water_breathing(&worn, &infinite, true),
            "isInfinite refreshes under water too"
        );
        let mut off = config();
        off.snorkel_enabled = false;
        assert!(!snorkel_active(&worn, &off));
        assert!(!grants_water_breathing(&worn, &off, false));
        let carried = worn_from_slots([(0, Artifact::Snorkel, 1)]);
        assert!(!grants_water_breathing(&carried, &config(), false));

        // The unequip rule removes only the instance this artifact applied:
        // upstream matches amplifier, particles, icon and a short remainder
        // (EquipmentMobEffect.Ticker.onUnequip), the remainder converted a
        // second time from the configured duration.
        let max = snorkel_owned_max_remaining_ticks(&config());
        assert_eq!(max, 619 * 20 + 19);
        assert!(owns_water_breathing_effect(&config(), 0, false, true, 619));
        assert!(owns_water_breathing_effect(&config(), 0, false, true, max));
        assert!(
            !owns_water_breathing_effect(&config(), 0, false, true, -1),
            "an infinite effect is not removed"
        );
        assert!(
            !owns_water_breathing_effect(&config(), 0, false, true, max + 1),
            "a longer effect is not removed"
        );
        assert!(
            !owns_water_breathing_effect(&config(), 1, false, true, 619),
            "a stronger effect is not removed"
        );
        assert!(
            !owns_water_breathing_effect(&config(), 0, true, true, 619),
            "a visible (potion) effect is not removed"
        );
        assert!(
            !owns_water_breathing_effect(&config(), 0, false, false, 619),
            "a hidden-icon effect is not removed"
        );
    }

    #[test]
    fn antidote_vessel_caps_cancellable_effect_durations() {
        // 26.3 ModItems.java:384-392: `.component(ModDataComponents.CURE_EFFECTS,
        // new CureEffects(config.enabled, config.maxEffectDuration,
        // config.durability.damagePerActivation))`; ItemConfigs.java:111-127:
        // enabled true, maxEffectDuration 5 s (ValueTypes.DURATION), the inner
        // TriggerBasedDurabilityCategory(100). CureEffects.Ticker.wornTick caps
        // every active effect in #artifacts:antidote_vessel_cancellable whose
        // duration is over maxEffectDuration*20 (and finite): remove it, then
        // re-add at the cap with the same amplifier and flags. The tag is the
        // jar's data/artifacts/tags/mob_effect/antidote_vessel_cancellable.json
        // (nine vanilla effects), carried as this list because the pin has no
        // effect-tag read.
        assert_eq!(ANTIDOTE_VESSEL_CANCELLABLE.len(), 9);
        assert!(ANTIDOTE_VESSEL_CANCELLABLE.contains(&"minecraft:slowness"));
        assert!(!ANTIDOTE_VESSEL_CANCELLABLE.contains(&"minecraft:resistance"));
        assert_eq!(ANTIDOTE_VESSEL_MAX_EFFECT_DURATION_DEFAULT, 5);
        // A 10 s slowness (200 ticks) is capped to 5 s (100 ticks).
        assert_eq!(
            capped_effect_duration("minecraft:slowness", 200, 5),
            Some(100)
        );
        assert_eq!(
            capped_effect_duration("minecraft:slowness", 101, 5),
            Some(100)
        );
        // endsWithin: exactly at the cap is left alone (and so is a shorter one).
        assert_eq!(capped_effect_duration("minecraft:slowness", 100, 5), None);
        assert_eq!(capped_effect_duration("minecraft:slowness", 40, 5), None);
        // An infinite effect (duration -1) is never touched.
        assert_eq!(capped_effect_duration("minecraft:slowness", -1, 5), None);
        // An effect outside the tag is left alone (resistance is not negative).
        assert_eq!(capped_effect_duration("minecraft:resistance", 200, 5), None);
        // maxEffectDuration 0 removes instead of re-adding.
        assert_eq!(
            capped_effect_duration("minecraft:slowness", 200, 0),
            Some(0)
        );
        // Worn and enabled only, on the same off-hand worn slot as every artifact.
        let worn = worn([Artifact::AntidoteVessel]);
        assert!(antidote_active(&worn, &config()));
        let mut off = config();
        off.antidote_vessel_enabled = false;
        assert!(!antidote_active(&worn, &off));
        let carried = worn_from_slots([(0, Artifact::AntidoteVessel, 1)]);
        assert!(!antidote_active(&carried, &config()));
    }

    #[test]
    fn obsidian_skull_fire_resistance_matches_upstream() {
        // 26.3 ModItems.java:363-382: the skull carries a PostDamageEffect of
        // FIRE_RESISTANCE (level 1) for fireResistanceDuration, filtered by
        // DamageTypeTags.IS_FIRE, plus a damageOnHurt/cooldownOnHurt on the
        // same tag; ItemConfigs.java:703-713: duration default 30 s,
        // cooldown 60 s, TriggerBasedDurabilityCategory(60).
        // MobEffectProvider.getDuration is duration*20+19, getAmplifier is
        // level-1; PostDamageCooldown adds cooldown*20 item ticks.
        assert_eq!(
            FIRE_DAMAGE_TYPES,
            [
                "minecraft:in_fire",
                "minecraft:campfire",
                "minecraft:on_fire",
                "minecraft:lava",
                "minecraft:hot_floor",
                "minecraft:sulfur_cube_hot",
                "minecraft:unattributed_fireball",
                "minecraft:fireball",
            ],
            "the 26.3 #minecraft:is_fire tag, in its file order"
        );
        for fire in FIRE_DAMAGE_TYPES {
            assert!(is_fire(fire), "{fire}");
        }
        for other in [
            "minecraft:fall",
            "minecraft:magic",
            "minecraft:lightning_bolt",
            "minecraft:generic",
            "on_fire",
            "",
        ] {
            assert!(!is_fire(other), "{other}");
        }
        assert_eq!(OBSIDIAN_SKULL_EFFECT_ID, "minecraft:fire_resistance");
        assert_eq!(OBSIDIAN_SKULL_AMPLIFIER, 0, "upstream level 1");
        assert_eq!(fire_resistance_duration_ticks(30), 619);
        assert_eq!(hurt_cooldown_ticks(60), 1200);
        // Worn and enabled only, on the same off-hand worn slot as every
        // artifact; a carried skull grants nothing.
        let worn = worn([Artifact::ObsidianSkull]);
        assert!(obsidian_skull_active(&worn, &config()));
        assert!(!obsidian_skull_active(&Loadout::new(), &config()));
        let mut off = config();
        off.obsidian_skull_enabled = false;
        assert!(!obsidian_skull_active(&worn, &off));
        let carried = worn_from_slots([(0, Artifact::ObsidianSkull, 1)]);
        assert!(!obsidian_skull_active(&carried, &config()));
    }

    #[test]
    fn obsidian_skull_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:701: ObsidianSkull.durability is a
        // TriggerBasedDurabilityCategory(60), and its one-argument
        // constructor delegates damagePerActivation = 1 (:1346-1348).
        // ModItems.java:367 attaches damageOnHurt(damagePerActivation,
        // IS_FIRE), and DamageOnHurt.onLivingDamaged (:36-43) hurts every
        // equipped stack carrying the component when the wearer is hurt by
        // the tag. The port's one worn slot is the off hand, and the
        // activation that wears the last point breaks the stack (the glue
        // empties the slot, never leaving a spent 60/60 skull).
        assert_eq!(OBSIDIAN_SKULL_MAX_DAMAGE, 60);
        assert_eq!(OBSIDIAN_SKULL_DAMAGE_PER_ACTIVATION, 1);
        assert_eq!(
            obsidian_skull_damage_after_wear(0, OBSIDIAN_SKULL_DAMAGE_PER_ACTIVATION),
            1,
            "one activation wears one point"
        );
        assert_eq!(obsidian_skull_damage_after_wear(2, 1), 3);
        assert_eq!(obsidian_skull_damage_after_wear(59, 1), 60);
        assert_eq!(
            obsidian_skull_damage_after_wear(59, 5),
            60,
            "saturates at max damage"
        );
        assert!(
            !obsidian_skull_breaks_after_wear(58, 1),
            "58 + 1 = 59 still has a point left"
        );
        assert!(
            obsidian_skull_breaks_after_wear(59, 1),
            "59 + 1 reaches max damage 60"
        );
    }

    #[test]
    fn panic_necklace_speed_matches_upstream() {
        // 26.3 ModItems.java:253-266: the necklace carries a PostDamageEffect
        // of SPEED (speedLevel, speedDuration, particles and icon shown) with
        // no damage-type filter, plus damageOnHurt/cooldownOnHurt.
        // ItemConfigs.java:725-744: speedLevel default 1
        // (ValueTypes.MOB_EFFECT_LEVEL 0..=256), speedDuration default 8 s
        // (DURATION 0..=60*60*20), cooldown 2 s (defineCooldown),
        // TriggerBasedDurabilityCategory(500). MobEffectProvider.getDuration
        // is duration*20+19 and getAmplifier is level-1; PostDamageCooldown
        // adds cooldown*20 item ticks.
        assert_eq!(PANIC_NECKLACE_EFFECT_ID, "minecraft:speed");
        assert_eq!(PANIC_NECKLACE_SPEED_LEVEL_DEFAULT, 1);
        assert_eq!(panic_necklace_speed_amplifier(1), 0, "upstream level 1");
        assert_eq!(panic_necklace_speed_amplifier(2), 1);
        assert_eq!(panic_necklace_speed_duration_ticks(8), 179);
        assert_eq!(panic_necklace_hurt_cooldown_ticks(2), 40);
        // Worn and enabled only, on the same off-hand worn slot as every
        // artifact; a carried necklace grants nothing.
        let worn = worn([Artifact::PanicNecklace]);
        assert!(panic_necklace_active(&worn, &config()));
        assert!(panic_necklace_grants_speed(&worn, &config()));
        assert!(!panic_necklace_active(&Loadout::new(), &config()));
        let carried = worn_from_slots([(0, Artifact::PanicNecklace, 1)]);
        assert!(!panic_necklace_active(&carried, &config()));
        let mut off = config();
        off.panic_necklace_enabled = false;
        assert!(!panic_necklace_active(&worn, &off));
        // MobEffectProvider.canApply: a zero level or a zero duration is never
        // applied, even though the necklace stays worn (the cooldown still is).
        let mut no_level = config();
        no_level.panic_necklace_speed_level = 0;
        assert!(panic_necklace_active(&worn, &no_level));
        assert!(!panic_necklace_grants_speed(&worn, &no_level));
        let mut no_duration = config();
        no_duration.panic_necklace_speed_duration = 0;
        assert!(!panic_necklace_grants_speed(&worn, &no_duration));
    }

    #[test]
    fn panic_necklace_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:739: PanicNecklace.durability is a
        // TriggerBasedDurabilityCategory(500), and its one-argument
        // constructor delegates damagePerActivation = 1 (:1346-1348).
        // ModItems.java:253-266 attaches damageOnHurt(damagePerActivation),
        // and DamageOnHurt.onLivingDamaged (:36-43) hurts every equipped
        // stack carrying the component on every accepted hit. The port's one
        // worn slot is the off hand, and the activation that wears the last
        // point breaks the stack (the glue empties the slot, never leaving a
        // spent 500/500 necklace).
        assert_eq!(PANIC_NECKLACE_MAX_DAMAGE, 500);
        assert_eq!(PANIC_NECKLACE_DAMAGE_PER_ACTIVATION, 1);
        assert_eq!(
            panic_necklace_damage_after_wear(0, PANIC_NECKLACE_DAMAGE_PER_ACTIVATION),
            1,
            "one activation wears one point"
        );
        assert_eq!(panic_necklace_damage_after_wear(2, 1), 3);
        assert_eq!(panic_necklace_damage_after_wear(499, 1), 500);
        assert_eq!(
            panic_necklace_damage_after_wear(499, 5),
            500,
            "saturates at max damage"
        );
        assert!(
            !panic_necklace_breaks_after_wear(498, 1),
            "498 + 1 = 499 still has a point left"
        );
        assert!(
            panic_necklace_breaks_after_wear(499, 1),
            "499 + 1 reaches max damage 500"
        );
    }

    #[test]
    fn vampiric_glove_defaults_match_upstream() {
        // 26.3 ItemConfigs.java:1118-1137: absorptionRatio 0.20
        // (NON_NEGATIVE_DOUBLE), absorptionChance 1.0 (FRACTION),
        // maxHealingPerHit 6 (NON_NEGATIVE_INT), plus a
        // TriggerBasedDurabilityCategory(120).
        let c = config();
        assert!(c.vampiric_glove_enabled);
        assert_eq!(c.vampiric_glove_absorption_ratio, 0.20);
        assert_eq!(c.vampiric_glove_absorption_chance, 1.0);
        assert_eq!(c.vampiric_glove_max_healing_per_hit, 6);
    }

    #[test]
    fn vampiric_glove_heals_the_ratio_of_damage_dealt_capped() {
        // ArtifactHooks.absorbDamage (26.3 :247-260) computes
        // damageDealt = min(amount, entity.getHealth()) and
        // damageAbsorbed = min(maxHealingPerHit, absorptionRatio * damageDealt).
        assert_eq!(damage_dealt(8.0, 10.0), 8.0);
        assert_eq!(
            damage_dealt(8.0, 2.0),
            2.0,
            "a hit clamps to the victim's remaining health"
        );
        assert_eq!(damage_dealt(0.0, 10.0), 0.0);
        assert_eq!(damage_dealt(2.0, 10.0), 2.0);
        assert_eq!(healing_for(8.0, 0.20, 6), 1.6);
        assert_eq!(
            healing_for(40.0, 0.20, 6),
            6.0,
            "the per-hit cap is maxHealingPerHit"
        );
        assert_eq!(healing_for(2.0, 0.20, 6), 0.4);
        assert_eq!(healing_for(8.0, 0.20, 0), 0.0, "a zero cap heals nothing");
        assert_eq!(healing_for(8.0, 0.0, 6), 0.0, "a zero ratio heals nothing");
    }

    #[test]
    fn vampiric_glove_rolls_against_the_chance() {
        // ArtifactHooks.absorbDamage rolls
        // `absorptionChance > entity.getRandom().nextDouble()`.
        assert!(absorption_fires(0.0, 1.0));
        assert!(absorption_fires(0.999, 1.0));
        assert!(!absorption_fires(0.0, 0.0), "a zero chance never absorbs");
        assert!(absorption_fires(0.499, 0.5));
        assert!(
            !absorption_fires(0.5, 0.5),
            "the roll must be strictly under the chance"
        );
    }

    #[test]
    fn vampiric_glove_absorbs_only_a_melee_attack() {
        // DamageSourceHelper.isMeleeAttack: source.isDirect() &&
        // source.is(ModTags.IS_MELEE). 26.3's artifacts:is_melee is
        // mob_attack, mob_attack_no_aggro, spear, #minecraft:is_player_attack
        // (player_attack, spear, mace_smash) and #minecraft:mace_smash.
        assert!(is_melee_attack("minecraft:player_attack", 7, 7));
        assert!(is_melee_attack("minecraft:mob_attack", 7, 7));
        assert!(is_melee_attack("minecraft:mace_smash", 7, 7));
        assert!(
            !is_melee_attack("minecraft:player_attack", 9, 7),
            "a projectile's direct entity is not the attacker"
        );
        assert!(
            !is_melee_attack("minecraft:magic", 7, 7),
            "a non-melee damage type"
        );
        assert!(
            !is_melee_attack("minecraft:player_attack", 7, 0),
            "no attacker"
        );
        // Worn and enabled only, on the same off-hand worn slot as every
        // artifact; a carried glove grants nothing.
        let worn = worn([Artifact::VampiricGlove]);
        assert!(vampiric_glove_active(&worn, &config()));
        assert!(!vampiric_glove_active(&Loadout::new(), &config()));
        let carried = worn_from_slots([(0, Artifact::VampiricGlove, 1)]);
        assert!(!vampiric_glove_active(&carried, &config()));
        let mut off = config();
        off.vampiric_glove_enabled = false;
        assert!(!vampiric_glove_active(&worn, &off));
    }

    #[test]
    fn vampiric_glove_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:1132: VampiricGlove.durability is a
        // TriggerBasedDurabilityCategory(120), and its one-argument
        // constructor delegates damagePerActivation = 1 (:1349-1351).
        // ModItems.java:489-501 puts that value in the DamageAbsorption
        // component, and ArtifactHooks.absorbDamage (:245-260) heals the
        // wearer and then hurts the absorbing equipped stack
        // (slot.hurtAndBreak, :257) on every successful absorption. The
        // port's one worn slot is the off hand, and the absorption that wears
        // the last point breaks the stack (the glue empties the slot, never
        // leaving a spent 120/120 glove).
        assert_eq!(VAMPIRIC_GLOVE_MAX_DAMAGE, 120);
        assert_eq!(VAMPIRIC_GLOVE_DAMAGE_PER_ACTIVATION, 1);
        assert_eq!(
            vampiric_glove_damage_after_wear(0, VAMPIRIC_GLOVE_DAMAGE_PER_ACTIVATION),
            1,
            "one absorption wears one point"
        );
        assert_eq!(vampiric_glove_damage_after_wear(2, 1), 3);
        assert_eq!(vampiric_glove_damage_after_wear(119, 1), 120);
        assert_eq!(
            vampiric_glove_damage_after_wear(119, 5),
            120,
            "saturates at max damage"
        );
        assert!(
            !vampiric_glove_breaks_after_wear(118, 1),
            "118 + 1 = 119 still has a point left"
        );
        assert!(
            vampiric_glove_breaks_after_wear(119, 1),
            "119 + 1 reaches max damage 120"
        );
    }

    #[test]
    fn vampiric_glove_tooltip_matches_upstream_lang() {
        // DamageAbsorption.addToTooltip: `constant` at a chance of exactly 1,
        // else `chance` with the rounded percentage; nothing for a cosmetic
        // ability.
        assert_eq!(
            tooltip_lines(Artifact::VampiricGlove.item_id(), &config()),
            vec!["Causes the wearer's melee attacks to absorb health".to_string()]
        );
        let mut half = config();
        half.vampiric_glove_absorption_chance = 0.5;
        assert_eq!(
            tooltip_lines(Artifact::VampiricGlove.item_id(), &half),
            vec!["The wearer's melee attacks have a 50% chance to absorb health".to_string()]
        );
        let mut off = config();
        off.vampiric_glove_enabled = false;
        assert!(tooltip_lines(Artifact::VampiricGlove.item_id(), &off).is_empty());
        let mut cosmetic = config();
        cosmetic.vampiric_glove_absorption_ratio = 0.0;
        assert!(tooltip_lines(Artifact::VampiricGlove.item_id(), &cosmetic).is_empty());
    }

    #[test]
    fn vampiric_glove_config_parses_and_clamps() {
        let c = parse_config(
            "vampiric_glove_enabled = false\n\
             vampiric_glove_absorption_ratio = -3\n\
             vampiric_glove_absorption_chance = 5\n\
             vampiric_glove_max_healing_per_hit = -2\n",
        );
        assert!(!c.vampiric_glove_enabled);
        assert_eq!(c.vampiric_glove_absorption_ratio, 0.0);
        assert_eq!(c.vampiric_glove_absorption_chance, 1.0);
        assert_eq!(c.vampiric_glove_max_healing_per_hit, 0);
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
    }

    #[test]
    fn flame_pendant_fire_matches_upstream() {
        // 26.3 ModItems.java:294-306: the pendant carries RetaliationEffects
        // with a FireEffect; ItemConfigs.java:517-545: strikeChance 0.40
        // (FRACTION 0..=1), fireDuration 10 s (DURATION 0..=72000),
        // grantFireResistance true, cooldown 2 s, TriggerBasedDurabilityCategory(120).
        // FireEffect.applyEffect: only when the attacker is not fire immune,
        // is attackable and the duration is positive; the wearer then gets
        // FIRE_RESISTANCE (amplifier 0, ambient false, visible false, icon
        // true) for fireDuration*20 ticks and the attacker is ignited for the
        // same seconds. RetaliationEffect.onLivingHurt rolls
        // `random.nextDouble() < strikeChance` and only then cools down.
        assert_eq!(FLAME_PENDANT_EFFECT_ID, "minecraft:fire_resistance");
        assert_eq!(FLAME_PENDANT_AMPLIFIER, 0);
        assert_eq!(FLAME_PENDANT_STRIKE_CHANCE_DEFAULT, 0.40);
        assert_eq!(FLAME_PENDANT_FIRE_DURATION_DEFAULT, 10);
        assert_eq!(FLAME_PENDANT_COOLDOWN_DEFAULT, 2);
        assert_eq!(flame_pendant_fire_ticks(10), 200);
        assert_eq!(flame_pendant_fire_ticks(0), 0);
        assert_eq!(flame_pendant_cooldown_ticks(2), 40);
        assert!(flame_pendant_ignites(0.0, 1.0, false, true, 10));
        assert!(flame_pendant_ignites(0.39, 0.40, false, true, 10));
        assert!(
            !flame_pendant_ignites(0.40, 0.40, false, true, 10),
            "the roll must be strictly under the chance"
        );
        assert!(
            !flame_pendant_ignites(0.0, 1.0, true, true, 10),
            "a fire-immune attacker is never ignited"
        );
        assert!(
            !flame_pendant_ignites(0.0, 1.0, false, false, 10),
            "a non-attackable attacker is never ignited"
        );
        assert!(
            !flame_pendant_ignites(0.0, 1.0, false, true, 0),
            "a zero duration never applies"
        );
        // Worn and enabled only, on the same off-hand worn slot as every
        // artifact; a carried pendant grants nothing.
        let worn = worn([Artifact::FlamePendant]);
        assert!(flame_pendant_active(&worn, &config()));
        assert!(!flame_pendant_active(&Loadout::new(), &config()));
        let carried = worn_from_slots([(0, Artifact::FlamePendant, 1)]);
        assert!(!flame_pendant_active(&carried, &config()));
        let mut off = config();
        off.flame_pendant_enabled = false;
        assert!(!flame_pendant_active(&worn, &off));
    }

    #[test]
    fn flame_pendant_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:517-545: FlamePendant.durability is a
        // TriggerBasedDurabilityCategory(120) (:535), and its one-argument
        // constructor delegates damagePerActivation = 1 (the nested
        // TriggerBasedDurabilityCategory); activationParams() (:541-543)
        // passes it into the RetaliationEffects, and
        // RetaliationEffect.onLivingHurt (:30-40) calls addCooldown then
        // hurtAndBreak(itemDamage) only after applyEffect succeeded. The
        // port's one worn slot is the off hand, and the activation that wears
        // the last point breaks the stack (the glue empties the slot, never
        // leaving a spent 120/120 pendant).
        assert_eq!(FLAME_PENDANT_MAX_DAMAGE, 120);
        assert_eq!(FLAME_PENDANT_DAMAGE_PER_ACTIVATION, 1);
        assert_eq!(
            flame_pendant_damage_after_wear(0, FLAME_PENDANT_DAMAGE_PER_ACTIVATION),
            1,
            "one activation wears one point"
        );
        assert_eq!(flame_pendant_damage_after_wear(2, 1), 3);
        assert_eq!(flame_pendant_damage_after_wear(119, 1), 120);
        assert_eq!(
            flame_pendant_damage_after_wear(119, 5),
            120,
            "saturates at max damage"
        );
        assert!(
            !flame_pendant_breaks_after_wear(118, 1),
            "118 + 1 = 119 still has a point left"
        );
        assert!(
            flame_pendant_breaks_after_wear(119, 1),
            "119 + 1 reaches max damage 120"
        );
    }

    #[test]
    fn flame_pendant_tooltip_matches_upstream_lang() {
        // FireEffect.addToTooltip: RetaliationEffect adds `fire.constant` at a
        // chance of exactly 1, else `fire.chance` with the rounded
        // percentage; `fire.fire_resistance` follows when the resistance is
        // granted.
        assert_eq!(
            tooltip_lines(Artifact::FlamePendant.item_id(), &config()),
            vec![
                "Has a 40% chance to light attackers on fire".to_string(),
                "Grants fire resistance after lighting an attacker on fire".to_string(),
            ]
        );
        let mut certain = config();
        certain.flame_pendant_strike_chance = 1.0;
        assert_eq!(
            tooltip_lines(Artifact::FlamePendant.item_id(), &certain),
            vec![
                "Attacking entities are lit on fire".to_string(),
                "Grants fire resistance after lighting an attacker on fire".to_string(),
            ]
        );
        let mut no_resistance = config();
        no_resistance.flame_pendant_grant_fire_resistance = false;
        assert_eq!(
            tooltip_lines(Artifact::FlamePendant.item_id(), &no_resistance),
            vec!["Has a 40% chance to light attackers on fire".to_string()]
        );
        let mut off = config();
        off.flame_pendant_enabled = false;
        assert!(tooltip_lines(Artifact::FlamePendant.item_id(), &off).is_empty());
    }

    #[test]
    fn flame_pendant_config_parses_and_clamps() {
        let c = parse_config(
            "flame_pendant_enabled = false\n\
             flame_pendant_strike_chance = 5\n\
             flame_pendant_fire_duration = -3\n\
             flame_pendant_grant_fire_resistance = false\n\
             flame_pendant_cooldown = 999999\n",
        );
        assert!(!c.flame_pendant_enabled);
        assert_eq!(c.flame_pendant_strike_chance, 1.0);
        assert_eq!(c.flame_pendant_fire_duration, 0);
        assert!(!c.flame_pendant_grant_fire_resistance);
        assert_eq!(c.flame_pendant_cooldown, FLAME_PENDANT_DURATION_MAX);
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
        assert!(generates_as_loot(
            "items.flame_pendant.generateAsLoot",
            &config()
        ));
        let mut off = config();
        off.flame_pendant_enabled = false;
        assert!(!generates_as_loot(
            "items.flame_pendant.generateAsLoot",
            &off
        ));
    }

    #[test]
    fn pickaxe_heater_smelting_matches_upstream() {
        // 26.3 ModItems.java:531-537: the heater carries AUTO_SMELT with
        // `config.enabled`; ItemConfigs.java:746-768: `enabled` default true,
        // durability 256, 1 damage per ore mined. ArtifactHooks.applySmeltOresAbility:
        // a raw-material drop of a mined ore is replaced by its smelting
        // result, copied with the result's count times the drop's.
        assert_eq!(Artifact::PickaxeHeater.index(), 19);
        assert_eq!(
            Artifact::PickaxeHeater.item_id(),
            "artifacts:pickaxe_heater"
        );
        assert_eq!(Artifact::ALL.len(), 31);
        assert_eq!(
            smelted_drop("minecraft:raw_iron"),
            Some(("minecraft:iron_ingot", 1))
        );
        assert_eq!(
            smelted_drop("minecraft:raw_gold"),
            Some(("minecraft:gold_ingot", 1))
        );
        assert_eq!(
            smelted_drop("minecraft:raw_copper"),
            Some(("minecraft:copper_ingot", 1))
        );
        assert_eq!(smelted_drop("minecraft:iron_ingot"), None);
        assert_eq!(smelted_drop("minecraft:cobblestone"), None);
        assert_eq!(auto_smelted_count(1, 3), 3);
        assert_eq!(auto_smelted_count(2, 3), 6);
        assert_eq!(auto_smelted_count(u32::MAX, 2), u32::MAX);
        // Worn and enabled only, on the same off-hand worn slot as every
        // artifact; a carried heater smelts nothing.
        let worn = worn([Artifact::PickaxeHeater]);
        assert!(pickaxe_heater_active(&worn, &config()));
        assert!(!pickaxe_heater_active(&Loadout::new(), &config()));
        let carried = worn_from_slots([(0, Artifact::PickaxeHeater, 1)]);
        assert!(!pickaxe_heater_active(&carried, &config()));
        let mut off = config();
        off.pickaxe_heater_enabled = false;
        assert!(!pickaxe_heater_active(&worn, &off));
    }

    #[test]
    fn pickaxe_heater_tooltip_matches_upstream_lang() {
        // `artifacts.tooltip.ability.auto_smelt` (the AUTO_SMELT component's
        // description): "Automatically smelts mined ores".
        assert_eq!(
            tooltip_lines(Artifact::PickaxeHeater.item_id(), &config()),
            vec!["Automatically smelts mined ores".to_string()]
        );
        let mut off = config();
        off.pickaxe_heater_enabled = false;
        assert!(tooltip_lines(Artifact::PickaxeHeater.item_id(), &off).is_empty());
    }

    #[test]
    fn pickaxe_heater_config_parses_and_round_trips() {
        let c = parse_config("pickaxe_heater_enabled = false\n");
        assert!(!c.pickaxe_heater_enabled);
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
        assert!(generates_as_loot(
            "items.pickaxe_heater.generateAsLoot",
            &config()
        ));
        let mut off = config();
        off.pickaxe_heater_enabled = false;
        assert!(!generates_as_loot(
            "items.pickaxe_heater.generateAsLoot",
            &off
        ));
    }

    #[test]
    fn rooted_boots_replenishes_hunger_matches_upstream() {
        // 26.3 ReplenishHungerOnGrass.Ticker.wornTick: while worn and enabled,
        // on the ground, needing food, every max(1, duration) * 20 ticks and
        // standing on a block in #artifacts:rooted_boots_grass, the player eats
        // one food point: FoodData.eat(1, 0.5F) adds 1 food and 1 saturation,
        // both capped (saturation at the new food level).
        assert_eq!(Artifact::RootedBoots.index(), 20);
        assert_eq!(Artifact::RootedBoots.item_id(), "artifacts:rooted_boots");
        assert_eq!(Artifact::ALL.len(), 31);
        assert_eq!(ROOTED_BOOTS_GRASS_TAG, "artifacts:rooted_boots_grass");
        assert_eq!(rooted_boots_interval_ticks(10), 200);
        assert_eq!(rooted_boots_interval_ticks(1), 20);
        assert_eq!(rooted_boots_interval_ticks(0), 20); // Math.max(1, duration)
        assert!(rooted_boots_ticks_on_interval(200, 10));
        assert!(!rooted_boots_ticks_on_interval(199, 10));
        assert!(rooted_boots_ticks_on_interval(40, 1));
        // The whole wornTick condition: every part must hold.
        assert!(rooted_boots_replenishes(true, true, true, true, 200, 10));
        assert!(!rooted_boots_replenishes(false, true, true, true, 200, 10));
        assert!(!rooted_boots_replenishes(true, false, true, true, 200, 10));
        assert!(!rooted_boots_replenishes(true, true, false, true, 200, 10));
        assert!(!rooted_boots_replenishes(true, true, true, false, 200, 10));
        assert!(!rooted_boots_replenishes(true, true, true, true, 199, 10));
        assert_eq!(after_rooted_boots_eat(10, 0.0), (11, 1.0));
        assert_eq!(after_rooted_boots_eat(19, 0.0), (20, 1.0));
        assert_eq!(after_rooted_boots_eat(20, 5.0), (20, 6.0));
        assert_eq!(after_rooted_boots_eat(10, 10.5), (11, 11.0));
        // Worn and enabled only, on the same off-hand worn slot as every
        // artifact; a carried pair of boots replenishes nothing.
        let worn = worn([Artifact::RootedBoots]);
        assert!(rooted_boots_active(&worn, &config()));
        assert!(!rooted_boots_active(&Loadout::new(), &config()));
        let carried = worn_from_slots([(0, Artifact::RootedBoots, 1)]);
        assert!(!rooted_boots_active(&carried, &config()));
        let mut off = config();
        off.rooted_boots_enabled = false;
        assert!(!rooted_boots_active(&worn, &off));
        // The tooltip line (`artifacts.tooltip.ability.replenish_hunger_on_grass`:
        // "Slowly replenishes hunger while walking on grass").
        assert_eq!(
            tooltip_lines(Artifact::RootedBoots.item_id(), &config()),
            vec!["Slowly replenishes hunger while walking on grass".to_string()]
        );
        assert!(tooltip_lines(Artifact::RootedBoots.item_id(), &off).is_empty());
        // The config parses, clamps and round-trips.
        let c = parse_config(
            "rooted_boots_enabled = false\n\
             rooted_boots_hunger_replenishing_duration = 99999999\n",
        );
        assert!(!c.rooted_boots_enabled);
        assert_eq!(
            c.rooted_boots_hunger_replenishing_duration,
            ROOTED_BOOTS_HUNGER_REPLENISHING_DURATION_MAX
        );
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
        assert!(generates_as_loot(
            "items.rooted_boots.generateAsLoot",
            &config()
        ));
        assert!(!generates_as_loot(
            "items.rooted_boots.generateAsLoot",
            &off
        ));
    }

    #[test]
    fn rooted_boots_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:796-825: RootedBoots.durability is a
        // DurabilityCategory(20 * 20 = 400) whose damagePerFoodPoint defaults to 1.
        // ModItems.java:636-649 attaches that value to ReplenishHungerOnGrass;
        // ReplenishHungerOnGrass.Ticker.wornTick calls slot.hurtAndBreak(itemDamage)
        // after each FoodData.eat(1, 0.5F) replenish. The port's one worn slot is
        // the off hand; the replenish that wears the last point breaks the stack
        // (the glue empties the slot, never leaving a spent 400/400 pair).
        assert_eq!(ROOTED_BOOTS_MAX_DAMAGE, 400);
        assert_eq!(ROOTED_BOOTS_DAMAGE_PER_FOOD_POINT, 1);
        assert_eq!(
            rooted_boots_damage_after_wear(0, ROOTED_BOOTS_DAMAGE_PER_FOOD_POINT),
            1,
            "one replenished food point wears one point"
        );
        assert_eq!(rooted_boots_damage_after_wear(5, 1), 6);
        assert_eq!(rooted_boots_damage_after_wear(399, 1), 400);
        assert_eq!(
            rooted_boots_damage_after_wear(399, 3),
            400,
            "saturates at max damage"
        );
        assert!(
            !rooted_boots_breaks_after_wear(398, 1),
            "398 + 1 = 399 still has a point left"
        );
        assert!(
            rooted_boots_breaks_after_wear(399, 1),
            "399 + 1 reaches max damage 400"
        );
        assert!(rooted_boots_breaks_after_wear(400, 1));
    }

    #[test]
    fn superstitious_hat_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:1020-1031, 1374-1386: SuperstitiousHat.durability
        // is a KillBasedDurabilityCategory(300) whose damagePerKill defaults to 1.
        // ModItems.java:193-199 attaches damageOnKill(1), which is a
        // DamageOnAttack(1, false, true, empty): every equipped stack carrying it
        // takes one point on the killing blow, and breaks at 300. The port's one
        // worn slot is the off hand; the glue empties that slot at the break point.
        assert_eq!(SUPERSTITIOUS_HAT_MAX_DAMAGE, 300);
        assert_eq!(SUPERSTITIOUS_HAT_DAMAGE_PER_KILL, 1);
        assert_eq!(
            superstitious_hat_damage_after_wear(0, SUPERSTITIOUS_HAT_DAMAGE_PER_KILL),
            1,
            "one kill wears one point"
        );
        assert_eq!(superstitious_hat_damage_after_wear(5, 1), 6);
        assert_eq!(superstitious_hat_damage_after_wear(299, 1), 300);
        assert_eq!(
            superstitious_hat_damage_after_wear(299, 3),
            300,
            "saturates at max damage"
        );
        assert!(
            !superstitious_hat_breaks_after_wear(298, 1),
            "298 + 1 = 299 still has a point left"
        );
        assert!(
            superstitious_hat_breaks_after_wear(299, 1),
            "299 + 1 reaches max damage 300"
        );
        assert!(superstitious_hat_breaks_after_wear(300, 1));
    }

    #[test]
    fn chorus_totem_protects_a_fatal_hit() {
        // 26.3 ModItems.java:423-437: the Chorus Totem's delayed DEATH_PROTECTION
        // component carries [ClearAllStatusEffects, TeleportRandomly(32),
        // Heal(healthRestored)]; ItemConfigs.ChorusTotem gates it on `enabled`
        // (true) with `healthRestored` 9. The LivingEntityMixin replaces
        // checkTotemDeathProtection for an equipped totem unless the killing
        // damage is in #minecraft:bypasses_invulnerability: health 1, then the
        // effects, and the totem is consumed.
        assert_eq!(Artifact::ChorusTotem.index(), 21);
        assert_eq!(Artifact::ChorusTotem.item_id(), "artifacts:chorus_totem");
        assert_eq!(Artifact::ALL.len(), 31);
        assert_eq!(CHORUS_TOTEM_HEALTH_RESTORED_DEFAULT, 9);
        // #minecraft:bypasses_invulnerability at 26.3 (the prepared root's
        // damage-tags.json: out_of_world, generic_kill).
        assert!(bypasses_invulnerability("minecraft:out_of_world"));
        assert!(bypasses_invulnerability("minecraft:generic_kill"));
        assert!(!bypasses_invulnerability("minecraft:magic"));
        assert!(!bypasses_invulnerability("minecraft:fall"));
        // Worn, enabled and an ordinary killing blow: the totem saves.
        assert!(chorus_totem_protects(true, true, "minecraft:magic"));
        // Carried, disabled or a bypassing source: it does not.
        assert!(!chorus_totem_protects(true, false, "minecraft:magic"));
        assert!(!chorus_totem_protects(false, true, "minecraft:magic"));
        assert!(!chorus_totem_protects(true, true, "minecraft:out_of_world"));
        assert!(!chorus_totem_protects(true, true, "minecraft:generic_kill"));
        // setHealth(1) then HealConsumeEffect(healthRestored).
        assert_eq!(after_chorus_totem(9), 10.0);
        assert_eq!(after_chorus_totem(0), 1.0);
        // TeleportRandomly(32): each attempt offsets by (roll - 0.5) * 32.
        assert_eq!(CHORUS_TOTEM_TELEPORT_DIAMETER, 32.0);
        assert_eq!(CHORUS_TOTEM_TELEPORT_ATTEMPTS, 16);
        assert_eq!(
            teleport_target([10.0, 64.0, -3.0], [0.5, 0.5, 0.5]),
            [10.0, 64.0, -3.0]
        );
        assert_eq!(
            teleport_target([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
            [16.0, 16.0, 16.0]
        );
        assert_eq!(
            teleport_target([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
            [-16.0, -16.0, -16.0]
        );
        // The worn slot rule is the same off hand as every artifact.
        let worn = worn([Artifact::ChorusTotem]);
        assert!(chorus_totem_active(&worn, &config()));
        assert!(!chorus_totem_active(&Loadout::new(), &config()));
        let carried = worn_from_slots([(0, Artifact::ChorusTotem, 1)]);
        assert!(!chorus_totem_active(&carried, &config()));
        let mut off = config();
        off.chorus_totem_enabled = false;
        assert!(!chorus_totem_active(&worn, &off));
        // The tooltip line (`artifacts.tooltip.ability.equipable_totem.teleport`:
        // "A fatal hit teleports you somewhere else instead").
        assert_eq!(
            tooltip_lines(Artifact::ChorusTotem.item_id(), &config()),
            vec!["A fatal hit teleports you somewhere else instead".to_string()]
        );
        assert!(tooltip_lines(Artifact::ChorusTotem.item_id(), &off).is_empty());
        // The config parses, clamps and round-trips.
        let c = parse_config(
            "chorus_totem_enabled = false\n\
             chorus_totem_health_restored = -5\n",
        );
        assert!(!c.chorus_totem_enabled);
        assert_eq!(
            c.chorus_totem_health_restored,
            CHORUS_TOTEM_HEALTH_RESTORED_MIN
        );
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
        assert!(generates_as_loot(
            "items.chorus_totem.generateAsLoot",
            &config()
        ));
        assert!(!generates_as_loot(
            "items.chorus_totem.generateAsLoot",
            &off
        ));
    }

    #[test]
    fn strider_shoes_block_hot_floor_damage() {
        // 26.3 ModItems.java:650-663: the DAMAGE_IMMUNITY component is
        // DamageImmunity(config.cancelHotFloorDamage, DamageTypeTags.BURN_FROM_STEPPING,
        // EntityCondition.ALWAYS) and LivingEntityMixin.isInvulnerableTo returns true for it, so
        // the hit is refused entirely. ItemConfigs.StriderShoes gates it on `enabled` (true) and
        // `cancelHotFloorDamage` (true).
        assert_eq!(Artifact::StriderShoes.index(), 22);
        assert_eq!(Artifact::StriderShoes.item_id(), "artifacts:strider_shoes");
        assert_eq!(Artifact::ALL.len(), 31);
        // #minecraft:burn_from_stepping at 26.3 (the prepared root's
        // data/minecraft/tags/damage_type/burn_from_stepping.json: campfire, hot_floor,
        // sulfur_cube_hot).
        assert!(is_hot_floor("minecraft:campfire"));
        assert!(is_hot_floor("minecraft:hot_floor"));
        assert!(is_hot_floor("minecraft:sulfur_cube_hot"));
        assert!(!is_hot_floor("minecraft:magic"));
        assert!(!is_hot_floor("minecraft:on_fire"));
        assert!(!is_hot_floor("minecraft:fall"));
        // Worn, enabled and a tag hit: cancelled. Any other damage: not.
        let worn = worn([Artifact::StriderShoes]);
        assert!(strider_shoes_active(&worn, &config()));
        assert!(blocks_damage(
            &worn,
            "minecraft:player",
            "minecraft:hot_floor",
            &config()
        ));
        assert!(!blocks_damage(
            &worn,
            "minecraft:player",
            "minecraft:magic",
            &config()
        ));
        // Carried, disabled or the cancel switch off: it does not.
        assert!(!strider_shoes_active(&Loadout::new(), &config()));
        let carried = worn_from_slots([(0, Artifact::StriderShoes, 1)]);
        assert!(!strider_shoes_active(&carried, &config()));
        assert!(!blocks_damage(
            &carried,
            "minecraft:player",
            "minecraft:hot_floor",
            &config()
        ));
        let mut off = config();
        off.strider_shoes_enabled = false;
        assert!(!blocks_damage(
            &worn,
            "minecraft:player",
            "minecraft:hot_floor",
            &off
        ));
        let mut no_cancel = config();
        no_cancel.strider_shoes_cancel_hot_floor_damage = false;
        assert!(!blocks_damage(
            &worn,
            "minecraft:player",
            "minecraft:hot_floor",
            &no_cancel
        ));
        // The tooltip line (`artifacts.tooltip.ability.damage_immunity.burn_from_stepping`:
        // "Grants protection against hot floor damage").
        assert_eq!(
            tooltip_lines(Artifact::StriderShoes.item_id(), &config()),
            vec!["Grants protection against hot floor damage".to_string()]
        );
        assert!(tooltip_lines(Artifact::StriderShoes.item_id(), &off).is_empty());
        // The config parses and round-trips.
        let c = parse_config(
            "strider_shoes_enabled = false\n\
             strider_shoes_cancel_hot_floor_damage = false\n",
        );
        assert!(!c.strider_shoes_enabled);
        assert!(!c.strider_shoes_cancel_hot_floor_damage);
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
        assert!(generates_as_loot(
            "items.strider_shoes.generateAsLoot",
            &config()
        ));
        assert!(!generates_as_loot(
            "items.strider_shoes.generateAsLoot",
            &off
        ));
    }

    #[test]
    fn fire_gauntlet_ignites_attacked_entities() {
        // 26.3 ModItems.java:476-481 + ArtifactHooks.onAttackBurningLivingHurt:
        // the gauntlet adds fireDuration (8 s) to the attacker's own
        // ATTACK_BURNING_DURATION attribute (declared 0..60), and a melee hurt
        // ignites a non-fire-immune victim for (int) that many seconds. The pin
        // cannot register a mod attribute, so the port applies the duration
        // directly on the worn attack.
        assert_eq!(Artifact::FireGauntlet.index(), 23);
        assert_eq!(Artifact::FireGauntlet.item_id(), "artifacts:fire_gauntlet");
        assert_eq!(Artifact::ALL.len(), 31);
        assert_eq!(
            Artifact::from_item("artifacts:fire_gauntlet"),
            Some(Artifact::FireGauntlet)
        );
        assert_eq!(FIRE_GAUNTLET_FIRE_DURATION_DEFAULT, 8.0);
        // 8 s at 20 ticks per second; the cast truncates like upstream's (int).
        assert_eq!(fire_gauntlet_fire_ticks(8.0), 160);
        assert_eq!(fire_gauntlet_fire_ticks(8.99), 179);
        assert_eq!(fire_gauntlet_fire_ticks(0.0), 0);
        let worn = worn([Artifact::FireGauntlet]);
        assert!(fire_gauntlet_active(&worn, &config()));
        // Carried is not worn, and the switch gates it.
        let carried = worn_from_slots([(0, Artifact::FireGauntlet, 1)]);
        assert!(!fire_gauntlet_active(&carried, &config()));
        let mut off = config();
        off.fire_gauntlet_enabled = false;
        assert!(!fire_gauntlet_active(&worn, &off));
        // Ignites only an active, non-immune target for a positive duration.
        assert!(fire_gauntlet_ignites(true, false, 8.0));
        assert!(!fire_gauntlet_ignites(true, true, 8.0));
        assert!(!fire_gauntlet_ignites(false, false, 8.0));
        assert!(!fire_gauntlet_ignites(true, false, 0.0));
        // The tooltip line (`artifacts.tooltip.ability.attack_burning`:
        // "Causes the wearer's melee attacks to deal fire damage").
        assert_eq!(
            tooltip_lines(Artifact::FireGauntlet.item_id(), &config()),
            vec!["Causes the wearer's melee attacks to deal fire damage".to_string()]
        );
        assert!(tooltip_lines(Artifact::FireGauntlet.item_id(), &off).is_empty());
        // The config parses, clamps and round-trips.
        let c = parse_config(
            "fire_gauntlet_enabled = false\n\
             fire_gauntlet_fire_duration = 999\n",
        );
        assert!(!c.fire_gauntlet_enabled);
        assert_eq!(
            c.fire_gauntlet_fire_duration,
            FIRE_GAUNTLET_FIRE_DURATION_MAX
        );
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
        assert!(generates_as_loot(
            "items.fire_gauntlet.generateAsLoot",
            &config()
        ));
        assert!(!generates_as_loot(
            "items.fire_gauntlet.generateAsLoot",
            &off
        ));
    }

    #[test]
    fn fire_gauntlet_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:504-515: FireGauntlet.durability is an
        // AttackBasedDurabilityCategory(1500); ItemConfigs.java:1358-1372: the
        // one-argument constructor delegates damagePerAttack = 1;
        // ModItems.java:475-481 damageOnMeleeAttack(damagePerAttack), and
        // ArtifactHooks.damageItemsWhenAttacking (:263-272) hurts every equipped
        // stack carrying the component on a melee hit - whether or not the
        // victim ignites (a fire-immune target still costs one point). The
        // port's one worn slot is the off hand, and the hit that wears the last
        // point breaks the stack (the glue empties the slot, never leaving a
        // spent 1500/1500 gauntlet).
        assert_eq!(FIRE_GAUNTLET_MAX_DAMAGE, 1500);
        assert_eq!(FIRE_GAUNTLET_DAMAGE_PER_ATTACK, 1);
        assert_eq!(
            fire_gauntlet_damage_after_attack(0, FIRE_GAUNTLET_DAMAGE_PER_ATTACK),
            1,
            "one melee attack wears one point"
        );
        assert_eq!(fire_gauntlet_damage_after_attack(2, 1), 3);
        assert_eq!(fire_gauntlet_damage_after_attack(1499, 1), 1500);
        assert_eq!(
            fire_gauntlet_damage_after_attack(1499, 5),
            1500,
            "saturates at max damage"
        );
        assert!(
            !fire_gauntlet_breaks_after_attack(1498, 1),
            "1498 + 1 = 1499 still has a point left"
        );
        assert!(
            fire_gauntlet_breaks_after_attack(1499, 1),
            "1499 + 1 reaches max damage 1500"
        );
    }

    #[test]
    fn thorn_pendant_retaliation_matches_upstream() {
        // 26.3 ModItems.java:308-320: the pendant carries RetaliationEffects
        // with a ThornsEffect; ItemConfigs.java:1033-1056: strikeChance 0.50
        // (FRACTION 0..=1), minDamage 2 / maxDamage 6 (NON_NEGATIVE_INT),
        // cooldown 2 s, TriggerBasedDurabilityCategory(150).
        // RetaliationEffect.onLivingHurt rolls `random.nextDouble() <
        // strikeChance`; ThornsEffect.applyEffect requires an attackable
        // attacker, clamps minDamage down to maxDamage, draws
        // `min + random.nextInt(max - min + 1)` and hurts the attacker only
        // for a positive draw.
        assert_eq!(Artifact::ThornPendant.index(), 24);
        assert_eq!(Artifact::ThornPendant.item_id(), "artifacts:thorn_pendant");
        assert_eq!(Artifact::ALL.len(), 31);
        assert_eq!(
            Artifact::from_item("artifacts:thorn_pendant"),
            Some(Artifact::ThornPendant)
        );
        assert_eq!(THORN_PENDANT_STRIKE_CHANCE_DEFAULT, 0.50);
        assert_eq!(THORN_PENDANT_MIN_DAMAGE_DEFAULT, 2);
        assert_eq!(THORN_PENDANT_MAX_DAMAGE_DEFAULT, 6);
        assert_eq!(THORN_PENDANT_COOLDOWN_DEFAULT, 2);
        // The draw is `min + nextInt(max - min + 1)`: every bound reachable,
        // the clamped default max, and a min above max lowered to max.
        assert_eq!(thorn_pendant_damage(2, 6, 0), 2);
        assert_eq!(thorn_pendant_damage(2, 6, 4), 6);
        assert_eq!(
            thorn_pendant_damage(2, 6, 5),
            6,
            "a roll past the span clamps"
        );
        assert_eq!(
            thorn_pendant_damage(6, 2, 0),
            2,
            "min above max becomes max"
        );
        assert_eq!(thorn_pendant_damage(4, 4, 0), 4, "min == max is one value");
        // The chance roll is strict; the attacker must be attackable and the
        // drawn damage positive.
        assert!(thorn_pendant_strikes(0.0, 1.0, true));
        assert!(!thorn_pendant_strikes(0.50, 0.50, true));
        assert!(!thorn_pendant_strikes(0.0, 1.0, false));
        assert!(thorn_pendant_activates(0.0, 1.0, true, 4));
        assert!(thorn_pendant_activates(0.49, 0.50, true, 4));
        assert!(!thorn_pendant_activates(0.50, 0.50, true, 4));
        assert!(!thorn_pendant_activates(0.0, 1.0, false, 4));
        assert!(!thorn_pendant_activates(0.0, 1.0, true, 0));
        // Worn and enabled only, on the off-hand worn slot as every artifact.
        let worn = worn([Artifact::ThornPendant]);
        assert!(thorn_pendant_active(&worn, &config()));
        assert!(!thorn_pendant_active(&Loadout::new(), &config()));
        let carried = worn_from_slots([(0, Artifact::ThornPendant, 1)]);
        assert!(!thorn_pendant_active(&carried, &config()));
        let mut off = config();
        off.thorn_pendant_enabled = false;
        assert!(!thorn_pendant_active(&worn, &off));
        // Tooltip: `thorns.chance` with the rounded percentage, the
        // `thorns.constant` line at exactly 1, nothing for a cosmetic ability.
        assert_eq!(
            tooltip_lines(Artifact::ThornPendant.item_id(), &config()),
            vec!["Has a 50% chance to damage attackers".to_string()]
        );
        let mut certain = config();
        certain.thorn_pendant_strike_chance = 1.0;
        assert_eq!(
            tooltip_lines(Artifact::ThornPendant.item_id(), &certain),
            vec!["Attacking entities are damaged as well".to_string()]
        );
        let mut cosmetic = config();
        cosmetic.thorn_pendant_max_damage = 0;
        assert!(tooltip_lines(Artifact::ThornPendant.item_id(), &cosmetic).is_empty());
        assert!(tooltip_lines(Artifact::ThornPendant.item_id(), &off).is_empty());
        // The config parses, clamps and round-trips.
        let c = parse_config(
            "thorn_pendant_enabled = false\n\
             thorn_pendant_strike_chance = 5\n\
             thorn_pendant_min_damage = -3\n\
             thorn_pendant_max_damage = 99999\n\
             thorn_pendant_cooldown = 999999\n",
        );
        assert!(!c.thorn_pendant_enabled);
        assert_eq!(
            c.thorn_pendant_strike_chance,
            THORN_PENDANT_STRIKE_CHANCE_MAX
        );
        assert_eq!(c.thorn_pendant_min_damage, THORN_PENDANT_DAMAGE_MIN);
        assert_eq!(c.thorn_pendant_max_damage, THORN_PENDANT_DAMAGE_MAX);
        assert_eq!(c.thorn_pendant_cooldown, THORN_PENDANT_COOLDOWN_MAX);
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
        assert!(generates_as_loot(
            "items.thorn_pendant.generateAsLoot",
            &config()
        ));
        assert!(!generates_as_loot(
            "items.thorn_pendant.generateAsLoot",
            &off
        ));
        // Upstream's cooldown is `cooldown * 20` ticks, the shared rule.
        assert_eq!(hurt_cooldown_ticks(THORN_PENDANT_COOLDOWN_DEFAULT), 40);
    }

    #[test]
    fn thorn_pendant_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:1033-1056: ThornPendant.durability is a
        // TriggerBasedDurabilityCategory(150), and its one-argument
        // constructor delegates damagePerActivation = 1
        // (ItemConfigs.java's nested TriggerBasedDurabilityCategory);
        // ModItems.java:308-320 passes durability.damagePerActivation into
        // the RetaliationEffects activation params, and
        // RetaliationEffect.onLivingHurt (:30-40) calls addCooldown then
        // hurtAndBreak(itemDamage) only after applyEffect succeeded. The
        // port's one worn slot is the off hand, and the activation that wears
        // the last point breaks the stack (the glue empties the slot, never
        // leaving a spent 150/150 pendant).
        assert_eq!(THORN_PENDANT_MAX_DAMAGE, 150);
        assert_eq!(THORN_PENDANT_DAMAGE_PER_ACTIVATION, 1);
        assert_eq!(
            thorn_pendant_damage_after_wear(0, THORN_PENDANT_DAMAGE_PER_ACTIVATION),
            1,
            "one retaliation wears one point"
        );
        assert_eq!(thorn_pendant_damage_after_wear(2, 1), 3);
        assert_eq!(thorn_pendant_damage_after_wear(149, 1), 150);
        assert_eq!(
            thorn_pendant_damage_after_wear(149, 5),
            150,
            "saturates at max damage"
        );
        assert!(
            !thorn_pendant_breaks_after_wear(148, 1),
            "148 + 1 = 149 still has a point left"
        );
        assert!(
            thorn_pendant_breaks_after_wear(149, 1),
            "149 + 1 reaches max damage 150"
        );
    }

    #[test]
    fn withered_bracelet_withers_attacked_entities() {
        // 26.3 ModItems.java:538-554: the bracelet carries ATTACK_EFFECTS with
        // an AttackEffect(MobEffectProvider(WITHER, witherLevel,
        // witherDuration), witherChance, cooldown); ItemConfigs.java:1201-1226:
        // chance 0.3 (FRACTION 0..=1), duration 8 s (DURATION), level 2
        // (MOB_EFFECT_LEVEL 0..=256), cooldown 2 s,
        // TriggerBasedDurabilityCategory(450). AttackEffect.onLivingHurt rolls
        // `chance > random.nextDouble()` and adds the provider's effect.
        assert_eq!(Artifact::WitheredBracelet.index(), 25);
        assert_eq!(
            Artifact::WitheredBracelet.item_id(),
            "artifacts:withered_bracelet"
        );
        assert_eq!(Artifact::ALL.len(), 31);
        assert_eq!(
            Artifact::from_item("artifacts:withered_bracelet"),
            Some(Artifact::WitheredBracelet)
        );
        assert_eq!(
            Artifact::from_name("withered_bracelet"),
            Some(Artifact::WitheredBracelet)
        );
        assert_eq!(WITHERED_BRACELET_EFFECT_ID, "minecraft:wither");
        assert_eq!(WITHERED_BRACELET_WITHER_CHANCE_DEFAULT, 0.3);
        assert_eq!(WITHERED_BRACELET_WITHER_DURATION_DEFAULT, 8);
        assert_eq!(WITHERED_BRACELET_WITHER_LEVEL_DEFAULT, 2);
        assert_eq!(WITHERED_BRACELET_COOLDOWN_DEFAULT, 2);
        // MobEffectProvider: duration * 20 + 19, the amplifier one less than
        // the configured level.
        assert_eq!(withered_bracelet_wither_ticks(8), 179);
        assert_eq!(withered_bracelet_wither_ticks(0), 19);
        assert_eq!(withered_bracelet_amplifier(2), 1);
        assert_eq!(withered_bracelet_amplifier(1), 0);
        // Worn and enabled only, on the off-hand worn slot as every artifact.
        let worn = worn([Artifact::WitheredBracelet]);
        assert!(withered_bracelet_active(&worn, &config()));
        let carried = worn_from_slots([(0, Artifact::WitheredBracelet, 1)]);
        assert!(!withered_bracelet_active(&carried, &config()));
        let mut off = config();
        off.withered_bracelet_enabled = false;
        assert!(!withered_bracelet_active(&worn, &off));
        // The chance roll is strict, and a cosmetic provider never applies.
        assert!(withered_bracelet_strikes(0.0, 0.3, 2, 8));
        assert!(withered_bracelet_strikes(0.29, 0.3, 2, 8));
        assert!(!withered_bracelet_strikes(0.3, 0.3, 2, 8));
        assert!(!withered_bracelet_strikes(0.0, 0.0, 2, 8));
        assert!(!withered_bracelet_strikes(0.0, 0.3, 0, 8));
        assert!(!withered_bracelet_strikes(0.0, 0.3, 2, 0));
        // Tooltip (`attack_effects.wither.{chance,constant}`): the rounded
        // percentage, the constant line at exactly 1, nothing when cosmetic.
        assert_eq!(
            tooltip_lines(Artifact::WitheredBracelet.item_id(), &config()),
            vec!["Melee attacks have a chance to inflict a wither effect".to_string()]
        );
        let mut certain = config();
        certain.withered_bracelet_wither_chance = 1.0;
        assert_eq!(
            tooltip_lines(Artifact::WitheredBracelet.item_id(), &certain),
            vec!["Causes the wearer's melee attacks to inflict a wither effect".to_string()]
        );
        let mut cosmetic = config();
        cosmetic.withered_bracelet_wither_chance = 0.0;
        assert!(tooltip_lines(Artifact::WitheredBracelet.item_id(), &cosmetic).is_empty());
        assert!(tooltip_lines(Artifact::WitheredBracelet.item_id(), &off).is_empty());
        // The config parses, clamps and round-trips.
        let c = parse_config(
            "withered_bracelet_enabled = false\n\
             withered_bracelet_wither_chance = 5\n\
             withered_bracelet_wither_duration = 999999\n\
             withered_bracelet_wither_level = 99999\n\
             withered_bracelet_cooldown = 999999\n",
        );
        assert!(!c.withered_bracelet_enabled);
        assert_eq!(
            c.withered_bracelet_wither_chance,
            WITHERED_BRACELET_WITHER_CHANCE_MAX
        );
        assert_eq!(
            c.withered_bracelet_wither_duration,
            WITHERED_BRACELET_WITHER_DURATION_MAX
        );
        assert_eq!(
            c.withered_bracelet_wither_level,
            WITHERED_BRACELET_WITHER_LEVEL_MAX
        );
        assert_eq!(c.withered_bracelet_cooldown, WITHERED_BRACELET_COOLDOWN_MAX);
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
        assert!(generates_as_loot(
            "items.withered_bracelet.generateAsLoot",
            &config()
        ));
        assert!(!generates_as_loot(
            "items.withered_bracelet.generateAsLoot",
            &off
        ));
        // Upstream's cooldown is `cooldown * 20` ticks, the shared rule.
        assert_eq!(hurt_cooldown_ticks(WITHERED_BRACELET_COOLDOWN_DEFAULT), 40);
    }

    #[test]
    fn withered_bracelet_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:1219: WitheredBracelet.durability is a
        // TriggerBasedDurabilityCategory(450) whose damagePerActivation
        // defaults to 1 (ItemConfigs.java:1342-1352). ModItems.java:538-556
        // puts it on the AttackEffect component, and
        // AttackEffect.onLivingHurt (:48-55) hurts the worn stack by
        // `effect.itemDamage` in the same branch that adds the wither, after
        // the cooldown. The port's one worn slot is the off hand; the hit
        // that wears the last point breaks the stack (the glue empties the
        // slot, never leaving a spent 450/450 bracelet).
        assert_eq!(WITHERED_BRACELET_MAX_DAMAGE, 450);
        assert_eq!(WITHERED_BRACELET_DAMAGE_PER_ACTIVATION, 1);
        assert_eq!(
            withered_bracelet_damage_after_wear(0, WITHERED_BRACELET_DAMAGE_PER_ACTIVATION),
            1,
            "one wither application wears one point"
        );
        assert_eq!(withered_bracelet_damage_after_wear(2, 1), 3);
        assert_eq!(withered_bracelet_damage_after_wear(449, 1), 450);
        assert_eq!(
            withered_bracelet_damage_after_wear(449, 5),
            450,
            "saturates at max damage"
        );
        assert!(
            !withered_bracelet_breaks_after_wear(448, 1),
            "448 + 1 = 449 still has a point left"
        );
        assert!(
            withered_bracelet_breaks_after_wear(449, 1),
            "449 + 1 reaches max damage 450"
        );
        assert!(withered_bracelet_breaks_after_wear(450, 1));
    }

    #[test]
    fn onion_ring_grants_haste_after_eating() {
        // 26.3 ModItems.java:512-524: the ring is an edible artifact (food
        // nutrition 2) carrying POST_EATING_EFFECTS with a
        // MobEffectProvider(HASTE, hasteLevel, hasteDurationPerFoodPoint);
        // ItemConfigs.java:708-723: duration 6 s (DURATION), level 2
        // (MOB_EFFECT_LEVEL), TriggerBasedDurabilityCategory(640).
        // PostEatingEffect.applyEffects restores min(nutrition, 20 - food)
        // points and applies the provider once per restored point.
        assert_eq!(Artifact::OnionRing.index(), 30);
        assert_eq!(Artifact::OnionRing.item_id(), "artifacts:onion_ring");
        assert_eq!(
            Artifact::from_item("artifacts:onion_ring"),
            Some(Artifact::OnionRing)
        );
        assert_eq!(ONION_RING_NUTRITION, 2);
        assert_eq!(ONION_RING_EFFECT_ID, "minecraft:haste");
        assert_eq!(ONION_RING_HASTE_DURATION_PER_FOOD_POINT_DEFAULT, 6);
        assert_eq!(ONION_RING_HASTE_LEVEL_DEFAULT, 2);
        // The restored points are capped by what the food bar can take.
        assert_eq!(onion_ring_food_points_restored(2, 0), 2);
        assert_eq!(onion_ring_food_points_restored(2, 14), 2);
        assert_eq!(onion_ring_food_points_restored(2, 19), 1);
        assert_eq!(onion_ring_food_points_restored(2, 20), 0);
        assert_eq!(onion_ring_food_points_restored(4, 18), 2);
        // MobEffectProvider: duration * 20 * multiplier + 19.
        assert_eq!(onion_ring_haste_ticks(6, 2), 259);
        assert_eq!(onion_ring_haste_ticks(6, 1), 139);
        assert_eq!(onion_ring_haste_ticks(0, 2), 19);
        // The amplifier is one less than the configured level.
        assert_eq!(onion_ring_amplifier(1), 0);
        assert_eq!(onion_ring_amplifier(2), 1);
        // A cosmetic provider (zero level or duration) or a zero restore
        // applies nothing.
        assert!(onion_ring_applies(2, 6, 2));
        assert!(!onion_ring_applies(0, 6, 2));
        assert!(!onion_ring_applies(2, 0, 2));
        assert!(!onion_ring_applies(2, 6, 0));
        // The config parses and clamps.
        let defaults = config();
        assert!(defaults.onion_ring_enabled);
        assert_eq!(
            defaults.onion_ring_haste_level,
            ONION_RING_HASTE_LEVEL_DEFAULT
        );
        assert_eq!(
            defaults.onion_ring_haste_duration_per_food_point,
            ONION_RING_HASTE_DURATION_PER_FOOD_POINT_DEFAULT
        );
        let c = parse_config(
            "onion_ring_enabled = false\n\
             onion_ring_haste_level = 99999\n\
             onion_ring_haste_duration_per_food_point = 9999999\n",
        );
        assert!(!c.onion_ring_enabled);
        assert_eq!(c.onion_ring_haste_level, ONION_RING_HASTE_LEVEL_MAX);
        assert_eq!(
            c.onion_ring_haste_duration_per_food_point,
            ONION_RING_HASTE_DURATION_PER_FOOD_POINT_MAX
        );
    }

    #[test]
    fn onion_ring_wear_matches_upstream() {
        // ItemConfigs.java:708-723: OnionRing.durability is a
        // TriggerBasedDurabilityCategory(640); ItemConfigs.java:1341-1355: the
        // one-argument constructor delegates damagePerActivation = 1.
        // PostEatingEffect.applyEffects hurts each stack carrying the component by
        // that amount every time the provider applies, so the worn ring breaks at
        // 640 (the port's one worn slot is the off hand).
        assert_eq!(ONION_RING_MAX_DAMAGE, 640);
        assert_eq!(ONION_RING_DAMAGE_PER_ACTIVATION, 1);
        assert_eq!(onion_ring_damage_after_wear(0, 1), 1);
        assert_eq!(onion_ring_damage_after_wear(638, 1), 639);
        assert_eq!(onion_ring_damage_after_wear(639, 1), 640);
        assert_eq!(onion_ring_damage_after_wear(639, 5), 640);
        assert!(!onion_ring_breaks_after_wear(638, 1), "639 < 640");
        assert!(onion_ring_breaks_after_wear(639, 1), "reaches 640");
    }

    #[test]
    fn lucky_scarf_raises_the_fortune_level_of_mined_blocks() {
        // 26.3 ModItems.java:217-224: the scarf carries a composite
        // ENCHANTMENT_LEVEL_MODIFIERS with EnchantmentLevelModifier(FORTUNE,
        // fortuneLevelBonus); ItemConfigs.java:653-676: bonus 1
        // (ENCHANTMENT_LEVEL 0..=100). EnchantmentLevelModifier.isNonCosmetic is
        // `amount > 0`; the ApplyBonusCount.run / BonusLevelTableCondition.test
        // mixins add the summed amount to the level a block's loot table reads
        // for the wearer (gravel's table_bonus chances are [0.1, 0.14285715,
        // 0.25, 1.0], so 2 + 1 levels makes flint certain).
        assert_eq!(Artifact::LuckyScarf.index(), 26);
        assert_eq!(Artifact::LuckyScarf.item_id(), "artifacts:lucky_scarf");
        assert_eq!(Artifact::ALL.len(), 31);
        assert_eq!(
            Artifact::from_item("artifacts:lucky_scarf"),
            Some(Artifact::LuckyScarf)
        );
        assert_eq!(
            Artifact::from_name("lucky_scarf"),
            Some(Artifact::LuckyScarf)
        );
        assert_eq!(FORTUNE_ENCHANTMENT_ID, "minecraft:fortune");
        assert_eq!(LUCKY_SCARF_FORTUNE_LEVEL_BONUS_DEFAULT, 1);
        assert_eq!(LUCKY_SCARF_FORTUNE_LEVEL_BONUS_MIN, 0);
        assert_eq!(LUCKY_SCARF_FORTUNE_LEVEL_BONUS_MAX, 100);
        // Worn and enabled only, on the off-hand worn slot as every artifact.
        let worn = worn([Artifact::LuckyScarf]);
        assert!(lucky_scarf_active(&worn, &config()));
        let carried = worn_from_slots([(0, Artifact::LuckyScarf, 1)]);
        assert!(!lucky_scarf_active(&carried, &config()));
        let mut off = config();
        off.lucky_scarf_enabled = false;
        assert!(!lucky_scarf_active(&worn, &off));
        // Only fortune, and only a non-cosmetic amount.
        assert_eq!(lucky_scarf_bonus(&worn, &config(), "minecraft:fortune"), 1);
        assert_eq!(lucky_scarf_bonus(&worn, &config(), "minecraft:looting"), 0);
        assert_eq!(
            lucky_scarf_bonus(&carried, &config(), "minecraft:fortune"),
            0
        );
        assert_eq!(lucky_scarf_bonus(&worn, &off, "minecraft:fortune"), 0);
        let mut cosmetic = config();
        cosmetic.lucky_scarf_fortune_level_bonus = 0;
        assert_eq!(lucky_scarf_bonus(&worn, &cosmetic, "minecraft:fortune"), 0);
        // The level a block's table reads: the tool's own 2 plus the scarf's 1.
        assert_eq!(
            with_lucky_scarf_level(2, &worn, &config(), "minecraft:fortune"),
            3
        );
        assert_eq!(
            with_lucky_scarf_level(2, &worn, &config(), "minecraft:looting"),
            2
        );
        assert_eq!(
            with_lucky_scarf_level(2, &carried, &config(), "minecraft:fortune"),
            2
        );
        assert_eq!(
            with_lucky_scarf_level(u32::MAX, &worn, &config(), "minecraft:fortune"),
            u32::MAX
        );
        // Tooltip (`enchantment_level_modifiers.fortune.{single,multiple}_levels`).
        assert_eq!(
            tooltip_lines(Artifact::LuckyScarf.item_id(), &config()),
            vec!["Applies an extra level of fortune to mined blocks".to_string()]
        );
        let mut more = config();
        more.lucky_scarf_fortune_level_bonus = 2;
        assert_eq!(
            tooltip_lines(Artifact::LuckyScarf.item_id(), &more),
            vec!["Applies 2 extra levels of fortune to mined blocks".to_string()]
        );
        assert!(tooltip_lines(Artifact::LuckyScarf.item_id(), &cosmetic).is_empty());
        assert!(tooltip_lines(Artifact::LuckyScarf.item_id(), &off).is_empty());
        // The config parses, clamps and round-trips.
        let c = parse_config(
            "lucky_scarf_enabled = false\n\
             lucky_scarf_fortune_level_bonus = 500\n",
        );
        assert!(!c.lucky_scarf_enabled);
        assert_eq!(
            c.lucky_scarf_fortune_level_bonus,
            LUCKY_SCARF_FORTUNE_LEVEL_BONUS_MAX
        );
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
        assert!(generates_as_loot(
            "items.lucky_scarf.generateAsLoot",
            &config()
        ));
        assert!(!generates_as_loot("items.lucky_scarf.generateAsLoot", &off));
    }

    #[test]
    fn lucky_scarf_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:653-674: LuckyScarf.durability is a
        // DurabilityCategory(256) whose damagePerOreMined defaults to 1.
        // ModItems.java:217-224 attaches damageOnOreMined, which
        // ArtifactProperties.java:195 makes a DamageOnBlockMined gated on
        // ModTags.ORES (#c:ores, ModTags.java:33);
        // DamageOnBlockMined.onBlockBroken (:37-42) hurts every equipped stack
        // carrying it when the broken state is in the tag. The port's one worn
        // slot is the off hand; the ore that wears the last point breaks the
        // stack (the glue empties the slot, never leaving a spent 256/256
        // scarf).
        assert_eq!(LUCKY_SCARF_MAX_DAMAGE, 256);
        assert_eq!(LUCKY_SCARF_DAMAGE_PER_ORE_MINED, 1);
        assert_eq!(
            lucky_scarf_damage_after_wear(0, LUCKY_SCARF_DAMAGE_PER_ORE_MINED),
            1,
            "one ore mined wears one point"
        );
        assert_eq!(lucky_scarf_damage_after_wear(2, 1), 3);
        assert_eq!(lucky_scarf_damage_after_wear(255, 1), 256);
        assert_eq!(
            lucky_scarf_damage_after_wear(255, 3),
            256,
            "saturates at max damage"
        );
        assert!(
            !lucky_scarf_breaks_after_wear(254, 1),
            "254 + 1 = 255 still has a point left"
        );
        assert!(
            lucky_scarf_breaks_after_wear(255, 1),
            "255 + 1 reaches max damage 256"
        );
        assert!(lucky_scarf_breaks_after_wear(256, 1));
    }

    #[test]
    fn pickaxe_heater_wear_matches_upstream() {
        // 26.3 ItemConfigs.java:746-768: PickaxeHeater.durability is a
        // DurabilityCategory(256) whose damagePerOreMined defaults to 1.
        // ModItems.java:532-537 attaches damageOnOreMined, which
        // ArtifactProperties.java:195 makes a DamageOnBlockMined gated on
        // ModTags.ORES (#c:ores); DamageOnBlockMined.onBlockBroken (:37-42)
        // hurts every equipped stack carrying it when the broken state is in
        // the tag. The port's one worn slot is the off hand; the ore that
        // wears the last point breaks the stack (the glue empties the slot,
        // never leaving a spent 256/256 heater).
        assert_eq!(PICKAXE_HEATER_MAX_DAMAGE, 256);
        assert_eq!(PICKAXE_HEATER_DAMAGE_PER_ORE_MINED, 1);
        assert_eq!(
            pickaxe_heater_damage_after_wear(0, PICKAXE_HEATER_DAMAGE_PER_ORE_MINED),
            1,
            "one ore mined wears one point"
        );
        assert_eq!(pickaxe_heater_damage_after_wear(2, 1), 3);
        assert_eq!(pickaxe_heater_damage_after_wear(255, 1), 256);
        assert_eq!(
            pickaxe_heater_damage_after_wear(255, 3),
            256,
            "saturates at max damage"
        );
        assert!(
            !pickaxe_heater_breaks_after_wear(254, 1),
            "254 + 1 = 255 still has a point left"
        );
        assert!(
            pickaxe_heater_breaks_after_wear(255, 1),
            "255 + 1 reaches max damage 256"
        );
        assert!(pickaxe_heater_breaks_after_wear(256, 1));
    }

    #[test]
    fn superstitious_hat_raises_the_looting_level_of_entity_loot() {
        // 26.3 ModItems.java:193-199: the hat carries a composite
        // ENCHANTMENT_LEVEL_MODIFIERS with EnchantmentLevelModifier(LOOTING,
        // lootingLevelBonus); ItemConfigs.java:1020-1031: bonus 1
        // (ENCHANTMENT_LEVEL 0..=100). EnchantmentLevelModifier.isNonCosmetic
        // is `amount > 0`; the EnchantedCountIncreaseFunction.run /
        // LootItemRandomChanceWithEnchantedBonusCondition.test mixins add the
        // summed amount to the level an entity's loot table reads for the
        // attacker (a cow's leather: set_count 0..2 then
        // enchanted_count_increase).
        assert_eq!(Artifact::SuperstitiousHat.index(), 27);
        assert_eq!(
            Artifact::SuperstitiousHat.item_id(),
            "artifacts:superstitious_hat"
        );
        assert_eq!(Artifact::ALL.len(), 31);
        assert_eq!(
            Artifact::from_item("artifacts:superstitious_hat"),
            Some(Artifact::SuperstitiousHat)
        );
        assert_eq!(
            Artifact::from_name("superstitious_hat"),
            Some(Artifact::SuperstitiousHat)
        );
        assert_eq!(LOOTING_ENCHANTMENT_ID, "minecraft:looting");
        assert_eq!(SUPERSTITIOUS_HAT_LOOTING_LEVEL_BONUS_DEFAULT, 1);
        assert_eq!(SUPERSTITIOUS_HAT_LOOTING_LEVEL_BONUS_MIN, 0);
        assert_eq!(SUPERSTITIOUS_HAT_LOOTING_LEVEL_BONUS_MAX, 100);
        // Worn and enabled only, on the off-hand worn slot as every artifact.
        let worn = worn([Artifact::SuperstitiousHat]);
        assert!(superstitious_hat_active(&worn, &config()));
        let carried = worn_from_slots([(0, Artifact::SuperstitiousHat, 1)]);
        assert!(!superstitious_hat_active(&carried, &config()));
        let mut off = config();
        off.superstitious_hat_enabled = false;
        assert!(!superstitious_hat_active(&worn, &off));
        // Only looting, and only a non-cosmetic amount.
        assert_eq!(
            superstitious_hat_bonus(&worn, &config(), "minecraft:looting"),
            1
        );
        assert_eq!(
            superstitious_hat_bonus(&worn, &config(), "minecraft:fortune"),
            0
        );
        assert_eq!(
            superstitious_hat_bonus(&carried, &config(), "minecraft:looting"),
            0
        );
        assert_eq!(superstitious_hat_bonus(&worn, &off, "minecraft:looting"), 0);
        let mut cosmetic = config();
        cosmetic.superstitious_hat_looting_level_bonus = 0;
        assert_eq!(
            superstitious_hat_bonus(&worn, &cosmetic, "minecraft:looting"),
            0
        );
        // The level an entity's table reads: the killer's own 0 plus the hat's 1.
        assert_eq!(
            with_superstitious_hat_level(0, &worn, &config(), "minecraft:looting"),
            1
        );
        assert_eq!(
            with_superstitious_hat_level(2, &worn, &config(), "minecraft:looting"),
            3
        );
        assert_eq!(
            with_superstitious_hat_level(0, &worn, &config(), "minecraft:fortune"),
            0
        );
        assert_eq!(
            with_superstitious_hat_level(0, &carried, &config(), "minecraft:looting"),
            0
        );
        assert_eq!(
            with_superstitious_hat_level(u32::MAX, &worn, &config(), "minecraft:looting"),
            u32::MAX
        );
        // Tooltip (`enchantment_level_modifiers.looting.{single,multiple}_levels`).
        assert_eq!(
            tooltip_lines(Artifact::SuperstitiousHat.item_id(), &config()),
            vec!["Applies an extra level of looting to killed entities".to_string()]
        );
        let mut more = config();
        more.superstitious_hat_looting_level_bonus = 2;
        assert_eq!(
            tooltip_lines(Artifact::SuperstitiousHat.item_id(), &more),
            vec!["Applies 2 extra levels of looting to killed entities".to_string()]
        );
        assert!(tooltip_lines(Artifact::SuperstitiousHat.item_id(), &cosmetic).is_empty());
        assert!(tooltip_lines(Artifact::SuperstitiousHat.item_id(), &off).is_empty());
        // The config parses, clamps and round-trips.
        let c = parse_config(
            "superstitious_hat_enabled = false\n\
             superstitious_hat_looting_level_bonus = 500\n",
        );
        assert!(!c.superstitious_hat_enabled);
        assert_eq!(
            c.superstitious_hat_looting_level_bonus,
            SUPERSTITIOUS_HAT_LOOTING_LEVEL_BONUS_MAX
        );
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
        assert!(generates_as_loot(
            "items.superstitious_hat.generateAsLoot",
            &config()
        ));
        assert!(!generates_as_loot(
            "items.superstitious_hat.generateAsLoot",
            &off
        ));
    }

    #[test]
    fn warp_drive_rules_match_upstream() {
        // 26.3 ModItems.java:439-449 + ItemConfigs.WarpDrive: the drive carries
        // an EnderPearlHungerCost (enabled, hungerCost 2, damagePerActivation,
        // cooldown 0) and an EnderPearlDamageImmunity (nullifyEnderPearlDamage
        // true). EnderPearlItemMixin pays min(20, hungerCost) food and keeps
        // the pearl when the drive is worn and the player can pay (or is
        // creative); ThrownEnderPearlMixin skips the pearl's teleport damage
        // while the immunity is worn.
        assert_eq!(Artifact::WarpDrive.index(), 28);
        assert_eq!(Artifact::WarpDrive.item_id(), "artifacts:warp_drive");
        assert_eq!(Artifact::ALL.len(), 31);
        assert_eq!(
            Artifact::from_item("artifacts:warp_drive"),
            Some(Artifact::WarpDrive)
        );
        assert_eq!(Artifact::from_name("warp_drive"), Some(Artifact::WarpDrive));
        assert_eq!(WARP_DRIVE_HUNGER_COST_DEFAULT, 2);
        assert_eq!(WARP_DRIVE_COOLDOWN_DEFAULT, 0);
        // Worn and enabled only, on the off-hand worn slot as every artifact.
        let worn = worn([Artifact::WarpDrive]);
        assert!(warp_drive_active(&worn, &config()));
        let carried = worn_from_slots([(0, Artifact::WarpDrive, 1)]);
        assert!(!warp_drive_active(&carried, &config()));
        let mut off = config();
        off.warp_drive_enabled = false;
        assert!(!warp_drive_active(&worn, &off));
        // The cost upstream applies is min(20, hungerCost).
        assert_eq!(pearl_hunger_cost(&config()), 2);
        let mut expensive = config();
        expensive.warp_drive_hunger_cost = 32;
        assert_eq!(pearl_hunger_cost(&expensive), 20);
        // A throw is kept when the drive is worn and the cost is payable, or
        // the player is creative.
        assert!(pearl_is_kept(&worn, &config(), 2, false));
        assert!(!pearl_is_kept(&worn, &config(), 1, false));
        assert!(pearl_is_kept(&worn, &config(), 1, true));
        assert!(!pearl_is_kept(&carried, &config(), 20, false));
        // Paying takes exactly the cost, never below 0; creative pays nothing.
        assert_eq!(food_after_pearl(15, 2, false), 13);
        assert_eq!(food_after_pearl(1, 2, false), 0);
        assert_eq!(food_after_pearl(15, 2, true), 15);
        // The cooldown is seconds * 20 ticks.
        assert_eq!(pearl_cooldown_ticks(5), 100);
        assert_eq!(pearl_cooldown_ticks(0), 0);
        // The pearl's teleport damage is nullified while the immunity is worn.
        assert!(nullifies_pearl_damage(&worn, &config()));
        let mut no_nullify = config();
        no_nullify.warp_drive_nullify_ender_pearl_damage = false;
        assert!(!nullifies_pearl_damage(&worn, &no_nullify));
        assert!(!nullifies_pearl_damage(&carried, &config()));
        assert!(!nullifies_pearl_damage(&worn, &off));
        // The pearl's own damage is cancelled through the damage hook
        // (the ThrownEnderPearlMixin's skipped hurtServer), and only the
        // pearl's.
        assert!(blocks_damage(
            &worn,
            "minecraft:player",
            ENDER_PEARL_DAMAGE_TYPE,
            &config()
        ));
        assert!(!blocks_damage(
            &carried,
            "minecraft:player",
            ENDER_PEARL_DAMAGE_TYPE,
            &config()
        ));
        assert!(!blocks_damage(
            &worn,
            "minecraft:player",
            "minecraft:fall",
            &config()
        ));
        assert!(!blocks_damage(
            &worn,
            "minecraft:player",
            ENDER_PEARL_DAMAGE_TYPE,
            &no_nullify
        ));
        // Tooltip: the two upstream lines, the hunger one switching on a zero
        // cost (ender_pearl_hunger_cost.{cost,free}, ender_pearl_damage_immunity).
        assert_eq!(
            tooltip_lines(Artifact::WarpDrive.item_id(), &config()),
            [
                "Ender Pearls are not consumed, but cost hunger instead".to_string(),
                "Ender Pearls deal no damage".to_string()
            ]
        );
        let mut free = config();
        free.warp_drive_hunger_cost = 0;
        free.warp_drive_nullify_ender_pearl_damage = false;
        assert_eq!(
            tooltip_lines(Artifact::WarpDrive.item_id(), &free),
            ["Ender Pearls are not consumed when thrown".to_string()]
        );
        // The config parses, clamps and round-trips.
        let c = parse_config(
            "warp_drive_enabled = false\n\
             warp_drive_hunger_cost = -3\n\
             warp_drive_nullify_ender_pearl_damage = false\n\
             warp_drive_cooldown = 999999\n",
        );
        assert!(!c.warp_drive_enabled);
        assert_eq!(c.warp_drive_hunger_cost, WARP_DRIVE_HUNGER_COST_MIN);
        assert!(!c.warp_drive_nullify_ender_pearl_damage);
        assert_eq!(c.warp_drive_cooldown, WARP_DRIVE_COOLDOWN_MAX);
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
        assert!(generates_as_loot(
            "items.warp_drive.generateAsLoot",
            &config()
        ));
        assert!(!generates_as_loot("items.warp_drive.generateAsLoot", &off));
    }

    #[test]
    fn warp_drive_wear_matches_upstream() {
        // ItemConfigs.java:1163-1185: WarpDrive.durability is a
        // TriggerBasedDurabilityCategory(128); ItemConfigs.java:1341-1355: the
        // one-argument constructor delegates damagePerActivation = 1.
        // EnderPearlItemMixin hurts the stack carrying the component by that
        // amount for every kept pearl, so the worn drive breaks at 128 (the
        // port's one worn slot is the off hand).
        assert_eq!(WARP_DRIVE_MAX_DAMAGE, 128);
        assert_eq!(WARP_DRIVE_DAMAGE_PER_ACTIVATION, 1);
        assert_eq!(warp_drive_damage_after_wear(0, 1), 1);
        assert_eq!(warp_drive_damage_after_wear(126, 1), 127);
        assert_eq!(warp_drive_damage_after_wear(127, 1), 128);
        assert_eq!(warp_drive_damage_after_wear(127, 5), 128);
        assert!(!warp_drive_breaks_after_wear(126, 1), "127 < 128");
        assert!(warp_drive_breaks_after_wear(127, 1), "reaches 128");
    }

    #[test]
    fn umbrella_rules_match_upstream() {
        // 26.3 ModItems.java:70-120 + ItemConfigs.Umbrella: the umbrella is an
        // off-hand equippable carrying vanilla BLOCKS_ATTACKS (isShield) beside
        // its glider ability. The pin cannot hand the port a raised-shield
        // state, so a worn umbrella answers living_shield_block by forcing the
        // hit blocked in full ("a block forced on a hit vanilla lets through
        // stops all of it"), except a type in #minecraft:bypasses_shield (the
        // component's bypassedBy).
        assert_eq!(Artifact::Umbrella.index(), 29);
        assert_eq!(Artifact::Umbrella.item_id(), "artifacts:umbrella");
        assert_eq!(Artifact::ALL.len(), 31);
        assert_eq!(
            Artifact::from_item("artifacts:umbrella"),
            Some(Artifact::Umbrella)
        );
        assert_eq!(Artifact::from_name("umbrella"), Some(Artifact::Umbrella));
        // Worn and enabled only, on the off-hand worn slot as every artifact.
        let worn = worn([Artifact::Umbrella]);
        assert!(umbrella_shield_active(&worn, &config()));
        let carried = worn_from_slots([(0, Artifact::Umbrella, 1)]);
        assert!(!umbrella_shield_active(&carried, &config()));
        let mut off = config();
        off.umbrella_enabled = false;
        assert!(!umbrella_shield_active(&worn, &off));
        let mut no_shield = config();
        no_shield.umbrella_is_shield = false;
        assert!(!umbrella_shield_active(&worn, &no_shield));
        // A worn umbrella stops the whole hit ...
        assert_eq!(
            umbrella_blocked_damage(&worn, &config(), "minecraft:mob_attack", 5.0),
            Some(5.0)
        );
        // ... and nothing while carried, disabled or with its shield off.
        assert_eq!(
            umbrella_blocked_damage(&carried, &config(), "minecraft:mob_attack", 5.0),
            None
        );
        assert_eq!(
            umbrella_blocked_damage(&worn, &off, "minecraft:mob_attack", 5.0),
            None
        );
        assert_eq!(
            umbrella_blocked_damage(&worn, &no_shield, "minecraft:mob_attack", 5.0),
            None
        );
        // #minecraft:bypasses_shield is never stopped: members of the nested
        // #minecraft:bypasses_armor (on_fire, fall, magic) and a direct one
        // (lightning_bolt), while a plain attack is not in the tag.
        assert!(bypasses_shield("minecraft:on_fire"));
        assert!(bypasses_shield("minecraft:fall"));
        assert!(bypasses_shield("minecraft:magic"));
        assert!(bypasses_shield("minecraft:lightning_bolt"));
        assert!(!bypasses_shield("minecraft:mob_attack"));
        assert_eq!(
            umbrella_blocked_damage(&worn, &config(), "minecraft:lightning_bolt", 5.0),
            None
        );
        assert_eq!(
            umbrella_blocked_damage(&worn, &config(), "minecraft:fall", 5.0),
            None
        );
        // A zero-damage hit has nothing to stop.
        assert_eq!(
            umbrella_blocked_damage(&worn, &config(), "minecraft:mob_attack", 0.0),
            None
        );
        // The config parses and round-trips.
        let c = parse_config("umbrella_enabled = false\numbrella_is_shield = false\n");
        assert!(!c.umbrella_enabled);
        assert!(!c.umbrella_is_shield);
        let parsed = parse_config(&format_config(&ServerConfig::default()));
        assert_eq!(
            parsed,
            ServerConfig::default(),
            "the written config round-trips"
        );
        assert!(generates_as_loot(
            "items.umbrella.generateAsLoot",
            &config()
        ));
        assert!(!generates_as_loot("items.umbrella.generateAsLoot", &off));
        // Upstream's umbrella tooltip has no ability lines: the shield and the
        // glider are item components, not tooltip abilities.
        assert!(tooltip_lines(Artifact::Umbrella.item_id(), &config()).is_empty());
    }

    #[test]
    fn umbrella_glide_matches_upstream() {
        // 26.3 UmbrellaHelper.shouldGlide (branch 14802e8): fallDistance is
        // zeroed every living tick while the entity is off the ground,
        // descending, without slow falling, not in water unless the SINKING
        // component is worn, and holding the umbrella upright in a hand it is
        // not using or swinging.
        assert_eq!(SLOW_FALLING_EFFECT_ID, "minecraft:slow_falling");
        assert!(umbrella_glide_applies(
            false, -0.1, false, false, false, true
        ));
        assert!(
            !umbrella_glide_applies(true, -0.1, false, false, false, true),
            "on the ground"
        );
        assert!(
            !umbrella_glide_applies(false, 0.0, false, false, false, true),
            "not descending (zero)"
        );
        assert!(
            !umbrella_glide_applies(false, 0.1, false, false, false, true),
            "rising"
        );
        assert!(
            !umbrella_glide_applies(false, -0.1, true, false, false, true),
            "slow falling"
        );
        assert!(
            !umbrella_glide_applies(false, -0.1, false, true, false, true),
            "in water without the sinking component"
        );
        assert!(
            umbrella_glide_applies(false, -0.1, false, true, true, true),
            "in water with the sinking component"
        );
        assert!(
            !umbrella_glide_applies(false, -0.1, false, false, false, false),
            "not holding the umbrella upright"
        );

        // The upright rule: the umbrella in that hand, its glider ability
        // enabled, and that hand not being used or swung.
        assert!(umbrella_held_upright(true, true, false, false));
        assert!(
            !umbrella_held_upright(false, true, false, false),
            "another item"
        );
        assert!(
            !umbrella_held_upright(true, false, false, false),
            "glider ability off"
        );
        assert!(
            !umbrella_held_upright(true, true, true, false),
            "using that hand"
        );
        assert!(
            !umbrella_held_upright(true, true, false, true),
            "swinging that hand"
        );

        // Sinking is upstream's SINKING component on a worn item: here the
        // worn charm of sinking, enabled.
        let charm = worn([Artifact::CharmOfSinking]);
        assert!(sinking_active(&charm, &config()));
        let mut no_charm = config();
        no_charm.charm_of_sinking_enabled = false;
        assert!(!sinking_active(&charm, &no_charm));

        // The glider switch defaults on and parses.
        assert!(config().umbrella_is_glider);
        assert!(!parse_config("umbrella_is_glider = false\n").umbrella_is_glider);
    }

    #[test]
    fn umbrella_weapon_modifiers_match_upstream() {
        // 26.3 ModItems.java:70-120: the umbrella's ItemAttributeModifiers for
        // EquipmentSlotGroup.MAINHAND add ATTACK_DAMAGE with the stone tier's
        // bonus (ToolMaterial.STONE.attackDamageBonus(), ADD_VALUE) and
        // ATTACK_SPEED with (1 / 0.75F) - 4 (ADD_VALUE). The port keys them on
        // the main-hand stack, not on the worn off-hand slot.
        assert!((UMBRELLA_ATTACK_DAMAGE_BONUS - 1.0).abs() < f64::EPSILON);
        assert!(
            (UMBRELLA_ATTACK_SPEED_MODIFIER - ((1.0 / 0.75) - 4.0)).abs() < f64::EPSILON,
            "the attack speed modifier is (1/0.75)-4"
        );
        let held = umbrella_weapon_effects(true, &config());
        assert_eq!(held.len(), 2);
        assert_eq!(held[0].attribute, "minecraft:attack_damage");
        assert_eq!(held[0].id, "artifacts:umbrella/attack_damage");
        assert_eq!(held[0].operation, Operation::AddValue);
        assert!((held[0].amount - 1.0).abs() < f64::EPSILON);
        assert!((1.0 + held[0].amount - 2.0).abs() < f64::EPSILON);
        assert!(held[0].present);
        assert_eq!(held[1].attribute, "minecraft:attack_speed");
        assert_eq!(held[1].id, "artifacts:umbrella/attack_speed");
        assert_eq!(held[1].operation, Operation::AddValue);
        assert!((held[1].amount - UMBRELLA_ATTACK_SPEED_MODIFIER).abs() < f64::EPSILON);
        // The player's base 4.0 reads 1.3333 with it applied.
        assert!((4.0 + held[1].amount - 1.3333).abs() < 0.01);
        assert!(held[1].present);
        // Not in the main hand: the same ids are removed (the amounts stay).
        let carried = umbrella_weapon_effects(false, &config());
        assert!(carried.iter().all(|effect| !effect.present));
        // Disabled: no modifier either.
        let mut off = config();
        off.umbrella_enabled = false;
        assert!(
            umbrella_weapon_effects(true, &off)
                .iter()
                .all(|effect| !effect.present)
        );
    }

    #[test]
    fn umbrella_spear_components_match_upstream() {
        // 26.3 ModItems.java:70-120: the umbrella carries ATTACK_RANGE
        // (`new AttackRange(0, 3.5F, 0, 5.5F, 0.25F, 0.5F)`) and DAMAGE_TYPE
        // spear. The pin reads a held stack's attack_range for the attack pick
        // and its damage_type as the melee source; the attack animation and the
        // piercing weapon have no stack read (blocked, recorded in notes.md).
        assert_eq!(UMBRELLA_DAMAGE_TYPE, "minecraft:spear");
        let range = UMBRELLA_ATTACK_RANGE;
        assert!((range.max_reach - 3.5).abs() < f32::EPSILON);
        assert!((range.max_creative_reach - 5.5).abs() < f32::EPSILON);
        assert!((range.hitbox_margin - 0.25).abs() < f32::EPSILON);
        assert!((range.mob_factor - 0.5).abs() < f32::EPSILON);
        // `AttackRange.isInRange`: the bounds are inclusive and the hitbox
        // margin is added to either end (3.5 + 0.25 = 3.75), so a 3.4-block hit
        // is inside the umbrella's reach while the plain 3.0 entity reach
        // refuses it - the differential the in-game leg drives.
        assert!(range.reaches(3.4, false), "a 3.4 block hit is in reach");
        assert!(range.reaches(3.6, false), "the margin extends the max");
        assert!(range.reaches(3.75, false), "the margin end is inclusive");
        assert!(!range.reaches(3.7501, false));
        assert!(range.reaches(3.4, true), "creative's range contains it too");
        assert!(
            range.reaches(5.75, true),
            "creative's margin end is inclusive"
        );
        assert!(!range.reaches(5.7501, true));
        assert!(
            range.reaches(0.0, false),
            "the minimum is 0 - margin, never above a distance"
        );
    }

    #[test]
    fn umbrella_wear_matches_upstream() {
        // 26.3 ItemConfigs.Umbrella.Durability: `super(336 * 2)` = 672 max
        // damage ("twice that of a normal shield"), `damagePerAttack` default
        // 1; ModItems.java:107 carries `Weapon(damagePerAttack)` as
        // `minecraft:weapon`, so the engine's `weapon_wear` wears a held
        // umbrella one point per landed attack and empties the main hand at
        // 672.
        assert_eq!(UMBRELLA_MAX_DAMAGE, 672);
        assert_eq!(UMBRELLA_DAMAGE_PER_ATTACK, 1);
        assert_eq!(umbrella_damage_after_attacks(0), 0);
        assert_eq!(
            umbrella_damage_after_attacks(3),
            3,
            "three landed hits read 3/672"
        );
        assert_eq!(umbrella_damage_after_attacks(671), 671);
        assert_eq!(
            umbrella_damage_after_attacks(672),
            672,
            "saturates at the break point"
        );
        assert_eq!(umbrella_damage_after_attacks(673), 672);
        // The breakage edge: the hit at 671 wears the last point and breaks
        // the umbrella (the engine empties the hand, never a 672/672 stack).
        assert!(!umbrella_breaks_after_attack(670));
        assert!(
            umbrella_breaks_after_attack(671),
            "671 + 1 reaches max damage 672"
        );
        assert!(umbrella_breaks_after_attack(672));
    }

    #[test]
    fn umbrella_blocked_wear_matches_upstream() {
        // 26.3 ModItems.java:82-90 + ItemConfigs.Umbrella.Durability: the
        // umbrella's BlocksAttacks carries
        // ItemDamageFunction(3, damagePerBlockedAttackBase = 1,
        // damagePerBlockedAttackFactor = 1): a blocked hit below the 3
        // threshold costs nothing, else floor(base + factor * damage). The
        // port forces the block in living_shield_block, so the glue applies
        // this wear itself on the next tick.
        assert_eq!(umbrella_blocked_wear(0.0), 0);
        assert_eq!(umbrella_blocked_wear(2.9), 0, "below the 3 threshold");
        assert_eq!(umbrella_blocked_wear(3.0), 4, "the threshold: floor(1 + 3)");
        assert_eq!(
            umbrella_blocked_wear(5.0),
            6,
            "the golem's 5-damage hit: floor(1 + 5)"
        );
        assert_eq!(umbrella_blocked_wear(4.5), 5, "floor(1 + 4.5) = 5");
        // A fresh umbrella wears to 6/672 from the 5-damage blocked hit, and
        // saturates at the break point.
        assert_eq!(umbrella_damage_after_wear(0, 6), 6);
        assert_eq!(umbrella_damage_after_wear(6, 6), 12);
        assert_eq!(umbrella_damage_after_wear(670, 6), 672);
        assert_eq!(umbrella_damage_after_wear(671, 6), 672);
        assert!(!umbrella_breaks_after_wear(665, 6), "665 + 6 = 671 < 672");
        assert!(umbrella_breaks_after_wear(666, 6), "666 + 6 reaches 672");
        // The attack wear is the same arithmetic with its own per-hit wear.
        assert_eq!(
            umbrella_damage_after_attacks(3),
            umbrella_damage_after_wear(0, 3 * UMBRELLA_DAMAGE_PER_ATTACK)
        );
        assert_eq!(
            umbrella_breaks_after_attack(671),
            umbrella_breaks_after_wear(671, UMBRELLA_DAMAGE_PER_ATTACK)
        );
    }
}
