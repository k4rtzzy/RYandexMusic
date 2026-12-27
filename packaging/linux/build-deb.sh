#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
NATIVE_DIR="${ROOT_DIR}/ryandex-native"
TARGET_DIR="${CARGO_TARGET_DIR:-${NATIVE_DIR}/target}"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "${NATIVE_DIR}/Cargo.toml" | head -n1)"
ARCH="amd64"
PKG_NAME="ryandexmusic_${VERSION}_${ARCH}"
DIST_DIR="${ROOT_DIR}/dist/linux"
STAGE_ROOT="$(mktemp -d)"
trap 'rm -rf "${STAGE_ROOT}"' EXIT
PKG_DIR="${STAGE_ROOT}/${PKG_NAME}"

BIN_SRC="${TARGET_DIR}/release/ryandex-native"
if [[ ! -f "${BIN_SRC}" ]]; then
    echo "Бинарник не найден, запускаю сборку..."
    (cd "${NATIVE_DIR}" && cargo build --release)
fi

mkdir -p "${DIST_DIR}"
mkdir -p "${PKG_DIR}/DEBIAN"
mkdir -p "${PKG_DIR}/usr/bin"
mkdir -p "${PKG_DIR}/usr/share/applications"
mkdir -p "${PKG_DIR}/usr/share/icons/hicolor/64x64/apps"
chmod 755 "${PKG_DIR}/DEBIAN"

install -m 755 "${BIN_SRC}" "${PKG_DIR}/usr/bin/ryandexmusic"
install -m 644 "${NATIVE_DIR}/assets/icon_64.png" "${PKG_DIR}/usr/share/icons/hicolor/64x64/apps/ryandexmusic.png"
install -m 644 "${ROOT_DIR}/packaging/linux/ryandexmusic.desktop" "${PKG_DIR}/usr/share/applications/ryandexmusic.desktop"

cat > "${PKG_DIR}/DEBIAN/control" <<EOF
Package: ryandexmusic
Version: ${VERSION}
Section: sound
Priority: optional
Architecture: ${ARCH}
Depends: libc6, libasound2t64 | libasound2, libgtk-3-0t64 | libgtk-3-0, libayatana-appindicator3-1 | libappindicator3-1, libgl1
Maintainer: k4rtzzy <https://github.com/k4rtzzy/RYandexMusic>
Homepage: https://github.com/k4rtzzy/RYandexMusic
Description: Lightweight native Rust desktop client for Yandex Music
 Native eframe/egui client without Electron, Chromium, or WebView2.
 Includes My Wave with 104 station presets, synced LRCLIB lyrics,
 10-band equalizer, MPRIS2 media controls, Discord RPC, and LRU track cache.
EOF

dpkg-deb --build --root-owner-group "${PKG_DIR}" "${DIST_DIR}/RYandexMusic-Linux-x86_64.deb"
echo "==> Готово: ${DIST_DIR}/RYandexMusic-Linux-x86_64.deb"
