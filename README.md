# ListStudio

An independent Rust/Android editor prototype with a Roblox-Studio-inspired workspace layout.

## Prototype features
- Landscape Android application shell
- Explorer panel and selectable scene objects
- Scene viewport preview with a grid and baseplate
- Properties panel
- Select, Move, Rotate, Scale, Terrain and Add Part tool buttons
- GitHub Actions workflow for an ARM64 Android APK build

## Build
Every push to `main` starts the Android build workflow. The APK is uploaded as the `ListStudio-Android-APK` workflow artifact.

## Current limitations
This is an early interface prototype, not a full Roblox Studio replacement. It does not yet import Roblox places, execute Luau scripts, provide full 3D object manipulation, or publish experiences. It is an independent implementation and does not include RuStudio source code.


## Roblox account connection

The project now includes the first secure OAuth 2.0 + PKCE authorization-URL module in `src/roblox_oauth.rs`. It is only the first integration step: browser launch, Android callback handling, token exchange, secure token storage, profile UI, and publishing are not yet wired up. See [docs/ROBLOX_OAUTH.md](docs/ROBLOX_OAUTH.md). ListStudio never needs the user's Roblox password.
