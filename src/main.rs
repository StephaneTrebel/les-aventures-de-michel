use bevy::log::{Level, LogPlugin};
use bevy::winit::WinitSettings;
use bevy::{
    prelude::*,
    window::{PresentMode, WindowLevel, WindowResolution},
};
use bevy_dev_tools::picking_debug::{DebugPickingMode, DebugPickingPlugin};
use bevy_embedded_assets::{EmbeddedAssetPlugin, PluginMode};
use plugins::constants::{WINDOW_PHYSICAL_HEIGHT, WINDOW_PHYSICAL_WIDTH, WINDOW_SCALE_FACTOR};
use rand::RngExt;
use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::plugins::main_menu::IsMainMenuShown;
use crate::plugins::map::{MapResource, SeedResource};
use crate::plugins::units::UnitResource;
use crate::plugins::{
    AnimationPlugin, ButtonsPlugin, CameraPlugin, CustomFpsOverlayPlugin, FeedbackPlugin,
    KeyboardPlugin, MainMenuPlugin, MapPlugin, SelectionPlugin, SpritePlugin, TurnPlugin, UiPlugin,
    UnitPlugin,
};
use crate::state::AppState;

mod plugins;
mod state;

/// There we go !
fn main() {
    let mut app = App::new();

    // Embed assets in binary
    // NEED to be before AssetPlugin, and thus DefaultPlugins
    app.add_plugins(EmbeddedAssetPlugin {
        mode: PluginMode::ReplaceDefault,
    });

    // Bevy base plugins added with "all-in-one" DefaultPlugins plugin
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "SpriteSim".into(),
                    position: WindowPosition::Centered(MonitorSelection::Index(1)),
                    resolution: WindowResolution::new(
                        WINDOW_PHYSICAL_WIDTH,
                        WINDOW_PHYSICAL_HEIGHT,
                    )
                    .with_scale_factor_override(WINDOW_SCALE_FACTOR),
                    present_mode: PresentMode::AutoNoVsync,
                    window_level: WindowLevel::AlwaysOnTop,
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest())
            .set(LogPlugin {
                level: if cfg!(debug_assertions) {
                    Level::DEBUG
                } else {
                    Level::INFO
                },
                ..default()
            }),
    )
    .insert_resource(
        // Update as fast as possible (no downgrade when losing focus)
        WinitSettings::continuous(),
    );

    // Bevy third-party plugins
    app.add_plugins(DebugPickingPlugin)
        // Switch to show Debug overlay
        .insert_resource(DebugPickingMode::Disabled);

    // Our game plugins
    app.add_plugins((
        AnimationPlugin,
        ButtonsPlugin,
        CameraPlugin,
        #[cfg(debug_assertions)]
        CustomFpsOverlayPlugin,
        FeedbackPlugin,
        KeyboardPlugin,
        MainMenuPlugin,
        MapPlugin,
        SelectionPlugin,
        SpritePlugin,
        TurnPlugin,
        UiPlugin,
        UnitPlugin,
    ));

    // Game state machine (Menu, Map, etc.)
    app.init_state::<AppState>();

    // Seed generation
    app.insert_resource(SeedResource {
        seed: StdRng::from_rng(&mut rand::rng()).random_range(0..u64::MAX),
    });

    // Map generation
    app.insert_resource(MapResource { map: None });

    // Default unit generation
    app.insert_resource(UnitResource::default());

    app.add_sub_state::<IsMainMenuShown>();
    app.add_systems(OnEnter(AppState::Startup), startup_system);

    // Let's-a go !
    app.run();
}

fn startup_system(current_state: Res<State<AppState>>) {
    info!("Startup...");
    current_state.next();
    // TODO Do the same with AppState do this with only one call to a "set_next_state" mutable
    // method
    // main_menu_current_state: Res<State<IsMainMenuShown>>,
    // mut main_menu_next_state: ResMut<NextState<IsMainMenuShown>>,
}
