#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Additional permission: LICENSES/APP-STORE-EXCEPTION.md
#
# Puts NexusLink's icons into a hicolor tree for a package: the mark at every
# hicolor size, drawn from desktop/app/src/mark.rs (`cargo xtask hicolor`), so
# each size has its own hand-tuned geometry instead of a scaled 512 px image;
# the scalable SVG; and the one-colour symbolic icon panels recolor.
#
# Usage: install-icons.sh <.../share/icons/hicolor>
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../../.." && pwd)"
DEST="${1:?usage: install-icons.sh <hicolor folder>}"

# The brand set ships a hand-scaled PNG at every hicolor size; use those
# when present so packages show the same "crossed link" artwork as the
# Windows and macOS builds. The vector mark is only the fallback.
BRAND_ICONS="${REPO_ROOT}/assets/brand/hicolor"
if [ -d "${BRAND_ICONS}" ]; then
    (cd "${BRAND_ICONS}" && find . -type f -name '*.png' -print) | while IFS= read -r icon; do
        install -Dm 0644 "${BRAND_ICONS}/${icon}" "${DEST}/${icon}"
    done
elif command -v cargo >/dev/null 2>&1; then
    (cd "${REPO_ROOT}" && cargo xtask hicolor "${DEST}")
else
    echo "warning: cargo isn't installed, so only the 512 px icon goes in" >&2
    install -Dm 0644 "${REPO_ROOT}/assets/brand/icon-512.png" "${DEST}/512x512/apps/nexuslink.png"
fi
install -Dm 0644 "${REPO_ROOT}/assets/brand/icon.svg" "${DEST}/scalable/apps/nexuslink.svg"
install -Dm 0644 "${SCRIPT_DIR}/nexuslink-symbolic.svg" "${DEST}/symbolic/apps/nexuslink-symbolic.svg"
