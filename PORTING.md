# Portage de « Creeper Overhaul » (Fabric → Horizon 26.3)

Jar : `C:\Users\mateo\AppData\Roaming\Jar2Horizon\inputMods\CreeperOverhaul-fabric-1.21.1-4.0.6.jar`  
SHA-512 : `696ed6a972c49186f081c636d929f1058bbbe20e90faf1cb03937c4915a0583f258168b03ccf9d5b97a003c17cae4428cbfd94cfa250b059acb4f9b802af7e08`

## Correspondances d'API détectées

| Java | Horizon | Type | Vérifié | Note |
|---|---|---|---|---|
| `org/spongepowered/asm/mixin/Mixin` | `[[native.mixin]] (horizon-mixins)` | ModApi | oui | id, target, kind, helper |
| `ServerLifecycleEvents.SERVER_STARTING` | `server_about_to_start` | Hook | oui |  |
| `net/fabricmc/api/ModInitializer` | `register` | LoadPhase | oui | onInitialize → Hooks::register |
| `net/fabricmc/api/ClientModInitializer` | `register (side client)` | LoadPhase | à vérifier |  |

## Classes avec logique

- `tech/thatgravyboat/creeperoverhaul/client/RenderTypes` — sous-classe de RenderType (class_1921) — méthodes ["registerShaders", "setEnergyShader", "getSwirl", "getTransparentEyes"]
- `tech/thatgravyboat/creeperoverhaul/client/cosmetics/CosmeticTexture$DownloadableTexture` — sous-classe de SimpleTexture (class_1049) — méthodes ["loadCallback", "upload", "method_4625", "load"]
- `tech/thatgravyboat/creeperoverhaul/client/cosmetics/ui/CosmeticButton` — sous-classe de AbstractButton (class_4264) — méthodes ["method_48579", "method_25306", "method_47399"]
- `tech/thatgravyboat/creeperoverhaul/client/cosmetics/ui/CosmeticPreview` — sous-classe de AbstractWidget (class_339) — méthodes ["method_48579", "method_25403", "method_47399"]
- `tech/thatgravyboat/creeperoverhaul/client/renderer/cosmetics/CosmeticLayer` — sous-classe de RenderLayer (class_3887) — méthodes ["render", "method_4199"]
- `tech/thatgravyboat/creeperoverhaul/common/block/TinyCactusBlock` — sous-classe de BushBlock (class_2261) — méthodes ["method_9530", "method_53969", "method_9695", "method_7685"]
- `tech/thatgravyboat/creeperoverhaul/common/entity/base/BaseCreeper` — sous-classe de Creeper (class_1548) — méthodes ["of", "ofPassive", "ofNeutral", "method_5959", "registerAttackGoals", "registerMovementGoals"]
- `tech/thatgravyboat/creeperoverhaul/common/entity/base/NeutralCreeper` — sous-classe de Creeper (class_1548) (via BaseCreeper) — méthodes ["method_5652", "method_5749", "method_5958", "registerAttackGoals", "method_18395", "method_5693"]
- `tech/thatgravyboat/creeperoverhaul/common/entity/base/PassiveCreeper` — sous-classe de Creeper (class_1548) (via NeutralCreeper) — méthodes ["registerAttackGoals", "shouldRevenge", "method_6144"]
- `tech/thatgravyboat/creeperoverhaul/common/entity/base/WaterCreeper` — sous-classe de Creeper (class_1548) (via BaseCreeper) — méthodes ["method_5957", "registerMovementGoals", "method_5965", "method_5670", "method_6091", "method_6007"]
- `tech/thatgravyboat/creeperoverhaul/common/entity/custom/PufferfishCreeper$PuffGoal` — sous-classe de Goal (class_1352) — méthodes ["method_6264", "method_6269", "method_6270"]
- `tech/thatgravyboat/creeperoverhaul/common/entity/custom/PufferfishCreeper` — sous-classe de Creeper (class_1548) (via WaterCreeper) — méthodes ["ofPufferfish", "method_5943", "method_5959", "registerAttackGoals", "method_5693", "method_5674"]
- `tech/thatgravyboat/creeperoverhaul/common/entity/goals/CreeperAvoidEntitiesGoal` — sous-classe de Goal (class_1352) — méthodes ["method_6264", "method_6266", "method_6269", "method_6270", "method_6268", "getNearestEntity"]
- `tech/thatgravyboat/creeperoverhaul/common/entity/goals/CreeperMeleeAttackGoal` — sous-classe de MeleeAttackGoal (class_1366) — méthodes ["method_6288", "method_38847", "method_6270"]
- `tech/thatgravyboat/creeperoverhaul/common/entity/goals/CreeperSwellGoal` — sous-classe de class_1389 — méthodes ["method_6264"]
- `tech/thatgravyboat/creeperoverhaul/common/entity/goals/WaterCreeperMoveControl` — sous-classe de MoveControl (class_1335) — méthodes ["method_6240"]

