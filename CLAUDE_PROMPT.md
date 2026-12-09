# Mission : porter la logique Java du mod « Creeper Overhaul » (Fabric) en mod natif Horizon (Rust)

Tu es un ingénieur Rust expert en modding Minecraft. Tu travailles **dans le dossier courant**, qui est un mod
Horizon déjà préparé par Jar2Horizon. Les données (blocs, objets, recettes, loot, tags, textures, langues) sont
**déjà converties** : ne les régénère pas. Ta seule tâche est la **logique de jeu** qui était en Java.

## Contexte Horizon (à respecter strictement)

- Horizon = Minecraft Java **26.3** réécrit en Rust. Les jars Java ne s'y exécutent pas.
- Mod natif : `horizon-mod.toml` (déjà écrit, id `creeperoverhaul`, `api = "0.2"`) + `Cargo.toml` + `src/lib.rs`.
- Le `Cargo.toml` dépend **uniquement** de `horizon-mod-api` (dans `.horizon/sdk/`, importé en Rust comme
  `mod_api`). Ne dépends jamais des crates du jeu.
- Point d'entrée : **un seul** bloc `impl Hooks` à la racine du crate, annoté `#[mod_api::horizon_mod]`.
  N'écris pas de fonction `hooks()` toi-même. Chaque méthode = un moment du jeu ; implémente seulement celles utiles.
  Exemple officiel :
  ```rust
  use mod_api::{self, Hooks, PlayerLoggedInEvent, ServerHost, Text};
  struct Greeter;
  #[mod_api::horizon_mod]
  impl Hooks for Greeter {
      fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
          if let Some(player) = host.player(event.player) { player.tell(host, Text::literal("Salut")); }
      }
  }
  ```
- Hooks annulables : retournent `Flow` (`Flow::Continue` / `Flow::Cancel`) ; ordre via
  `#[listener(priority = N, receive_cancelled)]`. Les méthodes prennent `&self` et le type est `Send + Sync`.
- Côté : `ServerHost` pour les hooks serveur, `ClientHost` pour le client. Les hosts de niveau sont séparés
  (`LevelHost` lecture, `LevelRandomHost`, `LevelTicksHost`, `LevelWriteHost`).
- Comportement attaché à un bloc/objet/entité/menu/fluide = **Parts** : `BlockPart`, `BlockEntityPart`, `ItemPart`,
  `EntityPart`, `MenuPart`, `FluidPart`, chacun annoté `#[mod_api::horizon_part]`, attachés dans
  `fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext)` via `r.block_key("creeperoverhaul:x")` puis
  `r.block_part(key, MaPart)`.
- Données persistantes = **Attachments** : `static X: AttachmentType<T>` (`namespace`, `name`, `default`, `codec`,
  `copy_on_death`, `sync`) ; `get/set/remove/has` avec `Holder::{Level, Chunk, BlockEntity, Entity, Player}`.
- Inventaires/énergie = **Capabilities** : `r.block_entity_capability(&ITEMS, ..)`, `level.capability(host, &ITEMS, pos, side)`,
  `move_resources(..)` dans une transaction.
- Config : `register_configs` + `config_loading`/`config_reloading` ; réglages : `Registrar::register_setting`.
- **Aucune API de commande ni de paquet réseau custom n'est documentée.** Si le mod Java en utilise, n'invente rien :
  cherche avec `cargo horizon-mod hooks command --all` / `cargo horizon-mod hooks payload --all` ; si rien, remplace par
  un attachment `sync: true` ou documente le manque dans `PORTING.md` section « Non porté ».

## État du SDK (vérifié par Jar2Horizon avant de te lancer)

❌ SDK **indisponible** : Horizon ne publie aucun SDK pour la build courante (ou cargo-horizon-mod est absent). `cargo check` du crate échouera pour cette seule raison : ne perds pas de tours à le chercher ou à le contourner. Mets la logique dans `src/logic.rs` (testable sans SDK) et marque le branchement `HORIZON-VERIFY`.

## Règle d'or : n'invente JAMAIS une API

