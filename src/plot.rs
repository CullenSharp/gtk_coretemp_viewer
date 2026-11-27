mod imp {
    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use rand::RngExt;

    use std::error::Error;
    use std::collections::VecDeque;
    use std::collections::vec_deque::Iter;
    use std::cell::RefCell;

    use plotters::prelude::*;
    use plotters_cairo::CairoBackend;


    #[derive(Debug)]
    pub struct RingBuf<T> {
        buf: VecDeque<T>,
        cap: usize,
    }

    impl<T> RingBuf<T> {
        fn new(cap: usize) -> Self {
            RingBuf {
                buf: VecDeque::with_capacity(cap),
                cap,
            }
        }

        pub fn with_capacity(cap: usize) -> Self {
            RingBuf::new(cap)
        }

        pub fn push(&mut self, value: T) {
            if self.buf.len() < self.cap {
                self.buf.push_back(value);
            } else {
                self.buf.pop_front();
                self.buf.push_back(value);
            }
        }

        pub fn iter(&self) -> Iter<'_, T> {
            self.buf.iter()
        }
    }

    impl<T> Default for RingBuf<T> {
        fn default() -> Self {
            Self::new(10)
        }

    }
    #[derive(Default)]
    pub struct Plot {
        samples: RefCell<RingBuf<f64>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Plot {
        const NAME: &'static str = "Plot";
        type Type = super::Plot;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Plot {}
    impl WidgetImpl for Plot {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let width = self.obj().width() as u32;
            let height = self.obj().height() as u32;

            if width == 0 || height == 0 {
                return;
            }

            let bounds = gtk::graphene::Rect::new(0.0, 0.0, width as f32, height as f32);
            let cr = snapshot.append_cairo(&bounds);
            let backend = CairoBackend::new(&cr, (width, height)).unwrap();
            self.plot_data(backend).unwrap();
        }
    }
    impl Plot {
        fn plot_data<'a, DB: DrawingBackend + 'a>(
            &self,
            backend: DB,
        ) -> Result<(), Box<dyn Error + 'a>> {
            let root = backend.into_drawing_area();

            root.fill(&WHITE)?;

            let mut chart = ChartBuilder::on(&root)
                //.margin(10)
                .caption("really real-time data", ("sans-serif", 20))
                .build_cartesian_2d(0.0..9.0, 0.0..100.0)?;

            //chart.configure_mesh().draw()?;

            let mut rng = rand::rng();

            // add a sample
            let mut samples = self.samples.borrow_mut();
            samples.push(rng.random_range(0.0..100.0));

            let samples: Vec<(f64, f64)> = samples.iter()
                .enumerate()
                .map(|(t, sample)| (t as f64, *sample))
                .collect();

            chart.draw_series(LineSeries::new(
                samples.iter().map(|(x, y)| (*x, *y)),
                &BLUE,
            ))?;

            chart.draw_series(
                samples
                    .iter()
                    .map(|(x, y)| Circle::new((*x, *y), 3, BLUE.filled())),
            )?;
            Ok(())
        }
    }
}

use gtk::glib;

glib::wrapper! {
    pub struct Plot(ObjectSubclass<imp::Plot>)
        @extends gtk::Widget,
        @implements gtk::Buildable, gtk::ConstraintTarget, gtk::Accessible;
}

impl Plot {
    pub fn new() -> Self {
        glib::Object::new()
    }
}
