use bevy::{
    color::palettes::css::{RED, TEAL},
    input_focus::{FocusCause, InputFocus},
    prelude::*,
};
use std::time::Duration;

use crate::state::AppState;

#[derive(Message)]
pub struct FeedbackTextMessage {
    pub text: Option<String>,
}

pub struct ButtonsPlugin;
impl Plugin for ButtonsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InputFocus>()
            .add_message::<FeedbackTextMessage>()
            .add_systems(
                PreUpdate,
                change_feedback_text.run_if(on_message::<FeedbackTextMessage>),
            )
            .add_systems(OnEnter(AppState::ReadyToDraw), spawn_feedback_text)
            // .add_systems(
            // TODO Use FeedbackText to directly set Winning Message
            // OnEnter(AppState::WinConditionAchieved),
            // change_feedback_text_to_winning_message,
            // )
            .add_systems(
                PreUpdate,
                (
                    on_button_hover,
                    on_button_click,
                    elapse_button_clicked,
                    elapse_feedback_text,
                    change_feedback_text,
                ),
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

#[derive(Component, Default, Clone)]
pub struct FeedbackNode;

#[derive(Component, Default, Clone)]
pub struct FeedbackTextNode;

#[derive(Component, Default, Clone)]
pub struct FeedbackShown {
    timer: Timer,
}

fn spawn_feedback_text(mut commands: Commands, assets: Res<AssetServer>) {
    debug!("Spawn feedback text");
    commands.spawn((
        FeedbackNode,
        // Hidden by default, will be shown when needed
        Visibility::Hidden,
        Name::new("Feedback text super-node"),
        Node {
            width: percent(100),
            height: percent(100),
            top: percent(-15),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Name::new("Feedback text node"),
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(2)),
                ..default()
            },
            BorderColor::all(Color::WHITE),
            BackgroundColor(Color::BLACK),
            children![(
                FeedbackTextNode,
                Text::new("I am a default TEXT"),
                Node {
                    margin: UiRect {
                        left: px(30),
                        right: px(30),
                        top: px(10),
                        bottom: px(10)
                    },
                    ..default()
                },
                TextFont {
                    font: assets.load("fonts/FiraSans-Bold.ttf").into(),
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.9)),
                TextShadow::default()
            )]
        )],
    ));
}

pub fn change_feedback_text(
    mut messages: MessageReader<FeedbackTextMessage>,
    mut commands: Commands,
    mut feedback_query: Query<
        (Entity, &mut Visibility),
        (With<FeedbackNode>, Without<FeedbackShown>),
    >,
    mut feedback_text_query: Query<&mut Text, With<FeedbackTextNode>>,
) {
    for message in messages.read() {
        if let Some(text) = &message.text {
            trace!("Show feedback");
            if let Ok((entity, mut visibility)) = feedback_query.single_mut()
                && let Ok(mut feedback_text_node) = feedback_text_query.single_mut()
            {
                *visibility = Visibility::Visible;
                (**feedback_text_node).clone_from(text);
                debug!("Showing Feedback");
                commands.entity(entity).insert(FeedbackShown {
                    timer: Timer::new(Duration::from_millis(500), TimerMode::Once),
                });
            }
        }
    }
}

/// After a while, the Feedback UI is reverted to the "hidden" visibility
pub fn elapse_feedback_text(
    mut commands: Commands,
    mut feedback_query: Query<(Entity, &mut Visibility, &mut FeedbackShown)>,
    time: Res<Time>,
) {
    if let Ok((entity, mut visibility, mut feedback_shown_component)) = feedback_query.single_mut()
        && feedback_shown_component
            .timer
            .tick(time.delta())
            .is_finished()
    {
        debug!("Finished waiting for show effect to last");
        *visibility = Visibility::Hidden;
        commands.entity(entity).remove::<FeedbackShown>();
    }
}
