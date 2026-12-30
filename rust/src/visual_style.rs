//! Central visual language for Bounce Blade: Reforged.
//! Keep gameplay-critical colors semantic and consistent across all screens.
use macroquad::prelude::Color;

/// Deep graphite-blue arena base; avoid pure black so shadow detail remains visible.
pub const BG: Color = Color::new(0.025, 0.035, 0.075, 1.0);
/// Primary energy: player blade, readable interaction and active technology.
pub const CYAN: Color = Color::new(0.20, 0.92, 1.0, 1.0);
/// Warm objective accent: rewards, switches and progression.
pub const GOLD: Color = Color::new(1.0, 0.72, 0.25, 1.0);
/// Secondary danger/teleport accent; reserve for special mechanics.
pub const PINK: Color = Color::new(1.0, 0.25, 0.68, 1.0);
/// Critical danger state; use sparingly for damage and failure feedback.
pub const RED: Color = Color::new(1.0, 0.22, 0.28, 1.0);

/// Consistent low-contrast architectural lines that never compete with gameplay.
pub const GRID: Color = Color::new(0.12, 0.30, 0.42, 0.15);
/// Secondary structural edge used for recessed arena details.
pub const EDGE: Color = Color::new(0.18, 0.36, 0.48, 0.42);

/// Art-direction constraints for every new asset:
/// - dark cool structural materials, restrained cyan energy, warm gold objectives;
/// - one clear silhouette per gameplay object at phone-scale;
/// - highlights explain material and form, not just add glow;
/// - shadows anchor objects to the arena; never obscure collision readability;
/// - reserve saturated pink/red for danger and exceptional interactions.
