# directr

A free, open-source, pure-Rust desktop video studio for faceless creators in the spirit of [Dinoctor](https://dinoctor.com): direct animated shots with art worlds, cinematic camera moves, interactive lighting & shadows, TrueType typography, procedural characters/charts, and built-in sound effects. Native desktop app (`directr-studio`) plus a scriptable CLI & MCP server (`directr`). No accounts, no cloud, no AI credits.

Live site: https://ahpah-dev.github.io/directr/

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
- **Multi-Track Timeline & Auto-Installed AI Voiceover (`Ekam/Libra-TTS`)**: `Shots` & `Keyframes` views, marquee box selection & multi-drag/delete, stacked `Layers`, plus `Voice`, `Music`, and `Sounds` lanes with `M` / `S` / `+` controls, `Big | Small | Bars` density toggle, a **14-sound procedural SFX pack** with one-click `Auto-SFX`, and built-in **Libra-TTS** neural narration (`nina`, `sofia`, `aliya`, `maya`, `omar`, `jon`, `bob`, `sam` across 12 expressive styles) that auto-installs an isolated environment and syncs voiceovers & shot durations onto the `Voice` track.
- **Thumbnail Studio & Hook Check**: Dedicated `16:9` thumbnail designer with presets, YouTube `12:34` safe zone, live feed preview, and 4K PNG export, plus opening hook scoring in `Sound and script`.
- **One-Click AI Agent Connectors (MCP)**: Connect **Claude Code**, **Antigravity**, or **Codex** in one click from `Connect AI` in the top bar (or `AI` in the left rail) so AI agents can inspect and edit your video live inside the open studio (with full `Ctrl+Z` undo).
- **Export**: Built-in AVI (MJPEG + audio, no ffmpeg), MP4 (H.264 + AAC via ffmpeg if installed), GIF, PNG sequence, and WAV audio mix up to 4K 60fps.

Shortcuts: Space play/pause · S split · Del delete · Ctrl+Z / Ctrl+Shift+Z undo/redo · Ctrl+D duplicate · Ctrl+A select all · Ctrl+S save · Ctrl+O open · Ctrl+E export · ←/→ step a frame · Alt bypasses snapping.

## The CLI & MCP Server

```
directr init my.toml                              # write a starter project
directr connect all                               # register MCP server for Claude Code, Antigravity & Codex
directr mcp                                       # run stdio MCP server (live bridge or headless TOML)
directr tts-install                               # auto-install Ekam/Libra-TTS runtime & model
directr tts "In 2007..." out.wav --voice nina --style documentary
directr my.toml out.gif                           # also .avi .mp4 .png .wav
directr my.toml frame.png --at 1.5                # single frame
directr my.toml frames/f_%04d.png                 # PNG sequence
directr my.toml out.avi --size 3840x2160 --fps 60
```

Public domain under the [Unlicense](LICENSE).
