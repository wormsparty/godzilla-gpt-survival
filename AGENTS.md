# Plan de développement du jeu

## Cadre à respecter

Les jalons 1 à 4 sont implémentés. La durée du quartier reste à mesurer en première partie. Poursuivre avec le jalon 5 lors de la prochaine demande de développement. Garder chaque jalon jouable et mettre à jour le plan lorsque des décisions sont validées.

- **Première livraison** — Jeu solo sur ordinateur, en Rust, en 3D temps réel, à la troisième personne avec caméra à l'épaule.
- **Durée retenue** — Viser 30 à 45 minutes pour une première partie complète, dans un quartier dense avec un affrontement final. Le prototype sera plus court.
- **Mise en scène retenue** — Scénariser toutes les apparitions du géant. Le joueur ignore quand il reviendra. Aucun tirage aléatoire ni minuteur global ne déclenche son retour.
- **Expérience** — Incarner une femme adulte aux cheveux longs, compétente et vulnérable. Faire ressentir le prix de chaque munition et de chaque soin, puis bouleverser le rythme dès que le géant surgit. Garder un ton grave, même au sommet de l'action.
- **Action et survie** — Éviter les puzzles et les mini-jeux de déverrouillage. Garder les interactions directes. Faire porter les choix sur le terrain, les menaces, la fuite, le combat et le risque de dépenser des ressources pour en récupérer.
- **Objectif** — Survivre aux rencontres, affaiblir éventuellement le géant à chacune d'elles et le tuer dans le face-à-face final.
- **Évolutions prévues** — Publier le prototype Web sur GitHub Pages via la CI. Préserver la possibilité de jouer en coopération P2P pour une version ultérieure.

Le décor, les noms, le moteur et les valeurs d'équilibrage ci-dessous sont des propositions de départ. Les éprouver en jeu. Créer des personnages, des lieux, des sons et des modèles originaux. Garder de la référence illustrée uniquement les principes d'ombrage décrits plus bas.

## Une aventure dans le quartier des écluses

Une technicienne de garde cherche pourquoi les pompes se sont arrêtées. Depuis la salle de contrôle, elle voit la cale sèche au-delà du canal. Elle devra en faire le tour pour y accéder. Le premier passage permet de mémoriser les lieux. Les passages suivants exploitent cette mémoire quand une voie familière s'effondre.

Le géant, surnommé **la Nef**, est un quadrupède amphibie dont les longues pattes enjambent les immeubles. Des membranes suspendues sous sa cage thoracique vibrent avant chaque impact. D'abord perçues comme un bruit de tuyauterie, elles deviendront le signal d'une ouverture pendant le combat. Montrer son échelle par les reflets dans les vitres, l'occultation des façades et la hauteur de l'eau déplacée.

| Séquence | Durée visée | Action et déclencheur écrit | Choix du joueur |
| --- | ---: | --- | --- |
| Station de pompage | 6–8 min | Rétablir le courant, repérer la cale et ouvrir le raccourci vers la salle de contrôle. Introduire un ennemi ordinaire dans un couloir contournable. | Dépenser des munitions pour fouiller le local ou repartir discrètement. |
| 1. Passerelle | 4–5 min | Au premier franchissement après la remise sous tension, le reflet de la Nef traverse les vitres. Une patte arrache la passerelle derrière l'héroïne. | Rejoindre l'escalier couvert ou s'attarder près d'une fenêtre pour atteindre une membrane. |
| Marché couvert | 7–10 min | Retrouver la commande de l'écluse, traverser les étals et déverrouiller le retour vers la station. Laisser une longue accalmie. | Chercher un kit dans les réserves en risquant d'attirer les rôdeurs. |
| 2. Retour au canal | 4–6 min | Sur le chemin du retour, après l'ouverture de la grille, une vague envahit la rue déjà parcourue. La Nef se penche entre les toits. | Prendre le passage abrité appris à l'aller ou emprunter la galerie haute pour la blesser. |
| 3. Entrée de la cale | 4–6 min | Après un répit dans la station, l'ouverture de l'écluse attire la Nef. Les abris du quai cèdent successivement. | Passer directement sous le portique ou profiter de sa dernière halte pour viser la membrane. |
| Face-à-face | 5–10 min | Une fois le joueur à l'abri dans la cabine de la cale, sauvegarder. La commande de fermeture des portes engage le combat final. | Lire les mouvements du géant, changer d'abri, provoquer des ouvertures et achever la Nef. |

