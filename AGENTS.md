# rootbound — non-negotiables for all future work

- Linux-first development, but keep game logic portable to Windows and Android.
- CPU smoothness is the primary budget: fixed 20 Hz sim tick, capped task-pool threads, no per-frame allocation, async asset streaming behind a `Loading` state. Memory must never leak or grow unboundedly.
- Realism is achieved via lighting, post-processing and material response rather than high polycount.
- Prioritise modularity and scalable structure; one small plugin per concern.
- Research before concluding anything without data — verify types and methods against docs.rs for the pinned Bevy version.
- ALL build verification and testing happens through the GitHub Actions workflow (`.github/workflows/ci.yml`) — no other verification harness or extra tooling.
