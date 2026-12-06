<p align="center">
  <img src="docs/banner.png" alt="Hawk Hub Unofficial: native configurator for the Hawk HM220 mouse" width="100%">
</p>

<p align="center">
  <b>A fast, native settings app for the Hawk HM220 mouse.</b><br>
  DPI, polling rate, lighting, button mapping, macros and per-app profiles, on Windows and Linux.
</p>

<p align="center">
  <a href="#install">Install</a> &nbsp;·&nbsp;
  <a href="#tour">Tour</a> &nbsp;·&nbsp;
  <a href="#cli">Command line</a> &nbsp;·&nbsp;
  <a href="PROTOCOL.md">Protocol</a> &nbsp;·&nbsp;
  <a href="#license">License</a>
</p>

<br>

<p align="center">
  <img src="docs/showcase.png" alt="Hawk Hub on its overview page: the HM220 rendered in 3D with its wheel light glowing purple, next to shortcuts and device details" width="100%">
</p>

<p align="center"><sub>The overview page. The mouse is Hawk's own 3D model, and its wheel light follows your lighting settings live.</sub></p>

<a id="highlights"></a>
<p align="center"><img src="docs/h/highlights.png" alt="Highlights" width="100%"></p>

<p align="center">
  <img src="docs/features.png" alt="Six feature cards: Hawk's own 3D model, lighting that works, click to remap, recorded macros, profiles per app, nothing hidden" width="100%">
</p>

<a id="tour"></a>
<p align="center"><img src="docs/h/tour.png" alt="Tour" width="100%"></p>

The device page puts the mouse on the left and its settings on the right, split into three tabs.

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/performance.png" alt="Performance tab: large DPI value with minus and plus, stage chips, slider, five DPI stages each with its own slider"></td>
    <td width="50%"><img src="docs/screenshots/lighting.png" alt="Lighting tab: effect chips, colour presets, custom hex colour, brightness and speed sliders, with the 3D mouse glowing purple"></td>
  </tr>
  <tr>
    <td><b>Performance</b><br><sub>Five DPI stages from 100 to 12 000, polling rate up to 1000 Hz, debounce, ripple control and angle snapping.</sub></td>
    <td><b>Lighting</b><br><sub>Off, static, breathing or neon, nine presets or any hex colour, brightness and speed. The 3D preview is live.</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/buttons.png" alt="Buttons tab: top view of the mouse with the side button highlighted, button list and function chips"></td>
    <td width="50%"><img src="docs/screenshots/macros.png" alt="Macros page with a library, a keyboard recorder and a step list with delays"></td>
  </tr>
  <tr>
    <td><b>Buttons</b><br><sub>Click a button on the mouse, then pick one of 33 functions or one of your macros.</sub></td>
    <td><b>Macros</b><br><sub>Record from the keyboard with real timings, edit each step and upload to any of the 32 slots on the mouse.</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/profiles.png" alt="Profiles page with saved profiles, a save row and automatic switching"></td>
    <td width="50%"><img src="docs/screenshots/developer.png" alt="Developer page with system meters, raw HID frames with checksum bytes highlighted, and a send log"></td>
  </tr>
  <tr>
    <td><b>Profiles</b><br><sub>Save, apply, import and export setups, give them a colour and icon, and link them to programs.</sub></td>
    <td><b>Developer</b><br><sub>Every HID frame the app builds and sends, with checksum bytes highlighted.</sub></td>
  </tr>
</table>

<details>
<summary><b>Light theme</b></summary>
<br>
<p align="center">
  <img src="docs/screenshots/overview-light.png" alt="Overview page in light theme with the white HM220" width="49%">
  <img src="docs/screenshots/buttons-light.png" alt="Buttons tab in light theme with the red HM220" width="49%">
  <img src="docs/screenshots/lighting-light.png" alt="Lighting tab in light theme with the pink HM220" width="49%">
  <img src="docs/screenshots/settings-light.png" alt="Settings page in light theme" width="49%">
</p>
</details>

<a id="colourways"></a>
<p align="center"><img src="docs/h/colourways.png" alt="Every colourway" width="100%"></p>

<p align="center">
  <img src="docs/variants.png" alt="The HM220 in black, white, red and pink, each card showing its wheel light colour" width="100%">
</p>

Pick the colour of your own mouse in Settings or on the overview page. The 3D view only changes how the app looks;
it does not change anything on the device.

<a id="compare"></a>
<p align="center"><img src="docs/h/compare.png" alt="Compared with the official app" width="100%"></p>

<p align="center">
  <img src="docs/compare.png" alt="Comparison: the official Hawk Hub is Windows only, about 414 MB, its HM220 lighting is rejected by the mouse, and it has no per-app profiles, no command line and closed source. Hawk Hub Unofficial runs on Windows and Linux as one ~50 MB executable, with working calibrated lighting, automatic per-app profiles, the hawk-hm220 CLI and MIT source." width="100%">
