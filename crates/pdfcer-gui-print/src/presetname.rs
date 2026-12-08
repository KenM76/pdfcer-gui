//! The names a saved print setting may take: what a file name can hold.

/// Characters no Windows file name may hold.
const FORBIDDEN: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
/// The longest name accepted, in characters.
pub const MAX_NAME: usize = 80;

/// Why a name cannot be a preset's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameRefusal {
    Empty,
    TooLong,
    /// A character a file name cannot hold.
    Forbidden(char),
    /// Ends in a dot or a space, which Windows strips.
    BadEnd,
}

/// The name, trimmed, if a preset may be saved under it.
pub fn check_name(name: &str) -> Result<&str, NameRefusal> {
    let name = name.trim();
    if name.is_empty() {
        return Err(NameRefusal::Empty);
    }
    if name.chars().count() > MAX_NAME {
        return Err(NameRefusal::TooLong);
    }
    if let Some(c) = name
        .chars()
        .find(|c| FORBIDDEN.contains(c) || c.is_control())
    {
        return Err(NameRefusal::Forbidden(c));
    }
    if name.ends_with('.') {
        return Err(NameRefusal::BadEnd);
    }
    Ok(name)
}
