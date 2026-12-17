# Les Écluses

Prototype solo en 3D sous Bevy 0.20.1. Dans la station de pompage, approchez du tableau jaune à droite du sas et appuyez sur **E**. Le sas ouvert, suivez la ligne verte à gauche en marchant pour éviter la patrouille, ou engagez le rôdeur dans la ruelle. Activez le second tableau au fond pour remettre les pompes en marche.

## Jouer sur ordinateur

Avec Rust stable et Cargo, lancez le jeu depuis la racine du dépôt.

```sh
cargo run --release -p game
```

Sous Linux, le jeu prend en charge Wayland natif et X11 avec Vulkan. Prévoyez les bibliothèques de développement Wayland, X11, xkbcommon et ALSA ainsi que pkg-config. Dans une session Wayland, utilisez cette commande pour forcer le lancement sans XWayland.

```sh
env -u DISPLAY cargo run --release -p game
```

Les modèles et matériaux de `crates/game/src/scene.rs` et les effets sonores de `crates/game/src/sound.rs` sont des créations originales générées en Rust pour ce projet. L’interface utilise la police intégrée à Bevy. Aucune ressource externe à télécharger au lancement.

| Action | Commande par défaut |
| --- | --- |
| Jouer ou mettre en pause | Clic gauche ou Échap |
| Se déplacer | ZQSD sur AZERTY, WASD sur QWERTY |
| Tourner la caméra | Souris |
| Courir | Maj gauche |
| Viser et ralentir | Clic droit ou Ctrl gauche |
| Tirer une cartouche | Clic gauche après capture ou F |
| Recharger | R |
| Fouiller, activer un tableau ou reprendre après la mort | E |
| Utiliser un kit de soins | H |
| Consulter les stocks | Maintenir I |
| Réaffecter les onze touches pour la session | F2 puis suivre les indications |
| Revenir au point de contrôle | F9 |
| Recommencer et remplacer le point de contrôle | F4 |

## Survie et reprise

Le Rive-4 contient quatre cartouches. Vous en avez deux en réserve. Fouillez la caisse à droite dans la station pour en récupérer trois autres. Le rôdeur entend la course et les tirs. Il lève les bras avant de frapper. Reculez pour éviter le coup. Cinq tirs au but suffisent à le neutraliser. Un kit rend jusqu’à 50 PV et reste dans le sac si votre santé est pleine. Une trousse supplémentaire se trouve entre les caisses, sur la droite de la ruelle.

Le jeu enregistre la partie à l’ouverture du sas et reprend au dernier point de contrôle au lancement. Sous Linux, le fichier est `$XDG_DATA_HOME/les-ecluses/station.ron`, par défaut `~/.local/share/les-ecluses/station.ron`. Dans le navigateur, le jeu utilise le stockage local du site. Si l’écriture échoue, la reprise reste disponible en mémoire pour la session en cours.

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

## Bilan du jalon 2

Les parcours automatisés se terminent au redémarrage des pompes. Les stocks indiquent les PV, les cartouches chargées + celles en réserve, puis les kits.

| Essai de simulation | Départ au sas | Arrivée ou reprise | Morts |
| --- | --- | --- | ---: |
| Galerie couverte au pas, sans fouille ni alerte | 100 · 4+2 · 1 | 100 · 4+2 · 1 | 0 |
| Munitions avant le sas, cinq impacts, un coup reçu, détour médical | 100 · 4+5 · 1 | 65 · 3+1 · 2 | 0 |
| Fouille médicale, tir, soin, mort et reprise, deux fois | 100 · 4+5 · 1 | 100 · 4+5 · 1 à chaque reprise | 2 |

Les tests couvrent aussi la réattribution impossible d’une cache, le bruit derrière un mur, la fin de la poursuite, l’esquive et la restauration de la session dans Bevy. La version optimisée a démarré sous Wayland natif avec Vulkan sur GeForce RTX 4060 Ti. Les deux parcours ont été vérifiés en simulation. La précision à la souris, le volume des signaux spatiaux et le délai d’esquive restent à évaluer en jeu. Le fonctionnement dans le navigateur reste à confirmer après passage en CI.