## Mixins

- `tech.thatgravyboat.creeperoverhaul.mixin.IronGolemMixin`
- `tech.thatgravyboat.creeperoverhaul.mixin.PlayerListMixin`
- `tech.thatgravyboat.creeperoverhaul.mixin.ClientPacketListenerMixin`
- `tech.thatgravyboat.creeperoverhaul.mixin.LivingEntityRendererInvoker`
- `tech.thatgravyboat.creeperoverhaul.mixin.fabric.BaseCreeperMixin`
- `tech.thatgravyboat.creeperoverhaul.mixin.fabric.EntityRenderDispatcherMixin`

## État de la compilation

- `src/logic.rs` (logique pure, sans `mod_api`) : **compile sans avertissement, 29/29 tests OK**
  (`cargo test --manifest-path target/j2h-pure/Cargo.toml`).
- `src/lib.rs` (branchement) : **non compilable pour une seule raison**, le SDK Horizon est indisponible
  (`.horizon/sdk/` absent ; `cargo horizon-mod hooks …` → « game build 0000… has no signed SDK », 404).
  Les appels non documentés sont marqués `// HORIZON-VERIFY:` (`grep -n HORIZON-VERIFY src/lib.rs`).

## Java → Rust

| Java (classe / méthode) | Rust |
|---|---|
| `CreepersFabric.onInitialize` (ModInitializer) | `Hooks::register` (`lib.rs`) |
| `ModEntities` (16 `EntityType`, tailles, catégorie, tracking 8) | `ENTITY_IDS` + `CreeperPart` via `Registrar::entity_part` ; données `logic::CREEPER_TYPES` |
| `ModBlocks.tiny_cactus` / `TinyCactusBlock` | `TinyCactusPart` via `Registrar::block_part` |
| `TinyCactusBlock.getShape` / `mayPlaceOn` / `getEquipmentSlot` | `logic::tiny_cactus_shape`, `tiny_cactus_may_place_on`, `TINY_CACTUS_EQUIP_SLOT` |
| `CreeperType` + `CreeperTypes` (16 types : melee, peurs, potions, remplaceurs, sons, tonte, textures/modèles) | `logic::CreeperType`, `CREEPER_TYPES`, `creeper_type`, `creeper_type_by_id`, `hurt_sound` |
| `CreeperAttributeBuilder` / `Creepers.registerAttributes` | `CreeperType::attribute`, `default_attribute` |
| `FabricAttributes` (`swim_speed` 1.0 / 0..1024) | `logic::SWIM_SPEED_*` |
| `BaseCreeper.of/ofPassive/ofNeutral`, `PufferfishCreeper.ofPufferfish` | `logic::Behavior` |
| `BaseCreeper.tick` (mèche, son d'amorçage, explosion) | `logic::Fuse::tick` |
| `BaseCreeper.causeFallDamage` / `getSwelling` | `Fuse::on_fall`, `Fuse::swelling` |
| `BaseCreeper.addAdditionalSaveData/readAdditionalSaveData` (`Sheared`, `Fuse`) | attachments `SHEARED`, `MAX_SWELL` ; `Fuse::load_fuse/saved_fuse` |
| `BaseCreeper.explode` | `explosion_radius`, `explosion_interaction`, `explosion_sound_pitch`, `apply_replacers` |
| `BaseCreeper.summonCloudWithEffects` | `logic::cloud_params` |
| `PlatformUtilsImpl.getInteractionForCreeper` | `logic::explosion_interaction` |
| `BaseCreeper.mobInteract` / `shear` / `readyForShearing` | `mob_interact`, `ready_for_shearing`, `flint_pitch` |
| `BaseCreeper.doHurtTarget` | `melee_deals_damage`, `melee_knockback`, `effective_attribute` |
| `BaseCreeper.getAttributeValue` / `getSpeed` / `getAttackBoundingBox` | `effective_attribute`, `effective_speed`, `attack_box_inflation` |
| `BaseCreeper.canSwell` / `isExplodingCreeper`, `NeutralCreeper.canSwell`, `PufferfishCreeper.canSwell` | `logic::can_swell`, `CreeperType::is_exploding` |
| `BaseCreeper.registerGoals/registerAttackGoals/registerMovementGoals` (+ overrides Neutral/Passive/Water/Pufferfish) | `logic::goals`, `logic::target_goals` |
| `BaseCreeper.shouldRevenge`, `PassiveCreeper.shouldRevenge` | `logic::should_revenge` |
| `BaseCreeper.animate`, `WaterCreeper.animate` | `logic::pick_animation` |
| `NeutralCreeper.startPersistentAngerTimer` (20–39 s) | `logic::sample_anger_time` ; attachment `ANGER_TIME` |
| `NeutralCreeper.canAttack` | `logic::neutral_can_attack` |
| `PassiveCreeper.getWalkTargetValue` | `logic::passive_walk_target_value` |
| `WaterCreeper.baseTick` (asphyxie hors de l'eau) | `logic::water_creeper_air` |
| `WaterCreeper.travel` / `aiStep` (flop) | `water_travel_velocity`, `flop_impulse` |
| `WaterCreeperMoveControl.tick` | `logic::water_move_tick`, `rotlerp`, `wrap_degrees` |
| `PufferfishCreeper.tick` / `PuffGoal.start/stop` | `logic::Puff::tick`, `goal_start`, `goal_stop` ; attachments `PUFF_STATE`, `PUFF_COUNTERS` |
| `PufferfishCreeper.getPuffId` / `getDefaultDimensions` / `doHurtTarget` | `Puff::puff_id`, `dimensions`, `attack_damage`, `sting_poison` |
| `PufferfishCreeper.finalizeSpawn` / `Variant` / NBT `Variant` | `PuffVariant::roll/by_id/from_nbt` ; attachment `PUFF_VARIANT` |
| `PufferfishCreeper.TARGETS` / `PuffGoal.canUse` | `pufferfish_can_touch`, `PUFF_GOAL_RANGE` |
| `CreeperAvoidEntitiesGoal` (canUse/tick/getNearestEntity/isAfraidOf) | `avoid_search_inflation`, `nearest_index`, `avoid_target_valid`, `avoid_speed`, `is_afraid_of` |
| `CreeperMeleeAttackGoal` (checkAndPerformAttack/adjustedTickDelay) | `melee_step`, `melee_attack_delay` |
| `CreeperSwellGoal.canUse` | `swell_goal_can_use` |
| `ModSpawns` (4 règles + `getPredicate`) | `check_spawn_rule`, `Config::spawn_allowed` |
| `CreepersFabric.addCreepers/removeCreepers` | `BIOME_SPAWNS`, `VANILLA_CREEPER_REMOVED_FROM`, `BiomeSel::matches` |
| `CreepersConfig`, `SpawningConfig`, `ClientConfig` | `logic::Config` (défauts identiques, `Config::set` par clé Java) |
| `Events.getCurrentEvent` | `logic::current_event` |
| Mixin `IronGolemMixin` | `logic::iron_golem_targets` |
| Mixin `fabric.BaseCreeperMixin` (goDownInWater/jumpInLiquid/moveRelative) | `go_down_in_water_dy`, `jump_in_liquid_dy`, `move_relative_speed` |

## Non porté

1. **Branchement effectif du comportement des entités** (`HORIZON-VERIFY`) : les 16 entités sont **enregistrées**
   (`Registrar::entity_part`, ids cités dans `ENTITY_IDS`), mais les méthodes de `EntityPart` ne sont pas
   documentées et le SDK est absent : le trait est implémenté avec ses méthodes par défaut. Toute la logique
   à appeler est prête et testée dans `logic.rs` (voir commentaire au-dessus de `impl EntityPart`).
   Idem pour `TinyCactusPart` (forme / pose). `Registrar::entity_key` est supposé par analogie avec `block_key`.
2. **Attribut `creeperoverhaul:swim_speed`** (`FabricAttributes`) : aucune API d'attribut documentée ; valeurs dans `logic::SWIM_SPEED_*`.
3. **Config** (`CreepersConfig`, `SpawningConfig` — resourcefulconfig) : `register_configs`/`register_setting`
   non documentés ; `logic::Config` porte les défauts et clés Java, non encore chargée depuis un fichier.
4. **Apparitions par biome** (`BiomeModifications.addSpawn`, `removeSpawnsOfEntityType`, `SpawnPlacements.register`) :
   aucune API de biome/spawn documentée ; tables et prédicats prêts (`BIOME_SPAWNS`, `check_spawn_rule`).
5. **`ServerLifecycleEvents.SERVER_STARTING` → `PluginLoader.load()`** : charge des plugins **Java** via les
   entrypoints Fabric `creeperoverhaul` (`CreeperPlugin`, `PluginRegistry`). Impossible sous Horizon (pas de JVM) ;
   les plugins sont considérés absents (`canAttack` = vrai, `isAfraidOf` plugin = faux), ce qui est le
   comportement Java sans plugin installé. Le hook `server_about_to_start` n'est donc pas implémenté.
6. **Cosmétiques** (`client/cosmetics/*` : `CosmeticTexture$DownloadableTexture`, `CosmeticButton`,
   `CosmeticPreview`, `CosmeticsUI`, `LoginModal`, `CosmeticsApi`, `CosmeticLayer`, `CosmeticRenderer`) : service web
   tiers (téléchargement de textures/modèles, connexion) + écrans GUI ; hors périmètre et aucune API client d'UI documentée.
7. **Réseau** (`NetworkHandler`, `ClientboundCosmeticPacket`, `ServerboundCosmeticPacket`) et mixins associés
   `PlayerListMixin` (`placeNewPlayer` → `ServerCosmetics.onPlayerJoin`) et `ClientPacketListenerMixin`
   (`handleLogin` → envoi de `showCosmetic`) : `cargo horizon-mod hooks payload --all` / `command --all`
   impossibles (SDK absent) et aucune API de paquet custom documentée. Ne servent qu'aux cosmétiques (point 6).
8. **Rendu client** : `RenderTypes` (shader `rendertype_energy_swirl`, `getSwirl`, `getTransparentEyes`),
   `CreeperRenderer`/`CreeperModel`/`CreeperGlowLayer`/`CreeperPowerLayer`, rendu remplacé du creeper vanilla
   (`Replaced*`, `ReplacedCreeper`, `ClientConfig.replaceDefaultCreeper`), mixins `LivingEntityRendererInvoker`
   et `fabric.EntityRenderDispatcherMixin` : dépendent de GeckoLib et de l'API de rendu Java ; aucune API de rendu
   d'entité documentée. Les chemins de textures/modèles/animations et le choix d'animation sont portés
   (`CreeperType.texture/model/animation`, `ocean_texture`, `ocean_model`, `pick_animation`, `current_event`).
9. **`net/fabricmc/api/ClientModInitializer`** (`CreepersClientFabric`) : n'enregistre que les renderers/couches
   et le shader (point 8) ; rien d'autre à porter côté client.
10. **Onglet créatif** (`ModCreativeTabs`) : données d'interface, non couvertes par la conversion automatique.
11. Tests d'intégration `FakeHost`/`with_mods` dans `lib.rs` : non écrits (forme de `FakeHost` inconnue sans SDK) ;
    `lib.rs` contient 2 tests unitaires qui compileront avec le SDK.

## Différences de comportement

- Aucune différence voulue dans la logique portée. Comportements Java reproduits **tels quels**, même s'ils
  semblent être des bogues d'origine : `shear()` ne met jamais `Sheared` à vrai (un creeper du désert peut donc
  être tondu plusieurs fois) ; `getPuffId()` 1 donne une taille plus grande que 2.
- `swell`, `inflateCounter`/`deflateTimer` sont stockés dans des attachments (champs mémoire en Java, non
  persistés) : ils survivraient à une sauvegarde/rechargement là où Java les remet à 0.
- Identifiants vanilla déduits des noms intermédiaires Fabric (commentés dans `logic.rs`, à confirmer avec le SDK) :
  `class_1627` → `minecraft:stray` (cible du creeper des neiges), `field_47759` → portée d'interaction d'entité,
  biomes océan `field_9441/9408/9439` → lukewarm / warm / deep lukewarm ocean, sons par défaut nage/flop.
