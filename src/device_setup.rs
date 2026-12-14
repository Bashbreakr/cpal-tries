use cpal::traits::{DeviceTrait, HostTrait};
use cpal::SampleFormat::F32;

pub enum StreamType {
    Input,
    _Output,
}

pub fn x32_setup(stream_type: StreamType) -> (cpal::Device, cpal::SupportedStreamConfig) {
    let target_sample_rate: cpal::SampleRate = 48000;
    let host = cpal::default_host();
    // let devices = host.input_devices().expect("Failed to get input devices");

    let devices = match stream_type {
        StreamType::Input => host.input_devices().expect("Failed to get input devices"),
        StreamType::_Output => host.output_devices().expect("Failed to get output devices"),
    };

    // for device in devices {
    //     println!("{:#?}", device);
    //     println!();
    // }

    let xusb = devices
        .into_iter()
        .filter(|d| d.id().expect("Couldn't get id").to_string().contains("sysdefault:CARD=XUSB"))
        .last()
    ;

    let device = match stream_type {
        StreamType::Input => {
            match xusb {
                Some(x32) => input_config(x32, target_sample_rate),
                None => panic!("Could not find an x32"),
            }
        },
        StreamType::_Output => {
            match xusb {
                Some(x32) => output_config(x32, target_sample_rate),
                None => panic!("Could not find an x32"),
            }
        },
    };
    device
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


fn output_config(xusb: cpal::Device, samplerate: cpal::SampleRate) -> (cpal::Device, cpal::SupportedStreamConfig) {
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
