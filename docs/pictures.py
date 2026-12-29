"""Puts what pictures.sh drew into the pictures of the README: python docs/pictures.py folder"""
import sys
from pathlib import Path
from PIL import Image

drawn, images = Path(sys.argv[1]), Path(__file__).parent / "images"


def load(name):
    return Image.open(drawn / f"{name}.png").convert("RGB")


def save(picture, name, width):
    if picture.width > width:
        picture = picture.resize((width, round(picture.height * width / picture.width)), Image.LANCZOS)
    picture.save(images / f"{name}.webp", quality=90, method=6)


# Start and quick settings in one scene. Both are drawn over the same desktop, so they fit.
start, quick = load("scene-start-beside-calm"), load("scene-quick-own-calm")
scale, cut = start.width / 1920, 1180
desktop = start.copy()
left = round(cut * scale)
desktop.paste(quick.crop((left, 0, quick.width, quick.height)), (left, 0))
save(desktop.crop((0, round(170 * scale), desktop.width, desktop.height)), "desktop", 2400)

# The bar in two halves, one above the other, so that it can be read on a page.
bar = load("bar-music")
unit = bar.width / 1920
strip = bar.crop((0, bar.height - round(66 * unit), bar.width, bar.height))
half, gap = round(952 * unit), round(14 * unit)
halves = Image.new("RGBA", (half, strip.height * 2 + gap))
halves.paste(strip.crop((round(16 * unit), 0, round(16 * unit) + half, strip.height)), (0, 0))
halves.paste(strip.crop((strip.width - half, 0, strip.width, strip.height)), (0, strip.height + gap))
save(halves, "bar", 1920)

for name, width in {
    "arrange": 1640, "scene-start-beside-calm:start": 1520, "home-busy:home": 1000, "quick-own:quick": 800, "mixer": 800, "calendar": 800,
    "clips": 1520, "widget-ai:limits": 1000, "local": 1000, "pill-music-busy:pill-music": 1000, "pill-toast-busy:pill-toast": 1000, "pill-status-busy:pill-status": 1000,
}.items():
    source, _, target = name.partition(":")
    picture = load(source)
    if target == "start":
        picture = picture.crop((round(280 * scale), round(280 * scale), round(1140 * scale), picture.height))
    save(picture, target or source, width)
