# Rapport de tests Jar2Horizon

Mod : `C:\Users\mateo\Documents\Jar2Horizon\creeperoverhaul`  
Jar : `C:\Users\mateo\AppData\Roaming\Jar2Horizon\inputMods\CreeperOverhaul-fabric-1.21.1-4.0.6.jar`

**🏆 VALIDÉ — au moins aussi bon que le jar, et meilleur sur 1 test(s) de parité — ⚠ PARTIEL : code Rust non compilé (HZ-13, HZ-14) faute de SDK Horizon**

13 ✅ · 3 ⚠️ · 0 ❌ · 1 ⏭

| Test | Titre | Statut | Jar | Horizon | Détail |
|---|---|---|---|---|---|
| HZ-01 | Manifeste horizon-mod.toml valide | ✅ | — | — |  |
| HZ-02 | Provenance (ported_from) et pins natifs | ⚠️ | — | — | [native].horizon est un pin provisoire (000…0) : `cargo horizon-mod update` |
| HZ-03 | Limites et contenu du paquet .hmod | ✅ | — | — | 250 fichiers, 1.3 Mio |
| HZ-04 | Tous les JSON sont lisibles | ✅ | 0 | 0 | aucun défaut (jar : 0) |
| HZ-05 | Parité des ressources avec le jar | ✅ | — | — | 208/208 fichiers du jar présents (chemins migrés inclus) |
| HZ-06 | Modèles et textures référencés existent | ✅ | 0 | 0 | aucun défaut (jar : 0) |
| HZ-07 | Chaque bloc/objet a un nom en_us | ✅ | 1 | 0 | MEILLEUR que le jar : 0 défaut(s) contre 1 dans le jar |
| HZ-08 | Recettes au format 26.3 et cohérentes | ✅ | 0 | 0 | aucun défaut (jar : 0) |
| HZ-09 | Chaque bloc a une loot table | ✅ | 0 | 0 | aucun défaut (jar : 0) |
| HZ-10 | Dossiers de données au format 26.3 (singulier) | ✅ | — | — |  |
| HZ-11 | Définitions Horizon des blocs/objets | ✅ | — | — | 19 définitions |
| HZ-12 | Couverture des comportements Java | ⚠️ | — | — | 0/1 hooks implémentés, 1 écartés et documentés, 0 TODO(port), 16 HORIZON-VERIFY, 0 point(s) « Non porté » |
| HZ-13 | Le code Rust compile (cargo check) | ⏭ | — | — | SDK absent (.horizon/sdk) : aucun SDK publié pour la build Horizon courante, ou `cargo horizon-mod update` à lancer |
| HZ-14 | Tests unitaires (cargo test) | ⚠️ | — | — | PARTIEL : tests de la logique pure (1 module(s) sans mod_api) ; tests FakeHost non exécutables — SDK absent (.horizon/sdk) : aucun SDK publié pour la build Horizon courante, ou `cargo horizon-mod update` à lancer |
| HZ-17 | Entités du jar présentes dans le mod | ✅ | — | — | 16/16 entités du jar enregistrées dans le mod Horizon |
| HZ-15 | Vérification officielle cargo horizon-mod check | ✅ | — | — | {"ok":true,"report":{"api":"native-1/0000000000000000000000000000000000000000/0000000000000000000000000000000000000000","capabilities":[],"game":"26.3","id":"creeperoverhaul","kind":"native-mod","requires":[],"sha256":"f0f5956fd88b5134451e07597efbd7525efb2e3bf1b3d7d6be7e805b9cf9517b","side":null,"signed":false,"size":1017896,"version":"4.0.6","wasm":false}} |
| HZ-16 | Le .hmod correspond au dossier du mod | ✅ | — | — | 250 entrées |

## Détails

### HZ-02 Provenance (ported_from) et pins natifs

- [native].horizon est un pin provisoire (000…0) : `cargo horizon-mod update`
- [native].mixins est un pin provisoire (000…0) : `cargo horizon-mod update`

### HZ-12 Couverture des comportements Java

- 0/1 hooks implémentés, 1 écartés et documentés, 0 TODO(port), 16 HORIZON-VERIFY, 0 point(s) « Non porté »
- écarté volontairement (documenté dans PORTING.md) : ServerLifecycleEvents.SERVER_STARTING → server_about_to_start

### HZ-14 Tests unitaires (cargo test)

- PARTIEL : tests de la logique pure (1 module(s) sans mod_api) ; tests FakeHost non exécutables — SDK absent (.horizon/sdk) : aucun SDK publié pour la build Horizon courante, ou `cargo horizon-mod update` à lancer
- running 29 tests
- .............................
- test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
- running 0 tests
- test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
