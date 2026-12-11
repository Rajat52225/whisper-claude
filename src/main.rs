use cpal::traits::{DeviceTrait, HostTrait};

fn main() {
    println!("=== Whisper-Claude Audio Device Discovery ===\n");

    // Get the default host (PulseAudio on Linux/WSL2)
    let host = cpal::default_host();
    println!("Audio host: {:?}", host.id());

    // List all input devices
    println!("\n--- Input Devices ---");
    match host.input_devices() {
        Ok(devices) => {
            let devices: Vec<_> = devices.collect();
            let count = devices.len();
            if count == 0 {
                println!("No input devices found!");
            } else {
                println!("Found {} input device(s):", count);
                for (i, device) in devices.iter().enumerate() {
                    println!("\n  Device #{}: {}", i + 1, device.to_string());

                    // Get default input config
                    match device.default_input_config() {
                        Ok(config) => {
                            println!("    Default config: {} ch, {} Hz, {:?}",
                                config.channels(),
                                config.sample_rate(),
                                config.sample_format());
                        }
                        Err(e) => {
                            println!("    Could not get default config: {}", e);
                        }
                    }

                    // List all supported configs
                    match device.supported_input_configs() {
                        Ok(configs) => {
                            println!("    Supported formats:");
                            for config in configs {
                                println!("      {} ch, {}..{} Hz, {:?}",
                                    config.channels(),
                                    config.min_sample_rate(),
                                    config.max_sample_rate(),
                                    config.sample_format());
                            }
                        }
                        Err(e) => {
                            println!("    Could not list supported configs: {}", e);
                        }
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to enumerate input devices: {}", e);
        }
    }

    // Also check default input device
    println!("\n--- Default Input Device ---");
    match host.default_input_device() {
        Some(device) => {
            println!("Default: {}", device.to_string());
        }
        None => {
            println!("No default input device set");
        }
    }
}