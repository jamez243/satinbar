#!/usr/bin/env bash
# Draws the pictures for the README on Windows, with made-up people, files and events: `docs/pictures.sh satinbar.exe out`.
# The workflow `pictures` runs it, and puts what came out next to its run.
set -u
exe=$1 out=$2
mkdir -p "$out"
wall="wall=docs\\images\\satin.jpg"
look="accent=#e8708f"
# The bar as in Windows: apps on the left, the pill in the middle, the rest on the right.
bar='set=bar.left=["apps"]'
right='set=bar.right=["memory","cpu","ai","status"]'
order='set=bar.order=["apps","pill","memory","cpu","ai","status"]'
draw() {
  local name=$1
  shift
  "$exe" --render "$1" "$out\\$name.png" "$wall" "$look" set=home.focus_minutes=30 "${@:2}" 2>&1 | sed "s/^/$name: /"
  [ -f "$out/$name.png" ] || echo "::warning::no picture: $name"
}
# Panels over the whole bar, to be put into one scene.
for open in start-beside home quick boxes mixer calendar search ask models notes clips start-folders; do
  draw "scene-$open" bar "$bar" "$right" "$order" "open=$open" scale=1.5 &
  draw "scene-$open-light" bar light "$bar" "$right" "$order" "open=$open" scale=1.5 &
  wait
done
draw bar bar "$bar" "$right" "$order" scale=2
draw bar-middle bar scale=2
# Single panels.
for view in home boxes boxes-house quick mixer calendar start start-beside start-folders search ask ask-shot notes modes local themes own model0 widget-ai switcher clips update pill-status pill-toast pill-music pill-code island-model settings-bar settings-areas settings-advanced settings-quick settings-search settings-about settings-look; do
  draw "$view" "$view" scale=2 screen=2560x1440
done
draw arrange settings-bar scale=2 screen=2560x1440 scroll=700 "$bar" "$right" "$order"
ls -la "$out"
