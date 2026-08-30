#!/bin/bash
# Caja (MATE Files) integration.
#
# Caja - форк старого GTK3 Nautilus и сохранил его механизм "Scripts",
# который сам Nautilus в новых версиях (GTK4, 43+) убрал. Переменная
# окружения тут с префиксом CAJA_ вместо NAUTILUS_, в остальном идентично
# nautilus-compress.sh.
#
# Установка:
#   mkdir -p ~/.local/share/caja/scripts
#   cp caja-compress.sh ~/.local/share/caja/scripts/"Compress with Archiver"
#   chmod +x ~/.local/share/caja/scripts/"Compress with Archiver"
#
# После этого: выделяешь файлы в Caja -> правая кнопка -> Scripts ->
# "Compress with Archiver".
#
# ВАЖНО: замени BINARY на реальный путь к собранному бинарнику.

BINARY="$HOME/Projects/ani-zip/target/release/sevenz-slint"

IFS=$'\n' read -rd '' -a FILES <<< "$CAJA_SCRIPT_SELECTED_FILE_PATHS"
"$BINARY" "${FILES[@]}"
