# StandBy

A lightweight, native macOS floating StandBy clock and focus timer built in 100% pure Rust using Apple's native AppKit, CoreGraphics, and QuartzCore frameworks.

## Features

- **Always-on-top translucent glass:** Floats above all applications and full-screen Spaces with native macOS `NSVisualEffectView` HUD blur and continuous rounded corners.
- **Freely movable:** Drag anywhere on the widget to place it anywhere on screen; position and preferences persist automatically.
- **StandBy Views:**
  - **Widgets:** Dual Smart Stack layout (Analog Clock, Digital Clock, Local Time on the left; Timer, Stopwatch, Calendar on the right).
  - **Clock Faces:** Digital, Float, Analog (with 3 o'clock date complication), Solar, and World (dot-matrix map with local timezone pin).
  - **Timer:** Apple iOS StandBy Live Activity layout with circular Pause/Play progress ring, Cancel/Reset button, oversized tabular countdown digits, and hover-only duration presets (`15m`, `25m`, `45m`, `60m`) + Stopwatch mode.
- **Night Mode:** Low-light monochromatic crimson-red StandBy mode.
- **Hover-only controls:** All chrome fades out completely when the cursor leaves the widget.
- **Native Menu Bar item:** Show/hide, switch views, toggle Night Mode, adjust opacity/size, or reset position anytime.

## Controls & Shortcuts

- **Move:** Drag anywhere on the widget
- **Switch views:** Horizontal scroll or `Left` / `Right` arrow keys
- **Cycle Smart Stacks / Clock Faces:** Vertical scroll or `Up` / `Down` arrow keys
- **Start / Pause:** `Space`
- **Reset:** `R`
- **Night Mode:** `N`
- **Accent Color:** `C`
- **Glass Opacity:** `T`
- **Widget Size:** `1` (Compact), `2` (Standard), `3` (Large)
- **Sound Chime:** `S`
- **Hide to Menu Bar:** `H` or `Esc`

## Build from Source

```bash
cargo build --release
```

## License

MIT
