//! Push notifications through UnifiedPush (Nuntius).
//!
//! Nuntius registers each session with the UnifiedPush distributor the user
//! chose ([`choice`], [`distributor`]) and sets a pusher on the homeserver
//! with the endpoint the distributor returns ([`pusher`]). The distributor
//! calls back on the connector exported on the application's own bus name
//! ([`connector`]), which also starts Nuntius by D-Bus activation when it is
//! not running. The registration of each session is stored to delete its
//! pusher and unregister from its distributor later ([`endpoints`]). The
//! choice is shown and changed in the notification preferences
//! ([`preferences`], [`status`]).
//!
//! This module keeps the registrations in sync with the sessions, their
//! notification settings and the choice.
//!
//! See `docs/push-notifications.md`.

mod choice;
mod connector;
mod distributor;
mod endpoints;
mod preferences;
mod pusher;
mod status;

use std::{cell::RefCell, collections::HashMap};

use gtk::{glib, prelude::*};
use tracing::{debug, info, warn};

use self::{endpoints::Registration, status::notify_changed};
pub(crate) use self::{
    choice::PushChoice,
    connector::export_connector,
    preferences::PushGroup,
    status::{connect_changed, summary},
};
use crate::{
    Application,
    application::APP_NAME,
    prelude::*,
    session::{Session, SessionState},
    session_list::SessionList,
    spawn,
};

thread_local! {
    /// The registration state of each session, by session ID.
    static STATES: RefCell<HashMap<String, RegistrationState>> = RefCell::default();
}

/// The UnifiedPush registration state of a session.
#[derive(Debug, Default)]
struct RegistrationState {
    /// Whether a task is registering or unregistering the session.
    busy: bool,
    /// Whether the session should be registered, if this was requested while
    /// the task was busy.
    wanted: Option<bool>,
    /// What this process last applied to the session.
    applied: Applied,
    /// Whether this process left a distributor to switch to another one, so
    /// the old distributor's `Unregistered` must not end the new
    /// registration (both use the session ID as token).
    leaving: bool,
}

/// What this process last applied to the UnifiedPush registration of a
/// session.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
enum Applied {
    /// Not known: nothing applied yet, or the last attempt failed.
    #[default]
    Unknown,
    /// Registered with the given distributor, or unregistered if `None`.
    Known(Option<String>),
}

impl Applied {
    /// The distributor the session was last registered with, if known.
    fn distributor(&self) -> Option<String> {
        match self {
            Self::Unknown => None,
            Self::Known(distributor) => distributor.clone(),
        }
    }
}

/// Store the given choice and apply it to all sessions.
pub(crate) fn set_choice(choice: PushChoice) {
    if choice == choice::get() {
        return;
    }
    choice::set(choice);

    let application = Application::default();
    let session_list = application.session_list();
    for index in 0..session_list.n_items() {
        if let Some(session) = session_list.item(index).and_downcast::<Session>()
            && session.state() == SessionState::Ready
        {
            request_registration(&session, session.notifications().enabled());
        }
    }
    notify_changed();
}

/// Watch the sessions of the given list and keep their UnifiedPush
/// registration in sync with their notification settings.
pub(crate) fn watch_sessions(session_list: &SessionList) {
    session_list.connect_items_changed(|list, position, _removed, added| {
        for index in position..position + added {
            if let Some(session) = list.item(index).and_downcast::<Session>() {
                watch_session(&session);
            }
        }
    });

    for index in 0..session_list.n_items() {
        if let Some(session) = session_list.item(index).and_downcast::<Session>() {
            watch_session(&session);
        }
    }
}

/// Keep the UnifiedPush registration of the given session in sync with its
/// state and notification settings.
fn watch_session(session: &Session) {
    // Whether notifications are enabled for the account is only known once
    // the notification settings are loaded from the homeserver, which happens
    // after the session is ready. Until then it reads as disabled, so a ready
    // session is only ever registered here, never unregistered; the settings
    // notifications below handle the rest.
    session.connect_ready(register_if_enabled);

    let settings = session.notifications().settings();
    settings.connect_account_enabled_notify(glib::clone!(
        #[weak]
        session,
        move |_| on_settings_changed(&session)
    ));
    settings.connect_session_enabled_notify(glib::clone!(
        #[weak]
        session,
        move |_| on_settings_changed(&session)
    ));

    session.connect_logged_out(|session| {
        let token = session.session_id().to_owned();
        let applied = STATES
            .with_borrow_mut(|states| states.remove(&token))
            .and_then(|state| state.applied.distributor());
        spawn!(async move {
            let distributor = endpoints::get(&token)
                .and_then(|registration| registration.distributor)
                .or(applied);
            distributor::unregister(distributor.as_deref(), &token).await;
            endpoints::remove(&token);
            notify_changed();
        });
    });

    if session.state() == SessionState::Ready {
        register_if_enabled(session);
    }
}

/// Register the given session if notifications are enabled for it.
fn register_if_enabled(session: &Session) {
    if session.notifications().enabled() {
        request_registration(session, true);
    }
}

/// Handle a change of the notification settings of the given session.
fn on_settings_changed(session: &Session) {
    if session.state() == SessionState::Ready {
        request_registration(session, session.notifications().enabled());
    }
}

