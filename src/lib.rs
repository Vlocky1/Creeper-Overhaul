//! Mod Horizon « Creeper Overhaul » — porté depuis Fabric (v4.0.6) par Jar2Horizon + Claude Code.
//!
//! Toute la logique de jeu est dans `logic.rs` (Rust pur, testé sans SDK).
//! Ce fichier ne fait que le **branchement** Horizon : enregistrement des 16 entités
//! (EntityPart), du bloc `tiny_cactus` (BlockPart) et des attachments d'état.
//!
//! ⚠ Le SDK Horizon n'était pas disponible lors du portage : seules les API citées dans la
//! documentation de mission sont utilisées, et chaque point incertain porte `HORIZON-VERIFY`.

pub mod logic;

use mod_api::{self, Hooks};
use mod_api::{AttachmentType, BlockPart, EntityPart, Registrar, RegistrationContext};

use logic::{CreeperType, Kind, CREEPER_TYPES};

// ---------------------------------------------------------------------------
// Identifiants (cités en clair pour l'enregistrement — test HZ-17)
// ---------------------------------------------------------------------------

/// Les 16 entités du mod, dans l'ordre de `ModEntities` (= ordre de `logic::Kind`).
pub const ENTITY_IDS: [&str; 16] = [
    "creeperoverhaul:jungle_creeper",
    "creeperoverhaul:bamboo_creeper",
    "creeperoverhaul:desert_creeper",
    "creeperoverhaul:badlands_creeper",
    "creeperoverhaul:hills_creeper",
    "creeperoverhaul:savannah_creeper",
    "creeperoverhaul:mushroom_creeper",
    "creeperoverhaul:swamp_creeper",
    "creeperoverhaul:dripstone_creeper",
    "creeperoverhaul:cave_creeper",
    "creeperoverhaul:dark_oak_creeper",
    "creeperoverhaul:spruce_creeper",
    "creeperoverhaul:beach_creeper",
    "creeperoverhaul:snowy_creeper",
    "creeperoverhaul:ocean_creeper",
    "creeperoverhaul:birch_creeper",
];

pub const TINY_CACTUS_ID: &str = "creeperoverhaul:tiny_cactus";

// ---------------------------------------------------------------------------
// Attachments : état persistant par entité (remplace les champs/EntityData Java)
// ---------------------------------------------------------------------------
// HORIZON-VERIFY: forme exacte de `AttachmentType` (champs `namespace`, `name`, `default`,
// `codec`, `copy_on_death`, `sync` d'après la doc) et nom des codecs fournis par le SDK.

/// `BaseCreeper.maxSwell` (NBT `Fuse`, short) — persistant.
pub static MAX_SWELL: AttachmentType<i32> = AttachmentType {
    namespace: "creeperoverhaul",
    name: "fuse",
    default: || logic::DEFAULT_MAX_SWELL,
    codec: mod_api::codec::INT, // HORIZON-VERIFY
    copy_on_death: false,
    sync: false,
};

/// `BaseCreeper.swell` (champ non persisté en Java ; stocké ici pour éviter l'état global).
pub static SWELL: AttachmentType<i32> = AttachmentType {
    namespace: "creeperoverhaul",
    name: "swell",
    default: || 0,
    codec: mod_api::codec::INT, // HORIZON-VERIFY
    copy_on_death: false,
    sync: true, // le client en a besoin pour `getSwelling` (rendu du gonflement)
};

/// `DATA_IS_SHEARED` (NBT `Sheared`) — synchronisé (modèle tondu côté client).
pub static SHEARED: AttachmentType<bool> = AttachmentType {
    namespace: "creeperoverhaul",
    name: "sheared",
    default: || false,
    codec: mod_api::codec::BOOL, // HORIZON-VERIFY
    copy_on_death: false,
    sync: true,
};

/// `DATA_IS_ATTACKING` — synchronisé (animation d'attaque).
pub static ATTACKING: AttachmentType<bool> = AttachmentType {
    namespace: "creeperoverhaul",
    name: "attacking",
    default: || false,
    codec: mod_api::codec::BOOL, // HORIZON-VERIFY
    copy_on_death: false,
    sync: true,
};

/// `PufferfishCreeper.VARIANT` (NBT `Variant`, 0 = teal, 1 = brown) — synchronisé.
pub static PUFF_VARIANT: AttachmentType<u8> = AttachmentType {
    namespace: "creeperoverhaul",
    name: "variant",
    default: || 0,
    codec: mod_api::codec::BYTE, // HORIZON-VERIFY
    copy_on_death: false,
    sync: true,
};

/// `PufferfishCreeper.PUFF_STATE` (0..2) — synchronisé (taille/texture/modèle).
pub static PUFF_STATE: AttachmentType<u8> = AttachmentType {
    namespace: "creeperoverhaul",
    name: "puff_state",
    default: || 0,
    codec: mod_api::codec::BYTE, // HORIZON-VERIFY
    copy_on_death: false,
    sync: true,
};

/// `inflateCounter` / `deflateTimer` (champs serveur non persistés en Java).
pub static PUFF_COUNTERS: AttachmentType<(i32, i32)> = AttachmentType {
    namespace: "creeperoverhaul",
    name: "puff_counters",
    default: || (0, 0),
    codec: mod_api::codec::INT_PAIR, // HORIZON-VERIFY
    copy_on_death: false,
    sync: false,
};

