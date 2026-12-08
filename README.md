# rootbound

A photoreal-leaning 3D survival and crafting game built in Rust with Bevy 0.20.1.

## M0 — what works

- Lit, windowed 3D scene (1280×720): directional light with cascaded shadows, explicit ambient fill, distance fog, matte PBR ground plane and primitive props. No external asset files — everything is procedural.
- WASD movement of the player avatar at the fixed sim rate.
- Fixed 20 Hz simulation tick (`SimTick` resource), decoupled from the render framerate, ready for needs/temperature/ecology/durability systems.

## Target hardware and expectations

Developed on an EndeavourOS workstation: Intel i5-10210U (4c/8t, 15 W), 7.6 GiB RAM, Intel UHD integrated graphics only (no CUDA). Bevy's task pools are capped to 4 threads for this reason.

Honest expectation on Intel UHD-class integrated graphics: roughly 20–30 fps at 1280×720 in debug builds. The 20 Hz sim tick is unaffected by render framerate.

## Controls

- WASD — move
- P — pause/unpause the simulation
- Close the window — quit

## How to run

```bash
cargo run                       # default `dev` profile (fast iteration)
cargo run --profile dev-opt     # playable dev build
cargo run --release             # shipping build
cargo test                      # headless logic tests (no window/GPU)
```

Dependency policy: Bevy 0.20.1 only — no other crates, no assets.

## Milestone roadmap

1. Photoreal lighting pass (tonemapping, exposure, better shadows)
2. Procedural world (terrain, placement, no asset files)
3. Ecology + AI (plants, animals, temperature)
4. Needs + crafting (hunger, thirst, tools, recipes)
5. Save / load

Windows and Android builds must keep the game logic portable; Linux is the primary development target.
