# Bounce Blade: Reforged (Rust)

A fresh Rust-native cross-platform remake using Macroquad.

## Targets
- Windows x86_64 desktop (optimized `.exe` built by GitHub Actions)
- Android arm64-v8a (native Rust APK packaging is a later milestone)

## Run
```bash
cd rust
cargo run --release
```

## Controls
- Mouse / touch drag: move the left shield
- Tap the pause icon in the top-right corner to pause or resume on touch devices
- W / S or Up / Down: move the shield
- P / Escape: pause
- Enter / Space: start or continue

## Current prototype
- Procedural neon arena and blade trail
- Ricochet blade, shield catches, enemy waves, score, combo and lives
- Campaign teleporter pairs with anti-loop cooldown
- Collectible power-ups that award bonus ricochets and score
- Oscillating moving hazards and distinct teleporter / power-up visuals
- Menu, pause, defeat, victory and sector progression
- On-screen pause control for touch-first Android play
- Serde-based Rust campaign model with normalized-coordinate validation
- All 100 original campaign levels imported into ten compact JSON chunks
- Regression test checks every imported level for parsing, ordering and schema validity

## Migration status
The rewrite is isolated on `rewrite/rust-cross-platform`. The original Kotlin project remains unchanged.
The Rust data model maps the source campaign fields (`playerSpawn`, `maxBounces`, enemies, crates, hazards, exit and switch requirements). The 100 level definitions are now present in Rust assets. Teleporter, power-up and moving-hazard interactions are now wired into the campaign runtime. Full mechanics parity, mobile packaging and final input tuning are still in progress.

## CI and Windows artifact
GitHub Actions checks Linux compilation, runs campaign-data tests, and cross-checks the Windows GNU target. A separate Windows runner builds the optimized executable and publishes it as the `bounce-blade-windows-x64` workflow artifact (14-day retention). Open the workflow run on the `rewrite/rust-cross-platform` branch and download that artifact. It is an executable-only build; Android APK packaging is not included in this artifact.

Android packaging for the Rust build remains a separate milestone.
