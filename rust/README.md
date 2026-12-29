# Bounce Blade: Reforged (Rust)
A fresh Rust-native cross-platform remake using Macroquad.
## Targets
- Windows x86_64
- Android arm64-v8a (packaging is a subsequent milestone)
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
## Prototype features
Procedural neon arena, ricochet blade, shield catches, enemy waves, score, combo, lives, sector progression, pause, defeat and victory states.
The rewrite is isolated from the existing Android/Kotlin implementation until parity and platform builds are verified.
