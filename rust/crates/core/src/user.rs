//! Who is using this computer.

use std::process::Command;

/// The first name from the user's account, if it has one.
pub fn first_name() -> Option<String> {
    // Windows has no short way to ask for it, and an account's name is often not a person's.
    if cfg!(windows) {
        return None;
    }
    let output = if cfg!(target_os = "macos") {
        Command::new("id").arg("-F").output()
    } else {
        let user = std::env::var("USER").ok()?;
        Command::new("getent").args(["passwd", &user]).output()
    };
    let output = String::from_utf8(output.ok()?.stdout).ok()?;

    if cfg!(target_os = "macos") {
        first_name_in(&output)
    } else {
        // name:password:uid:gid:Full Name,room,phone:home:shell
        first_name_in(output.split(':').nth(4)?.split(',').next()?)
    }
}

/// What kind of computer this is.
pub fn computer_model() -> &'static str {
    if cfg!(target_os = "macos") {
        "Mac"
    } else if cfg!(windows) {
        "Windows computer"
    } else {
        "Linux computer"
    }
}

/// What this computer is called, to show on the phone.
pub fn computer_name() -> String {
    let name = if cfg!(target_os = "macos") {
        let output = Command::new("scutil")
            .args(["--get", "ComputerName"])
            .output();
        output
            .ok()
            .and_then(|output| String::from_utf8(output.stdout).ok())
    } else if cfg!(windows) {
        std::env::var("COMPUTERNAME").ok()
    } else {
        std::fs::read_to_string("/etc/hostname").ok()
    };
    match name.as_deref().map(str::trim) {
        Some(name) if !name.is_empty() => name.into(),
        _ => "Computer".into(),
    }
}

fn first_name_in(full_name: &str) -> Option<String> {
    let first = full_name.split_whitespace().next()?;
    let initial = first.chars().next()?;
    if !initial.is_lowercase() {
        return Some(first.to_owned());
    }
    // Probably a username, like "maya-costa" or "maya92".
    let name: String = first.chars().take_while(|c| c.is_alphabetic()).collect();
    Some(initial.to_uppercase().chain(name.chars().skip(1)).collect())
}

#[cfg(test)]
mod tests {
    use super::first_name_in;

    #[test]
    fn finds_first_names() {
        assert_eq!(first_name_in("Maya Costa\n").as_deref(), Some("Maya"));
        assert_eq!(first_name_in("Jean-Luc Roy").as_deref(), Some("Jean-Luc"));
        assert_eq!(first_name_in("maya-costa").as_deref(), Some("Maya"));
        assert_eq!(first_name_in("élodie92").as_deref(), Some("Élodie"));
        assert_eq!(first_name_in(" \n"), None);
    }
}
