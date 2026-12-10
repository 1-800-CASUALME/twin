# Twin

Two machines. One workspace.

Twin pairs a Mac with a Linux desktop (built for [Omarchy](https://omarchy.org), works on any
Arch) and keeps your Claude Code sessions, git repos, dotfiles, shell history, tmux layouts and
chosen folders the same on both, in both directions. It is an installer, not a dashboard: six
steps (Welcome, Connect, Diagnose, Choose, Sync, Done), then it gets out of the way. It looks
native on each side: SwiftUI on the Mac, a terminal app on Omarchy that takes on your theme.

## What it does

- **Connect.** Both machines find each other on the local network. You compare a 6-digit code
  on both screens and confirm, and they swap SSH keys. Nothing goes through a server.
- **Diagnose.** Twin checks SSH, rsync, git, tmux, atuin, chezmoi, Claude Code and disk space on
  both machines, and fixes what it can (Homebrew on the Mac, pacman on Linux).
- **Sync.** You pick what to sync, down to single repos and projects. Then:

| Item | How | Rule |
|---|---|---|
| Claude Code sessions | rsync over SSH | Project folders are matched across home paths (`/Users/you/x` ↔ `/home/you/x`). Transcripts: the longer file wins. Memory: the newer file wins and the other is kept as `.twin-conflict-*` |
| Git repos | git | Fetch, then push, fast-forward or rebase. Auto-commit is opt-in per repo. Never force-pushes; refuses anything unsafe. A repo with no remote gets a bare repo on the Linux machine |
| Dotfiles | chezmoi | One source repo at `~/.twin/dotfiles`, synced between the machines. Mac-only config stays on the Mac |
| Shell history | atuin | A sync server on the Linux machine when `atuin-server` is installed there, otherwise atuin's hosted sync. Both are end-to-end encrypted |
| Terminal | tmux-resurrect | Saved layouts, with home paths rewritten. `twin attach` opens the shared `main` session on the other machine (over Eternal Terminal if installed, else SSH) |
| Folders | rsync | Only the folders you list in `~/.twin/config.toml`, as `folders = ["Notes"]`. None by default. Newest wins, and the other copy is kept as `.twin-conflict-*` |

Twin never deletes your files, never force-pushes, and never touches `~/.claude` outside
`projects/`. It can sync every 15 minutes in the background (a launchd agent on the Mac, a
systemd timer on Linux).

## Install

Install Twin on both machines, the same version on each.

### Mac

With [Homebrew](https://brew.sh):

```sh
brew install 1-800-CASUALME/tap/twin
ln -s "$(brew --prefix)/opt/twin/Twin.app" /Applications/Twin.app
```

This builds Twin on your Mac from source, which takes a few minutes and needs the Xcode Command
Line Tools (`xcode-select --install`) and macOS 15 or later. Homebrew installs Rust to build it
(a large download, as Homebrew's Rust brings LLVM); `brew autoremove` removes it afterwards if
nothing else needs it. It builds rather than downloads
because Twin is not signed with an Apple Developer ID or notarised: macOS blocks a downloaded app
like that, and Homebrew no longer offers a way around it. An app built on your own Mac
was never downloaded, so macOS runs it. The second line puts Twin in Applications; the link
follows upgrades (`brew upgrade twin`). Installing by the full name trusts that one formula only
([tap trust](https://docs.brew.sh/Tap-Trust)).

Without Homebrew, download `Twin-macos.dmg` from the
[latest release](https://github.com/1-800-CASUALME/twin/releases/latest) and drag Twin onto
Applications. The first time you open it, macOS will say it cannot verify the app. Open
System Settings › Privacy & Security, scroll down and click **Open Anyway** next to Twin.
[`install-mac.sh`](install-mac.sh) does the same download and clears the quarantine flag for you;
read it before you pipe it into a shell.

Either way, Twin links the `twin` command into `~/.local/bin` the first time it opens, so the
other machine can reach it over SSH.

### Omarchy and Arch

```sh
curl -fsSL https://raw.githubusercontent.com/1-800-CASUALME/twin/main/install.sh | bash
```

It installs `twin`, `twin-tui` and `twin-launch` into `~/.local/bin`, adds Twin to the app
launcher, installs git, rsync, tmux and openssh, enables sshd, and opens Twin's ports in ufw if
you use it. Read [`install.sh`](install.sh) first if you like; it asks for sudo for pacman,
systemctl and ufw.

Or from the AUR, as `twin-sync` (the name `twin` is taken by an older window manager):

```sh
yay -S twin-sync
```

For shell history through your own machine, also install the server there:
`sudo pacman -S atuin atuin-server`. Twin sets it up and runs it.

### From source

```sh
cd core  && cargo install --locked --path twin   # the twin command, both machines
cd linux && cargo install --locked --path .      # the terminal app
cd mac   && ./build.sh                           # Twin.app in mac/build/
```

## First run

1. Open Twin on both machines: the app on the Mac, **Twin** in the Omarchy launcher (or
   `twin-launch`).
2. **Connect**: press Find on either one, pick the other machine, and confirm when both screens
   show the same code.
3. **Diagnose**: fix anything red. Twin needs SSH on both: on the Mac, turn on System Settings ›
   General › Sharing › Remote Login; on Linux, sshd (the installer enables it).
4. **Choose** what to sync, then **Sync**.

Both machines need to be on the same network. Away from home, put both on
[Tailscale](https://tailscale.com/kb/1017/install). Twin uses ports 22 (SSH), 7423 (pairing),
8888 (the history server) and 2022 (Eternal Terminal).

## Use it from the terminal

On the other machine:

```sh
twin daemon
```

On this one:

```sh
twin pair          # shows a 6-digit code on both screens; confirm on both
twin diagnose      # checks both machines
twin inventory     # what can be synced, with sizes
twin sync --all    # or: twin sync claude git dotfiles history terminal folders
twin attach        # a persistent tmux session on the other machine
twin schedule on   # background sync every 15 minutes
```

Every command prints one JSON object per line, so the apps and your own scripts can drive it.

## What Twin changes on your machines

- `~/.twin/`: its config, an SSH key pair used only for Twin, logs (passwords and keys are
  masked) and state.
- `~/.ssh/config`: one block between `# BEGIN twin` and `# END twin`, for the host alias
  `twin-peer`.
- `~/.ssh/authorized_keys`: the other machine's Twin key, one line.
- For history: atuin's `config.toml` (the sync settings at the top) and, on the Linux machine,
  `server.toml` and a systemd user service. The server listens on the network so the Mac can
  reach it, and Twin closes registration after creating its one account.
- With background sync on: a launchd agent (`com.asim.twin.sync`) or a systemd user timer
  (`twin-sync.timer`).

## Free and Pro

- **Free, MIT:** everything above, for two machines, including scheduled sync. Nothing that is
  free today moves behind a payment.
- **Twin Pro, a one-time licence** (planned at $29, or in a $59 bundle with my other apps):
  three or more machines, and AI help with sync conflicts. Neither is built yet.
- **Later, maybe monthly:** things that need a server: sync away from home through a relay with
  no VPN to set up, and a hosted history server.

The licence screen is in **Twin › Settings…** (⌘,) on the Mac: paste a key, buy one, restore it,
or free this Mac. A key works on up to three Macs. It comes from
[ProKit](https://github.com/1-800-CASUALME/pro-kit), vendored in `vendor/pro-kit`, which checks
keys with [Polar](https://polar.sh). Polar gets the key, this Mac's name and the Twin and macOS
versions, nothing else. The Linux app has no licence screen. The Polar ids live in
`mac/Sources/TwinPro/ProConfig+Twin.swift`, and `cd mac && swift test` checks them.

## Repository

```
core/        Rust: the twin-core library and the twin command
mac/         SwiftUI app; mac/build.sh assembles Twin.app
linux/       terminal app (ratatui) and twin-launch
design/      DESIGN.md's tokens, and the icon (design/icon.py draws it)
packaging/   the Homebrew formula and the AUR PKGBUILD
docs/        design spec and implementation plans
vendor/      ProKit (licence keys), vendored with git subtree
```

[DESIGN.md](DESIGN.md) describes how both apps look and behave. Read it before changing either.

## Develop

```sh
cd core
cargo test --workspace           # unit tests
tests/two-homes.sh               # Claude and Git engines, two fake homes on one machine
tests/history-selfhosted.sh      # self-hosted history end to end (needs atuin and atuin-server)
cd ../linux && cargo test        # the terminal app, rendered to a test backend
cd ../mac && swift test          # Twin Pro: the licence config and what it unlocks
```

CI runs all of these, builds Twin.app, builds and tests the Homebrew formula, builds the Arch
package with makepkg, and audits both lockfiles against RustSec.

## Release

Tag `vX.Y.Z` and push the tag. The release workflow builds `twin-linux-{x86_64,aarch64}.tar.gz`,
`Twin-macos.dmg` and `Twin-macos.zip` and attaches them to the GitHub release. It also fills in
the source checksum for the Homebrew formula and the PKGBUILD (with its `.SRCINFO`) and attaches
them to the run as the **packaging** artifact, ready for the tap and the AUR.

## License

MIT
