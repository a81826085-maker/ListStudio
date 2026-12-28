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
