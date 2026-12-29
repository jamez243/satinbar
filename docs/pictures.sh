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
draw bar bar scale=2
draw bar-music bar scale=2 open=pill-music
draw bar-light bar light scale=2
# Panels over the whole bar.
for open in start-beside home notes quick boxes mixer calendar search ask models clips start-folders weather local; do
  draw "scene-$open" bar "open=$open" scale=1.5 &
  [ "$(jobs -r | wc -l)" -lt 3 ] || wait -n
done
wait
# Single panels.
for view in home notes boxes boxes-house quick mixer calendar start-beside ask ask-shot modes local themes own model0 widget-ai switcher clips update pill-status pill-toast pill-music pill-code settings-bar settings-areas settings-advanced settings-quick settings-search settings-about settings-look; do
  draw "$view" "$view" scale=2 screen=2560x1440 &
  [ "$(jobs -r | wc -l)" -lt 3 ] || wait -n
done
wait
draw arrange settings-bar scale=2 screen=2560x1440 scroll=560
ls "$out"
