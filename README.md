# directr

Tiny, dependency-light animated video maker in pure Rust. Describe scenes, shots,
camera moves and light in a TOML file; get a GIF, MP4 or PNG. No GUI, no accounts, no AI credits, no network.
An independent take on the "direct, don't animate" idea; not affiliated with any other product.

```
cargo build --release                         # binary: target/release/directr
directr init my.toml                          # write a starter project
directr my.toml out.gif                       # built-in encoder
directr my.toml frame.png --at 1.5            # single frame
directr my.toml frames/f_%04d.png             # PNG sequence (dir must exist)
directr my.toml out.mp4 --size 3840x2160 --fps 60   # needs ffmpeg on PATH; muxes [[audio]]
directr my.toml mix.wav                       # just the audio mix
```
Frames render in parallel on all cores. Sizes in the file are authored for a 640-wide frame and scale with `--size`.

## Project format

```toml
[video]            # all optional: width=640 height=360 fps=24 style="pixel"  (pixel|sketch|crt)

[[audio]]          # optional, repeatable, 16-bit/float WAV, mixed to 44.1k stereo
file = "voice.wav"
start = 0.0
volume = 1.0

[[scene]]
duration = 3.0
bg = "sunset"      # day|sunset|night|paper|blank, "#hex", or ["#top","#bottom"]
ground = 0.78      # optional floor line (fraction of height), ground_color = "#hex"
light = "sunset"   # day|sunset|night|neon
camera = "push_in" # static|push_in|pull_out|pan_left|pan_right|shake  (camera_amount = 0.3)
transition = "fade"  # cut|fade|crossfade

[[scene.item]]
kind = "text"      # text|sprite|rect|circle|line
at = [0.5, 0.2]    # position, fractions of the frame
to = [0.9, 0.2]    # optional: move there from start to end (line: end point)
anim = "pop_in"    # none|pop_in|fade_in|slide_in|bounce|wobble|walk|typewriter
start = 0.3        # seconds into the scene; end = hide time (or move end)
```

Per kind: `text` (`text`, `size`, `color`; letters (shown uppercase), digits and `!?.,-:`), `sprite`
(`sprite = "person|dino|tree|house|car|cloud"` or custom `art = ["..cc..", ...]` with `palette = { x = "#hex" }`),
`rect` (`w`, `h`), `circle` (`r`), `line` (`thickness`, `wobble` for hand-drawn lines).
See `examples/demo.toml`.

## Not included
A GUI timeline, rotation, a bundled MP4 encoder (ffmpeg is optional; GIF/PNG/WAV need nothing). Audio only ends up in MP4/WAV.

Public domain under the [Unlicense](LICENSE).
