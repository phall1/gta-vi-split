#!/usr/bin/env bash
# Cuts the promo clips from simulator recordings (promo/raw/*.mp4: XCUITest
# screen recordings of the real app, or promo/record.sh) plus Rune-drawn captions/end cards (promo/cards, made by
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

# Clip 1: ONE TAP (~13 s). Cold launch with the coach's first text, one tap, the rest timer, the saved session.
seg o1 "$RAW/onetap.mp4" 9.0 11.9 1 cap-hook-tap
seg o2 "$RAW/onetap.mp4" 11.9 15.4 1 cap-rest
still o3 "$ROOT/docs/screenshots/04-logged.png" 2.6 cap-coach
still o4 "$CARDS/end-phone.png" 2.2
finish 01-one-tap

# Clip 2: THE PHONE (~13 s). Home grid, Health sheet, back to the gym, a logged set.
seg h1 "$RAW/health.mp4" 13.4 15.0
seg h2 "$RAW/health.mp4" 1.6 4.8 2 cap-health
seg h3 "$RAW/health.mp4" 15.0 19.0
still h4 "$ROOT/docs/screenshots/04-logged.png" 2.0
still h5 "$CARDS/end-phone.png" 2.2
finish 02-the-phone

# Clip 3: 23 STATES (~11 s). Every snapshot state flashed, then the grid, then the real app.
SNAPS="$ROOT/target/scene-snapshots"
i=0
for png in "$SNAPS"/*.png; do i=$((i+1)); still "s$i" "$png" 0.13; done
ffmpeg -loglevel error -y -pattern_type glob -i "$SNAPS/*.png" -filter_complex \
  "scale=144:313,tile=5x5:padding=0:color=0x0f1115,scale=$W:$H:force_original_aspect_ratio=decrease,pad=$W:$H:(ow-iw)/2:(oh-ih)/2:color=0x0f1115" \
  -frames:v 1 "$TMP/grid.png"
still grid "$TMP/grid.png" 3.0 cap-states
seg live "$RAW/onetap.mp4" 11.9 14.5 1 cap-native
still card "$CARDS/end-rune.png" 2.4
finish 03-23-states
