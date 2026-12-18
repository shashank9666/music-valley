use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum InstrumentKind {
    GrandPiano = 0,
    ElectricPiano = 1,
    Organ = 2,
    SynthPad = 3,
    Bass = 4,
}

impl InstrumentKind {
    pub fn label(self) -> &'static str {
        match self {
            InstrumentKind::GrandPiano => "Grand Piano",
            InstrumentKind::ElectricPiano => "Electric Piano",
            InstrumentKind::Organ => "Organ",
            InstrumentKind::SynthPad => "Synth Pad",
            InstrumentKind::Bass => "Bass",
        }
    }

    pub fn all() -> [InstrumentKind; 5] {
        [
            InstrumentKind::GrandPiano,
            InstrumentKind::ElectricPiano,
            InstrumentKind::Organ,
            InstrumentKind::SynthPad,
            InstrumentKind::Bass,
        ]
    }
}

/// Simple ADSR envelope stage for a synthesizer voice.
#[derive(Clone, Copy, PartialEq)]
enum EnvStage {
    Attack,
    Decay,
    Sustain,
    Release,
    Finished,
}

#[derive(Clone)]
struct Voice {
    freq: f32,
    phase: f32,
    velocity: f32,
    env: f32,
    stage: EnvStage,
    sustained: bool,
}

impl Voice {
    fn new(freq_midi: u8, velocity: f32) -> Self {
        let freq = 440.0 * 2.0_f32.powf((freq_midi as f32 - 69.0) / 12.0);
        Self {
            freq,
            phase: 0.0,
            velocity,
            env: 0.0,
            stage: EnvStage::Attack,
            sustained: false,
        }
    }

    fn next_sample(&mut self, sample_rate: f32, instrument: u8) -> f32 {
        let (attack_s, decay_s, sustain_level, release_s) = match instrument {
            1 => (0.005, 0.35, 0.45, 0.40), // Electric Piano
            2 => (0.015, 0.05, 0.90, 0.12), // Organ
            3 => (0.180, 0.30, 0.80, 0.65), // Synth Pad
            4 => (0.006, 0.18, 0.65, 0.22), // Bass
            _ => (0.008, 0.25, 0.55, 0.35), // Grand Piano
        };

        let attack_rate = 1.0 / (attack_s * sample_rate);
        let decay_rate = 1.0 / (decay_s * sample_rate);
        let release_rate = 1.0 / (release_s * sample_rate);

        match self.stage {
            EnvStage::Attack => {
                self.env += attack_rate;
                if self.env >= 1.0 {
                    self.env = 1.0;
                    self.stage = EnvStage::Decay;
                }
            }
            EnvStage::Decay => {
                self.env -= decay_rate * (1.0 - sustain_level);
                if self.env <= sustain_level {
                    self.env = sustain_level;
                    self.stage = EnvStage::Sustain;
                }
            }
            EnvStage::Sustain => {}
            EnvStage::Release => {
                // Exponential decay prevents clicks/noise at note end
                let release_coeff = (-4.5 / (0.30 * sample_rate)).exp();
                self.env *= release_coeff;
                if self.env <= 0.0005 {
                    self.env = 0.0;
                    self.stage = EnvStage::Finished;
                }
            }
            EnvStage::Finished => return 0.0,
        }

        let dt = self.freq / sample_rate;
        self.phase = (self.phase + dt) % 1.0;

        let tau = std::f32::consts::TAU;
        let raw = match instrument {
            1 => {
                // Electric Piano: bell-like tine
                let f1 = (self.phase * tau).sin();
                let f2 = 0.25 * (self.phase * 4.0 * tau).sin();
                (f1 + f2) * 0.22
            }
            2 => {
                // Organ: drawbar harmonics
                let f1 = (self.phase * tau).sin();
                let f2 = 0.5 * (self.phase * 2.0 * tau).sin();
                let f3 = 0.35 * (self.phase * 3.0 * tau).sin();
                let f4 = 0.2 * (self.phase * 4.0 * tau).sin();
                (f1 + f2 + f3 + f4) * 0.16
            }
            3 => {
                // Synth Pad: soft detuned saw/sine blend
                let saw = 2.0 * self.phase - 1.0;
                let sine = (self.phase * tau).sin();
                (saw * 0.35 + sine * 0.65) * 0.22
            }
            4 => {
                // Bass: punchy sub + 2nd harmonic
                let f1 = (self.phase * 0.5 * tau).sin();
                let f2 = 0.45 * (self.phase * tau).sin();
                (f1 + f2) * 0.26
            }
            _ => {
                // Grand Piano: warm harmonic blend
                let fundamental = (self.phase * tau).sin();
                let harmonic2 = 0.35 * (self.phase * 2.0 * tau).sin();
                let harmonic3 = 0.12 * (self.phase * 3.0 * tau).sin();
                (fundamental + harmonic2 + harmonic3) * 0.22
            }
        };

        raw * self.env * self.velocity
    }
}

