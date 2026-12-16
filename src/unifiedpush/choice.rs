//! The user's choice of what Nuntius uses for push, stored in the data
//! directory.
//!
//! The choice is the same for all sessions: it picks the UnifiedPush
//! distributor of this device. The push server itself is chosen in the
//! distributor.

use std::{cell::RefCell, path::PathBuf};

use tracing::warn;

use crate::utils::DataType;

/// The name of the file that stores the choice.
const CHOICE_FILE: &str = "unifiedpush-choice";

/// What Nuntius uses for push.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum PushChoice {
    /// The first UnifiedPush distributor on the session bus, if there is one.
    #[default]
    Automatic,
    /// The UnifiedPush distributor with the given bus name.
    Distributor(String),
    /// No push.
    Off,
}

impl PushChoice {
    /// The choice stored as the given text.
    ///
    /// Unknown text reads as the default.
    fn from_stored(text: &str) -> Self {
        match text.trim() {
            "off" => Self::Off,
            name if super::distributor::is_distributor_name(name) => {
                Self::Distributor(name.to_owned())
            }
            _ => Self::Automatic,
        }
    }

    /// The choice as stored text.
    fn to_stored(&self) -> &str {
        match self {
            Self::Automatic => "automatic",
            Self::Distributor(name) => name,
            Self::Off => "off",
        }
    }
}

thread_local! {
    /// The choice, loaded on first use.
    static CHOICE: RefCell<Option<PushChoice>> = const { RefCell::new(None) };
}

/// The current choice.
pub(crate) fn get() -> PushChoice {
    CHOICE.with_borrow_mut(|choice| {
        choice
            .get_or_insert_with(|| {
                std::fs::read_to_string(path())
                    .map(|text| PushChoice::from_stored(&text))
                    .unwrap_or_default()
            })
            .clone()
    })
}

/// Store the given choice.
pub(super) fn set(choice: PushChoice) {
    let path = path();
    let result = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&path, choice.to_stored()));
    if let Err(error) = result {
        warn!("Could not store the push choice: {error}");
    }

    CHOICE.with_borrow_mut(|stored| *stored = Some(choice));
}

/// The path of the file that stores the choice.
fn path() -> PathBuf {
    DataType::Persistent.dir_path().join(CHOICE_FILE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_choice_round_trip() {
        for choice in [
            PushChoice::Automatic,
            PushChoice::Distributor("org.unifiedpush.Distributor.kde".to_owned()),
            PushChoice::Off,
        ] {
            assert_eq!(PushChoice::from_stored(choice.to_stored()), choice);
        }
    }

    #[test]
    fn unknown_stored_choice_is_automatic() {
        assert_eq!(PushChoice::from_stored(""), PushChoice::Automatic);
        assert_eq!(PushChoice::from_stored("ntfy"), PushChoice::Automatic);
        assert_eq!(
            PushChoice::from_stored("org.unifiedpush.Distributor."),
            PushChoice::Automatic
        );
        assert_eq!(PushChoice::from_stored("off\n"), PushChoice::Off);
    }
}
