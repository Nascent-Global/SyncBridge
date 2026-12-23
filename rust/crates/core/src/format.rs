//! Sizes and times as people read them.

use std::time::{Duration, SystemTime};

/// Uses powers of 1000, like Finder and most Linux file managers.
pub fn size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];

    if bytes < 1000 {
        return format!("{bytes} bytes");
    }
    let mut value = bytes as f64 / 1000.;
    let mut unit = 0;
    // 999.5 would be shown as "1000", so move up a unit first.
    while value >= 999.5 && unit < UNITS.len() - 1 {
        value /= 1000.;
        unit += 1;
    }
    let text = if value < 9.95 {
        format!("{value:.1}")
    } else {
        format!("{value:.0}")
    };
    format!("{} {}", text.trim_end_matches(".0"), UNITS[unit])
}

/// How long ago `then` was.
pub fn ago(then: SystemTime, now: SystemTime) -> String {
    let minutes = now.duration_since(then).unwrap_or(Duration::ZERO).as_secs() / 60;
    match minutes {
        0 => "Just now".into(),
        1..60 => format!("{minutes} min ago"),
        60..1440 => format!("{} hr ago", minutes / 60),
        1440..2880 => "1 day ago".into(),
        _ => format!("{} days ago", minutes / 1440),
    }
}

pub fn time_left(seconds: u64) -> String {
    match seconds {
        1 => "1 second left".into(),
        0..60 => format!("{seconds} seconds left"),
        // Round up, so it never promises too little time.
        _ => format!("{} min left", seconds.div_ceil(60)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(size(0), "0 bytes");
        assert_eq!(size(999), "999 bytes");
        assert_eq!(size(2_000), "2 KB");
        assert_eq!(size(1_440_000), "1.4 MB");
        assert_eq!(size(38_000_000), "38 MB");
        assert_eq!(size(999_999), "1 MB");
        assert_eq!(size(1_200_000_000), "1.2 GB");
    }

    #[test]
    fn times() {
        let now = SystemTime::now();
        let ago = |seconds| ago(now - Duration::from_secs(seconds), now);
        assert_eq!(ago(5), "Just now");
        assert_eq!(ago(60), "1 min ago");
        assert_eq!(ago(2 * 3600), "2 hr ago");
        assert_eq!(ago(25 * 3600), "1 day ago");
        assert_eq!(ago(72 * 3600), "3 days ago");
        // A clock set back shouldn't cause a panic.
        assert_eq!(super::ago(now + Duration::from_secs(90), now), "Just now");
    }

    #[test]
    fn remaining_time() {
        assert_eq!(time_left(1), "1 second left");
        assert_eq!(time_left(12), "12 seconds left");
        assert_eq!(time_left(61), "2 min left");
    }
}
