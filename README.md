# directr

A free, open-source, pure-Rust video editor in the spirit of CapCut and Dinoctor: build animated videos
from scenes, layers, camera moves, light, text, pixel characters, images and audio. Native desktop app
(`directr-studio`) plus a scriptable CLI (`directr`). No accounts, no cloud, no AI credits, no network.
Independent project, not affiliated with any other product.

## Run it

```
cargo run --release                      # opens the editor (directr-studio)
cargo run --release -- my.toml           # open a project
cargo build --release                    # binaries in target/release/
```

Needs a stable Rust toolchain. Windows, macOS and Linux (Linux needs the usual GUI libs: wayland/x11, `libasound2-dev`).

## The editor

- **Preview** with live rendering, click or drag layers right on the canvas, transport, loop, frame stepping.
- **Multi-track timeline**: ruler, scene clips with thumbnails, stacked layers, audio tracks with waveforms.
  Drag to move or trim, drag scenes to reorder, split at playhead, snapping, zoom (Ctrl+wheel), auto-follow.
- **Library**: image import (Ken Burns when added as a scene), WAV audio, text styles (title, caption,
  typewriter…), sprites, shapes (including hand-drawn wobbly lines), camera moves (hold, push in, pull back,
  pan, tilt, crash zoom, handheld, shake, orbit), light presets, transitions (cut, fade, crossfade), looks (pixel, sketch, retro CRT).
- **Script tab**: paste a script, choose a mood and voice speed, get one timed shot per sentence with captions,
  camera and light; optional 9:16 vertical.
- **Inspector** for every property of a project, scene, layer or audio clip, with a pixel-art editor for custom sprites.
- **Undo/redo**, save/open (`.toml`), unsaved-changes guard, audio preview playback.
- **Export**: AVI (built in, MJPEG + audio, no ffmpeg), MP4 (H.264 via ffmpeg if installed), GIF, PNG sequence, WAV.
  720p to 4K, 24/30/60 fps, parallel rendering on all cores.

Shortcuts: Space play/pause · S split · Del delete · Ctrl+Z / Ctrl+Shift+Z undo/redo · Ctrl+D duplicate ·
Ctrl+S save · Ctrl+O open · Ctrl+E export · ←/→ step a frame · Alt bypasses snapping.

## The CLI

```
directr init my.toml                              # write a starter project
directr my.toml out.gif                           # also .avi .mp4 .png .wav
directr my.toml frame.png --at 1.5                # single frame
directr my.toml frames/f_%04d.png                 # PNG sequence
directr my.toml out.avi --size 3840x2160 --fps 60
```

## Project format

Projects are plain TOML, so they diff well and are easy to generate. See `examples/demo.toml`.

```toml
[video]            # width=640 height=360 fps=24 style="pixel"|"sketch"|"crt"
[[audio]]          # repeatable; 16-bit or float WAV
file = "voice.wav"
start = 0.0
volume = 1.0

[[scene]]
duration = 3.0
bg = "sunset"      # day|sunset|night|paper|blank, "#hex", or ["#top","#bottom"]
ground = 0.78      # optional floor (fraction of height); ground_color = "#hex"
light = "sunset"   # day|morning|sunset|night|moonlight|fire|neon
camera = "push_in" # static|push_in|pull_out|pan_left|pan_right|tilt_up|tilt_down|crash_zoom|handheld|shake|orbit
camera_amount = 0.3
transition = "fade"   # cut|fade|crossfade

[[scene.item]]
kind = "text"      # text|sprite|image|rect|circle|line
at = [0.5, 0.2]    # fractions of the frame
to = [0.9, 0.2]    # optional movement target (line: end point)
anim = "pop_in"    # none|pop_in|fade_in|slide_in|bounce|wobble|walk|typewriter
start = 0.3        # seconds into the scene; end = hide time (or movement end)
```

Sizes are authored for a 640-wide frame and scale automatically at any export size.

## Honest limits

- Visuals are generated (pixel/vector style), not a footage editor: no importing or cutting video clips.
- Audio input is WAV only (convert MP3 first). Audio plays in preview and ends up in AVI, MP4 and WAV exports.
- AVI is MJPEG (large files). MP4 needs ffmpeg on your PATH.
- Text uses a built-in uppercase pixel font (letters, digits, `!?.,-:`).
- No rotation, keyframe curves or multi-clip video tracks yet.

Public domain under the [Unlicense](LICENSE).