Avant d'utiliser un hook, un type ou une méthode, **vérifie qu'il existe** :
1. `cargo horizon-mod hooks <mot-clé>` (cherche aussi par nom NeoForge/Fabric/Paper ; `--all` pour toute l'API) ;
2. sinon lis les sources/rustdoc dans `.horizon/sdk/` (`Grep` sur le nom) ;
3. si le SDK est indisponible (voir ci-dessus), **ne le cherche pas ailleurs** : écris le code en te limitant aux
   API listées ici et marque chaque appel incertain avec `// HORIZON-VERIFY:`.

## Architecture imposée : logique pure + branchement

- `src/logic.rs` (et éventuellement d'autres modules à la racine de `src/`) : **toute la logique de jeu**
  (valeurs, formules, tables, prédicats, machines à états) en Rust pur, **sans `mod_api`**, avec ses tests
  `#[cfg(test)]`. Jar2Horizon exécute ces tests même sans SDK (test HZ-14) : c'est ta preuve de fidélité au Java.
- `src/lib.rs` : seulement le **branchement** sur Horizon (`impl Hooks`, Parts, Attachments…) qui appelle `logic`.
- Pour compiler/tester la logique seule : `cargo test --manifest-path target/j2h-pure/Cargo.toml` si ce crate
  existe, sinon `rustc --edition 2021 --test src/logic.rs -o target/logic_tests.exe` puis exécute-le.

## Entités

Si le jar déclare des entités, chacune doit être **enregistrée** dans le mod (test HZ-17) : `EntityPart` via
`Registrar::entity_part` (natif) en citant son id `"creeperoverhaul:<nom>"` dans le code. Une entité non enregistrée
n'existe pas en jeu : c'est une régression majeure, à lister en tête de « Non porté » si elle est inévitable.

## Ce qu'il faut porter

Correspondances déjà détectées par l'analyse du bytecode (Java → Horizon) :

- `org/spongepowered/asm/mixin/Mixin` → `[[native.mixin]] (horizon-mixins)` (ModApi, documenté) id, target, kind, helper
- `ServerLifecycleEvents.SERVER_STARTING` → `server_about_to_start` (Hook, documenté) 
- `net/fabricmc/api/ModInitializer` → `register` (LoadPhase, documenté) onInitialize → Hooks::register
- `net/fabricmc/api/ClientModInitializer` → `register (side client)` (LoadPhase, À VÉRIFIER) 

Classes avec de la logique à porter :

- `java-src/tech/thatgravyboat/creeperoverhaul/client/RenderTypes.java` — sous-classe de RenderType (class_1921) — méthodes ["registerShaders", "setEnergyShader", "getSwirl", "getTransparentEyes"]
- `java-src/tech/thatgravyboat/creeperoverhaul/client/cosmetics/CosmeticTexture.java` — sous-classe de SimpleTexture (class_1049) — méthodes ["loadCallback", "upload", "method_4625", "load"]
- `java-src/tech/thatgravyboat/creeperoverhaul/client/cosmetics/ui/CosmeticButton.java` — sous-classe de AbstractButton (class_4264) — méthodes ["method_48579", "method_25306", "method_47399"]
- `java-src/tech/thatgravyboat/creeperoverhaul/client/cosmetics/ui/CosmeticPreview.java` — sous-classe de AbstractWidget (class_339) — méthodes ["method_48579", "method_25403", "method_47399"]
- `java-src/tech/thatgravyboat/creeperoverhaul/client/renderer/cosmetics/CosmeticLayer.java` — sous-classe de RenderLayer (class_3887) — méthodes ["render", "method_4199"]
- `java-src/tech/thatgravyboat/creeperoverhaul/common/block/TinyCactusBlock.java` — sous-classe de BushBlock (class_2261) — méthodes ["method_9530", "method_53969", "method_9695", "method_7685"]
- `java-src/tech/thatgravyboat/creeperoverhaul/common/entity/base/BaseCreeper.java` — sous-classe de Creeper (class_1548) — méthodes ["of", "ofPassive", "ofNeutral", "method_5959", "registerAttackGoals", "registerMovementGoals"]
- `java-src/tech/thatgravyboat/creeperoverhaul/common/entity/base/NeutralCreeper.java` — sous-classe de Creeper (class_1548) (via BaseCreeper) — méthodes ["method_5652", "method_5749", "method_5958", "registerAttackGoals", "method_18395", "method_5693"]
- `java-src/tech/thatgravyboat/creeperoverhaul/common/entity/base/PassiveCreeper.java` — sous-classe de Creeper (class_1548) (via NeutralCreeper) — méthodes ["registerAttackGoals", "shouldRevenge", "method_6144"]
- `java-src/tech/thatgravyboat/creeperoverhaul/common/entity/base/WaterCreeper.java` — sous-classe de Creeper (class_1548) (via BaseCreeper) — méthodes ["method_5957", "registerMovementGoals", "method_5965", "method_5670", "method_6091", "method_6007"]
- `java-src/tech/thatgravyboat/creeperoverhaul/common/entity/custom/PufferfishCreeper.java` — sous-classe de Goal (class_1352) — méthodes ["method_6264", "method_6269", "method_6270"]
- `java-src/tech/thatgravyboat/creeperoverhaul/common/entity/custom/PufferfishCreeper.java` — sous-classe de Creeper (class_1548) (via WaterCreeper) — méthodes ["ofPufferfish", "method_5943", "method_5959", "registerAttackGoals", "method_5693", "method_5674"]
- `java-src/tech/thatgravyboat/creeperoverhaul/common/entity/goals/CreeperAvoidEntitiesGoal.java` — sous-classe de Goal (class_1352) — méthodes ["method_6264", "method_6266", "method_6269", "method_6270", "method_6268", "getNearestEntity"]
- `java-src/tech/thatgravyboat/creeperoverhaul/common/entity/goals/CreeperMeleeAttackGoal.java` — sous-classe de MeleeAttackGoal (class_1366) — méthodes ["method_6288", "method_38847", "method_6270"]
- `java-src/tech/thatgravyboat/creeperoverhaul/common/entity/goals/CreeperSwellGoal.java` — sous-classe de class_1389 — méthodes ["method_6264"]
- `java-src/tech/thatgravyboat/creeperoverhaul/common/entity/goals/WaterCreeperMoveControl.java` — sous-classe de MoveControl (class_1335) — méthodes ["method_6240"]

Mixins (à porter en hooks si possible ; sinon `[[native.mixin]]` de horizon-mixins, en dernier recours) :

- `tech.thatgravyboat.creeperoverhaul.mixin.IronGolemMixin`
- `tech.thatgravyboat.creeperoverhaul.mixin.PlayerListMixin`
- `tech.thatgravyboat.creeperoverhaul.mixin.ClientPacketListenerMixin`
- `tech.thatgravyboat.creeperoverhaul.mixin.LivingEntityRendererInvoker`
- `tech.thatgravyboat.creeperoverhaul.mixin.fabric.BaseCreeperMixin`
- `tech.thatgravyboat.creeperoverhaul.mixin.fabric.EntityRenderDispatcherMixin`

Le code Java décompilé est dans `java-src/` (lecture seule, ne pas l'inclure dans le mod). Le squelette
`src/lib.rs` contient déjà un hook vide par événement détecté, avec un commentaire `// TODO(port)`.

## Méthode de travail (dans cet ordre)

1. Lis `PORTING.md`, `horizon-mod.toml`, `Cargo.toml`, `src/lib.rs`, puis chaque classe Java listée.
2. Pour chaque comportement Java, écris l'équivalent Rust **fidèle** : mêmes conditions, mêmes valeurs numériques,
   mêmes messages (clés de traduction identiques), même côté (client/serveur), même ordre/priorité.
3. Améliore quand c'est sûr : pas de `unwrap()` sur des données du monde (une panique arrête le jeu), pas d'état
   global mutable (utilise des Attachments), pas d'allocations dans les hooks de tick.
4. Écris des **tests unitaires** dans `src/lib.rs` (`#[cfg(test)]`) avec `mod_api::testing::FakeHost` et
   `testing::with_mods` + `dispatch_<hook>(&mut host, ..)` (feature `testing` de `horizon-mod-api` en
   `[dev-dependencies]`). Un test par comportement porté, qui vérifie le même résultat que le Java.
5. Lance `cargo check`, puis `cargo test`, puis `cargo horizon-mod check` si disponible. Corrige jusqu'à ce que tout passe.
   Si le SDK est indisponible et que ça ne compile pas pour cette seule raison, dis-le clairement.
6. Mets à jour `PORTING.md` : tableau « Java → Rust » (classe/méthode → fonction), section « Non porté » avec la raison,
   section « Différences de comportement » (doit être vide si possible).

## Contraintes

- Ne modifie pas `assets/`, `data/`, ni les champs `id`/`version`/`ported_from` de `horizon-mod.toml`.
- Ne copie pas de code Java ni d'assets tiers en dehors de ce que le mod contient déjà.
- Ne télécharge rien d'autre que le SDK Horizon via `cargo horizon-mod`.
- Si tu écartes volontairement un événement Java (ex. chargeur de plugins Java impossible sous Horizon), cite son
  nom Java exact dans « Non porté » avec la raison : HZ-12 le reconnaîtra comme un choix documenté.
- Réponds **toujours** en français (messages intermédiaires compris). Termine par un résumé : hooks implémentés, tests ajoutés et leur résultat, points non portés.