Les durées incluent les déplacements et la fouille. Les interventions du géant avant le final durent environ 45 à 90 secondes chacune. Ne jamais afficher le calendrier des apparitions. Préserver la surprise initiale jusque dans le menu, le tutoriel et les objectifs.

## Règles de jeu

### Exploration et survie

- Prototyper au clavier et à la souris avec commandes reconfigurables. Marcher, courir, viser, tirer, recharger, interagir, se soigner et consulter l'inventaire. Ralentir le déplacement en visée. Rétracter la caméra près des murs et dégager le réticule des cheveux et du décor.
- Commencer avec une seule arme de fiction, un compteur de munitions, une réserve limitée et des kits à usage unique. Afficher les quantités à la demande et lors des changements. Garder les objets de progression séparés des consommables.
- Construire un premier rôdeur qui patrouille, enquête sur les bruits, poursuit à vue et abandonne la poursuite. Annoncer sa présence par des sons localisables. Prévoir une route d'évitement et une récompense facultative dans les endroits dangereux.
- Placer les ressources à la main. Consigner par secteur les stocks en entrée et en sortie, les détours et les morts pendant les essais. Ajuster pour qu'une erreur coûte cher et qu'une partie reste terminable après une mauvaise gestion.

### Mise en scène du géant

Décrire chaque rencontre par un identifiant stable, un prérequis de progression, un déclencheur unique, une trajectoire animée, des repères temporels, des volumes de danger, une ouverture facultative et un état de sortie. Animer le géant sur un parcours défini et préparer les variantes intactes et détruites du décor.

1. **Présage** — Couper un bruit familier, faire vibrer l'eau, déplacer une ombre. Laisser le contrôle au joueur.
2. **Irruption** — Synchroniser la première pulsation musicale, le changement de palette et la révélation du géant. Signaler chaque impact par le mouvement et le son avant d'activer le danger.
3. **Urgence** — Maintenir une issue praticable depuis chaque position autorisée au déclenchement. Réserver un bref angle de vue sur la membrane. Suspendre les nouvelles arrivées d'ennemis ordinaires pendant la séquence.
4. **Retrait** — Fermer l'ouverture, désactiver les dangers temporaires, conserver les dégâts et les changements du quartier. Laisser revenir progressivement l'ambiance. Traverser à nouveau le déclencheur reste sans effet.

### Blessures persistantes et final

- Partir de **1 000 PV**. Chaque rencontre préalable permet de retirer jusqu'à **40 PV**. Cumuler les dégâts réellement infligés par identifiant de rencontre. Plafonner chaque contribution séparément et ne jamais la recréditer lors d'une revisite.
- À l'entrée du final, calculer une seule fois `PV_initiaux = 1 000 − somme(des trois contributions)`. Trois fuites donnent 1 000 PV, des blessures de 15, 0 et 30 donnent 955 PV, trois réussites maximales donnent 880 PV. Montrer les cicatrices correspondantes et révéler la jauge au final.
- Dans la cale, alterner vagues et impacts annoncés. Après l'esquive, une membrane se déploie. Une commande de résonance de la cale, réutilisable après récupération, permet de la blesser même à court de munitions. Les réserves conservées accélèrent le combat. Intensifier le rythme sous 50 % des PV maximum. Terminer à zéro avec la chute du géant et un retour au silence.
- Sauvegarder aux moments calmes, notamment avant le final. Restaurer ensemble progression, rencontres achevées, blessures, santé, inventaire, objets ramassés et état du décor. Après une mort, reprendre le dernier point de contrôle dans son intégralité pour éviter les gains ou pertes en double.

## Image et son

Conserver ici la direction artistique pour pouvoir travailler sans le fichier de référence. Ne pas importer l'illustration dans le jeu, la décalquer ni en extraire une texture.

