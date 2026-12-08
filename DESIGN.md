# Twin design library

This file describes how Twin looks and behaves today, read from the code in `mac/Sources/Twin` (SwiftUI)
and `linux/src` (ratatui). Anyone changing either UI should read it first and keep to it. The same
tokens are in `design/tokens.json`. File and line references are to the commit this file was added
in.

## Purpose and personality

An installer, not a dashboard. Six steps run down the left (Welcome, Connect, Diagnose, Choose,
Sync, Done) with one thing to do on the right, and then Twin gets out of the way. It is one product
in two native outfits: SwiftUI and SF Symbols on the Mac, ANSI colours and Nerd Font glyphs in the
terminal. The steps, words and order are the same in both.

Who it is for: someone with a Mac laptop and an Omarchy (Arch) workstation who wants the same Claude
sessions, repos, dotfiles, shell history and tmux layouts on both, without learning rsync.

## Two skins, one structure

| | macOS (`mac/`) | Omarchy TUI (`linux/`) |
|---|---|---|
| Toolkit | SwiftUI, macOS 15+ | ratatui + crossterm |
| Colour | System accent plus green, orange and red for status | 16 ANSI colours only, so it inherits the active Omarchy theme |
| Icons | SF Symbols | Nerd Font glyphs, with an ASCII fallback (`twin-tui --ascii`) |
| Window | Fixed 760 × 500, hidden title bar | Floating Hyprland window 1100 × 640, centred (`install.sh` window rules) |
| Steps | Sidebar, 200 pt | Sidebar, 22 columns |
| Actions | Back and Continue in a bottom bar | Key hints in a one-row bottom bar, plus the mouse |

## Tokens: macOS

### Colour

Twin ships no colour asset, so `Color.accentColor` is the user's accent from System Settings. The
app follows the Mac's personality rather than imposing its own. Status colours are system colours.
Hex values are the macOS 15 reference for designers (macOS 26 shifts some slightly). Never
hard-code them.

| Token | SwiftUI | Light | Dark | Used for |
|---|---|---|---|---|
| `accent` | `Color.accentColor` | user's accent (default `#007AFF`) | user's accent (default `#0A84FF`) | Every `SymbolIcon`, sidebar logo, current step icon, peer device icons, member presence icons, Welcome mini-steps, selected card stroke, prominent buttons |
| `accent.wash` | `Color.accentColor.opacity(0.12)` | accent at 12% | accent at 12% | Current step row background in the sidebar (`RootView.swift:38`) |
| `status.ok` | `.green` | `#28CD41` | `#32D74B` | `StatusDot` ok, completed steps in the sidebar, "All good", Done seal "In sync" |
| `status.warn` | `.orange` | `#FF9500` | `#FF9F0A` | `StatusDot` warn, `ErrorBanner` icon, Done "Finished with issues" |
| `status.warn.wash` | `.orange.opacity(0.12)` | `#FF95001F` | `#FF9F0A1F` | `ErrorBanner` background |
| `status.fail` | `.red` | `#FF3B30` | `#FF453A` | `StatusDot` fail, "Blocked by:" line on Diagnose |
| `text.primary` | `.primary` | `#000000` at 85% | `#FFFFFF` at 85% | Titles, names |
| `text.secondary` | `.secondary` | `#000000` at 50% | `#FFFFFF` at 55% | Taglines, captions, card messages, byte counts |
| `text.tertiary` | `.tertiary` | `#000000` at 26% | `#FFFFFF` at 25% | Item location paths, "Nothing found yet.", chevron, `twin attach` hint |
| `icon.absent` | `Color.secondary.opacity(0.3)` | `#000000` at 15% | `#FFFFFF` at 17% | Laptop or desktop icon when a member is missing on that machine (`ChooseView.swift:75-76`) |
| `card.fill` | `.background.secondary` | ≈ `#F5F5F5` | ≈ `#2A2A2A` | Every card (`Components.swift:67`) |
| `card.stroke` | `Color.primary.opacity(0.08)` | `#00000014` | `#FFFFFF14` | Unselected card border, 1 pt |
| `chip.fill` | `.quaternary` | `#0000001A` | `#FFFFFF1A` | Side chip on Diagnose cards ("This Mac", "Other", "Pair") |

### Type

System font (SF Pro) throughout. The one exception is the pairing code, which uses SF Pro Rounded.

