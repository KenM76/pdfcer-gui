//! The platform's own way to open an address outside the program. Android's
//! entry point installs one; the Windows build hands addresses over itself.

use std::sync::OnceLock;

/// What the platform supplies.
pub trait Opener: Send + Sync {
    /// Hands `address` to another app. False when no app takes it.
    fn open(&self, address: &str) -> bool;
}

static OPENER: OnceLock<Box<dyn Opener>> = OnceLock::new();

/// Installs the platform's opener. The first call wins.
pub fn install(opener: Box<dyn Opener>) {
    let _ = OPENER.set(opener);
}

/// Opens `address`: whether an app took it, or `None` where nothing is installed.
pub fn open(address: &str) -> Option<bool> {
    OPENER.get().map(|o| o.open(address))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct OnlyWeb;

    impl Opener for OnlyWeb {
        fn open(&self, address: &str) -> bool {
            address.starts_with("https:")
        }
    }

    #[test]
    fn an_installed_opener_answers_and_none_is_not_a_refusal() {
        assert_eq!(open("https://example.com"), None);
        install(Box::new(OnlyWeb));
        assert_eq!(open("https://example.com"), Some(true));
        assert_eq!(open("smb://host"), Some(false));
    }
}
