//! A panel on the desktop with made-up content, to see the shared look and try what a panel does.
//!
//! ```text
//! cargo run --example panel --features panel                  shows it until Ctrl+C
//! cargo run --example panel --features panel -- --png a.png   draws it into a file instead
//! ```
//!
//! Also `--scale 1.5` for the file, `--corner top_left` for the window, and `--seconds 30` to
//! close it by itself. The button shakes it, and the wheel changes the bar. Its class isn't in
//! `ORDER`, so it docks beyond every app's panel.

#[cfg(windows)]
fn main() -> anyhow::Result<()> {
    demo::main()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Only Windows has the panel so far.");
}

#[cfg(windows)]
mod demo {
    use std::{
        sync::mpsc::{RecvTimeoutError, channel},
        time::{Duration, Instant},
    };

    use anyhow::{Context, Result, bail};
    use medina::panel::{
        CARD, Card, Content, DATA, Event, LABEL, Options, PADDING, Panel, ScreenCorner, Text,
        VALUE, render,
    };

    const HEIGHT: f32 = 118.0;
    const PICTURE: f32 = 44.0;
    const BAR_MIDDLE: f32 = 71.0;
    const BUTTON_MIDDLE: f32 = 95.0;
    const BUTTON: f32 = 13.0;

    #[derive(Clone, Copy, PartialEq)]
    enum Spot {
        Button,
    }

    #[derive(Clone)]
    struct Demo {
        /// How full the bar is, from 0 to 1.
        share: f32,
    }

    impl Content for Demo {
        type Spot = Spot;

        fn paint(&mut self, card: &mut Card, pointed: Option<Spot>) {
            let right = card.width() - PADDING;
            // A picture, as a cover would be.
            let size = (PICTURE * card.scale()).round();
            let area = [PADDING, PADDING, PADDING + PICTURE, PADDING + PICTURE];
            card.picture(area, 6.0, |x, y| {
                let (x, y) = (x as f32 / size, y as f32 / size);
                [
                    (43.0 + 180.0 * x) as u8,
                    (122.0 + 60.0 * y) as u8,
                    (150.0 + 90.0 * (1.0 - x)) as u8,
                ]
            });
            let beside = PADDING + PICTURE + 10.0;
            card.text(
                "Medina",
                [beside, 16.0, right, 35.0],
                Text { bold: true, ..Text::default() },
            );
            let about = "A panel on the desktop, as every app has it";
            card.text(about, [beside, 36.0, right, 55.0], Text { color: LABEL, ..Text::default() });

            let (top, bottom) = (BAR_MIDDLE - 2.0, BAR_MIDDLE + 2.0);
            card.fill([PADDING, top, right, bottom], 4.0, DATA, 0.18);
            let end = PADDING + (right - PADDING) * self.share;
            card.fill([PADDING, top, end.max(PADDING + 4.0), bottom], 4.0, DATA, 1.0);

            let x = PADDING + BUTTON;
            let button = [x - BUTTON, BUTTON_MIDDLE - BUTTON, x + BUTTON, BUTTON_MIDDLE + BUTTON];
            let color = if pointed == Some(Spot::Button) { [255; 3] } else { VALUE };
            card.fill(button, f32::MAX, color, 1.0);
            card.shape(&[(-3.5, -5.5), (-3.5, 5.5), (5.5, 0.0)], [x, BUTTON_MIDDLE], CARD);
            let line = |left: f32| [left, BUTTON_MIDDLE - 10.0, right, BUTTON_MIDDLE + 9.0];
            let label = Text { color: LABEL, ..Text::default() };
            card.text("Press to shake it", line(x + BUTTON + 8.0), label);
            let percent = format!("{:.0}%", self.share * 100.0);
            card.text(&percent, line(PADDING), Text { right: true, ..Text::default() });
        }

        fn spot(&self, x: f32, y: f32) -> Option<Spot> {
            let near = (x - PADDING - BUTTON).hypot(y - BUTTON_MIDDLE) <= BUTTON;
            near.then_some(Spot::Button)
        }
    }

    pub fn main() -> Result<()> {
        let mut args = std::env::args().skip(1);
        let (mut png, mut scale, mut corner, mut seconds) = (None, 1.0, None, None);
        while let Some(arg) = args.next() {
            let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
            match arg.as_str() {
                "--png" => png = Some(value()?),
                "--scale" => scale = value()?.parse()?,
                "--corner" => corner = Some(serde_json::from_str(&format!("\"{}\"", value()?))?),
                "--seconds" => seconds = Some(Duration::from_secs(value()?.parse()?)),
                _ => bail!("unknown argument: {arg}"),
            }
        }
        let mut demo = Demo { share: 0.62 };
        if let Some(path) = png {
            let card = render(&mut demo, HEIGHT, scale, None).context("drawing failed")?;
            std::fs::write(&path, card.png())?;
            println!("wrote {path}");
            return Ok(());
        }

        let corner: ScreenCorner = corner.unwrap_or_default();
        let options = Options { corner, pointer: true, ..Options::new("Medina panel", HEIGHT) };
        let (tell, events) = channel();
        let panel = Panel::start(options, demo.clone(), move |event| {
            let _ = tell.send(event);
        })?;
        println!("A panel in the {corner:?} corner. Ctrl+C closes it.");
        let until = seconds.map(|seconds| Instant::now() + seconds);
        loop {
            let wait = until.map_or(Duration::from_secs(3600), |until| {
                until.saturating_duration_since(Instant::now())
            });
            match events.recv_timeout(wait) {
                Ok(Event::Press { spot: Spot::Button, .. }) => panel.shake(),
                Ok(Event::Wheel(notches)) => {
                    demo.share = (demo.share + notches * 0.05).clamp(0.0, 1.0);
                    panel.show(demo.clone());
                }
                Ok(Event::Moved(corner)) => println!("moved to the {corner:?} corner"),
                Err(RecvTimeoutError::Timeout) if until.is_none() => {}
                Err(_) => return Ok(()),
            }
        }
    }
}
