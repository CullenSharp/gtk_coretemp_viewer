mod reader;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc::channel;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, TextView, glib};

use reader::SensorReading;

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

    let text_view = TextView::builder()
        .cursor_visible(false)
        .editable(false)
        .build();

    let buffer = text_view.buffer();

    let buffer = buffer.downgrade();
    /* NOTE: glib's clock and the reader's clock are not sync'd.
     *        if the two clocks start on the same tick the reader might tx
     *        before or after glib's timer elapses. if the reader doesn't tx
     *        before the tick boundary, no data points will be appended on that tick;
     *        two data points will be appended on the next tick.
     */
    glib::timeout_add_local(Duration::from_millis(1000), move || {
        // NOTE: the closure captures the weak reference
        let Some(buffer) = buffer.upgrade() else {
            // Disarm callback if TextView was dropped (ie the Window was closed)
            return glib::ControlFlow::Break;
        };

        // drain the message queue completely
        while let Ok(dp) = data_rx.try_recv() {
            buffer.insert(&mut buffer.end_iter(), &format!("ts {} {}\n", dp.ts, dp.inner));
        }
        glib::ControlFlow::Continue
    });

    let scrolled_window = gtk::ScrolledWindow::builder()
        .hexpand(true)
        .vexpand(true)
        .child(&text_view)
        .build();

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Socket Reader")
        .child(&scrolled_window)
        .default_width(400)
        .default_height(480)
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