| Token | SwiftUI | Used for |
|---|---|---|
| `display` | `.largeTitle.weight(.bold)` | "Twin" on Welcome, "In sync" or "Finished with issues" on Done |
| `title` | `.title2.weight(.semibold)` | Step titles ("What to sync", "Both machines", "Sync", "Find the other machine", "Connected to …"), sidebar wordmark |
| `tagline` | `.title3` | "Two machines. One workspace." |
| `action.big` | `.title3.weight(.medium)` | `BigButton` label |
| `card.title` | `.headline` | Item, check and peer names, "Same code on both screens?" |
| `body` | `.callout` | Explanations, member names, error banner, summary lines |
| `meta` | `.caption` | Counts and sizes, card messages, Show/Hide, status line under titles |
| `meta.small` | `.caption2` | Member detail. Side chip uses `.caption2.weight(.medium)`. |
| `code.path` | `.caption2.monospaced()` / `.caption.monospaced()` | Item locations, conflict paths, sub-step ids |
| `numeric` | `.caption.monospacedDigit()` | Member byte sizes, right-aligned in a 64 pt column |
| `address` | `.callout.monospaced()` | Paired machine's address |
| `pairing.code` | `.system(size: 44, weight: .semibold, design: .rounded).monospacedDigit()`, kerning 6 | The six-digit code in `CodeSheet` |

### Symbol sizes

| Size | Where |
|---|---|
| 72 pt | Welcome hero (`SymbolIcon`), Done seal (`Image`) |
| 64 pt | "Connected" checkmark |
| 56 pt | Wi-Fi on Connect, sync mark on the empty Sync screen |
| 40 pt | Lock on the pairing sheet |
| 26 pt | Item cards and sync rows |
| 22 pt | Diagnose cards |
| `.title2` | Sidebar logo, Welcome mini-steps, peer device icon |

`SymbolIcon` reserves `size + 12` points square, so icons of different sizes line up in rows.

### Spacing and size

| Token | Value | Where |
|---|---|---|
| `window` | 760 × 500, fixed | `TwinApp.swift:18`, `.windowResizability(.contentSize)` |
| `sidebar.width` | 200 pt | `RootView.swift:46` |
| `sidebar.padding` | 20 pt | |
| `sidebar.row` | 6 pt vertical, 8 pt horizontal, 4 pt between rows, 10 pt icon to label | |
| `screen.padding.centred` | 30 pt | Welcome, Connect, Done: screens with one centred subject |
| `screen.padding.list` | 24 pt | Diagnose, Choose, Sync: screens with a header and a grid or list |
| `bottomBar.padding` | 14 pt | |
| `card.padding` | 12 pt | `.card()` |
| `grid.gap` | 12 pt on Choose (columns adaptive, min 220), 10 pt on Diagnose (min 160) | |
| `sheet` | 360 pt wide, 28 pt padding, 18 pt stack gap | `CodeSheet` |
| `list.maxWidth` | 380 pt peers list, 420 pt error banner | |
| `bigButton.minWidth` | 240 pt, 6 pt extra vertical padding | |

### Radii

| Token | Value | Where |
|---|---|---|
| `card` | 12 pt, continuous corners | `CardBackground` |
| `banner` | 8 pt | `ErrorBanner` |
| `sidebar.selection` | 6 pt | Current step background |
| `chip` | Capsule | Side chip |
| `appIcon` | 22% of the icon's side | Generated icon |

### Materials and Liquid Glass

- **Sidebar**: `.ultraThinMaterial` (`RootView.swift:47`). The only material.
- **Cards**: `.background.secondary`, an opaque fill rather than a material.
- **Liquid Glass**: nothing calls `glassEffect`. On macOS 26 builds the system draws prominent
  buttons, checkboxes and switches in its own style. The package targets macOS 15, so any glass
  added later must sit behind `if #available(macOS 26, *)`. If glass is added, it belongs on the
  controls layer (the bottom bar), with cards and lists staying calm and opaque underneath.

### Shadows

None.

### Motion

