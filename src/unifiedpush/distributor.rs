//! Calls to the UnifiedPush distributor on the session bus.

use gtk::{gio, glib, prelude::*};
use tracing::{debug, info, warn};

use super::PushChoice;
use crate::{APP_ID, Application};

/// The prefix of the bus names of UnifiedPush distributors.
const DISTRIBUTOR_NAME_PREFIX: &str = "org.unifiedpush.Distributor.";
/// The object path of a UnifiedPush distributor.
const DISTRIBUTOR_PATH: &str = "/org/unifiedpush/Distributor";
/// The D-Bus interface of a UnifiedPush distributor.
const DISTRIBUTOR_INTERFACE: &str = "org.unifiedpush.Distributor1";

/// Register with the given distributor under the given token.
///
/// The distributor answers with `NewEndpoint` on the connector. Returns
/// whether the distributor accepted the registration.
pub(super) async fn register(distributor: &str, token: &str, description: &str) -> bool {
    let Some(connection) = Application::default().dbus_connection() else {
        warn!("Cannot register for push notifications without a D-Bus connection");
        return false;
    };

    let parameters = (APP_ID, token, description).to_variant();
    let result = connection
        .call_future(
            Some(distributor),
            DISTRIBUTOR_PATH,
            DISTRIBUTOR_INTERFACE,
            "Register",
            Some(&parameters),
            Some(glib::VariantTy::new("(ss)").expect("type string should be valid")),
            gio::DBusCallFlags::NONE,
            -1,
        )
        .await;

    match result.map(|reply| reply.get::<(String, String)>()) {
        Ok(Some((status, _))) if status == "REGISTRATION_SUCCEEDED" => {
            info!(
                session = token,
                "Registered with UnifiedPush distributor {distributor}"
            );
            true
        }
        Ok(Some((status, reason))) => {
            warn!(
                session = token,
                "UnifiedPush registration with {distributor} failed: {status} {reason}"
            );
            false
        }
        Ok(None) => {
            warn!(session = token, "Invalid UnifiedPush registration reply");
            false
        }
        Err(error) => {
            warn!(
                session = token,
                "Could not register with UnifiedPush distributor: {error}"
            );
            false
        }
    }
}

/// Tell the given distributor, or the first one on the bus if it is not
/// known, to forget the registration with the given token.
pub(super) async fn unregister(distributor: Option<&str>, token: &str) {
    let Some(connection) = Application::default().dbus_connection() else {
        return;
    };
    let distributor = match distributor {
        Some(distributor) => distributor.to_owned(),
        None => match list().await.into_iter().next() {
            Some(distributor) => distributor,
            None => return,
        },
    };

    let result = connection
        .call_future(
            Some(distributor.as_str()),
            DISTRIBUTOR_PATH,
            DISTRIBUTOR_INTERFACE,
            "Unregister",
            Some(&(token,).to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            -1,
        )
        .await;

    if let Err(error) = result {
        debug!(
            session = token,
            "Could not unregister from UnifiedPush distributor: {error}"
        );
    }
}

/// The bus name of the distributor to use for the given choice, if it is on
/// the bus.
pub(super) async fn resolve(choice: &PushChoice) -> Option<String> {
    let distributors = list().await;
    match choice {
        PushChoice::Automatic => distributors.into_iter().next(),
        PushChoice::Distributor(name) => distributors.into_iter().find(|found| found == name),
        PushChoice::Off => None,
    }
}

/// The bus names of the UnifiedPush distributors on the bus, running ones
/// first, each group in alphabetical order.
pub(crate) async fn list() -> Vec<String> {
    let Some(connection) = Application::default().dbus_connection() else {
        return Vec::new();
    };

    let mut distributors = Vec::new();
    for method in ["ListNames", "ListActivatableNames"] {
        let result = connection
            .call_future(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                "org.freedesktop.DBus",
                method,
                None,
                Some(glib::VariantTy::new("(as)").expect("type string should be valid")),
                gio::DBusCallFlags::NONE,
                -1,
            )
            .await;

        match result.map(|reply| reply.get::<(Vec<String>,)>()) {
            Ok(Some((names,))) => {
                for name in distributor_names(names) {
                    if !distributors.contains(&name) {
                        distributors.push(name);
                    }
                }
            }
            Ok(None) => {}
            Err(error) => {
                debug!("Could not list D-Bus names: {error}");
            }
        }
    }

    distributors
}

/// Whether the given bus name is the one of a UnifiedPush distributor.
pub(super) fn is_distributor_name(name: &str) -> bool {
    name.strip_prefix(DISTRIBUTOR_NAME_PREFIX)
        .is_some_and(|suffix| !suffix.is_empty())
}

/// The UnifiedPush distributors, in alphabetical order, among the given bus
/// names.
fn distributor_names(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut distributors: Vec<String> = names
        .into_iter()
        .filter(|name| is_distributor_name(name))
        .collect();
    distributors.sort();
    distributors
}

/// The name of the distributor with the given bus name, for the user.
pub(crate) fn display_name(distributor: &str) -> String {
    let suffix = distributor
        .strip_prefix(DISTRIBUTOR_NAME_PREFIX)
        .unwrap_or(distributor);
    match suffix {
        // KDE's distributor, from its D-Bus introspection data
        // (`docs/push-notifications.md`).
        "kde" => "KUnifiedPush".to_owned(),
        _ => suffix.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn distributors_among_bus_names() {
        // KUnifiedPush's bus name is from its D-Bus introspection data
        // (`docs/push-notifications.md`); the other names are examples.
        assert_eq!(
            distributor_names(names(&[
                ":1.42",
                "org.freedesktop.Notifications",
                "org.unifiedpush.Distributor.kde",
                "de.nexumia.Nuntius",
                "org.unifiedpush.Distributor.gotify",
                "org.unifiedpush.Distributor.",
            ])),
            names(&[
                "org.unifiedpush.Distributor.gotify",
                "org.unifiedpush.Distributor.kde",
            ])
        );
        assert_eq!(
            distributor_names(names(&["org.freedesktop.DBus", "org.unifiedpush.Connector"])),
            Vec::<String>::new()
        );
        assert_eq!(distributor_names(names(&[])), Vec::<String>::new());
    }

    #[test]
    fn display_names_of_distributors() {
        assert_eq!(
            display_name("org.unifiedpush.Distributor.kde"),
            "KUnifiedPush"
        );
        assert_eq!(display_name("org.unifiedpush.Distributor.gotify"), "gotify");
    }
}
