use bevy::prelude::*;

use crate::{
    plugins::{map::VisibleElement, turn::TurnResource, units::Unit},
    state::AppState,
};

#[derive(Component, Default, Clone)]
pub struct TurnCountText;

fn spawn_turn_counter() -> impl Scene {
    // Spawn turn counter
    bsn! {
        VisibleElement
        Name::new("Turn counter Scene")
        Node {
            width: px(100),
            height: px(30),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(2)),
            margin: UiRect::all(px(10)),
        }
        BorderColor::all(Color::WHITE)
        BackgroundColor(Color::BLACK)
        Children [(
            Name::new("Turn counter Text")
            Text::new("Turn: 0".to_string())
            TurnCountText
            TextFont {
                font_size: FontSize::Px(13.0),
            }
            TextColor(Color::srgb(0.9, 0.9, 0.9))
        )]
    }
}

#[derive(Component, Default, Clone)]
pub struct EndTurnButton;

fn spawn_end_turn_button() -> impl Scene {
    // Spawn turn counter
    bsn! {
        VisibleElement
        Name::new("End turn button Scene")
        Button
        EndTurnButton
        Pickable::default()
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
            Name::new("End turn button text")
            Text::new("End Turn")
            TextFont {
                font_size: FontSize::Px(13.0),
            }
            TextColor(Color::srgb(0.9, 0.9, 0.9))
        )]
    }
}

fn spawn_ui_layout() -> impl Scene {
    bsn! {
        VisibleElement
        Name::new("UI Layout")
        Node {
            width: percent(100),
            height: percent(100),
            padding: UiRect::all(px(25)),
            align_items: AlignItems::End,
            justify_content: JustifyContent::End
        }
        Pickable::IGNORE
        Children [
           spawn_turn_counter(),
           spawn_end_turn_button()
        ]
    }
}

pub fn draw_ui(mut commands: Commands, mut next_state: ResMut<NextState<AppState>>) {
    debug!("Drawing Map UI…");
    commands.spawn_scene(spawn_ui_layout());
    debug!("Done drawing Map UI !");
    // Go to next state
    next_state.set(AppState::DrawNonMapTiles);
}

pub fn on_end_turn_button_click(
    mut turn_resource: ResMut<TurnResource>,
    interaction_query: Single<&Interaction, (With<EndTurnButton>, Changed<Interaction>)>,
    units_query: Query<&mut Unit>,
) {
    let interaction = interaction_query.into_inner();
    if *interaction == Interaction::Pressed {
        // Increment count turn
        turn_resource.turn_count += 1;
        debug!("TURN COUNT {}", turn_resource.turn_count);

        // Replenish MovementPoints for all units
        for mut unit in units_query {
            unit.movement_points = unit.movement_speed;
        }
    }
}

pub fn synchronize_turn_counter_with_resource(
    turn_resource: Res<TurnResource>,
    mut turn_count_text_query: Single<&mut Text, With<TurnCountText>>,
) {
    // Update turn count UI element
    **turn_count_text_query = format!("Turn: {}", turn_resource.turn_count).into();
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::DrawUI), draw_ui)
            .add_systems(
                PreUpdate,
                (
                    on_end_turn_button_click,
                    synchronize_turn_counter_with_resource,
                ),
            );
    }
}
