#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Additional permission: LICENSES/APP-STORE-EXCEPTION.md
#
# Runs nexuslink-agent wherever this PC's NexusLink keeps it.
#
#   sh agent.sh <run> <arguments for nexuslink-agent>...
#   sh agent.sh <run> start     opens NexusLink's window, starting it if it's closed
#
# <run> is ignored. It makes two equal commands differ: Plasma would take the
# second for the first and give it the old answer.
#
# With no nexuslink-agent it answers as one would, in JSON: `app_closed` when
# NexusLink is in the app menu, or else `not_installed`.
shift

data="${XDG_DATA_HOME:-$HOME/.local/share}"

in_app_menu() {
    dirs="$data:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}:"
    while [ -n "$dirs" ]; do
        [ ! -f "${dirs%%:*}/applications/nexuslink.desktop" ] || return 0
        dirs="${dirs#*:}"
    done
    return 1
}

if [ "$1" = start ]; then
    if in_app_menu; then
        for launcher in "kstart --application" gtk-launch; do
            # Two words where there are two.
            # shellcheck disable=SC2086
            if command -v "${launcher%% *}" >/dev/null; then exec $launcher nexuslink; fi
        done
    fi
    exec setsid -f nexuslink-desktop >/dev/null 2>&1
fi

# On the PATH (Nix), from the .deb or .rpm, from the AUR or the tarball as
# root, and from the tarball in the home folder.
for agent in "$(command -v nexuslink-agent)" \
    /usr/lib/nexuslink/nexuslink-agent \
    /opt/nexuslink/nexuslink-agent \
    "$data/nexuslink-app/nexuslink-agent" \
    "$HOME/.local/bin/nexuslink-agent" \
    "$HOME/.nix-profile/bin/nexuslink-agent"; do
    if [ -n "$agent" ] && [ -x "$agent" ]; then exec "$agent" "$@"; fi
done

# An AppImage has it inside, next to the app: there while NexusLink runs.
# Linux cuts a process's name to 15 letters.
for pid in $(pgrep -u "$(id -u)" -x nexuslink-desk); do
    app="$(readlink "/proc/$pid/exe")" || continue
    if [ -x "${app%/*}/nexuslink-agent" ]; then exec "${app%/*}/nexuslink-agent" "$@"; fi
done

if in_app_menu; then
    echo '{"ok":false,"error":"app_closed"}'
    exit 3
fi
echo '{"ok":false,"error":"not_installed"}'
exit 127