| Élément | Exploration | Présence de la Nef |
| --- | --- | --- |
| Lumière | Bleus ardoise, verts désaturés, éclairage local ivoire | Ambre incandescent, ombres presque noires et liserés crème sur les silhouettes |
| Son | Ventilation, eau, pas isolés et silences prolongés | Synthwave / retrowave originale à environ 125 BPM, basse pulsée et percussions qui se densifient avec le danger |
| Caméra | Épaule proche, visée précise | Léger élargissement hors visée pour lire la trajectoire du géant, secousses brèves et réglables |

- Tester un matériau 3D en WGSL avec trois ou quatre paliers de lumière, des noirs profonds, des hachures orientées selon les surfaces et une trame discrète dans les demi-teintes. Ancrer les traits au modèle pour éviter le scintillement en mouvement. Réserver les contours les plus marqués aux silhouettes importantes.
- Vérifier sur une même scène animée le visage, les mèches longues, le rôdeur, les abris et la membrane sous les deux éclairages. Prévoir un rendu allégé sans trame. Garder les zones sûres et les impacts lisibles en niveaux de gris.
- Piloter musique, lumière et caméra depuis les mêmes événements de rencontre. Précharger les pistes avant le déclencheur. Atténuer la musique pendant les signaux critiques. Les indices visuels doivent suffire pour survivre sans son.

## Architecture Rust

Utiliser **Bevy 0.20.1** avec deux paquets dans un espace de travail Cargo. Conserver `Cargo.lock`. Limiter les dépendances et vérifier leur compatibilité avec les cibles prévues avant adoption.

| Emplacement prévu | Responsabilité |
| --- | --- |
| `crates/simulation` | Règles en Rust testables sans fenêtre. Identifiants, commandes, santé, inventaires, progression, déroulement des rencontres, dégâts, événements et état sauvegardable versionné. |
| `crates/game` | Application Bevy. Entrées locales, intégration des collisions et animations, chargement du quartier, caméra, rendu, son, interface et sauvegarde sur disque. |
| `assets/` | Scènes et animations glTF/GLB, matériaux, shaders, pistes audio et données de réglage des rencontres. Documenter la provenance et les droits des ressources intégrées. |

**Déroulement d'un pas de simulation.** Échantillonner les entrées par image, puis consommer chaque action ponctuelle une seule fois. À pas fixe, traiter les commandes identifiées par joueur et numéro de pas, résoudre déplacements et collisions, appliquer interactions et dégâts, puis publier les changements d'état. Interpoler l'affichage entre deux pas. Les animations suivent les repères de la simulation. Une image sautée ne doit jamais annuler un impact.

**Préparer la coopération.** En solo, l'instance locale valide toutes les commandes. Conserver santé et inventaire par `PlayerId`, progression et géant au niveau de la session. Employer des identifiants stables pour les objets et rencontres. Tester deux joueurs simulés qui réclament le même objet au même pas. Une seule attribution doit réussir. Plus tard, un pair hôte validera les commandes et diffusera l'état partagé et les événements numérotés. Reporter le transport réseau, la connexion entre pairs et la compensation de latence.

**Préparer le Web.** Isoler le stockage, l'horloge système et les entrées propres au bureau. Utiliser le chargement asynchrone des ressources. Éviter de rendre obligatoires les threads natifs ou des effets GPU avancés. Séparer les dépendances natives par cible. Le jeu utilise WebGL 2 dans le navigateur. Le workflow `.github/workflows/pages.yml` assemble la page et publie le jeu depuis `main`. La compilation seule ne valide ni les shaders, ni la mémoire, ni les commandes dans le navigateur.

Repères techniques pour l'implémentation future — [pas fixe et interpolation dans Bevy](https://bevy.org/examples/movement/physics-in-fixed-timestep/), [matériau personnalisé et quantification de la lumière](https://bevy.org/examples/shaders/extended-material/).

## Jalons et critères de validation

