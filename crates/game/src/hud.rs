use crate::{
    Controls, Station,
    controls::{ACTIONS, Page},
};
use bevy::prelude::*;
use simulation::{
    Behaviour, Interaction, LOCAL, Stage,
    level::{Cache, Supply},
    nef::{Danger, REVEAL},
};

#[derive(Component)]
pub enum Label {
    Area,
    Objective,
    Help,
    Stats,
    Feedback,
}

pub fn spawn(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    // Bevy's embedded subset omits the French accents and apostrophe.
    let font = include_bytes!("../../../assets/fonts/LiberationMono-Bold.ttf");
    fonts
        .insert(AssetId::default(), Font::from_bytes(font.to_vec()))
        .unwrap();
    menu_panel(&mut commands);
    instruments(&mut commands);
    let slate = BackgroundColor(Color::srgba(0.025, 0.06, 0.08, 0.89));
    let gold = Color::srgb_u8(255, 198, 89);
    commands.spawn((
        Label::Stats,
        Text::default(),
        TextFont::from_font_size(17.),
        TextColor(gold),
        slate,
        Playing,
        Node {
            position_type: PositionType::Absolute,
            right: px(24),
            top: px(24),
            padding: UiRect::axes(px(17), px(12)),
            border: UiRect::right(px(3)),
            ..default()
        },
        BorderColor::all(gold),
    ));
    commands.spawn((
        Playing,
        Node {
            position_type: PositionType::Absolute,
            top: percent(66),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Label::Feedback,
            Text::default(),
            TextFont::from_font_size(18.),
            TextLayout::justify(Justify::Center),
            slate,
            Node {
                padding: UiRect::axes(px(14), px(8)),
                ..default()
            }
        )],
    ));
    commands.spawn((
        Playing,
        Node {
            position_type: PositionType::Absolute,
            left: px(24),
            top: px(24),
            padding: UiRect::axes(px(17), px(12)),
            border: UiRect::left(px(3)),
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            ..default()
        },
        BorderColor::all(gold),
        slate,
        children![
            (
                Label::Area,
                Text::default(),
                TextColor(gold),
                TextFont::from_font_size(13.)
            ),
            (
                Label::Objective,
                Text::default(),
                TextFont::from_font_size(17.)
            )
        ],
    ));
    commands.spawn((
        Playing,
        HelpPanel,
        Node {
            position_type: PositionType::Absolute,
            bottom: percent(6),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Label::Help,
            Text::default(),
            TextFont::from_font_size(15.),
            TextLayout::justify(Justify::Center),
            slate,
            Node {
                padding: UiRect::axes(px(16), px(9)),
                ..default()
            }
        )],
    ));
    commands.spawn((
        Playing,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                width: px(6),
                height: px(6),
                border: UiRect::all(px(1)),
                ..default()
            },
            BorderColor::all(Color::BLACK),
            BackgroundColor(Color::WHITE)
        )],
    ));
}

#[derive(Component)]
pub struct Playing;

#[derive(Component)]
pub struct HelpPanel;

#[derive(Component)]
pub struct Menu;

#[derive(Component)]
pub enum Section {
    Heading,
    Body,
    Footer,
}

fn menu_panel(commands: &mut Commands) {
    let gold = Color::srgb_u8(255, 193, 86);
    commands.spawn((
        Menu,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            padding: UiRect::left(percent(6)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.01, 0.04, 0.06, 0.36)),
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(19),
                padding: UiRect::all(px(26)),
                border: UiRect::left(px(4)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.065, 0.08, 0.95)),
            BorderColor::all(gold),
            children![
                (
                    Text::new("SERVICE  /  QUARTIER DES ÉCLUSES"),
                    TextFont::from_font_size(14.),
                    TextColor(gold)
                ),
                (
                    Section::Heading,
                    Text::default(),
                    TextFont::from_font_size(42.)
                ),
                (
                    Node {
                        height: px(2),
                        width: px(68),
                        ..default()
                    },
                    BackgroundColor(gold)
                ),
                (
                    Section::Body,
                    Text::default(),
                    TextFont::from_font_size(18.)
                ),
                (
                    Section::Footer,
                    Text::default(),
                    TextFont::from_font_size(15.),
                    TextColor(gold)
                )
            ]
        )],
    ));
}

