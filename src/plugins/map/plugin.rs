use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    plugins::map::{Map, VisibleElement, draw_map, generator::generate_map},
    state::AppState,
};

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::GenerateMap), setup_map);
        app.add_systems(OnEnter(AppState::DrawMap), draw_map);
    }
}

#[derive(Resource, Serialize, Deserialize, Clone)]
pub struct MapResource {
    pub map: Option<Map>,
}

#[derive(Resource, Serialize, Deserialize, Clone)]
pub struct SeedResource {
    pub seed: u64,
}

fn setup_map(
    mut commands: Commands,
    mut map_resource: ResMut<MapResource>,
    seed_resource: Res<SeedResource>,
    current_state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
    tile_component_query: Query<Entity, With<VisibleElement>>,
) {
    // Purge existing tiles, selector, etc.
    for entity in tile_component_query {
        commands.entity(entity).despawn();
    }

    // Regenerate Map
    map_resource.map = Some(generate_map(seed_resource.into_inner().seed));

    next_state.set(current_state.next());
}
