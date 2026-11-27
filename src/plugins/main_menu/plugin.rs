use std::{
    fs::{create_dir_all, read_to_string, write},
    path::PathBuf,
};

use bevy::prelude::*;
use ron::{
    from_str,
    ser::{PrettyConfig, to_string_pretty},
};
use serde::{Deserialize, Serialize};

use crate::{
    plugins::{
        GAME_NAME, SAVE_FILE_NAME,
        buttons::FeedbackTextMessage,
        main_menu::state::IsMainMenuShown,
        map::{MapResource, VisibleElement},
        turn::TurnResource,
        units::UnitResource,
    },
    state::AppState,
};

#[derive(Component, Default, Clone)]
pub struct MainMenuComponent;

fn spawn_main_title() -> impl Scene {
    bsn! {
        VisibleElement
        Name::new("Main menu Scene")
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            margin: UiRect { left: px(10), right: px(10), top:px(10), bottom: px(30)}
        }
        Children [(
            Name::new("Main Menu Sprite")
            ImageNode { image: "main_menu.png" }
        )]
    }
}

fn spawn_toggle_escape_textbox() -> impl Scene {
    bsn! {
        VisibleElement
        Name::new("Toggle Escape textbox Scene")
        Node {
            width: px(250),
            height: px(30),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            margin: UiRect::all(px(10)),
        }
        BackgroundColor(Color::srgba(0.0,0.0,0.0,0.8))
        Children [(
            Name::new("Toggle Escape textbox Text")
            Text::new("Press escape to show/hide menu")
            TextFont {
                font_size: FontSize::Px(13.0),
            }
            TextColor(Color::srgb(0.9, 0.9, 0.9))
        )]
    }
}

#[derive(Component, Default, Clone)]
pub struct SaveButton;

fn spawn_save_button() -> impl Scene {
    bsn! {
        VisibleElement
        Name::new("Save button Scene")
        Button
        SaveButton
        Node {
            width: px(100),
            height: px(30),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            margin: UiRect::all(px(10)),
        }
        BorderColor::all(Color::WHITE)
        BackgroundColor(Color::BLACK)
        Children [(
            Name::new("Save button text")
            Text::new("Save Game")
            TextFont {
                font_size: FontSize::Px(13.0),
            }
            TextColor(Color::srgb(0.9, 0.9, 0.9))
        )]
    }
}

#[derive(Serialize, Deserialize)]
struct GameStateGlobal {
    turn_resource: TurnResource,
    map_resource: MapResource,
}

#[derive(Serialize, Deserialize)]
struct GameState {
    global: GameStateGlobal,
    unit_resource: UnitResource,
}

pub fn on_save_button_click(
    interaction_query: Single<&Interaction, (With<SaveButton>, Changed<Interaction>)>,
    mut feedback_text_message_writer: MessageWriter<FeedbackTextMessage>,
    turn_resource: Res<TurnResource>,
    map_resource: Res<MapResource>,
    unit_resource: Res<UnitResource>,
) {
    let interaction = interaction_query.into_inner();
    if *interaction == Interaction::Pressed {
        info!("Save button click !");
        let save_path = get_data_dir().join(GAME_NAME);
        create_dir_all(&save_path).expect("Save path must be created");
        let game_state: GameState = GameState {
            global: GameStateGlobal {
                turn_resource: turn_resource.into_inner().clone(),
                map_resource: map_resource.into_inner().clone(),
            },
            unit_resource: unit_resource.into_inner().clone(),
        };
        write(
            save_path.join(SAVE_FILE_NAME),
            to_string_pretty(&game_state, PrettyConfig::default())
                .expect("State must be serializable"),
        )
        .expect("Must be able to write save file");
        feedback_text_message_writer.write(FeedbackTextMessage {
            text: Some("GAME SAVED !".into()),
        });
    }
}

fn get_data_dir() -> PathBuf {
    dirs::data_dir().expect("Data dir must be defined")
}

