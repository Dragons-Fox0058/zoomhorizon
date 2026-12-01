# ZoomHorizon

A small Horizon Launcher zoom mod for Minecraft 26.3.

## Features

- Hold **C** to zoom; release to return to the normal view.
- Fixed **20×** zoom.
- Smooth zoom transition.
- Reduced mouse-turn scale while zoomed for steadier aiming.
- Built as a sandboxed WebAssembly `.hmod` package by GitHub Actions. Players download the finished package; they do not need Rust, Cargo, or a local build.

## Download

Open **Releases** and download `zoomhorizon.hmod` from the latest release.

## Install

1. Open the Horizon Launcher and select your 26.3 instance.
2. Open that instance's **Mods** page and install the local `.hmod` file, or place it in the instance's `horizon-mods/` folder.
3. Enable ZoomHorizon if the launcher/game asks.
4. Start the game and hold **C**.

## Build

Push a version tag such as `v1.0.0`, or run the **Build ZoomHorizon** workflow manually. GitHub Actions creates the `.hmod` and attaches it to the release for that tag.

## Compatibility

Target: Horizon / Minecraft 26.3. Horizon's mod API and launcher versions can change; the release workflow builds against the SDK available when it runs.

## License

MIT. See [LICENSE](LICENSE).
