# Rust visual asset pipeline

The Rust renderer uses original SVG source art in `assets/svg/`. The build script rasterizes these vector files with `resvg` into transparent PNG textures under Cargo's `OUT_DIR`; the game embeds those generated textures at compile time. No SVG parser, browser, network access, or runtime asset lookup is required by the shipped executable.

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
