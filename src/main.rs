mod reader;
mod plot;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc::channel;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, TextView, glib};

use reader::SensorReading;
use plot::Plot;

const APP_ID: &str = "org.cts.SocketReader";
fn main() -> glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &Application) {
    let (shutdown_tx, shutdown_rx) = channel::<()>();
    let (data_tx, data_rx) = channel::<SensorReading>();
    let worker = reader::start(shutdown_rx, data_tx);
    let worker = Rc::new(Cell::new(Some(worker)));

    let plot = Plot::new();
    plot.set_vexpand(true);
    plot.set_hexpand(true);

    let plot_clone = plot.clone();
    glib::timeout_add_local(Duration::from_millis(1000), move || {
        // NOTE: the closure captures the weak reference
        // drain the message queue completely
        // while let Ok(dp) = data_rx.try_recv() {
        //     println!("{}", dp.inner)
        // }
        // glib::ControlFlow::Break
        plot_clone.queue_draw();
        glib::ControlFlow::Continue
    });



    let window = ApplicationWindow::builder()
        .application(app)
        .title("Socket Reader")
        .default_width(400)
        .default_height(480)
        .child(&plot)
        .build();

    // stop the worker if the window was closed
    window.connect_close_request(move |_| {
        let _ = shutdown_tx.send(());
        if let Some(worker) = worker.take() {
            let _ = worker.join();
        }

        glib::Propagation::Proceed
    });

    window.present();
}
