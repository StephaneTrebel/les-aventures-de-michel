use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    plugins::map::{Map, VisibleElement, draw_map, generator::generate_map},
    state::AppState,
};

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::MapGenerationStart), setup_map);
        app.add_systems(OnEnter(AppState::ReadyToDraw), draw_map);
    }
}

#[derive(Resource, Serialize, Deserialize, Clone)]
pub struct MapResource {
    pub map: Option<Map>,
    pub seed: u64,
}

fn setup_map(
    mut commands: Commands,
    mut map_resource: ResMut<MapResource>,
    mut next_state: ResMut<NextState<AppState>>,
    tile_component_query: Query<Entity, With<VisibleElement>>,
) {
    // Purge existing tiles, selector, etc.
    for entity in tile_component_query {
        commands.entity(entity).despawn();
    }

    // Regenerate Map
    map_resource.map = Some(generate_map(map_resource.seed));

    // Go to draw state
    next_state.set(AppState::ReadyToDraw);
}
