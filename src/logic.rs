//! Logique de jeu pure de « Creeper Overhaul », portée du Java (Fabric 1.21.1, v4.0.6).
//!
//! Ce module n'utilise **pas** `mod_api` : il contient les valeurs, formules, tables,
//! prédicats et machines à états du mod Java, testables sans le SDK Horizon.
//! `lib.rs` se contente de brancher ces fonctions sur les hooks/Parts Horizon.
//!
//! Les identifiants vanilla déduits de noms intermédiaires Fabric (`class_xxxx` /
//! `field_xxxx`) sont commentés avec leur nom intermédiaire d'origine.

#![allow(dead_code)]

pub const MOD_ID: &str = "creeperoverhaul";

// ---------------------------------------------------------------------------
// Aléatoire abstrait (équivalent de RandomSource) — permet des tests déterministes.
// ---------------------------------------------------------------------------

pub trait Rng {
    /// `RandomSource.nextFloat()` : [0, 1).
    fn next_float(&mut self) -> f32;
    /// `RandomSource.nextInt(bound)` : [0, bound).
    fn next_int(&mut self, bound: i32) -> i32;
    /// `RandomSource.nextBoolean()`.
    fn next_bool(&mut self) -> bool;
}

// ---------------------------------------------------------------------------
// Types de creepers (CreeperType / CreeperTypes / ModEntities)
// ---------------------------------------------------------------------------

/// Classe Java instanciée par l'EntityType.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behavior {
    /// `BaseCreeper` (hostile).
    Hostile,
    /// `NeutralCreeper` (NeutralMob, colère persistante).
    Neutral,
    /// `PassiveCreeper` (n'attaque jamais, pas de vengeance).
    Passive,
    /// `PufferfishCreeper` (via `WaterCreeper`).
    Pufferfish,
}

impl Behavior {
    pub fn is_neutral(self) -> bool {
        matches!(self, Behavior::Neutral | Behavior::Passive)
    }
    pub fn is_water(self) -> bool {
        matches!(self, Behavior::Pufferfish)
    }
}

/// `MobCategory` de l'EntityType.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MobCategory {
    /// class_1311.field_6302
    Monster,
    /// class_1311.field_6294
    Creature,
}

/// Attributs ajoutés par `CreeperAttributeBuilder`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attr {
    /// class_5134.field_23716
    MaxHealth,
    /// class_5134.field_23718
    KnockbackResistance,
    /// class_5134.field_23719
    MovementSpeed,
    /// class_5134.field_23721
    AttackDamage,
    /// class_5134.field_47759 — portée d'interaction utilisée comme « reach » de mêlée.
    EntityInteractionRange,
    /// Attribut du mod `creeperoverhaul:swim_speed` (FabricAttributes).
    SwimSpeed,
}

/// Valeur par défaut d'un attribut (Creeper.createAttributes + CreeperAttributeBuilder).
pub fn default_attribute(attr: Attr) -> f64 {
    match attr {
        Attr::MaxHealth => 20.0,
        Attr::KnockbackResistance => 0.0,
        Attr::MovementSpeed => 0.25, // Creeper.createAttributes
        Attr::AttackDamage => 2.0,   // Monster.createMonsterAttributes (valeur par défaut)
        Attr::EntityInteractionRange => 0.0, // CreeperAttributeBuilder : add(field_47759, 0.0)
        Attr::SwimSpeed => SWIM_SPEED_DEFAULT,
    }
}

/// `new RangedAttribute("generic.swim_speed", 1.0, 0.0, 1024.0).setSyncable(true)`
pub const SWIM_SPEED_ID: &str = "creeperoverhaul:swim_speed";
pub const SWIM_SPEED_DESCRIPTION: &str = "generic.swim_speed";
pub const SWIM_SPEED_DEFAULT: f64 = 1.0;
pub const SWIM_SPEED_MIN: f64 = 0.0;
pub const SWIM_SPEED_MAX: f64 = 1024.0;

/// Effet de potion (MobEffectInstance) : (effet, durée en ticks, amplificateur).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Effect {
    pub effect: &'static str,
    pub duration: i32,
    pub amplifier: i32,
}

/// class_1294.field_5899
pub const POISON: &str = "minecraft:poison";
/// class_1294.field_5919
pub const BLINDNESS: &str = "minecraft:blindness";

/// Remplacement de blocs après explosion (`CreeperType.replacer`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Replacer {
    /// Blocs (sous la position détruite) qui correspondent au prédicat.
    pub matches: &'static [&'static str],
    /// `random.nextInt(bound) == 0` ⇒ remplacé par `into`, sinon `null` (on essaie l'entrée suivante).
    pub bound: i32,
    pub into: &'static str,
}

/// Sons d'un type de creeper (None = `Optional.empty()`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sounds {
    pub death: Option<&'static str>,
    pub explosion: Option<&'static str>,
    pub hit: Option<&'static str>,
    /// Son « blessé » statique ; pour l'océan il dépend de l'état (voir `hurt_sound`).
    pub hurt: Option<&'static str>,
    pub prime: Option<&'static str>,
    pub swim: Option<&'static str>,
    pub flop: Option<&'static str>,
}

// Sons vanilla (noms intermédiaires de class_3417).
/// class_3417.field_14907
pub const SND_CREEPER_DEATH: &str = "minecraft:entity.creeper.death";
/// class_3417.field_15192
pub const SND_CREEPER_HURT: &str = "minecraft:entity.creeper.hurt";
/// class_3417.field_15057
pub const SND_CREEPER_PRIMED: &str = "minecraft:entity.creeper.primed";
/// class_3417.field_14818 (son de nage par défaut du Builder).
pub const SND_HOSTILE_SWIM: &str = "minecraft:entity.hostile.swim";
/// class_3417.field_14584 (son de « flop » par défaut du Builder).
pub const SND_GUARDIAN_FLOP: &str = "minecraft:entity.guardian.flop";
/// class_3417.field_15004
pub const SND_PUFFER_FISH_FLOP: &str = "minecraft:entity.puffer_fish.flop";
/// class_3417.field_14848
pub const SND_PUFFER_FISH_STING: &str = "minecraft:entity.puffer_fish.sting";
/// class_3417.field_15145
pub const SND_FLINTANDSTEEL_USE: &str = "minecraft:item.flintandsteel.use";
/// class_3417.field_22273 (son de tonte).
pub const SND_SHEAR: &str = "minecraft:entity.sheep.shear";

// Sons du mod (ModSounds).
pub const SND_PLANT_DEATH: &str = "creeperoverhaul:entity.plant.creeper.death";
pub const SND_PLANT_EXPLOSION: &str = "creeperoverhaul:entity.plant.creeper.explosion";
pub const SND_PLANT_HIT: &str = "creeperoverhaul:entity.plant.creeper.hit";
pub const SND_PLANT_HURT: &str = "creeperoverhaul:entity.plant.creeper.hurt";
pub const SND_PLANT_PRIME: &str = "creeperoverhaul:entity.plant.creeper.prime";
pub const SND_SAND_DEATH: &str = "creeperoverhaul:entity.sand.creeper.death";
pub const SND_SAND_EXPLOSION: &str = "creeperoverhaul:entity.sand.creeper.explosion";
pub const SND_SAND_HURT: &str = "creeperoverhaul:entity.sand.creeper.hurt";
pub const SND_SAND_PRIME: &str = "creeperoverhaul:entity.sand.creeper.prime";
pub const SND_STONE_DEATH: &str = "creeperoverhaul:entity.stone.creeper.death";
pub const SND_STONE_EXPLOSION: &str = "creeperoverhaul:entity.stone.creeper.explosion";
pub const SND_STONE_HURT: &str = "creeperoverhaul:entity.stone.creeper.hurt";
pub const SND_STONE_PRIME: &str = "creeperoverhaul:entity.stone.creeper.prime";
pub const SND_WOOD_DEATH: &str = "creeperoverhaul:entity.wood.creeper.death";
pub const SND_WOOD_EXPLOSION: &str = "creeperoverhaul:entity.wood.creeper.explosion";
pub const SND_WOOD_HIT: &str = "creeperoverhaul:entity.wood.creeper.hit";
pub const SND_WOOD_HURT: &str = "creeperoverhaul:entity.wood.creeper.hurt";
pub const SND_WOOD_PRIME: &str = "creeperoverhaul:entity.wood.creeper.prime";
pub const SND_OCEAN_DEATH: &str = "creeperoverhaul:entity.ocean.creeper.death";
pub const SND_OCEAN_HURT_INFLATED: &str = "creeperoverhaul:entity.ocean.creeper.hurt_inflated";
pub const SND_OCEAN_HURT_DEFLATED: &str = "creeperoverhaul:entity.ocean.creeper.hurt_deflated";
pub const SND_OCEAN_INFLATE: &str = "creeperoverhaul:entity.ocean.creeper.inflate";
pub const SND_OCEAN_DEFLATE: &str = "creeperoverhaul:entity.ocean.creeper.deflate";

const DEFAULT_SOUNDS: Sounds = Sounds {
    death: Some(SND_CREEPER_DEATH),
    explosion: None,
    hit: None,
    hurt: Some(SND_CREEPER_HURT),
    prime: Some(SND_CREEPER_PRIMED),
    swim: Some(SND_HOSTILE_SWIM),
    flop: Some(SND_GUARDIAN_FLOP),
};

const fn material_sounds(
    death: &'static str,
    explosion: &'static str,
    hit: Option<&'static str>,
    hurt: &'static str,
    prime: &'static str,
) -> Sounds {
    Sounds {
        death: Some(death),
        explosion: Some(explosion),
        hit,
        hurt: Some(hurt),
        prime: Some(prime),
        swim: DEFAULT_SOUNDS.swim,
        flop: DEFAULT_SOUNDS.flop,
    }
}

const PLANT: Sounds = material_sounds(SND_PLANT_DEATH, SND_PLANT_EXPLOSION, None, SND_PLANT_HURT, SND_PLANT_PRIME);
const PLANT_HITTING: Sounds =
    material_sounds(SND_PLANT_DEATH, SND_PLANT_EXPLOSION, Some(SND_PLANT_HIT), SND_PLANT_HURT, SND_PLANT_PRIME);
const SAND: Sounds = material_sounds(SND_SAND_DEATH, SND_SAND_EXPLOSION, None, SND_SAND_HURT, SND_SAND_PRIME);
const STONE: Sounds = material_sounds(SND_STONE_DEATH, SND_STONE_EXPLOSION, None, SND_STONE_HURT, SND_STONE_PRIME);
const WOOD: Sounds = material_sounds(SND_WOOD_DEATH, SND_WOOD_EXPLOSION, None, SND_WOOD_HURT, SND_WOOD_PRIME);
const WOOD_HITTING: Sounds =
    material_sounds(SND_WOOD_DEATH, SND_WOOD_EXPLOSION, Some(SND_WOOD_HIT), SND_WOOD_HURT, SND_WOOD_PRIME);
const OCEAN_SOUNDS: Sounds = Sounds {
    death: Some(SND_OCEAN_DEATH),
    explosion: None,
    hit: None,
    hurt: Some(SND_OCEAN_HURT_DEFLATED), // dynamique : voir `hurt_sound`
    prime: DEFAULT_SOUNDS.prime,
    swim: DEFAULT_SOUNDS.swim,
    flop: Some(SND_PUFFER_FISH_FLOP),
};

/// Règle d'apparition (`ModSpawns`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnRule {
    MonsterAbove,
    DayMonsterAbove,
    MonsterCave,
    Water,
}

/// Placement d'apparition (`SpawnPlacementTypes`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnPlacement {
    /// class_9169.field_48745
    OnGround,
    /// class_9169.field_48743
    InWater,
}

/// Heightmap d'apparition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnHeightmap {
    /// class_2903.field_13197
    MotionBlocking,
    /// class_2903.field_13203
    MotionBlockingNoLeaves,
}

/// Réglage de config `SpawningConfig.allow<Nom>CreeperSpawning`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Jungle,
    Bamboo,
    Desert,
    Badlands,
    Hills,
    Savannah,
    Mushroom,
    Swamp,
    Dripstone,
    Cave,
    DarkOak,
    Spruce,
    Beach,
    Snowy,
    Ocean,
    Birch,
}