/// Polyphonic real-time audio synthesizer backed by `cpal`.
pub struct AudioEngine {
    voices: Arc<Mutex<HashMap<u8, Voice>>>,
    sustain: Arc<AtomicBool>,
    muted: Arc<AtomicBool>,
    instrument: Arc<AtomicU8>,
    master_volume: Arc<AtomicU32>,
    metronome_on: Arc<AtomicBool>,
    metronome_bpm: Arc<AtomicU32>,
    _stream: Option<cpal::Stream>,
    pub status_text: String,
}

impl AudioEngine {
    pub fn new() -> Self {
        let voices: Arc<Mutex<HashMap<u8, Voice>>> = Arc::new(Mutex::new(HashMap::new()));
        let sustain = Arc::new(AtomicBool::new(false));
        let muted = Arc::new(AtomicBool::new(false));
        let instrument = Arc::new(AtomicU8::new(InstrumentKind::GrandPiano as u8));
        let master_volume = Arc::new(AtomicU32::new(0.8_f32.to_bits()));
        let metronome_on = Arc::new(AtomicBool::new(false));
        let metronome_bpm = Arc::new(AtomicU32::new(120));

        match Self::init_stream(
            Arc::clone(&voices),
            Arc::clone(&muted),
            Arc::clone(&instrument),
            Arc::clone(&master_volume),
            Arc::clone(&metronome_on),
            Arc::clone(&metronome_bpm),
        ) {
            Ok(stream) => Self {
                voices,
                sustain,
                muted,
                instrument,
                master_volume,
                metronome_on,
                metronome_bpm,
                _stream: Some(stream),
                status_text: "Audio Ready".to_string(),
            },
            Err(err) => Self {
                voices,
                sustain,
                muted,
                instrument,
                master_volume,
                metronome_on,
                metronome_bpm,
                _stream: None,
                status_text: format!("Audio Unavailable ({err})"),
            },
        }
    }

