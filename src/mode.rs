//! Permission bit parsing and formatting.

/// Mask covering the twelve standard permission bits.
pub const PERM_MASK: u32 = 0o7777;

/// Errors returned while parsing a permission specification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModeError {
    Empty,
    TooLong,
    BadDigit(char),
    OutOfRange(u32),
    BadSymbolic(String),
}

impl std::fmt::Display for ModeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModeError::Empty => write!(f, "mode specification is empty"),
            ModeError::TooLong => write!(f, "octal mode has more than four digits"),
            ModeError::BadDigit(ch) => write!(f, "not an octal digit: {}", ch),
            ModeError::OutOfRange(value) => write!(f, "mode {:o} exceeds {:o}", value, PERM_MASK),
            ModeError::BadSymbolic(spec) => write!(f, "cannot parse symbolic clause: {}", spec),
        }
    }
}

impl std::error::Error for ModeError {}

/// Parses an octal permission string such as `755` or `0755`.
pub fn parse_octal(raw: &str) -> Result<u32, ModeError> {
    let text = raw.trim();
    if text.is_empty() {
        return Err(ModeError::Empty);
    }
    if text.len() > 4 {
        return Err(ModeError::TooLong);
    }
    let mut value = 0u32;
    for ch in text.chars() {
        let digit = ch.to_digit(8).ok_or(ModeError::BadDigit(ch))?;
        value = value * 8 + digit;
    }
    if value > PERM_MASK {
        return Err(ModeError::OutOfRange(value));
    }
    Ok(value)
}

/// Renders a mode as four octal digits.
pub fn to_octal(mode: u32) -> String {
    format!("{:04o}", mode & PERM_MASK)
}

/// Renders a mode in `ls -l` style, honouring setuid, setgid and sticky bits.
pub fn to_rwx(mode: u32) -> String {
    let mode = mode & PERM_MASK;
    let mut out = String::with_capacity(9);
    out.push_str(&triplet(mode, 0o400, 0o200, 0o100, 0o4000, 's'));
    out.push_str(&triplet(mode, 0o040, 0o020, 0o010, 0o2000, 's'));
    out.push_str(&triplet(mode, 0o004, 0o002, 0o001, 0o1000, 't'));
    out
}

fn triplet(mode: u32, read: u32, write: u32, exec: u32, special: u32, mark: char) -> String {
    let mut out = String::with_capacity(3);
    out.push(if mode & read != 0 { 'r' } else { '-' });
    out.push(if mode & write != 0 { 'w' } else { '-' });
    let executable = mode & exec != 0;
    if mode & special != 0 {
        out.push(if executable { mark } else { mark.to_ascii_uppercase() });
    } else {
        out.push(if executable { 'x' } else { '-' });
    }
    out
}

/// Collects short human readable notes for unusual permission bits.
pub fn warnings(mode: u32) -> Vec<&'static str> {
    let mode = mode & PERM_MASK;
    let mut found = Vec::new();
    if mode & 0o002 != 0 {
        found.push("world writable");
    }
    if mode & 0o4000 != 0 {
        found.push("setuid bit set");
    }
    if mode & 0o2000 != 0 {
        found.push("setgid bit set");
    }
    if mode & 0o1000 != 0 {
        found.push("sticky bit set");
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_three_and_four_digit_octal() {
        assert_eq!(parse_octal("755"), Ok(0o755));
        assert_eq!(parse_octal("0755"), Ok(0o755));
        assert_eq!(parse_octal(" 640 "), Ok(0o640));
    }

    #[test]
    fn rejects_bad_octal() {
        assert_eq!(parse_octal(""), Err(ModeError::Empty));
        assert_eq!(parse_octal("07555"), Err(ModeError::TooLong));
        assert_eq!(parse_octal("08"), Err(ModeError::BadDigit('8')));
    }

    #[test]
    fn formats_rwx_with_special_bits() {
        assert_eq!(to_rwx(0o755), "rwxr-xr-x");
        assert_eq!(to_rwx(0o4755), "rwsr-xr-x");
        assert_eq!(to_rwx(0o1644), "rw-r--r-T");
    }

    #[test]
    fn octal_round_trip() {
        let mode = parse_octal("0640").expect("valid octal");
        assert_eq!(to_octal(mode), "0640");
    }

    #[test]
    fn flags_world_writable_modes() {
        assert!(warnings(0o666).contains(&"world writable"));
        assert!(warnings(0o644).is_empty());
    }
}
