#!/bin/bash
# Удаляет всё, что мог поставить install.sh. Ничего в системе, кроме
# этих файлов, не остаётся - никакого фонового процесса/сервиса install.sh
# не создавал, поэтому "выключать" по сути нечего, только подчистить файлы.

set -e

rm -f ~/.local/share/applications/archiver.desktop
rm -f ~/.local/share/kio/servicemenus/dolphin-compress.desktop
rm -f ~/.local/share/kservices5/dolphin-compress.desktop
rm -f ~/.local/share/nautilus/scripts/"Compress with Archiver"
rm -f ~/.local/share/caja/scripts/"Compress with Archiver"
rm -f ~/.local/share/file-manager/actions/compress-with-archiver.desktop
rm -f ~/.local/share/nemo/actions/compress-with-archiver.nemo_action

command -v update-desktop-database >/dev/null && update-desktop-database ~/.local/share/applications 2>/dev/null

echo "Готово. Пункты меню исчезнут после перезапуска файлового менеджера."
echo "Не забудь: если добавлял блок вручную в ~/.config/Thunar/uca.xml,"
echo "его придётся убрать оттуда самому через Thunar -> Configure custom actions."
