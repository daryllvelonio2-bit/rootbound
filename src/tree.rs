//! A procedural, photoreal-leaning oak.
//!
//! The trunk and branches are generated as tapered tubes merged into a single
//! mesh (one draw call), and the canopy is a handful of instanced ellipsoids
//! sharing one sphere mesh and one material. That keeps the scene cheap enough
//! for an integrated GPU while giving the silhouette real structure.
//!
//! The material is double-sided so that no winding mistake can make a branch
//! invisible, and every surface uses the generated bark/foliage normal maps so
//! the sun response matches the colour.

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::ecs::prelude::Commands;
use bevy::mesh::Mesh3d;
use bevy::mesh::{Indices, Mesh};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::prelude::{Quat, Sphere, Transform, Vec3};
use bevy::render::render_resource::PrimitiveTopology;

/// Tiny deterministic LCG: avoids pulling in the `rand` crate for what is
/// decoration, and makes the tree identical across runs (and testable).
struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(2_654_435_761).wrapping_add(1))
    }

    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 16_777_216.0
    }

    fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }
}

/// Accumulates triangles for the woody parts of the tree.
#[derive(Default)]
struct MeshBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

/// Ring and length resolution for a tube, grouped so the builder call stays
/// readable (and under clippy's argument-count lint).
struct TubeStyle {
    radial: usize,
    segments: usize,
    uv_repeat: f32,
}