#[derive(Component, Default, Clone)]
pub struct LoadButton;

fn spawn_load_button() -> impl Scene {
    bsn! {
        VisibleElement
        Name::new("Load button Scene")
        Button
        LoadButton
        Node {
            width: px(100),
            height: px(30),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            margin: UiRect::all(px(10)),
        }
        BorderColor::all(Color::WHITE)
        BackgroundColor(Color::BLACK)
        Children [(
            Name::new("Load button text")
            Text::new("Load Game")
            TextFont {
                font_size: FontSize::Px(13.0),
            }
            TextColor(Color::srgb(0.9, 0.9, 0.9))
        )]
    }
}

pub fn on_load_button_click(
    interaction_query: Single<&Interaction, (With<LoadButton>, Changed<Interaction>)>,
    mut feedback_text_message_writer: MessageWriter<FeedbackTextMessage>,
    mut turn_resource: ResMut<TurnResource>,
    mut map_resource: ResMut<MapResource>,
    mut unit_resource: ResMut<UnitResource>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let interaction = interaction_query.into_inner();
    if *interaction == Interaction::Pressed {
        info!("Load button click !");
        let game_state: GameState = from_str::<GameState>(
            &read_to_string(get_data_dir().join(GAME_NAME).join(SAVE_FILE_NAME))
                .expect("Must be able to write save file"),
        )
        .expect("File content must be deserializable");

        *turn_resource = game_state.global.turn_resource;
        *map_resource = game_state.global.map_resource;
        *unit_resource = game_state.unit_resource;

        feedback_text_message_writer.write(FeedbackTextMessage {
            text: Some("GAME LOADED !".into()),
        });

        next_state.set(AppState::MapGenerationStart);
    }
}

#[derive(Component, Default, Clone)]
pub struct ExitButton;

fn spawn_exit_button() -> impl Scene {
    bsn! {
        VisibleElement
        Name::new("Exit button Scene")
        Button
        ExitButton
        Node {
            width: px(100),
            height: px(30),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            margin: UiRect::all(px(10)),
        }
        BorderColor::all(Color::WHITE)
        BackgroundColor(Color::BLACK)
        Children [(
            Name::new("Exit button text")
            Text::new("Exit")
            TextFont {
                font_size: FontSize::Px(13.0),
            }
            TextColor(Color::srgb(0.9, 0.9, 0.9))
        )]
    }
}

pub fn on_exit_button_click(
    mut commands: Commands,
    interaction_query: Single<&Interaction, (With<ExitButton>, Changed<Interaction>)>,
) {
    let interaction = interaction_query.into_inner();
    if *interaction == Interaction::Pressed {
        info!("Exit button click !");
        commands.write_message(AppExit::Success);
    }
}

fn spawn_main_menu_layout() -> impl Scene {
    bsn! {
        VisibleElement
        DespawnOnExit::<IsMainMenuShown>(IsMainMenuShown::ShowMenu)
        MainMenuComponent
        Name::new("Main Menu UI Layout")
        Node {
            width: percent(100),
            height: percent(100),
            padding: UiRect::all(px(25)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Column
        }
        Pickable::IGNORE
        Children [
           spawn_main_title(),
           spawn_save_button(),
           spawn_load_button(),
           spawn_exit_button(),
           spawn_toggle_escape_textbox()
        ]
    }
}

fn spawn_main_menu(mut commands: Commands) {
    info!("Spawning Main Menu…");
    commands.spawn_scene(spawn_main_menu_layout());
    info!("Done spawning Main Menu !");
}

pub struct MainMenuPlugin;
impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(IsMainMenuShown::ShowMenu), spawn_main_menu);
        app.add_systems(
            Update,
            (
                on_save_button_click,
                on_load_button_click,
                on_exit_button_click,
            )
                .run_if(in_state(IsMainMenuShown::ShowMenu)),
        );
    }
}
