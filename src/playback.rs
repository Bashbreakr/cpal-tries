use cpal::Sample;
use cpal::traits::DeviceTrait;
use hound;

pub fn sine_wave(device: cpal::Device, config: cpal::SupportedStreamConfig) {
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