/// Données statiques d'un type de creeper (CreeperType + ModEntities + ModSpawns).
#[derive(Debug)]
pub struct CreeperType {
    pub kind: Kind,
    /// Chemin de l'entité (`creeperoverhaul:<path>`).
    pub path: &'static str,
    pub entity_id: &'static str,
    pub behavior: Behavior,
    pub category: MobCategory,
    /// `sized(width, height)`
    pub width: f32,
    pub height: f32,
    /// `clientTrackingRange(8)`
    pub tracking_range: i32,
    /// 0 = creeper explosif ; >0 = attaque de mêlée (délai +melee-4).
    pub melee: i32,
    pub attributes: &'static [(Attr, f64)],
    pub afraid_of: &'static [&'static str],
    pub inflicting_potions: &'static [Effect],
    pub potions_when_dying: &'static [Effect],
    /// Entités ciblées en plus des joueurs (`addAttackingEntities`).
    pub attacking_entities: &'static [&'static str],
    pub replacers: &'static [Replacer],
    /// `setShearable(() -> new ItemStack(TINY_CACTUS))`
    pub shear_drop: Option<&'static str>,
    pub sounds: Sounds,
    pub spawn_rule: SpawnRule,
    pub spawn_placement: SpawnPlacement,
    pub spawn_heightmap: SpawnHeightmap,
    /// Clé de config `allow…CreeperSpawning`.
    pub config_key: &'static str,
    pub texture: &'static str,
    pub glowing_texture: &'static str,
    pub charged_texture: &'static str,
    pub model: &'static str,
    pub sheared_model: Option<&'static str>,
    pub animation: &'static str,
}

/// class_1299.field_16281
pub const CAT: &str = "minecraft:cat";
/// class_1299.field_6081
pub const OCELOT: &str = "minecraft:ocelot";
/// class_1299.field_6146
pub const PANDA: &str = "minecraft:panda";
/// class_1627 (classe ciblée par le creeper des neiges).
pub const STRAY: &str = "minecraft:stray";
pub const TINY_CACTUS: &str = "creeperoverhaul:tiny_cactus";

const FELINES: &[&str] = &[CAT, OCELOT];

/// class_2246.field_10219
pub const GRASS_BLOCK: &str = "minecraft:grass_block";
/// class_2246.field_10566
pub const DIRT: &str = "minecraft:dirt";
/// class_2246.field_10402
pub const MYCELIUM: &str = "minecraft:mycelium";
/// class_2246.field_10520
pub const PODZOL: &str = "minecraft:podzol";
/// class_2246.field_10340
pub const STONE_BLOCK: &str = "minecraft:stone";
/// class_2246.field_10418
pub const COAL_ORE: &str = "minecraft:coal_ore";
/// class_2246.field_10029
pub const CACTUS: &str = "minecraft:cactus";
/// class_2246.field_10382
pub const WATER: &str = "minecraft:water";

macro_rules! ctype {
    (
        $kind:ident, $path:literal, $beh:ident, $cat:ident, $w:literal, $h:literal, melee: $melee:literal,
        attrs: $attrs:expr, afraid: $afraid:expr, inflict: $inflict:expr, dying: $dying:expr,
        attacking: $attacking:expr, replacers: $repl:expr, shear: $shear:expr, sounds: $sounds:expr,
        spawn: $rule:ident, $place:ident, $hm:ident, config: $cfg:literal,
        charged: $charged:literal, sheared_model: $sheared:expr
    ) => {
        CreeperType {
            kind: Kind::$kind,
            path: $path,
            entity_id: concat!("creeperoverhaul:", $path),
            behavior: Behavior::$beh,
            category: MobCategory::$cat,
            width: $w,
            height: $h,
            tracking_range: 8,
            melee: $melee,
            attributes: $attrs,
            afraid_of: $afraid,
            inflicting_potions: $inflict,
            potions_when_dying: $dying,
            attacking_entities: $attacking,
            replacers: $repl,
            shear_drop: $shear,
            sounds: $sounds,
            spawn_rule: SpawnRule::$rule,
            spawn_placement: SpawnPlacement::$place,
            spawn_heightmap: SpawnHeightmap::$hm,
            config_key: $cfg,
            texture: ctype!(@tex $path),
            glowing_texture: ctype!(@glow $path),
            charged_texture: concat!("creeperoverhaul:textures/entity/armor/", $charged, ".png"),
            model: ctype!(@geo $path),
            sheared_model: $sheared,
            animation: ctype!(@anim $path),
        }
    };
    (@tex $path:literal) => { "" };
    (@glow $path:literal) => { "" };
    (@geo $path:literal) => { "" };
    (@anim $path:literal) => { "" };
}

macro_rules! assets {
    ($t:expr, $dir:literal) => {{
        let mut t = $t;
        t.texture = concat!("creeperoverhaul:textures/entity/", $dir, "/", $dir, "_creeper.png");
        t.glowing_texture = concat!("creeperoverhaul:textures/entity/", $dir, "/", $dir, "_creeper_glow.png");
        t.model = concat!("creeperoverhaul:geo/", $dir, ".geo.json");
        t.animation = concat!("creeperoverhaul:animations/", $dir, ".animation.json");
        t
    }};
}

const NONE_EFFECTS: &[Effect] = &[];
const NONE_IDS: &[&str] = &[];
const NONE_REPL: &[Replacer] = &[];

/// Les 16 types, dans l'ordre de `ModEntities`.
pub static CREEPER_TYPES: [CreeperType; 16] = [
    assets!(ctype!(Jungle, "jungle_creeper", Hostile, Monster, 0.6, 1.7, melee: 0,
        attrs: &[], afraid: FELINES, inflict: NONE_EFFECTS, dying: NONE_EFFECTS, attacking: NONE_IDS,
        replacers: NONE_REPL, shear: None, sounds: PLANT,
        spawn: MonsterAbove, OnGround, MotionBlocking, config: "allowJungleCreeperSpawning",
        charged: "creeper_armor", sheared_model: None), "jungle"),
    assets!(ctype!(Bamboo, "bamboo_creeper", Neutral, Monster, 0.6, 2.0, melee: 9,
        attrs: &[(Attr::MaxHealth, 20.0), (Attr::AttackDamage, 2.0), (Attr::EntityInteractionRange, 2.0)],
        afraid: &[PANDA], inflict: NONE_EFFECTS, dying: NONE_EFFECTS, attacking: NONE_IDS,
        replacers: NONE_REPL, shear: None, sounds: PLANT_HITTING,
        spawn: DayMonsterAbove, OnGround, MotionBlocking, config: "allowBambooCreeperSpawning",
        charged: "creeper_armor", sheared_model: None), "bamboo"),
    assets!(ctype!(Desert, "desert_creeper", Hostile, Monster, 0.6, 1.7, melee: 0,
        attrs: &[(Attr::KnockbackResistance, 0.5)], afraid: FELINES, inflict: NONE_EFFECTS,
        dying: NONE_EFFECTS, attacking: NONE_IDS, replacers: NONE_REPL, shear: Some(TINY_CACTUS), sounds: SAND,
        spawn: MonsterAbove, OnGround, MotionBlockingNoLeaves, config: "allowDesertCreeperSpawning",
        charged: "creeper_armor_2", sheared_model: Some("creeperoverhaul:geo/desert_sheared.geo.json")), "desert"),
    assets!(ctype!(Badlands, "badlands_creeper", Hostile, Monster, 1.0, 1.8, melee: 0,
        attrs: &[(Attr::MaxHealth, 30.0), (Attr::KnockbackResistance, 1.0)], afraid: FELINES,
        inflict: NONE_EFFECTS, dying: NONE_EFFECTS, attacking: NONE_IDS, replacers: NONE_REPL,
        shear: Some(TINY_CACTUS), sounds: SAND,
        spawn: MonsterAbove, OnGround, MotionBlockingNoLeaves, config: "allowBadlandsCreeperSpawning",
        charged: "creeper_armor_2", sheared_model: Some("creeperoverhaul:geo/badlands_sheared.geo.json")), "badlands"),
    assets!(ctype!(Hills, "hills_creeper", Neutral, Monster, 0.6, 1.7, melee: 0,
        attrs: &[(Attr::MaxHealth, 30.0), (Attr::KnockbackResistance, 0.5)], afraid: NONE_IDS,
        inflict: NONE_EFFECTS, dying: NONE_EFFECTS, attacking: NONE_IDS, replacers: NONE_REPL,
        shear: None, sounds: STONE,
        spawn: MonsterAbove, OnGround, MotionBlockingNoLeaves, config: "allowHillsCreeperSpawning",
        charged: "creeper_armor_2", sheared_model: None), "hills"),
    assets!(ctype!(Savannah, "savannah_creeper", Neutral, Monster, 0.6, 2.2, melee: 5,
        attrs: &[(Attr::MaxHealth, 25.0), (Attr::KnockbackResistance, 0.5), (Attr::AttackDamage, 3.0)],
        afraid: NONE_IDS, inflict: NONE_EFFECTS, dying: NONE_EFFECTS, attacking: NONE_IDS,
        replacers: NONE_REPL, shear: None, sounds: WOOD_HITTING,
        spawn: MonsterAbove, OnGround, MotionBlockingNoLeaves, config: "allowSavannahCreeperSpawning",
        charged: "creeper_armor_3", sheared_model: None), "savannah"),
    assets!(ctype!(Mushroom, "mushroom_creeper", Passive, Creature, 1.0, 1.7, melee: 0,
        attrs: &[], afraid: NONE_IDS, inflict: NONE_EFFECTS,
        dying: &[Effect { effect: POISON, duration: 100, amplifier: 1 }], attacking: NONE_IDS,
        replacers: &[Replacer { matches: &[GRASS_BLOCK, DIRT], bound: 3, into: MYCELIUM }],
        shear: None, sounds: PLANT,
        spawn: DayMonsterAbove, OnGround, MotionBlockingNoLeaves, config: "allowMushroomCreeperSpawning",
        charged: "creeper_armor_4", sheared_model: None), "mushroom"),
    assets!(ctype!(Swamp, "swamp_creeper", Hostile, Monster, 0.7, 1.7, melee: 0,
        attrs: &[(Attr::SwimSpeed, 2.0)], afraid: FELINES, inflict: NONE_EFFECTS, dying: NONE_EFFECTS,
        attacking: NONE_IDS, replacers: NONE_REPL, shear: None, sounds: PLANT,
        spawn: MonsterAbove, OnGround, MotionBlockingNoLeaves, config: "allowSwampCreeperSpawning",
        charged: "creeper_armor", sheared_model: None), "swamp"),
    assets!(ctype!(Dripstone, "dripstone_creeper", Hostile, Monster, 0.6, 1.7, melee: 0,
        attrs: &[(Attr::MaxHealth, 12.0)], afraid: FELINES, inflict: NONE_EFFECTS, dying: NONE_EFFECTS,
        attacking: NONE_IDS, replacers: NONE_REPL, shear: None, sounds: STONE,
        spawn: MonsterCave, OnGround, MotionBlockingNoLeaves, config: "allowDripstoneCreeperSpawning",
        charged: "creeper_armor_2", sheared_model: None), "dripstone"),
    assets!(ctype!(Cave, "cave_creeper", Hostile, Monster, 0.7, 1.7, melee: 0,
        attrs: &[(Attr::MaxHealth, 25.0), (Attr::KnockbackResistance, 0.5)], afraid: FELINES,
        inflict: NONE_EFFECTS, dying: NONE_EFFECTS, attacking: NONE_IDS,
        replacers: &[Replacer { matches: &[STONE_BLOCK], bound: 100, into: COAL_ORE }],
        shear: None, sounds: STONE,
        spawn: MonsterCave, OnGround, MotionBlockingNoLeaves, config: "allowCaveCreeperSpawning",
        charged: "creeper_armor_2", sheared_model: None), "cave"),
    assets!(ctype!(DarkOak, "dark_oak_creeper", Hostile, Monster, 0.7, 1.7, melee: 0,
        attrs: &[], afraid: FELINES,
        inflict: &[Effect { effect: BLINDNESS, duration: 100, amplifier: 0 }], dying: NONE_EFFECTS,
        attacking: NONE_IDS, replacers: NONE_REPL, shear: None, sounds: WOOD,
        spawn: MonsterAbove, OnGround, MotionBlockingNoLeaves, config: "allowDarkOakCreeperSpawning",
        charged: "creeper_armor_3", sheared_model: None), "dark_oak"),
    assets!(ctype!(Spruce, "spruce_creeper", Hostile, Monster, 0.6, 1.7, melee: 0,
        attrs: &[], afraid: FELINES, inflict: NONE_EFFECTS, dying: NONE_EFFECTS, attacking: NONE_IDS,
        replacers: &[Replacer { matches: &[GRASS_BLOCK, DIRT], bound: 3, into: PODZOL }],
        shear: None, sounds: STONE,
        spawn: MonsterAbove, OnGround, MotionBlockingNoLeaves, config: "allowSpruceCreeperSpawning",
        charged: "creeper_armor_2", sheared_model: None), "spruce"),
    assets!(ctype!(Beach, "beach_creeper", Hostile, Monster, 0.6, 1.7, melee: 0,
        attrs: &[(Attr::MaxHealth, 15.0), (Attr::SwimSpeed, 2.0)], afraid: FELINES,
        inflict: NONE_EFFECTS, dying: NONE_EFFECTS, attacking: NONE_IDS, replacers: NONE_REPL,
        shear: None, sounds: SAND,
        spawn: MonsterAbove, OnGround, MotionBlockingNoLeaves, config: "allowBeachCreeperSpawning",
        charged: "creeper_armor_2", sheared_model: None), "beach"),
    assets!(ctype!(Snowy, "snowy_creeper", Neutral, Monster, 0.7, 1.7, melee: 5,
        attrs: &[(Attr::AttackDamage, 4.0)], afraid: NONE_IDS, inflict: NONE_EFFECTS, dying: NONE_EFFECTS,
        attacking: &[STRAY], replacers: NONE_REPL, shear: None, sounds: DEFAULT_SOUNDS,
        spawn: DayMonsterAbove, OnGround, MotionBlockingNoLeaves, config: "allowSnowyCreeperSpawning",
        charged: "creeper_armor", sheared_model: None), "snowy"),
    {
        let mut t = ctype!(Ocean, "ocean_creeper", Pufferfish, Monster, 0.7, 1.7, melee: 0,
            attrs: &[(Attr::MaxHealth, 16.0), (Attr::MovementSpeed, 1.7), (Attr::EntityInteractionRange, 2.5),
                     (Attr::SwimSpeed, 1.7)],
            afraid: NONE_IDS, inflict: NONE_EFFECTS, dying: NONE_EFFECTS, attacking: NONE_IDS,
            replacers: NONE_REPL, shear: None, sounds: OCEAN_SOUNDS,
            spawn: Water, InWater, MotionBlockingNoLeaves, config: "allowOceanCreeperSpawning",
            charged: "creeper_armor_4", sheared_model: None);
        // Valeurs de repli (non-PufferfishCreeper) ; les vraies dépendent de l'état : `ocean_texture`.
        t.texture = "creeperoverhaul:textures/entity/ocean/brown_1.png";
        t.glowing_texture = "creeperoverhaul:textures/entity/ocean/glow.png";
        t.model = "creeperoverhaul:geo/ocean_1.geo.json";
        t.animation = "creeperoverhaul:animations/ocean.animation.json";
        t
    },
    assets!(ctype!(Birch, "birch_creeper", Hostile, Monster, 0.6, 1.7, melee: 0,
        attrs: &[(Attr::MaxHealth, 20.0)], afraid: FELINES, inflict: NONE_EFFECTS, dying: NONE_EFFECTS,
        attacking: NONE_IDS, replacers: NONE_REPL, shear: None, sounds: WOOD,
        spawn: MonsterAbove, OnGround, MotionBlockingNoLeaves, config: "allowBirchCreeperSpawning",
        charged: "creeper_armor_3", sheared_model: None), "birch"),
];

