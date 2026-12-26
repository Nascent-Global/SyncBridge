//! Whether copied text is a web address that may get an "Open" button. The text comes from another
//! device, so whatever could show one place and lead to another is left out. The phone goes by the
//! same rule (`WebAddress.kt`): a change to one is a change to both.

/// Longer than any address someone would copy to open it.
const LONGEST: usize = 2_000;
/// A longer name doesn't fit on a card, and then its end, which is what counts, is out of sight.
const LONGEST_HOST: usize = 60;

/// The address to open, if the text is one and nothing else, apart from space around it. Only
/// ordinary letters and signs get through: no space or line break, nothing that can't be seen or
/// that turns the text around, and no letter that only looks like another one.
pub fn web_address(text: &str) -> Option<String> {
    let address = text.trim();
    let is_ordinary =
        |letter: char| letter.is_ascii_alphanumeric() || "-._~:/?#[]@!$&'()*+,;=%".contains(letter);
    if address.len() > LONGEST || !address.chars().all(is_ordinary) {
        return None;
    }
    let (scheme, rest) = address.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if !matches!(scheme.as_str(), "http" | "https") {
        return None;
    }
    let place = rest.split(['/', '?', '#']).next()?;
    let (host, port) = match place.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (place, None),
    };
    (is_host(host) && port.is_none_or(is_port)).then(|| format!("{scheme}://{rest}"))
}

fn is_port(text: &str) -> bool {
    let is_number = !text.is_empty() && text.len() <= 5 && text.bytes().all(|c| c.is_ascii_digit());
    is_number && text.parse::<u16>().is_ok_and(|port| port > 0)
}

/// Names with dots between, or four numbers. Nothing in front of the host gets through here:
/// "https://bank.example@evil.example" goes to evil.example.
fn is_host(host: &str) -> bool {
    let is_name = |part: &str| {
        !part.is_empty()
            && !part.starts_with('-')
            && !part.ends_with('-')
            && part.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
    };
    if host.len() > LONGEST_HOST || !host.split('.').all(is_name) {
        return false;
    }
    let ends_in_number = host
        .rsplit('.')
        .next()
        .is_some_and(|last| last.starts_with(|first: char| first.is_ascii_digit()));
    // Browsers read "2130706433" and "0x7f.1" as numbers in disguise. Only the usual way of
    // writing them passes, which is also the only one that Rust reads.
    !ends_in_number || host.parse::<std::net::Ipv4Addr>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_ordinary_addresses() {
        for address in [
            "https://museu.example/visit/tickets",
            "http://museu.example",
            "https://Museu.example:8080/a?b=c#d",
            "https://museu.example?next=https://other.example/",
            // An @ after the host is only part of the page's name.
            "https://social.example/@maya",
            "https://museu.example/?mail=maya@museu.example",
            "https://xn--mnchen-3ya.example/a%20b",
            "http://192.168.1.5:3000/",
            "http://localhost:3000",
        ] {
            assert_eq!(web_address(address).as_deref(), Some(address));
        }
        // Copying often takes a line break along, and some keyboards start with a capital.
        assert_eq!(
            web_address("  HTTPS://museu.example/A \r\n").as_deref(),
            Some("https://museu.example/A")
        );
    }

    #[test]
    fn leaves_everything_else_alone() {
        for text in [
            "",
            "Rua da Bica 14, 2nd floor",
            "museu.example",
            "See https://museu.example",
            "https://museu.example and more",
            "https://museu.example\nhttps://other.example",
            "https://museu.example/\ttickets",
            // Other schemes start other programs.
            "file:///etc/passwd",
            "javascript:alert(1)",
            "javascript://museu.example/%0Aalert(1)",
            "x-apple.systempreferences://museu.example",
            "syncbridge://192.168.1.5/ab/cd",
            "ftp://museu.example",
            "//museu.example",
            "https:museu.example",
            "https:/museu.example",
            // Nowhere to go.
            "https://",
            "https:///museu.example",
            "https://?a",
            "https://:80/",
            "https://.example",
            "https://museu..example",
            "https://-museu.example",
            "https://museu.example:",
            "https://museu.example:0",
            "https://museu.example:99999",
            "https://museu.example:80:80",
        ] {
            assert_eq!(web_address(text), None, "{text}");
        }
    }

    #[test]
    fn refuses_what_leads_somewhere_else_than_it_says() {
        for text in [
            "https://bank.example@evil.example",
            "https://bank.example:443@evil.example/",
            "https://maya:secret@museu.example",
            "https://bank.example%40evil.example",
            "https://bank.example\u{FF20}evil.example",
            // For a browser the host ends at the backslash, for others at the slash.
            "https://evil.example\\@bank.example/",
            // Turns the letters around, so it reads as another address.
            "https://evil.example/\u{202E}elpmaxe.knab",
            "https://evil.example/\u{2066}bank\u{2069}",
            "https://evil.example/\u{200F}bank",
            // Can't be seen, or looks like something else.
            "https://ba\u{200B}nk.example",
            "https://bank.example\u{0}.evil.example",
            "https://bank.example\u{7F}",
            "https://bank.example\u{A0}.evil.example",
            "https://b\u{430}nk.example",
            "\u{FEFF}https://bank.example",
            // This computer, written so that nobody notices.
            "http://2130706433/",
            "http://0x7f.1/",
            "http://127.1/",
            "http://0177.0.0.1/",
            "http://1.2.3.256/",
        ] {
            assert_eq!(web_address(text), None, "{text:?}");
        }
    }

    #[test]
    fn refuses_what_nobody_would_read() {
        let page = |letters: usize| format!("https://a.example/{}", "a".repeat(letters - 18));
        assert!(web_address(&page(LONGEST)).is_some());
        assert_eq!(web_address(&page(LONGEST + 1)), None);
        let host = |letters: usize| format!("https://{}.example", "a".repeat(letters - 8));
        assert!(web_address(&host(LONGEST_HOST)).is_some());
        assert_eq!(web_address(&host(LONGEST_HOST + 1)), None);
    }
}