| Token | Value | Where |
|---|---|---|
| `pulse` | `.symbolEffect(.pulse, isActive:)` | The only animation in the Mac app. Always on for the Welcome mark and the pairing lock; on while busy for the Wi-Fi icon (searching) and for Diagnose and Sync rows whose state is `running`. |
| `step.change` | none | Steps cut instantly. There is no `withAnimation` or `.transition` anywhere. |
| `progress` | `ProgressView` | Small spinner in `BigButton` and next to a peer being paired; mini spinner for running `StatusDot`; linear bar in a sync row once `total > 0`. |

### Icons (SF Symbols)

| Meaning | Symbol |
|---|---|
| Twin, Sync step, sync action | `arrow.triangle.2.circlepath` |
| Welcome step | `hand.wave` |
| Connect step | `link` (also the paired-machine label in the sidebar) |
| Diagnose step and Check action | `stethoscope` |
| Choose step | `checklist` |
| Done step | `checkmark.seal` (`checkmark.seal.fill` on the Done screen) |
| Completed step | `checkmark.circle.fill` |
| Find | `magnifyingglass`; Wi-Fi hero `wifi` |
| Mac / Linux machine | `laptopcomputer` / `desktopcomputer` |
| Pairing | `lock.shield` |
| Tailscale link | `globe` |
| Conflicts | `doc.on.doc` |
| Status | `circle` pending, `checkmark.circle.fill` ok, `exclamationmark.triangle.fill` warn, `xmark.circle.fill` fail, `minus.circle` skipped |
| Dismiss | `xmark` |
| Items (from `core/twin-core/src/inventory.rs`) | Claude `sparkles`, Git `arrow.triangle.branch`, Dotfiles `doc.text`, History `clock.arrow.circlepath`, Terminal `terminal`, Folders `folder` |
| Checks (`DiagnoseView.swift:3-7`) | ssh `network`, rsync `arrow.left.arrow.right`, git `arrow.triangle.branch`, tmux `terminal`, et `bolt.horizontal`, atuin `clock.arrow.circlepath`, chezmoi `doc.text`, claude `sparkles`, disk `internaldrive`, conflicts `exclamationmark.triangle`, twin `arrow.triangle.2.circlepath`; anything else `questionmark.circle` |

**App icon** (drawn by `mac/build.sh`; the `.icns` is not committed): a rounded square inset 4%,
corner radius 22%, filled with a top-to-bottom gradient from ≈ `#3380FF` to ≈ `#1A40BF` (calibrated
RGB 0.20/0.50/1.0 to 0.10/0.25/0.75), with a white `arrow.triangle.2.circlepath` at 52% of the
icon's size, medium weight. On Linux, `install.sh` writes a `.desktop` entry with the generic theme
icon `utilities-terminal`.

## Tokens: Omarchy TUI

The TUI uses only the 16 ANSI colours plus the terminal's default foreground and background, so
it has no hex values by design: every colour is whatever the active Omarchy theme maps that ANSI
slot to. Don't add RGB or 256-colour values. That would break theme inheritance.

| Token | ANSI | Used for |
|---|---|---|
| `accent` | `Color::Cyan` | Logo, icons, current step arrow, focused card border, big button background, gauge, pairing code, "f fix" hint, the modal border |
| `muted` | `Color::DarkGray` (bright black) | Pending and future steps, explanations, card borders at rest, key-cap background, sizes and paths |
| `ok` | `Color::Green` | Done checks, selected checkbox, selected card border, `y` key cap |
| `warn` | `Color::Yellow` | Warn state, error text in the hint bar, "auto-commit" tag, conflicts line |
| `fail` | `Color::Red` | Fail state, "blocked by:" line, `n` key cap |
| `on-accent` | `Color::Black` | Text on cyan buttons and on key caps; gauge background |
| default | terminal fg/bg | Body text |

| Style | Where |
|---|---|
| Bold | Titles, item and peer names, current step, button labels, card titles |
| Border: rounded, muted | Card at rest |
| Border: rounded, green | Card selected (Choose) |
| Border: thick, cyan | Card with keyboard focus |
| Border: double, cyan, " Pairing " title | Pairing code modal |
| Left border, muted | Divides sidebar from content |

| Layout token | Value |
|---|---|
| Sidebar | 22 columns |
| Content | min 30 columns, inset 2 columns and 1 row inside the divider |
| Hint bar | 1 row at the bottom |
| Welcome block | centred, ≤ 60 wide, 14 tall |
| Peer card | ≤ 50 wide, 3 tall, centred |
| Diagnose grid | `width / 26` columns, clamped to 1 to 4, cards 5 rows tall |
| Choose card | full width, 3 rows (plus one per member when expanded) |
| Pairing modal | 44 × 9, centred, clears what is behind it |
| Done block | centred, ≤ 70 wide, 16 tall |

