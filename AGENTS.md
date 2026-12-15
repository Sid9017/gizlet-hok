# Riftwatch

The approved playable scope and build commands are in [README.md](README.md).

- Read controls through `gizlet/device-input`. Map Gizlet actions inside the game and keep the system's remapping, sticks and A/B setting.
- Preserve the press, aim and release flow. A target skill resolves against the target shown while aiming, and cancels if it is no longer valid.
- Keep the combat rules independent of raylib and use the same rules on desktop, Gizlet OS and web. Check 640×480 readability when changing game UI.
- Keep original model sources in `art/` and the game-ready files in `assets/`. Document external assets in [ASSETS.md](ASSETS.md).
- Use `scripts/dev.sh` for builds, tests and packages. Keep Store publication separate from package verification until a channel is chosen.