/// Request that the given session is registered or unregistered.
///
/// The requests of a session are applied one after the other, and only the
/// last one requested while a previous one is running is applied, so a
/// registration and an unregistration never overlap.
fn request_registration(session: &Session, registered: bool) {
    let token = session.session_id().to_owned();
    let start = STATES.with_borrow_mut(|states| {
        let state = states.entry(token).or_default();
        state.wanted = Some(registered);
        !std::mem::replace(&mut state.busy, true)
    });

    if start {
        let session = session.clone();
        spawn!(async move {
            apply_requests(&session).await;
        });
    }
}

/// Apply the requested registration state of the given session until no
/// request is left.
async fn apply_requests(session: &Session) {
    let token = session.session_id().to_owned();

    loop {
        let wanted = STATES.with_borrow_mut(|states| {
            let state = states.entry(token.clone()).or_default();
            let wanted = state.wanted.take();
            if wanted.is_none() {
                state.busy = false;
            }
            wanted
        });
        let Some(wanted) = wanted else {
            break;
        };

        let choice = choice::get();
        let target = if wanted && choice != PushChoice::Off {
            let Some(distributor) = distributor::resolve(&choice).await else {
                // Keep an existing registration: the distributor may only not
                // be running yet, KUnifiedPush is not D-Bus activatable.
                info!(
                    session = token,
                    "No UnifiedPush distributor found for {choice:?}, push notifications are off"
                );
                notify_changed();
                continue;
            };
            Some(distributor)
        } else {
            None
        };

        apply(session, &token, target).await;
        notify_changed();
    }
}

/// Register the given session with the given distributor, or unregister it if
/// it is `None`, leaving the previous distributor first.
async fn apply(session: &Session, token: &str, target: Option<String>) {
    let applied = STATES.with_borrow(|states| {
        states
            .get(token)
            .map(|state| state.applied.clone())
            .unwrap_or_default()
    });
    if applied == Applied::Known(target.clone()) {
        return;
    }

    // Leave the previous distributor, unless it is the target.
    let stored = endpoints::get(token);
    let previous = stored
        .as_ref()
        .and_then(|registration| registration.distributor.clone())
        .or_else(|| applied.distributor());
    let leave = match (&previous, &target) {
        (Some(previous), Some(target)) => previous != target,
        // Unknown previous distributor: leave only when turning push off, as
        // before the choice existed.
        (None, Some(_)) => false,
        (_, None) => true,
    };
    if leave {
        if let Some(registration) = stored {
            pusher::delete(session, registration.endpoint).await;
            endpoints::remove(token);
        }
        if target.is_some() {
            STATES.with_borrow_mut(|states| {
                states.entry(token.to_owned()).or_default().leaving = true;
            });
        }
        distributor::unregister(previous.as_deref(), token).await;
    }

    set_applied(token, Applied::Known(target.clone()));

    if let Some(distributor) = target {
        // The distributor answers with `NewEndpoint` on the connector.
        let description = format!("{APP_NAME} ({})", session.user_id());
        if !distributor::register(&distributor, token, &description).await {
            // Try again on the next request.
            set_applied(token, Applied::Unknown);
        }
    }
}

/// Set what this process last applied to the session with the given token.
fn set_applied(token: &str, applied: Applied) {
    STATES.with_borrow_mut(|states| {
        states.entry(token.to_owned()).or_default().applied = applied;
    });
}

/// The session with the given ID, if it is logged in.
fn session_for_token(token: &str) -> Option<Session> {
    Application::default()
        .session_list()
        .get(token)
        .and_downcast::<Session>()
}

/// Handle a new endpoint for the registration with the given token.
async fn on_new_endpoint(token: String, endpoint: String) {
    let Some(session) = session_for_token(&token) else {
        warn!("Received UnifiedPush endpoint for unknown session");
        return;
    };

    if !session.notifications().enabled() || choice::get() == PushChoice::Off {
        debug!(
            session = token,
            "Ignoring UnifiedPush endpoint, push notifications are off"
        );
        return;
    }

    let stored = endpoints::get(&token);
    let applied = STATES.with_borrow(|states| {
        states
            .get(&token)
            .and_then(|state| state.applied.distributor())
    });
    let distributor = applied.or_else(|| {
        stored
            .as_ref()
            .and_then(|registration| registration.distributor.clone())
    });

    if let Some(old) = stored {
        if old.endpoint == endpoint {
            debug!(session = token, "UnifiedPush endpoint unchanged");
        } else {
            pusher::delete(&session, old.endpoint).await;
        }
    }

    if pusher::set(&session, &endpoint).await {
        info!(session = token, "Push notifications are on");
        endpoints::store(
            &token,
            Registration {
                endpoint,
                distributor,
            },
        );
    }
    notify_changed();
}

/// Handle the end of the registration with the given token.
async fn on_unregistered(token: String) {
    let leaving = STATES.with_borrow_mut(|states| {
        states
            .get_mut(&token)
            .is_some_and(|state| std::mem::take(&mut state.leaving))
    });
    if leaving {
        debug!(
            session = token,
            "Ignoring Unregistered of the distributor that was left"
        );
        return;
    }

    set_applied(&token, Applied::Unknown);

    let Some(registration) = endpoints::get(&token) else {
        return;
    };

    if let Some(session) = session_for_token(&token) {
        pusher::delete(&session, registration.endpoint).await;
    }

    endpoints::remove(&token);
    info!(session = token, "Push notifications are off");
    notify_changed();
}