    fn init_stream(
        voices: Arc<Mutex<HashMap<u8, Voice>>>,
        muted: Arc<AtomicBool>,
        instrument: Arc<AtomicU8>,
        master_volume: Arc<AtomicU32>,
        metronome_on: Arc<AtomicBool>,
        metronome_bpm: Arc<AtomicU32>,
    ) -> Result<cpal::Stream, String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| "No output device".to_string())?;
        let config = device
            .default_output_config()
            .map_err(|e| format!("Config error: {e}"))?;

        let sample_rate = config.sample_rate().0 as f32;
        let channels = config.channels() as usize;

        let err_fn = |err| eprintln!("Audio stream error: {err}");
        let mut metro_samples: u64 = 0;

        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_output_stream(
                &config.into(),
                move |data: &mut [f32], _| {
                    Self::render_buffer(
                        data,
                        channels,
                        sample_rate,
                        &voices,
                        &muted,
                        &instrument,
                        &master_volume,
                        &metronome_on,
                        &metronome_bpm,
                        &mut metro_samples,
                    );
                },
                err_fn,
                None,
            ),
            cpal::SampleFormat::I16 => device.build_output_stream(
                &config.into(),
                move |data: &mut [i16], _| {
                    let mut float_buf = vec![0.0_f32; data.len()];
                    Self::render_buffer(
                        &mut float_buf,
                        channels,
                        sample_rate,
                        &voices,
                        &muted,
                        &instrument,
                        &master_volume,
                        &metronome_on,
                        &metronome_bpm,
                        &mut metro_samples,
                    );
                    for (dst, &src) in data.iter_mut().zip(float_buf.iter()) {
                        *dst = (src.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                    }
                },
                err_fn,
                None,
            ),
            cpal::SampleFormat::U16 => device.build_output_stream(
                &config.into(),
                move |data: &mut [u16], _| {
                    let mut float_buf = vec![0.0_f32; data.len()];
                    Self::render_buffer(
                        &mut float_buf,
                        channels,
                        sample_rate,
                        &voices,
                        &muted,
                        &instrument,
                        &master_volume,
                        &metronome_on,
                        &metronome_bpm,
                        &mut metro_samples,
                    );
                    for (dst, &src) in data.iter_mut().zip(float_buf.iter()) {
                        let norm = (src.clamp(-1.0, 1.0) + 1.0) * 0.5;
                        *dst = (norm * u16::MAX as f32) as u16;
                    }
                },
                err_fn,
                None,
            ),
            fmt => return Err(format!("Unsupported sample format: {fmt:?}")),
        }
        .map_err(|e| format!("Build stream failed: {e}"))?;

        stream
            .play()
            .map_err(|e| format!("Play stream failed: {e}"))?;
        Ok(stream)
    }

    #[allow(clippy::too_many_arguments)]
    fn render_buffer(
        data: &mut [f32],
        channels: usize,
        sample_rate: f32,
        voices: &Arc<Mutex<HashMap<u8, Voice>>>,
        muted: &Arc<AtomicBool>,
        instrument: &Arc<AtomicU8>,
        master_volume: &Arc<AtomicU32>,
        metronome_on: &Arc<AtomicBool>,
        metronome_bpm: &Arc<AtomicU32>,
        metro_samples: &mut u64,
    ) {
        let mut guard = match voices.lock() {
            Ok(g) => g,
            Err(_) => {
                data.fill(0.0);
                return;
            }
        };

        let is_muted = muted.load(Ordering::Relaxed);
        let inst = instrument.load(Ordering::Relaxed);
        let vol = if is_muted {
            0.0
        } else {
            f32::from_bits(master_volume.load(Ordering::Relaxed))
        };
        let metro_active = metronome_on.load(Ordering::Relaxed);
        let bpm = metronome_bpm.load(Ordering::Relaxed).max(40) as f32;
        let beat_len = (sample_rate * 60.0 / bpm) as u64;
        let click_len = (sample_rate * 0.025) as u64;

        for frame in data.chunks_mut(channels) {
            let mut mix = 0.0_f32;
            for voice in guard.values_mut() {
                mix += voice.next_sample(sample_rate, inst);
            }

            if metro_active {
                let pos = *metro_samples % beat_len.max(1);
                if pos < click_len {
                    let t = pos as f32 / sample_rate;
                    let env = 1.0 - (pos as f32 / click_len as f32);
                    mix += (t * 1000.0 * std::f32::consts::TAU).sin() * env * 0.25;
                }
                *metro_samples = metro_samples.wrapping_add(1);
            }

            let out = (mix * vol).tanh();
            for sample in frame.iter_mut() {
                *sample = out;
            }
        }

        guard.retain(|_, v| v.stage != EnvStage::Finished);
    }

    pub fn note_on(&self, midi_note: u8, velocity: f32) {
        if let Ok(mut guard) = self.voices.lock() {
            guard.insert(midi_note, Voice::new(midi_note, velocity));
        }
    }

    pub fn note_off(&self, midi_note: u8) {
        let sustain_active = self.sustain.load(Ordering::Relaxed);
        if let Ok(mut guard) = self.voices.lock() {
            if let Some(voice) = guard.get_mut(&midi_note) {
                if sustain_active {
                    voice.sustained = true;
                } else {
                    voice.stage = EnvStage::Release;
                }
            }
        }
    }

    pub fn set_sustain(&self, active: bool) {
        self.sustain.store(active, Ordering::Relaxed);
        if !active {
            if let Ok(mut guard) = self.voices.lock() {
                for voice in guard.values_mut() {
                    if voice.sustained {
                        voice.sustained = false;
                        voice.stage = EnvStage::Release;
                    }
                }
            }
        }
    }

    pub fn set_volume(&self, vol: f32) {
        self.master_volume
            .store(vol.clamp(0.0, 1.5).to_bits(), Ordering::Relaxed);
    }

    pub fn set_metronome(&self, on: bool, bpm: u32) {
        self.metronome_on.store(on, Ordering::Relaxed);
        self.metronome_bpm.store(bpm.clamp(20, 300), Ordering::Relaxed);
    }

    pub fn set_muted(&self, muted: bool) {
        self.muted.store(muted, Ordering::Relaxed);
    }

    pub fn set_instrument(&self, kind: InstrumentKind) {
        self.instrument.store(kind as u8, Ordering::Relaxed);
    }
}
