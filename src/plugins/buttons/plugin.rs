use bevy::{
    color::palettes::css::{RED, TEAL},
    input_focus::{FocusCause, InputFocus},
    prelude::*,
};
use std::time::Duration;

pub struct ButtonsPlugin;
impl Plugin for ButtonsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InputFocus>().add_systems(
            PreUpdate,
            (on_button_hover, on_button_click, elapse_button_clicked),
        );
    }
}

#[derive(Component, Default, Clone)]
pub struct ButtonHovered;

#[derive(Component, Default, Clone)]
pub struct ButtonClicked {
    timer: Timer,
}

/// Mark a button as hovered so that it can be checked for click afterwards
pub fn on_button_hover(
    mut commands: Commands,
    interaction_query: Query<(Entity, &Interaction), Changed<Interaction>>,
) {
    for (entity, interaction) in interaction_query {
        if *interaction == Interaction::Hovered {
            trace!("on_button_hover ACTIVATED");
            commands.entity(entity).insert(ButtonHovered);
        }
    }
}

/// Mark THE hovered button as clicked when applicable
pub fn on_button_click(
    mut commands: Commands,
    mut input_focus: ResMut<InputFocus>,
    interaction_query: Single<
        (
            Entity,
            &Interaction,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut Button,
        ),
        (With<ButtonHovered>, Changed<Interaction>),
    >,
) {
    let (entity, interaction, mut color, mut border_color, mut button) =
        interaction_query.into_inner();
    if *interaction == Interaction::Pressed {
        debug!("on_button_click ACTIVATED");
        input_focus.set(entity, FocusCause::Pressed);
        *color = TEAL.into();
        *border_color = BorderColor::all(RED);
        button.set_changed();
        commands.entity(entity).insert(ButtonClicked {
            timer: Timer::new(Duration::from_millis(200), TimerMode::Once),
        });
    }
}

/// After a while, the clicked button is reverted to the "non activated" state
pub fn elapse_button_clicked(
    mut commands: Commands,
    button_clicked_query: Single<(
        Entity,
        &mut BackgroundColor,
        &mut BorderColor,
        &mut Button,
        &mut ButtonClicked,
    )>,
    time: Res<Time>,
) {
    let (entity, mut color, mut border_color, mut button, mut button_clicked) =
        button_clicked_query.into_inner();
    if button_clicked.timer.tick(time.delta()).is_finished() {
        debug!("Finished waiting for button effect to last");
        *color = Color::BLACK.into();
        *border_color = BorderColor::all(Color::WHITE);
        button.set_changed();
        commands.entity(entity).remove::<ButtonClicked>();
    }
}