pub fn creeper_type(kind: Kind) -> &'static CreeperType {
    // L'ordre du tableau suit l'ordre des variantes de `Kind`.
    &CREEPER_TYPES[kind as usize]
}

pub fn creeper_type_by_id(entity_id: &str) -> Option<&'static CreeperType> {
    CREEPER_TYPES.iter().find(|t| t.entity_id == entity_id)
}

impl CreeperType {
    /// Valeur de base d'un attribut pour ce type (override du type, sinon défaut).
    pub fn attribute(&self, attr: Attr) -> f64 {
        self.attributes
            .iter()
            .rev() // le dernier `builder.add` gagne
            .find(|(a, _)| *a == attr)
            .map(|(_, v)| *v)
            .unwrap_or_else(|| default_attribute(attr))
    }

    /// `CreeperType.isShearable()`
    pub fn is_shearable(&self) -> bool {
        self.shear_drop.is_some()
    }

    /// `BaseCreeper.isExplodingCreeper()` : melee == 0.
    pub fn is_exploding(&self) -> bool {
        self.melee == 0
    }

    /// Le Pufferfish a ses propres règles (voir `pufferfish_*`).
    pub fn is_afraid_of(&self, entity_type: &str) -> bool {
        self.afraid_of.contains(&entity_type)
    }
}

// ---------------------------------------------------------------------------
// Attributs effectifs (BaseCreeper.getAttributeValue / getSpeed)
// ---------------------------------------------------------------------------

/// `BaseCreeper.getAttributeValue` : ATTACK_DAMAGE ×2 si chargé.
pub fn effective_attribute(base: f64, attr: Attr, powered: bool) -> f64 {
    base * if attr == Attr::AttackDamage && powered { 2.0 } else { 1.0 }
}

/// `BaseCreeper.getSpeed` : ×1.5 si chargé.
pub fn effective_speed(raw_speed: f32, powered: bool) -> f32 {
    raw_speed * if powered { 1.5 } else { 1.0 }
}

/// `BaseCreeper.getAttackBoundingBox` : boîte gonflée de (reach, 0, reach).
pub fn attack_box_inflation(reach: Option<f64>) -> (f64, f64, f64) {
    let r = reach.unwrap_or(0.0);
    (r, 0.0, r)
}

// ---------------------------------------------------------------------------
// Mèche / gonflement (BaseCreeper.tick, causeFallDamage, getSwelling)
// ---------------------------------------------------------------------------

pub const DEFAULT_MAX_SWELL: i32 = 30;

/// État de la mèche (persisté : `Fuse` en NBT).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fuse {
    pub old_swell: i32,
    pub swell: i32,
    pub max_swell: i32,
}

impl Default for Fuse {
    fn default() -> Self {
        Fuse { old_swell: 0, swell: 0, max_swell: DEFAULT_MAX_SWELL }
    }
}

/// Résultat d'un tick de mèche.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FuseTick {
    /// Jouer le son d'amorçage (volume 1.0, pitch 0.5) + GameEvent PRIME_FUSE.
    pub prime: bool,
    /// Le creeper doit exploser (`explode()`).
    pub explode: bool,
    /// Nouvelle direction de gonflement (1 si allumé).
    pub swell_dir: i32,
}

impl Fuse {
    /// `BaseCreeper.tick()` (partie mèche), exécuté avant `super.tick()`.
    pub fn tick(&mut self, alive: bool, ignited: bool, swell_dir: i32) -> FuseTick {
        let mut out = FuseTick { swell_dir, ..FuseTick::default() };
        if !alive {
            return out;
        }
        self.old_swell = self.swell;
        if ignited {
            out.swell_dir = 1;
        }
        let i = out.swell_dir;
        if i > 0 && self.swell == 0 {
            out.prime = true;
        }
        self.swell += i;
        if self.swell < 0 {
            self.swell = 0;
        }
        if self.swell >= self.max_swell {
            self.swell = self.max_swell;
            out.explode = true;
        }
        out
    }

    /// `BaseCreeper.causeFallDamage` : la chute accélère la mèche sans la faire exploser.
    pub fn on_fall(&mut self, fall_distance: f32) {
        self.swell += (fall_distance * 1.5) as i32;
        if self.swell > self.max_swell - 5 {
            self.swell = self.max_swell - 5;
        }
    }

    /// `BaseCreeper.getSwelling(partialTicks)`.
    pub fn swelling(&self, partial: f32) -> f32 {
        lerp_f32(partial, self.old_swell as f32, self.swell as f32) / (self.max_swell as f32 - 2.0)
    }

    /// Lecture NBT : `Fuse` (short, type 99 = numérique) n'est lu que s'il est présent.
    pub fn load_fuse(&mut self, fuse: Option<i16>) {
        if let Some(f) = fuse {
            self.max_swell = f as i32;
        }
    }

    /// Écriture NBT : `Fuse` en short.
    pub fn saved_fuse(&self) -> i16 {
        self.max_swell as i16
    }
}

pub const NBT_SHEARED: &str = "Sheared";
pub const NBT_FUSE: &str = "Fuse";
pub const NBT_VARIANT: &str = "Variant";

pub fn lerp_f32(delta: f32, start: f32, end: f32) -> f32 {
    start + delta * (end - start)
}

// ---------------------------------------------------------------------------
// canSwell / cible du golem de fer
// ---------------------------------------------------------------------------

/// `canSwell()` selon la classe Java.
/// - BaseCreeper : `isExplodingCreeper()` ;
/// - NeutralCreeper (et Passive) : `super && (isAngry || isIgnited)` ;
/// - PufferfishCreeper : `false`.
pub fn can_swell(t: &CreeperType, angry: bool, ignited: bool) -> bool {
    match t.behavior {
        Behavior::Hostile => t.is_exploding(),
        Behavior::Neutral | Behavior::Passive => t.is_exploding() && (angry || ignited),
        Behavior::Pufferfish => false,
    }
}

/// `CreeperSwellGoal.canUse()` : `canSwell && (ignited || SwellGoal.canUse())`.
/// `SwellGoal.canUse()` vanilla : `swellDir > 0 || (target != null && distSqr(target) < 9)`.
pub fn swell_goal_can_use(can_swell: bool, ignited: bool, swell_dir: i32, target_dist_sqr: Option<f64>) -> bool {
    let vanilla = swell_dir > 0 || matches!(target_dist_sqr, Some(d) if d < 9.0);
    can_swell && (ignited || vanilla)
}

/// `IronGolemMixin` : pour un BaseCreeper, le golem le cible si `!(Passive) && !canSwell()`.
pub fn iron_golem_targets(t: &CreeperType, can_swell_now: bool) -> bool {
    t.behavior != Behavior::Passive && !can_swell_now
}

// ---------------------------------------------------------------------------
// Explosion (BaseCreeper.explode, summonCloudWithEffects, PlatformUtils)
// ---------------------------------------------------------------------------

/// `Level.ExplosionInteraction` choisi par `PlatformUtilsImpl.getInteractionForCreeper`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplosionInteraction {
    /// class_7867.field_40888
    None,
    /// class_7867.field_40890
    Mob,
}

/// `mobGriefing && CreepersConfig.destroyBlocks` ⇒ MOB, sinon NONE.
pub fn explosion_interaction(mob_griefing: bool, destroy_blocks: bool) -> ExplosionInteraction {
    if mob_griefing && destroy_blocks {
        ExplosionInteraction::Mob
    } else {
        ExplosionInteraction::None
    }
}

/// Rayon : `3.0 * (powered ? 2 : 1)`.
pub fn explosion_radius(powered: bool) -> f32 {
    3.0 * if powered { 2.0 } else { 1.0 }
}

/// Son d'explosion : catégorie BLOCKS, volume 4, pitch `(1 + (r1 - r2) * 0.2) * 0.7`.
pub const EXPLOSION_SOUND_VOLUME: f32 = 4.0;
pub fn explosion_sound_pitch(r1: f32, r2: f32) -> f32 {
    (1.0 + (r1 - r2) * 0.2) * 0.7
}

/// Remplacement d'un bloc situé **sous** une position touchée par l'explosion.
/// Retourne le nouveau bloc si une entrée s'applique (première dont `nextInt(bound)==0`).
pub fn apply_replacers(replacers: &[Replacer], block_below: &str, rng: &mut dyn Rng) -> Option<&'static str> {
    for r in replacers {
        if r.matches.contains(&block_below) {
            if rng.next_int(r.bound) == 0 {
                return Some(r.into);
            }
        }
    }
    None
}

/// Paramètres du nuage d'effets (AreaEffectCloud) à la mort par explosion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloudParams {
    pub radius: f32,
    pub radius_on_use: f32,
    pub wait_time: i32,
    pub duration: i32,
    pub radius_per_tick: f32,
}

