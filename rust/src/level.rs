use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn is_normalized(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
            && (0.0..=1.0).contains(&self.x)
            && (0.0..=1.0).contains(&self.y)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Hazard {
    #[serde(rename = "type", default = "default_hazard_type")]
    pub kind: String,
    pub x: f32,
    pub y: f32,
    #[serde(default = "default_hazard_width")]
    pub width: f32,
    #[serde(default = "default_hazard_height")]
    pub height: f32,
}

fn default_hazard_type() -> String { "SPIKES".to_owned() }
fn default_hazard_width() -> f32 { 0.56 }
fn default_hazard_height() -> f32 { 0.025 }

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Level {
    pub id: u32,
    pub name: String,
    #[serde(rename = "maxBounces", default = "default_bounces")]
    pub max_bounces: u32,
    #[serde(rename = "playerSpawn")]
    pub player_spawn: Point,
    pub exit: Point,
    pub switch: Point,
    #[serde(default)]
    pub enemies: Vec<Point>,
    #[serde(default)]
    pub crates: Vec<Point>,
    #[serde(default)]
    pub hazards: Vec<Hazard>,
    #[serde(default = "default_true")]
    pub requires_all_targets: bool,
    #[serde(default = "default_true")]
    pub requires_switch: bool,
    #[serde(default)]
    pub world: Option<String>,
}

fn default_bounces() -> u32 { 8 }
fn default_true() -> bool { true }

impl Level {
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.id == 0 { return Err("level id must be positive".into()); }
        if self.name.trim().is_empty() { return Err("level name must not be empty".into()); }
        if self.max_bounces == 0 { return Err("maxBounces must be positive".into()); }
        for (label, point) in [("playerSpawn", self.player_spawn), ("exit", self.exit), ("switch", self.switch)] {
            if !point.is_normalized() { return Err(format!("{label} must use normalized finite coordinates")); }
        }
        for (kind, points) in [("enemy", &self.enemies), ("crate", &self.crates)] {
            if points.iter().any(|point| !point.is_normalized()) {
                return Err(format!("{kind} coordinates must be normalized and finite"));
            }
        }
        if self.hazards.iter().any(|h| {
            !h.x.is_finite() || !h.y.is_finite() || !h.width.is_finite() || !h.height.is_finite()
                || !(0.0..=1.0).contains(&h.x) || !(0.0..=1.0).contains(&h.y)
                || h.width <= 0.0 || h.height <= 0.0
        }) {
            return Err("hazard geometry is invalid".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST_LEVEL: &str = include_str!("../assets/levels/level_001.json");

    #[test]
    fn imports_original_campaign_json() {
        let level = Level::parse(FIRST_LEVEL).expect("level JSON should parse");
        assert_eq!(level.id, 1);
        assert_eq!(level.name, "First Contact");
        assert_eq!(level.max_bounces, 8);
        assert!(!level.requires_all_targets);
        assert!(!level.requires_switch);
        assert_eq!(level.world.as_deref(), Some("Neon Grid"));
        assert!(level.validate().is_ok());
    }

    #[test]
    fn rejects_out_of_bounds_spawn() {
        let mut level = Level::parse(FIRST_LEVEL).unwrap();
        level.player_spawn.x = 1.5;
        assert!(level.validate().is_err());
    }

    #[test]
    fn rejects_zero_bounce_budget() {
        let mut level = Level::parse(FIRST_LEVEL).unwrap();
        level.max_bounces = 0;
        assert!(level.validate().is_err());
    }
}
