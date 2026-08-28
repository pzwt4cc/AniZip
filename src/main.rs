mod archive;
mod i18n;

use i18n::{strings, Lang};
use slint::{ModelRc, SharedString, VecModel};
use std::path::PathBuf;
use std::rc::Rc;

slint::include_modules!();

fn entries_to_model(entries: Vec<archive::Entry>) -> ModelRc<ArchiveEntry> {
    let model: Vec<ArchiveEntry> = entries
        .into_iter()
        .map(|e| ArchiveEntry {
            name: SharedString::from(e.name),
            size: SharedString::from(e.size_display),
            modified: SharedString::from(e.modified),
            is_dir: e.is_dir,
        })
        .collect();
    ModelRc::new(VecModel::from(model))
}

fn looks_like_archive(path: &std::path::Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()).map(|s| s.to_lowercase()).as_deref(),
        Some("7z") | Some("zip") | Some("tar") | Some("gz") | Some("tgz") | Some("rar") | Some("bz2") | Some("xz")
    )
}

fn apply_language(ui: &AppWindow, lang: Lang) {
    let s = strings(lang);
    ui.set_window_title(SharedString::from(s.window_title));
    ui.set_lang_label(SharedString::from(lang.label()));
    ui.set_group_archive_label(SharedString::from(s.group_archive));
    ui.set_group_new_label(SharedString::from(s.group_new));
    ui.set_btn_open_text(SharedString::from(s.btn_open));
    ui.set_btn_extract_text(SharedString::from(s.btn_extract));
    ui.set_btn_close_text(SharedString::from(s.btn_close));
    ui.set_btn_select_text(SharedString::from(s.btn_select_files));
    ui.set_btn_compress_text(SharedString::from(s.btn_compress));
    ui.set_empty_state_text(SharedString::from(s.empty_state));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = AppWindow::new()?;

    let current_lang: Rc<std::cell::Cell<Lang>> =
        Rc::new(std::cell::Cell::new(Lang::detect_default()));
    apply_language(&ui, current_lang.get());
    {
        let s = strings(current_lang.get());
        ui.set_current_archive(SharedString::from(s.no_archive));
        ui.set_status_text(SharedString::from(s.ready));
        ui.set_has_archive(false);
    }

    {
        let ui_handle = ui.as_weak();
        let current_lang = current_lang.clone();
        ui.on_toggle_language(move || {
            let ui = ui_handle.unwrap();
            let showing_no_archive = ui.get_current_archive() == strings(Lang::En).no_archive
                || ui.get_current_archive() == strings(Lang::Ru).no_archive;

            let new_lang = current_lang.get().toggled();
            current_lang.set(new_lang);
            apply_language(&ui, new_lang);

            if showing_no_archive {
                ui.set_current_archive(SharedString::from(strings(new_lang).no_archive));
            }
        });
    }

    let current_path: Rc<std::cell::RefCell<Option<std::path::PathBuf>>> =
        Rc::new(std::cell::RefCell::new(None));

    let pending_sources: Rc<std::cell::RefCell<Vec<PathBuf>>> =
        Rc::new(std::cell::RefCell::new(Vec::new()));

    {
        let args: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
        let s = strings(current_lang.get());
        if args.len() == 1 && looks_like_archive(&args[0]) {
            match archive::list_entries(&args[0]) {
                Ok(entries) => {
                    ui.set_entries(entries_to_model(entries));
                    ui.set_current_archive(SharedString::from(args[0].display().to_string()));
                    ui.set_status_text(SharedString::from(s.archive_loaded));
                    ui.set_has_archive(true);
                    *current_path.borrow_mut() = Some(args[0].clone());
                }
                Err(e) => ui.set_status_text(SharedString::from(format!("{}: {e}", s.error_prefix))),
            }
        } else if !args.is_empty() {
            *pending_sources.borrow_mut() = args.clone();
            ui.set_current_archive(SharedString::from(format!(
                "{} {}",
                args.len(),
                s.files_ready_suffix
            )));
            ui.set_status_text(SharedString::from(s.files_received_hint));
        }
    }

    {
        let ui_handle = ui.as_weak();
        let current_path = current_path.clone();
        let current_lang = current_lang.clone();
        ui.on_open_archive(move || {
            let ui = ui_handle.unwrap();
            let s = strings(current_lang.get());

            let file = rfd::FileDialog::new()
                .add_filter("Archives", &["7z", "zip", "tar", "gz", "tgz", "rar"])
                .pick_file();

            if let Some(path) = file {
                match archive::list_entries(&path) {
                    Ok(entries) => {
                        ui.set_entries(entries_to_model(entries));
                        ui.set_current_archive(SharedString::from(
                            path.display().to_string(),
                        ));
                        ui.set_status_text(SharedString::from(s.archive_loaded));
                        ui.set_has_archive(true);
                        *current_path.borrow_mut() = Some(path);
                    }
                    Err(e) => {
                        ui.set_status_text(SharedString::from(format!("{}: {e}", s.error_prefix)));
                    }
                }
            }
        });
    }

    {
        let ui_handle = ui.as_weak();
        let current_path = current_path.clone();
        let current_lang = current_lang.clone();
        ui.on_extract_selected(move || {
            let ui = ui_handle.unwrap();
            let s = strings(current_lang.get());
            let Some(archive_path) = current_path.borrow().clone() else {
                return;
            };

            if let Some(dest) = rfd::FileDialog::new().pick_folder() {
                ui.set_busy(true);
                ui.set_status_text(SharedString::from(s.extracting));
                match archive::extract(&archive_path, &dest) {
                    Ok(()) => {
                        ui.set_status_text(SharedString::from(s.extraction_done));
                    }
                    Err(e) => {
                        ui.set_status_text(SharedString::from(format!("{}: {e}", s.error_prefix)));
                    }
                }
                ui.set_busy(false);
            }
        });
    }

    {
        let ui_handle = ui.as_weak();
        let pending_sources = pending_sources.clone();
        let current_lang = current_lang.clone();
        ui.on_add_files(move || {
            let ui = ui_handle.unwrap();
            let s = strings(current_lang.get());
            if let Some(files) = rfd::FileDialog::new().pick_files() {
                let count = files.len();
                *pending_sources.borrow_mut() = files;
                ui.set_current_archive(SharedString::from(format!(
                    "{count} {}",
                    s.files_ready_suffix
                )));
                ui.set_status_text(SharedString::from(s.files_selected_hint));
            }
        });
    }

    {
        let ui_handle = ui.as_weak();
        let current_path = current_path.clone();
        let pending_sources = pending_sources.clone();
        let current_lang = current_lang.clone();
        ui.on_create_archive(move || {
            let ui = ui_handle.unwrap();
            let s = strings(current_lang.get());

            let sources = if !pending_sources.borrow().is_empty() {
                pending_sources.borrow().clone()
            } else {
                match rfd::FileDialog::new().pick_files() {
                    Some(f) => f,
                    None => return,
                }
            };
            if sources.is_empty() {
                return;
            }

            let default_name = sources[0]
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("archive")
                .to_string()
                + ".7z";

            let Some(save_path) = rfd::FileDialog::new()
                .add_filter("7-Zip", &["7z"])
                .set_file_name(&default_name)
                .save_file()
            else {
                return;
            };

            ui.set_busy(true);
            ui.set_status_text(SharedString::from(s.creating));
            match archive::create(&save_path, &sources) {
                Ok(()) => {
                    if let Ok(entries) = archive::list_entries(&save_path) {
                        ui.set_entries(entries_to_model(entries));
                    }
                    ui.set_current_archive(SharedString::from(
                        save_path.display().to_string(),
                    ));
                    *current_path.borrow_mut() = Some(save_path);
                    pending_sources.borrow_mut().clear();
                    ui.set_has_archive(true);
                    ui.set_status_text(SharedString::from(s.created));
                }
                Err(e) => {
                    ui.set_status_text(SharedString::from(format!("{}: {e}", s.error_prefix)));
                }
            }
            ui.set_busy(false);
        });
    }

    {
        let ui_handle = ui.as_weak();
        let current_path = current_path.clone();
        let pending_sources = pending_sources.clone();
        let current_lang = current_lang.clone();
        ui.on_close_archive(move || {
            let ui = ui_handle.unwrap();
            let s = strings(current_lang.get());
            *current_path.borrow_mut() = None;
            pending_sources.borrow_mut().clear();
            ui.set_entries(ModelRc::new(VecModel::from(Vec::<ArchiveEntry>::new())));
            ui.set_current_archive(SharedString::from(s.no_archive));
            ui.set_status_text(SharedString::from(s.ready));
            ui.set_has_archive(false);
        });
    }

    ui.run()?;
    Ok(())
}
