//! Whether the app drops frames while something moves. (C14)
//!
//! Start any app of the kit with `KIT_FRAMES=1`. While something moves, it says every five seconds how
//! many frames there were, how many are missing, and how long the app needed to draw one.

use egui::Context;
use std::time::Instant;

const EVERY: f32 = 5.0;

pub(crate) struct Frames {
    /// When the last frame started, if the one after it was to come right away.
    last: Option<Instant>,
    /// How long it took from one frame to the next, and how long the app drew, in seconds.
    gaps: Vec<f32>,
    draws: Vec<f32>,
}

impl Frames {
    /// Nothing, if nobody asked for it.
    pub fn new() -> Option<Self> {
        std::env::var_os("KIT_FRAMES").map(|_| Self {
            last: None,
            gaps: Vec::new(),
            draws: Vec::new(),
        })
    }

    /// Call at the start of a frame. `draw` is how long the last one took, without waiting for the
    /// screen.
    pub fn start(&mut self, draw: Option<f32>) {
        let now = Instant::now();
        if let Some(last) = self.last.replace(now) {
            self.gaps.push((now - last).as_secs_f32());
            self.draws.extend(draw);
        }
        if self.gaps.iter().sum::<f32>() >= EVERY {
            eprintln!("{}", report(&mut self.gaps, &mut self.draws));
            self.gaps.clear();
            self.draws.clear();
        }
    }

    /// Call at the end of a frame.
    pub fn end(&mut self, ctx: &Context) {
        // (if nothing moves, there is nothing to drop)
        if !ctx.has_requested_repaint() {
            self.last = None;
        }
    }
}

/// How many frames are missing. The usual time between two frames is that of the screen.
fn dropped(gaps: &[f32], usual: f32) -> usize {
    let missing = |gap: &f32| (gap / usual).round() as usize;
    gaps.iter().map(|gap| missing(gap).saturating_sub(1)).sum()
}

fn report(gaps: &mut [f32], draws: &mut [f32]) -> String {
    gaps.sort_by(f32::total_cmp);
    draws.sort_by(f32::total_cmp);
    let of = |all: &[f32], part: usize| all.get(all.len() * part / 100).copied();
    let of = |all: &[f32], part: usize| of(all, part).unwrap_or(0.0);
    let usual = of(gaps, 50).max(1e-4);
    let ms = |time: f32| time * 1000.0;
    format!(
        "{} frames at {:.0} a second, {} dropped. Longest wait {:.1} ms. Drawing took {:.1} ms, \
         99% below {:.1} ms, longest {:.1} ms.",
        gaps.len(),
        1.0 / usual,
        dropped(gaps, usual),
        ms(gaps.last().copied().unwrap_or(0.0)),
        ms(of(draws, 50)),
        ms(of(draws, 99)),
        ms(draws.last().copied().unwrap_or(0.0)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wait_for_two_frames_is_one_dropped() {
        let screen = 1.0 / 120.0;
        assert_eq!(dropped(&[screen, 1.1 * screen, 0.9 * screen], screen), 0);
        assert_eq!(dropped(&[screen, 2.0 * screen, 5.0 * screen], screen), 5);
        let (mut gaps, mut draws) = ([screen, screen, 3.0 * screen], [0.002, 0.001, 0.02]);
        let said = report(&mut gaps, &mut draws);
        assert!(
            said.starts_with("3 frames at 120 a second, 2 dropped."),
            "{said}"
        );
        assert!(said.ends_with("longest 20.0 ms."), "{said}");
    }
}