/// Durée par défaut d'un AreaEffectCloud vanilla.
pub const VANILLA_CLOUD_DURATION: i32 = 600;

/// `summonCloudWithEffects` : rayon 2.5, -0.5 à l'usage, attente 10, durée/2, décroissance -r/durée.
/// `None` si aucun effet (pas de nuage).
pub fn cloud_params(effect_count: usize) -> Option<CloudParams> {
    if effect_count == 0 {
        return None;
    }
    let radius = 2.5f32;
    let duration = VANILLA_CLOUD_DURATION / 2;
    Some(CloudParams {
        radius,
        radius_on_use: -0.5,
        wait_time: 10,
        duration,
        radius_per_tick: -radius / duration as f32,
    })
}

// ---------------------------------------------------------------------------
// Interaction joueur (BaseCreeper.mobInteract / shear / readyForShearing)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldTool {
    /// FlintAndSteelItem ou tag `minecraft:creeper_igniters` (class_3489.field_41662).
    Igniter,
    /// ShearsItem ou tag `c:tools/shear` (ConventionalItemTags.SHEAR_TOOLS).
    Shears,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractOutcome {
    /// Son briquet (pitch `rand*0.4+0.8`), côté serveur `ignite()` + 1 dégât d'outil. Succès.
    Ignite,
    /// Son de tonte, drop de `shear_drop` (offset Y 1.7), GameEvent SHEAR, 1 dégât d'outil. Succès.
    Shear,
    /// `InteractionResult.PASS`.
    Pass,
}

/// `BaseCreeper.readyForShearing()` : `!sheared && type.isShearable()`.
pub fn ready_for_shearing(t: &CreeperType, sheared: bool) -> bool {
    !sheared && t.is_shearable()
}

pub fn mob_interact(t: &CreeperType, sheared: bool, tool: HeldTool) -> InteractOutcome {
    if t.is_exploding() && tool == HeldTool::Igniter {
        InteractOutcome::Ignite
    } else if ready_for_shearing(t, sheared) && tool == HeldTool::Shears {
        // NB : le Java ne fait jamais `setSheared(true)` dans `shear()` ; reproduit tel quel.
        InteractOutcome::Shear
    } else {
        InteractOutcome::Pass
    }
}

pub fn flint_pitch(r: f32) -> f32 {
    r * 0.4 + 0.8
}

pub const SHEAR_DROP_OFFSET_Y: f32 = 1.7;

// ---------------------------------------------------------------------------
// Attaque de mêlée (BaseCreeper.doHurtTarget, CreeperMeleeAttackGoal)
// ---------------------------------------------------------------------------

/// `CreeperMeleeAttackGoal.adjustedTickDelay` : `super + melee - 4`.
/// MeleeAttackGoal exige une mise à jour à chaque tick ⇒ `super(t) == t`.
pub fn melee_attack_delay(base_ticks: i32, melee: i32) -> i32 {
    base_ticks + melee - 4
}

/// Délai d'attaque vanilla de MeleeAttackGoal (`adjustedTickDelay(20)`).
pub const MELEE_BASE_INTERVAL: i32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeleeStep {
    /// Réinitialiser le délai, jouer le son de frappe (volume 0.5, pitch 1), `doHurtTarget`.
    Hit,
    /// À portée mais délai pas écoulé : `setAttacking(true)`.
    Windup,
    /// Hors portée : réinitialiser le délai, `setAttacking(false)`.
    OutOfReach,
}

/// `CreeperMeleeAttackGoal.checkAndPerformAttack`.
pub fn melee_step(can_reach: bool, cooldown_ready: bool) -> MeleeStep {
    if can_reach && cooldown_ready {
        MeleeStep::Hit
    } else if can_reach {
        MeleeStep::Windup
    } else {
        MeleeStep::OutOfReach
    }
}

/// `BaseCreeper.doHurtTarget` : un creeper qui peut gonfler ne frappe pas (retour `true` sans dégâts).
pub fn melee_deals_damage(can_swell_now: bool) -> bool {
    !can_swell_now
}

/// Recul appliqué à la cible : `(knockback*0.5, sin(yaw), -cos(yaw))`, et la vitesse
/// du creeper est multipliée par (0.6, 1.0, 0.6). `None` si `knockback <= 0`.
pub fn melee_knockback(knockback: f32, yaw_deg: f32) -> Option<(f32, f64, f64)> {
    if knockback as f64 > 0.0 {
        let rad = yaw_deg * (std::f32::consts::PI / 180.0);
        Some((knockback * 0.5, rad.sin() as f64, -(rad.cos()) as f64))
    } else {
        None
    }
}
pub const MELEE_SELF_VELOCITY_SCALE: (f64, f64, f64) = (0.6, 1.0, 0.6);

