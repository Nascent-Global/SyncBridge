use syncbridge_core::{Clip, Direction, format, user};

/// One thing to try out from `core`.
pub struct Tool {
    pub name: &'static str,
    /// What to type for it.
    pub hint: &'static str,
    pub kind: Kind,
}

pub enum Kind {
    /// Turns what was typed into the lines to show.
    Text(fn(&str) -> Vec<String>),
    ShowCode,
    UseCode,
    BeFound,
    FindComputer,
    LinkAsPhone,
    LinkAsComputer,
}

pub const TOOLS: [Tool; 9] = [
    Tool {
        name: "Show pairing code",
        hint: "Press Enter to make a code",
        kind: Kind::ShowCode,
    },
    Tool {
        name: "Enter pairing code",
        hint: "Paste the code, then press Enter",
        kind: Kind::UseCode,
    },
    Tool {
        name: "Be a phone nearby",
        hint: "Press Enter, then look in the desktop app",
        kind: Kind::BeFound,
    },
    Tool {
        name: "Find a computer",
        hint: "Press Enter while the desktop app shows its code",
        kind: Kind::FindComputer,
    },
    Tool {
        name: "Phone: connect",
        hint: "Press Enter. Then drag files here to send them",
        kind: Kind::LinkAsPhone,
    },
    Tool {
        name: "Computer: connect",
        hint: "Press Enter. Quit the desktop app first",
        kind: Kind::LinkAsComputer,
    },
    Tool {
        name: "File size",
        hint: "Type a number of bytes",
        kind: Kind::Text(file_size),
    },
    Tool {
        name: "Clipboard text",
        hint: "Type some text or a link",
        kind: Kind::Text(clipboard_text),
    },
    Tool {
        name: "Your name",
        hint: "Nothing to type",
        kind: Kind::Text(your_name),
    },
];

fn file_size(input: &str) -> Vec<String> {
    if input.is_empty() {
        return vec![];
    }
    match input.trim().parse() {
        Ok(bytes) => vec![format::size(bytes)],
        Err(_) => vec!["That isn't a whole number".into()],
    }
}

fn clipboard_text(input: &str) -> Vec<String> {
    let clip = Clip {
        id: 0,
        text: input.into(),
        direction: Direction::ToPhone,
        copied_at: std::time::SystemTime::now(),
    };
    vec![
        format!("Title: {}", clip.title()),
        format!("Link:  {}", if clip.is_link() { "yes" } else { "no" }),
    ]
}

fn your_name(_: &str) -> Vec<String> {
    vec![user::first_name().unwrap_or("No name on this account".into())]
}
