//! The stored UnifiedPush registration of each session.
//!
//! The endpoint is the pushkey of the session's pusher, so it is needed to
//! delete the pusher after a restart; the distributor is needed to unregister
//! from it after the user chose another one.

use std::{cell::RefCell, collections::HashMap, path::PathBuf};

use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::utils::DataType;

/// The name of the file that stores the registration of each session.
const ENDPOINTS_FILE: &str = "unifiedpush-endpoints.json";

/// The stored registration of a session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "StoredRegistration")]
pub(super) struct Registration {
    /// The endpoint, the pushkey of the pusher on the homeserver.
    pub(super) endpoint: String,
    /// The bus name of the distributor that gave the endpoint, if known.
    ///
    /// Unknown for registrations stored before Nuntius let the user choose
    /// the distributor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) distributor: Option<String>,
}

/// A registration as stored on disk, in the current or the first format.
#[derive(Deserialize)]
#[serde(untagged)]
enum StoredRegistration {
    /// The first format: only the endpoint.
    Endpoint(String),
    /// The current format.
    Registration {
        endpoint: String,
        #[serde(default)]
        distributor: Option<String>,
    },
}

impl From<StoredRegistration> for Registration {
    fn from(stored: StoredRegistration) -> Self {
        match stored {
            StoredRegistration::Endpoint(endpoint) => Self {
                endpoint,
                distributor: None,
            },
            StoredRegistration::Registration {
                endpoint,
                distributor,
            } => Self {
                endpoint,
                distributor,
            },
        }
    }
}

thread_local! {
    /// The registration of each session, by session ID, loaded on first use.
    static REGISTRATIONS: RefCell<Option<HashMap<String, Registration>>> =
        const { RefCell::new(None) };
}

/// The stored registration of the session with the given ID.
pub(super) fn get(session_id: &str) -> Option<Registration> {
    with_registrations(|registrations| registrations.get(session_id).cloned())
}

/// Store the registration of the session with the given ID.
pub(super) fn store(session_id: &str, registration: Registration) {
    with_registrations(|registrations| {
        registrations.insert(session_id.to_owned(), registration);
        save(registrations);
    });
}

/// Remove the registration of the session with the given ID.
pub(super) fn remove(session_id: &str) {
    with_registrations(|registrations| {
        if registrations.remove(session_id).is_some() {
            save(registrations);
        }
    });
}

/// Run the given function with the stored registrations, loading them first
/// if needed.
fn with_registrations<T>(f: impl FnOnce(&mut HashMap<String, Registration>) -> T) -> T {
    REGISTRATIONS.with_borrow_mut(|registrations| {
        let registrations = registrations.get_or_insert_with(|| {
            std::fs::read(path())
                .ok()
                .and_then(|data| parse(&data))
                .unwrap_or_default()
        });
        f(registrations)
    })
}

/// Parse the stored registrations.
fn parse(data: &[u8]) -> Option<HashMap<String, Registration>> {
    serde_json::from_slice(data).ok()
}

/// Write the given registrations to disk.
fn save(registrations: &HashMap<String, Registration>) {
    let path = path();
    let result = serde_json::to_vec(registrations)
        .map_err(std::io::Error::other)
        .and_then(|data| {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&path, data)
        });

    if let Err(error) = result {
        warn!("Could not store UnifiedPush endpoints: {error}");
    }
}

/// The path of the file that stores the registrations.
fn path() -> PathBuf {
    DataType::Persistent.dir_path().join(ENDPOINTS_FILE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_first_format() {
        // Written by Nuntius up to 0.4.0: session ID to endpoint.
        let registrations =
            parse(br#"{"ABCDEFGHIJ":"https://unifiedpush.kde.org/upTopic123?up=1"}"#).unwrap();
        assert_eq!(
            registrations["ABCDEFGHIJ"],
            Registration {
                endpoint: "https://unifiedpush.kde.org/upTopic123?up=1".to_owned(),
                distributor: None,
            }
        );
    }

    #[test]
    fn current_format_round_trip() {
        let mut registrations = HashMap::new();
        registrations.insert(
            "ABCDEFGHIJ".to_owned(),
            Registration {
                endpoint: "https://unifiedpush.kde.org/upTopic123?up=1".to_owned(),
                distributor: Some("org.unifiedpush.Distributor.kde".to_owned()),
            },
        );
        let data = serde_json::to_vec(&registrations).unwrap();
        assert_eq!(parse(&data).unwrap(), registrations);
    }
}
