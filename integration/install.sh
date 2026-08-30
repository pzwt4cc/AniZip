#!/bin/bash
# Универсальный установщик интеграции AniZip с файловыми менеджерами.
#
# Единого API для контекстных меню во всех Linux DE не существует - каждый
# менеджер использует свой формат (Nautilus/Caja: shell-скрипт, Thunar: XML
# через GUI, Dolphin: kservices5 .desktop, PCManFM/Nemo: свои .desktop-вариации).
# Этот скрипт не изобретает "один файл на всех", а автоматически раскладывает
# уже готовые под каждый менеджер файлы туда, куда нужно, и подставляет
# реальный путь к бинарнику вместо плейсхолдера.
#
# Запуск:
#   ./install.sh                       # автоопределение бинарника и менеджеров
#   ./install.sh /путь/до/sevenz-slint # явно указать бинарник

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

PLACEHOLDER_DESKTOP="/home/YOU/Projects/ani-zip/target/release/sevenz-slint"
PLACEHOLDER_SCRIPT='$HOME/Projects/ani-zip/target/release/sevenz-slint'

BINARY="${1:-$PROJECT_DIR/target/release/sevenz-slint}"

if [ ! -x "$BINARY" ]; then
    echo "Бинарник не найден или не исполняемый: $BINARY"
    echo "Собери проект сначала:  cargo build --release"
    exit 1
fi

echo "Использую бинарник: $BINARY"
echo

patch_desktop_style() {
    # $1 = исходный файл, $2 = куда положить
    sed "s|${PLACEHOLDER_DESKTOP}|${BINARY}|g" "$1" > "$2"
}

patch_script_style() {
    # $1 = исходный файл, $2 = куда положить
    # В shell-скриптах путь задан как BINARY="..." одной строкой -
    # проще и надёжнее переписать всю строку целиком, чем матчить плейсхолдер.
    cp "$1" "$2"
    sed -i "s|^BINARY=.*|BINARY=\"${BINARY}\"|" "$2"
}

installed_any=false

# 1. Универсальный .desktop - работает как минимум как "Открыть с помощью"
#    в любом менеджере, независимо от того, что ниже определится.
mkdir -p ~/.local/share/applications
patch_desktop_style "$SCRIPT_DIR/archiver.desktop" ~/.local/share/applications/archiver.desktop
command -v update-desktop-database >/dev/null && update-desktop-database ~/.local/share/applications 2>/dev/null
echo "[+] .desktop установлен -> появится в 'Открыть с помощью' и как обработчик архивов везде"
installed_any=true

# 2. Dolphin (KDE)
if command -v dolphin >/dev/null 2>&1; then
    mkdir -p ~/.local/share/kio/servicemenus ~/.local/share/kservices5
    patch_desktop_style "$SCRIPT_DIR/dolphin-compress.desktop" ~/.local/share/kio/servicemenus/dolphin-compress.desktop
    patch_desktop_style "$SCRIPT_DIR/dolphin-compress.desktop" ~/.local/share/kservices5/dolphin-compress.desktop
    echo "[+] Dolphin: пункт контекстного меню установлен (перезапусти Dolphin или kbuildsycoca5/6)"
fi

# 3. Nautilus (GNOME Files) - через классический механизм Scripts
if command -v nautilus >/dev/null 2>&1; then
    mkdir -p ~/.local/share/nautilus/scripts
    patch_script_style "$SCRIPT_DIR/nautilus-compress.sh" ~/.local/share/nautilus/scripts/"Compress with Archiver"
    chmod +x ~/.local/share/nautilus/scripts/"Compress with Archiver"
    echo "[+] Nautilus: скрипт установлен (ПКМ -> Scripts). Если пункта нет - в твоей версии GNOME Files (43+) Scripts убрали, используй 'Открыть с помощью'"
fi

# 4. Caja (MATE) - тот же механизм Scripts, что у старого Nautilus
if command -v caja >/dev/null 2>&1; then
    mkdir -p ~/.local/share/caja/scripts
    patch_script_style "$SCRIPT_DIR/caja-compress.sh" ~/.local/share/caja/scripts/"Compress with Archiver"
    chmod +x ~/.local/share/caja/scripts/"Compress with Archiver"
    echo "[+] Caja: скрипт установлен (ПКМ -> Scripts)"
fi

# 5. PCManFM / PCManFM-Qt - DES-EMA custom actions
if command -v pcmanfm >/dev/null 2>&1 || command -v pcmanfm-qt >/dev/null 2>&1; then
    mkdir -p ~/.local/share/file-manager/actions
    patch_desktop_style "$SCRIPT_DIR/pcmanfm-compress.desktop" ~/.local/share/file-manager/actions/compress-with-archiver.desktop
    echo "[+] PCManFM/PCManFM-Qt: custom action установлен (перезапусти менеджер, чтобы подхватил)"
fi

# 6. Nemo (Cinnamon)
if command -v nemo >/dev/null 2>&1; then
    mkdir -p ~/.local/share/nemo/actions
    patch_desktop_style "$SCRIPT_DIR/nemo-compress.nemo_action" ~/.local/share/nemo/actions/compress-with-archiver.nemo_action
    echo "[+] Nemo: action установлен"
    command -v nemo >/dev/null && nemo -q >/dev/null 2>&1 || true
fi

# 7. Thunar - Thunar не умеет ставить custom actions из файла, только
#    руками через GUI или сам ~/.config/Thunar/uca.xml. Готовим финальный
#    XML с уже подставленным путём, чтобы оставалось просто вставить блок.
if command -v thunar >/dev/null 2>&1; then
    mkdir -p "$SCRIPT_DIR/generated"
    patch_desktop_style "$SCRIPT_DIR/thunar-uca.xml" "$SCRIPT_DIR/generated/thunar-uca-ready.xml"
    echo "[i] Thunar: не ставится автоматически. Готовый XML с твоим путём лежит в"
    echo "    $SCRIPT_DIR/generated/thunar-uca-ready.xml"
    echo "    Вставь блок <action>...</action> из него в ~/.config/Thunar/uca.xml"
    echo "    (в существующий <actions> блок), либо добавь вручную через"
    echo "    Thunar -> Edit -> Configure custom actions..."
fi

echo
echo "Готово. Dolphin/Nautilus/Caja/Nemo/PCManFM обычно нужно перезапустить,"
echo "чтобы подхватить новые пункты меню."
