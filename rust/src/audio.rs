use macroquad::audio::{load_sound_from_bytes, play_sound_once, Sound};

pub struct SoundBank {
    launch: Option<Sound>,
    ricochet: Option<Sound>,
    target_hit: Option<Sound>,
    sector_clear: Option<Sound>,
}

impl SoundBank {
    pub async fn load() -> Self {
        Self {
            launch: load_sound_from_bytes(include_bytes!("../assets/audio/blade_launch.wav")).await.ok(),
            ricochet: load_sound_from_bytes(include_bytes!("../assets/audio/ricochet.wav")).await.ok(),
            target_hit: load_sound_from_bytes(include_bytes!("../assets/audio/target_hit.wav")).await.ok(),
            sector_clear: load_sound_from_bytes(include_bytes!("../assets/audio/sector_clear.wav")).await.ok(),
        }
    }

    pub fn play_launch(&self) { if let Some(sound) = &self.launch { play_sound_once(sound); } }
    pub fn play_ricochet(&self) { if let Some(sound) = &self.ricochet { play_sound_once(sound); } }
    pub fn play_target_hit(&self) { if let Some(sound) = &self.target_hit { play_sound_once(sound); } }
    pub fn play_sector_clear(&self) { if let Some(sound) = &self.sector_clear { play_sound_once(sound); } }
}