// ---------------------------------------------------------------------------
// Objectifs d'IA (registerGoals / registerAttackGoals / registerMovementGoals)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    Float,
    /// CreeperSwellGoal
    Swell,
    /// CreeperAvoidEntitiesGoal(maxDistance, walk, sprint)
    AvoidEntities { max_distance: f32, walk: f64, sprint: f64 },
    WaterAvoidingRandomStroll { speed: f64 },
    RandomSwimming { speed: f64, interval: i32 },
    LookAtPlayer { distance: f32 },
    RandomLookAround,
    /// CreeperMeleeAttackGoal(speed, followingTargetEvenIfNotSeen)
    MeleeAttack { speed: f64, follow_unseen: bool },
    /// PufferfishCreeper.PuffGoal
    Puff,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TargetGoal {
    /// NearestAttackableTargetGoal(Player, mustSee=true, plugins.canAttack)
    NearestPlayerIfAllowed,
    /// NearestAttackableTargetGoal(Player, mustSee=true, this::isAngryAt)
    NearestPlayerIfAngry,
    /// NearestAttackableTargetGoal(<entité>, mustSee=true)
    NearestEntity(&'static str),
    /// HurtByTargetGoal()
    HurtBy,
}

/// Liste ordonnée (priorité, objectif) exactement comme le Java les enregistre.
pub fn goals(t: &CreeperType) -> Vec<(i32, Goal)> {
    let mut g = vec![
        (2, Goal::Swell),
        (3, Goal::AvoidEntities { max_distance: 6.0, walk: 1.0, sprint: 1.2 }),
    ];
    if t.behavior.is_water() {
        g.push((5, Goal::RandomSwimming { speed: 1.0, interval: 40 }));
    } else {
        g.push((1, Goal::Float));
        g.push((5, Goal::WaterAvoidingRandomStroll { speed: 0.8 }));
    }
    g.push((6, Goal::LookAtPlayer { distance: 8.0 }));
    g.push((6, Goal::RandomLookAround));
    match t.behavior {
        Behavior::Hostile | Behavior::Neutral => {
            g.push((4, Goal::MeleeAttack { speed: 1.0, follow_unseen: false }))
        }
        Behavior::Pufferfish => g.push((4, Goal::MeleeAttack { speed: 3.0, follow_unseen: false })),
        Behavior::Passive => {}
    }
    if t.behavior == Behavior::Pufferfish {
        g.push((1, Goal::Puff));
    }
    g
}

pub fn target_goals(t: &CreeperType) -> Vec<(i32, TargetGoal)> {
    let mut g: Vec<(i32, TargetGoal)> =
        t.attacking_entities.iter().map(|e| (1, TargetGoal::NearestEntity(e))).collect();
    match t.behavior {
        Behavior::Hostile | Behavior::Pufferfish => g.push((1, TargetGoal::NearestPlayerIfAllowed)),
        Behavior::Neutral => g.push((1, TargetGoal::NearestPlayerIfAngry)),
        Behavior::Passive => {}
    }
    if should_revenge(t) {
        g.push((2, TargetGoal::HurtBy));
    }
    g
}

/// `shouldRevenge()` : false uniquement pour PassiveCreeper.
pub fn should_revenge(t: &CreeperType) -> bool {
    t.behavior != Behavior::Passive
}

// ---------------------------------------------------------------------------
// CreeperAvoidEntitiesGoal
// ---------------------------------------------------------------------------

/// Boîte de recherche : `getBoundingBox().inflate(maxDistance, 3.0, maxDistance)`.
pub fn avoid_search_inflation(max_distance: f32) -> (f64, f64, f64) {
    (max_distance as f64, 3.0, max_distance as f64)
}

/// `getNearestEntity` : premier élément de distance strictement minimale.
pub fn nearest_index(dist_sqr: &[f64]) -> Option<usize> {
    let mut last = -1.0f64;
    let mut idx = None;
    for (i, &d) in dist_sqr.iter().enumerate() {
        if last == -1.0 || d < last {
            idx = Some(i);
            last = d;
        }
    }
    idx
}

/// La position de fuite est valide si elle n'est pas plus proche de la menace que le creeper.
pub fn avoid_target_valid(threat_to_away_sqr: f64, threat_to_creeper_sqr: f64) -> bool {
    !(threat_to_away_sqr < threat_to_creeper_sqr)
}

/// Paramètres de `DefaultRandomPos.getPosAway(creeper, 16, 7, menace)`.
pub const AVOID_POS_HORIZONTAL: i32 = 16;
pub const AVOID_POS_VERTICAL: i32 = 7;

/// `tick()` : sprint si la menace est à moins de 7 blocs (dist² < 49).
pub fn avoid_speed(dist_sqr: f64, walk: f64, sprint: f64) -> f64 {
    if dist_sqr < 49.0 {
        sprint
    } else {
        walk
    }
}

/// `isAfraidOf` : type listé, ou (pour un LivingEntity) un plugin le demande.
/// Les plugins Java n'existent pas sous Horizon : `plugin_afraid` vaut toujours `false` côté lib.
pub fn is_afraid_of(t: &CreeperType, entity_type: &str, plugin_afraid: bool) -> bool {
    t.is_afraid_of(entity_type) || plugin_afraid
}

// ---------------------------------------------------------------------------
// NeutralCreeper
// ---------------------------------------------------------------------------

/// `TimeUtil.rangeOfSeconds(20, 39)` = UniformInt(400, 780) ticks.
pub const ANGER_MIN_TICKS: i32 = 20 * 20;
pub const ANGER_MAX_TICKS: i32 = 39 * 20;

/// `startPersistentAngerTimer` : `UniformInt.sample` = min + nextInt(max - min + 1).
pub fn sample_anger_time(rng: &mut dyn Rng) -> i32 {
    ANGER_MIN_TICKS + rng.next_int(ANGER_MAX_TICKS - ANGER_MIN_TICKS + 1)
}

/// `NeutralCreeper.canAttack` : refusé si un plugin l'interdit, sinon comportement vanilla.
pub fn neutral_can_attack(plugins_allow: bool, vanilla: bool) -> bool {
    plugins_allow && vanilla
}

// ---------------------------------------------------------------------------
// PassiveCreeper.getWalkTargetValue
// ---------------------------------------------------------------------------

pub fn passive_walk_target_value(block_below: &str, brightness: f32) -> f32 {
    let grass_like = block_below == GRASS_BLOCK || block_below == PODZOL || block_below == MYCELIUM;
    if grass_like {
        10.0
    } else {
        brightness - 0.5
    }
}

// ---------------------------------------------------------------------------
// WaterCreeper (+ WaterCreeperMoveControl, BaseCreeperMixin fabric)
// ---------------------------------------------------------------------------

/// Air maximal remis quand le creeper aquatique est dans l'eau.
pub const WATER_CREEPER_AIR: i32 = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AirTick {
    pub new_air: i32,
    /// Dégâts `dryOut` (2.0) à infliger ce tick.
    pub dry_out_damage: bool,
}

/// `WaterCreeper.baseTick` (après `super.baseTick()`, avec l'air lu avant).
pub fn water_creeper_air(air_before: i32, alive: bool, in_water_or_bubble: bool) -> AirTick {
    if alive && !in_water_or_bubble {
        let mut air = air_before - 1;
        let mut dmg = false;
        if air == -20 {
            air = 0;
            dmg = true;
        }
        AirTick { new_air: air, dry_out_damage: dmg }
    } else {
        AirTick { new_air: WATER_CREEPER_AIR, dry_out_damage: false }
    }
}
pub const DRY_OUT_DAMAGE: f32 = 2.0;

/// `WaterCreeper.travel` dans l'eau : vitesse relative 0.01 puis vitesse ×(0.9, 0.5, 0.9),
/// et -0.005 en Y sans cible. Retourne la vélocité après `move`.
pub const WATER_TRAVEL_SPEED: f32 = 0.01;
pub fn water_travel_velocity(v: (f64, f64, f64), has_target: bool) -> (f64, f64, f64) {
    let mut out = (v.0 * 0.9, v.1 * 0.5, v.2 * 0.9);
    if !has_target {
        out.1 += -0.005;
    }
    out
}

/// `WaterCreeper.aiStep` : hors de l'eau, au sol et collision verticale ⇒ saut de « flop ».
pub fn flop_impulse(in_water: bool, on_ground: bool, vertical_collision: bool, rng: &mut dyn Rng) -> Option<(f64, f64, f64)> {
    if !in_water && on_ground && vertical_collision {
        let x = (rng.next_float() * 2.0 - 1.0) * 0.05;
        let z = (rng.next_float() * 2.0 - 1.0) * 0.05;
        Some((x as f64, 0.4, z as f64))
    } else {
        None
    }
}

/// Entrées de `WaterCreeperMoveControl.tick`.
#[derive(Clone, Copy, Debug)]
pub struct WaterMoveInput {
    pub eyes_in_water: bool,
    pub operation_move_to: bool,
    pub navigation_done: bool,
    pub speed_modifier: f64,
    pub swim_speed: f64,
    /// `getSpeed()` actuel (déjà ×1.5 si chargé).
    pub current_speed: f32,
    pub powered: bool,
    pub wanted: (f64, f64, f64),
    pub pos: (f64, f64, f64),
    pub yaw: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterMoveOutput {
    /// Valeur passée à `setSpeed`.
    pub new_speed: f32,
    /// Somme ajoutée à la vélocité Y.
    pub dy: f64,
    /// Nouveau yaw (et yBodyRot), si la cible a un décalage horizontal.
    pub new_yaw: Option<f32>,
}

/// `Mth.wrapDegrees(float)`.
pub fn wrap_degrees(v: f32) -> f32 {
    let mut f = v % 360.0;
    if f >= 180.0 {
        f -= 360.0;
    }
    if f < -180.0 {
        f += 360.0;
    }
    f
}

/// `MoveControl.rotlerp`.
pub fn rotlerp(a: f32, b: f32, max: f32) -> f32 {
    let mut f = wrap_degrees(b - a);
    if f > max {
        f = max;
    }
    if f < -max {
        f = -max;
    }
    let mut g = a + f;
    if g < 0.0 {
        g += 360.0;
    } else if g > 360.0 {
        g -= 360.0;
    }
    g
}

pub fn water_move_tick(i: WaterMoveInput) -> WaterMoveOutput {
    let mut dy = 0.0;
    if i.eyes_in_water {
        dy += 0.0025;
    }
    if i.operation_move_to && !i.navigation_done {
        let f = (i.speed_modifier * i.swim_speed) as f32;
        let new_speed = lerp_f32(0.125, i.current_speed, f);
        let speed_now = effective_speed(new_speed, i.powered);
        let d = i.wanted.0 - i.pos.0;
        let e = i.wanted.1 - i.pos.1;
        let g = i.wanted.2 - i.pos.2;
        if e != 0.0 {
            let h = (d * d + e * e + g * g).sqrt();
            dy += speed_now as f64 * (e / h) * 0.05;
        }
        let mut new_yaw = None;
        if d != 0.0 || g != 0.0 {
            let target = (g.atan2(d) * 180.0 / (std::f32::consts::PI as f64)) as f32 - 90.0;
            new_yaw = Some(rotlerp(i.yaw, target, 90.0));
        }
        WaterMoveOutput { new_speed, dy, new_yaw }
    } else {
        WaterMoveOutput { new_speed: 0.0, dy, new_yaw: None }
    }
}

/// `BaseCreeperMixin.goDownInWater` : Δy = -0.04 × swim_speed.
pub fn go_down_in_water_dy(swim_speed: f64) -> f64 {
    -0.04 * swim_speed
}

/// `BaseCreeperMixin.jumpInLiquid` : Δy = +0.04 × swim_speed.
pub fn jump_in_liquid_dy(swim_speed: f64) -> f64 {
    0.04 * swim_speed
}

/// `BaseCreeperMixin.moveRelative` : vitesse ×swim_speed dans l'eau si affecté par les fluides
/// et ne peut pas se tenir dessus.
pub fn move_relative_speed(speed: f32, in_water: bool, affected_by_fluids: bool, can_stand_on_fluid: bool, swim_speed: f64) -> f32 {
    if in_water && affected_by_fluids && !can_stand_on_fluid {
        speed * swim_speed as f32
    } else {
        speed
    }
}

// ---------------------------------------------------------------------------
// PufferfishCreeper
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PuffVariant {
    Teal,
    Brown,
}

impl PuffVariant {
    /// `Variant.byId` : 0 ⇒ TEAL, sinon BROWN.
    pub fn by_id(id: u8) -> Self {
        if id == 0 { PuffVariant::Teal } else { PuffVariant::Brown }
    }
    pub fn id(self) -> u8 {
        match self {
            PuffVariant::Teal => 0,
            PuffVariant::Brown => 1,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            PuffVariant::Teal => "teal",
            PuffVariant::Brown => "brown",
        }
    }
    /// `finalizeSpawn` : `nextBoolean() ? TEAL : BROWN`.
    pub fn roll(rng: &mut dyn Rng) -> Self {
        if rng.next_bool() { PuffVariant::Teal } else { PuffVariant::Brown }
    }
    /// Lecture NBT : `Variant == 0 ? 0 : 1`.
    pub fn from_nbt(b: i8) -> Self {
        if b == 0 { PuffVariant::Teal } else { PuffVariant::Brown }
    }
}

/// État de gonflement (compteurs serveur + PUFF_STATE synchronisé).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Puff {
    pub inflate_counter: i32,
    pub deflate_timer: i32,
    pub state: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PuffSound {
    Inflate,
    Deflate,
}

impl Puff {
    /// `PufferfishCreeper.tick` (serveur, vivant, IA effective) avant `super.tick()`.
    pub fn tick(&mut self, server: bool, alive: bool, effective_ai: bool) -> Option<PuffSound> {
        if !(server && alive && effective_ai) {
            return None;
        }
        let mut sound = None;
        if self.inflate_counter > 0 {
            if self.state == 0 {
                sound = Some(PuffSound::Inflate);
                self.state = 1;
            } else if self.inflate_counter > 40 && self.state == 1 {
                sound = Some(PuffSound::Inflate);
                self.state = 2;
            }
            self.inflate_counter += 1;
        } else if self.state != 0 {
            if self.deflate_timer > 60 && self.state == 2 {
                sound = Some(PuffSound::Deflate);
                self.state = 1;
            } else if self.deflate_timer > 100 && self.state == 1 {
                sound = Some(PuffSound::Deflate);
                self.state = 0;
            }
            self.deflate_timer += 1;
        }
        sound
    }

    /// `PuffGoal.start()`.
    pub fn goal_start(&mut self) {
        self.inflate_counter = 1;
        self.deflate_timer = 0;
    }

    /// `PuffGoal.stop()`.
    pub fn goal_stop(&mut self) {
        self.inflate_counter = 0;
    }

    /// `getPuffId()` : 0⇒1, 1⇒2, sinon 3.
    pub fn puff_id(&self) -> u8 {
        match self.state {
            0 => 1,
            1 => 2,
            _ => 3,
        }
    }

    /// `getDefaultDimensions` : DIMENSIONS[puffId-1].
    pub fn dimensions(&self) -> (f32, f32) {
        PUFF_DIMENSIONS[(self.puff_id() - 1) as usize]
    }

    /// Dégâts de `doHurtTarget` : `(6 + state) * (powered ? 2 : 1)`.
    pub fn attack_damage(&self, powered: bool) -> f32 {
        (6.0 + self.state as f32) * if powered { 2.0 } else { 1.0 }
    }

    /// Poison infligé après un coup réussi : 60×state ticks, amplificateur 0.
    pub fn sting_poison(&self) -> Effect {
        Effect { effect: POISON, duration: 60 * self.state as i32, amplifier: 0 }
    }
}

pub const PUFF_DIMENSIONS: [(f32, f32); 3] = [(0.6875, 1.125), (0.625, 0.9375), (1.1, 1.375)];

/// `PuffGoal.canUse` : joueurs dans `getBoundingBox().inflate(6.0)`.
pub const PUFF_GOAL_RANGE: f64 = 6.0;

/// Prédicat TARGETS : pas dans le tag `minecraft:not_scary_for_pufferfish` (EntityTypeTags
/// field_48283), pas créatif/spectateur, vivant.
pub fn pufferfish_can_touch(not_scary_tagged: bool, creative_or_spectator: bool, alive: bool) -> bool {
    !not_scary_tagged && !creative_or_spectator && alive
}

/// Texture dynamique de l'océan : `textures/entity/ocean/<variant>_<puffId>.png`.
pub fn ocean_texture(variant: PuffVariant, puff: &Puff) -> String {
    format!("creeperoverhaul:textures/entity/ocean/{}_{}.png", variant.name(), puff.puff_id())
}

/// Modèle dynamique de l'océan : `geo/ocean_<puffId>.geo.json`.
pub fn ocean_model(puff: &Puff) -> String {
    format!("creeperoverhaul:geo/ocean_{}.geo.json", puff.puff_id())
}

/// Son blessé : pour l'océan, `puffId == 3` ⇒ inflated, sinon deflated.
pub fn hurt_sound(t: &CreeperType, puff: Option<&Puff>) -> Option<&'static str> {
    if t.kind == Kind::Ocean {
        Some(match puff {
            Some(p) if p.puff_id() == 3 => SND_OCEAN_HURT_INFLATED,
            _ => SND_OCEAN_HURT_DEFLATED,
        })
    } else {
        t.sounds.hurt
    }
}

// ---------------------------------------------------------------------------
// Animations (BaseCreeper.animate / WaterCreeper.animate) — client
// ---------------------------------------------------------------------------

pub const ANIM_WALK: &str = "animation.creeper.walk";
pub const ANIM_IDLE: &str = "animation.creeper.idle";
pub const ANIM_ATTACK: &str = "animation.creeper.attack";
pub const ANIM_FLOP: &str = "animation.creeper.flop";
pub const ANIM_SWIM: &str = "animation.creeper.swim";

/// Retourne l'animation à jouer, ou `None` pour garder l'attaque en cours.
pub fn pick_animation(water: bool, attacking: bool, attack_running: bool, in_water: bool, moving: bool) -> Option<&'static str> {
    if attacking {
        return Some(ANIM_ATTACK);
    }
    if attack_running {
        return None;
    }
    if water && !in_water {
        return Some(ANIM_FLOP);
    }
    Some(match (water, moving) {
        (true, true) => ANIM_SWIM,
        (false, true) => ANIM_WALK,
        (_, false) => ANIM_IDLE,
    })
}

// ---------------------------------------------------------------------------
// Apparition (ModSpawns + CreepersFabric.addCreepers/removeCreepers)
// ---------------------------------------------------------------------------

/// Contexte d'évaluation d'une règle d'apparition.
#[derive(Clone, Copy, Debug)]
pub struct SpawnCtx<'a> {
    pub y: i32,
    pub sea_level: i32,
    pub peaceful: bool,
    pub block_below: &'a str,
    pub below_in_dirt_tag: bool,
    pub below_is_leaves: bool,
    pub fluid_below_is_water: bool,
    pub block_above: &'a str,
    /// `Monster.isDarkEnoughToSpawn` (class_1588.method_20679).
    pub dark_enough: bool,
    /// `Mob.checkMobSpawnRules` (class_1588.method_20636).
    pub mob_spawn_rules: bool,
}

