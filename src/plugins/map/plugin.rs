use bevy::{
    app::{App, Plugin},
    ecs::{resource::Resource, system::ResMut},
    state::state::{NextState, OnEnter},
};
use serde::{Deserialize, Serialize};

use crate::{
    plugins::map::{Map, draw_map, generator::generate_map},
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

fn setup_map(mut map_resource: ResMut<MapResource>, mut next_state: ResMut<NextState<AppState>>) {
    map_resource.map = Some(generate_map(map_resource.seed));

    next_state.set(AppState::ReadyToDraw);
}
