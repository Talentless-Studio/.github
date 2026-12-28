# Stack benchmark: one reference scene, every stack

The same 10-second clip rendered end to end (footage decode → draw → H.264 mp4) by each candidate stack, to pick the
stack new engines are written on. The scene is a typical heavy story skin: footage in a tilted print with a soft
shadow, typed subtitles, a display title, redrawn vector lines, full-frame bloom + RGB split + grain.

Canvas 1080x1920, 30 fps, 300 frames, `t = f / 30` for frame `f = 0..299`. Pixels, origin top-left, y down. Colours are
sRGB 8-bit and all maths runs on those values as they are (no linear-light conversion). Angles in degrees, positive =
clockwise on screen. Every frame is a pure function of `f`. Anything static may be built once and cached, as a real
skin would; anything that changes per frame must really be recomputed.

Assets (`assets/`): `footage.mp4` (1920x1080, 30 fps, 300 frames, H.264, no B-frames, GOP 30), `ArialBold.ttf`,
`Impact.ttf`, `CourierNewBold.ttf`. Load the fonts from these files, not by system name.

## Layers, bottom to top

1. **Background** (static). `base(y) = lerp((28,10,46), (8,20,48), y / 1919)`;
   `d = sqrt(((x-540)/1080)^2 + ((y-768)/1920)^2)`; `rgb = base * clamp(1.15 - 0.9 d, 0.2, 1)`.

2. **Ridges** (redrawn every frame): 24 open polylines. Line `i = 0..23`: `y0 = 1180 + 26 i`; 113 points at
   `x = -20, -10, ..., 1100`, `y = y0 + 14 sin(0.012 x + 1.3 t + 0.5 i) + 7 sin(0.031 x - 0.9 t + 1.1 i)`.
   Stroke 3 px, round caps and joins, antialiased, colour (190,150,255), alpha `0.25 + 0.5 i / 23`.

3. **Print**: a group rotated by `theta = 2 sin(1.5 t)` degrees about (540, 560). In the group's own coordinates:
   - shadow: the paper shape moved by (0, +26) in screen space (after the rotation), black, alpha 0.55, Gaussian blur
     sigma 24. Under the paper.
   - paper: rounded rect x 80..1000, y 267.5..852.5 (920x585), radius 6, fill (236,226,214).
   - footage window: rounded rect x 100..980, y 287.5..782.5 (880x495), radius 4, antialiased edge. It shows frame `f`
     of footage.mp4: zoom `z = 1 + 0.06 f / 299`, the centred `1920/z x 1080/z` region of the source scaled into the
     window (linear or better filtering; the push-in must be smooth, no whole-pixel steps). Graded:
     `rgb' = clamp(M rgb, 0, 255)`, `M = [[1.05,-0.03,-0.02],[-0.02,1.00,0.02],[0.00,0.04,0.92]]`, then
     `rgb'' = 255 (rgb'/255)^0.92`.
   - caption: Courier New Bold 30 px, fill (60,50,45), baseline-left at (100, 828), text
     `"кадр %04d · %05.2f" % (f, t)` (it changes every frame).

4. **Title**: `ЭТАЛОННАЯ СЦЕНА`, Impact 120 px, centred on x = 540 by its advance width, baseline y = 200, scaled by
   `s = 1 + 0.03 sin(pi t)` about (540, 160). Drawn three times: a hard shadow (fill + 8 px outline, black, opaque)
   moved by (6, 6); the 8 px black outline (round joins); the white fill.

5. **Subtitles**: Arial Bold 64 px, three cards of two lines; card `k` is on screen for frames `100k .. 100k+99`.
   Each line is centred on x = 540 by the advance of the whole line; baselines y = 1010 and y = 1090. Words are
   numbered across both lines `j = 0, 1, ...`; word `j` is visible when `f - 100k >= 6 j`. The newest visible word is
   (255,214,64), the older ones white; every visible word has a 6 px black outline (round joins) under its fill. Word
   positions come from the full line laid out as one string, so nothing moves as words appear.
   - card 0: `Каждый новый скин` / `рисует кадр заново`
   - card 1: `Түн считает кадры:` / `триста штук за раз`
   - card 2: `Побеждает тот стек,` / `где быстрее и проще`

6. **Progress**: 30 ticks, rounded rects `x = 60 + 32.4 i`, y 1840..1880, 22 wide, radius 6: tick `i` is
   (255,214,64) opaque when `i <= floor(30 f / 300)`, else white at alpha 0.25. A circle of radius 14 at
   `(60 + 960 f / 299, 1815)`, fill (255,90,120).

7. **Post**, the whole frame, in this order:
   - bloom: at half size (2x2 mean), `bright = max(rgb - 170, 0)`, Gaussian blur sigma 10 (half-size pixels),
     bilinear back to full size, `rgb = clamp(rgb + 1.5 bloom)`.
   - RGB split: `out.r(x, y) = in.r(x - 3, y)`, `out.b(x, y) = in.b(x + 3, y)`, green as is (edges clamp).
   - grain (off with `--grain 0`): the same integer added to R, G and B of a pixel, uniform in -4..+4, a new
     pattern every frame, full resolution. Any hash or a cycle of >= 8 precomputed tiles.

## Output and command line

`out/<stack>[_variant].mp4`: H.264 High, yuv420p, BT.709 limited range, 30 fps, 300 frames, upload quality (libx264
preset fast CRF 16 with a 25 Mbit/s cap, or the hardware encoder at 25 Mbit/s).

Every implementation is one command that takes:

    --frames N        render only the first N frames (default 300)
    --grain 0|1       grain off / on (default 1); frames are compared with it off
    --png F PATH      write frame F as a PNG (after post) and exit, no video
    --enc x264|vt|none   which encoder (none = draw and read back every frame, discard it): the ones the stack has
    --out PATH        the mp4

and prints one JSON line at the end:
`{"stack": "...", "enc": "...", "frames": 300, "startup_s": 1.2, "render_s": 3.4, "fps": 88.2}` where `startup_s`
is everything before the first frame starts drawing (process start, compiling, loading assets) and `render_s` is the
rest up to the finished, closed mp4.

Reference frames came from the old Python renderer, grain off. A port is right
when its frames look the same (different rasterizers and blur kernels give 30+ dB PSNR, not identical bytes).