type Overlay = Or<(With<Menu>, With<Playing>)>;

pub fn menu(
    controls: Res<Controls>,
    station: Res<Station>,
    window: Single<&Window>,
    mut scale: ResMut<UiScale>,
    mut roots: Query<(&mut Visibility, Has<Menu>), Overlay>,
    mut lines: Query<(&Section, &mut Text)>,
    mut help: Single<&mut Node, With<HelpPanel>>,
) {
    let portrait = controls.touch && window.height() > window.width();
    let factor = if controls.touch {
        // The canvas can have fewer logical pixels on high-density phones.
        (window.width() / if portrait { 720. } else { 900. }).min(window.height() / 480.)
    } else {
        (window.width() / 1152.)
            .min(window.height() / 648.)
            .clamp(0.55, 2.5)
    };
    help.bottom = percent(if portrait { 70 } else { 6 });
    if scale.0 != factor {
        scale.0 = factor;
    }
    // Touch home and confirmation panels are HTML buttons above the canvas.
    let html_menu = controls.touch && !matches!(controls.page, Page::Options(_));
    for (mut vis, menu) in &mut roots {
        vis.set_if_neq(if menu == controls.playing() || (menu && html_menu) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    if controls.playing() || html_menu {
        return;
    }
    let (heading, body, mut footer) = if let Some(i) = controls.binding {
        (
            "COMMANDES",
            format!(
                "{:02} / {}    {}\n\nAppuyez sur une touche libre.",
                i + 1,
                ACTIONS.len(),
                ACTIONS[i]
            ),
            "ÉCHAP   Annuler".to_string(),
        )
    } else {
        match controls.page {
            Page::Home => {
                let action = if controls.started || station.session.tick > 0 {
                    "Reprendre"
                } else {
                    "Commencer"
                };
                let movement = if controls.default_bindings() {
                    "ZQSD ou WASD"
                } else {
                    "Touches personnalisées"
                };
                (
                    if controls.started {
                        "PAUSE"
                    } else {
                        "LES ÉCLUSES"
                    },
                    format!(
                        "CLIC    {action}\n\nF1      Options\nF2      Commandes\nF9      Dernier point de contrôle\nF4      Nouvelle partie"
                    ),
                    format!("{movement}   /   Souris   /   Échap"),
                )
            }
            Page::Confirm => (
                "RECOMMENCER",
                "Le point de contrôle sera effacé.\nCette action est définitive.".to_string(),
                "F4   Confirmer     ÉCHAP   Annuler".to_string(),
            ),
            Page::Options(selected) => {
                let s = controls.settings;
                let values = [
                    ("Sensibilité", format!("{} %", s.sensitivity * 10)),
                    ("Secousses", format!("{} %", s.shake * 10)),
                    ("Musique", format!("{} %", s.music * 10)),
                    ("Effets et ambiance", format!("{} %", s.effects * 10)),
                    ("Trame", if s.hatching { "Oui" } else { "Non" }.to_string()),
                ];
                let rows = values
                    .iter()
                    .enumerate()
                    .map(|(i, (name, value))| {
                        format!(
                            "{}  {name:<20} {value:>5}",
                            if selected == i { ">" } else { " " }
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                (
                    "OPTIONS",
                    rows,
                    if controls.touch {
                        "↑ ↓   Choisir     − +   Régler".to_string()
                    } else {
                        "Flèches   Choisir et régler    F1   Retour".to_string()
                    },
                )
            }
        }
    };
    if controls.temporary {
        footer.push_str("\nRéglages temporaires · écriture impossible");
    }
    for (section, mut text) in &mut lines {
        let line = match section {
            Section::Heading => heading,
            Section::Body => &body,
            Section::Footer => &footer,
        };
        if text.0 != line {
            text.0 = line.to_owned();
        }
    }
}

pub fn update(
    station: Res<Station>,
    controls: Res<Controls>,
    mut labels: Query<(&Label, &mut Text, &mut Node, &mut TextColor)>,
) {
    let session = &station.session;
    let stage = session.stage;
    let p = session.player(LOCAL);
    let enemies = stage
        .hunters()
        .iter()
        .map(|&id| session.hunter(id))
        .filter(|e| e.hp > 0);
    let attacking = enemies.clone().any(|e| e.windup > 0);
    let chasing = enemies.clone().any(|e| e.behaviour == Behaviour::Chase);
    let investigating = enemies
        .clone()
        .any(|e| e.behaviour == Behaviour::Investigate);
    let n = &session.nef;
    let warning = n.warning(stage);
    let area = match stage {
        Stage::Offline | Stage::Powered => "07  /  STATION DE POMPAGE",
        Stage::Approach | Stage::Crossing | Stage::Cleared => "09  /  PASSERELLE",
        Stage::Market | Stage::Unlocked if p.pos.y < -178. => "11  /  MARCHÉ COUVERT",
        Stage::Market | Stage::Unlocked | Stage::CanalReady | Stage::Flood | Stage::Return => {
            "10  /  RUE DU CANAL"
        }
        Stage::Station if p.pos.x > -5. => "07  /  STATION DE POMPAGE",
        Stage::Station | Stage::Quay | Stage::DockClear => "12  /  ÉCLUSE",
        Stage::Cabin | Stage::Final | Stage::Won => "13  /  CALE SÈCHE",
        _ => "08  /  HALLE DES TURBINES",
    };
    let objective = match stage {
        Stage::Offline => "Ouvrir le sas au tableau jaune",
        Stage::Powered => "Relancer les pompes au fond de la ruelle",
        Stage::Pumping if p.pos.y > -20. => "Porte de service à gauche des pompes",
        Stage::Pumping => "Traverser la halle et rejoindre la passerelle",
        Stage::Approach => "Traverser le canal",
        Stage::Crossing if n.elapsed < REVEAL => "Traverser le canal",
        Stage::Crossing if p.pos.y < -107. => "À couvert   /   Sas sous pression",
        Stage::Crossing => "Gagner l’abri au bout de la ligne verte",
        Stage::Cleared => "Rejoindre le marché au-delà du sas",
        Stage::Market if p.pos.y > -178. => "Suivre la voie couverte jusqu’au marché",
        Stage::Market => "Atteindre la commande au fond des halles",
        Stage::Unlocked => "Revenir par les étals jusqu’à la rue du canal",
        Stage::CanalReady => "Rejoindre la station par la grille du canal",
        Stage::Flood | Stage::Return if p.pos.y < -130. => "Longer l’abri jusqu’au carrefour",
        Stage::Flood | Stage::Return if p.pos.x < 10. => {
            "Prendre la grille à gauche de la passerelle"
        }
        Stage::Flood if p.pos.y > -42. => "Rester sous l’auvent   /   Sas sous pression",
        Stage::Flood | Stage::Return => "Longer les entrepôts jusqu’à la station",
        Stage::Station if p.pos.x > -5. => "Porte à côté de la pompe verte",
        Stage::Station => "Ouvrir l’écluse au tableau jaune",
        Stage::Quay if p.pos.y < -54. => "À couvert   /   Cabine sous pression",
        Stage::Quay => "Courir sous le portique au bout du quai",
        Stage::DockClear => "Entrer dans la cabine sous le portique",
        Stage::Cabin => "Fermer les portes au tableau central",
        Stage::Final if n.open(stage) => "Viser la membrane ou activer une borne",
        Stage::Final => "Éviter la zone rayée",
        Stage::Won => "La Nef est tombée",
    };
    let key = |i: usize| match controls.settings.keys[i] {
        _ if controls.touch => "Agir".to_string(),
        KeyCode::ShiftLeft => "Maj".to_string(),
        k => format!("{k:?}").trim_start_matches("Key").to_string(),
    };
    let help = if p.hp == 0 {
        format!("[ {} ]  Reprendre au point de contrôle", key(5))
    } else if controls.touch && stage == Stage::Won {
        "Fin du prototype   /   Pause pour rejouer".into()
    } else if stage == Stage::Won {
        "Fin du prototype    /    F9  Rejouer le final    /    F4  Recommencer".into()
    } else if let Some(action) = session.interaction(LOCAL) {
        let prompt = match action {
            Interaction::Panel(Stage::Offline) => "Mettre sous tension",
            Interaction::Panel(Stage::Powered) => "Relancer les pompes",
            Interaction::Panel(Stage::Market) => "Déverrouiller la grille du canal",
            Interaction::Panel(Stage::Station) => "Ouvrir l’écluse",
            Interaction::Panel(Stage::Cabin) => "Fermer les portes de la cale",
            Interaction::Panel(_) => "Activer le tableau",
            Interaction::Resonance => "Déclencher la résonance",
            Interaction::Search(cache) => match cache.supply() {
                Supply::Kit => "Fouiller la trousse médicale",
                Supply::Rounds(_) => "Fouiller la caisse de munitions",
            },
        };
        format!("[ {} ]  {prompt}", key(5))
    } else if controls.touch {
        String::new()
    } else if controls.inventory {
        format!(
            "{}  Recharger    /    {}  Soin (+50 PV)    /    F9  Reprendre    /    F4  Recommencer",
            key(8),
            key(9)
        )
    } else if stage == Stage::Offline {
        format!(
            "{}  Courir    /    {}  Inventaire    /    Echap  Pause    /    F2  Touches",
            key(4),
            key(10)
        )
    } else {
        format!(
            "Clic droit  Viser    /    Clic gauche  Tirer    /    {}  Recharger    /    {}  Soin    /    {}  Inventaire",
            key(8),
            key(9),
            key(10)
        )
    };
    let danger = enemies.count() > 0;
    let feedback = if p.hp == 0 {
        "Vous avez succombé"
    } else if stage == Stage::Won {
        ""
    } else if let Some((danger, _)) = warning {
        match danger {
            Danger::Rear if danger.contains(p.pos) => "Rupture !   /   Courez vers l’abri",
            Danger::Deck if danger.contains(p.pos) => "Impact !   /   Rejoignez la ligne verte",
            Danger::Flood if danger.contains(p.pos) => "Vague !   /   Courez sous l’abri vert",
            Danger::Awning(_) | Danger::Wash if danger.contains(p.pos) => {
                "Courez vers le portique !"
            }
            Danger::PierWest | Danger::PierEast | Danger::West | Danger::East
                if danger.contains(p.pos) =>
            {
                "Impact !   /   Changez de côté"
            }
            Danger::Wave if danger.contains(p.pos) => "Vague !   /   Reculez vers la porte",
            _ => "Hors de la zone d’impact",
        }
    } else if attacking {
        "Attaque imminente   /   Reculez !"
    } else if station.hurt_ticks > 0 {
        "Blessure   /   -35 PV"
    } else if p.reloading > 0 {
        "Rechargement..."
    } else if station.hit_ticks > 0 && (danger || stage == Stage::Final) {
        "Touché"
    } else if station.notice_ticks > 0 {
        station.notice
    } else if stage.encounter().is_some() && n.open(stage) {
        if n.can_aim(stage, p.pos) {
            "Visez la membrane lumineuse"
        } else if stage == Stage::Flood {
            "Angle de tir sur la galerie haute jaune"
        } else if stage == Stage::Quay {
            "Angle de tir près de la rambarde jaune à gauche"
        } else if p.pos.y < -92. {
            "Angle de tir en arrière sur le marquage jaune"
        } else {
            "Angle de tir possible sur le marquage jaune à droite"
        }
    } else if stage == Stage::Crossing
        && p.pos.y < -107.
        && !session.searched.contains(&Cache::Bridge)
    {
        "Caisse de munitions sur la passerelle exposée"
    } else if stage == Stage::Final && n.open(stage) && n.cooldown == 0 {
        "Résonance prête   /   Approchez d’une borne latérale"
    } else if stage == Stage::Final && n.open(stage) {
        "Bornes en recharge   /   Tir possible"
    } else if chasing {
        "Le rôdeur vous poursuit"
    } else if investigating {
        "Le rôdeur a entendu un bruit"
    } else if stage == Stage::Market && (-189. ..-178.).contains(&p.pos.y) {
        "Suivez la ligne verte au pas   /   Réserves derrière les étals"
    } else if stage == Stage::Pumping && (-26. ..-20.).contains(&p.pos.y) {
        "Marchez à couvert   /   Les rôdeurs entendent la course"
    } else if stage == Stage::Powered && danger && p.pos.y > -7. {
        "Suivez la ligne verte au pas pour contourner la ruelle"
    } else {
        ""
    };
    let stats = if controls.inventory
        || controls.input.aiming
        || station.stats_ticks > 0
        || p.reloading > 0
        || p.hp <= 30
        || stage == Stage::Final
    {
        if controls.touch {
            format!(
                "{} PV · {} kit(s)\nRive-4   {} + {}",
                p.hp, p.kits, p.loaded, p.reserve
            )
        } else {
            format!(
                "{} PV    /    {} kit(s)\nRive-4    {} + {} en réserve",
                p.hp, p.kits, p.loaded, p.reserve
            )
        }
    } else {
        String::new()
    };
    for (label, mut text, mut node, mut color) in &mut labels {
        let line = match label {
            Label::Area => area,
            Label::Objective => objective,
            Label::Help => &help,
            Label::Stats => &stats,
            Label::Feedback => {
                color.0 = if station.hurt_ticks > 0
                    || attacking
                    || p.hp == 0
                    || warning.is_some_and(|(d, _)| d.contains(p.pos))
                {
                    Color::srgb_u8(255, 125, 101)
                } else {
                    Color::WHITE
                };
                feedback
            }
        };
        if matches!(label, Label::Help | Label::Feedback) {
            node.max_width = if controls.touch {
                percent(48)
            } else {
                Val::Auto
            };
        }
        node.display = if line.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        if text.0 != line {
            text.0 = line.to_owned();
        }
    }
}

#[derive(Component)]
pub struct Gauge;

#[derive(Component)]
pub struct LifeText;

fn instruments(commands: &mut Commands) {
    let navy = BackgroundColor(Color::srgb_u8(10, 23, 30));
    commands.spawn((
        Gauge,
        Playing,
        Node {
            position_type: PositionType::Absolute,
            left: percent(35),
            width: percent(30),
            bottom: percent(16),
            height: px(23),
            justify_content: JustifyContent::Center,
            ..default()
        },
        navy,
        children![
            (
                LifeBar,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(165, 55, 31))
            ),
            (LifeText, Text::default(), TextFont::from_font_size(15.))
        ],
    ));
}

#[derive(Component)]
pub struct LifeBar;

pub fn gauge(
    station: Res<Station>,
    mut panel: Single<&mut Node, With<Gauge>>,
    mut bar: Single<&mut Node, (With<LifeBar>, Without<Gauge>)>,
    mut text: Single<&mut Text, With<LifeText>>,
) {
    let n = &station.session.nef;
    panel.display = if station.session.stage == Stage::Final {
        Display::Flex
    } else {
        Display::None
    };
    bar.width = percent(n.hp as f32 * 100. / simulation::nef::MAX_LIFE as f32);
    text.0 = format!("LA NEF    {} / {} PV", n.hp, simulation::nef::MAX_LIFE);
}
