#!/usr/bin/env bash
# How fast can this Mac encode when nothing is drawn? ./encode-only.sh video.mp4   (needs ffmpeg and about 1 GB free)
# Decodes 300 frames to raw NV12 first, then times each encoder three times and keeps the best run.
set -euo pipefail
[ $# -eq 1 ] || { echo "usage: $0 video.mp4" >&2; exit 2; }
work=$(mktemp -d "${TMPDIR:-/tmp}/encode-only.XXXXXX")
trap 'rm -rf "$work"' EXIT
ffmpeg -v error -i "$1" -frames:v 300 -vf "scale=1080:1920,format=nv12" -f rawvideo "$work/frames.nv12"
frames=$(( $(stat -f %z "$work/frames.nv12") / (1080 * 1920 * 3 / 2) ))
now() { perl -MTime::HiRes=time -e 'printf "%.3f", time'; }
run() {
    local name=$1 best="" from to took; shift
    for _ in 1 2 3; do
        from=$(now)
        ffmpeg -v error -y -f rawvideo -pix_fmt nv12 -s 1080x1920 -r 30 -i "$work/frames.nv12" "$@" "$work/out.mp4"
        to=$(now); took=$(echo "$to - $from" | bc)
        if [ -z "$best" ] || [ "$(echo "$took < $best" | bc)" = 1 ]; then best=$took; fi
    done
    printf '%-16s %6.1f fps\n' "$name" "$(echo "scale=3; $frames / $best" | bc)"
}
for p in fast faster veryfast; do
    run "x264 $p" -c:v libx264 -pix_fmt yuv420p -preset "$p" -crf 16 -maxrate 25M -bufsize 50M
done
run VideoToolbox -c:v h264_videotoolbox -b:v 25M