pub fn check_spawn_rule(rule: SpawnRule, c: &SpawnCtx<'_>) -> bool {
    match rule {
        SpawnRule::MonsterCave => {
            c.y < c.sea_level && c.block_below != GRASS_BLOCK && !c.peaceful && c.dark_enough && c.mob_spawn_rules
        }
        SpawnRule::MonsterAbove => c.y > c.sea_level && !c.peaceful && c.dark_enough && c.mob_spawn_rules,
        SpawnRule::Water => {
            let i = c.sea_level;
            let j = i - 13;
            c.y >= j && c.y <= i && c.fluid_below_is_water && c.block_above == WATER
        }
        SpawnRule::DayMonsterAbove => {
            let grass_like = c.block_below == GRASS_BLOCK
                || c.block_below == PODZOL
                || c.block_below == MYCELIUM
                || c.below_in_dirt_tag;
            c.y > c.sea_level && !c.peaceful && c.mob_spawn_rules && (grass_like || c.below_is_leaves)
        }
    }
}

/// Configuration (CreepersConfig + SpawningConfig + ClientConfig), défauts Java.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub destroy_blocks: bool,
    pub allow_spawning: bool,
    /// Indexé par `Kind as usize`.
    pub allow_kind: [bool; 16],
    /// Client : remplacer le creeper vanilla (rendu ; non porté).
    pub replace_default_creeper: bool,
    /// Client : afficher son cosmétique (non porté).
    pub show_cosmetic: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            destroy_blocks: true,
            allow_spawning: true,
            allow_kind: [true; 16],
            replace_default_creeper: true,
            show_cosmetic: true,
        }
    }
}

impl Config {
    /// `ModSpawns.getPredicate` : `type.canSpawn() && allowSpawning && règle`.
    pub fn spawn_allowed(&self, t: &CreeperType, c: &SpawnCtx<'_>) -> bool {
        self.allow_kind[t.kind as usize] && self.allow_spawning && check_spawn_rule(t.spawn_rule, c)
    }

    /// Applique un réglage par sa clé Java (`destroyBlocks`, `allowSpawning`, `allow…CreeperSpawning`).
    pub fn set(&mut self, key: &str, value: bool) -> bool {
        match key {
            "destroyBlocks" => self.destroy_blocks = value,
            "allowSpawning" => self.allow_spawning = value,
            "replaceDefaultCreeper" => self.replace_default_creeper = value,
            "showCosmetic" => self.show_cosmetic = value,
            _ => match CREEPER_TYPES.iter().find(|t| t.config_key == key) {
                Some(t) => self.allow_kind[t.kind as usize] = value,
                None => return false,
            },
        }
        true
    }
}

