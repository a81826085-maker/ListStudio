# STRIKE FORCE MOBILE

Android-first Rust FPS prototype. The APK is the game core; content is fetched from the GitHub-hosted manifest and written into the app's temporary cache.

## Build
GitHub Actions builds an ARM64 Android APK on pushes to the `strike-force-mobile` branch or via manual workflow dispatch.

## Controls
- Left side: virtual movement stick
- Drag the right side: look around
- FIRE: shoot
- R: reload (keyboard in this prototype)
- Pause button: pause/resume

## Content delivery
The core reads `game-assets/manifest.json`, then downloads each listed file. Add maps, configuration, textures, sounds and model files to the manifest in later updates. Content is kept separate from the APK so it can be updated independently.

## Current milestone
The first Android core contains a main menu, a simple 3D Industrial Zone, five moving target bots, touch movement/look/fire, health and ammo HUD. It is an early prototype; models, sound, pathfinding, real weapon animation, and multiplayer are not finished.
