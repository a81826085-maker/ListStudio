# ListStudio

An independent Android editor prototype with a Roblox-Studio-inspired workspace layout.

## Current prototype

- Landscape Android app shell.
- Explorer panel with selectable scene entries.
- Scene preview with a grid and baseplate.
- Properties panel.
- Select, Move, Rotate, Scale, Terrain and Add Part tool buttons.
- ARM64 and x86_64 Android build targets.
- CI checks APK signature, Android manifest, native library ABIs and 16 KiB alignment.
- CI installs and launches the APK on an Android 15 emulator and checks for startup crashes.

## Build and verification

Every push to `main` starts the Android workflow. A successful run produces the `ListStudio-Android-APK` artifact only after the APK passes static validation. A second job installs and launches it in an Android emulator.

## Important limitations

This is an early interface prototype, not a full Roblox Studio replacement. The viewport is currently a visual scene preview, not a complete interactive 3D editor. Move, Rotate, Scale and Terrain are interface controls only; full object transforms, mesh/model import, Luau execution, project save/open, Play simulation and Roblox publishing are not implemented yet.

## Roblox account integration

The project contains an optional native Roblox session networking module in `src/roblox_session.rs`. It is not connected to an Android login screen. Android Keystore storage and account UI are not implemented. Do not put a `.ROBLOSECURITY` cookie in source code, GitHub, issue reports or chat. The module is excluded from the default APK build and can be compiled explicitly with the `roblox-session` Cargo feature.

ListStudio does not use OAuth in this project.
