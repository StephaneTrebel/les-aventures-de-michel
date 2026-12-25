use bevy::{prelude::*, render::render_resource::AsBindGroup};

// Shader path (under `assets` directory)
const DISSOLVE_ASSET_SHADER_PATH: &str = "shaders/dissolve.wesl";
// Shader duration in seconds
const SHADER_DURATION: f32 = 2.0;

#[derive(AsBindGroup, Asset, Reflect, Clone)]
pub struct DissolveMaterial {
    // Start at 20 to not collide with the sprite's bindings
    #[uniform(20)]
    burn_edge_color: LinearRgba,
    #[uniform(20)]
    amount: f32,
    #[uniform(20)]
    burn_edge: f32,
}

impl DissolveMaterial {
    pub fn new(amount: f32) -> Self {
        Self {
            burn_edge_color: LinearRgba::rgb(1.0, 0.66, 0.0),
            amount,
            burn_edge: 0.05,
        }
    }
}

impl MaterialExtension2d for DissolveMaterial {
    fn fragment_shader() -> Option<bevy::shader::ShaderRef> {
        Some(DISSOLVE_ASSET_SHADER_PATH.into())
    }
}

// When applied to an entity, trigger the dissolve state machine
#[derive(Component)]
pub struct TriggerDissolve;

#[derive(Component, FromTemplate, Clone, Copy)]
pub enum DissolveState {
    #[default]
    Visible,
    Dissolving {
        progress: f32,
    },
    Hidden,
}

// TODO SpriteMaterial<DissolveMaterial>(asset_value(DissolveMaterial::new(0.0))) ->
// ON A SPRITE TODO

pub fn add_dissolve_shader(app: &mut App) {
    app.add_plugins(SpriteMaterialPlugin::<DissolveMaterial>::default());
    app.add_systems(
        Update,
        (trigger_dissolve_shader, update_dissolve_shader).chain(),
    );
}

pub fn trigger_dissolve_shader(
    mut commands: Commands,
    to_dissolve: Query<(Entity, &DissolveState), With<TriggerDissolve>>,
) {
    for (entity, state) in to_dissolve {
        if let DissolveState::Visible = *state {
            commands
                .entity(entity)
                .insert(DissolveState::Dissolving { progress: 0.0 });
        }
        commands.entity(entity).remove::<TriggerDissolve>();
    }
}

pub fn update_dissolve_shader(
    mut commands: Commands,
    dissolving: Query<(Entity, &SpriteMaterial<DissolveMaterial>, &DissolveState)>,
    time: Res<Time>,
    mut dissolve_material_asset_list: ResMut<Assets<DissolveMaterial>>,
) {
    for (entity, sprite_material, dissolving_state) in dissolving {
        match *dissolving_state {
            DissolveState::Dissolving { mut progress } => {
                progress += time.delta_secs() / SHADER_DURATION;

                let new = if progress >= 1.0 {
                    progress = 1.0;
                    DissolveState::Hidden
                } else {
                    DissolveState::Dissolving { progress }
                };
                commands.entity(entity).insert(new);

                if let Some(mut material) = dissolve_material_asset_list.get_mut(&sprite_material.0)
                {
                    material.amount = progress;
                }
            }
            DissolveState::Hidden => {
                commands.entity(entity).despawn();
            }
            DissolveState::Visible => { /* entity is visible, nothing to do, ignore */ }
        }
    }
}
