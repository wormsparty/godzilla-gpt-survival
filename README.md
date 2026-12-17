# Les Écluses

Prototype solo en 3D sous Bevy 0.20.1. Dans la station de pompage, approchez du tableau jaune à droite du sas et appuyez sur **E**. Traversez la ruelle puis activez le second tableau pour remettre les pompes en marche.

## Jouer sur ordinateur

Avec Rust stable et Cargo, lancez le jeu depuis la racine du dépôt.

```sh
cargo run --release -p game
```

Sous Linux, cette configuration utilise X11 ou XWayland et Vulkan. Les modèles et les matériaux sont générés en Rust dans `crates/game/src/scene.rs`. L’interface utilise la police intégrée à Bevy. Aucune ressource externe à télécharger au lancement.

| Action | Commande par défaut |
| --- | --- |
| Capturer ou libérer la souris | Clic gauche ou Échap |
| Se déplacer | ZQSD sur AZERTY, WASD sur QWERTY |
| Tourner la caméra | Souris |
| Courir | Maj gauche |
| Viser et ralentir | Clic droit ou Ctrl gauche |
| Utiliser le tableau à proximité | E |
| Réaffecter les sept touches pour la session | F2 puis suivre les indications |
| Recommencer | F4 |

## Publication sur GitHub Pages

Dans les [paramètres Pages du dépôt](https://github.com/wormsparty/godzilla-gpt-survival/settings/pages), sélectionner **GitHub Actions** comme source de publication. [Guide GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages).

Le [workflow Pages](.github/workflows/pages.yml) teste la simulation, vérifie sa portabilité et compile le jeu en WebAssembly. Il utilise la version de `wasm-bindgen` de `Cargo.lock` pour générer le module JavaScript. Les chemins relatifs permettent de servir le jeu dans le sous-répertoire du dépôt.

- Une demande de fusion vers `main` vérifie la construction du site.
- Un envoi sur `main` ou un lancement manuel depuis cette branche déploie le site après une construction réussie.
- L’URL publiée apparaît dans le déploiement `github-pages`. Utiliser un navigateur de bureau avec WebGL 2 et autoriser la capture de la souris.

**La compilation WASM est réservée à la CI**, y compris les vérifications de cible. Les commandes locales figurent dans [AGENTS.md](AGENTS.md).

## Bilan du jalon 1

Le parcours a été terminé avec des entrées simulées dans la version optimisée sous Linux, en 1152 × 648 avec Xvfb et Vulkan. Les tests natifs couvrent la traversée et le retour, les collisions, les commandes simultanées ou périmées, la consommation unique des interactions, la visée en angle fermé et les déplacements à 30, 60 et 144 images/s.

La simulation tourne à 64 pas/s. La caméra masque temporairement le personnage quand un obstacle la force à se rapprocher du réticule. La sensibilité de la souris et la transition près des murs restent à évaluer en jeu. Le rendu WebGL 2 et la capture du pointeur en navigateur restent à tester après publication.

Ce parcours court se termine au redémarrage des pompes. Le rôdeur, le combat, les consommables et les points de contrôle sont prévus au jalon 2.
