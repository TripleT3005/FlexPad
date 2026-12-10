use iced::Task;
use std::path::{Path, PathBuf};

use super::{FlexPadApp, Message, ProfileItem};
use crate::config::{
    export_profile, is_same_profile, list_saved_profiles, overwrites_other_profile,
    profile_file_stem, profile_path, read_profile_file, replace_profile_on_disk,
    save_profile_to_disk, unique_profile_name,
};
use crate::file_dialog::{self, DialogError, DialogKind, DialogRequest, DialogResult};
use crate::i18n::{format_text, text as tr};
use crate::texts;

impl FlexPadApp {
    // Profiles

    pub(super) fn handle_profile_selected(&mut self, item: ProfileItem) {
        match read_profile_file(&item.path) {
            Ok(loaded) => {
                self.keyboard_layout = loaded.keyboard_layout;
                self.tiles = loaded.tiles;
                self.current_profile_name = loaded.profile_name.clone();
                self.selected_profile = Some(item);
                self.ui.pending_overwrite = false;
                self.selected_tile_id = None;
                self.ui.expanded_functions.clear();
                self.ui.raw_macro_input = None;
                self.ui.macro_test = None;

                self.persist_settings(loaded.profile_name);
                self.status_message = tr(texts::MESSAGE_PROFILE_LOADED);
            }
            Err(e) => {
                self.status_message = profile_load_failed(&item, &e);
            }
        }
    }

    pub(super) fn handle_save_profile(&mut self) {
        let target_path = profile_path(&self.current_profile_name);
        let current_path = self.selected_profile.as_ref().map(|s| s.path.as_path());
        let name_collision = overwrites_other_profile(&target_path, current_path);

        if name_collision && !self.ui.pending_overwrite {
            self.ui.pending_overwrite = true;
            self.status_message = format_text(
                texts::MESSAGE_PROFILE_EXISTS,
                &[
                    ("name", &self.current_profile_name),
                    ("button", &tr(texts::PROFILE_SAVE)),
                ],
            );
            return;
        }

        self.ui.pending_overwrite = false;

        let saved = match &self.selected_profile {
            Some(selected) if selected.path != target_path && selected.path.exists() => {
                replace_profile_on_disk(&self.current_profile(), &selected.path)
            }
            _ => save_profile_to_disk(&self.current_profile()),
        };
        match saved {
            Ok(path) => {
                self.saved_profiles = load_profile_items();
                self.selected_profile = find_profile_item(&self.saved_profiles, &path);

                self.persist_settings(self.current_profile_name.clone());
                self.status_message = tr(texts::MESSAGE_PROFILE_SAVED);
            }
            Err(e) => {
                self.status_message =
                    format_text(texts::MESSAGE_PROFILE_SAVE_FAILED, &[("error", &e)]);
            }
        }
    }

    pub(super) fn handle_new_profile(&mut self) {
        let copy_name = format!(
            "{}_{}",
            self.current_profile_name,
            tr(texts::PROFILE_COPY_SUFFIX)
        );
        let new_name = unique_profile_name(&copy_name, |name| profile_path(name).exists());
        let previous_name = std::mem::replace(&mut self.current_profile_name, new_name.clone());
        self.ui.pending_overwrite = false;

        match save_profile_to_disk(&self.current_profile()) {
            Ok(path) => {
                self.saved_profiles = load_profile_items();
                self.selected_profile = find_profile_item(&self.saved_profiles, &path);

                self.ui.macro_test = None;
                self.persist_settings(new_name.clone());
                self.status_message =
                    format_text(texts::MESSAGE_PROFILE_CREATED, &[("name", &new_name)]);
            }
            Err(e) => {
                self.current_profile_name = previous_name;
                self.status_message =
                    format_text(texts::MESSAGE_PROFILE_SAVE_FAILED, &[("error", &e)]);
            }
        }
    }

    // Import and export

    pub(super) fn handle_import_profile(&mut self) -> Task<Message> {
        self.open_file_dialog(
            DialogKind::Open,
            texts::DIALOG_IMPORT_TITLE,
            String::new(),
            Message::ImportFileChosen,
        )
    }

    pub(super) fn handle_export_profile(&mut self) -> Task<Message> {
        let file_name = format!("{}.json", profile_file_stem(&self.current_profile_name));
        self.open_file_dialog(
            DialogKind::Save,
            texts::DIALOG_EXPORT_TITLE,
            file_name,
            Message::ExportFileChosen,
        )
    }

