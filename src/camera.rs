//! Third-person camera: photoreal-leaning render settings plus the follow rig.
//!
//! Look-preset rationale for an integrated Intel UHD (CometLake GT2) at
//! 720p, where the target is a smooth 20-30 fps:
//!
//! * `Hdr` + `Tonemapping::TonyMcMapface` - filmic highlight rolloff; the
//!   single biggest "not a toy renderer" improvement per unit of cost.
//! * `Smaa` instead of MSAA - MSAA resolve is fill-rate heavy on a shared-memory
//!   iGPU; SMAA is a cheap post pass and keeps edges clean at 720p.
//! * `Bloom` at a low intensity - subtle sun glint and sky glow only; high
//!   intensity reads as a video-game filter, not as reality.
//! * `ScreenSpaceAmbientOcclusion` at Low - contact darkening where the trunk
//!   meets the ground is what makes objects look *placed* rather than pasted.
//! * One 2048 shadow map instead of cascades - a short view distance does not
//!   need cascades, and each cascade is another render pass.
//! * Deliberately NOT enabled: TAA (needs motion vectors and would ghost at
//!   these framerates), SSR, depth of field, ray tracing.

use bevy::anti_alias::smaa::{Smaa, SmaaPreset};
use bevy::app::{App, Plugin, Startup, Update};
use bevy::camera::{Camera3d, Hdr, PerspectiveProjection, Projection};
use bevy::ecs::prelude::{Commands, Query, Res, ResMut, With, Without};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::input::ButtonInput;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseButton};
use bevy::light::DirectionalLightShadowMap;
use bevy::pbr::{
    DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel,
};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::{Color, DirectionalLight, GlobalAmbientLight, Transform, Vec2, Vec3};
use bevy::render::view::{Msaa, Tonemapping};

use crate::player::Player;
use crate::rig::CameraRig;

/// Radians of orbit per pixel of mouse movement.
const LOOK_SENSITIVITY: f32 = 0.0028;
/// Metres of zoom per scroll-wheel notch.
const ZOOM_SENSITIVITY: f32 = 0.7;
/// The camera aims at chest height rather than the feet.
const FOCUS_HEIGHT: f32 = 1.2;

pub struct ThirdPersonCameraPlugin;

impl Plugin for ThirdPersonCameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraRig>()
            .add_systems(Startup, spawn_lighting_and_camera)
            // Input first, then the follow: within one frame the camera must
            // be placed using the rig state the user just changed.
            .add_systems(Update, (orbit_camera, follow_player).chain());
    }
}

fn spawn_lighting_and_camera(mut commands: Commands) {
    // Sky colour, matched to the fog so the horizon is seamless.
    let sky = Color::srgb(0.55, 0.66, 0.80);

    commands.insert_resource(bevy::camera::ClearColor(sky));
    commands.insert_resource(DirectionalLightShadowMap { size: 2048 });
    commands.insert_resource(GlobalAmbientLight {
        // Sky-blue fill: without it, shadowed bark reads as flat black.
        color: Color::srgb(0.52, 0.58, 0.68),
        brightness: 55.0,
        affects_lightmapped_meshes: false,
    });

    // Early-morning sun: slightly warm, low enough to cast long shadows.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.96, 0.89),
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..Default::default()
        },
        Transform::from_xyz(-18.0, 22.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Camera3d::default(),
        Hdr,
        Tonemapping::TonyMcMapface,
        // MSAA off: SMAA below does the anti-aliasing far more cheaply here.
        Msaa::Off,
        Smaa {
            preset: SmaaPreset::High,
        },
        Bloom {
            intensity: 0.10,
            ..Default::default()
        },
        ScreenSpaceAmbientOcclusion {
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Low,
            radius: 0.65,
            constant_object_thickness: 0.25,
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 60.0_f32.to_radians(),
            ..Default::default()
        }),
        Transform::from_xyz(0.0, 4.0, 8.0).looking_at(Vec3::Y, Vec3::Y),
        DistanceFog {
            color: sky,
            falloff: FogFalloff::Linear {
                start: 18.0,
                end: 95.0,
            },
            ..Default::default()
        },
    ));
}

/// Right-drag orbits, wheel zooms. No cursor grab: nothing can trap the
/// pointer, which matters when the game is one window among many.
fn orbit_camera(
    mut rig: ResMut<CameraRig>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    buttons: Res<ButtonInput<MouseButton>>,
) {
    if buttons.pressed(MouseButton::Right) {
        let delta: Vec2 = motion.delta;
        if delta != Vec2::ZERO {
            rig.look(delta.x * LOOK_SENSITIVITY, -delta.y * LOOK_SENSITIVITY);
        }
    }

    if scroll.delta.y != 0.0 {
        rig.zoom(-scroll.delta.y * ZOOM_SENSITIVITY);
    }
}

/// Places the camera on the rig's orbit around the player.
fn follow_player(
    rig: Res<CameraRig>,
    player: Query<&Transform, (With<Player>, Without<Camera3d>)>,
    mut camera: Query<&mut Transform, With<Camera3d>>,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };
    let Ok(mut camera_transform) = camera.single_mut() else {
        return;
    };

    let focus = player_transform.translation + Vec3::Y * FOCUS_HEIGHT;
    let position = focus + rig.offset_dir() * rig.distance;

    *camera_transform = Transform::from_translation(position).looking_at(focus, Vec3::Y);
}
