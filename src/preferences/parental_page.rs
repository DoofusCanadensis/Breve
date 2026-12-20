//! Mockup of the Parental Controls tab, built in code. Its switches hold no state yet.

use adw::prelude::*;
use gettextrs::gettext;

use crate::support::password_dialog::{field_list, password_row};

/// The three faces of the tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lock {
    /// No parent password yet.
    Unset,
    Locked,
    Unlocked,
}

impl Lock {
    fn name(self) -> &'static str {
        match self {
            Self::Unset => "unset",
            Self::Locked => "locked",
            Self::Unlocked => "unlocked",
        }
    }
}

/// One switch row per limit, on at the strict default.
fn limit(title: &str, subtitle: &str) -> adw::SwitchRow {
    adw::SwitchRow::builder()
        .title(title)
        .subtitle(subtitle)
        .active(true)
        .build()
}

fn group(title: &str, description: Option<&str>, rows: &[&gtk::Widget]) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(title).build();
    if let Some(description) = description {
        group.set_description(Some(description));
    }
    for row in rows {
        group.add(*row);
    }
    group
}

fn unset_page() -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    let first = password_row(&gettext("Parent password"));
    let again = password_row(&gettext("Repeat the password"));
    let set = gtk::Button::builder()
        .label(gettext("Set Password and Turn On"))
        .halign(gtk::Align::Center)
        .margin_top(12)
        .css_classes(["pill", "suggested-action"])
        .build();
    let fields = field_list(&[first.upcast_ref(), again.upcast_ref()]);
    let box_ = gtk::Box::new(gtk::Orientation::Vertical, 0);
    box_.append(&fields);
    box_.append(&set);
    let intro = adw::PreferencesGroup::builder()
        .title(gettext("Set a Parent Password"))
        .description(gettext(
            "Parental Controls limit who can reach this account and what Breve shows. \
             Every limit starts on, and only the parent password can turn one off.",
        ))
        .build();
    intro.add(&box_);
    page.add(&intro);
    page
}

fn locked_page() -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    let unlock = gtk::Button::builder()
        .label(gettext("Unlock…"))
        .halign(gtk::Align::Center)
        .css_classes(["pill", "suggested-action"])
        .build();
    let status = adw::StatusPage::builder()
        .icon_name("system-lock-screen-symbolic")
        .title(gettext("Parental Controls Are On"))
        .description(gettext(
            "Enter the parent password to see or change the limits.",
        ))
        .child(&unlock)
        .vexpand(true)
        .build();
    let group = adw::PreferencesGroup::new();
    group.add(&status);
    page.add(&group);
    page
}

fn contact_group() -> adw::PreferencesGroup {
    group(
        &gettext("Contact"),
        None,
        &[
            limit(
                &gettext("Block all invites"),
                &gettext("The homeserver declines every invite to this account. Synced with your account."),
            )
            .upcast_ref(),
            limit(
                &gettext("Block joining rooms"),
                &gettext("Hide public rooms, room addresses, links to rooms and requests to join"),
            )
            .upcast_ref(),
            limit(
                &gettext("Block new conversations"),
                &gettext("Hide New or join and the search for people"),
            )
            .upcast_ref(),
            limit(&gettext("Hide bridges"), &gettext("Hide the list of bridges to other networks")).upcast_ref(),
        ],
    )
}

fn content_group() -> adw::PreferencesGroup {
    group(
        &gettext("Content"),
        None,
        &[
            limit(
                &gettext("Show media only in private rooms"),
                &gettext(
                    "Pictures and videos from public rooms stay hidden. Synced with your account.",
                ),
            )
            .upcast_ref(),
            limit(&gettext("Hide pictures on invites"), "").upcast_ref(),
            limit(&gettext("Block link previews"), "").upcast_ref(),
            limit(&gettext("Block GIF search"), "").upcast_ref(),
            limit(
                &gettext("Block adding stickers"),
                &gettext("Add to Stickers stays off"),
            )
            .upcast_ref(),
            limit(
                &gettext("Block opening links"),
                &gettext("Links show as text and can be copied, but don't open"),
            )
            .upcast_ref(),
            limit(&gettext("Block widgets and integrations"), "").upcast_ref(),
        ],
    )
}

fn details_group() -> adw::PreferencesGroup {
    group(
        &gettext("Personal Details"),
        None,
        &[
            limit(&gettext("Block sharing location"), "").upcast_ref(),
            limit(
                &gettext("Stay hidden"),
                &gettext("Others see this account as offline, with no typing notice or public read receipt"),
            )
            .upcast_ref(),
            limit(&gettext("Lock profile"), &gettext("Name, picture, time zone and status")).upcast_ref(),
            limit(&gettext("Lock email and phone"), "").upcast_ref(),
        ],
    )
}

fn account_group() -> adw::PreferencesGroup {
    group(
        &gettext("Account"),
        None,
        &[limit(
            &gettext("Ask for the password in account settings"),
            &gettext("Add Account, Sign Out, Devices, Encryption, key export and Import Settings"),
        )
        .upcast_ref()],
    )
}

