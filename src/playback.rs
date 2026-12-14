use std::f32::consts::PI;
use std::i16;
use cpal::Sample;
use cpal::traits::DeviceTrait;
use hound;

pub fn sine_wave(device: cpal::Device, config: cpal::SupportedStreamConfig) {
    // let spec = hound::WavSpec {
    //     channels: 1,
    //     sample_rate: 48000,
    //     bits_per_sample: 16,
    //     sample_format: hound::SampleFormat::Int,
    // };
    //
    // let mut writer = hound::WavWriter::create("sine.wav", spec).unwrap();
    // for t in (0 .. 48000).map(|x| x as f32 / 48000.0) {
    //     let sample = (t * 440.0 * 2.0 * PI).sin();
    //     let amplitude = i16::MAX as f32;
    //     writer.write_sample((sample * amplitude) as i16).unwrap();
    // }
    //
    // writer.finalize().unwrap();

    let err_fn = |err| eprintln!("an error occured on the output audio stream: {}", err);

    let stream = device.build_output_stream(
        config.into(), 
        write_silence::<f32>,
        err_fn,
        None
    );
}

fn write_silence<T: Sample>(data: &mut [T], _: &cpal::OutputCallbackInfo) {
    for sample in data.iter_mut() {
        *sample = Sample::EQUILIBRIUM;
    }
}