1. **Socle jouable (implémenté).** Créer l'espace Cargo et une pièce en volumes simples reliée à une ruelle. Intégrer déplacement, caméra, collisions et interaction. Vérifier que la visée reste libre en angle fermé et que les déplacements restent cohérents à différentes fréquences d'affichage.
2. **Boucle de survie (implémentée).** Ajouter le rôdeur, la fouille, les consommables, les blessures et la reprise au point de contrôle. Valider deux parcours du même lieu, en évitant l'ennemi puis en le combattant. Vérifier les stocks après reprise.
3. **Prototype de 8 à 12 minutes (implémenté, durée à confirmer).** Relier la station à la passerelle. Intégrer la première irruption avec géant animé provisoire, changement de rendu, musique synchronisée et retrait. Ajouter un accès de test au final simplifié. Vérifier qu'une fuite comme une prise de risque permettent de progresser et que les PV du final diffèrent effectivement.
4. **Quartier complet (implémenté).** Construire le marché, le retour au canal, l'écluse et la cale. Intégrer les deux autres apparitions et le combat final. Tester le trajet aller-retour, les déclencheurs franchis plusieurs fois, les morts en pleine séquence et une victoire sans ressources à l'entrée du final.
5. **Finition sur ordinateur.** Finaliser modèles, cheveux, animations, ombrage, musique, mixage, options et menus. Mesurer les temps d'image pendant les apparitions sur une machine de référence documentée. Viser 60 images/s en 1080p. Faire chronométrer des premières parties sans aide et ajuster la durée, les ressources et les ouvertures. Tester l'exécutable optimisé avec ses ressources hors de l'arborescence de développement.

### Bilan du jalon 2

La galerie couverte à gauche permet de contourner la patrouille au pas. Le point de contrôle est enregistré à l’ouverture du sas. La réserve de la station contient trois cartouches et celle de la ruelle un kit. Les deux parcours, les stocks et les reprises après mort sont consignés dans le [bilan des essais](README.md#bilan-du-jalon-2). Le lancement natif Wayland est vérifié. Les valeurs de combat et le mixage sont provisoires.

### Bilan du jalon 3

La halle des turbines relie directement les pompes à la passerelle. Deux rôdeurs gardent des réserves facultatives. Les caisses permettent de les contourner au pas. Le franchissement de la sortie ferme la porte et enregistre la partie. La première irruption dure 48 secondes à partir du franchissement. La voie couverte, le poste de tir et la caisse exposée permettent de comparer les stocks et les blessures. Le sas donnait provisoirement accès à la cabine du final simplifié. Le trajet du jalon 4 remplace ce raccourci. Préserver les points de contrôle, les identifiants des rencontres et le calcul unique des PV.

Le [bilan des essais](README.md#bilan-du-jalon-3) détaille les parcours, la victoire sans consommables et les limites du chronométrage. La pression des patrouilles, le temps passé à couvert et le mixage restent à évaluer en première partie.

### Bilan du jalon 4

Le marché et ses deux réserves se parcourent dans les deux sens. La grille du canal s’ouvre au tableau du marché. Le passage de la sortie enregistre la partie et le retour dans la rue déclenche la vague. La voie couverte protège la technicienne, tandis que la galerie haute offre un angle de tir. Le quai des entrepôts rejoint la station d’origine. La commande de l’écluse engage la traversée du quai aux trois abris destructibles. La cabine enregistre la partie avant le combat.

Les trois rencontres de 48 secondes ont chacune un plafond de 40 PV. Le final conserve les cicatrices, exige une esquive pour ouvrir la membrane et permet la victoire par résonance seule. Le [bilan des essais](README.md#bilan-du-jalon-4) consigne les stocks, les reprises et le chronométrage. Le parcours sans fouille en 10 min 34 s avec commandes simulées est court au regard de la cible. Faire évaluer le rythme du marché, les attentes sous les abris et la durée du combat sans aide avant de fixer les valeurs du jalon 5.

### Vérifications à conserver

**WASM exclusivement en CI.** Ne jamais compiler le WebAssembly en local, y compris pour une vérification avec `cargo check`. Seul GitHub Actions vérifie la simulation et compile le jeu pour `wasm32-unknown-unknown`. Consulter les résultats de la CI pour cette cible.

En local, exécuter `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` et `cargo test --workspace`. Tester la version bureau avec `cargo run --release -p game`.

Automatiser en priorité les trois calculs de PV ci-dessus, les déclencheurs hors ordre ou répétés, le retour au calme, la restauration d'une sauvegarde et les interactions simultanées. Pour chaque jalon, consigner les essais effectués, les limites observées et les réglages restant à valider.
