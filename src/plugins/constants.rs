use bevy::ecs::resource::Resource;
use serde::{Deserialize, Serialize};

pub(crate) const WINDOW_PHYSICAL_WIDTH: u32 = 1280; // In pixels
pub(crate) const WINDOW_PHYSICAL_HEIGHT: u32 = 1280; // In pixels
pub(crate) const WINDOW_SCALE_FACTOR: f32 = 2.; // How much tiles are streched out in the beginning

pub(crate) const SPRITE_DISPLAY_SIZE: u16 = 16; // Size of a sprite side length, in pixels when drawn

// Map dimension (in tiles)
pub(crate) const MAP_HEIGHT: u16 = 200;
pub(crate) const MAP_WIDTH: u16 = 200;

// Zoomies
pub(crate) const MIN_SCALE: f32 = 0.5;
pub(crate) const MAX_SCALE: f32 = 2.5;

// Animations
pub(crate) const SPEED_CONSTANT: f32 = 0.005;

#[derive(Resource, Serialize, Deserialize)]
pub(crate) struct GameStateResource {
    pub(crate) turn_count: u32,
}

pub(crate) const GAME_NAME: &str = "les-aventures-de-michel";
pub(crate) const SAVE_FILE_NAME: &str = "save.ron";
