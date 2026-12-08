//! The world scene: ground, props, the oak, and the player avatar.
//!
//! No external asset files: every texture is synthesised at startup by
//! [`crate::texture`], and the tree geometry by [`crate::tree`]. Lighting and
//! render quality live in [`crate::camera`].

use bevy::app::{Plugin, Startup};
use bevy::asset::{Assets, Handle};
use bevy::ecs::prelude::{Commands, ResMut};
use bevy::image::Image;
use bevy::math::Affine2;
use bevy::mesh::Mesh3d;
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::prelude::{Capsule3d, Color, Cuboid, Plane3d, Transform, Vec2, Vec3};
use bevy::render::mesh::Mesh;

use crate::player::{MoveIntent, PLAYER_SPEED, Player, Speed};
use crate::texture;
use crate::tree;

/// World is 240 m across: big enough that the fog hides the edge.
const GROUND_SIZE: f32 = 240.0;
/// Ground detail tiles per metre of plane, so soil reads at walking scale.
const GROUND_TILE: f32 = 30.0;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, setup_scene);
    }
}

/// Builds the shared materials once and hands out clones.
struct Materials {
    bark: Handle<StandardMaterial>,
    foliage: Handle<StandardMaterial>,
    ground: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    player: Handle<StandardMaterial>,
}

fn build_materials(
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> Materials {
    let bark_albedo = images.add(texture::bark_albedo());
    let bark_normal = images.add(texture::bark_normal());
    let ground_albedo = images.add(texture::ground_albedo());
    let foliage_albedo = images.add(texture::foliage_albedo());

    Materials {
        // Bark: rough, dielectric, with a normal map so ridges catch the sun.
        bark: materials.add(StandardMaterial {
            base_color_texture: Some(bark_albedo),
            normal_map_texture: Some(bark_normal),
            perceptual_roughness: 0.93,
            metallic: 0.0,
            // Double-sided so no winding mistake can make a branch vanish.
            double_sided: true,
            ..Default::default()
        }),
        // Foliage: rough and slightly lighter, with colour variation doing the
        // work that alpha cards would do far more expensively.
        foliage: materials.add(StandardMaterial {
            base_color_texture: Some(foliage_albedo),
            perceptual_roughness: 0.88,
            metallic: 0.0,
            double_sided: true,
            ..Default::default()
        }),
        ground: materials.add(StandardMaterial {
            base_color_texture: Some(ground_albedo),
            // Tile the soil texture so it reads at human scale.
            uv_transform: Affine2::from_scale(Vec2::splat(GROUND_TILE)),
            perceptual_roughness: 1.0,
            metallic: 0.0,
            ..Default::default()
        }),
        stone: materials.add(StandardMaterial {
            base_color: Color::srgb(0.38, 0.37, 0.35),
            perceptual_roughness: 0.85,
            metallic: 0.0,
            ..Default::default()
        }),
        player: materials.add(StandardMaterial {
            base_color: Color::srgb(0.62, 0.28, 0.22),
            perceptual_roughness: 0.65,
            metallic: 0.0,
            ..Default::default()
        }),
    }
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mats = build_materials(&mut materials, &mut images);

    // Ground plane, centred on the origin.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(GROUND_SIZE * 0.5)))),
        MeshMaterial3d(mats.ground.clone()),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // The hero oak, slightly off-axis so it is not dead centre.
    tree::spawn_tree(
        &mut commands,
        &mut meshes,
        mats.bark.clone(),
        mats.foliage.clone(),
        Vec3::new(3.2, 0.0, -2.4),
        7,
    );

    // A couple of stones for scale reference and shadow interest.
    for (translation, size, rotation) in [
        (
            Vec3::new(-2.6, 0.18, 1.8),
            Vec3::new(0.9, 0.36, 0.7),
            0.4_f32,
        ),
        (
            Vec3::new(1.4, 0.13, 2.6),
            Vec3::new(0.6, 0.26, 0.5),
            1.1_f32,
        ),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(mats.stone.clone()),
            Transform::from_translation(translation)
                .with_rotation(bevy::math::Quat::from_rotation_y(rotation)),
        ));
    }

    // Player avatar: a capsule sized to human proportions (1.8 m tall).
    commands.spawn((
        Player,
        MoveIntent::default(),
        Speed(PLAYER_SPEED),
        Mesh3d(meshes.add(Capsule3d::new(0.35, 1.0))),
        MeshMaterial3d(mats.player.clone()),
        Transform::from_xyz(0.0, 0.85, 0.0),
    ));
}
