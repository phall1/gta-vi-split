#!/usr/bin/env bash
# Cuts the promo clips from simulator recordings (promo/raw/*.mov, made by
# promo/record.sh) plus Rune-drawn captions/end cards (promo/cards, made by
# `cargo run -p split-app --example art -- cards promo/cards`) and the
# headless scene renders (target/scene-snapshots, made by the snapshot test).
# Output: promo/clips/*.mp4, 9:16, 720x1566, H.264, no audio.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
RAW="$ROOT/promo/raw"; CARDS="$ROOT/promo/cards"; OUT="$ROOT/promo/clips"
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
mkdir -p "$OUT"
W=720; H=1566; FPS=30
ENC=(-c:v libx264 -preset medium -crf 22 -pix_fmt yuv420p -r $FPS -an)

# seg NAME SRC START END [SPEED] [CAPTION]
seg() {
  local name=$1 src=$2 start=$3 end=$4 speed=${5:-1} cap=${6:-}
  local vf="trim=start=$start:end=$end,setpts=(PTS-STARTPTS)/$speed,scale=$W:$H,fps=$FPS"
  if [ -n "$cap" ]; then
    ffmpeg -loglevel error -y -i "$src" -i "$CARDS/$cap.png" -filter_complex \
      "[0:v]$vf[v];[1:v]scale=$W:-1[c];[v][c]overlay=0:H*0.70[o]" -map "[o]" "${ENC[@]}" "$TMP/$name.mp4"
  else
    ffmpeg -loglevel error -y -i "$src" -vf "$vf" "${ENC[@]}" "$TMP/$name.mp4"
  fi
  echo "file '$TMP/$name.mp4'" >> "$TMP/list.txt"
}

# still NAME PNG SECONDS [CAPTION]
still() {
  local name=$1 png=$2 secs=$3 cap=${4:-}
  if [ -n "$cap" ]; then
    ffmpeg -loglevel error -y -loop 1 -t "$secs" -i "$png" -i "$CARDS/$cap.png" -filter_complex \
      "[0:v]scale=$W:$H,fps=$FPS[v];[1:v]scale=$W:-1[c];[v][c]overlay=0:H*0.70[o]" -map "[o]" "${ENC[@]}" "$TMP/$name.mp4"
  else
    ffmpeg -loglevel error -y -loop 1 -t "$secs" -i "$png" -vf "scale=$W:$H,fps=$FPS" "${ENC[@]}" "$TMP/$name.mp4"
  fi
  echo "file '$TMP/$name.mp4'" >> "$TMP/list.txt"
}

finish() {
  ffmpeg -loglevel error -y -f concat -safe 0 -i "$TMP/list.txt" "${ENC[@]}" -movflags +faststart "$OUT/$1.mp4"
  rm -f "$TMP/list.txt"
  echo "$OUT/$1.mp4 $(ffprobe -v error -show_entries format=duration -of csv=p=0 "$OUT/$1.mp4")s"
}

# Clip 1: WASTED (~14 s). Cold open mid-mission, bail, WASTED, card.
seg w1 "$RAW/wasted.mov" 26.0 28.4 1 cap-hook-wasted
seg w2 "$RAW/wasted.mov" 32.0 33.6
seg w3 "$RAW/wasted.mov" 35.2 37.0
seg w4 "$RAW/wasted.mov" 39.0 41.4 1 cap-bail
seg w5 "$RAW/wasted.mov" 43.0 46.6
still w6 "$CARDS/end-gains.png" 2.2
finish 01-wasted

# Clip 2: MISSION PASSED (~19 s). Wanted level, Health sheet, sets, PASSED.
seg p1 "$RAW/passed.mov" 12.0 14.2 1 cap-hook-passed
seg p2 "$RAW/passed.mov" 15.4 20.9 2 cap-health
seg p3 "$RAW/passed.mov" 21.0 22.4
seg p4 "$RAW/passed.mov" 24.8 28.4 2
seg p5 "$RAW/passed.mov" 33.2 34.8
seg p6 "$RAW/passed.mov" 35.8 49.6 4
seg p7 "$RAW/passed.mov" 50.0 54.6 1 cap-passed
seg p8 "$RAW/passed.mov" 58.4 60.6
still p9 "$CARDS/end-gains.png" 2.4
finish 02-mission-passed

# Clip 3: 23 STATES (~10 s). Every snapshot state flashed, then the grid, then the real app.
SNAPS="$ROOT/target/scene-snapshots"
i=0
for png in "$SNAPS"/*.png; do i=$((i+1)); still "s$i" "$png" 0.13; done
ffmpeg -loglevel error -y -pattern_type glob -i "$SNAPS/*.png" -filter_complex \
  "scale=144:313,tile=5x5:padding=0:color=0x05030a,scale=$W:$H:force_original_aspect_ratio=decrease,pad=$W:$H:(ow-iw)/2:(oh-ih)/2:color=0x05030a" \
  -frames:v 1 "$TMP/grid.png"
still grid "$TMP/grid.png" 3.0 cap-states
seg live "$RAW/passed.mov" 50.0 52.6 1 cap-native
still card "$CARDS/end-rune.png" 2.4
finish 03-23-states
