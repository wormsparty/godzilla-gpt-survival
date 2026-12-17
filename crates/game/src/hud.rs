use crate::{Controls, Station, controls::ACTIONS};
use bevy::prelude::*;
use simulation::{Behaviour, Interaction, LOCAL, Stage, level::Cache};

#[derive(Component)]
pub enum Label {
    Objective,
    Help,
    Stats,
    Feedback,
}

pub fn spawn(mut commands: Commands) {
    let slate = BackgroundColor(Color::srgba(0.025, 0.06, 0.08, 0.89));
    let gold = Color::srgb_u8(255, 198, 89);
    commands.spawn((
        Label::Stats,
        Text::default(),
        TextFont::from_font_size(17.),
        TextColor(gold),
        slate,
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
                Text::new("07  /  STATION DE POMPAGE"),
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

pub fn update(
    station: Res<Station>,
    controls: Res<Controls>,
    mut labels: Query<(&Label, &mut Text, &mut Node, &mut TextColor)>,
) {
    let session = &station.session;
    let stage = session.stage;
    let p = session.player(LOCAL);
    let enemy = &session.prowler;
    let objective = match stage {
        Stage::Offline => "Ouvrir le sas au tableau jaune",
        Stage::Powered => "Relancer les pompes au fond de la ruelle",
        Stage::Pumping => "Pompes en marche",
    };
    let key = |i: usize| match controls.keys[i] {
        KeyCode::ShiftLeft => "Maj".to_string(),
        k => format!("{k:?}").trim_start_matches("Key").to_string(),
    };
    let help = if let Some(i) = controls.binding {
        format!(
            "{} / {}   {}   |   Appuyez sur une touche libre   |   Echap  Annuler",
            i + 1,
            ACTIONS.len(),
            ACTIONS[i]
        )
    } else if !controls.captured {
        let movement = if controls.default_bindings() {
            "ZQSD ou WASD"
        } else {
            "Mes touches"
        };
        format!("Cliquer pour jouer    /    {movement}    /    F2  Configurer")
    } else if p.hp == 0 {
        format!("[ {} ]  Reprendre au point de contrôle", key(5))
    } else if stage == Stage::Pumping {
        "Fin du parcours    /    F9  Rejouer depuis le sas    /    F4  Recommencer".into()
    } else if let Some(action) = session.interaction(LOCAL) {
        let prompt = match action {
            Interaction::Panel(Stage::Offline) => "Mettre sous tension",
            Interaction::Panel(_) => "Relancer les pompes",
            Interaction::Search(Cache::Workshop) => "Fouiller la caisse de munitions",
            Interaction::Search(Cache::Alley) => "Fouiller la trousse médicale",
        };
        format!("[ {} ]  {prompt}", key(5))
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
    let danger = stage == Stage::Powered && enemy.hp > 0;
    let feedback = if p.hp == 0 {
        "Vous avez succombé"
    } else if stage == Stage::Pumping {
        ""
    } else if danger && enemy.windup > 0 {
        "Attaque imminente   /   Reculez !"
    } else if station.hurt_ticks > 0 {
        "Blessure   /   -35 PV"
    } else if p.reloading > 0 {
        "Rechargement..."
    } else if station.hit_ticks > 0 && enemy.hp > 0 {
        "Touché"
    } else if station.notice_ticks > 0 {
        station.notice
    } else if danger && enemy.behaviour == Behaviour::Chase {
        "Le rôdeur vous poursuit"
    } else if danger && enemy.behaviour == Behaviour::Investigate {
        "Le rôdeur a entendu un bruit"
    } else if danger && p.pos.y > -7. {
        "Suivez la ligne verte au pas pour contourner la ruelle"
    } else {
        ""
    };
    let stats = if controls.inventory
        || controls.input.aiming
        || station.stats_ticks > 0
        || p.reloading > 0
        || p.hp <= 30
        || stage == Stage::Pumping
    {
        format!(
            "{} PV    /    {} kit(s)\nRive-4    {} + {} en réserve",
            p.hp, p.kits, p.loaded, p.reserve
        )
    } else {
        String::new()
    };
    for (label, mut text, mut node, mut color) in &mut labels {
        let line = match label {
            Label::Objective => objective,
            Label::Help => &help,
            Label::Stats => &stats,
            Label::Feedback => {
                color.0 = if station.hurt_ticks > 0 || enemy.windup > 0 || p.hp == 0 {
                    Color::srgb_u8(255, 125, 101)
                } else {
                    Color::WHITE
                };
                feedback
            }
        };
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