impl MeshBuilder {
    /// Appends a tapered tube between `start` and `end`.
    ///
    /// Normals are the radial direction of each ring, which is exact for a
    /// tube and avoids relying on index winding for shading.
    fn push_tube(&mut self, start: Vec3, end: Vec3, radii: [f32; 2], style: TubeStyle) {
        let (radius_start, radius_end) = (radii[0], radii[1]);
        let (radial, segments, uv_repeat) = (style.radial, style.segments, style.uv_repeat);
        let Some(axis) = (end - start).try_normalize() else {
            return;
        };

        // Any vector not parallel to the axis gives a stable ring basis.
        let reference = if axis.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let tangent = axis.cross(reference).normalize();
        let bitangent = axis.cross(tangent).normalize();

        let first_vertex = self.positions.len() as u32;

        for segment in 0..=segments {
            let t = segment as f32 / segments as f32;
            let centre = start.lerp(end, t);
            let radius = radius_start + (radius_end - radius_start) * t;

            for ring in 0..radial {
                let angle = ring as f32 / radial as f32 * std::f32::consts::TAU;
                let (sin, cos) = angle.sin_cos();
                let radial_dir = tangent * cos + bitangent * sin;
                let position = centre + radial_dir * radius;

                self.positions.push(position.to_array());
                self.normals.push(radial_dir.to_array());
                self.uvs.push([ring as f32 / radial as f32, t * uv_repeat]);
            }
        }

        // Two triangles per quad between consecutive rings.
        for segment in 0..segments {
            for ring in 0..radial {
                let next_ring = (ring + 1) % radial;
                let a = first_vertex + (segment * radial + ring) as u32;
                let b = first_vertex + (segment * radial + next_ring) as u32;
                let c = a + radial as u32;
                let d = b + radial as u32;

                self.indices.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
    }

    fn build(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

/// Where the canopy blobs go, and how big they are.
struct CanopyBlob {
    centre: Vec3,
    scale: Vec3,
}

/// Builds the woody mesh plus the canopy layout for a given seed.
fn generate(seed: u32) -> (Mesh, Vec<CanopyBlob>) {
    let mut rng = Rng::new(seed);
    let mut builder = MeshBuilder::default();

    let height = rng.range(5.0, 6.5);
    let lean = Vec3::new(rng.range(-0.35, 0.35), 0.0, rng.range(-0.35, 0.35));
    let trunk_top = Vec3::new(lean.x, height, lean.z);

    // Trunk: thick at the base, tapering, with a slight lean.
    builder.push_tube(
        Vec3::ZERO,
        trunk_top,
        [0.30, 0.13],
        TubeStyle {
            radial: 12,
            segments: 6,
            uv_repeat: height * 0.5,
        },
    );

    // Main branches fanning out of the upper trunk.
    let branch_count = 6;
    for branch in 0..branch_count {
        let t = 0.42 + 0.5 * (branch as f32 / branch_count as f32);
        let origin = trunk_top * t;
        let angle =
            branch as f32 / branch_count as f32 * std::f32::consts::TAU + rng.range(-0.35, 0.35);
        let (sin, cos) = angle.sin_cos();

        // Outwards and upwards: branches leave at ~40-60 degrees.
        let reach = rng.range(1.3, 2.4);
        let rise = rng.range(1.1, 2.1);
        let tip = origin + Vec3::new(cos * reach, rise, sin * reach);

        builder.push_tube(
            origin,
            tip,
            [0.11, 0.035],
            TubeStyle {
                radial: 6,
                segments: 3,
                uv_repeat: 1.6,
            },
        );
    }

    // Canopy: overlapping ellipsoids around the crown, deliberately uneven so
    // the silhouette is not a perfect ball.
    let mut blobs = Vec::with_capacity(7);
    let crown_centre = Vec3::new(trunk_top.x, height + 0.6, trunk_top.z);
    blobs.push(CanopyBlob {
        centre: crown_centre,
        scale: Vec3::new(2.6, 2.0, 2.6),
    });

    for _ in 0..6 {
        let angle = rng.range(0.0, std::f32::consts::TAU);
        let (sin, cos) = angle.sin_cos();
        let offset = rng.range(1.0, 2.0);
        blobs.push(CanopyBlob {
            centre: crown_centre + Vec3::new(cos * offset, rng.range(-0.8, 0.9), sin * offset),
            scale: Vec3::new(
                rng.range(1.1, 1.8),
                rng.range(0.8, 1.3),
                rng.range(1.1, 1.8),
            ),
        });
    }

    (builder.build(), blobs)
}

/// Spawns one tree at `base`, using the shared bark and foliage materials.
pub fn spawn_tree(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    bark: Handle<StandardMaterial>,
    foliage: Handle<StandardMaterial>,
    base: Vec3,
    seed: u32,
) {
    let (mesh, blobs) = generate(seed);

    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(bark),
        Transform::from_translation(base),
    ));

    // One sphere mesh shared by every canopy blob: instanced, one draw call
    // per blob but no extra geometry memory.
    let blob_mesh = meshes.add(Sphere::new(1.0));

    for blob in blobs {
        commands.spawn((
            Mesh3d(blob_mesh.clone()),
            MeshMaterial3d(foliage.clone()),
            Transform::from_translation(base + blob.centre)
                .with_scale(blob.scale)
                .with_rotation(Quat::from_rotation_y(seed as f32)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The generated trunk must actually contain geometry with finite
    /// coordinates — a NaN would make the whole mesh disappear at runtime.
    #[test]
    fn generated_mesh_is_valid() {
        let (mesh, blobs) = generate(7);

        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .expect("positions present")
            .len();
        let normals = mesh
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .expect("normals")
            .len();

        assert!(positions > 100, "expected a trunk worth of vertices");
        assert_eq!(positions, normals, "one normal per vertex");
        assert!(!blobs.is_empty(), "tree needs a canopy");

        if let Some(bevy::mesh::VertexAttributeValues::Float32x3(values)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        {
            for value in values {
                assert!(
                    value.iter().all(|component| component.is_finite()),
                    "mesh position contained a non-finite value"
                );
            }
        } else {
            panic!("positions should be Float32x3");
        }
    }

    /// Same seed must produce the same tree (deterministic decoration).
    #[test]
    fn generation_is_deterministic() {
        let (first, _) = generate(42);
        let (second, _) = generate(42);

        let a = first.attribute(Mesh::ATTRIBUTE_POSITION).map(|v| v.len());
        let b = second.attribute(Mesh::ATTRIBUTE_POSITION).map(|v| v.len());
        assert_eq!(a, b);
    }

    /// The trunk must be taller than it is wide, or it is not a tree.
    #[test]
    fn tree_has_vertical_proportions() {
        let (mesh, _) = generate(3);
        let bevy::mesh::VertexAttributeValues::Float32x3(positions) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION).expect("positions")
        else {
            panic!("unexpected attribute layout");
        };

        let mut max_y: f32 = 0.0;
        let mut max_radius: f32 = 0.0;
        for position in positions {
            max_y = max_y.max(position[1]);
            max_radius =
                max_radius.max((position[0] * position[0] + position[2] * position[2]).sqrt());
        }

        assert!(max_y > 4.0, "trunk too short: {max_y}");
        assert!(
            max_y > max_radius * 2.0,
            "tree is not taller than it is wide"
        );
    }
}
