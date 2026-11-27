mod imp;

use gtk::glib::{self, subclass::types::ObjectSubclassIsExt};
use std::sync::mpsc::channel;

// had to put `mod reader` in main.rs
use crate::reader::{self, SensorReading};

glib::wrapper! {
    pub struct Plot(ObjectSubclass<imp::Plot>)
        @extends gtk::Widget,
        @implements gtk::Buildable, gtk::ConstraintTarget, gtk::Accessible;
}

impl Plot {
    pub fn new() -> Self {
        // TODO: this requires the default trait
        glib::Object::new()
    }
    pub fn power_up(&self) {
        // these will have to be stateful
        let (shutdown_tx, shutdown_rx) = channel::<()>();
        let (data_tx, data_rx) = channel::<SensorReading>();
        self.imp().shutdown_tx.replace(Some(shutdown_tx));
        self.imp().data_rx.replace(Some(data_rx));

        let worker = reader::start(shutdown_rx, data_tx);
        self.imp().worker.replace(Some(worker));
    }
    pub fn power_down(&self) {
        let _ = self.imp().shutdown_tx.take().unwrap().send(());
        if let Some(worker) = self.imp().worker.take() {
            let _ = worker.join();
        }
    }
}
