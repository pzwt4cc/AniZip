mod archive;
mod i18n;

use i18n::{strings, Lang};
use slint::{ModelRc, SharedString, VecModel};
use std::path::PathBuf;
use std::rc::Rc;

slint::include_modules!();

fn icon_for_entry(name: &str, is_dir: bool) -> &'static str {
    if is_dir {
        return "📁";
    }
    let ext = std::path::Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "7z" | "zip" | "tar" | "gz" | "tgz" | "rar" | "bz2" | "xz" => "🗜",
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "svg" | "ico" | "tiff" => "🖼",
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "flv" | "wmv" => "🎬",
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" => "🎵",
        "pdf" => "📕",
        "doc" | "docx" | "odt" | "rtf" => "📝",
        "xls" | "xlsx" | "ods" | "csv" => "📊",
        "ppt" | "pptx" | "odp" => "📽",
        "txt" | "md" | "log" => "📄",
        "rs" | "py" | "js" | "ts" | "c" | "cpp" | "h" | "hpp" | "java" | "go" | "rb" | "php"
        | "sh" | "json" | "toml" | "yaml" | "yml" | "html" | "css" | "qml" | "slint" => "💻",
        "exe" | "msi" | "appimage" | "bin" | "deb" | "rpm" => "⚙️",
        "ttf" | "otf" | "woff" | "woff2" => "🔤",
        _ => "📄",
    }
}

fn entries_to_model(entries: Vec<archive::Entry>) -> ModelRc<ArchiveEntry> {
    let model: Vec<ArchiveEntry> = entries
        .into_iter()
        .map(|e| ArchiveEntry {
            icon: SharedString::from(icon_for_entry(&e.name, e.is_dir)),
            name: SharedString::from(e.name),
            size: SharedString::from(e.size_display),
            modified: SharedString::from(e.modified),
            is_dir: e.is_dir,
        })
        .collect();
    ModelRc::new(VecModel::from(model))
}

fn pending_to_model(paths: &[PathBuf]) -> ModelRc<ArchiveEntry> {
    let model: Vec<ArchiveEntry> = paths
        .iter()
        .map(|p| {
            let name = p
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("?")
                .to_string();
            let is_dir = p.is_dir();
            let (size_display, modified) = match std::fs::metadata(p) {
                Ok(meta) => {
                    let size = if is_dir {
                        String::new()
                    } else {
                        archive::human_size(meta.len())
                    };
                    (size, format_mtime(&meta))
                }
                Err(_) => (String::new(), String::new()),
            };
            ArchiveEntry {
                icon: SharedString::from(icon_for_entry(&name, is_dir)),
                name: SharedString::from(name),
                size: SharedString::from(size_display),
                modified: SharedString::from(modified),
                is_dir,
            }
        })
        .collect();
    ModelRc::new(VecModel::from(model))
}

