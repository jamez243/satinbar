#!/usr/bin/env bash
# Draws the pictures for the README on Windows, with made-up people, files and events: `docs/pictures.sh smooth.exe out`.
# What the bar looks like is in pictures.toml. The workflow `pictures` runs this, and keeps what came out next to its run.
set -u
exe=$1 out=$2
mkdir -p "$out"
settings=$(tr -d '\r' < docs/pictures.toml)
look=("wall=docs\\images\\satin.jpg" "accent=#7389a7" lived 12h "set=$settings")
# A name for the picture, the view, and what else it needs.
draw() {
  local name=$1
  shift
  "$exe" --render "$1" "$out\\$name.png" "${look[@]}" "${@:2}" 2>&1 | sed "s/^/$name: /"
  [ -f "$out/$name.png" ] || echo "::warning::no picture: $name"
}
draw bar bar calm screen=2194x1234 scale=1.75
draw bar-light bar calm light screen=2194x1234 scale=1.75
draw bar-music bar screen=2194x1234 scale=1.75
# Panels over the whole desktop.
for open in start-beside home quick-own mixer calendar search ask clips weather local widget-ai; do
  draw "scene-$open" bar desktop screen=2194x1234 "open=$open" scale=1.75 &
  draw "scene-$open-calm" bar calm desktop screen=2194x1234 "open=$open" scale=1.75 &
  wait
done
# Single panels.
for view in home notes quick-own mixer calendar ask clips local modes own widget-ai boxes settings-look settings-advanced; do
  draw "$view" "$view" calm scale=2 screen=2560x1440 &
  [ "$(jobs -r | wc -l)" -lt 3 ] || wait -n
done
wait
for view in home pill-status pill-toast pill-music; do
  draw "$view-busy" "$view" scale=2 screen=2560x1440
done
draw arrange settings-bar calm screen=2194x1234 scale=1.75 screen=2560x1440 scroll=560
ls "$out"
