"""Puts what pictures.sh drew into the pictures of the README: python docs/pictures.py folder"""
import sys
from pathlib import Path
from PIL import Image, ImageDraw

drawn, images = Path(sys.argv[1]), Path(__file__).parent / "images"


def load(name):
    return Image.open(drawn / f"{name}.png").convert("RGB")


def save(picture, name, width):
    if picture.width > width:
        picture = picture.resize((width, round(picture.height * width / picture.width)), Image.LANCZOS)
    picture.save(images / f"{name}.webp", quality=90, method=6)


# Start and quick settings in one scene. Both are drawn over the same desktop, so they fit.
start, quick = load("scene-start-beside-calm"), load("scene-quick-own-calm")
scale, cut = start.width / 2194, 1500
desktop = start.copy()
left = round(cut * scale)
desktop.paste(quick.crop((left, 0, quick.width, quick.height)), (left, 0))
save(desktop.crop((0, round(170 * scale), desktop.width, desktop.height)), "desktop", 2400)

# The same bar in five looks, one below the other.
looks = [load(f"look-{name}") for name in ("mine", "islands", "light", "colour", "little")]
row, gap = round(88 * looks[0].width / 1600), round(14 * looks[0].width / 1600)
sheet = Image.new("RGBA", (looks[0].width, (row + gap) * len(looks) - gap))
for i, look in enumerate(looks):
    sheet.paste(look.crop((0, look.height - row, look.width, look.height)), (0, i * (row + gap)))
save(sheet, "looks", 2400)

# Everything the pill says, over the wallpaper. The pictures have it 40 units from their edges.
pills = [["ask", "music"], ["timer", "volume"], ["toast"], ["next", "code"], ["agent", "status"], ["output", "call"], ["stopwatch", "weather"]]
unit = 2.5
size = round(900 * unit), round((len(pills) * 62 + 26) * unit)
gallery = Image.open(images / "satin.jpg").convert("RGB").resize((size[0], round(size[0] * 9 / 16)), Image.LANCZOS)
gallery = gallery.crop((0, 0, *size)) if gallery.height >= size[1] else gallery.resize(size, Image.LANCZOS)
for y, names in enumerate(pills):
    cut = []
    for name in names:
        picture = load(f"says-{name}")
        edge = round(40 * unit)
        picture = picture.crop((edge, edge, picture.width - edge, picture.height - edge))
        mask = Image.new("L", (picture.width * 4, picture.height * 4))
        ImageDraw.Draw(mask).rounded_rectangle((0, 0, mask.width - 1, mask.height - 1), mask.height // 2, 255)
        cut.append((picture, mask.resize(picture.size, Image.LANCZOS)))
    between = round(20 * unit)
    x = (size[0] - sum(p.width for p, _ in cut) - between * (len(cut) - 1)) // 2
    for picture, mask in cut:
        gallery.paste(picture, (x, round((26 + y * 62 + 18) * unit) - picture.height // 2), mask)
        x += picture.width + between
save(gallery, "pill", 1800)

for name, width in {
    "arrange": 1640, "scene-start-beside-calm:start": 1520, "home-busy:home": 1000, "quick-own:quick": 800, "mixer": 800, "calendar": 800,
    "clips": 1520, "widget-ai:limits": 1000, "local": 1000, "opacity-settings:appearance": 1640,
}.items():
    source, _, target = name.partition(":")
    picture = load(source)
    if target == "start":
        picture = picture.crop((round(440 * scale), round(452 * scale), round(1260 * scale), picture.height))
    save(picture, target or source, width)
