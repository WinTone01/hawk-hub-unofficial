#!/usr/bin/env bash
# Hawk Hub Unofficial: Linux installer.
#
# Builds Hawk Hub from source and installs it for the current user:
#   - installs the build packages with apt, dnf, pacman or zypper (asks for sudo)
#   - installs Rust with rustup if cargo is missing
#   - builds hawk-hub and the hawk-hm220 command line tool
#   - copies them to ~/.local/bin, adds an app menu entry and icon
#   - installs the udev rule so the mouse works without sudo
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/WinTone01/hawk-hub-unofficial/main/install.sh | bash
#   ./install.sh [--prefix DIR] [--branch NAME] [--no-deps] [--no-udev] [--uninstall] [--help]

set -euo pipefail

REPO_URL="https://github.com/WinTone01/hawk-hub-unofficial.git"
BRANCH="main"
PREFIX="${HOME}/.local"
WITH_DEPS=1
WITH_UDEV=1
UNINSTALL=0
UDEV_RULE="/etc/udev/rules.d/99-hawk-hub.rules"
APP_ID="hawk-hub-unofficial"

bold=$'\e[1m'; dim=$'\e[2m'; purple=$'\e[38;5;141m'; red=$'\e[31m'; green=$'\e[32m'; reset=$'\e[0m'
[ -t 1 ] || { bold=""; dim=""; purple=""; red=""; green=""; reset=""; }

step() { printf '%s==>%s %s%s%s\n' "$purple" "$reset" "$bold" "$*" "$reset"; }
info() { printf '    %s%s%s\n' "$dim" "$*" "$reset"; }
ok()   { printf '%s  ✓%s %s\n' "$green" "$reset" "$*"; }
die()  { printf '%serror:%s %s\n' "$red" "$reset" "$*" >&2; exit 1; }

usage() {
    cat <<'HELP'
Hawk Hub Unofficial: Linux installer (builds from source, installs for this user)

Usage: install.sh [options]
  --prefix DIR   install under DIR instead of ~/.local
  --branch NAME  build this branch instead of main (when cloning)
  --no-deps      do not install build packages
  --no-udev      do not install the udev rule
  --uninstall    remove the app, the CLI, the menu entry and the udev rule
  -h, --help     show this help
HELP
    exit 0
}

while [ $# -gt 0 ]; do
    case "$1" in
        --prefix) PREFIX="${2:?--prefix needs a directory}"; shift ;;
        --branch) BRANCH="${2:?--branch needs a name}"; shift ;;
        --no-deps) WITH_DEPS=0 ;;
        --no-udev) WITH_UDEV=0 ;;
        --uninstall) UNINSTALL=1 ;;
        -h|--help) usage ;;
        *) die "unknown option: $1 (see --help)" ;;
    esac
    shift
done

BIN_DIR="$PREFIX/bin"
APPS_DIR="$PREFIX/share/applications"
ICON_DIR="$PREFIX/share/icons/hicolor/256x256/apps"

sudo_run() {
    if [ "$(id -u)" -eq 0 ]; then "$@"; else sudo "$@"; fi
}

# ── Uninstall ─────────────────────────────────────────────────────────
if [ "$UNINSTALL" -eq 1 ]; then
    step "Removing Hawk Hub"
    rm -f "$BIN_DIR/hawk-hub" "$BIN_DIR/hawk-hm220" "$APPS_DIR/$APP_ID.desktop" "$ICON_DIR/$APP_ID.png"
    ok "removed the app, the CLI and the menu entry from $PREFIX"
    if [ -f "$UDEV_RULE" ]; then
        sudo_run rm -f "$UDEV_RULE"
        sudo_run udevadm control --reload || true
        ok "removed $UDEV_RULE"
    fi
    info "Your settings and profiles in ~/.config/hawk-hub and the model cache in ~/.cache/hawk-hub were kept."
    exit 0
fi

[ "$(uname -s)" = "Linux" ] || die "this script is for Linux; on Windows use install.ps1"
[ "$(uname -m)" = "x86_64" ] || [ "$(uname -m)" = "aarch64" ] || info "untested architecture: $(uname -m)"

printf '\n%s  Hawk Hub Unofficial%s  %sinstaller%s\n\n' "$bold$purple" "$reset" "$dim" "$reset"

