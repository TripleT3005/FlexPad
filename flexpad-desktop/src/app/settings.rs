use iced::Task;

use super::{FlexPadApp, Message, ready_message};
use crate::config::{UserSettings, load_user_settings, save_user_settings};
use crate::i18n;
use crate::update::{self, ReleaseInfo};

impl FlexPadApp {
    // Settings and update check

    pub(super) fn persist_settings(&self, last_profile: String) {
        self.save_settings(Some(last_profile));
    }

    // The name field may hold a name that was never saved, so a changed preference keeps the
    // profile that is already stored instead of taking the current name.
    pub(super) fn persist_preferences(&self) {
        self.save_settings(load_user_settings().last_profile);
    }

    fn save_settings(&self, last_profile: Option<String>) {
        save_user_settings(&UserSettings {
            last_profile,
            advanced_mode: self.ui.advanced_mode,
            check_for_updates: self.check_for_updates,
            language: self.language.clone(),
        });
    }

    pub(super) fn handle_language_selected(&mut self, language: Option<String>) {
        i18n::select(language.as_deref());
        self.language = language;
        self.languages = i18n::available_languages();
        self.persist_preferences();
        if !self.is_device_busy() {
            self.status_message = if self.connected_device.is_some() {
                String::new()
            } else {
                ready_message()
            };
        }
    }

    pub(super) fn handle_check_for_update(&mut self) -> Task<Message> {
        if self.check_for_updates {
            check_for_update()
        } else {
            Task::none()
        }
    }

    pub(super) fn handle_update_checked(&mut self, result: Result<Option<ReleaseInfo>, String>) {
        if !self.check_for_updates {
            return;
        }
        if let Ok(release) = result {
            self.available_update = release;
        }
    }

    pub(super) fn handle_update_check_toggled(&mut self, enabled: bool) -> Task<Message> {
        self.check_for_updates = enabled;
        self.persist_preferences();
        if enabled {
            check_for_update()
        } else {
            self.available_update = None;
            Task::none()
        }
    }
}

// Helpers

pub(super) fn check_for_update() -> Task<Message> {
    Task::perform(
        async { tokio::task::spawn_blocking(update::check_for_update).await },
        |result| Message::UpdateChecked(result.unwrap_or_else(|e| Err(e.to_string()))),
    )
}
