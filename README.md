# Les Écluses

Prototype solo en 3D sous Bevy 0.20.1. Dans la station de pompage, approchez du tableau jaune à droite du sas et appuyez sur **E**. Le sas ouvert, suivez la ligne verte à gauche en marchant pour éviter la patrouille, ou engagez le rôdeur dans la ruelle. Activez le second tableau au fond pour remettre les pompes en marche. La porte à sa gauche mène à la halle des turbines.

Dans la halle, la sortie vers la passerelle est ouverte. Suivez la ligne verte au pas pour rester à couvert derrière les caisses. Deux rôdeurs patrouillent de l’autre côté. Une lampe orange signale trois cartouches et une lampe verte un kit. Vous pouvez passer sans tirer, attirer les rôdeurs en courant ou les combattre. La porte se referme derrière vous en quittant la halle.

## Jouer sur ordinateur

Avec Rust stable et Cargo, lancez le jeu depuis la racine du dépôt.

```sh
cargo run --release -p game
```

Sous Linux, le jeu prend en charge Wayland natif et X11 avec Vulkan. Prévoyez les bibliothèques de développement Wayland, X11, xkbcommon et ALSA ainsi que pkg-config. Dans une session Wayland, utilisez cette commande pour forcer le lancement sans XWayland.

```sh
env -u DISPLAY cargo run --release -p game
```

Les modèles, les animations et les matériaux de `scene.rs`, `scene/canal.rs` et `scene/district.rs`, ainsi que la musique et les effets de `sound.rs`, sont des créations originales générées en Rust pour ce projet. L’interface embarque [Liberation Mono Bold](assets/fonts/LiberationMono-Bold.ttf) pour les accents français. Cette police provient du paquet `ttf-liberation` et est fournie sans modification avec sa [licence SIL OFL 1.1](assets/fonts/LICENSE). Joindre la licence à toute distribution du jeu. Aucune ressource externe à télécharger au lancement.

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
| Activer ou couper les secousses de caméra | F3 |
| Revenir au point de contrôle | F9 |
| Recommencer et remplacer le point de contrôle | F4 |

## Jouer sur téléphone ou tablette

Ouvrez la page du jeu dans un navigateur avec WebGL 2. Le mode paysage laisse plus de place pour regarder autour de vous. Le compteur affiche les mégaoctets décompressés. Si le démarrage reste bloqué, le bouton **Réessayer** apparaît après 45 secondes sans progression.

- Touchez **Commencer** ou **Reprendre**. Le disque à gauche permet de marcher. Poussez-le jusqu’à ce que son centre devienne jaune pour courir.
- Glissez sur la scène pour tourner la caméra. **Viser** active ou désactive la visée. Chaque pression sur **Tirer** tire une cartouche. Utilisez **Recharger** pour remplir le chargeur.
- **Agir** sert à fouiller, à utiliser un tableau ou à reprendre après une mort. **Sac** affiche ou masque les stocks. **Soin** utilise un kit si vous êtes blessée.
- **Ⅱ** met le jeu en pause. Vous pouvez modifier les options, revenir au dernier point de contrôle ou commencer une nouvelle partie après confirmation. Le passage en arrière-plan met aussi le jeu en pause.

## Survie et reprise

Le Rive-4 contient quatre cartouches. Vous en avez deux en réserve. Fouillez la caisse à droite dans la station pour en récupérer trois autres. Le rôdeur entend la course et les tirs. Il lève les bras avant de frapper. Reculez pour éviter le coup. Cinq tirs au but suffisent à le neutraliser. Un kit rend jusqu’à 50 PV et reste dans le sac si votre santé est pleine. Une trousse supplémentaire se trouve entre les caisses, sur la droite de la ruelle.

Le jeu enregistre la partie à l’ouverture du sas, à la remise en marche des pompes, à la sortie de la halle, après la passerelle, à la sortie du marché, au retour dans la station et à l’entrée de la cabine. Au lancement, le jeu reprend au dernier point de contrôle.

Le format 4 conserve les patrouilles, les stocks, les caches fouillées, les blessures de la Nef et la progression qui détermine l’état des portes et des abris. Les sauvegardes des formats 1 à 3 restent lisibles. Les parties enregistrées dans l’ancienne cabine de test reprennent après la passerelle, à l’entrée du quartier, avec leurs stocks et la première contribution intacte. Sous Linux, le fichier est `$XDG_DATA_HOME/les-ecluses/station.ron`, par défaut `~/.local/share/les-ecluses/station.ron`. Dans le navigateur, le jeu utilise le stockage local du site. Si l’écriture échoue, la reprise reste disponible en mémoire pour la session en cours.

## Publication sur GitHub Pages

