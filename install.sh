#!/usr/bin/env bash
# Hawk Hub Unofficial: Linux installer and updater.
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
#   curl -fsSL https://raw.githubusercontent.com/WinTone01/hawk-hub-unofficial/main/install.sh | bash -s -- --update
#   ./install.sh [--update] [--force] [--prefix DIR] [--branch NAME] [--no-deps] [--no-udev] [--uninstall]

set -euo pipefail

REPO_URL="https://github.com/WinTone01/hawk-hub-unofficial.git"
BRANCH="main"
PREFIX="${HOME}/.local"
WITH_DEPS=1
WITH_UDEV=1
UNINSTALL=0
UPDATE=0
FORCE=0
UDEV_RULE="/etc/udev/rules.d/60-hawk-hub.rules"
# Older installs used 99-, which runs after systemd's uaccess rule, so access was never granted.
OLD_UDEV_RULE="/etc/udev/rules.d/99-hawk-hub.rules"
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
  --update       update an existing install to the latest version
  --force        rebuild even if the installed version is already the latest
  --prefix DIR   install under DIR instead of ~/.local
  --branch NAME  build this branch instead of main
  --no-deps      do not install build packages
  --no-udev      do not install the udev rule
  --uninstall    remove the app, the CLI, the menu entry and the udev rule
  -h, --help     show this help
HELP
    exit 0
}

while [ $# -gt 0 ]; do
    case "$1" in
        --update) UPDATE=1 ;;
        --force) FORCE=1 ;;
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
DATA_DIR="$PREFIX/share/$APP_ID"
VERSION_FILE="$DATA_DIR/version"

sudo_run() {
    if [ "$(id -u)" -eq 0 ]; then "$@"; else sudo "$@"; fi
}

# -- Uninstall ----------------------------------------------------------
if [ "$UNINSTALL" -eq 1 ]; then
    step "Removing Hawk Hub"
    rm -f "$BIN_DIR/hawk-hub" "$BIN_DIR/hawk-hm220" "$APPS_DIR/$APP_ID.desktop" "$ICON_DIR/$APP_ID.png"
    rm -rf "$DATA_DIR"
    ok "removed the app, the CLI and the menu entry from $PREFIX"
    if [ -f "$UDEV_RULE" ] || [ -f "$OLD_UDEV_RULE" ]; then
        sudo_run rm -f "$UDEV_RULE" "$OLD_UDEV_RULE"
        sudo_run udevadm control --reload || true
        ok "removed the udev rule"
    fi
    info "Your settings and profiles in ~/.config/hawk-hub-unofficial and the model cache in ~/.cache/hawk-hub were kept."
    exit 0
fi

[ "$(uname -s)" = "Linux" ] || die "this script is for Linux; on Windows use install.ps1"

printf '\n%s  Hawk Hub Unofficial%s  %s%s%s\n\n' "$bold$purple" "$reset" "$dim" "$([ "$UPDATE" -eq 1 ] && echo updater || echo installer)" "$reset"

if [ "$UPDATE" -eq 1 ]; then
    [ -x "$BIN_DIR/hawk-hub" ] || die "Hawk Hub is not installed in $PREFIX; run without --update to install it"
    # Packages are already there from the first install.
    WITH_DEPS=0
fi

# -- 1. Build packages --------------------------------------------------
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

# -- 2. Rust ------------------------------------------------------------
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

# -- 3. Source ----------------------------------------------------------
step "Getting the source"
script_dir=""
if [ -n "${BASH_SOURCE[0]:-}" ] && [ -f "${BASH_SOURCE[0]}" ]; then
    script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
fi
if [ "$UPDATE" -eq 0 ] && [ -n "$script_dir" ] && [ -f "$script_dir/hub/Cargo.toml" ]; then
    SRC="$script_dir"
    info "using this checkout: $SRC"
else
    # Updates always use the installer's own clone, so a checkout you work in is never touched.
    SRC="${XDG_CACHE_HOME:-$HOME/.cache}/hawk-hub/src"
    if [ -d "$SRC/.git" ]; then
        git -C "$SRC" fetch -q --depth 1 origin "$BRANCH"
        git -C "$SRC" checkout -q -f -B "$BRANCH" FETCH_HEAD
    else
        rm -rf "$SRC"
        git clone -q --depth 1 --branch "$BRANCH" "$REPO_URL" "$SRC"
    fi
    info "source in $SRC"
fi
NEW_VERSION="$(git -C "$SRC" rev-parse --short HEAD 2>/dev/null || echo unknown)"
OLD_VERSION="$(cat "$VERSION_FILE" 2>/dev/null || echo none)"
ok "source ready ($NEW_VERSION)"

if [ "$UPDATE" -eq 1 ] && [ "$FORCE" -eq 0 ] && [ "$NEW_VERSION" = "$OLD_VERSION" ]; then
    ok "already up to date ($NEW_VERSION)"
    UP_TO_DATE=1
else
    UP_TO_DATE=0
fi

if [ "$UP_TO_DATE" -eq 0 ]; then
    # -- 4. Build -------------------------------------------------------
    step "Building (the first build takes a few minutes)"
    cargo build --release --locked --manifest-path "$SRC/Cargo.toml" -p hawk-hub
    cargo build --release --locked --manifest-path "$SRC/Cargo.toml" -p hm220 --features cli
    ok "built hawk-hub and hawk-hm220"

    # -- 5. Install -----------------------------------------------------
    step "Installing to $PREFIX"
    mkdir -p "$BIN_DIR" "$APPS_DIR" "$ICON_DIR" "$DATA_DIR"
    pkill -x hawk-hub 2>/dev/null && info "closed the running Hawk Hub" || true
    install -m 755 "$SRC/target/release/hawk-hub" "$BIN_DIR/hawk-hub"
    install -m 755 "$SRC/target/release/hawk-hm220" "$BIN_DIR/hawk-hm220"
    install -m 644 "$SRC/packaging/hawk-hub-256.png" "$ICON_DIR/$APP_ID.png"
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
    printf '%s\n' "$NEW_VERSION" > "$VERSION_FILE"
    command -v update-desktop-database >/dev/null && update-desktop-database -q "$APPS_DIR" || true
    command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$PREFIX/share/icons/hicolor" || true
    if [ "$UPDATE" -eq 1 ]; then
        ok "updated $OLD_VERSION -> $NEW_VERSION"
    else
        ok "hawk-hub and hawk-hm220 in $BIN_DIR, menu entry added"
    fi
fi

# -- 6. udev rule -------------------------------------------------------
# On update, only touch the rule when it is missing or still under the old name.
if [ "$WITH_UDEV" -eq 1 ] && { [ "$UPDATE" -eq 0 ] || [ ! -f "$UDEV_RULE" ] || [ -f "$OLD_UDEV_RULE" ]; }; then
    step "Installing the udev rule (lets the app open the mouse without sudo)"
    sudo_run install -m 644 "$SRC/60-hawk-hub.rules" "$UDEV_RULE"
    sudo_run rm -f "$OLD_UDEV_RULE"
    sudo_run udevadm control --reload
    sudo_run udevadm trigger --subsystem-match=hidraw --action=change || true
    ok "$UDEV_RULE"
fi

printf '\n%sDone.%s Start Hawk Hub from your app menu, or run %shawk-hub%s.\n' "$bold$green" "$reset" "$bold" "$reset"
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) info "Note: $BIN_DIR is not on your PATH; add it to run hawk-hub and hawk-hm220 from a terminal." ;;
esac
info "Update later with:  install.sh --update"
info "Remove with:        install.sh --uninstall"
