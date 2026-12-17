use crate::{Controls, Station, controls::ACTIONS};
use bevy::prelude::*;
use simulation::{LOCAL, Stage};

#[derive(Component)]
pub enum Label {
    Objective,
    Help,
}

pub fn spawn(mut commands: Commands) {
    let slate = BackgroundColor(Color::srgba(0.025, 0.06, 0.08, 0.89));
    let gold = Color::srgb_u8(255, 198, 89);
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
    mut labels: Query<(&Label, &mut Text)>,
) {
    let stage = station.session.stage;
    let objective = match stage {
        Stage::Offline => "Ouvrir le sas au tableau jaune",
        Stage::Powered => "Rejoindre le fond de la ruelle",
        Stage::Pumping => "Pompes en marche",
    };
    let help = if let Some(i) = controls.binding {
        format!(
            "{} / 7   {}   |   Appuyez sur une touche libre   |   Echap  Annuler",
            i + 1,
            ACTIONS[i]
        )
    } else if !controls.captured {
        if controls.default_bindings() {
            "Cliquer pour jouer    /    ZQSD ou WASD    /    F2  Configurer".into()
        } else {
            "Cliquer pour jouer    /    Mes touches    /    F2  Configurer".into()
        }
    } else if station.session.in_reach(LOCAL) {
        let key = format!("{:?}", controls.keys[5]);
        let action = if stage == Stage::Offline {
            "Mettre sous tension"
        } else {
            "Relancer les pompes"
        };
        format!("[ {} ]  {action}", key.trim_start_matches("Key"))
    } else if stage == Stage::Pumping {
        "Fin du parcours    /    F4  Recommencer".into()
    } else {
        let run = match controls.keys[4] {
            KeyCode::ShiftLeft => "Maj".to_owned(),
            key => format!("{key:?}"),
        };
        format!(
            "{}  Courir    /    Clic droit  Viser    /    Echap  Souris    /    F2  Touches",
            run.trim_start_matches("Key")
        )
    };
    for (label, mut text) in &mut labels {
        let line = match label {
            Label::Objective => objective,
            Label::Help => &help,
        };
        if text.0 != line {
            text.0 = line.to_owned();
        }
    }
}
