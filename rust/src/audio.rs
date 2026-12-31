use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};

pub struct SoundBank {
    launch: Option<Sound>,
    ricochet: Option<Sound>,
    target_hit: Option<Sound>,
    sector_clear: Option<Sound>,
    enabled: bool,
    volume: f32,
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
            enabled: true,
            volume: 0.75,
        }
    }

    pub fn configure(&mut self, enabled: bool, volume: f32) {
        self.enabled = enabled;
        self.volume = volume.clamp(0.0, 1.0);
    }

    fn play(&self, sound: &Option<Sound>) {
        if self.enabled {
            if let Some(sound) = sound {
                play_sound(sound, PlaySoundParams { looped: false, volume: self.volume });
            }
        }
    }

    pub fn play_launch(&self) { self.play(&self.launch); }
    pub fn play_ricochet(&self) { self.play(&self.ricochet); }
    pub fn play_target_hit(&self) { self.play(&self.target_hit); }
    pub fn play_sector_clear(&self) { self.play(&self.sector_clear); }
}
