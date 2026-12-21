# NopalCord Android v0.1

Experimental Android application shell for the RustCord workspace.

## Current scope

- egui mobile-oriented interface
- ARM64 Android package target
- local in-memory demo messages
- GitHub Actions APK build

## Not implemented yet

This prototype does not connect to Discord, authenticate accounts, sync servers,
send real messages, or upload files. Those features require a separate Android
compatibility audit of RustCord's existing backend crates before integration.

## Build locally

Install Rust, Android SDK/NDK and cargo-apk, then run:

```sh
cargo apk build -p nopalcord-android --lib --release
```

The Android package ID is `com.falzzmc.nopalcord`.
