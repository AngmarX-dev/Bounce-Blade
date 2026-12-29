# Bounce Blade: Reforged (Rust)

A fresh Rust-native cross-platform remake using Macroquad.

## Targets
- Windows x86_64 desktop
- Android arm64-v8a (APK packaging is a later milestone)

## Run
```bash
cd rust
cargo run --release
```

## Controls
- Mouse / touch drag: move the left shield
- W / S or Up / Down: move the shield
- P / Escape: pause
- Enter / Space: start or continue

## Current prototype
- Procedural neon arena and blade trail
- Ricochet blade, shield catches, enemy waves, score, combo and lives
- Menu, pause, defeat, victory and sector progression
- Initial Rust level-data model with JSON parsing and validation
- Regression tests importing the original campaign's first level JSON

## Migration status
The rewrite is isolated on `rewrite/rust-cross-platform`. The original Kotlin project remains unchanged.
The Rust level model follows the source campaign fields (`playerSpawn`, `maxBounces`, enemies, crates, hazards, exit and switch requirements). Only the first source level is mirrored in this branch so far; remaining campaign data and gameplay parity are still in progress.

## CI
GitHub Actions checks Linux and Windows compilation and runs the level-data tests. Android packaging, full campaign migration, custom art and original audio are subsequent milestones.
