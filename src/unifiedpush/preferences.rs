//! The "Push" row in the notification preferences: what Nuntius uses for
//! push, and what it uses now.

use std::cell::{Cell, RefCell};

use adw::{prelude::*, subclass::prelude::*};
use gtk::glib;

use super::{PushChoice, choice, distributor};
use crate::{session::Session, spawn};

/// The hint shown when no UnifiedPush distributor is on the bus.
const NO_DISTRIBUTOR_HINT: &str = "No UnifiedPush distributor found. Install and set up one, \
     such as KUnifiedPush; the push server is chosen there.";

mod imp {
    use super::*;

    #[derive(Debug, Default, glib::Properties)]
    #[properties(wrapper_type = super::PushGroup)]
    pub struct PushGroup {
        /// The session whose push state is shown.
        #[property(get, set = Self::set_session, explicit_notify, nullable)]
        session: glib::WeakRef<Session>,
        pub(super) row: adw::ComboRow,
        /// The choice of each item of the row, in order.
        pub(super) choices: RefCell<Vec<PushChoice>>,
        /// Whether the row is being filled, so its selection is not a choice
        /// of the user.
        pub(super) filling: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PushGroup {
        const NAME: &'static str = "NuntiusPushGroup";
        type Type = super::PushGroup;
        type ParentType = adw::PreferencesGroup;
    }

    #[glib::derived_properties]
    impl ObjectImpl for PushGroup {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();

            self.row.set_title("Push");
            obj.add(&self.row);

            self.row.connect_selected_notify(glib::clone!(
                #[weak]
                obj,
                move |row| obj.on_selected(row.selected())
            ));

            // Look the distributors up again whenever the page is shown.
            obj.connect_map(super::PushGroup::refresh);

            let weak = obj.downgrade();
            super::super::connect_changed(move || {
                let Some(obj) = weak.upgrade() else {
                    return false;
                };
                obj.update_summary();
                true
            });
        }
    }

    impl WidgetImpl for PushGroup {}
    impl PreferencesGroupImpl for PushGroup {}

    impl PushGroup {
        fn set_session(&self, session: Option<&Session>) {
            if self.session.upgrade().as_ref() == session {
                return;
            }
            self.session.set(session);
            self.obj().update_summary();
            self.obj().notify_session();
        }
    }
}

glib::wrapper! {
    /// The group with the "Push" row of the notification preferences.
    pub struct PushGroup(ObjectSubclass<imp::PushGroup>)
        @extends adw::PreferencesGroup, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl PushGroup {
    /// Fill the row with the current choice and the distributors on the bus.
    fn refresh(&self) {
        let weak = self.downgrade();
        spawn!(async move {
            let distributors = distributor::list().await;
            if let Some(obj) = weak.upgrade() {
                obj.fill(&distributors);
            }
        });
    }

    /// Fill the row with the given distributors and select the current
    /// choice.
    fn fill(&self, distributors: &[String]) {
        let imp = self.imp();
        let current = choice::get();
        let choices = choices(distributors, &current);
        let labels: Vec<String> = choices.iter().map(label).collect();
        let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
        let selected = choices
            .iter()
            .position(|choice| *choice == current)
            .unwrap_or_default();

        imp.filling.set(true);
        imp.row.set_model(Some(&gtk::StringList::new(&labels)));
        imp.row.set_selected(u32::try_from(selected).unwrap_or_default());
        imp.filling.set(false);
        imp.choices.replace(choices);

        self.set_description(distributors.is_empty().then_some(NO_DISTRIBUTOR_HINT));
        self.update_summary();
    }

    /// Apply the choice the user selected.
    fn on_selected(&self, selected: u32) {
        let imp = self.imp();
        if imp.filling.get() {
            return;
        }
        let choice = usize::try_from(selected)
            .ok()
            .and_then(|index| imp.choices.borrow().get(index).cloned());
        if let Some(choice) = choice {
            super::set_choice(choice);
        }
    }

    /// Show what the session uses for push now.
    fn update_summary(&self) {
        let summary = self
            .session()
            .map_or_else(|| "No push".to_owned(), |session| super::summary(&session));
        self.imp().row.set_subtitle(&summary);
    }
}

/// The choices of the row: Automatic, each distributor, Off; a chosen
/// distributor that is not on the bus stays in the list.
fn choices(distributors: &[String], current: &PushChoice) -> Vec<PushChoice> {
    let mut choices = vec![PushChoice::Automatic];
    choices.extend(distributors.iter().cloned().map(PushChoice::Distributor));
    if let PushChoice::Distributor(name) = current
        && !distributors.contains(name)
    {
        choices.push(current.clone());
    }
    choices.push(PushChoice::Off);
    choices
}

/// The label of the given choice in the row.
fn label(choice: &PushChoice) -> String {
    match choice {
        PushChoice::Automatic => "Automatic".to_owned(),
        PushChoice::Distributor(name) => distributor::display_name(name),
        PushChoice::Off => "Off".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KDE: &str = "org.unifiedpush.Distributor.kde";

    #[test]
    fn choices_of_the_row() {
        let kde = PushChoice::Distributor(KDE.to_owned());
        assert_eq!(
            choices(&[KDE.to_owned()], &PushChoice::Automatic),
            [PushChoice::Automatic, kde.clone(), PushChoice::Off]
        );
        assert_eq!(
            choices(&[], &PushChoice::Off),
            [PushChoice::Automatic, PushChoice::Off]
        );
        // A chosen distributor that is not running stays selectable.
        assert_eq!(
            choices(&[], &kde),
            [PushChoice::Automatic, kde.clone(), PushChoice::Off]
        );
        assert_eq!(
            choices(&[KDE.to_owned()], &kde).iter().map(label).collect::<Vec<_>>(),
            ["Automatic", "KUnifiedPush", "Off"]
        );
    }
}
