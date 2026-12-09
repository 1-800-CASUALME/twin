#!/usr/bin/env bash
# Twin installer for Omarchy / Arch Linux.
#   curl -fsSL https://raw.githubusercontent.com/1-800-CASUALME/twin/main/install.sh | bash
# Installs twin, twin-tui and twin-launch into ~/.local/bin, adds Twin to the app
# launcher with its icon, and enables sshd so the Mac can reach in.
# On Arch you can use the AUR package instead: twin-sync.
set -euo pipefail

REPO="1-800-CASUALME/twin"
BIN="$HOME/.local/bin"
DRY="${TWIN_DRY_RUN:-}"

say()  { printf '\033[1;36m==>\033[0m %s\n' "$*"; }
run()  { if [ -n "$DRY" ]; then echo "  $ $*"; else "$@"; fi; }

say "Twin installer"
if ! command -v pacman >/dev/null 2>&1; then
  echo "This installer targets Omarchy / Arch Linux (pacman not found)." >&2
  [ -n "$DRY" ] || exit 1
fi

say "Installing prerequisites (git, rsync, tmux, openssh)"
run sudo pacman -S --needed --noconfirm git rsync tmux openssh

mkdir -p "$BIN"
ARCH="$(uname -m)"
TAG="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" 2>/dev/null | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -1 || true)"

if [ -n "$TAG" ]; then
  say "Downloading Twin $TAG for linux-$ARCH"
  URL="https://github.com/$REPO/releases/download/$TAG/twin-linux-$ARCH.tar.gz"
  run bash -c "curl -fsSL '$URL' | tar -xz -C '$BIN' twin twin-tui"
else
  say "No release found, building from source (needs cargo)"
  if ! command -v cargo >/dev/null 2>&1; then
    say "Installing rust via pacman"
    run sudo pacman -S --needed --noconfirm rust
  fi
  SRC="${TMPDIR:-/tmp}/twin-src"
  run rm -rf "$SRC"
  run git clone -q --depth 1 "https://github.com/$REPO.git" "$SRC"
  run bash -c "cd '$SRC/core' && cargo build --release -q -p twin && install -m755 target/release/twin '$BIN/twin'"
  run bash -c "cd '$SRC/linux' && cargo build --release -q && install -m755 target/release/twin-tui '$BIN/twin-tui'"
fi

say "Adding Twin to the app launcher"
# twin-launch opens the terminal app in a floating window (Omarchy floats the TUI.float class,
# so no Hyprland rules are needed). Fetch it and the icon from the same tag as the binaries.
RAW="https://raw.githubusercontent.com/$REPO"
fetch() { # fetch <path in repo> <dest>: from the release tag, else from main
  curl -fsSL "$RAW/${TAG:-main}/$1" -o "$2" 2>/dev/null || curl -fsSL "$RAW/main/$1" -o "$2"
}
APPS="$HOME/.local/share/applications"
ICONS="$HOME/.local/share/icons/hicolor/scalable/apps"
if [ -n "$DRY" ]; then
  echo "  write $BIN/twin-launch, $ICONS/twin.svg, $APPS/twin.desktop"
else
  mkdir -p "$APPS" "$ICONS"
  fetch linux/twin-launch "$BIN/twin-launch" && chmod 755 "$BIN/twin-launch"
  fetch design/icon.svg "$ICONS/twin.svg" || true
  cat > "$APPS/twin.desktop" <<DESK
[Desktop Entry]
Type=Application
Name=Twin
GenericName=Workstation sync
Comment=Keep this machine and your Mac in sync
Exec=$BIN/twin-launch
Icon=twin
Terminal=false
Categories=Utility;Network;
StartupWMClass=TUI.float
DESK
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS" >/dev/null 2>&1 || true
fi

say "Enabling sshd so the other machine can connect"
run sudo systemctl enable --now sshd

if command -v ufw >/dev/null 2>&1; then
  say "Opening Twin's ports in ufw (pairing 7423, atuin 8888, Eternal Terminal 2022)"
  for port in 7423 8888 2022; do run sudo ufw allow "$port/tcp"; done
  # ufw's default "limit 22/tcp" rate-limits repeated SSH connections; Twin multiplexes
  # one connection so it stays under that limit, no change needed here.
fi

case ":$PATH:" in *":$BIN:"*) ;; *) say "Note: add $BIN to your PATH (Omarchy does this by default)";; esac

say "Done. Open Twin from the app launcher, or run: twin-launch"