# ── 1. Build packages ─────────────────────────────────────────────────
if [ "$WITH_DEPS" -eq 1 ]; then
    step "Installing build packages"
    if command -v apt-get >/dev/null; then
        sudo_run apt-get update -qq
        sudo_run apt-get install -y build-essential pkg-config cmake git curl \
            libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev \
            libfontconfig1-dev libfreetype-dev libvulkan1 libdbus-1-dev
    elif command -v dnf >/dev/null; then
        sudo_run dnf install -y gcc gcc-c++ make pkgconf-pkg-config cmake git curl \
            libxkbcommon-devel libxkbcommon-x11-devel wayland-devel libX11-devel libxcb-devel \
            fontconfig-devel freetype-devel vulkan-loader dbus-devel
    elif command -v pacman >/dev/null; then
        sudo_run pacman -S --needed --noconfirm base-devel pkgconf cmake git curl \
            libxkbcommon libxkbcommon-x11 wayland libx11 libxcb fontconfig freetype2 vulkan-icd-loader dbus
    elif command -v zypper >/dev/null; then
        sudo_run zypper --non-interactive install gcc gcc-c++ make pkg-config cmake git curl \
            libxkbcommon-devel libxkbcommon-x11-devel wayland-devel libX11-devel libxcb-devel \
            fontconfig-devel freetype2-devel libvulkan1 dbus-1-devel
    else
        info "no apt, dnf, pacman or zypper found; install a C compiler, pkg-config, cmake, git,"
        info "and the xkbcommon, wayland, x11/xcb, fontconfig, freetype, vulkan and dbus dev packages yourself."
    fi
    ok "build packages ready"
fi

# ── 2. Rust ───────────────────────────────────────────────────────────
step "Checking Rust"
if [ -f "$HOME/.cargo/env" ]; then
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
fi
if ! command -v cargo >/dev/null; then
    info "cargo not found, installing Rust with rustup"
    curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
fi
ok "$(cargo --version)"

# ── 3. Source ─────────────────────────────────────────────────────────
step "Getting the source"
script_dir=""
if [ -n "${BASH_SOURCE[0]:-}" ] && [ -f "${BASH_SOURCE[0]}" ]; then
    script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
fi
if [ -n "$script_dir" ] && [ -f "$script_dir/hub/Cargo.toml" ]; then
    SRC="$script_dir"
    info "using this checkout: $SRC"
else
    SRC="${XDG_CACHE_HOME:-$HOME/.cache}/hawk-hub/src"
    if [ -d "$SRC/.git" ]; then
        git -C "$SRC" fetch --depth 1 origin "$BRANCH"
        git -C "$SRC" checkout -q -B "$BRANCH" FETCH_HEAD
    else
        rm -rf "$SRC"
        git clone --depth 1 --branch "$BRANCH" "$REPO_URL" "$SRC"
    fi
    info "source in $SRC"
fi
ok "source ready"

# ── 4. Build ──────────────────────────────────────────────────────────
step "Building (the first build takes a few minutes)"
cargo build --release --locked --manifest-path "$SRC/Cargo.toml" -p hawk-hub
cargo build --release --locked --manifest-path "$SRC/Cargo.toml" -p hm220 --features cli
ok "built hawk-hub and hawk-hm220"

# ── 5. Install ────────────────────────────────────────────────────────
step "Installing to $PREFIX"
mkdir -p "$BIN_DIR" "$APPS_DIR" "$ICON_DIR"
install -m 755 "$SRC/target/release/hawk-hub" "$BIN_DIR/hawk-hub"
install -m 755 "$SRC/target/release/hawk-hm220" "$BIN_DIR/hawk-hm220"
install -m 644 "$SRC/packaging/hawk-hub.png" "$ICON_DIR/$APP_ID.png"
cat > "$APPS_DIR/$APP_ID.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Hawk Hub
GenericName=Mouse configurator
Comment=Configure the Hawk HM220 mouse
Exec=$BIN_DIR/hawk-hub
Icon=$APP_ID
Terminal=false
Categories=Settings;HardwareSettings;Utility;
Keywords=mouse;hawk;hm220;dpi;rgb;
StartupWMClass=$APP_ID
EOF
command -v update-desktop-database >/dev/null && update-desktop-database -q "$APPS_DIR" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$PREFIX/share/icons/hicolor" || true
ok "hawk-hub and hawk-hm220 in $BIN_DIR, menu entry added"

# ── 6. udev rule ──────────────────────────────────────────────────────
if [ "$WITH_UDEV" -eq 1 ]; then
    step "Installing the udev rule (lets the app open the mouse without sudo)"
    sudo_run install -m 644 "$SRC/99-hawk-hub.rules" "$UDEV_RULE"
    sudo_run udevadm control --reload
    sudo_run udevadm trigger --subsystem-match=hidraw || true
    ok "$UDEV_RULE"
fi

printf '\n%sDone.%s Start Hawk Hub from your app menu, or run %shawk-hub%s.\n' "$bold$green" "$reset" "$bold" "$reset"
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) info "Note: $BIN_DIR is not on your PATH; add it to run hawk-hub and hawk-hm220 from a terminal." ;;
esac
[ "$WITH_UDEV" -eq 1 ] && info "If the mouse was already plugged in, replug it once so the udev rule applies."
info "Remove everything later with: ./install.sh --uninstall"
