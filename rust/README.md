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
- Serde-based Rust campaign model with normalized-coordinate validation
- All 100 original campaign levels imported into ten compact JSON chunks
- Regression test checks every imported level for parsing, ordering and schema validity

## Migration status
The rewrite is isolated on `rewrite/rust-cross-platform`. The original Kotlin project remains unchanged.
The Rust data model maps the source campaign fields (`playerSpawn`, `maxBounces`, enemies, crates, hazards, exit and switch requirements). The 100 level definitions are now present in Rust assets. Gameplay integration and full mechanics parity are still in progress.

## CI
GitHub Actions checks Linux and Windows compilation and runs the campaign-data tests. Android packaging, custom art and original audio are subsequent milestones.