/// Sélecteur de biome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BiomeSel {
    Tag(&'static str),
    /// Les deux tags.
    TagAnd(&'static str, &'static str),
    /// Premier tag sans le second.
    TagAndNot(&'static str, &'static str),
    Keys(&'static [&'static str]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BiomeSpawn {
    pub selector: BiomeSel,
    /// `BiomeSelectors.foundInOverworld()` ajouté par `addCreeper`.
    pub overworld_only: bool,
    pub entity: Kind,
    pub weight: i32,
    pub min: i32,
    pub max: i32,
}

/// class_1972.field_9441 / field_9408 / field_9439
pub const OCEAN_BIOMES: &[&str] = &["minecraft:lukewarm_ocean", "minecraft:warm_ocean", "minecraft:deep_lukewarm_ocean"];

const fn add(sel: BiomeSel, entity: Kind) -> BiomeSpawn {
    BiomeSpawn { selector: sel, overworld_only: true, entity, weight: 75, min: 2, max: 2 }
}
const fn cave(sel: BiomeSel) -> BiomeSpawn {
    BiomeSpawn { selector: sel, overworld_only: true, entity: Kind::Cave, weight: 50, min: 2, max: 2 }
}

/// `CreepersFabric.addCreepers` (ordre identique).
pub static BIOME_SPAWNS: &[BiomeSpawn] = &[
    add(BiomeSel::Tag("c:is_beach"), Kind::Beach),
    cave(BiomeSel::Tag("c:is_beach")),
    add(BiomeSel::Tag("c:is_snowy"), Kind::Snowy),
    cave(BiomeSel::Tag("c:is_snowy")),
    add(BiomeSel::Tag("c:is_desert"), Kind::Desert),
    cave(BiomeSel::Tag("c:is_desert")),
    add(BiomeSel::Tag("c:is_hill"), Kind::Hills),
    cave(BiomeSel::Tag("c:is_hill")),
    add(BiomeSel::Tag("c:is_savanna"), Kind::Savannah),
    cave(BiomeSel::Tag("c:is_savanna")),
    add(BiomeSel::Tag("c:is_badlands"), Kind::Badlands),
    cave(BiomeSel::Tag("c:is_badlands")),
    BiomeSpawn { selector: BiomeSel::Tag("c:is_mushroom"), overworld_only: false, entity: Kind::Mushroom, weight: 10, min: 1, max: 2 },
    add(BiomeSel::Tag("c:is_taiga"), Kind::Spruce),
    cave(BiomeSel::Tag("c:is_taiga")),
    add(BiomeSel::TagAnd("c:is_mountain", "c:is_snowy"), Kind::Hills),
    cave(BiomeSel::Tag("c:is_mountain")),
    add(BiomeSel::TagAndNot("c:is_cave", "c:no_default_monsters"), Kind::Dripstone),
    cave(BiomeSel::TagAndNot("c:is_cave", "c:no_default_monsters")),
    add(BiomeSel::Tag("c:is_jungle"), Kind::Bamboo),
    add(BiomeSel::Tag("c:is_jungle"), Kind::Jungle),
    cave(BiomeSel::Tag("c:is_jungle")),
    add(BiomeSel::Tag("c:is_swamp"), Kind::Swamp),
    cave(BiomeSel::Tag("c:is_swamp")),
    add(BiomeSel::Tag("c:is_dark_forest"), Kind::DarkOak),
    cave(BiomeSel::Tag("c:is_dark_forest")),
    add(BiomeSel::Tag("c:is_birch_forest"), Kind::Birch),
    cave(BiomeSel::Tag("c:is_birch_forest")),
    BiomeSpawn { selector: BiomeSel::Keys(OCEAN_BIOMES), overworld_only: false, entity: Kind::Ocean, weight: 2, min: 1, max: 1 },
    cave(BiomeSel::Keys(OCEAN_BIOMES)),
];

/// `removeCreepers` : le `minecraft:creeper` vanilla est retiré de ces biomes (union).
pub static VANILLA_CREEPER_REMOVED_FROM: &[BiomeSel] = &[
    BiomeSel::Tag("c:is_beach"),
    BiomeSel::Tag("c:is_snowy"),
    BiomeSel::Tag("c:is_desert"),
    BiomeSel::Tag("c:is_hill"),
    BiomeSel::Tag("c:is_savanna"),
    BiomeSel::Tag("c:is_badlands"),
    BiomeSel::Tag("c:is_mushroom"),
    BiomeSel::Tag("c:is_taiga"),
    BiomeSel::Tag("c:is_mountain"),
    BiomeSel::Tag("c:is_cave"),
    BiomeSel::Tag("c:is_jungle"),
    BiomeSel::Tag("c:is_swamp"),
    BiomeSel::Tag("c:is_dark_forest"),
    BiomeSel::Tag("c:is_birch_forest"),
    BiomeSel::Keys(OCEAN_BIOMES),
];

impl BiomeSel {
    /// Évalue le sélecteur sur un biome (`has_tag`, id).
    pub fn matches(&self, biome_id: &str, has_tag: &dyn Fn(&str) -> bool) -> bool {
        match *self {
            BiomeSel::Tag(t) => has_tag(t),
            BiomeSel::TagAnd(a, b) => has_tag(a) && has_tag(b),
            BiomeSel::TagAndNot(a, b) => has_tag(a) && !has_tag(b),
            BiomeSel::Keys(k) => k.contains(&biome_id),
        }
    }
}

// ---------------------------------------------------------------------------
// TinyCactusBlock
// ---------------------------------------------------------------------------

/// `Block.box(6, 0, 6, 10, 4, 10)` en unités de bloc, décalé par l'offset XZ du bloc.
pub const TINY_CACTUS_SHAPE: [f64; 6] = [6.0 / 16.0, 0.0, 6.0 / 16.0, 10.0 / 16.0, 4.0 / 16.0, 10.0 / 16.0];
pub const TINY_CACTUS_STRENGTH: f32 = 0.4;

pub fn tiny_cactus_shape(offset: (f64, f64, f64)) -> [f64; 6] {
    let s = TINY_CACTUS_SHAPE;
    [s[0] + offset.0, s[1] + offset.1, s[2] + offset.2, s[3] + offset.0, s[4] + offset.1, s[5] + offset.2]
}

/// `mayPlaceOn` : tag `minecraft:sand`, cactus, tag `minecraft:terracotta`, tag `minecraft:dirt`.
pub fn tiny_cactus_may_place_on(in_sand_tag: bool, is_cactus: bool, in_terracotta_tag: bool, in_dirt_tag: bool) -> bool {
    in_sand_tag || is_cactus || in_terracotta_tag || in_dirt_tag
}

/// `Equipable.getEquipmentSlot()` : HEAD (class_1304.field_6169).
pub const TINY_CACTUS_EQUIP_SLOT: &str = "head";

// ---------------------------------------------------------------------------
// Événements calendaires (Events) — utilisés par le rendu client
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarEvent {
    NewYears,
    Christmas,
    Halloween,
    StPatricksDay,
    AprilFools,
    None,
}

/// `Events.getCurrentEvent()` ; `month0` = mois Java `Calendar.MONTH` (0 = janvier).
pub fn current_event(month0: u32, day: u32) -> CalendarEvent {
    let m = |mm: u32, a: u32, b: u32| month0 == mm && day >= a && day <= b;
    if m(0, 1, 2) {
        CalendarEvent::NewYears
    } else if m(11, 20, 31) {
        CalendarEvent::Christmas
    } else if m(9, 25, 31) {
        CalendarEvent::Halloween
    } else if m(2, 15, 19) {
        CalendarEvent::StPatricksDay
    } else if m(3, 1, 1) {
        CalendarEvent::AprilFools
    } else {
        CalendarEvent::None
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Rng scripté.
    struct Script {
        floats: Vec<f32>,
        ints: Vec<i32>,
        bools: Vec<bool>,
    }
    impl Rng for Script {
        fn next_float(&mut self) -> f32 {
            self.floats.remove(0)
        }
        fn next_int(&mut self, bound: i32) -> i32 {
            let v = self.ints.remove(0);
            assert!(v >= 0 && v < bound);
            v
        }
        fn next_bool(&mut self) -> bool {
            self.bools.remove(0)
        }
    }
    fn ints(v: &[i32]) -> Script {
        Script { floats: vec![], ints: v.to_vec(), bools: vec![] }
    }

    #[test]
    fn sixteen_entities_registered_with_ids() {
        assert_eq!(CREEPER_TYPES.len(), 16);
        for (i, t) in CREEPER_TYPES.iter().enumerate() {
            assert_eq!(t.kind as usize, i, "ordre Kind/tableau");
            assert_eq!(t.entity_id, format!("creeperoverhaul:{}", t.path));
            assert_eq!(t.tracking_range, 8);
            assert!(creeper_type_by_id(t.entity_id).is_some());
        }
        assert_eq!(creeper_type(Kind::Ocean).entity_id, "creeperoverhaul:ocean_creeper");
        assert_eq!(creeper_type(Kind::Jungle).texture, "creeperoverhaul:textures/entity/jungle/jungle_creeper.png");
        assert_eq!(creeper_type(Kind::DarkOak).model, "creeperoverhaul:geo/dark_oak.geo.json");
    }

    #[test]
    fn behaviors_and_categories_match_mod_entities() {
        use Behavior::*;
        let expect = [
            (Kind::Jungle, Hostile), (Kind::Bamboo, Neutral), (Kind::Desert, Hostile), (Kind::Badlands, Hostile),
            (Kind::Hills, Neutral), (Kind::Savannah, Neutral), (Kind::Mushroom, Passive), (Kind::Swamp, Hostile),
            (Kind::Dripstone, Hostile), (Kind::Cave, Hostile), (Kind::DarkOak, Hostile), (Kind::Spruce, Hostile),
            (Kind::Beach, Hostile), (Kind::Snowy, Neutral), (Kind::Ocean, Pufferfish), (Kind::Birch, Hostile),
        ];
        for (k, b) in expect {
            assert_eq!(creeper_type(k).behavior, b, "{k:?}");
        }
        assert_eq!(creeper_type(Kind::Mushroom).category, MobCategory::Creature);
        assert_eq!(creeper_type(Kind::Jungle).category, MobCategory::Monster);
        assert_eq!((creeper_type(Kind::Savannah).width, creeper_type(Kind::Savannah).height), (0.6, 2.2));
        assert_eq!((creeper_type(Kind::Badlands).width, creeper_type(Kind::Badlands).height), (1.0, 1.8));
        assert_eq!((creeper_type(Kind::Bamboo).width, creeper_type(Kind::Bamboo).height), (0.6, 2.0));
    }

    #[test]
    fn attributes_match_creeper_types() {
        let o = creeper_type(Kind::Ocean);
        assert_eq!(o.attribute(Attr::MaxHealth), 16.0);
        assert_eq!(o.attribute(Attr::MovementSpeed), 1.7);
        assert_eq!(o.attribute(Attr::EntityInteractionRange), 2.5);
        assert_eq!(o.attribute(Attr::SwimSpeed), 1.7);
        assert_eq!(creeper_type(Kind::Jungle).attribute(Attr::MaxHealth), 20.0);
        assert_eq!(creeper_type(Kind::Jungle).attribute(Attr::MovementSpeed), 0.25);
        assert_eq!(creeper_type(Kind::Jungle).attribute(Attr::SwimSpeed), 1.0);
        assert_eq!(creeper_type(Kind::Badlands).attribute(Attr::KnockbackResistance), 1.0);
        assert_eq!(creeper_type(Kind::Snowy).attribute(Attr::AttackDamage), 4.0);
        assert_eq!(creeper_type(Kind::Dripstone).attribute(Attr::MaxHealth), 12.0);
        assert_eq!(effective_attribute(4.0, Attr::AttackDamage, true), 8.0);
        assert_eq!(effective_attribute(20.0, Attr::MaxHealth, true), 20.0);
        assert_eq!(effective_speed(0.2, true), 0.2 * 1.5);
    }

    #[test]
    fn fuse_primes_then_explodes_after_30_ticks() {
        let mut f = Fuse::default();
        let t = f.tick(true, false, 1);
        assert!(t.prime && !t.explode);
        assert_eq!(f.swell, 1);
        let mut exploded_at = None;
        for tick in 2..=40 {
            let t = f.tick(true, false, 1);
            assert!(!t.prime);
            if t.explode {
                exploded_at = Some(tick);
                break;
            }
        }
        assert_eq!(exploded_at, Some(30));
        assert_eq!(f.swell, 30);
    }

    #[test]
    fn fuse_ignited_forces_dir_and_clamps_at_zero() {
        let mut f = Fuse::default();
        let t = f.tick(true, false, -1);
        assert_eq!(f.swell, 0);
        assert!(!t.prime);
        let t = f.tick(true, true, -1);
        assert_eq!(t.swell_dir, 1);
        assert!(t.prime);
        // Mort : rien ne bouge.
        let before = f;
        f.tick(false, true, 1);
        assert_eq!(f, before);
    }

    #[test]
    fn fall_damage_caps_swell() {
        let mut f = Fuse::default();
        f.on_fall(10.0); // +15
        assert_eq!(f.swell, 15);
        f.on_fall(100.0);
        assert_eq!(f.swell, 25);
        f.old_swell = 20;
        assert!((f.swelling(0.5) - 22.5 / 28.0).abs() < 1e-6);
        f.load_fuse(Some(50));
        assert_eq!(f.max_swell, 50);
        f.load_fuse(None);
        assert_eq!(f.saved_fuse(), 50);
    }

    #[test]
    fn can_swell_per_class() {
        let jungle = creeper_type(Kind::Jungle);
        let hills = creeper_type(Kind::Hills);
        let bamboo = creeper_type(Kind::Bamboo);
        let ocean = creeper_type(Kind::Ocean);
        assert!(can_swell(jungle, false, false));
        assert!(!can_swell(hills, false, false));
        assert!(can_swell(hills, true, false));
        assert!(can_swell(hills, false, true));
        assert!(!can_swell(bamboo, true, true)); // melee 9
        assert!(!can_swell(ocean, true, true));
        assert!(swell_goal_can_use(true, true, -1, None));
        assert!(swell_goal_can_use(true, false, 0, Some(8.9)));
        assert!(!swell_goal_can_use(true, false, 0, Some(9.0)));
        assert!(!swell_goal_can_use(false, true, 1, Some(1.0)));
    }

    #[test]
    fn iron_golem_mixin() {
        assert!(!iron_golem_targets(creeper_type(Kind::Mushroom), false));
        assert!(!iron_golem_targets(creeper_type(Kind::Jungle), true));
        assert!(iron_golem_targets(creeper_type(Kind::Bamboo), false));
        assert!(iron_golem_targets(creeper_type(Kind::Hills), false)); // neutre calme
    }

    #[test]
    fn explosion_values() {
        assert_eq!(explosion_radius(false), 3.0);
        assert_eq!(explosion_radius(true), 6.0);
        assert_eq!(explosion_interaction(true, true), ExplosionInteraction::Mob);
        assert_eq!(explosion_interaction(true, false), ExplosionInteraction::None);
        assert_eq!(explosion_interaction(false, true), ExplosionInteraction::None);
        assert!((explosion_sound_pitch(0.5, 0.5) - 0.7).abs() < 1e-6);
        assert!((explosion_sound_pitch(1.0, 0.0) - 0.84).abs() < 1e-6);
    }

    #[test]
    fn replacers_mushroom_spruce_cave() {
        let m = creeper_type(Kind::Mushroom).replacers;
        assert_eq!(apply_replacers(m, GRASS_BLOCK, &mut ints(&[0])), Some(MYCELIUM));
        assert_eq!(apply_replacers(m, DIRT, &mut ints(&[2])), None);
        assert_eq!(apply_replacers(m, STONE_BLOCK, &mut ints(&[])), None);
        let s = creeper_type(Kind::Spruce).replacers;
        assert_eq!(apply_replacers(s, DIRT, &mut ints(&[0])), Some(PODZOL));
        let c = creeper_type(Kind::Cave).replacers;
        assert_eq!(apply_replacers(c, STONE_BLOCK, &mut ints(&[0])), Some(COAL_ORE));
        assert_eq!(apply_replacers(c, STONE_BLOCK, &mut ints(&[99])), None);
    }

    #[test]
    fn cloud_and_potions() {
        assert_eq!(cloud_params(0), None);
        let p = cloud_params(1).unwrap();
        assert_eq!((p.radius, p.radius_on_use, p.wait_time, p.duration), (2.5, -0.5, 10, 300));
        assert!((p.radius_per_tick + 2.5 / 300.0).abs() < 1e-9);
        assert_eq!(creeper_type(Kind::Mushroom).potions_when_dying, &[Effect { effect: POISON, duration: 100, amplifier: 1 }]);
        assert_eq!(creeper_type(Kind::DarkOak).inflicting_potions, &[Effect { effect: BLINDNESS, duration: 100, amplifier: 0 }]);
    }

    #[test]
    fn interact_flint_and_shears() {
        let desert = creeper_type(Kind::Desert);
        let bamboo = creeper_type(Kind::Bamboo);
        assert_eq!(mob_interact(desert, false, HeldTool::Igniter), InteractOutcome::Ignite);
        assert_eq!(mob_interact(bamboo, false, HeldTool::Igniter), InteractOutcome::Pass);
        assert_eq!(mob_interact(desert, false, HeldTool::Shears), InteractOutcome::Shear);
        assert_eq!(mob_interact(desert, true, HeldTool::Shears), InteractOutcome::Pass);
        assert_eq!(mob_interact(creeper_type(Kind::Jungle), false, HeldTool::Shears), InteractOutcome::Pass);
        assert_eq!(desert.shear_drop, Some(TINY_CACTUS));
        assert!((flint_pitch(0.5) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn melee_goal_behaviour() {
        assert_eq!(melee_attack_delay(MELEE_BASE_INTERVAL, creeper_type(Kind::Bamboo).melee), 25);
        assert_eq!(melee_attack_delay(MELEE_BASE_INTERVAL, creeper_type(Kind::Savannah).melee), 21);
        assert_eq!(melee_attack_delay(MELEE_BASE_INTERVAL, 0), 16);
        assert_eq!(melee_step(true, true), MeleeStep::Hit);
        assert_eq!(melee_step(true, false), MeleeStep::Windup);
        assert_eq!(melee_step(false, true), MeleeStep::OutOfReach);
        assert!(!melee_deals_damage(true));
        let (k, x, z) = melee_knockback(2.0, 90.0).unwrap();
        assert_eq!(k, 1.0);
        assert!((x - 1.0).abs() < 1e-6 && z.abs() < 1e-6);
        assert_eq!(melee_knockback(0.0, 0.0), None);
    }

    #[test]
    fn goals_registration_order() {
        let passive = goals(creeper_type(Kind::Mushroom));
        assert!(!passive.iter().any(|(_, g)| matches!(g, Goal::MeleeAttack { .. })));
        assert!(target_goals(creeper_type(Kind::Mushroom)).is_empty());
        let hostile = target_goals(creeper_type(Kind::Jungle));
        assert_eq!(hostile, vec![(1, TargetGoal::NearestPlayerIfAllowed), (2, TargetGoal::HurtBy)]);
        let snowy = target_goals(creeper_type(Kind::Snowy));
        assert_eq!(snowy, vec![(1, TargetGoal::NearestEntity(STRAY)), (1, TargetGoal::NearestPlayerIfAngry), (2, TargetGoal::HurtBy)]);
        let ocean = goals(creeper_type(Kind::Ocean));
        assert!(ocean.contains(&(5, Goal::RandomSwimming { speed: 1.0, interval: 40 })));
        assert!(ocean.contains(&(4, Goal::MeleeAttack { speed: 3.0, follow_unseen: false })));
        assert_eq!(ocean.last(), Some(&(1, Goal::Puff)));
        assert!(!ocean.iter().any(|(_, g)| *g == Goal::Float));
        let jungle = goals(creeper_type(Kind::Jungle));
        assert_eq!(jungle[0], (2, Goal::Swell));
        assert_eq!(jungle[1], (3, Goal::AvoidEntities { max_distance: 6.0, walk: 1.0, sprint: 1.2 }));
    }

    #[test]
    fn avoid_goal_helpers() {
        assert_eq!(nearest_index(&[]), None);
        assert_eq!(nearest_index(&[5.0, 2.0, 2.0, 9.0]), Some(1));
        assert!(avoid_target_valid(10.0, 10.0));
        assert!(!avoid_target_valid(9.0, 10.0));
        assert_eq!(avoid_speed(48.9, 1.0, 1.2), 1.2);
        assert_eq!(avoid_speed(49.0, 1.0, 1.2), 1.0);
        assert!(is_afraid_of(creeper_type(Kind::Jungle), CAT, false));
        assert!(is_afraid_of(creeper_type(Kind::Bamboo), PANDA, false));
        assert!(!is_afraid_of(creeper_type(Kind::Bamboo), CAT, false));
        assert_eq!(avoid_search_inflation(6.0), (6.0, 3.0, 6.0));
    }

    #[test]
    fn neutral_anger_range() {
        assert_eq!(sample_anger_time(&mut ints(&[0])), 400);
        assert_eq!(sample_anger_time(&mut ints(&[380])), 780);
        assert!(!neutral_can_attack(false, true));
    }

    #[test]
    fn passive_walk_target() {
        assert_eq!(passive_walk_target_value(GRASS_BLOCK, 0.0), 10.0);
        assert_eq!(passive_walk_target_value(MYCELIUM, 0.0), 10.0);
        assert_eq!(passive_walk_target_value(STONE_BLOCK, 0.75), 0.25);
    }

    #[test]
    fn water_creeper_air_and_travel() {
        assert_eq!(water_creeper_air(5, true, true), AirTick { new_air: 300, dry_out_damage: false });
        assert_eq!(water_creeper_air(5, true, false), AirTick { new_air: 4, dry_out_damage: false });
        assert_eq!(water_creeper_air(-19, true, false), AirTick { new_air: 0, dry_out_damage: true });
        assert_eq!(water_creeper_air(5, false, false).new_air, 300);
        let v = water_travel_velocity((1.0, 1.0, 1.0), false);
        assert!((v.0 - 0.9).abs() < 1e-12 && (v.1 - 0.495).abs() < 1e-12);
        let v = water_travel_velocity((1.0, 1.0, 1.0), true);
        assert_eq!(v.1, 0.5);
        let mut r = Script { floats: vec![1.0, 0.0], ints: vec![], bools: vec![] };
        let imp = flop_impulse(false, true, true, &mut r).unwrap();
        assert!((imp.0 - 0.05).abs() < 1e-6 && imp.1 == 0.4 && (imp.2 + 0.05).abs() < 1e-6);
        assert_eq!(flop_impulse(true, true, true, &mut ints(&[])), None);
    }

    #[test]
    fn water_move_control() {
        let base = WaterMoveInput {
            eyes_in_water: true,
            operation_move_to: true,
            navigation_done: false,
            speed_modifier: 1.0,
            swim_speed: 1.7,
            current_speed: 0.0,
            powered: false,
            wanted: (1.0, 0.0, 0.0),
            pos: (0.0, 0.0, 0.0),
            yaw: 0.0,
        };
        let o = water_move_tick(base);
        assert!((o.new_speed - 0.125 * 1.7).abs() < 1e-6);
        assert!((o.dy - 0.0025).abs() < 1e-12);
        // atan2(0, 1) = 0 ⇒ cible -90°, rotlerp(0, -90, 90) = -90 ⇒ +360 = 270.
        assert!((o.new_yaw.unwrap() - 270.0).abs() < 1e-4);
        let up = water_move_tick(WaterMoveInput { wanted: (0.0, 1.0, 0.0), eyes_in_water: false, ..base });
        assert!((up.dy - (0.125 * 1.7f32) as f64 * 0.05).abs() < 1e-6);
        assert_eq!(up.new_yaw, None);
        let idle = water_move_tick(WaterMoveInput { navigation_done: true, ..base });
        assert_eq!(idle.new_speed, 0.0);
        assert_eq!(wrap_degrees(190.0), -170.0);
        // wrap(10 - 350) = 20 ⇒ 370 > 360 ⇒ 10.
        assert_eq!(rotlerp(350.0, 10.0, 90.0), 10.0);
        assert_eq!(rotlerp(0.0, 180.0, 90.0), 270.0);
    }

    #[test]
    fn swim_speed_mixin() {
        assert!((go_down_in_water_dy(2.0) + 0.08).abs() < 1e-12);
        assert!((jump_in_liquid_dy(1.7) - 0.068).abs() < 1e-12);
        assert_eq!(move_relative_speed(0.02, true, true, false, 2.0), 0.04);
        assert_eq!(move_relative_speed(0.02, false, true, false, 2.0), 0.02);
        assert_eq!(move_relative_speed(0.02, true, true, true, 2.0), 0.02);
    }

    #[test]
    fn pufferfish_inflate_deflate_cycle() {
        let mut p = Puff::default();
        assert_eq!(p.tick(true, true, true), None);
        p.goal_start();
        assert_eq!(p.tick(true, true, true), Some(PuffSound::Inflate));
        assert_eq!(p.state, 1);
        let mut second = None;
        for i in 0..60 {
            if let Some(s) = p.tick(true, true, true) {
                second = Some((i, s));
                break;
            }
        }
        // inflate_counter passe de 2 à 41 ⇒ au 40e tick suivant.
        assert_eq!(second, Some((39, PuffSound::Inflate)));
        assert_eq!(p.state, 2);
        assert_eq!(p.puff_id(), 3);
        assert_eq!(p.dimensions(), (1.1, 1.375));
        p.goal_stop();
        let mut deflates = vec![];
        for i in 0..200 {
            if let Some(s) = p.tick(true, true, true) {
                deflates.push((i, s, p.state));
            }
        }
        assert_eq!(deflates, vec![(61, PuffSound::Deflate, 1), (101, PuffSound::Deflate, 0)]);
        // Client : aucune évolution.
        p.goal_start();
        assert_eq!(p.tick(false, true, true), None);
    }

    #[test]
    fn pufferfish_combat_and_variant() {
        let p = Puff { state: 2, ..Puff::default() };
        assert_eq!(p.attack_damage(false), 8.0);
        assert_eq!(p.attack_damage(true), 16.0);
        assert_eq!(p.sting_poison(), Effect { effect: POISON, duration: 120, amplifier: 0 });
        assert_eq!(Puff::default().puff_id(), 1);
        assert_eq!(Puff::default().dimensions(), (0.6875, 1.125));
        assert_eq!(PuffVariant::by_id(0), PuffVariant::Teal);
        assert_eq!(PuffVariant::by_id(7), PuffVariant::Brown);
        assert_eq!(PuffVariant::from_nbt(-3), PuffVariant::Brown);
        let mut r = Script { floats: vec![], ints: vec![], bools: vec![true, false] };
        assert_eq!(PuffVariant::roll(&mut r), PuffVariant::Teal);
        assert_eq!(PuffVariant::roll(&mut r), PuffVariant::Brown);
        assert_eq!(ocean_texture(PuffVariant::Teal, &p), "creeperoverhaul:textures/entity/ocean/teal_3.png");
        assert_eq!(ocean_model(&Puff::default()), "creeperoverhaul:geo/ocean_1.geo.json");
        assert_eq!(hurt_sound(creeper_type(Kind::Ocean), Some(&p)), Some(SND_OCEAN_HURT_INFLATED));
        assert_eq!(hurt_sound(creeper_type(Kind::Ocean), None), Some(SND_OCEAN_HURT_DEFLATED));
        assert_eq!(hurt_sound(creeper_type(Kind::Desert), None), Some(SND_SAND_HURT));
        assert!(pufferfish_can_touch(false, false, true));
        assert!(!pufferfish_can_touch(false, true, true));
    }

    #[test]
    fn sounds_table() {
        let b = creeper_type(Kind::Bamboo).sounds;
        assert_eq!(b.hit, Some(SND_PLANT_HIT));
        assert_eq!(creeper_type(Kind::Jungle).sounds.hit, None);
        assert_eq!(creeper_type(Kind::Savannah).sounds.hit, Some(SND_WOOD_HIT));
        let s = creeper_type(Kind::Snowy).sounds;
        assert_eq!((s.death, s.explosion, s.prime), (Some(SND_CREEPER_DEATH), None, Some(SND_CREEPER_PRIMED)));
        assert_eq!(creeper_type(Kind::Ocean).sounds.flop, Some(SND_PUFFER_FISH_FLOP));
    }

    #[test]
    fn animations() {
        assert_eq!(pick_animation(false, true, false, false, true), Some(ANIM_ATTACK));
        assert_eq!(pick_animation(false, false, true, false, true), None);
        assert_eq!(pick_animation(false, false, false, false, true), Some(ANIM_WALK));
        assert_eq!(pick_animation(false, false, false, false, false), Some(ANIM_IDLE));
        assert_eq!(pick_animation(true, false, false, false, true), Some(ANIM_FLOP));
        assert_eq!(pick_animation(true, false, false, true, true), Some(ANIM_SWIM));
    }

    fn ctx<'a>() -> SpawnCtx<'a> {
        SpawnCtx {
            y: 70,
            sea_level: 63,
            peaceful: false,
            block_below: GRASS_BLOCK,
            below_in_dirt_tag: true,
            below_is_leaves: false,
            fluid_below_is_water: false,
            block_above: "minecraft:air",
            dark_enough: true,
            mob_spawn_rules: true,
        }
    }

    #[test]
    fn spawn_rules() {
        let c = ctx();
        assert!(check_spawn_rule(SpawnRule::MonsterAbove, &c));
        assert!(!check_spawn_rule(SpawnRule::MonsterAbove, &SpawnCtx { y: 63, ..c }));
        assert!(!check_spawn_rule(SpawnRule::MonsterAbove, &SpawnCtx { peaceful: true, ..c }));
        assert!(!check_spawn_rule(SpawnRule::MonsterCave, &SpawnCtx { y: 10, ..c }));
        assert!(check_spawn_rule(SpawnRule::MonsterCave, &SpawnCtx { y: 10, block_below: STONE_BLOCK, ..c }));
        // Jour : pas besoin d'obscurité.
        assert!(check_spawn_rule(SpawnRule::DayMonsterAbove, &SpawnCtx { dark_enough: false, ..c }));
        assert!(!check_spawn_rule(SpawnRule::DayMonsterAbove,
            &SpawnCtx { block_below: STONE_BLOCK, below_in_dirt_tag: false, ..c }));
        assert!(check_spawn_rule(SpawnRule::DayMonsterAbove,
            &SpawnCtx { block_below: "minecraft:oak_leaves", below_in_dirt_tag: false, below_is_leaves: true, ..c }));
        let w = SpawnCtx { y: 50, fluid_below_is_water: true, block_above: WATER, ..c };
        assert!(check_spawn_rule(SpawnRule::Water, &w));
        assert!(!check_spawn_rule(SpawnRule::Water, &SpawnCtx { y: 49, ..w }));
        assert!(check_spawn_rule(SpawnRule::Water, &SpawnCtx { y: 63, ..w }));
        assert!(!check_spawn_rule(SpawnRule::Water, &SpawnCtx { y: 64, ..w }));

        let mut cfg = Config::default();
        let j = creeper_type(Kind::Jungle);
        assert!(cfg.spawn_allowed(j, &c));
        assert!(cfg.set("allowJungleCreeperSpawning", false));
        assert!(!cfg.spawn_allowed(j, &c));
        assert!(cfg.spawn_allowed(creeper_type(Kind::Birch), &c));
        assert!(cfg.set("allowSpawning", false));
        assert!(!cfg.spawn_allowed(creeper_type(Kind::Birch), &c));
        assert!(!cfg.set("unknown", true));
    }

    #[test]
    fn biome_tables() {
        assert_eq!(BIOME_SPAWNS.len(), 30);
        let mush = BIOME_SPAWNS.iter().find(|s| s.entity == Kind::Mushroom).unwrap();
        assert_eq!((mush.weight, mush.min, mush.max, mush.overworld_only), (10, 1, 2, false));
        let ocean = BIOME_SPAWNS.iter().find(|s| s.entity == Kind::Ocean).unwrap();
        assert_eq!((ocean.weight, ocean.min, ocean.max), (2, 1, 1));
        assert_eq!(BIOME_SPAWNS.iter().filter(|s| s.entity == Kind::Cave).count(), 14);
        let sel = BiomeSel::TagAndNot("c:is_cave", "c:no_default_monsters");
        assert!(sel.matches("minecraft:dripstone_caves", &|t| t == "c:is_cave"));
        assert!(!sel.matches("minecraft:deep_dark", &|t| t == "c:is_cave" || t == "c:no_default_monsters"));
        assert!(BiomeSel::Keys(OCEAN_BIOMES).matches("minecraft:warm_ocean", &|_| false));
        assert_eq!(VANILLA_CREEPER_REMOVED_FROM.len(), 15);
    }

    #[test]
    fn tiny_cactus() {
        let s = tiny_cactus_shape((0.1, 0.0, -0.1));
        assert!((s[0] - (0.375 + 0.1)).abs() < 1e-12 && (s[4] - 0.25).abs() < 1e-12 && (s[5] - (0.625 - 0.1)).abs() < 1e-12);
        assert!(tiny_cactus_may_place_on(true, false, false, false));
        assert!(tiny_cactus_may_place_on(false, true, false, false));
        assert!(!tiny_cactus_may_place_on(false, false, false, false));
        assert_eq!(TINY_CACTUS_EQUIP_SLOT, "head");
    }

    #[test]
    fn calendar_events() {
        assert_eq!(current_event(0, 2), CalendarEvent::NewYears);
        assert_eq!(current_event(11, 20), CalendarEvent::Christmas);
        assert_eq!(current_event(11, 19), CalendarEvent::None);
        assert_eq!(current_event(9, 31), CalendarEvent::Halloween);
        assert_eq!(current_event(2, 17), CalendarEvent::StPatricksDay);
        assert_eq!(current_event(3, 1), CalendarEvent::AprilFools);
        assert_eq!(current_event(3, 2), CalendarEvent::None);
    }

    #[test]
    fn swim_speed_attribute_declaration() {
        assert_eq!(SWIM_SPEED_ID, "creeperoverhaul:swim_speed");
        assert_eq!((SWIM_SPEED_DEFAULT, SWIM_SPEED_MIN, SWIM_SPEED_MAX), (1.0, 0.0, 1024.0));
    }
}
