//! Log lines with a timestamp: `HH:MM:SS.mmm`, in UTC.

use std::time::{SystemTime, UNIX_EPOCH};

/// The current time of day as `HH:MM:SS.mmm`, in UTC.
pub fn now() -> String {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let secs = d.as_secs() % 86_400;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60,
        d.subsec_millis()
    )
}

/// The width of the tag column: `[spellcraft]`, the longest tag.
const TAG_WIDTH: usize = 12;

/// A full log line: the time, then the `[tag]` padded to the same width, then the message.
/// Lines without a tag are indented to line up with the others.
pub fn line(msg: &str) -> String {
    let (tag, rest) = match msg.strip_prefix('[').and_then(|m| m.find(']').map(|i| (i, m))) {
        Some((i, m)) => (format!("[{:<width$}]", &m[..i], width = TAG_WIDTH - 2), &m[i + 1..]),
        None => (String::new(), msg),
    };
    format!("{} {:<TAG_WIDTH$} {}", now(), tag, rest.trim_start())
}

/// Prints a line with the time and a padded tag. Use it in place of `println!`.
#[macro_export]
macro_rules! log_line {
    ($($arg:tt)*) => {
        println!("{}", $crate::log::line(&format!($($arg)*)))
    };
}

/// Like `log_line!`, but to stderr.
#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {
        eprintln!("{}", $crate::log::line(&format!($($arg)*)))
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn tags_are_padded_to_one_width() {
        let tagged = super::line("[debug] x");
        let server = super::line("[spellcraft] y");
        let untagged = super::line("op anophox");
        // The message starts in the same column for each kind of line.
        let column = |l: &str| l.find(|c: char| c == 'x' || c == 'y' || c == 'o').unwrap();
        assert_eq!(column(&tagged), column(&server));
        assert_eq!(column(&tagged), column(&untagged));
    }

    #[test]
    fn timestamps_are_hours_minutes_seconds_millis() {
        let t = super::now();
        let b = t.as_bytes();
        assert_eq!(t.len(), 12, "{t}");
        assert_eq!(b[2], b':');
        assert_eq!(b[5], b':');
        assert_eq!(b[8], b'.');
        assert!(t.chars().enumerate().all(|(i, c)| matches!(i, 2 | 5 | 8) || c.is_ascii_digit()), "{t}");
    }
}
