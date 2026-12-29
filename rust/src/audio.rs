use macroquad::audio::{load_sound_from_bytes, play_sound_once, Sound};

pub struct SoundBank {
    launch: Option<Sound>,
    ricochet: Option<Sound>,
    target_hit: Option<Sound>,
    sector_clear: Option<Sound>,
}

impl SoundBank {
    async fn load_one(name: &str, bytes: &[u8]) -> Option<Sound> {
        match load_sound_from_bytes(bytes).await {
            Ok(sound) => {
                crate::diagnostics::log(&format!("audio asset loaded: {name}"));
                Some(sound)
            }
            Err(error) => {
                crate::diagnostics::log(&format!("audio asset failed: {name}: {error:?}"));
                None
            }
        }
    }

    pub async fn load() -> Self {
        Self {
            launch: Self::load_one("blade_launch.wav", include_bytes!("../assets/audio/blade_launch.wav")).await,
            ricochet: Self::load_one("ricochet.wav", include_bytes!("../assets/audio/ricochet.wav")).await,
            target_hit: Self::load_one("target_hit.wav", include_bytes!("../assets/audio/target_hit.wav")).await,
            sector_clear: Self::load_one("sector_clear.wav", include_bytes!("../assets/audio/sector_clear.wav")).await,
        }
    }

    pub fn play_launch(&self) { if let Some(sound) = &self.launch { play_sound_once(sound); } }
    pub fn play_ricochet(&self) { if let Some(sound) = &self.ricochet { play_sound_once(sound); } }
    pub fn play_target_hit(&self) { if let Some(sound) = &self.target_hit { play_sound_once(sound); } }
    pub fn play_sector_clear(&self) { if let Some(sound) = &self.sector_clear { play_sound_once(sound); } }
}
