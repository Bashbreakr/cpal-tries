use cpal::traits::{DeviceTrait, HostTrait};
use cpal::SampleFormat::F32;

pub fn x32_setup() -> (cpal::Device, cpal::SupportedStreamConfig) {
    let target_sample_rate: cpal::SampleRate = 48000;

    let host = cpal::default_host();
    let devices = host.input_devices().expect("Failed to get input devices");

    // for device in devices {
    //     println!("{:#?}", device);
    //     println!();
    // }

    let xusb = devices
        .into_iter()
        .filter(|d| d.id().unwrap().to_string().contains("sysdefault:CARD=XUSB"))
        .last()
    ;

    match xusb {
        Some(x32) => input_config(x32, target_sample_rate),
        None => panic!("Could not find an x32"),
    }
}

fn input_config(xusb: cpal::Device, samplerate: cpal::SampleRate) -> (cpal::Device, cpal::SupportedStreamConfig) {
    let supported_input_configs = xusb
        .supported_input_configs()
        .expect("no supported_input_config found")
    ;

    let target_config_range = supported_input_configs
        .into_iter()
        .filter(|c| c.sample_format() == F32)
        .max_by_key(|c| c.channels())
        .expect("Could not find config supporting prerequisites")
    ;

    // println!("Device: {:#?}; Config: {:#?}", xusb, target_config_range);

    let target_config = target_config_range.with_sample_rate(samplerate);

    // println!("{:#?}", target_config);

    (xusb, target_config)
}

fn _output_config(xusb: cpal::Device, samplerate: cpal::SampleRate) -> (cpal::Device, cpal::SupportedStreamConfig) {
    let supported_output_configs = xusb
        .supported_output_configs()
        .expect("no supported_input_config found")
    ;

    let target_config_range = supported_output_configs
        .into_iter()
        .filter(|c| c.sample_format() == F32)
        .max_by_key(|c| c.channels())
        .expect("Could not find config supporting prerequisites")
    ;

    // println!("Device: {:#?}; Config: {:#?}", xusb, target_config_range);

    let target_config = target_config_range.with_sample_rate(samplerate);

    // println!("{:#?}", target_config);

    (xusb, target_config)
}

