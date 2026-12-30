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
# The same bar in other looks. Each has its own few settings on top of those above.
styled() {
  "$exe" --render bar "$out\\look-$1.png" "wall=docs\\$2" "accent=$3" lived calm 12h "set=$settings" "set=$(tr -d '\r' < "docs/looks/$1.toml")" screen=1600x900 scale=2 "${@:4}" 2>&1 | sed "s/^/look-$1: /"
}
draw look-mine bar calm screen=1600x900 scale=2
styled islands 'looks\plum.jpg' '#e8708f'
styled light 'looks\pale.jpg' '#2f6f8f' light
styled colour 'looks\green.jpg' '#9ad1a8'
styled little 'images\satin.jpg' '#7389a7'
# The bar on live glass, from clear to solid.
for part in 0.0 0.3 0.6 1.0; do
  draw "opacity-$part" bar calm screen=1600x900 scale=2 "set=look.glass='live'" "set=look.tint=$part"
done
draw opacity-settings settings-look calm scale=1.75 screen=2560x1440 "set=look.glass='live'" "set=look.tint=0.1" "set=look.panels=0.8"
# What the pill can say.
for pill in ask music timer toast next code volume status agent call weather download stopwatch agents output; do
  draw "says-$pill" "pill-$pill" scale=2.5 screen=2560x1440 calm &
  [ "$(jobs -r | wc -l)" -lt 3 ] || wait -n
done
wait
draw says-music pill-music scale=2.5 screen=2560x1440
# Panels over the whole desktop.
for open in start-beside home quick-own mixer calendar search ask clips weather local widget-ai; do
  draw "scene-$open" bar desktop screen=2194x1234 "open=$open" scale=1.75 &
  draw "scene-$open-calm" bar calm desktop screen=2194x1234 "open=$open" scale=1.75 &
  wait
done
# Single panels.
for view in home notes quick-own mixer calendar ask clips local modes own widget-ai boxes settings-look settings-areas; do
  draw "$view" "$view" calm scale=2 screen=2560x1440 &
  [ "$(jobs -r | wc -l)" -lt 3 ] || wait -n
done
wait
for view in home pill-status pill-toast pill-music; do
  draw "$view-busy" "$view" scale=2 screen=2560x1440
done
draw arrange settings-bar calm scale=1.75 screen=2560x1440 scroll=660
draw settings-advanced settings-advanced calm scale=1.75 screen=2560x1440 "set=tools.file_manager='C:\Apps\Arke\arke.exe'"
ls "$out"
