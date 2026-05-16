# chrome-for-testing

> Pure-Rust manager for Google's
> [chrome-for-testing](https://googlechromelabs.github.io/chrome-for-testing/)
> binaries. Auto-downloads `chrome-headless-shell` for the
> running platform, caches it, and hands you a path you can
> spawn. Cross-platform on the five desktop targets Google
> publishes: linux64, mac-x64, mac-arm64, win64, win32.

Built for the [Nexo](https://github.com/lordmacu/nexo-rs) agent
framework — a Rust multi-agent framework with NATS event bus,
pluggable LLM providers, channel plugins (WhatsApp, Telegram,
Email, Browser), memory, MCP, and a SaaS-grade microapp surface.
This crate is the lightweight alternative to bundling full
Chromium or Playwright assets.

## Why

Headless browser automation in 2026 still effectively requires
either Chromium (200+ MB, full V8) or a niche fork (Lightpanda,
Servo) with serious caveats. `chrome-headless-shell` is Google's
official, lightweight headless-only Chromium build — same V8,
same CDP, same site compatibility, but ~85 MB instead of 200+.

This crate gives you the same UX as Puppeteer's binary download
flow, in pure Rust, with no Node toolchain:

- Detects the running platform.
- Fetches the official `chrome-for-testing` JSON catalogue.
- Downloads the matching zip and extracts it under
  `$XDG_CACHE_HOME/chrome-for-testing/<version>/`.
- Sets the executable bit on Unix.
- Returns the absolute path. You spawn it however you want.

## Quick start

```toml
[dependencies]
chrome-for-testing = "0.1"
```

```rust
use chrome_for_testing::ensure_chrome_headless_shell;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let bin = ensure_chrome_headless_shell().await?;
    println!("chrome-headless-shell at: {}", bin.display());
    Ok(())
}
```

The end-to-end example (download → spawn → CDP → navigate →
screenshot, ~150 LOC) is in [`examples/smoke.rs`](examples/smoke.rs):

```bash
cargo run --example smoke -- https://example.com
# → ✓ screenshot saved to /tmp/cft-smoke.png (17585 bytes)
```

## API

| Item | Purpose |
|---|---|
| `ensure_chrome_headless_shell() -> PathBuf` | One-shot helper — detect, download, extract, return path |
| `Manager::new()` | Build a manager bound to the current platform + default cache |
| `Manager::with_cache_dir(p)` | Override the cache root |
| `Manager::with_channel("Stable")` | Pin to `Stable` / `Beta` / `Dev` / `Canary` |
| `Manager::ensure() -> PathBuf` | Cache-hit fast path; download if missing |
| `Platform::current()` | Detect the running host (`Option<Platform>`) |

## Platform support

| Platform | Status | Binary size |
|----------|--------|-------------|
| Linux x86_64 | ✅ | ~85 MB extracted |
| Linux aarch64 | ❌ Google doesn't publish a build |
| macOS x86_64 (Intel) | ✅ | ~95 MB |
| macOS aarch64 (Apple Silicon) | ✅ | ~85 MB |
| Windows x64 | ✅ | ~95 MB |
| Windows x86 (32-bit) | ✅ | ~95 MB |
| Windows aarch64 | ❌ Google doesn't publish a build yet |
| Android | ❌ Use the system WebView (out of scope) |
| iOS | ❌ Apple WebKit-only policy |

## Cache layout

```
$XDG_CACHE_HOME/chrome-for-testing/
└── <version>/                                  e.g. 148.0.7778.167
    └── <zip-root>/                             e.g. chrome-headless-shell-linux64
        ├── chrome-headless-shell               (binary; .exe on Windows)
        └── ... (chrome's auxiliary files)
```

Override the cache root with `NEXO_BROWSER_CACHE=/some/path`.

## Channel + version

Defaults to the `Stable` channel from
`last-known-good-versions-with-downloads.json`. We don't yet
support pinning to a specific version; if you need that, file
an issue or fork.

## License

MIT OR Apache-2.0.
