use crate::engine::events::NormalizedEvent;
use std::io::{BufRead, BufReader};
use std::{fs::File, io::BufReader};

pub fn start_sensor(event_sender: std::sync::mpsc::Sender<NormalizedEvent>) {
    todo!("Implement eBPF")
}

pub fn scan_rxw_linux(pid: u32) -> Vec<String> {
    let mut rxw_regions = Vec::new();
    let path = format!("/proc/{}/maps", pid);

    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return rxw_regions,
    };

    let reader = BufReader::new(file);
    for line in reader.lines().map_while(Result::ok) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            let permissions = parts[1];
            if permissions.contains("rwx") {
                rxw_regions.push(line.clone());
            }
        }
    }

    rxw_regions
}

pub fn start_usb_moniter() {
    let mut builder = udev::MonitorBuilder::new().expect("failed to create udev builder");
    builder
        .match_subsystem("usb")
        .expect("failed to match usb subsystem");

    let socket = builder.listen().expect("failed to listen for udev events");

    for event in socket {
        if event.event_type() == udev::EventType::Add {
            let device = event.device();

            let vid = device
                .property_value("ID_VENDOR_ID")
                .and_then(|v| v.to_str())
                .unwrap();
            let pid = device
                .property_value("ID_MODEL_ID")
                .and_then(|v| v.to_str())
                .unwrap();
            let serial = device
                .property_value("ID_SERIAL_SHORT")
                .and_then(|v| v.to_str())
                .unwrap();

            // TODO plug in behavior engine
        }
    }
}
