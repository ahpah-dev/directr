//! Audio preview: plays the project's mixed WAV tracks from the playhead.
use directr::audio;
use directr::scene::Project;
use rodio::{buffer::SamplesBuffer, DeviceSinkBuilder, MixerDeviceSink, Player as Sink};
use std::num::NonZero;

pub struct Player {
    device: Option<MixerDeviceSink>,
    sink: Option<Sink>,
    key: String,
    mix: Vec<f32>, // interleaved stereo
}

impl Player {
    pub fn new() -> Self {
        // No audio device (or headless) just means a silent preview.
        let device = DeviceSinkBuilder::open_default_sink().ok();
        Player { device, sink: None, key: String::new(), mix: vec![] }
    }

    fn cache_key(p: &Project) -> String {
        let mut k = format!("{:.3}", p.duration());
        for a in &p.audio {
            k += &format!("|{}:{}:{}", a.file, a.start, a.volume);
        }
        k
    }

    pub fn play(&mut self, p: &Project, t: f32) {
        self.stop();
        let Some(dev) = &self.device else { return };
        let key = Self::cache_key(p);
        if key != self.key {
            self.mix = audio::samples(p).ok().flatten().map(|v| v.into_iter().map(|s| s as f32 / 32768.0).collect()).unwrap_or_default();
            self.key = key;
        }
        let from = ((t.max(0.0) * audio::SAMPLE_RATE as f32) as usize * 2).min(self.mix.len());
        if from >= self.mix.len() {
            return;
        }
        let sink = Sink::connect_new(dev.mixer());
        sink.append(SamplesBuffer::new(NonZero::new(2).unwrap(), NonZero::new(audio::SAMPLE_RATE).unwrap(), self.mix[from..].to_vec()));
        self.sink = Some(sink);
    }

    pub fn stop(&mut self) {
        if let Some(s) = self.sink.take() {
            s.stop();
        }
    }
}