fn format_mtime(meta: &std::fs::Metadata) -> String {
    let Ok(t) = meta.modified() else { return String::new() };
    let Ok(d) = t.duration_since(std::time::UNIX_EPOCH) else { return String::new() };
    let secs = d.as_secs();
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let (y, m, day) = civil_from_days(days);
    format!("{y:04}-{m:02}-{day:02} {:02}:{:02}", rem / 3600, (rem % 3600) / 60)
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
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
    ui.set_dlg_title(SharedString::from(s.dlg_title));
    ui.set_dlg_format_label(SharedString::from(s.dlg_format_label));
    ui.set_dlg_level_label(SharedString::from(s.dlg_level_label));
    ui.set_dlg_password_label(SharedString::from(s.dlg_password_label));
    ui.set_dlg_confirm_text(SharedString::from(s.dlg_confirm_text));
    ui.set_dlg_cancel_text(SharedString::from(s.dlg_cancel_text));
    ui.set_dlg_level_fast(SharedString::from(s.dlg_level_fast));
    ui.set_dlg_level_normal(SharedString::from(s.dlg_level_normal));
    ui.set_dlg_level_max(SharedString::from(s.dlg_level_max));
    ui.set_col_name_label(SharedString::from(s.col_name));
    ui.set_col_size_label(SharedString::from(s.col_size));
    ui.set_col_modified_label(SharedString::from(s.col_modified));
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
            ui.set_entries(pending_to_model(&args));
            ui.set_current_archive(SharedString::from(format!(
                "{} {}",
                args.len(),
                s.files_ready_suffix
            )));
            ui.set_status_text(SharedString::from(s.files_received_hint));
            ui.set_has_archive(true);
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
                ui.set_entries(pending_to_model(&files));
                *pending_sources.borrow_mut() = files;
                ui.set_current_archive(SharedString::from(format!(
                    "{count} {}",
                    s.files_ready_suffix
                )));
                ui.set_status_text(SharedString::from(s.files_selected_hint));
                ui.set_has_archive(true);
            }
        });
    }

    {
        let ui_handle = ui.as_weak();
        let pending_sources = pending_sources.clone();
        let current_lang = current_lang.clone();
        ui.on_open_compress_dialog(move || {
            let ui = ui_handle.unwrap();
            let s = strings(current_lang.get());

            if pending_sources.borrow().is_empty() {
                match rfd::FileDialog::new().pick_files() {
                    Some(files) if !files.is_empty() => {
                        let count = files.len();
                        ui.set_entries(pending_to_model(&files));
                        *pending_sources.borrow_mut() = files;
                        ui.set_current_archive(SharedString::from(format!(
                            "{count} {}",
                            s.files_ready_suffix
                        )));
                        ui.set_status_text(SharedString::from(s.files_selected_hint));
                        ui.set_has_archive(true);
                    }
                    _ => return,
                }
            }

            ui.set_show_compress_dialog(true);
        });
    }

    {
        let ui_handle = ui.as_weak();
        let current_path = current_path.clone();
        let pending_sources = pending_sources.clone();
        let current_lang = current_lang.clone();
        ui.on_compress_confirmed(move || {
            let ui = ui_handle.unwrap();
            let s = strings(current_lang.get());

            let sources = pending_sources.borrow().clone();
            if sources.is_empty() {
                return;
            }

            let format = match ui.get_dlg_format_index() {
                1 => "zip",
                2 => "tar",
                3 => "gzip",
                _ => "7z",
            };
            let mx_level = archive::level_to_mx(ui.get_dlg_level_index());
            let password = ui.get_dlg_password().to_string();
            let password_opt = if password.is_empty() { None } else { Some(password.as_str()) };

            if format == "gzip" && sources.len() > 1 {
                ui.set_status_text(SharedString::from(format!(
                    "{}: {}",
                    s.error_prefix, s.gzip_single_file_error
                )));
                return;
            }

            let default_name = sources[0]
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("archive")
                .to_string()
                + "."
                + archive::format_extension(format);

            let Some(save_path) = rfd::FileDialog::new()
                .add_filter(format, &[archive::format_extension(format)])
                .set_file_name(&default_name)
                .save_file()
            else {
                return;
            };

            ui.set_busy(true);
            ui.set_status_text(SharedString::from(s.creating));
            match archive::create(&save_path, &sources, format, mx_level, password_opt) {
                Ok(()) => {
                    if let Ok(entries) = archive::list_entries(&save_path) {
                        ui.set_entries(entries_to_model(entries));
                    }
                    ui.set_current_archive(SharedString::from(
                        save_path.display().to_string(),
                    ));
                    *current_path.borrow_mut() = Some(save_path);
                    pending_sources.borrow_mut().clear();
                    ui.set_dlg_password(SharedString::from(""));
                    ui.set_has_archive(true);
                    ui.set_status_text(SharedString::from(s.created));
                }
                Err(e) if e == "gzip-single-file" => {
                    ui.set_status_text(SharedString::from(format!(
                        "{}: {}",
                        s.error_prefix, s.gzip_single_file_error
                    )));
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
