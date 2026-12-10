//! # `prefkeys` — preference keys that know nothing of the program
//!
//! The answer every preference group gives about one `key = value` line, and
//! the groups whose values are plain words and numbers.

pub mod modelstart;
pub mod modelview;
pub mod settingstext;
pub mod walkeye;

/// What a group did with a `key = value` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyOutcome {
    /// Not a key this group owns. The caller must keep looking.
    NotMine,
    /// Read and stored.
    Accepted,
    /// One of the group's, and the value could not be read: the caller
    /// reports it and the field keeps its default.
    BadValue,
}

/// A feature crate's answer: `None` is not its key, `Some(false)` a value it
/// could not read.
impl From<Option<bool>> for KeyOutcome {
    fn from(read: Option<bool>) -> Self {
        read.map_or(Self::NotMine, |ok| {
            if ok { Self::Accepted } else { Self::BadValue }
        })
    }
}
