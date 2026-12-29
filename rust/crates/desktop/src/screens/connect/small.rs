//! What the panel under the icon asks of this screen, so that a phone can be connected from there
//! without the big window. The panel draws it in its own shape. What it says is said here, from
//! what the screen itself goes by, and every button there calls what the screen's own button
//! calls: `agree`, `refuse` and `copy_link`.

use gpui::Window;

use super::{ConnectScreen, ON_THE_SAME_WIFI, SCAN, Step, caption, has_a_page};

/// How connecting a phone stands right now.
pub struct Pairing {
    /// What the screen says: the title, and up to two lines under it.
    pub title: String,
    pub caption: String,
    /// The sentence under the title says nothing but how to connect: nothing went wrong, and
    /// nobody asks. The compact panel leaves it out then, because the line under the code
    /// says the same.
    pub is_plain: bool,
    pub what_to_do: String,
    /// While a phone asks: how far that is.
    pub step: Option<Step>,
    /// The number to compare, once there's one. It's also what an answer is about.
    pub number: Option<String>,
    /// The network can't be searched, and there's a page of settings where that's allowed.
    pub opens_settings: bool,
    /// There's a link to copy. True while it says that it was copied.
    pub link: Option<bool>,
    /// How the other way works, while a phone can find this computer and ask: "Or open
    /// SyncBridge on your phone and tap (this computer)".
    pub other_way: Option<String>,
}

impl ConnectScreen {
    /// `is_blocked` is what Permissions knows about the local network.
    pub fn pairing(&self, is_blocked: bool) -> Pairing {
        let asking = self.asking.as_ref();
        let [title, caption, what_to_do] = match asking {
            Some(asking) => asking.words(),
            None => {
                let problem = self.problem.as_deref();
                let caption = caption(self.has_network, is_blocked, self.is_paused, problem);
                [SCAN.into(), caption.into(), String::new()]
            }
        };
        let has_code = self.showing.is_some();
        let drawing = self.drawing.as_ref().filter(|_| has_code);
        Pairing {
            is_plain: asking.is_none() && caption == ON_THE_SAME_WIFI,
            title,
            caption,
            what_to_do,
            step: asking.map(|asking| asking.step()),
            number: asking.map(|asking| asking.number.clone()),
            opens_settings: opens_settings(asking.is_some(), is_blocked, has_a_page()),
            link: drawing.map(|drawing| drawing.copied.is_some()),
            other_way: self.other_way(is_blocked),
        }
    }

    /// How clear the words are that say a yes was taken: they fade in, also under "Reduce
    /// motion".
    pub fn taken(&self, window: &Window) -> f32 {
        self.taken.fade(window)
    }
}

/// Whether the button that opens the system's settings is there: while the network can't be
/// searched, on a system that has a page for it, and nobody is being connected.
fn opens_settings(is_asking: bool, is_blocked: bool, has_a_page: bool) -> bool {
    !is_asking && is_blocked && has_a_page
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_to_the_settings_is_there_when_it_helps() {
        // Not allowed to use the local network, on a Mac.
        assert!(opens_settings(false, true, true));
        // Windows has no page for it, and the sentence says so.
        assert!(!opens_settings(false, true, false));
        assert!(!opens_settings(false, false, true));
        // A phone is being connected through the code after all: its answers come first.
        assert!(!opens_settings(true, true, true));
    }
}