| Motion | Value |
|---|---|
| Spinner | Braille `⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏` (10 frames), ASCII `| / - \` (4 frames). One frame per pass of the event loop, which waits at most 50 ms for input. |

**Glyphs** (`linux/src/icons.rs`, Nerd Font, with the ASCII fallback in brackets): logo and sync
󰓦 (`<>`, `~`), connect 󰌷 (`@`), diagnose 󰓙 (`?`), check 󰄬 (`+`), cross 󰅖 (`x`), warn 󰀦 (`!`),
dot 󰝦 (`o`), arrow 󰅂 (`>`), laptop 󰌢 (`L`), desktop 󰍹 (`D`), wifi 󰖩 (`(( ))`), lock 󰌾 (`#`),
checkbox 󰄲 / 󰄱 (`[x]` / `[ ]`). Item and check glyphs are in `icons::for_id`.

## Components

### macOS

All in `mac/Sources/Twin/Views/`.

| Component | File | What it is | States |
|---|---|---|---|
| `SymbolIcon` | `Components.swift:47` | SF Symbol in the accent, hierarchical rendering, framed `size + 12` | **default**; **active**: pulses (`pulse: true`) |
| `BigButton` | `Components.swift:25` | The step's own action (Find, Check, Sync): prominent, large, ≥ 240 pt | **default**: symbol + title; **busy (loading)**: small spinner replaces the symbol, title changes ("Looking…"), button disabled; **disabled**: only while busy |
| `StatusDot` | `Components.swift:8` | 16 pt status glyph | **pending** `circle` tertiary; **running** mini spinner; **ok** green check; **warn** orange triangle; **fail** red cross; **skipped** `minus.circle` secondary |
| `.card(selected:disabled:)` | `Components.swift:61` | 12 pt padding, `.background.secondary`, 12 pt continuous radius, hairline stroke | **default**: 1 pt stroke at 8% primary; **selected**: 2 pt accent stroke; **disabled**: opacity 0.45 (never used today); **hover/pressed**: none |
| `ErrorBanner` | `Components.swift:75` | Orange triangle, up to 3 lines of callout, dismiss ✕, orange 12% fill, 8 pt radius | Shown when `state.error` is set, in the bottom bar; ✕ clears it |
| `ItemCard` | `ChooseView.swift:29` | One syncable item: icon, name, "count · size", location, checkbox, "Show N" disclosure | **selected / unselected** (accent stroke); **expanded** lists `MemberRow`s; the toggle label flips to "Hide" |
| `MemberRow` | `ChooseView.swift:61` | Checkbox, name and detail, presence icons for this Mac and the other machine, size; for Git a mini auto-commit switch | **on / off** checkbox; presence icon in accent when present, faded when absent |
| `CheckCard` | `DiagnoseView.swift:46` | Check icon, `StatusDot`, name, side chip, message (≤ 2 lines), Fix | **running**: icon pulses, spinner; **fixable**: "Fix" button (small), disabled while busy |
| `ItemProgressRow` | `SyncView.swift:43` | Item icon, name, live message, `StatusDot`, progress bar, sub-steps indented 38 pt | **waiting**: "Waiting…"; **running**: pulse plus a linear bar once totals arrive; **ok / warn / fail** via `StatusDot`; sub-steps each get their own dot |
| Peer row | `ConnectView.swift:24` | Plain button in a `.card()`: device icon, name, "Os · address", chevron | **default**: chevron; **pairing (loading)**: small spinner instead of the chevron; **hover/pressed**: none (plain style) |
| `CodeSheet` | `RootView.swift:81` | Pairing confirmation sheet | Pulsing lock, the code, Cancel (Esc) and Confirm (Return, prominent) |
| Sidebar step row | `RootView.swift:28` | Step symbol and title | **done**: green `checkmark.circle.fill`, secondary title; **current**: accent symbol, semibold title, 12% accent wash, 6 pt radius; **upcoming**: secondary |
| Bottom bar | `RootView.swift:61` | Error banner on the leading side; Back and Continue on the trailing side | Back hidden on Welcome and Done, disabled while busy; Continue disabled until `canContinue`; on Done it becomes "Sync Again" |