    fn open_file_dialog(
        &mut self,
        kind: DialogKind,
        title: &str,
        file_name: String,
        done: fn(DialogResult) -> Message,
    ) -> Task<Message> {
        if self.ui.file_dialog_open {
            return Task::none();
        }
        self.ui.file_dialog_open = true;
        let request = DialogRequest {
            kind,
            title: tr(title),
            filter_name: tr(texts::DIALOG_FILTER),
            file_name,
        };
        pick_file(request, done)
    }

    fn chosen_path(&mut self, result: DialogResult) -> Option<PathBuf> {
        self.ui.file_dialog_open = false;
        match result {
            Ok(path) => path,
            Err(DialogError::Unavailable) => {
                self.status_message = tr(texts::MESSAGE_DIALOG_UNAVAILABLE);
                None
            }
            Err(DialogError::Failed(e)) => {
                self.status_message = format_text(texts::MESSAGE_DIALOG_FAILED, &[("error", &e)]);
                None
            }
        }
    }

    pub(super) fn handle_export_file_chosen(&mut self, result: DialogResult) {
        let Some(path) = self.chosen_path(result) else {
            return;
        };
        let path = file_dialog::with_json_extension(path);
        self.status_message = match export_profile(&self.current_profile(), &path) {
            Ok(()) => format_text(
                texts::MESSAGE_PROFILE_EXPORTED,
                &[("path", &path.display().to_string())],
            ),
            Err(e) => format_text(texts::MESSAGE_PROFILE_EXPORT_FAILED, &[("error", &e)]),
        };
    }

    pub(super) fn handle_import_file_chosen(&mut self, result: DialogResult) {
        let Some(path) = self.chosen_path(result) else {
            return;
        };
        self.import_profile(&path);
    }

    fn import_profile(&mut self, path: &Path) {
        let file_name = path
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let import_failed = |error: &str| {
            format_text(
                texts::MESSAGE_PROFILE_IMPORT_FAILED,
                &[("file", &file_name), ("error", error)],
            )
        };
        let mut imported = match read_profile_file(path) {
            Ok(imported) => imported,
            Err(e) => {
                self.status_message = import_failed(&e);
                return;
            }
        };
        let requested_name = if imported.profile_name.trim().is_empty() {
            path.file_stem()
                .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned())
        } else {
            imported.profile_name.trim().to_string()
        };
        imported.profile_name =
            unique_profile_name(&requested_name, |name| profile_path(name).exists());

        let saved_path = match save_profile_to_disk(&imported) {
            Ok(saved_path) => saved_path,
            Err(e) => {
                self.status_message = import_failed(&e);
                return;
            }
        };
        self.keyboard_layout = imported.keyboard_layout;
        self.tiles = imported.tiles;
        self.current_profile_name = imported.profile_name.clone();
        self.saved_profiles = load_profile_items();
        self.selected_profile = find_profile_item(&self.saved_profiles, &saved_path);
        self.ui.pending_overwrite = false;
        self.selected_tile_id = None;
        self.ui.expanded_functions.clear();
        self.ui.raw_macro_input = None;
        self.ui.macro_test = None;
        self.persist_settings(imported.profile_name.clone());

        self.status_message = if imported.profile_name == requested_name {
            format_text(
                texts::MESSAGE_PROFILE_IMPORTED,
                &[("name", &imported.profile_name)],
            )
        } else {
            format_text(
                texts::MESSAGE_PROFILE_IMPORTED_RENAMED,
                &[
                    ("existing", &requested_name),
                    ("name", &imported.profile_name),
                ],
            )
        };
    }
}

// Helpers

pub(super) fn profile_load_failed(item: &ProfileItem, error: &str) -> String {
    format_text(
        texts::MESSAGE_PROFILE_LOAD_FAILED,
        &[("name", &item.name), ("error", error)],
    )
}

pub(super) fn find_profile_item(items: &[ProfileItem], path: &Path) -> Option<ProfileItem> {
    items
        .iter()
        .find(|item| is_same_profile(&item.path, path))
        .cloned()
}

pub(super) fn load_profile_items() -> Vec<ProfileItem> {
    list_saved_profiles()
        .into_iter()
        .map(|(name, path)| ProfileItem { name, path })
        .collect()
}

fn pick_file(request: DialogRequest, done: fn(DialogResult) -> Message) -> Task<Message> {
    iced::window::latest()
        .then(|id| match id {
            Some(id) => iced::window::raw_id::<Message>(id).map(Some),
            None => Task::done(None),
        })
        .then(move |owner| {
            let request = request.clone();
            Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || file_dialog::pick(&request, owner)).await
                },
                move |result| {
                    done(result.unwrap_or_else(|e| Err(DialogError::Failed(e.to_string()))))
                },
            )
        })
}
