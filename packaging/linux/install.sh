#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${HOME}/.local/bin"
APP_DIR="${HOME}/.local/share/applications"
ICON_DIR="${HOME}/.local/share/icons/hicolor/64x64/apps"

if [[ "${1:-}" == "--uninstall" ]]; then
    rm -f "${BIN_DIR}/ryandexmusic"
    rm -f "${APP_DIR}/ryandexmusic.desktop"
    rm -f "${ICON_DIR}/ryandexmusic.png"
    command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "${APP_DIR}" >/dev/null 2>&1 || true
    command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t -f "${HOME}/.local/share/icons/hicolor" >/dev/null 2>&1 || true
    echo "RYandexMusic удалён из ${BIN_DIR}."
    exit 0
fi

BIN_SRC=""
if [[ -f "${SCRIPT_DIR}/ryandexmusic" ]]; then
    BIN_SRC="${SCRIPT_DIR}/ryandexmusic"
elif [[ -f "${SCRIPT_DIR}/../../ryandex-native/target/release/ryandex-native" ]]; then
    BIN_SRC="${SCRIPT_DIR}/../../ryandex-native/target/release/ryandex-native"
else
    echo "Ошибка: бинарник ryandexmusic не найден. Сначала выполните сборку (build-linux.sh)." >&2
    exit 1
fi

ICON_SRC=""
if [[ -f "${SCRIPT_DIR}/ryandexmusic.png" ]]; then
    ICON_SRC="${SCRIPT_DIR}/ryandexmusic.png"
elif [[ -f "${SCRIPT_DIR}/../../ryandex-native/assets/icon_64.png" ]]; then
    ICON_SRC="${SCRIPT_DIR}/../../ryandex-native/assets/icon_64.png"
fi

mkdir -p "${BIN_DIR}" "${APP_DIR}" "${ICON_DIR}"
install -m 755 "${BIN_SRC}" "${BIN_DIR}/ryandexmusic"
if [[ -n "${ICON_SRC}" ]]; then
    install -m 644 "${ICON_SRC}" "${ICON_DIR}/ryandexmusic.png"
fi

sed "s|^Exec=.*|Exec=${BIN_DIR}/ryandexmusic|" "${SCRIPT_DIR}/ryandexmusic.desktop" > "${APP_DIR}/ryandexmusic.desktop"
chmod 644 "${APP_DIR}/ryandexmusic.desktop"

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "${APP_DIR}" >/dev/null 2>&1 || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t -f "${HOME}/.local/share/icons/hicolor" >/dev/null 2>&1 || true

echo "RYandexMusic установлен!"
echo "  Бинарник: ${BIN_DIR}/ryandexmusic"
echo "  Ярлык:    ${APP_DIR}/ryandexmusic.desktop"
echo "  Иконка:   ${ICON_DIR}/ryandexmusic.png"
echo ""
echo "Для удаления запустите: ${BASH_SOURCE[0]} --uninstall"