Screen states:

| Screen | Empty | Loading | Error | Done |
|---|---|---|---|---|
| Connect | "Nothing found yet." (tertiary caption) | Wi-Fi pulses, "Looking…" | `ErrorBanner` | 64 pt `checkmark.circle.fill` (meant to be green, renders in accent; see Gaps), "Connected to {name}", address, "Pair a different machine" link |
| Diagnose | | `ProgressView("Checking…")` centred until the first result | Red "Blocked by: …" under the title | Green "All good" |
| Choose | | `ProgressView("Measuring…")` | `ErrorBanner` | |
| Sync | 56 pt sync mark, "Ready. N items selected." | Rows fill in as events arrive | Row goes red, `ErrorBanner` | Conflicts card if any |
| Done | | | Orange triangle, "Finished with issues" | Green seal, "In sync", one summary line per item |

### Omarchy TUI

All in `linux/src/ui.rs`.

| Component | Lines | States |
|---|---|---|
| `card(title, focused, selected)` | 25 | **rest**: rounded, muted; **selected**: rounded, green; **focused**: thick, cyan. Focus beats selection. |
| `big_button(label, busy)` | 40 | Black on cyan, bold, centred, with the arrow glyph; **busy**: spinner instead of the arrow |
| `state_span(state)` | 14 | pending muted dot, running cyan spinner, ok green check, warn yellow triangle, fail red cross, skipped muted `-` |
| `sidebar` | 70 | done: green check; current: cyan arrow, bold; upcoming: muted dot and title; paired name at the bottom in muted |
| `hint_bar` | 93 | Key caps (black on muted) followed by a muted verb, per step; a yellow error with the warn glyph is appended |
| `code_modal` | 205 | Double cyan border, " Pairing " title, spaced cyan code, `y` (black on green) confirm, `n` (black on red) cancel, muted spinner |
| Gauge | 370 | Cyan on black, labelled "done/total", on the last row of a running sync card |

## Layout patterns

- **Window**: one window, no tabs, no resizing on the Mac (760 × 500, hidden title bar, ⌘N
  removed). Closing the last window quits (`applicationShouldTerminateAfterLastWindowClosed`). The TUI
  opens floating and centred in its own terminal window (class `twin`).
- **Sidebar**: the steps, always visible, numbered by order only. The Mac sidebar isn't clickable.
  In the TUI, clicking a step you have already reached jumps back to it.
- **Content**: centred hero screens (Welcome, Connect, Done) or header-and-grid screens (Diagnose,
  Choose, Sync). Header: title on the leading side, the step's `BigButton` or "Select All" on the
  trailing side.
- **Bottom bar**: Back and Continue (Mac); key hints (TUI). Continue is the default action (Return).
- **Sheets**: one, the pairing code. It opens on both machines at once and needs Confirm on both.
- **Menus**: the standard app menu with File › New removed. No custom menu items.

## Copy rules

Tone: calm and concrete, written for one person with two computers. Short imperatives for actions,
one sentence for explanations, ellipsis for anything in progress.

Real strings:

- Tagline: "Two machines. One workspace."
- Connect: "Find the other machine" / "Open Twin on both machines on the same network." / "Find" /
  "Looking…" / "Nothing found yet." / "Away from home? Use Tailscale on both machines." /
  "Connected to {name}" / "Pair a different machine"
- Pairing: "Same code on both screens?" / "Confirm on both machines to pair."
- Diagnose: "Both machines" / "Check" / "Check again" / "Checking…" / "All good" / "Blocked by:
  rsync (this Mac)" / "Fix" / "Fix {name} on the other machine, then check again."
- Choose: "What to sync" / "Select All" / "Measuring…" / "Show 4" / "Hide"
- Sync: "Ready. 5 items selected." / "Waiting…" / "3 conflicts kept as copies"
- Done: "In sync" / "Finished with issues" / "Keep in sync every 15 minutes" / "Attach to the other
  machine from Terminal with  twin attach"
- TUI only: "press enter to check", "all good, press c to continue", "  twin: running  …", "done.
  press Enter to return to Twin"

Rules:

- Say **machine** for a computer, **this Mac** for the local Mac, and **the other machine** for the
  remote one. Avoid "peer", "host", "device" and "remote" on screen; they belong in the code and
  the CLI.
