use bevy::prelude::*;

use crate::plugins::shaders::dissolve::add_dissolve_shader;

pub struct ShadersPlugin;

impl Plugin for ShadersPlugin {
    fn build(&self, app: &mut App) {
        add_dissolve_shader(app);
    }
}
