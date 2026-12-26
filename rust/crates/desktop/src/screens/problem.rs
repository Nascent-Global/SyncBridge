//! What went wrong, in words for the person looking: what happened, and what to do next.

use std::io::ErrorKind;

use syncbridge_core::net::Error;

/// What was being done when it went wrong. The same error means something else for a file than for
/// a phone that's being connected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum During {
    /// Connecting a phone for the first time.
    Pairing,
    /// Staying in touch with the phone that's connected.
    Listening,
    Sending,
    Receiving,
    /// Remembering something on this computer.
    Saving,
}

/// The one place where an error becomes words. `phone` is what the phone is called, or "Your
/// phone", because it always comes first. In a list there's only room for one line, so what
/// happened comes before what to do.
pub fn words(error: impl Into<Error>, during: During, phone: &str) -> String {
    use During::{Pairing, Receiving, Sending};

    // The phone has no button to try again with, so a file is sent once more from there.
    let again = if during == Receiving {
        "Send it again"
    } else {
        "Try again"
    };
    match error.into() {
        Error::Io(error) => on_this_computer(&error, during),
        // The details are for people who write networks.
        Error::Connection(_) => format!("Lost the connection. {again}"),
        Error::NoAnswer if during == Pairing => {
            format!("{phone} didn’t answer. Open SyncBridge on it, then try again")
        }
        Error::NoAnswer => format!("{phone} didn’t answer. {again}"),
        Error::BadCode => "That code doesn’t work any more. Scan the one that’s here now".into(),
        Error::CodeExpired => "That code was too old. Scan the one that’s here now".into(),
        Error::NotTrusted if during == Pairing => {
            format!("{phone} couldn’t show that it’s the same phone. Try again")
        }
        Error::NotTrusted => {
            format!("{phone} doesn’t know this computer. Disconnect it, then connect it again")
        }
        Error::Away => format!("{phone} is away"),
        Error::Declined if during == Pairing => {
            format!("{phone} said no. Nothing was connected, and you can try again")
        }
        Error::Declined => format!("{phone} said no"),
        Error::Cancelled => format!("{phone} stopped it"),
        Error::FileChanged => "It changed while it was being sent. Try again".into(),
        // The phone only says that it doesn't have it. Often that's because it's full.
        Error::Damaged if during == Sending => {
            format!("{phone} couldn’t save it. Check that it has room, then try again")
        }
        Error::Damaged => format!("It was damaged on the way. {again}"),
        Error::BadMessage => {
            format!("{phone} said something unexpected. Update SyncBridge on both")
        }
    }
}

/// Something on this computer didn't work: a file, the disk, or its network.
fn on_this_computer(error: &std::io::Error, during: During) -> String {
    use During::{Listening, Pairing, Receiving, Saving, Sending};

    // What `core` says about a folder that can't be sent.
    let said = error.to_string();
    let about_folder = match said.as_str() {
        "That folder is empty" => Some("It’s empty. Put something in it first"),
        "That folder has too many files" => Some("It has too many files. Send it in parts"),
        "That folder has no name" => Some("That can’t be sent. Choose a folder in it"),
        "Only files can be sent" => Some("Only files and folders can be sent"),
        said if said.starts_with("This path is too long") => {
            Some("A name in it is too long. Make it shorter, then try again")
        }
        _ => None,
    };
    if let Some(words) = about_folder.filter(|_| during == Sending) {
        return words.into();
    }

    let words = match (error.kind(), during) {
        // Nobody can tell which program it is, only that the port is taken.
        (ErrorKind::AddrInUse, _) => {
            "Another program is using SyncBridge’s port. If SyncBridge is open twice, quit one, \
             then try again"
        }
        (
            ErrorKind::NetworkDown
            | ErrorKind::NetworkUnreachable
            | ErrorKind::HostUnreachable
            | ErrorKind::AddrNotAvailable,
            _,
        ) => "This computer isn’t on a network. Connect it to Wi-Fi, then try again",

        (ErrorKind::NotFound, Sending) => "It isn’t where it was. Drop it here again",
        (ErrorKind::PermissionDenied, Sending) => "It can’t be opened. Check its permissions",
        (_, Sending) => "It can’t be read. Check that it opens",

        (ErrorKind::StorageFull | ErrorKind::QuotaExceeded, Receiving) => {
            "This computer is full. Make room, then send it again"
        }
        (ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem, Receiving) => {
            "It can’t be saved. Check the permissions of Downloads/SyncBridge"
        }
        (_, Receiving) => "It couldn’t be saved. Send it again",

        (ErrorKind::StorageFull | ErrorKind::QuotaExceeded, _) => {
            "This computer is full. Make room, then try again"
        }
        (ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem, _) => {
            "SyncBridge can’t save its own files. Check their permissions"
        }
        // A damaged list of phones is put aside when the app starts, so this helps with that one.
        (ErrorKind::InvalidData, _) => {
            "A file of SyncBridge’s own is damaged. Quit, and open it again"
        }
        // Nothing but our own sentences gets here with words of its own (`startup.rs`).
        (ErrorKind::Other, Saving) if error.raw_os_error().is_none() => return said,
        (_, Saving) => "This computer couldn’t save that. Try again",
        (_, Pairing) => "This computer couldn’t start connecting. Try again",
        (_, Listening) => "This computer couldn’t start listening. Try again",
    };
    words.into()
}

