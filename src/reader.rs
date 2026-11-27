use std::env;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{SystemTime, SystemTimeError};

// TODO: this could just be a tuple, no need for a new type
#[derive(Debug)]
pub struct SensorReading {
    pub ts: u128,
    pub inner: daemon::SensorReading,
}

impl TryFrom<daemon::SensorReading> for SensorReading {
    type Error = SystemTimeError;
    fn try_from(inner: daemon::SensorReading) -> Result<Self, Self::Error> {
        let ts = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)?
            .as_millis();
        Ok(SensorReading { ts, inner })
    }
}

fn read(shutdown_rx: Receiver<()>, data_tx: Sender<SensorReading>) {
    // pass ownership to the thread
    println!("Reader: Starting...");

    let runtime_dir =
        Path::new(&env::var("XDG_RUNTIME_DIR").expect("Reader: XDG_RUNTIME_DIR is not set"))
            .to_path_buf();
    let socket = runtime_dir.join("coretempd/coretempd.sock");

    // the daemon keeps the connection open, so only connect once
    let mut reader =
        BufReader::new(UnixStream::connect(&socket).expect("Reader: failed to connect to daemon"));

    loop {
        match shutdown_rx.try_recv() {
            Ok(()) | Err(TryRecvError::Disconnected) => {
                println!("Reader: Shutting down...");
                break;
            }
            _ => {}
        }

        // the daemon sends one newline terminated JSON array per tick
        let mut buffer = String::new();
        let bytes_read = reader
            .read_line(&mut buffer)
            .expect("Reader: failed to read from daemon");
        assert!(bytes_read > 0, "Reader: daemon closed the connection");

        let sensor_readings: Vec<daemon::SensorReading> =
            serde_json::from_str(buffer.trim()).expect("Reader: failed to deserialize");
        let sensor_readings: Vec<SensorReading> = sensor_readings
            .into_iter()
            .map(SensorReading::try_from)
            .collect::<Result<Vec<_>, _>>()
            .expect("Reader: failed to timestamp");

        for sensor_reading in sensor_readings {
            data_tx
                .send(sensor_reading)
                .expect("Reader: failed to send reading");
        }
    }
}

pub fn start(shutdown_rx: Receiver<()>, data_tx: Sender<SensorReading>) -> JoinHandle<()> {
    thread::spawn(move || {
        read(shutdown_rx, data_tx);
    })
}
