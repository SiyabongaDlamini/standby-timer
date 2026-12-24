<div align="center">
  <img src="assets/icon.png" alt="StandBy Icon" width="112" height="112" />
  <h1>StandBy</h1>
  <p><strong>Apple's iPhone StandBy Mode — rebuilt as a native, always-on-top macOS floating clock and focus timer in 100% pure Rust.</strong></p>
  <p>
    <a href="https://github.com/SiyabongaDlamini/standby-timer/actions/workflows/ci.yml">
      <img src="https://github.com/SiyabongaDlamini/standby-timer/actions/workflows/ci.yml/badge.svg" alt="macOS Build" />
    </a>
    <img src="https://img.shields.io/badge/Rust-100%25-000000?style=flat&logo=rust&logoColor=white" alt="100% Rust" />
    <img src="https://img.shields.io/badge/macOS-13%2B-000000?style=flat&logo=apple&logoColor=white" alt="macOS 13+" />
    <img src="https://img.shields.io/badge/Binary-~677%20KB-FF9F0A?style=flat" alt="677 KB Binary" />
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/License-MIT-white?style=flat" alt="MIT License" />
    </a>
  </p>
</div>

<br />

<div align="center">
  <table>
    <tr>
      <td align="center" width="50%">
        <img src="assets/screenshots/widgets-default.png" alt="StandBy Dual Widgets" width="100%" />
        <br />
        <sub><strong>Dual Smart Stacks</strong> — Analog Dial + StandBy Timer</sub>
      </td>
      <td align="center" width="50%">
        <img src="assets/screenshots/timer-standby.png" alt="StandBy Timer Live Activity" width="100%" />
        <br />
        <sub><strong>StandBy Timer</strong> — Apple iOS Live Activity Layout</sub>
      </td>
    </tr>
  </table>
</div>

---

## Why StandBy?

Most desktop timers are heavy Electron apps that disappear behind full-screen windows and clutter your screen. **StandBy** is engineered directly on Apple's native **AppKit**, **CoreGraphics**, and **QuartzCore** APIs in **pure Rust** (`objc2`):

- **~677 KB native binary** — zero Electron, zero WebView, zero JavaScript, near-zero idle CPU.
- **Cannot be covered by any app** — pinned at `NSStatusWindowLevel` across all macOS Spaces and full-screen applications.
- **True Apple translucent glass** — real macOS `NSVisualEffectView` HUD backdrop blur clipped with an exact rounded-rect `maskImage` and continuous squircle corners.
- **Native Apple typography & vectors** — rendered with genuine `SF Pro Rounded`, `SF Pro Display`, tabular lining digits, and hand-drawn CoreGraphics vector icons. Zero emojis.
- **Distraction-free hover chrome** — all controls fade completely away when your cursor leaves the widget. Drag anywhere on the glass to move it to any spot on any display.

---

## Feature Showcase

### Dual Widget Stacks & Hover Controls
Scroll vertically on either half (or click the edge dots) to cycle widgets independently, just like iOS StandBy Smart Stacks. Hover anywhere to reveal view tabs, Night Mode, accent themes, glass opacity, 12H/24H format, completion chime, and Compact / Standard / Large sizing.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/widgets-calendar-hover.png" alt="Calendar Widget and Hover Controls" width="100%" />
      <br />
      <sub><strong>Digital Clock + Live Calendar</strong> (with hover controls visible)</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/timer-hover-presets.png" alt="Timer Hover Presets" width="100%" />
      <br />
      <sub><strong>Timer & Stopwatch</strong> — Hover-only presets (15m, 25m, 45m, 60m) & daily total</sub>
    </td>
  </tr>
</table>

