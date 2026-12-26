//! What the small windows ask of the Files screen. They show a few of the same files: the bubble
//! under the menu bar icon, and the window for files handed in from outside.

use std::path::PathBuf;

use gpui::Context;
use syncbridge_core::{Direction, Transfer};

use super::FilesScreen;

impl FilesScreen {
    /// Queues what was handed in from outside the window. Returns what the list calls each of
    /// them, oldest first. What can't be sent isn't among them.
    pub fn add_from_outside(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) -> Vec<u64> {
        let first = self.next_id;
        self.add(paths, cx);
        (first..self.next_id).collect()
    }

    /// `None` once it was taken off the list.
    pub fn transfer(&self, id: u64) -> Option<&Transfer> {
        self.transfers.iter().find(|transfer| transfer.id == id)
    }

    /// What to show when the phone has just offered something: the question, or without one what's
    /// arriving. If that's already over, it's still the newest thing from the phone.
    pub fn news(&self) -> Option<&Transfer> {
        let newest = || self.all(Direction::FromPhone).next();
        self.offer().or_else(|| self.arriving()).or_else(newest)
    }

    pub fn has_phone(&self) -> bool {
        self.phone.is_some()
    }

    /// Whether the phone is connected right now. While it isn't, files fail right away.
    pub fn is_phone_here(&self) -> bool {
        self.link.is_some() && self.away_since.is_none()
    }

    /// Away for long enough to say so. Right after starting, and in a short gap, it's neither
    /// here nor away yet.
    pub fn is_phone_away(&self) -> bool {
        self.is_away
    }

    /// Why the last thing that was added couldn't be sent, if it couldn't.
    pub fn send_problem(&self) -> Option<&str> {
        self.send_problem.as_deref()
    }
}
