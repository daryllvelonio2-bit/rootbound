//! Windowed scene: lit 3D view with no external asset files.
//!
//! Realism comes from lighting, material response and fog — not from
//! geometry count. The ground plane and four primitive props are cheap
//! meshes; the directional light (shadows), explicit ambient fill and
//! distance fog do the visual work.

use bevy::camera::{PerspectiveProjection, Projection};
use bevy::light::{DirectionalLight, DirectionalLightShadowMap, GlobalAmbientLight};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;

use crate::player::{MoveIntent, PLAYER_SPEED, Player, Speed};

pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_scene);
    }
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Muted slate clear/sky colour so the "sky" is never black.
    commands.insert_resource(ClearColor(Color::srgb(0.22, 0.25, 0.29)));
    // Small shadow map: this is a small world, 2048 is plenty and keeps the
    // integrated GPU happy.
    commands.insert_resource(DirectionalLightShadowMap { size: 2048 });
    // Explicit ambient fill: without it unlit sides would be black. This is a
    // global resource (not a per-entity component), so the whole scene is lit
    // by it regardless of what is spawned.
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.50, 0.52, 0.55),
        brightness: 40.0,
        affects_lightmapped_meshes: false,
    });

    let ground = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.20, 0.17),
        perceptual_roughness: 1.0, // matte earth, no specular highlight
        ..default()
    });

    // Large ground plane: PBR material, procedural base colour, high roughness.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(60.0)))),
        MeshMaterial3d(ground.clone()),
        Transform::default(),
    ));

    // Placeholder props (cubes/cylinders): simple geometry so that light and
    // shadow are actually visible on something.
    let prop = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.48, 0.40),
        perceptual_roughness: 0.85,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::from_length(2.0))),
        MeshMaterial3d(prop.clone()),
        Transform::from_xyz(-4.0, 1.0, -2.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::from_length(1.5))),
        MeshMaterial3d(prop.clone()),
        Transform::from_xyz(3.0, 0.75, 4.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.7, 1.5))),
        MeshMaterial3d(prop.clone()),
        Transform::from_xyz(-2.0, 0.75, 6.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(1.2, 1.2))),
        MeshMaterial3d(prop),
        Transform::from_xyz(5.0, 0.6, -5.0),
    ));

    // Camera: top-down-ish (looking down at ~60 degrees from horizontal),
    // sane projection scale for a small world.
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 45.0_f32.to_radians(),
            ..default()
        }),
        Transform::from_xyz(0.0, 9.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
        // Simple distance fog (no extra features): clear colour at the horizon.
        DistanceFog {
            color: Color::srgba(0.22, 0.25, 0.29, 1.0),
            falloff: FogFalloff::Linear {
                start: 4.0,
                end: 48.0,
            },
            ..default()
        },
    ));

    // Sun-like directional light casting shadows (shines along local -Z).
    commands.spawn((
        DirectionalLight {
            illuminance: 10_000.0, // full daylight
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(0.0, 14.0, 0.0).looking_at(Vec3::new(-1.0, -1.0, -0.5), Vec3::Y),
    ));

    // Player avatar: visible procedural capsule with a distinct material, placed
    // so the bottom of the capsule sits on the ground plane (y=0). Capsule
    // radius 0.5, cylinder length 1.0 → total height 2.0, centre at y=1.0.
    let player_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.90, 0.30, 0.25), // distinct terracotta
        perceptual_roughness: 0.6,
        ..default()
    });
    let player_mesh = meshes.add(Capsule3d::new(0.5, 1.0));
    commands.spawn((
        Player,
        MoveIntent::default(),
        Speed(PLAYER_SPEED),
        Mesh3d(player_mesh),
        MeshMaterial3d(player_mat),
        Transform::from_xyz(0.0, 1.0, 0.0),
    ));
}
