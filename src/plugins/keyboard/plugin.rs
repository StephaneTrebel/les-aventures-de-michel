use bevy::{input::common_conditions::input_just_pressed, prelude::*};

use crate::{
    plugins::{
        TriggerDissolve,
        feedback::FeedbackTextMessage,
        main_menu::IsMainMenuShown,
        map::VisibleElement,
        sprites::{SpriteAtlas, SpriteType},
        units::Unit,
    },
    state::AppState,
};

#[derive(Component)]
pub struct Village;

pub struct KeyboardPlugin;
impl Plugin for KeyboardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PreUpdate,
            show_main_menu.run_if(input_just_pressed(KeyCode::Escape)),
        );
        app.add_systems(PreUpdate, build_village.run_if(in_state(AppState::InGame)));
        app.add_systems(OnEnter(AppState::DrawNonMapTiles), draw_village);
    }
}

pub fn draw_village(mut commands: Commands, atlas: Res<SpriteAtlas>) {
    info!("Drawing village sprite");
    commands.spawn((
        VisibleElement,
        Name::new("Village"),
        atlas.sprite(SpriteType::Village, 0, None),
        Transform::from_xyz(0., 0., 0.0),
        Visibility::Hidden,
        Pickable::IGNORE,
        Village,
    ));
}

fn show_main_menu(
    main_menu_current_state: Res<State<IsMainMenuShown>>,
    mut main_menu_next_state: ResMut<NextState<IsMainMenuShown>>,
) {
    // Toggling Main Menu
    main_menu_next_state.set(main_menu_current_state.next());
}

fn build_village(
    mut commands: Commands,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    unit_list: Query<(Entity, &Transform), (With<Unit>, Without<Village>)>,
    mut village: Single<(&mut Visibility, &mut Transform), With<Village>>,
    mut feedback_text_message_writer: MessageWriter<FeedbackTextMessage>,
) {
    // B for "build village"
    // if keyboard_input.just_pressed(KeyCode::KeyQ) {
    for key_code in keyboard_input.get_just_pressed() {
        trace!("Key pressed: {key_code:?}");
        if key_code == &KeyCode::KeyQ {
            for (entity, transform) in unit_list {
                commands.entity(entity).insert(TriggerDissolve);

                // build village !
                debug!("Building village...");
                *village.0 = Visibility::Visible;
                village.1.translation = Vec3 {
                    x: transform.translation.x,
                    y: transform.translation.y,
                    z: 20.,
                };

                // Show "you win" Button
                feedback_text_message_writer.write(FeedbackTextMessage {
                    text: Some("YOU WIN !".into()),
                });
            }
        } else { /* TODO ignore for now, turn into `match` when two key codes handled */
        }
    }
}
