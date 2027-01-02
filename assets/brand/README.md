# The NexusLink mark

The Waggle Dance: two loops, the phone and the PC, around a drop of nexus,
tilted like the run of a honeybee's waggle dance, which is how bees tell each
other where to find nexus.

| File | What it is |
|---|---|
| `icon.svg` | The full-color app icon: espresso tile, warm glow, honey rim |
| `icon-flat.svg` | The same without the glow and highlights, for flat contexts |
| `icon-mono.svg` | The mark alone in white, for one-color uses (notifications, themed icons) |
| `icon-512.png` | `icon.svg` at 512 × 512 |

The apps draw the mark themselves from the same geometry:
`desktop/app/src/mark.rs` (the Windows icon, tray and notifications at every
size) and `android/app/src/main/res/drawable/ic_launcher_*.xml` and
`ic_notification.xml`.

The 02 "crossed link" icon: blue glass arcs around a cyan core. The
vector mark drawn at runtime uses the blue/cyan palette in
`docs/design/tokens.json`: tile `#0A1220`, glow `#1B4B8F`, rim and core
`#5CE1FF`. `icon-512.png`, `windows/`, `macos/`, `hicolor/` and `mono/`
are the shipped bitmap icon set.

The name and the mark are covered by the [trademark policy](../../LICENSES/TRADEMARKS.md).