- Say **sync**, not "mirror", "replicate" or "backup".
- Steps are single nouns or verbs: Welcome, Connect, Diagnose, Choose, Sync, Done.
- In-progress text ends with "…" (the single ellipsis character, not three dots).
- Buttons and labels use sentence case ("Check again", "Pair a different machine", "Sync again").
  The TUI uses lower case for hints and status lines ("find again", "checking…").
- Commands appear in monospace and are quoted exactly: `twin attach`.
- Explain failures by what to do next ("Fix rsync on the other machine, then check again."), not by
  what went wrong inside.

### Arabic and RTL

Neither UI is localised today; every string is English and hard-coded. When the Mac app is
localised:

- Layout already uses leading and trailing stacks, so the sidebar, header rows and bottom bar
  mirror on their own. `.padding(.leading, 38)` for sub-steps mirrors correctly.
- Use direction-aware symbols: `chevron.forward`, not `chevron.right` (`ConnectView.swift:35`).
- Paths, hostnames, addresses, repo names and `twin attach` stay left to right. Wrap them in
  Unicode isolates (U+2066 … U+2069) when they sit inside an Arabic sentence, and keep them
  monospaced.
- Keep the pairing code left to right and in Western digits on both machines, so the two screens
  can be compared digit by digit. The Linux side can't localise its digits.
- Format counts and the "15 minutes" interval with formatters, not string interpolation, so the
  locale's digits and plural rules apply. `ByteCountFormatter` already localises sizes.

Keep the TUI English and left to right. Terminals don't reorder bidirectional text reliably, and
ratatui measures width per cell. Arabic file or host names are passed through untouched and may
display in logical order. That is acceptable for paths, but don't build sentences around them.

## Accessibility

**Mac**

- There are no accessibility modifiers in the Mac app, so VoiceOver gets whatever the system
  infers. In practice:
  - `ItemCard` and `MemberRow` checkboxes are `Toggle("")` with hidden labels, so they are
    announced without a name.
  - The `ErrorBanner` dismiss button has an empty title.
  - `StatusDot` and the presence icons say nothing useful. The presence icons have only a `.help`
    tooltip.
- Status is never colour alone: every state has its own symbol shape (check, triangle, cross,
  minus, circle).
- Keyboard: Return is Continue and Confirm, Esc is Cancel on the pairing sheet. Back has no
  shortcut.
- The window is a fixed size. Long localised strings or larger text settings will truncate rather
  than reflow.
- Nothing reads Reduce Motion. The pulse effects keep running for users who have asked for less
  motion.

**TUI**

- `--ascii` replaces every Nerd Font glyph and the braille spinner, for terminals and screen readers
  without the font.
- Every state pairs a glyph with its colour. Keyboard focus also changes the border weight, so it
  doesn't depend on cyan alone.
- Everything works from the keyboard. The mouse is optional.

## Gaps

Each gap comes with a suggested fix. This branch changes no code.

1. **Selected cards use a coloured edge for emphasis.** On the Mac, `.card(selected: true)` swaps the
   hairline for a 2 pt accent stroke (`Components.swift:69`). In the TUI a selected card gets a
   green border. The checkbox inside already says the card is selected.
   *Fix (Mac)*: keep the neutral hairline in every state. Show deselected items with the existing,
   unused `disabled: true` (opacity 0.45), so what will sync reads at full strength.
   *Fix (TUI)*: drop the green border for selection, and keep the thick cyan border for keyboard
   focus, which in a terminal is the cursor.
2. **The "Connected" check is never green.** `ConnectView.swift:10-11` puts `.foregroundStyle(.green)`
   on a `SymbolIcon`, but `SymbolIcon` sets `.foregroundStyle(Color.accentColor)` on its own image,
   and the inner style wins. The TUI shows the same moment in green.
   *Fix*: give `SymbolIcon` a `tint: Color = .accentColor` parameter and pass `.green` here.
3. **Two prominent buttons on one screen.** On Connect, Diagnose and Sync, `BigButton` and the
   bottom bar's Continue are both `.borderedProminent`.
   *Fix*: one primary per screen. The step's action is prominent until it has run, then Continue
   takes over (for example, give `BigButton` `.bordered` once `diagnosed` or `synced` is true).
