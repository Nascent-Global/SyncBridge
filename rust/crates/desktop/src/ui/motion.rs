//! Movement that can turn around halfway without jumping.

use std::time::{Duration, Instant};

use gpui::Window;

/// Something that moves between off (0) and on (1).
pub struct Motion {
    is_on: bool,
    /// Where it was when it last changed direction.
    from: f32,
    since: Instant,
    duration: Duration,
}

impl Motion {
    pub fn new(is_on: bool, duration: Duration) -> Self {
        Self {
            is_on,
            from: if is_on { 1. } else { 0. },
            since: Instant::now(),
            duration,
        }
    }

    pub fn set(&mut self, is_on: bool) {
        if self.is_on != is_on {
            self.from = self.position();
            self.is_on = is_on;
            self.since = Instant::now();
        }
    }

    /// Goes there without moving.
    pub fn jump(&mut self, is_on: bool) {
        *self = Self::new(is_on, self.duration);
    }

    /// Where it is now, from 0 to 1. Asks for another frame while it's moving.
    pub fn follow(&self, window: &Window, cx: &gpui::App) -> f32 {
        let end = if self.is_on { 1. } else { 0. };
        if cx.reduce_motion() {
            return end;
        }
        let position = self.position();
        if position != end {
            window.request_animation_frame();
        }
        glide(position)
    }

    fn position(&self) -> f32 {
        let moved = self.since.elapsed().as_secs_f32() / self.duration.as_secs_f32();
        let position = if self.is_on {
            self.from + moved
        } else {
            self.from - moved
        };
        position.clamp(0., 1.)
    }
}

/// Starts and ends gently, like something with weight.
fn glide(t: f32) -> f32 {
    t * t * t * (t * (t * 6. - 15.) + 10.)
}

/// The part of a movement between `start` and `end`, stretched to go from 0 to 1.
pub fn during(progress: f32, start: f32, end: f32) -> f32 {
    ((progress - start) / (end - start)).clamp(0., 1.)
}

pub fn between(from: f32, to: f32, progress: f32) -> f32 {
    from + (to - from) * progress
}

/// Something pulled towards a place that can change at any time. It keeps its speed when that
/// happens, so it never jumps.
pub struct Spring {
    position: f32,
    speed: f32,
    target: f32,
    at: Instant,
}

impl Spring {
    pub fn new(position: f32) -> Self {
        Self {
            position,
            speed: 0.,
            target: position,
            at: Instant::now(),
        }
    }

    /// Pulls it towards `target`, and says where it is now. Asks for another frame while it moves.
    pub fn pull(&mut self, target: f32, window: &Window, cx: &gpui::App) -> f32 {
        const STIFFNESS: f32 = 150.;
        /// Just enough to not swing back.
        const DAMPING: f32 = 22.;
        const STEP: f32 = 1. / 240.;

        if self.is_resting() {
            self.at = Instant::now();
        }
        self.target = target;
        if cx.reduce_motion() {
            (self.position, self.speed) = (target, 0.);
        }
        // After a pause, go on from where it was instead of catching up.
        let mut left = self.at.elapsed().as_secs_f32().min(0.05);
        self.at = Instant::now();
        while left > 0. {
            let step = left.min(STEP);
            let pull = (self.target - self.position) * STIFFNESS - self.speed * DAMPING;
            self.speed += pull * step;
            self.position += self.speed * step;
            left -= step;
        }
        if self.is_resting() {
            (self.position, self.speed) = (self.target, 0.);
        } else {
            window.request_animation_frame();
        }
        self.position
    }

    /// How fast it's going, per second.
    pub fn speed(&self) -> f32 {
        self.speed
    }

    fn is_resting(&self) -> bool {
        (self.target - self.position).abs() < 0.0005 && self.speed.abs() < 0.005
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_around_does_not_jump() {
        let mut motion = Motion::new(false, Duration::from_secs(10));
        assert_eq!(motion.position(), 0.);
        motion.set(true);
        motion.since -= Duration::from_secs(4);
        let before = motion.position();
        motion.set(false);
        assert!((motion.position() - before).abs() < 0.01);
        motion.since -= Duration::from_secs(10);
        assert_eq!(motion.position(), 0.);
    }

    #[test]
    fn glides_between_the_ends() {
        assert_eq!((glide(0.), glide(0.5), glide(1.)), (0., 0.5, 1.));
        assert_eq!((during(0.1, 0.2, 0.6), during(0.7, 0.2, 0.6)), (0., 1.));
        assert!((during(0.4, 0.2, 0.6) - 0.5).abs() < 0.001);
    }
}
