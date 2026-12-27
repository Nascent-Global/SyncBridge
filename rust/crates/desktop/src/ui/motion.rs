//! Movement that can turn around halfway without jumping.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use gpui::{App, Window};

/// What the system last said about "Reduce motion", for what's drawn by a plain function and
/// has nobody to ask.
static REDUCED: AtomicBool = AtomicBool::new(false);

/// Does what the system says about "Reduce motion": with it on, nothing glides, springs or repeats.
/// The system is asked again whenever a window opens or comes to the front.
pub fn follow_reduce_motion(cx: &mut App) {
    let reduces = reduces_motion();
    REDUCED.store(reduces, Ordering::Relaxed);
    cx.set_reduce_motion(reduces);
}

/// Whether the system asked for less motion, the last time it was asked.
pub fn motion_is_reduced() -> bool {
    REDUCED.load(Ordering::Relaxed)
}

#[cfg(target_os = "macos")]
fn reduces_motion() -> bool {
    use objc2::runtime::AnyObject;

    // SAFETY: `sharedWorkspace` is a class method that takes nothing and returns an object, which
    // is checked. `accessibilityDisplayShouldReduceMotion` takes nothing and returns yes or no.
    unsafe {
        let workspace: *mut AnyObject =
            objc2::msg_send![objc2::class!(NSWorkspace), sharedWorkspace];
        workspace.as_ref().is_some_and(|workspace| {
            objc2::msg_send![workspace, accessibilityDisplayShouldReduceMotion]
        })
    }
}

/// Linux desktops each keep this somewhere else, and nothing here can ask them yet.
#[cfg(not(any(target_os = "macos", windows)))]
fn reduces_motion() -> bool {
    false
}

#[cfg(windows)]
fn reduces_motion() -> bool {
    !windows_animates()
}

/// Whether "Animation effects" is on in Windows' settings, under Accessibility. If Windows
/// doesn't say, it is. It's also built for the tests elsewhere: see `crate::windows`.
#[cfg(any(windows, test))]
fn windows_animates() -> bool {
    /// `SPI_GETCLIENTAREAANIMATION` from `winuser.h`.
    const ANIMATES: u32 = 0x1042;

    #[cfg_attr(windows, link(name = "user32"))]
    unsafe extern "system" {
        fn SystemParametersInfoW(
            what: u32,
            given: u32,
            answer: *mut std::ffi::c_void,
            tells_others: u32,
        ) -> i32;
    }

    // Windows' yes or no, which is as big as a number of 32 bits.
    let mut animates: i32 = 1;
    // SAFETY: for this question Windows writes one yes or no where it's told, and there's room
    // for that.
    let has_answered =
        unsafe { SystemParametersInfoW(ANIMATES, 0, (&raw mut animates).cast(), 0) != 0 };
    !has_answered || animates != 0
}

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

    pub fn is_on(&self) -> bool {
        self.is_on
    }

    /// Goes there without moving.
    pub fn jump(&mut self, is_on: bool) {
        *self = Self::new(is_on, self.duration);
    }

    /// Where it is now, from 0 to 1. Asks for another frame while it's moving.
    pub fn follow(&self, window: &Window, cx: &App) -> f32 {
        if cx.reduce_motion() {
            return if self.is_on { 1. } else { 0. };
        }
        self.fade(window)
    }

    /// The same for something that only gets clearer or fainter, which it also does under "Reduce
    /// motion".
    pub fn fade(&self, window: &Window) -> f32 {
        let end = if self.is_on { 1. } else { 0. };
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

/// A number on its way to another one, fast at first and then slower. Sent somewhere else halfway,
/// it goes there from wherever it is.
pub struct Glide {
    from: f32,
    to: f32,
    since: Instant,
    duration: Duration,
}

impl Glide {
    pub fn new(at: f32, duration: Duration) -> Self {
        Self {
            from: at,
            to: at,
            since: Instant::now(),
            duration,
        }
    }

    pub fn go(&mut self, to: f32) {
        if self.to != to {
            self.from = self.position();
            self.to = to;
            self.since = Instant::now();
        }
    }

    /// Goes there without moving.
    pub fn jump(&mut self, to: f32) {
        *self = Self::new(to, self.duration);
    }

    /// Where it is now.
    pub fn position(&self) -> f32 {
        if self.is_there() {
            return self.to;
        }
        let left = 1. - self.since.elapsed().as_secs_f32() / self.duration.as_secs_f32();
        between(self.to, self.from, left.max(0.).powi(3))
    }

    pub fn is_there(&self) -> bool {
        self.from == self.to || self.since.elapsed() >= self.duration
    }

    /// As if this much time went by.
    #[cfg(test)]
    pub fn pass(&mut self, time: Duration) {
        self.since -= time;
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
    pub fn pull(&mut self, target: f32, window: &Window, cx: &App) -> f32 {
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

    /// Only asks. What the answer is depends on who runs the tests.
    #[test]
    fn the_system_can_be_asked_about_motion() {
        let _ = reduces_motion();
    }

    /// With something in Windows' place that says its animations are on.
    #[cfg(not(windows))]
    #[test]
    fn windows_is_asked_whether_it_animates() {
        assert!(windows_animates());
    }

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
    fn a_glide_goes_on_from_where_it_is() {
        let mut glide = Glide::new(8., Duration::from_secs(10));
        assert!(glide.is_there());
        glide.go(0.);
        assert!((glide.position() - 8.).abs() < 0.01 && !glide.is_there());
        glide.pass(Duration::from_secs(3));
        let before = glide.position();
        assert!(before > 0. && before < 4., "most of the way comes first");
        // Somewhere else, before it got there.
        glide.go(-8.);
        assert!((glide.position() - before).abs() < 0.01);
        glide.pass(Duration::from_secs(10));
        assert_eq!((glide.position(), glide.is_there()), (-8., true));
    }

    #[test]
    fn glides_between_the_ends() {
        assert_eq!((glide(0.), glide(0.5), glide(1.)), (0., 0.5, 1.));
        assert_eq!((during(0.1, 0.2, 0.6), during(0.7, 0.2, 0.6)), (0., 1.));
        assert!((during(0.4, 0.2, 0.6) - 0.5).abs() < 0.001);
    }
}