Dans les [paramètres Pages du dépôt](https://github.com/wormsparty/godzilla-gpt-survival/settings/pages), sélectionner **GitHub Actions** comme source de publication. [Guide GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages).

Le [workflow Pages](.github/workflows/pages.yml) teste la simulation, vérifie sa portabilité et compile le jeu en WebAssembly. Il utilise la version de `wasm-bindgen` de `Cargo.lock` pour générer le module JavaScript et retirer la section des noms de fonctions du fichier WebAssembly.

Chaque publication regroupe `game.css`, `game.js`, `touch.js` et `game_bg.wasm` dans un répertoire propre à l’exécution de GitHub Actions. La balise `<base>` de la page pointe vers ce répertoire pour éviter de mélanger plusieurs versions en cache. Si une page en cache référence des fichiers qui ont disparu, le navigateur redemande automatiquement la page une seule fois. L’adresse du jeu et les sauvegardes restent inchangées.

Avant publication, [le test tactile](web/mobile.test.mjs) vérifie dans Chrome la récupération après une mise à jour, le démarrage, les menus, la visée et la reprise sans capture de souris. Cette émulation ne mesure ni la mémoire disponible ni la fluidité sur téléphone.

- Une demande de fusion vers `main` vérifie la construction du site.
- Un envoi sur `main` ou un lancement manuel depuis cette branche déploie le site après une construction réussie.
- L’URL publiée apparaît dans le déploiement `github-pages`. WebGL 2 est requis. Sur ordinateur, autoriser la capture de la souris. Sur écran tactile, utiliser les commandes à l’écran.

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

## Bilan du jalon 3

<details>
<summary>Parcours, règles du final de test et résultats des essais (révèle la suite)</summary>

Le premier franchissement déclenche une séquence de 48 secondes. Les bandes contrastées annoncent chaque impact trois secondes à l’avance. Après la rupture, suivre la ligne verte à gauche pour traverser à couvert. Les deux lignes jaunes sur la droite délimitent le poste de tir. Chaque tir réussi sur la membrane ouverte retire 10 PV, dans la limite de 40. Une caisse près de la rambarde droite contient deux cartouches. Les voyants de pression du sas s’éteignent progressivement pendant la séquence.

Dans la version du jalon 3, la cabine servait de raccourci de test. Le [jalon 4](#bilan-du-jalon-4) a remplacé cet accès et rééquilibré le combat. Activer le tableau central pour fermer les portes. Changer de côté avant un coup de patte, reculer derrière la ligne transversale avant une vague. Pendant l’ouverture, tirer sur la membrane pour infliger 35 dégâts par cartouche ou utiliser **E** à proximité d’une borne verte pour infliger 80 dégâts. Les bornes partagent un délai de récupération de neuf secondes. La cadence des attaques augmente sous 500 PV.

Les essais automatisés partent de la station et empruntent la galerie au pas. Les stocks indiquent les PV, les cartouches chargées + la réserve, puis les kits.

| Parcours dans la halle | Entrée | Sortie ou reprise | Morts |
| --- | --- | --- | ---: |
| Traversée à couvert sans alerte ni tir | 100 · 4+2 · 1 | 100 · 4+2 · 1 | 0 |
| Caisse de la station, deux rôdeurs neutralisés, deux coups reçus, deux réserves fouillées | 100 · 4+5 · 1 | 30 · 2+0 · 2 | 0 |
| Course derrière les caisses puis immobilité, mort et restauration de la sauvegarde de test | 100 · 4+2 · 1 | 100 · 4+2 · 1 | 1 |

Les essais de la passerelle reprennent la traversée à couvert.

| Parcours sur la passerelle | Entrée | Cabine | PV au début du final | Morts sur le trajet |
| --- | --- | --- | ---: | ---: |
| Fuite à couvert | 100 · 4+2 · 1 | 100 · 4+2 · 1 | 1 000 | 0 |
| Deux tirs sans effet, un impact, détour par la caisse | 100 · 4+2 · 1 | 100 · 1+4 · 1 | 990 | 0 |
| Quatre impacts puis retour à couvert | 100 · 4+2 · 1 | 100 · 0+2 · 1 | 960 | 0 |

Le retour sur le déclencheur ne relance rien. Une mort sur la passerelle restaure la travée intacte. Une mort dans chacun des deux finals à 1 000 et 960 PV restaure la cabine avec la travée arrachée et les blessures enregistrées. Les trois cas de calcul pour le quartier complet donnent 1 000, 955 et 880 PV. Au jalon 3, seule la contribution de la passerelle était jouable.

**Chronométrage.** Avec les stocks de munitions et de kits mis à zéro à la cabine, la simulation gagne sans blessure en 2 min 29 s de combat. Le trajet complet automatisé prend 4 min 07 s. Le script connaît le chemin et enchaîne les esquives sans hésitation. La cible de 8 à 12 minutes en première partie reste à mesurer sans aide. Sur une traversée rapide, on peut attendre plus de 30 secondes à couvert. Le rythme, le coût des combats dans la halle et la lisibilité des signaux sonores restent à tester auprès de joueurs.

**Bureau.** Lancement optimisé vérifié sous Wayland avec Vulkan sur GeForce RTX 4060 Ti. Des captures internes Bevy en 1152 × 648 ont permis de contrôler les accents, les allées et les patrouilles de la halle, la révélation, le marquage de danger, la visée et la jauge du final. Les parcours complets ont été exécutés en simulation. Le mixage et le jeu dans le navigateur restent à valider. La compilation Web est réservée à GitHub Actions.

</details>

## Bilan du jalon 4

<details>
<summary>Itinéraire du quartier, combat et résultats des essais (révèle la suite)</summary>

Après le sas, suivre la voie couverte jusqu’au marché. La ligne verte contourne les deux patrouilles au pas. Les réserves derrière les étals contiennent trois cartouches et un kit. Au fond du marché, activer le tableau jaune, puis revenir par les mêmes allées. Le volet se ferme à la sortie et le jeu enregistre la partie.

Sur le chemin du retour, se réfugier sous l’auvent de la rue ou monter sur le marquage jaune de la galerie pour tirer. Au carrefour, prendre la grille à gauche de la passerelle en regardant vers la station. Longer les entrepôts et changer de côté avant les impacts. Deux cartouches se trouvent près de la dernière pile de caisses. Revenir dans la salle de départ, franchir la porte près de la pompe et ouvrir l’écluse.

Sur le quai, rejoindre le portique en suivant la ligne verte. Les trois abris s’effondrent successivement. La rambarde gauche offre une dernière fenêtre de tir et une caisse de deux cartouches. Chacune des trois rencontres dure 48 secondes. Chaque touche retire 10 PV dans la limite de 40 par rencontre. Les blessures se lisent sur la mâchoire de la Nef dans la cale.

**Combat final.** La cabine enregistre la partie avant la fermeture des portes. Changer de côté face à une patte, reculer derrière la ligne transversale face à une vague. Une esquive réussie ouvre la membrane pendant six secondes. Pendant cette ouverture, un tir réussi retire 35 PV et **E** près d’une borne verte retire 40 PV. Les deux bornes partagent neuf secondes de récupération. Le cycle passe de treize à onze secondes sous 500 PV. La jauge indique les PV restants sur les 1 000 d’origine.

**Essais en simulation.** Les stocks indiquent les PV, les cartouches chargées + la réserve, puis les kits. Les deux parcours traversent les étals au pas sans alerter les patrouilles.

| Parcours | Après la passerelle | Retour à la station | Cabine | Nef à la fermeture | Morts en chemin |
| --- | --- | --- | --- | ---: | ---: |
| Trois fuites sans fouille | 100 · 4+2 · 1 | 100 · 4+2 · 1 | 100 · 4+2 · 1 | 1 000 PV | 0 |
| Caisses de la station, de la passerelle, des entrepôts et du portique, douze impacts | 100 · 0+7 · 1 | 100 · 0+5 · 1 | 100 · 0+3 · 1 | 880 PV | 0 |

- Le détour armé derrière le premier étal coûte cinq tirs, rapporte trois cartouches et laisse quatre cartouches en tout. Après rechargement de la sauvegarde, la caisse reste vide et la patrouille neutralisée.
- Une mort dans la rue inondée restaure la sortie du marché. Une mort sous les abris restaure la station avec les trois toits intacts. Ces deux essais repartent avec 100 PV, 0+2 cartouches, un kit et la blessure de 40 PV de la passerelle. Les retours sur les déclencheurs après le retrait ne relancent aucune attaque.
- La reprise dans la cabine conserve les contributions. Les scénarios à 1 000, 990, 960 et 880 PV passent par le trajet jouable. Le cas à 955 PV au début du combat utilise les contributions de test 15, 0 et 30. Une esquive manquée empêche de blesser la Nef jusqu’à la prochaine esquive réussie.

**Durée.** Le script sans fouille termine en 40 581 pas à 64 Hz, soit 10 min 34 s. Après mise à zéro des cartouches et des kits à la cabine, le combat à 1 000 PV dure 18 775 pas, soit 4 min 53 s, sans blessure. Le script connaît les passages sûrs et les temps d’attaque. La cible de 30 à 45 minutes reste à vérifier auprès de joueurs découvrant le quartier. Les temps d’attente aux portes, les détours, la difficulté des esquives et le mixage restent à ajuster.

**Bureau.** Lancement optimisé sous Wayland et Vulkan sur GeForce RTX 4060 Ti. Les captures internes Bevy en 1152 × 648 ont permis de vérifier les étals, la voie couverte, les deux nouveaux angles de tir, les zones d’impact, les cicatrices et la jauge. Les parcours complets ont été testés dans la simulation. La validation Web dépend de GitHub Actions et d’un essai en navigateur.

</details>
