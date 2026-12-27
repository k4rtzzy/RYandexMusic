#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
NATIVE_DIR="${ROOT_DIR}/ryandex-native"
TARGET_DIR="${CARGO_TARGET_DIR:-${NATIVE_DIR}/target}"
DIST_DIR="${ROOT_DIR}/dist/linux"
STAGE_DIR="${DIST_DIR}/RYandexMusic-Linux-x86_64"

echo "==> Проверка unit-тестов..."
(cd "${NATIVE_DIR}" && cargo test)

echo "==> Сборка release-версии ryandex-native..."
(cd "${NATIVE_DIR}" && cargo build --release)

echo "==> Подготовка архива..."
rm -rf "${STAGE_DIR}"
mkdir -p "${STAGE_DIR}"

cp "${TARGET_DIR}/release/ryandex-native" "${STAGE_DIR}/ryandexmusic"
chmod 755 "${STAGE_DIR}/ryandexmusic"
cp "${NATIVE_DIR}/assets/icon_64.png" "${STAGE_DIR}/ryandexmusic.png"
cp "${ROOT_DIR}/packaging/linux/ryandexmusic.desktop" "${STAGE_DIR}/ryandexmusic.desktop"
cp "${ROOT_DIR}/packaging/linux/install.sh" "${STAGE_DIR}/install.sh"
chmod 755 "${STAGE_DIR}/install.sh"
cp "${ROOT_DIR}/LICENSE" "${STAGE_DIR}/LICENSE"
cp "${ROOT_DIR}/README.md" "${STAGE_DIR}/README.md"

tar -C "${DIST_DIR}" -czf "${DIST_DIR}/RYandexMusic-Linux-x86_64.tar.gz" "RYandexMusic-Linux-x86_64"
echo "==> Готово: ${DIST_DIR}/RYandexMusic-Linux-x86_64.tar.gz"