#[cfg(test)]
mod tests {
    use std::io;

    use syncbridge_core::net::FolderToSend;

    use super::*;

    const PHONE: &str = "Zoë’s phone";
    const ALL: [During; 5] = [
        During::Pairing,
        During::Listening,
        During::Sending,
        During::Receiving,
        During::Saving,
    ];

    /// One of each. A new kind doesn't get in here by itself, but it doesn't compile without
    /// words either.
    fn all_kinds() -> Vec<Error> {
        vec![
            Error::Io(io::Error::from_raw_os_error(5)),
            Error::Connection("aborted by peer: the application closed it".into()),
            Error::NoAnswer,
            Error::BadCode,
            Error::CodeExpired,
            Error::NotTrusted,
            Error::Away,
            Error::Declined,
            Error::Cancelled,
            Error::FileChanged,
            Error::Damaged,
            Error::BadMessage,
        ]
    }

    #[test]
    fn nothing_technical_reaches_the_screen() {
        for during in ALL {
            for error in all_kinds() {
                let raw = error.to_string();
                let words = words(error, during, PHONE);
                assert!(
                    !words.contains("os error") && !words.contains("other device"),
                    "{words}"
                );
                assert_ne!(words, raw, "{during:?}");
                // As plain as the rest of the app: no full stop at the end, and curly quotes.
                assert!(!words.ends_with('.') && !words.contains('\''), "{words}");
            }
        }
    }

    #[test]
    fn says_what_happened_and_what_to_do() {
        use During::{Pairing, Receiving, Sending};
        let says = |error, during| words(error, during, PHONE);

        let lost = || Error::Connection("timed out".into());
        assert_eq!(says(lost(), Sending), "Lost the connection. Try again");
        assert_eq!(
            says(lost(), Receiving),
            "Lost the connection. Send it again"
        );
        assert_eq!(says(Error::Away, Sending), "Zoë’s phone is away");
        assert_eq!(says(Error::Declined, Sending), "Zoë’s phone said no");
        assert_eq!(
            says(Error::Declined, Pairing),
            "Zoë’s phone said no. Nothing was connected, and you can try again"
        );
        assert_eq!(says(Error::Cancelled, Receiving), "Zoë’s phone stopped it");
        assert_eq!(
            says(Error::NoAnswer, Pairing),
            "Zoë’s phone didn’t answer. Open SyncBridge on it, then try again"
        );
        // The phone couldn't save it, or this computer got something else than was sent.
        assert_eq!(
            says(Error::Damaged, Sending),
            "Zoë’s phone couldn’t save it. Check that it has room, then try again"
        );
        assert_eq!(
            says(Error::Damaged, Receiving),
            "It was damaged on the way. Send it again"
        );
    }

    #[test]
    fn a_taken_port_does_not_claim_to_know_who_has_it() {
        let taken = words(
            io::Error::from(ErrorKind::AddrInUse),
            During::Listening,
            PHONE,
        );
        assert_eq!(
            taken,
            "Another program is using SyncBridge’s port. If SyncBridge is open twice, quit one, \
             then try again"
        );
    }

    #[test]
    fn a_problem_with_a_file_depends_on_where_it_was_going() {
        let says = |kind, during| words(io::Error::from(kind), during, PHONE);
        assert_eq!(
            says(ErrorKind::NotFound, During::Sending),
            "It isn’t where it was. Drop it here again"
        );
        assert_eq!(
            says(ErrorKind::StorageFull, During::Receiving),
            "This computer is full. Make room, then send it again"
        );
        assert_eq!(
            says(ErrorKind::StorageFull, During::Saving),
            "This computer is full. Make room, then try again"
        );
        // What the app says about itself is already in plain words.
        let own = io::Error::other("SyncBridge is in a folder whose name can’t be written down");
        assert_eq!(
            words(own, During::Saving, PHONE),
            "SyncBridge is in a folder whose name can’t be written down"
        );
    }

    /// The words depend on what `core` says, so this asks it.
    #[test]
    fn an_empty_folder_says_so() {
        let folder = std::env::temp_dir().join(format!("syncbridge-empty-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let error = FolderToSend::look_through(&folder).err().unwrap();
        assert_eq!(
            words(error, During::Sending, PHONE),
            "It’s empty. Put something in it first"
        );
        std::fs::remove_dir(&folder).unwrap();

        let gone = FolderToSend::look_through(&folder).err().unwrap();
        assert_eq!(
            words(gone, During::Sending, PHONE),
            "It isn’t where it was. Drop it here again"
        );
    }
}
