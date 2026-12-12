from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "src-tauri" / "icons"
OUT.mkdir(parents=True, exist_ok=True)

SIZE = 1024
img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
draw = ImageDraw.Draw(img)

# rounded dark tile
radius = 230
draw.rounded_rectangle((26, 26, SIZE - 26, SIZE - 26), radius=radius, fill=(10, 14, 22, 255))

# gradient ring, approximated by many arcs
for i in range(18):
    inset = 42 + i * 2
    opacity = int(150 * (1 - i / 22))
    draw.rounded_rectangle(
        (inset, inset, SIZE - inset, SIZE - inset),
        radius=radius - i * 2,
        outline=(125, 211, 252, opacity),
        width=3,
    )

# diagonal gradient glow block
glow = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
gdraw = ImageDraw.Draw(glow)
for y in range(SIZE):
    t = y / SIZE
    r = int(125 + (192 - 125) * t)
    g = int(211 + (132 - 211) * t)
    b = int(252 + (252 - 252) * t)
    gdraw.line((0, y, SIZE, y), fill=(r, g, b, 255))
mask = Image.new("L", (SIZE, SIZE), 0)
mdraw = ImageDraw.Draw(mask)
mdraw.rounded_rectangle((92, 92, SIZE - 92, SIZE - 92), radius=radius - 60, fill=120)
img.alpha_composite(Image.composite(glow, Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0)), mask))

# P glyph
font_path = Path(r"C:\Windows\Fonts\segoeuib.ttf")
try:
    font = ImageFont.truetype(str(font_path), 600)
except OSError:
    font = ImageFont.truetype("arialbd.ttf", 600)

text = "P"
bbox = draw.textbbox((0, 0), text, font=font)
tw, th = bbox[2] - bbox[0], bbox[3] - bbox[1]
x = (SIZE - tw) / 2 - bbox[0]
y = (SIZE - th) / 2 - bbox[1] - 14
draw.text((x, y), text, font=font, fill=(245, 250, 255, 255))

# subtle bottom accent
draw.rounded_rectangle((360, 790, 664, 812), radius=11, fill=(147, 197, 253, 190))

img.save(OUT / "icon.png")
for size, name in [
    (32, "32x32.png"),
    (128, "128x128.png"),
    (256, "128x128@2x.png"),
    (512, "icon-512.png"),
    (1024, "icon-1024.png"),
]:
    resized = img.resize((size, size), Image.Resampling.LANCZOS)
    resized.save(OUT / name)
    if size == 256:
        resized.save(OUT / "Square150x150Logo.png")
        resized.save(OUT / "Square44x44Logo.png")

img.save(
    OUT / "icon.ico",
    sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)
print(f"icons written to {OUT}")