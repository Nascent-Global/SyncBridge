//! What the small windows ask of the Files screen. They show a few of the same files: the bubble
//! under the menu bar icon, and the window for files handed in from outside.

use std::path::PathBuf;

use gpui::Context;
use syncbridge_core::{Direction, Status, Transfer};

use super::{FilesScreen, Whereabouts};

impl FilesScreen {
    /// Queues what was handed in from outside the window. Returns what the list calls each of
    /// them, oldest first. What can't be sent isn't among them.
    pub fn add_from_outside(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) -> Vec<u64> {
        let first = self.next_id;
        self.add(paths, cx);
        (first..self.next_id).collect()
    }

    /// Sends a file once more if it failed.
    pub fn try_again(&mut self, id: u64, cx: &mut Context<Self>) {
        let has_failed = |file: &Transfer| matches!(file.status, Status::Failed { .. });
        if self.transfer(id).is_some_and(has_failed) {
            self.retry(id, cx);
        }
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

    /// What to say about the phone.
    pub fn whereabouts(&self) -> Whereabouts {
        self.presence.whereabouts()
    }

    /// Whether something can be sent right now, though it may not arrive.
    pub fn is_connected(&self) -> bool {
        self.presence.is_connected()
    }

    /// Whether files that are added now wait until it's known if the phone is here. That's so right
    /// after starting, and also in a gap that's too short to mention. It takes seconds at most.
    pub fn is_unsure(&self) -> bool {
        self.link.is_some() && !self.presence.is_settled()
    }

    /// Whether something is on its way in either direction, or about to be. Quitting would stop it.
    pub fn is_moving(&self) -> bool {
        self.transfers.iter().any(|transfer| !transfer.is_over())
    }

    /// Why the last thing that was added couldn't be sent, if it couldn't.
    pub fn send_problem(&self) -> Option<&str> {
        self.send_problem.as_deref()
    }
}
