# Rust visual asset pipeline

The Rust renderer uses original SVG source art in `assets/svg/`. The build script rasterizes these vector files with `resvg` into transparent PNG textures under Cargo's `OUT_DIR`; the game embeds those generated textures at compile time. No SVG parser, browser, network access, or runtime asset lookup is required by the shipped executable.

## Art direction — stage 1

Bounce Blade: Reforged uses a **precision sci-fi arena** visual identity: dark graphite-blue architecture provides depth, cyan energy identifies the player and active technology, warm gold marks objectives and rewards, and restrained magenta/red communicates exceptional mechanics and danger. The goal is premium, tactile arcade presentation rather than photorealism or indiscriminate neon.

### Palette and hierarchy

- **Arena base:** deep blue-black, never pure black; preserve shadow and material detail.
- **Primary energy (cyan):** blade, player-facing feedback and active systems.
- **Objective (gold):** switches, rewards and progression cues.
- **Special interaction (magenta):** teleportation and rare mechanics only.
- **Critical state (red):** damage, hazards and failure only.
- **Architecture:** low-contrast cool steel; background contrast must remain below gameplay-object contrast.

### Shape, material and readability rules

1. Every gameplay object needs a distinct silhouette that remains recognizable at phone scale.
2. Use bevels, inset panels, edge highlights and controlled gradients to communicate material; glow is an accent, not the material itself.
3. Grounded objects receive soft contact shadows; airborne objects use a tighter, offset shadow to communicate height.
4. Keep collision-critical edges and trajectories unobstructed by particles, bloom or decoration.
5. Apply one consistent light direction to all static props; reserve animated emissive light for energy sources.
6. Maintain restrained saturation: no object should compete with the blade's primary cyan read unless it is the current objective.

These semantic colors are centralized in `src/visual_style.rs` so future assets and UI can share the same visual language.

## Current vector assets

| Source | In-game use |
|---|---|
| `blade.svg` | Rotating player projectile sprite |
| `drone.svg` | Enemy sprite |
| `shield.svg` | Player catch surface |
| `crate.svg` | Breakable target |
| `portal.svg` | Teleporter |
| `core.svg` | Power-up |
| `arena_overlay.svg` | Distant architecture, floor perspective, side machinery, and arena framing |

The SVGs use gradients, highlights, layered geometry, and soft glows. The renderer adds contact shadows beneath moving and grounded objects so sprites read as part of the arena rather than flat stickers.

## Build behavior

- SVGs are rasterized by the host build script for both desktop and Android targets.
- Generated PNGs are embedded with `include_bytes!`; there are no external runtime asset paths.
- Textures use linear filtering and are scaled to the current viewport.
- Keep source art in SVG so visual iteration remains resolution-independent.
- Avoid excessive blur filters or oversized source dimensions; mobile fill-rate and texture memory remain important constraints.

## Visual roadmap

The current pass establishes the asset pipeline and replaces the most primitive gameplay shapes. Follow-up visual work should add per-world material palettes, impact particles, hit flashes, screen-space shake, animated hazard states, and a redesigned stage/menu flow. These are not claimed as complete yet.


## Reference console UI and gameplay mode

The active Rust game loop now follows the supplied HTML arcade rules: stage-scaled enemy count and HP, pointer-following shield, timed auto-launch toward a random living enemy, 800 px/s blade travel, boundary ricochets, enemy-hit scoring, shield catches, three lives, and stage victory/defeat. The interface is drawn in `src/ui.rs` with responsive 1280×720 reference coordinates, chamfered console panels, profile/resource/task/season panels, stage cards, settings, challenge, shop placeholder, exit confirmation, pause and result dialogs.

Small UI symbols (avatar, lightning, crystal, cart and lives) are drawn as vector geometry to avoid missing emoji glyphs on desktop and Android fonts. The shop is intentionally an unavailable-feature panel because the HTML source does not contain a product catalog or purchase logic. The Settings modal is supplied by the Rust version because the HTML references it but omits its markup.
