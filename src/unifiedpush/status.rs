//! What each session uses for push, for the user, and the functions to call
//! when it changed.

use std::cell::RefCell;

use super::{PushChoice, choice, distributor, endpoints, endpoints::Registration};
use crate::{prelude::*, session::Session};

thread_local! {
    /// The functions to call when the push state changed; each returns
    /// whether it wants to be called again.
    static LISTENERS: RefCell<Vec<Box<dyn Fn() -> bool>>> = RefCell::default();
}

/// Call the given function whenever the push state of a session or the choice
/// changed, until it returns `false`.
pub(crate) fn connect_changed(f: impl Fn() -> bool + 'static) {
    LISTENERS.with_borrow_mut(|listeners| listeners.push(Box::new(f)));
}

/// Call the functions connected with [`connect_changed`].
pub(super) fn notify_changed() {
    let listeners = LISTENERS.take();
    let kept: Vec<_> = listeners.into_iter().filter(|f| f()).collect();
    LISTENERS.with_borrow_mut(|listeners| {
        // Functions connected while calling the others come after them.
        let added = std::mem::replace(listeners, kept);
        listeners.extend(added);
    });
}

/// What the given session uses for push now, for the user.
pub(crate) fn summary(session: &Session) -> String {
    let registration = endpoints::get(session.session_id())
        .filter(|_| session.notifications().enabled() && choice::get() != PushChoice::Off);
    match registration {
        Some(registration) => summary_of(&registration),
        None => "No push".to_owned(),
    }
}

/// The summary of the given registration, like `KUnifiedPush ·
/// unifiedpush.kde.org`.
fn summary_of(registration: &Registration) -> String {
    let name = registration
        .distributor
        .as_deref()
        .map_or_else(|| "UnifiedPush".to_owned(), distributor::display_name);
    let host = url::Url::parse(&registration.endpoint)
        .ok()
        .and_then(|url| url.host_str().map(ToOwned::to_owned));
    match host {
        Some(host) => format!("{name} · {host}"),
        None => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_of_registrations() {
        assert_eq!(
            summary_of(&Registration {
                endpoint: "https://unifiedpush.kde.org/upTopic123?up=1".to_owned(),
                distributor: Some("org.unifiedpush.Distributor.kde".to_owned()),
            }),
            "KUnifiedPush · unifiedpush.kde.org"
        );
        assert_eq!(
            summary_of(&Registration {
                endpoint: "https://ntfy.example.org/upTopic123?up=1".to_owned(),
                distributor: None,
            }),
            "UnifiedPush · ntfy.example.org"
        );
        assert_eq!(
            summary_of(&Registration {
                endpoint: "not a url".to_owned(),
                distributor: Some("org.unifiedpush.Distributor.gotify".to_owned()),
            }),
            "gotify"
        );
    }
}
