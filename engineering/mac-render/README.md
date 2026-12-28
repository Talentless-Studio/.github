# One 10-second scene, seven render stacks on a Mac

Data for "Seven ways to render the same 10 seconds of video on a Mac". MacBook Pro M3 Pro (6 fast and 6 slow cores), December 2026.

- `SPEC.md`: the scene, layer by layer, and the command line every stack had to follow.
- `m3-pro.csv`: every run. `fps` excludes startup, `wall_s` includes it. Encoder `none` means every frame was drawn and read back, then dropped (the browser reads back one pixel). `psnr_f137_db` compares frame 137 with the reference, grain off.
- `presets-m3-pro.txt`: x264 presets and VideoToolbox on two grainy 10-second videos, before and after a second compression to 4 Mbit/s. In the names, `k` is grain strength and `b` its size, so `k0` has no grain.
- `encode-only.sh video.mp4`: how fast your Mac encodes when nothing is drawn. Compare it with your renderer before changing engines.

The code of the seven ports is not here yet. The old Python renderer writes a larger file (37 Mbit/s against about 26), so its x264 row is a little unfair to it.
