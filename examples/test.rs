use libremarkable::cgmath::Point2;
use libremarkable::framebuffer::FramebufferDraw;
use libremarkable::framebuffer::cgmath::Vector2;
use libremarkable::framebuffer::common::{DISPLAYHEIGHT, DISPLAYWIDTH, color};
use serde::{Deserialize, Serialize};

use armrest::app;
use armrest::app::{Applet, Component};
use armrest::ui::canvas::{Canvas, Fragment};
use armrest::ui::{View, Widget};

const PIXELS_PER_INCH: i32 = 226;
const PIXELS_PER_QUARTER_INCH: i32 = PIXELS_PER_INCH / 4;

#[derive(Hash)]
struct Grid;

impl Fragment for Grid {
    fn draw(&self, canvas: &mut Canvas) {
        fn round_down(coord: i32) -> i32 {
            (coord / PIXELS_PER_QUARTER_INCH) * PIXELS_PER_QUARTER_INCH
        }
        fn round_up(coord: i32) -> i32 {
            (1 + ((coord - 1) / PIXELS_PER_QUARTER_INCH)) * PIXELS_PER_QUARTER_INCH
        }
        let bounds = canvas.bounds();
        let x_lo = round_down(bounds.top_left.x);
        let x_hi = round_up(bounds.bottom_right.x);
        for x in (x_lo..=x_hi).step_by(PIXELS_PER_QUARTER_INCH as usize) {
            canvas.framebuffer().draw_line(
                Point2::new(x, bounds.top_left.y),
                Point2::new(x, bounds.bottom_right.y),
                1,
                color::GRAY(128),
            );
        }
        let y_lo = round_up(bounds.top_left.y);
        let y_hi = round_up(bounds.bottom_right.y);
        for y in (y_lo..=y_hi).step_by(PIXELS_PER_QUARTER_INCH as usize) {
            canvas.framebuffer().draw_line(
                Point2::new(bounds.top_left.x, y),
                Point2::new(bounds.bottom_right.x, y),
                1,
                color::GRAY(128),
            );
        }
    }
}

#[derive(Serialize, Deserialize)]
struct TestApp;

impl Widget for TestApp {
    type Message = ();

    fn size(&self) -> Vector2<i32> {
        Vector2::new(DISPLAYWIDTH as i32, DISPLAYHEIGHT as i32)
    }

    fn render(&self, mut view: View<()>) {
        view.handlers().on_tap(());
        view.draw(&Grid);
    }
}

impl Applet for TestApp {
    type Upstream = ();

    fn update(&mut self, _: Self::Message) -> Option<()> {
        std::process::exit(0);
    }
}

fn main() {
    env_logger::init();

    let mut app = app::App::new();

    let widget = TestApp;

    app.run(&mut Component::new(widget))
}
