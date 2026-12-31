# Bounce Blade // Sci-Fi Console (Rust)

A Rust-native recreation of the supplied `bounce-blade.html` reference, using Macroquad for Windows and Android.

## Targets
- Windows x86_64 desktop
- Android arm64-v8a

## Reference-matched interface
The Rust UI recreates the HTML reference's screen hierarchy and control placement:
- Main console: Xyra77 / Commander profile, XP bar, energy and crystal counters, shop entry, Dead Orbit challenge panel, task cards, Season 4 panel, Apex / Paragon command panel.
- Main actions: Stage Select, Settings and Play.
- Stage selection: 10 cards, with stages 1–5 selectable and 6–10 shown as locked, matching the reference.
- Settings panel: master-volume slider and sound-effects toggle.
- Confirmation, pause, victory and defeat dialogs, including their corresponding actions and result statistics.
- In-game HUD: stage, score, lives and pause control.

The source HTML only provides a visual entry for the shop and does not define a purchase catalog or shop interaction. The Rust version therefore opens an explicit unavailable-feature panel instead of pretending purchases work. The HTML also references a Settings modal without defining it; the Rust version supplies functional basic settings controls.

## Gameplay rules ported from the HTML reference
- Three lives per stage.
- Each stage spawns `5 + stage × 2` moving enemies.
- Enemy hit points increase by one for every three stages.
- The blade is held beside the shield, then auto-launches toward a randomly selected living enemy.
- The blade ricochets from the top, bottom and right arena boundaries.
- Enemy hits reduce enemy HP and reverse the blade's horizontal direction; eliminating an enemy awards 100 points.
- Catching the returning blade with the shield awards 50 points and schedules the next launch.
- Missing the shield costs one life; losing all three lives opens Defeat.
- Eliminating every enemy opens Victory. Restart and Next start a fresh stage.
- Best score is tracked during the current application session.

## Controls
- Mouse / touch pointer: move the shield vertically.
- Tap the top-right pause control: pause.
- W / S or Up / Down: not currently mapped; pointer movement is the reference control.
- P / Escape: pause or resume; Escape from the main menu opens the exit confirmation.
- Enter / Space: start from the main menu; Enter restarts or advances after a result.

## Build
```bash
cd rust
cargo run --release
```

## Assets
SVG source art is stored in `assets/svg/` and rasterized at build time with `resvg`; the executable embeds the generated textures. The arena background is decoded from the bundled JPEG during startup. Audio effects are bundled WAV assets.

## CI artifacts
GitHub Actions validates Linux and Windows targets, builds the Windows executable and packages the Android ARM64 APK. Artifacts are published only after the corresponding build and verification steps succeed.

## Migration notes
The reference HTML's randomized arcade rules are now the active Rust gameplay loop. The earlier imported 100-level campaign JSON remains in the repository as source data, but it is not used by this reference-matched mode. The shop's real economy/catalog and background music are not implemented by the HTML reference and are not represented as working purchases or music playback here.