4. **`.controlSize(.regular)` on Diagnose and Sync does nothing.** `BigButton` sets
   `.controlSize(.large)` inside its body, which beats the caller's modifier.
   *Fix*: move `controlSize` out of `BigButton`, or add a `size` parameter.
5. **Check icons are duplicated and incomplete.** `DiagnoseView.swift:3-7` copies the icons from
   `core/twin-core/src/diagnose.rs` but misses `tmux-resurrect` (`rectangle.split.2x2`) and
   `atuin-server` (`server.rack`), so those cards show `questionmark.circle`. `icons::for_id` in the
   TUI misses the same two and falls back to 󰘥.
   *Fix*: add `icon` to the `check` NDJSON event, as `item` events already carry it. Read it on
   the Mac and drop the map. Give the TUI glyphs for the two ids.
6. **Four vocabularies for the same three sides.** The side chip on Mac cards says "This Mac" /
   "Other" / "Pair". The "Blocked by" line says "this Mac" / "other machine" / "pair". TUI cards say
   "this machine" / "other machine" / "pair", and the TUI blocked line says "here".
   *Fix*: one set. Mac: "This Mac", "Other machine", "Link". TUI: "this machine", "other machine",
   "link". Use it in both the chip and the blocked line.
7. **"peer" leaks onto the screen.** The core names a check "Twin on peer" (`diagnose.rs`), and it
   shows as a card title.
   *Fix*: "Twin on the other machine".
8. **Capitalisation drifts.** The bottom bar says "Sync Again" (`RootView.swift:74`) where the Sync
   screen says "Sync again". "Select All" is title case among sentence-case labels.
   *Fix*: sentence case everywhere, matching the rest of the app and the TUI: "Sync again", "Select
   all".
9. **Errors are orange; failures are red.** `ErrorBanner` shows hard errors ("could not start twin at
   …") in orange, while a failed check or step is red. In the TUI, hint-bar errors are yellow.
   *Fix*: `status.fail` (red) for `error` events, and orange or yellow only for warnings. Same split
   on both platforms.
10. **Three greys for "not here".** Absent presence icons use `Color.secondary.opacity(0.3)`, pending
    status uses `.tertiary`, and the chip fill is `.quaternary`.
    *Fix*: use `.tertiary` for anything inactive or absent, and keep `.quaternary` for fills only.
11. **Pending is a status pip.** `StatusDot.pending` (a hollow `circle`) and the TUI's muted 󰝦 sit on
    every card and row before anything has happened. They carry no information.
    *Fix*: draw nothing while pending. Show a glyph only once a row is running, done, warned or
    failed. Rename `StatusDot` to `StatusGlyph`.
12. **TUI keys missing from the hint bar.** `m` (toggle auto-commit on the Git card) works but isn't
    listed. On Choose, Enter expands where every other step uses Enter to continue.
    *Fix*: add "m auto-commit" when the Git card has focus. Consider `c` to continue on every step,
    so one key always means the same thing.
13. **TUI Done shows raw ids** (`git: …`) where the Mac shows display names ("Git: …").
    *Fix*: look up the item name, as `sync` already does on line 361.
14. **No accessibility labels on the Mac.** See Accessibility.
    *Fix*: `Toggle(item.name, …)` and `Toggle(member.name, …)` with `.labelsHidden()`;
    `Button("Dismiss", systemImage: "xmark")`; `.accessibilityLabel` on `StatusDot` ("Done",
    "Warning", "Failed", "Running", "Skipped"); and a combined label on the presence icons ("On this
    Mac and the other machine").
15. **Pulses ignore Reduce Motion.**
    *Fix*: read `@Environment(\.accessibilityReduceMotion)` in `SymbolIcon` and pass
    `isActive: pulse && !reduceMotion`.
16. **The app icon isn't committed, and Linux has none.** The `.icns` is drawn in `build.sh` and
    skipped silently if the tools are missing. The `.desktop` file uses `utilities-terminal`.
    *Fix*: commit the 1024 pt master PNG, and install an SVG of the same mark into the hicolor theme
    so Omarchy's launcher shows Twin's icon.
17. **The TUI mouse hit-tests hard-coded rows.** `main.rs` assumes Choose cards start at row 3 and
    peer cards at row 10. Any change to the header heights in `ui.rs` silently breaks clicking.
    *Fix*: record the rectangles in `ui::draw` and hit-test against them.