### All 5 Apple StandBy Clock Faces + Night Mode
Scroll vertically in Clock view to switch between **Digital**, **Float**, **Analog**, **Solar**, and **World**. When a timer or stopwatch is running, a clickable **Dynamic Island** live pill floats at the top center.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/clock-digital-live.png" alt="StandBy Digital Clock with Dynamic Island Pill" width="100%" />
      <br />
      <sub><strong>Digital</strong> — With live Dynamic Island timer pill</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/clock-float.png" alt="StandBy Float Clock" width="100%" />
      <br />
      <sub><strong>Float</strong> — Oversized SF Pro Rounded Heavy numerals</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/clock-analog.png" alt="StandBy Analog Clock" width="100%" />
      <br />
      <sub><strong>Analog</strong> — 60 ticks, sweeping second hand & date complication</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/clock-world.png" alt="StandBy World Clock" width="100%" />
      <br />
      <sub><strong>World</strong> — Dot-matrix world map synced to your local UTC offset</sub>
    </td>
  </tr>
</table>

<div align="center">
  <img src="assets/screenshots/night-mode.png" alt="StandBy Night Mode Solar" width="56%" />
  <br />
  <sub><strong>Night Mode (Solar)</strong> — Low-light crimson StandBy tint across every view</sub>
</div>

---

## Quick Start

### Prerequisites
- macOS 13.0 or later (Apple Silicon or Intel)
- [Rust toolchain](https://rustup.rs/) (`rustc` / `cargo`)

### Run from Source
```bash
git clone https://github.com/SiyabongaDlamini/standby-timer.git
cd standby-timer
cargo run --release
```

### Build a macOS `.app` Bundle & `.dmg` Installer
```bash
chmod +x scripts/package-dmg.sh
./scripts/package-dmg.sh
```
This builds the release binary for your Mac, renders `AppIcon.icns`, bundles `StandBy.app`, and creates `StandBy-1.0.0.dmg` ready to drag into `/Applications`.

---

## Controls & Shortcuts

| Action | Gesture / Shortcut |
| --- | --- |
| Move anywhere on screen | Click and drag anywhere on the glass |
| Switch view (`Widgets` / `Clock` / `Timer`) | Horizontal scroll or `Left` / `Right` arrows |
| Cycle Smart Stacks or Clock Faces | Vertical scroll or `Up` / `Down` arrows |
| Start / Pause timer or stopwatch | `Space` |
| Reset timer or stopwatch | `R` |
| Toggle Night Mode (crimson tint) | `N` |
| Cycle StandBy accent colors | `C` |
| Cycle glass opacity (translucent to deep black) | `T` |
| Resize widget (`Compact` / `Standard` / `Large`) | `1` / `2` / `3` |
| Toggle completion chime | `S` |
| Hide to `StandBy` menu bar item | `H` or `Esc` |

Preferences, window coordinates, and today's accumulated focus duration persist automatically in `~/Library/Application Support/StandByTimer/config.json`.

---

## Project Architecture

```text
standby-timer/
├── src/
│   ├── main.rs        # Entry point and CLI helpers (--render-previews, --render-icon)
│   ├── window.rs      # Always-on-top NSPanel, NSVisualEffectView rounded mask, Menu Bar
│   ├── render.rs      # StandBy Widgets, 5 Clock Faces, Live Activity Timer, Hover Chrome
│   ├── state.rs       # System clock sync, monotonic timer/stopwatch, JSON persistence
│   ├── theme.rs       # Apple StandBy palette, Night Mode, SF Pro Rounded/Tabular fonts
│   └── icons.rs       # Pure CoreGraphics vector icons (zero emojis)
├── scripts/
│   └── package-dmg.sh # Reproducible .app and .dmg packaging script
├── assets/
│   ├── icon.png
│   └── screenshots/   # 2x Retina feature showcase
├── .github/workflows/
│   └── ci.yml         # macOS Rust CI build
├── .gitattributes     # Clean 100% Rust Linguist classification
├── CONTRIBUTING.md
└── LICENSE            # MIT
```

---

## Contributing & License

Forks, stars, and pull requests are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md) to get started.

Released under the [MIT License](LICENSE).
