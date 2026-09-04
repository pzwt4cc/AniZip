#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    pub fn toggled(self) -> Self {
        match self {
            Lang::En => Lang::Ru,
            Lang::Ru => Lang::En,
        }
    }

    pub fn detect_default() -> Self {
        let lang_env = std::env::var("LANG").unwrap_or_default();
        if lang_env.to_lowercase().starts_with("ru") {
            Lang::Ru
        } else {
            Lang::En
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::Ru => "RU",
        }
    }
}

pub struct Strings {
    pub window_title: &'static str,
    pub group_archive: &'static str,
    pub group_new: &'static str,
    pub btn_open: &'static str,
    pub btn_extract: &'static str,
    pub btn_close: &'static str,
    pub btn_select_files: &'static str,
    pub btn_compress: &'static str,
    pub no_archive: &'static str,
    pub ready: &'static str,
    pub empty_state: &'static str,
    pub col_name: &'static str,
    pub col_size: &'static str,
    pub col_modified: &'static str,

    pub archive_loaded: &'static str,
    pub extracting: &'static str,
    pub extraction_done: &'static str,
    pub creating: &'static str,
    pub created: &'static str,
    pub files_ready_suffix: &'static str,
    pub files_selected_hint: &'static str,
    pub files_received_hint: &'static str,
    pub error_prefix: &'static str,

    pub dlg_title: &'static str,
    pub dlg_format_label: &'static str,
    pub dlg_level_label: &'static str,
    pub dlg_password_label: &'static str,
    pub dlg_confirm_text: &'static str,
    pub dlg_cancel_text: &'static str,
    pub dlg_level_fast: &'static str,
    pub dlg_level_normal: &'static str,
    pub dlg_level_max: &'static str,
    pub gzip_single_file_error: &'static str,
}

pub fn strings(lang: Lang) -> Strings {
    match lang {
        Lang::En => Strings {
            window_title: "Archiver",
            group_archive: "ARCHIVE",
            group_new: "NEW",
            btn_open: "📂 Open",
            btn_extract: "📤 Extract",
            btn_close: "✕ Close",
            btn_select_files: "☑ Select Files",
            btn_compress: "🗜 Compress...",
            no_archive: "No archive open",
            ready: "Ready",
            empty_state: "Open an archive, or select files and press Compress",
            col_name: "Name",
            col_size: "Size",
            col_modified: "Modified",
            archive_loaded: "Archive loaded",
            extracting: "Extracting...",
            extraction_done: "Extraction complete",
            creating: "Creating archive...",
            created: "Archive created",
            files_ready_suffix: "file(s) ready to compress",
            files_selected_hint: "Files selected — press \"Compress\" to save as archive",
            files_received_hint: "Files received — press \"Compress\" to choose where to save",
            error_prefix: "Error",

            dlg_title: "Compression options",
            dlg_format_label: "Format",
            dlg_level_label: "Compression level",
            dlg_password_label: "Password (optional)",
            dlg_confirm_text: "Compress",
            dlg_cancel_text: "Cancel",
            dlg_level_fast: "Fast",
            dlg_level_normal: "Normal",
            dlg_level_max: "Maximum",
            gzip_single_file_error: "GZIP format supports only a single file. Choose 7z, zip or tar instead.",
        },
        Lang::Ru => Strings {
            window_title: "Архиватор",
            group_archive: "АРХИВ",
            group_new: "НОВЫЙ",
            btn_open: "📂 Открыть",
            btn_extract: "📤 Распаковать",
            btn_close: "✕ Закрыть",
            btn_select_files: "☑ Выбрать файлы",
            btn_compress: "🗜 Сжать...",
            no_archive: "Архив не открыт",
            ready: "Готово",
            empty_state: "Откройте архив или выберите файлы и нажмите «Сжать»",
            col_name: "Имя",
            col_size: "Размер",
            col_modified: "Изменён",
            archive_loaded: "Архив загружен",
            extracting: "Распаковка...",
            extraction_done: "Распаковка завершена",
            creating: "Создание архива...",
            created: "Архив создан",
            files_ready_suffix: "файл(ов) готово к сжатию",
            files_selected_hint: "Файлы выбраны — нажмите «Сжать», чтобы сохранить архив",
            files_received_hint: "Файлы получены — нажмите «Сжать», чтобы выбрать куда сохранить",
            error_prefix: "Ошибка",

            dlg_title: "Параметры сжатия",
            dlg_format_label: "Формат",
            dlg_level_label: "Уровень сжатия",
            dlg_password_label: "Пароль (необязательно)",
            dlg_confirm_text: "Сжать",
            dlg_cancel_text: "Отмена",
            dlg_level_fast: "Быстрый",
            dlg_level_normal: "Нормальный",
            dlg_level_max: "Максимальный",
            gzip_single_file_error: "Формат GZIP поддерживает только один файл. Выберите 7z, zip или tar.",
        },
    }
}
