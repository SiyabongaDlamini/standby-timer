# Contributing to StandBy

Contributions, forks, and ideas are welcome. StandBy is intentionally built in **100% pure Rust** using native macOS AppKit, CoreGraphics, and QuartzCore bindings (`objc2`) — no Electron, no WebView, and no JavaScript.

## Local Development

```bash
git clone https://github.com/SiyabongaDlamini/standby-timer.git
cd standby-timer
cargo run
```

To regenerate the 2x Retina screenshots used in the README:

```bash
cargo run -- --render-previews assets/screenshots
```

## Ideas & Good First Contributions

- Additional StandBy Smart Stack widgets (e.g., Pomodoro interval counter, system battery ring, upcoming calendar event)
- Additional StandBy Clock faces and color themes
- Global macOS keyboard shortcut registration (`CGEventTap` / Carbon hotkey)
- Universal binary packaging (`aarch64-apple-darwin` + `x86_64-apple-darwin`)

## Pull Request Guidelines

1. Keep the UI faithful to Apple's minimalist StandBy aesthetic (no emojis, crisp vector drawing, native SF typography).
2. Ensure `cargo check` and `cargo build --release` succeed with zero warnings.
3. Include updated screenshots if your PR adds or changes a visual mode.
