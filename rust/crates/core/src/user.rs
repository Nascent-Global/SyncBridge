//! Who is using this computer.

use std::process::Command;

/// The first name from the user's account, if it has one.
pub fn first_name() -> Option<String> {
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
