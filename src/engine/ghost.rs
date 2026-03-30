use std::{
    net::{TcpListener, TcpStream},
    time::SystemTime,
};

pub struct GhostPortAlert {
    pub target_port: u16,
    pub attacker_ip: String,
    pub timestamp: u64,
}

pub fn handle_malware(
    mut stream: TcpStream,
    port: u16,
    alert_channel: std::sync::mpsc::Sender<GhostPortAlert>,
) {
    let peer = stream.peer_addr().unwrap();
    let attacker_ip = peer.ip().to_string();

    let alert = GhostPortAlert {
        target_port: port,
        attacker_ip: attacker_ip.clone(),
        timestamp: SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    };

    let _ = alert_channel.send(alert);

    // TODO add fake responses
}
pub fn start_ghost_listener(port: u16, alert_channel: std::sync::mpsc::Sender<GhostPortAlert>) {
    let addr = format!("0.0.0.0:{}", port);

    let listener = match TcpListener::bind(&addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!(
                "could not bind to port {}. Is another service already using it? err: {}",
                port, e
            );
            return;
        }
    };

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let tx_clone = alert_channel.clone();
                thread::spawn(move || handle_malware(stream, port, tx_clone));
            }
            Err(e) => eprintln!("failed to establish connection with intruder: {}", e),
        }
    }
}