</p>

<br>

<a id="devices"></a>
<p align="center"><img src="docs/h/devices.png" alt="Supported devices" width="100%"></p>

<p align="center">
  <img src="docs/devices.png" alt="Supported connections: wired (1d57:2027) and the 2.4 GHz receiver (1d57:fa60) are fully supported; Bluetooth LE shows connection and battery only and is not yet tested on hardware" width="100%">
</p>

<sub>Hawk HM220 V2 (PAW3311). Other Hawk devices (HM420, HM620, HK keyboards, HS420 headset) use different protocols and
are not supported yet.</sub>

<br><br>

<a id="install"></a>
<p align="center"><img src="docs/h/install.png" alt="Install" width="100%"></p>

<p align="center">
  <img src="docs/install.png" alt="Two installers: Windows (PowerShell) installs Rust, Git and the C++ build tools, builds Hawk Hub and adds shortcuts; Linux (bash) installs build packages, builds to ~/.local and adds the udev rule and a menu entry" width="100%">
</p>

There are no prebuilt downloads yet, so both scripts build Hawk Hub from source on your machine. The first build
takes a few minutes.

<table>
  <tr>
    <td width="50%" valign="top">
      <b>Windows 10 / 11</b> &nbsp;<sub>PowerShell</sub>

```powershell
irm https://raw.githubusercontent.com/WinTone01/hawk-hub-unofficial/main/install.ps1 | iex
```

<sub>Installs to <code>%LOCALAPPDATA%\Programs\HawkHub</code>. Missing tools come from <code>winget</code>.
Update with <code>.\install.ps1 -Update</code>, remove with <code>.\install.ps1 -Uninstall</code>.</sub>
    </td>
    <td width="50%" valign="top">
      <b>Linux</b> &nbsp;<sub>bash</sub>

```sh
curl -fsSL https://raw.githubusercontent.com/WinTone01/hawk-hub-unofficial/main/install.sh | bash
```

<sub>Installs to <code>~/.local</code> and asks for <code>sudo</code> for packages and the udev rule.
Update with <code>./install.sh --update</code> (or pipe it with <code>bash -s -- --update</code>), remove with <code>./install.sh --uninstall</code>.</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>Script options and building by hand</b></summary>
<br>

| Linux `install.sh` | Windows `install.ps1` | |
|---|---|---|
| `--update` | `-Update` | Update an existing install; skips the build if already on the latest version |
| `--force` | `-Force` | With update: rebuild anyway |
| `--prefix DIR` | `-InstallDir DIR` | Install somewhere else |
| `--branch NAME` | `-Branch NAME` | Build another branch |
| `--no-deps` | | Skip the build packages |
| `--no-udev` | | Skip the udev rule |
| | `-NoDesktopShortcut`, `-NoPath` | Skip the shortcut or the PATH entry |
| `--uninstall` | `-Uninstall` | Remove the app (settings are kept) |

