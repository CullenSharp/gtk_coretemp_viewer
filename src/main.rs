mod plot;
mod reader;

use std::time::Duration;

use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, glib};

use plot::Plot;

const APP_ID: &str = "org.cts.SocketReader";
fn main() -> glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &Application) {
    let plot = Plot::new();
    plot.set_vexpand(true);
    plot.set_hexpand(true);

    let plot_clone = plot.clone();
    glib::timeout_add_local(Duration::from_millis(100), move || {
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

    plot.power_up();

    // stop the worker if the window was closed
    window.connect_close_request(move |_| {
        plot.power_down();
        glib::Propagation::Proceed
    });

    window.present();
}
