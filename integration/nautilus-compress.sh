#!/bin/bash
# Nautilus (GNOME Files) integration.
#
# Установка:
#   mkdir -p ~/.local/share/nautilus/scripts
#   cp nautilus-compress.sh ~/.local/share/nautilus/scripts/"Compress with Archiver"
#   chmod +x ~/.local/share/nautilus/scripts/"Compress with Archiver"
#
# После этого: выделяешь файлы в Nautilus -> правая кнопка -> Scripts ->
# "Compress with Archiver". Nautilus передаёт выделенные пути через
# переменную окружения NAUTILUS_SCRIPT_SELECTED_FILE_PATHS (по одному на строку).
#
# ВАЖНО: замени BINARY на реальный путь к собранному бинарнику
# (обычно ~/Projects/ani-zip/target/release/sevenz-slint после `cargo build --release`).

BINARY="$HOME/Projects/ani-zip/target/release/sevenz-slint"

IFS=$'\n' read -rd '' -a FILES <<< "$NAUTILUS_SCRIPT_SELECTED_FILE_PATHS"
"$BINARY" "${FILES[@]}"
