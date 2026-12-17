use std::thread;
use std::sync::mpsc;

use cpal::traits::{DeviceTrait, StreamTrait};


pub fn record(x32: cpal::Device, config: cpal::StreamConfig) -> cpal::Stream {
    // println!("{:#?}", config);
    
    let total_channels = config.channels as usize;
    let record_channels = 16;

    let (tx, rx) = mpsc::sync_channel::<Vec<f32>>(100);

    thread::spawn(move || {
        let spec = hound::WavSpec {
            channels: record_channels as u16,
            sample_rate: config.sample_rate,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        
        let filename = String::from("recording.wav");

        let mut writer = hound::WavWriter::create(filename, spec)
            .expect("Failed to create wav file");

        while let Ok(interleaved_block) = rx.recv() {
            for sample in interleaved_block {
                writer.write_sample(sample).unwrap();
            }
        }

        writer.finalize().expect("Failed to finalize wav file");
    });

    let err_fn = |err| eprintln!("Ar error occured on the audio stream: {}", err);

    let data_fn = move |data: &[f32], _: &cpal::InputCallbackInfo| {
        let total_samples = data.len();
        let total_frames = total_samples / total_channels;

        let mut output_chunk = Vec::with_capacity(total_frames * record_channels);

        for frame_idx in 0..total_frames {
            let frame_start = frame_idx * total_channels;
            for channel in 0..record_channels {
                output_chunk.push(data[frame_start + channel]); // total_channels has to be > or = to record_channels
            }
        }
        
        if let Err(e) = tx.try_send(output_chunk) {
            eprintln!("Warning: disk writer lagging behind! Buffer dropped. {:?}", e);
        }
    };

    let stream = x32
        .build_input_stream(config, data_fn, err_fn, None)
        .expect("Failed to build input stream");

    stream.play().expect("Failed to start audio stream");

    return stream;
}
