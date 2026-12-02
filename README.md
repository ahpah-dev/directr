# directr

Tiny, dependency-light animated video maker in pure Rust. Describe scenes, shots,
camera moves and light in a TOML file; get a GIF, MP4 or PNG. No GUI, no accounts, no AI credits, no network.
An independent take on the "direct, don't animate" idea; not affiliated with any other product.

```
cargo build --release
directr examples/demo.toml demo.gif           # built-in encoder
directr examples/demo.toml frame.png --at 1.5 # single frame
directr examples/demo.toml demo.mp4           # pipes to ffmpeg if installed
```

## Project format

```toml
[video]            # all optional: width=640 height=360 fps=24
[[scene]]
duration = 3.0
bg = "sunset"      # day|sunset|night|paper|blank, "#hex", or ["#top","#bottom"]
ground = 0.78      # optional floor line (fraction of height), ground_color = "#hex"
light = "sunset"   # day|sunset|night|neon
camera = "push_in" # static|push_in|pull_out|pan_left|pan_right|shake  (camera_amount = 0.3)
transition = "fade"  # cut|fade

[[scene.item]]
kind = "text"      # text|sprite|rect|circle|line
at = [0.5, 0.2]    # position, fractions of the frame
to = [0.9, 0.2]    # optional: move there from start to end (line: end point)
anim = "pop_in"    # none|pop_in|fade_in|slide_in|bounce|wobble|walk
start = 0.3        # seconds into the scene; end = hide time (or move end)
```

Per kind: `text` (`text`, `size`, `color`; letters/digits and `!?.,-:`), `sprite`
(`sprite = "person|dino|tree"` or custom `art = ["..cc..", ...]` with `palette = { x = "#hex" }`),
`rect` (`w`, `h`), `circle` (`r`), `line` (`thickness`, `wobble` for hand-drawn lines).
See `examples/demo.toml`.

## Not included
Audio, GUI timeline, art styles beyond pixel, rotation, a bundled MP4 encoder (ffmpeg is optional).

Public domain under the [Unlicense](LICENSE).
