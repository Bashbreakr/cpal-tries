mod device_setup;
mod playback;

fn main() {
    let (device, target_config) = device_setup::x32_setup(device_setup::StreamType::Input);

    println!("{:#?}", device);
    println!("{:#?}", target_config);

    playback::sine_wave(device, target_config);
}
