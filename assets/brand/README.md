# The NexusLink mark

The 02 "crossed link" icon: two blue-glass arcs crossing into an X around a
glowing cyan core, four cyan light bars and four endpoint dots. No Waggle Dance
loops or honey drops remain — the app's mark, the tray, the notifications, the
window icons and the Android adaptive icon all use this geometry.

| File | What it is |
|---|---|
| `icon.svg` | The official full-color master (`svg/nexuslink.svg`): transparent, gradients and glow |
| `svg/` | The official SVG vector set: plated, flat, favicon, mono white/dark/currentColor, Android foreground, and a preview PNG |
| `icon-512.png` | The 512 × 512 shipped bitmap icon |
| `windows/`, `macos/`, `hicolor/`, `mono/` | The shipped bitmap icon set |

The apps draw the same mark as filled outlines on a 100 × 100 design grid,
generated from the official SVG geometry: `desktop/app/src/mark.rs` (the
Windows icon, tray and notifications at every size, plus `Icons.qml` and the
Linux symbolic icon through `cargo xtask icons`) and
`android/app/src/main/res/drawable/ic_launcher_*.xml` and `ic_notification.xml`.
Small sizes use the arcs and the core only; from 32 device pixels up the full
mark (bars and dots) is drawn. The palette is the blue/cyan one in
`docs/design/tokens.json`: tile `#0A1220`, glow `#1B4B8F`, core `#5CE1FF`.

The name and the mark are covered by the [trademark policy](../../LICENSES/TRADEMARKS.md).
