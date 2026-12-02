# MyBuds

macOS menu-bar app for **realme Buds Air8** (and compatible OPPO / OnePlus / realme earbuds) over Classic Bluetooth RFCOMM. No phone, no account, no cloud, no telemetry.

Based on [QuickBuds](https://github.com/spizganed/QuickBuds) (`v6.4.2`, commit `62613fe8078ac7fd5673c4782014263ddd01cca4`), licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

## Features

- **Menu-bar quick panel & main window** with native macOS Liquid Glass vibrancy
- **Battery & wear state** per earbud and case
- **Noise control:** Off, Transparency, ANC (Smart, Deep, Medium, Light), noise cycle
- **Audio & EQ:** presets, custom 6-band EQ, BassWave, wind reduction, voice boost, 3D spatial audio, game mode
- **Controls & tools:** gesture customization, wear detection, find my earbuds, fit test, Golden Sound, dual/triple device list

## Requirements

- macOS 14 or later (Apple Silicon or Intel)
- Rust stable + Tauri CLI (`cargo install tauri-cli`)
- Earbuds paired with your Mac in **System Settings → Bluetooth**
- Phone companion app (e.g. realme Link) closed (the buds allow one RFCOMM control link at a time)

## Build & Run

Build and sign the `.app` bundle (signing with a stable local identity preserves macOS Bluetooth permissions across rebuilds):

```sh
cd desktop
cargo tauri build --bundles app
cd ..
./packaging/macos/sign.sh desktop/target/release/bundle/macos/MyBuds.app
open desktop/target/release/bundle/macos/MyBuds.app
```

Run from source during development:

```sh
cd desktop
cargo run --bin quickbuds
```

Useful flags & env vars:
- `--panel` — open the menu-bar quick panel immediately
- `QB_DEBUG=1` — log raw protocol frames
- `QB_FAKE=1` — run the UI with simulated earbuds

Hardware probe (not part of the app bundle):

```sh
cd desktop
cargo run --features probe --bin probe -- <BLUETOOTH_ADDRESS> AA0700000601010000 8
```

## First Launch of a Downloaded Build

Release builds are signed ad-hoc. macOS Gatekeeper still blocks them on first launch: it shows “Apple could not verify …” with a **Move to Bin** button. This is not a broken app.

1. Open **System Settings → Privacy & Security**, scroll down, click **Open Anyway** for MyBuds, then confirm.
2. Or remove the download flag and open it from a terminal:

```sh
xattr -dr com.apple.quarantine /Applications/MyBuds.app
open /Applications/MyBuds.app
```

A fully silent launch needs an Apple Developer ID certificate and notarization, which this project does not have.

## macOS Transport Notes

- Uses Classic Bluetooth RFCOMM via `IOBluetooth` (`objc2-io-bluetooth` + `dispatch2`), service UUID `0000079A-D102-11E1-9B23-00025B00A5A5` (channel 15 on Buds Air8).
- `IOBluetooth` delivers channel callbacks on the main run loop; the session thread communicates via `dispatch_sync` and channels.
- The first `openRFCOMMChannelAsync` call in a process returns `kIOReturnError` and is retried automatically.

More details: [docs/PROTOCOL.md](docs/PROTOCOL.md) and [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md).