Run from a clone, the scripts build that checkout instead of downloading one. To build by hand you need a stable
[Rust](https://rustup.rs) toolchain (and on Linux the X11/Wayland, Vulkan, fontconfig and dbus development packages):

```sh
git clone https://github.com/WinTone01/hawk-hub-unofficial
cd hawk-hub-unofficial
cargo build --release -p hawk-hub           # target/release/hawk-hub(.exe)
cargo run --release -p hawk-hub -- --demo   # try the app without a mouse
```

On Linux, the app opens the mouse through `/dev/hidraw*`; the udev rule lets it do that without `sudo`
(if the app says it has no access, its **İzni düzelt** (fix access) button installs the rule for you):

```sh
sudo cp 60-hawk-hub.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw --action=change
```

App options:

```text
hawk-hub [--demo] [--page overview|performance|lighting|buttons|macros|profiles|developer|settings]
         [--theme dark|light] [--model black|white|red|pink] [--size WxH]
```

`--demo` runs with a simulated mouse and a throwaway settings folder, so it never touches your real settings.
</details>

On first launch the app downloads Hawk's 3D model of the HM220 (about 1.7 MB) from Hawk's website into your cache
folder. The model belongs to Hawk and is not part of this repository. Everything else works offline, and the app
still works if the download fails.

<br>

<a id="cli"></a>
<p align="center"><img src="docs/h/cli.png" alt="Command line" width="100%"></p>

<p align="center">
  <img src="docs/cli.png" alt="Terminal running hawk-hm220: list shows the receiver on /dev/hidraw4, battery prints 82 percent, and dry runs print the polling and lighting HID frames" width="100%">
</p>

`hawk-hm220` uses the same library as the app and is installed next to it by both scripts.

```sh
hawk-hm220 list                                   # connected mice
hawk-hm220 battery
hawk-hm220 sync                                   # read the mouse's real settings
hawk-hm220 dpi --set 1:400 --set 2:1200 --stage 2
hawk-hm220 polling 1000
hawk-hm220 led --mode breathing --color 9b7bff --brightness 8 --speed 2
hawk-hm220 button forward dpi-cycle               # see `functions`
hawk-hm220 macro back --id 1 --steps 'h:50,i:50,enter:30'
hawk-hm220 --dry-run led --mode off               # print frames without writing
hawk-hm220 listen                                 # watch device events
```

<br>

<a id="built"></a>
<p align="center"><img src="docs/h/built.png" alt="How it is built" width="100%"></p>

<p align="center">
  <img src="docs/stack.png" alt="Three crates: mouse3d renders the model, hub is the app, hm220 talks to the mouse; mouse3d and hm220 both feed into hub" width="100%">
</p>

| Crate | What it does |
|---|---|
| [`hm220`](hm220) | The HM220 HID protocol, settings, profiles, Bluetooth status and the `hawk-hm220` CLI. No UI code. |
| [`hub`](hub) | The app, written with [GPUI](https://www.gpui.rs) through [gpui-kit](https://crates.io/crates/gpui-kit). |
| [`mouse3d`](mouse3d) | Loads Hawk's Draco-compressed glTF model and renders it on the CPU in layers (body, LED light, button map), so the light can change every frame without rendering the scene again. |

<br>

<a id="dev"></a>
<p align="center"><img src="docs/h/dev.png" alt="Development" width="100%"></p>

```sh
cargo run -p hawk-hub -- --demo          # app with a simulated mouse
cargo test -p hm220 -p hawk-hub          # protocol, key mapping and colour tests
```

The icons are 24×24 stroke paths drawn in code ([`hub/src/icons.rs`](hub/src/icons.rs)), and both themes live in
[`hub/src/theme.rs`](hub/src/theme.rs). The screenshots in this README are rendered by the app itself without
opening a window, and the other images are drawn by [`scripts/readme-art.py`](scripts/readme-art.py):

```sh
cargo run --release -p hawk-hub --features shots -- --demo --shots docs/screenshots
cargo run --release -p mouse3d --example art -- ~/.cache/hawk-hub/models /tmp/art
python3 scripts/readme-art.py . /tmp/art      # needs Pillow and rsvg-convert
```

The protocol was worked out from the official Electron app and confirmed on real hardware. Everything verified on
hardware is marked as such in [PROTOCOL.md](PROTOCOL.md). To inspect the official app yourself, extract its
`app.asar` into `re/app` with [`re/extract-asar.ps1`](re/extract-asar.ps1). That folder is git-ignored because it is
proprietary code.

<br>

<a id="roadmap"></a>
<p align="center"><img src="docs/h/roadmap.png" alt="Roadmap" width="100%"></p>

<p align="center">
  <img src="docs/roadmap.png" alt="Roadmap. Done: native GPUI interface, Hawk's 3D model with live light, install scripts. Next: prebuilt releases, English interface, more Hawk devices, tray and autostart, hardware-tested Bluetooth" width="100%">
</p>

<br>

<a id="credits"></a>
<p align="center"><img src="docs/h/credits.png" alt="Credits" width="100%"></p>

- [attack-shark-x11-driver](https://github.com/HarukaYamamoto0/attack-shark-x11-driver) by HarukaYamamoto0 (MIT).
  The Attack Shark X11 uses the same Beken firmware family, and its documentation was the key reference for the
  macro format.
- [GPUI](https://www.gpui.rs) by Zed Industries, [gpui-kit](https://crates.io/crates/gpui-kit),
  [draco-gltf](https://crates.io/crates/draco-gltf), [hidapi](https://github.com/ruabmbua/hidapi-rs),
  [sysinfo](https://github.com/GuillaumeGomez/sysinfo).
- The layout and dark look are inspired by [OpenMouse Desktop](https://github.com/OpenMouse-Project/Desktop). No code
  was taken from it.
- [Inter](https://rsms.me/inter) and [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono), SIL Open Font
  License 1.1 (see [`hub/assets/fonts`](hub/assets/fonts)).

<br>

<a id="license"></a>
<p align="center"><img src="docs/h/license.png" alt="License" width="100%"></p>

[MIT](LICENSE) for the source code in this repository. The bundled fonts are under the SIL Open Font License.
The HM220 3D model, the Hawk name and Hawk trademarks belong to Hawk Chair and are **not** covered by this license.
This project is not affiliated with or endorsed by Hawk.