fn hours_group() -> adw::PreferencesGroup {
    let hours = adw::ExpanderRow::builder()
        .title(gettext("Allowed hours"))
        .subtitle(gettext(
            "Outside these hours Breve shows no conversations and sends no notifications",
        ))
        .show_enable_switch(true)
        .enable_expansion(true)
        .expanded(true)
        .build();
    let times: Vec<String> = (0..24).map(|hour| format!("{hour:02}:00")).collect();
    let times: Vec<&str> = times.iter().map(String::as_str).collect();
    for (title, hour) in [(gettext("From"), 7), (gettext("Until"), 20)] {
        let row = adw::ComboRow::builder()
            .title(title)
            .model(&gtk::StringList::new(&times))
            .selected(hour)
            .build();
        hours.add_row(&row);
    }
    group(&gettext("Time"), None, &[hours.upcast_ref()])
}

fn always_group() -> adw::PreferencesGroup {
    group(
        &gettext("Always Available"),
        Some(&gettext(
            "Blocking a person, leaving a room, reporting a message, a person or a room, \
             and turning notifications off never need the password.",
        )),
        &[],
    )
}

pub(super) fn advanced_group(on: bool) -> adw::PreferencesGroup {
    let allow = adw::ExpanderRow::builder()
        .title(gettext("Allow invites only from these people and servers"))
        .subtitle(gettext("Replaces Block all invites"))
        .show_enable_switch(true)
        .enable_expansion(on)
        .expanded(true)
        .build();
    let warning = adw::ActionRow::builder()
        .title(gettext("Uses an unfinished Matrix feature"))
        .subtitle(gettext(
            "Your homeserver may ignore this list (MSC4155). Breve then declines other invites \
             itself, but only while it runs.",
        ))
        .css_classes(["warning"])
        .build();
    warning.add_prefix(&gtk::Image::from_icon_name("dialog-warning-symbolic"));
    allow.add_row(&warning);
    for entry in ["@alice:example.org", "example.org"] {
        let row = adw::ActionRow::builder().title(entry).build();
        let remove =
            crate::support::widgets::icon_button("user-trash-symbolic", &gettext("Remove"));
        row.add_suffix(&remove);
        allow.add_row(&row);
    }
    let add = adw::EntryRow::builder()
        .title(gettext("Add a person or a server"))
        .show_apply_button(true)
        .build();
    allow.add_row(&add);
    group(&gettext("Advanced"), None, &[allow.upcast_ref()])
}

fn password_group() -> adw::PreferencesGroup {
    let action = |title: String, destructive: bool| {
        let row = adw::ButtonRow::builder().title(title).build();
        if destructive {
            row.add_css_class("destructive-action");
        }
        row
    };
    group(
        &gettext("Parent Password"),
        None,
        &[
            action(gettext("Lock Now"), false).upcast_ref(),
            action(gettext("Change Password…"), false).upcast_ref(),
            action(gettext("Remove Password and Turn Off…"), true).upcast_ref(),
        ],
    )
}

fn unlocked_page() -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    let main = adw::SwitchRow::builder()
        .title(gettext("Parental Controls"))
        .subtitle(gettext("Turn off to lift every limit at once"))
        .active(true)
        .build();
    page.add(&group(
        &gettext("Parental Controls"),
        None,
        &[main.upcast_ref()],
    ));
    for group in [
        contact_group(),
        content_group(),
        details_group(),
        account_group(),
        hours_group(),
        always_group(),
        advanced_group(false),
        password_group(),
    ] {
        page.add(&group);
    }
    page
}

/// The tab's content: one stack child per [`Lock`].
pub(super) fn build() -> gtk::Stack {
    let stack = gtk::Stack::new();
    stack.add_named(&unset_page(), Some(Lock::Unset.name()));
    stack.add_named(&locked_page(), Some(Lock::Locked.name()));
    stack.add_named(&unlocked_page(), Some(Lock::Unlocked.name()));
    stack.set_visible_child_name(Lock::Unset.name());
    stack
}

pub(super) fn show(stack: &gtk::Stack, lock: Lock) {
    stack.set_visible_child_name(lock.name());
}

impl super::imp::Preferences {
    fn build_parental_page(&self) {
        let stack = build();
        let page = self.stack.add_titled_with_icon(
            &stack,
            Some("parental"),
            &gettext("Parental Controls"),
            "system-lock-screen-symbolic",
        );
        page.set_visible(true);
        self.parental.replace(Some(stack));
    }
}

impl super::Preferences {
    pub(crate) fn show_parental(&self, lock: Lock) {
        use adw::subclass::prelude::ObjectSubclassIsExt;
        if self.imp().parental.borrow().is_none() {
            self.imp().build_parental_page();
        }
        if let Some(stack) = self.imp().parental.borrow().as_ref() {
            show(stack, lock);
        }
        self.show_page("parental");
    }
}

/// Shown in place of the buddy list and the conversations outside the allowed hours.
pub(crate) fn resting_page(opens_at: &str) -> adw::StatusPage {
    adw::StatusPage::builder()
        .icon_name("system-lock-screen-symbolic")
        .css_classes(["compact"])
        .title(gettext("Outside Allowed Hours"))
        .description(
            gettext("Breve opens again at {time}. A parent can change the hours in Settings.")
                .replace("{time}", opens_at),
        )
        .build()
}
