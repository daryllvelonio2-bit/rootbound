//! Third-person orbit state for the camera.
//!
//! Deliberately free of rendering types: the same rig drives player movement
//! (camera-relative WASD) and the camera transform, so it is unit-testable in
//! the headless test app.

use bevy::ecs::prelude::Resource;
use bevy::math::Vec3;

/// Orbit state of the third-person camera.
///
/// `yaw` spins around the world Y axis, `pitch` tilts up/down, and `distance`
/// is how far the camera sits behind the focus point.
#[derive(Resource, Debug, Clone, Copy)]
pub struct CameraRig {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl Default for CameraRig {
    fn default() -> Self {
        // Slightly above horizontal, pulled back enough to see the player and
        // the tree without the camera clipping into them.
        Self {
            yaw: 0.0,
            pitch: 0.30,
            distance: 7.0,
        }
    }
}

impl CameraRig {
    /// Pitch is clamped rather than wrapped so the camera can never flip over
    /// the pole or end up underground under the terrain.
    pub const MIN_PITCH: f32 = -0.15;
    pub const MAX_PITCH: f32 = 1.25;
    pub const MIN_DISTANCE: f32 = 2.5;
    pub const MAX_DISTANCE: f32 = 16.0;

    /// Unit vector from the focus point *towards* the camera.
    pub fn offset_dir(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(sy * cp, sp, cy * cp)
    }

    /// World-space "away from the camera", flattened onto the ground plane.
    /// This is what `W` moves along in a third-person game.
    pub fn forward(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        Vec3::new(-sy, 0.0, -cy)
    }

    /// World-space right, flattened onto the ground plane. `D` moves along it.
    pub fn right(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        Vec3::new(cy, 0.0, -sy)
    }

    /// Applies a mouse delta (radians) and re-clamps pitch.
    pub fn look(&mut self, delta_yaw: f32, delta_pitch: f32) {
        self.yaw -= delta_yaw;
        // Wrap yaw to keep the float small over long play sessions.
        self.yaw = self.yaw.rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + delta_pitch).clamp(Self::MIN_PITCH, Self::MAX_PITCH);
    }

    /// Applies a scroll-wheel delta and re-clamps distance.
    pub fn zoom(&mut self, delta: f32) {
        self.distance = (self.distance + delta).clamp(Self::MIN_DISTANCE, Self::MAX_DISTANCE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Movement basis must be orthonormal, or diagonal input would move faster
    /// than axial input and the camera would drift relative to the player.
    #[test]
    fn movement_basis_is_orthonormal() {
        for yaw in [0.0_f32, 0.7, 1.9, 3.3, 5.5] {
            let rig = CameraRig {
                yaw,
                ..Default::default()
            };
            let (f, r) = (rig.forward(), rig.right());

            assert!(
                (f.length() - 1.0).abs() < 1e-5,
                "forward must be unit length"
            );
            assert!((r.length() - 1.0).abs() < 1e-5, "right must be unit length");
            assert!(
                f.dot(r).abs() < 1e-5,
                "forward and right must be perpendicular"
            );
            assert!(f.y.abs() < 1e-6 && r.y.abs() < 1e-6, "both must be flat");
        }
    }

    /// `W` must move the player away from the camera, never towards it.
    #[test]
    fn forward_points_away_from_camera() {
        let rig = CameraRig {
            yaw: 0.9,
            pitch: 0.3,
            distance: 7.0,
        };
        let to_camera = rig.offset_dir();
        assert!(
            rig.forward().dot(to_camera) < 0.0,
            "forward must oppose the camera offset direction"
        );
    }

    /// Pitch clamping keeps the camera above ground and below the pole.
    #[test]
    fn look_clamps_pitch_and_keeps_distance_in_range() {
        let mut rig = CameraRig::default();

        rig.look(0.0, 100.0);
        assert!((rig.pitch - CameraRig::MAX_PITCH).abs() < 1e-6);

        rig.look(0.0, -100.0);
        assert!((rig.pitch - CameraRig::MIN_PITCH).abs() < 1e-6);

        rig.zoom(1000.0);
        assert!((rig.distance - CameraRig::MAX_DISTANCE).abs() < 1e-6);

        rig.zoom(-1000.0);
        assert!((rig.distance - CameraRig::MIN_DISTANCE).abs() < 1e-6);
    }
}
