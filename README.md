# directr

A free, open-source, pure-Rust desktop video studio for faceless creators in the spirit of [Dinoctor](https://dinoctor.com): direct animated shots with art worlds, cinematic camera moves, interactive lighting & shadows, TrueType typography, procedural characters/charts, and built-in sound effects. Native desktop app (`directr-studio`) plus a scriptable CLI (`directr`). No accounts, no cloud, no AI credits.

## Run it

```
cargo run --release                      # opens the studio (directr-studio)
cargo run --release -- my.toml           # open a project
cargo build --release                    # binaries in target/release/
```

Needs a stable Rust toolchain. Windows, macOS and Linux (Linux needs the usual GUI libs: wayland/x11, `libasound2-dev`).

## The Dinoctor-style Director Studio

- **5 Workspace Modes**: `Sound and script`, `Scene`, `Thumbnail`, `Storyboard`, and `Learn` (interactive directing guide with one-click camera, light, and action application).
- **12 Art Styles (Worlds)**: `Documentary`, `Paper`, `Doll`, `Shadow`, `Chalk`, `Neon`, `Ember`, `Pixel`, `Toon`, `Voxel`, `Dino City`, and `Blank` — each with its own stage backdrop, lighting mood, shadows, bloom/grain, and typography.
- **Interactive Lighting & Cast Shadows**: 18 presets (`Documentary Key`, `Noir Blinds`, `Rim / Backlight`, `Golden Hour`, `Candlelight`, `Neon Cyber`, `Horror Red Room`, etc.) plus a draggable light handle right on the canvas; layers with `Shadow` and `Catch the light` dynamically cast shadows away from the light source.
- **17 Camera Presets & Keyframes**: `Slow Push`, `Push In`, `Pull Back`, `Crash Zoom`, `Dolly Zoom`, `Pan Left/Right`, `Whip Pan`, `Tilt Up/Down`, `Hero Rise`, `Crane Up`, `Arc Sweep`, `Orbit`, `Handheld`, `Impact Shake`, plus per-shot camera keyframes.
- **TrueType Typography & Documentary Graphics**: Anti-aliased vector text (`Bold`, `Sans`, `Serif`, `Mono`, `Pixel`) with `[bracket]` highlight pills, Polaroid & taped photo cards, animated Pie & Bar charts, live Magnifying Glass zoom lens, and articulated characters (`Man in suit`, `Detective`, `Presenter`, `Silhouette`, `Dino Director`).
- **Multi-Track Timeline**: `Shots` & `Keyframes` views, stacked `Layers`, plus `Voice`, `Music`, and `Sounds` lanes with `M` / `S` / `+` controls, `Big | Small | Bars` density toggle, and a **14-sound procedural SFX pack** (`Whoosh`, `Pop In`, `Soft Thud`, `Deep Boom`, `Camera Shutter`, `Tension Riser`, etc.) with one-click `Auto-SFX`.
- **Thumbnail Studio & Hook Check**: Dedicated `16:9` thumbnail designer with live YouTube feed preview and PNG export, plus opening hook scoring in `Sound and script`.
- **Export**: Built-in AVI (MJPEG + audio, no ffmpeg), MP4 (H.264 + AAC via ffmpeg if installed), GIF, PNG sequence, and WAV audio mix up to 4K 60fps.

Shortcuts: Space play/pause · S split · Del delete · Ctrl+Z / Ctrl+Shift+Z undo/redo · Ctrl+D duplicate · Ctrl+S save · Ctrl+O open · Ctrl+E export · ←/→ step a frame · Alt bypasses snapping.

## The CLI

```
directr init my.toml                              # write a starter project
directr my.toml out.gif                           # also .avi .mp4 .png .wav
directr my.toml frame.png --at 1.5                # single frame
directr my.toml frames/f_%04d.png                 # PNG sequence
directr my.toml out.avi --size 3840x2160 --fps 60
```

Public domain under the [Unlicense](LICENSE).
