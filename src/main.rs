use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::Duration;
use std::thread;

mod device_setup;
mod record;
// mod playback;

fn main() {
    let (device, target_config) = device_setup::x32_setup(device_setup::StreamType::Input);

    println!("{:#?}", device);
    println!("{:#?}", target_config);

    start_recording(device, target_config.into());
}

fn start_recording(device: cpal::Device, config: cpal::StreamConfig) {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
        .expect("Error setting up ctrl+c handler");

    let stream = record::record(device, config);

    while running.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(100));
    }

    println!("Stopping recording... ");
    drop(stream);
    thread::sleep(Duration::from_millis(300));
}