/// `NeutralCreeper.DATA_REMAINING_ANGER_TIME` — synchronisé.
pub static ANGER_TIME: AttachmentType<i32> = AttachmentType {
    namespace: "creeperoverhaul",
    name: "anger_time",
    default: || 0,
    codec: mod_api::codec::INT, // HORIZON-VERIFY
    copy_on_death: false,
    sync: true,
};

/// Reconstitue l'état pur `logic::Fuse` depuis les attachments.
pub fn fuse_from(max_swell: i32, swell: i32) -> logic::Fuse {
    logic::Fuse { old_swell: swell, swell, max_swell }
}

/// Reconstitue l'état pur `logic::Puff` depuis les attachments.
pub fn puff_from(state: u8, counters: (i32, i32)) -> logic::Puff {
    logic::Puff { inflate_counter: counters.0, deflate_timer: counters.1, state }
}

// ---------------------------------------------------------------------------
// Parts
// ---------------------------------------------------------------------------

/// Comportement d'un creeper du mod (BaseCreeper / NeutralCreeper / PassiveCreeper /
/// WaterCreeper / PufferfishCreeper), paramétré par son `CreeperType`.
pub struct CreeperPart {
    pub ty: &'static CreeperType,
}

impl CreeperPart {
    pub fn new(kind: Kind) -> Self {
        CreeperPart { ty: logic::creeper_type(kind) }
    }
}

// HORIZON-VERIFY: les méthodes de `EntityPart` (tick, interaction, attaque, dégâts de chute,
// objectifs d'IA, attributs…) ne sont pas documentées dans la mission. Le trait est implémenté
// avec ses méthodes par défaut ; la logique à appeler dans chaque méthode est déjà prête :
//   - tick serveur         → `logic::Fuse::tick` (+ `explosion_*`, `apply_replacers`, `cloud_params`)
//                            ; Pufferfish : `logic::Puff::tick` ; aquatique : `water_creeper_air`
//   - interaction joueur   → `logic::mob_interact`
//   - attaque de mêlée     → `logic::melee_step`, `melee_attack_delay`, `melee_knockback`
//   - chute                → `logic::Fuse::on_fall`
//   - objectifs d'IA       → `logic::goals`, `logic::target_goals`, `swell_goal_can_use`,
//                            `nearest_index`, `avoid_speed`, `water_move_tick`
//   - attributs            → `CreeperType::attribute`, `effective_attribute`, `effective_speed`
//   - golem de fer         → `logic::iron_golem_targets` (mixin IronGolemMixin)
#[mod_api::horizon_part]
impl EntityPart for CreeperPart {}

/// `TinyCactusBlock` : forme 6..10 × 0..4, pose sur sable/cactus/terre cuite/terre, portable sur la tête.
pub struct TinyCactusPart;

// HORIZON-VERIFY: méthodes de `BlockPart` (forme, `may_place_on`/survie). Logique prête :
// `logic::tiny_cactus_shape`, `logic::tiny_cactus_may_place_on`, `logic::TINY_CACTUS_EQUIP_SLOT`.
#[mod_api::horizon_part]
impl BlockPart for TinyCactusPart {}

// ---------------------------------------------------------------------------
// Point d'entrée
// ---------------------------------------------------------------------------

pub struct Creeperoverhaul;

#[mod_api::horizon_mod]
impl Hooks for Creeperoverhaul {
    /// Équivalent de `CreepersFabric.onInitialize` (ModInitializer) : enregistrement.
    /// Les blocs/objets/loot/tags sont déjà déclarés en données (data/creeperoverhaul/horizon/…).
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        // Entités : une EntityPart par type (ModEntities).
        for (id, ty) in ENTITY_IDS.iter().zip(CREEPER_TYPES.iter()) {
            debug_assert_eq!(*id, ty.entity_id);
            // HORIZON-VERIFY: nom de la clé d'entité (`entity_key`, par analogie avec `block_key`).
            let key = r.entity_key(id);
            r.entity_part(key, CreeperPart { ty });
        }

        // Bloc : TinyCactusBlock.
        let cactus = r.block_key(TINY_CACTUS_ID);
        r.block_part(cactus, TinyCactusPart);

        // HORIZON-VERIFY: attribut `creeperoverhaul:swim_speed` (FabricAttributes) — aucune API
        // d'attribut documentée ; valeurs prêtes dans `logic::SWIM_SPEED_*`.
        // HORIZON-VERIFY: réglages `destroyBlocks`, `allowSpawning`, `allow…CreeperSpawning`
        // via `Registrar::register_setting` (signature non documentée) ; défauts dans `logic::Config`.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entity_of_the_jar_is_registered() {
        assert_eq!(ENTITY_IDS.len(), CREEPER_TYPES.len());
        for (id, ty) in ENTITY_IDS.iter().zip(CREEPER_TYPES.iter()) {
            assert_eq!(*id, ty.entity_id);
        }
    }

    #[test]
    fn attachment_state_round_trip() {
        let mut f = fuse_from(30, 29);
        assert!(f.tick(true, false, 1).explode);
        let mut p = puff_from(0, (0, 0));
        p.goal_start();
        assert_eq!(p.tick(true, true, true), Some(logic::PuffSound::Inflate));
    }

    // HORIZON-VERIFY: test d'intégration avec `mod_api::testing::FakeHost` + `testing::with_mods`
    // (enregistrement des 16 EntityPart et du BlockPart) à écrire quand le SDK sera disponible :
    // la forme de FakeHost n'est pas documentée.
}
