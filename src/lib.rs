use std::{collections::VecDeque, sync::Arc};

use nih_plug::prelude::*;


struct Delay {
    params: Arc<DelayParams>,
    sample_rate: f32,
    buffer: VecDeque<f32>,
}

#[derive(Params)]
struct DelayParams {
    #[id = "foo"]
    foo: FloatParam,
}

impl Default for Delay {
    fn default() -> Self {
        let mut buf = VecDeque::new();
        for _ in 0..4800 {
            buf.push_back(0.0);
        }
        Self {
            params: Arc::new(DelayParams::default()),
            sample_rate: 48000.0,
            buffer: buf,
        }
    }
}

impl Default for DelayParams {
    fn default() -> Self {
        Self { foo: FloatParam::new("Foo", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }) }
    }
}

impl Plugin for Delay {
    const NAME: &'static str = "Delay";

    const VENDOR: &'static str = "William Strausser";

    const URL: &'static str = "https://github.com/wstrausser";

    const EMAIL: &'static str = "william.e.strausser@gmail.com";

    const VERSION: &'static str = "0.1.0";

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        }
    ];

    type SysExMessage = ();

    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        for channel_samples in buffer.iter_samples() {
            for sample in channel_samples {
                *sample = *sample + self.buffer.pop_front().unwrap();
                self.buffer.push_back(*sample * 0.8);
            }
        }

        ProcessStatus::Normal
    }
}

impl Vst3Plugin for Delay {
    const VST3_CLASS_ID: [u8; 16] = *b"Delay           ";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[];
}


nih_export_vst3!(Delay);
