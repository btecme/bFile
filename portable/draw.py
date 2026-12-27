"""Regenerate b-tec's portable icons (Python 3.11+, Pillow 10.2). No build-time dependency."""
from pathlib import Path
from xml.etree import ElementTree
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent
# Shared with the preview and status bar; outline from b-tec's site icon.
BOLT = OUT.parent / "crates/rf-ui/assets/btec-bolt.svg"
POINTS = [tuple(map(int, p.split(","))) for p in ElementTree.parse(BOLT).getroot()[0].get("points").split()]
BLUE, CYAN, YELLOW = "#0000A8", "#55FFFF", "#FFFF55"
SIZES = (16, 24, 32, 48, 64, 256)
LETTERS = ('<g fill="none" stroke="#f2f0ec" stroke-width="10"><path d="M122 12V79M122 60a19 19 0 1 1 38 0a19 19 0 1 1-38 0 '
           'M182 84V19H221M182 49H215M240 36V84M240 15V25M265 12V84M335 59H288a23 23 0 1 1 47 0M288 59Q292 92 333 75"/></g>')


def draw(look, px):
    """Paint each size independently and emit the corresponding SVG geometry."""
    small = px <= 32
    n = px * (4 if px > 200 else 16)
    k = n / 1024
    image = Image.new("RGBA", (n, n))
    pen = ImageDraw.Draw(image)
    pen.rounded_rectangle((0, 0, n-1, n-1), 215*k, fill=BLUE)
    svg = [f'<rect width="1024" height="1024" rx="215" fill="{BLUE}"/>']

    def rect(x, y, right, bottom, stroke=0):
        box = tuple(v*k for v in (x, y, right, bottom))
        if stroke:
            pen.rectangle(box, outline=CYAN, width=round(stroke*k))
            style = f'fill="none" stroke="{CYAN}" stroke-width="{stroke}"'
        else:
            pen.rectangle(box, fill=CYAN)
            style = f'fill="{CYAN}"'
        svg.append(f'<rect x="{x+stroke//2}" y="{y+stroke//2}" width="{right-x-stroke}" height="{bottom-y-stroke}" {style}/>')

    if look:
        # A cyan lens with a yellow handle, still distinct at 16px.
        line = 118 if small else 92
        pen.line((604*k, 604*k, 841*k, 841*k), fill=YELLOW, width=round(136*k))
        pen.ellipse((126*k, 126*k, 738*k, 738*k), fill=BLUE, outline=CYAN, width=round(line*k))
        svg.append(f'<path d="M604 604L841 841" stroke="{YELLOW}" stroke-width="136"/>')
        svg.append(f'<circle cx="432" cy="432" r="{306-line//2}" fill="{BLUE}" stroke="{CYAN}" stroke-width="{line}"/>')
    else:
        if small:
            rect(120, 176, 904, 848, 76)
        else:
            rect(112, 166, 912, 858, 22)
            rect(150, 204, 874, 820, 22)
            for x, y, end in [(196, 330, 384), (196, 430, 330), (694, 550, 828), (640, 650, 828)]:
                rect(x, y, end, y+44)
        scale, stroke = (960/385, 96) if small else (860/385, 44)
        points = [(512+(x-265.5)*scale, 512+(y-256.5)*scale) for x, y in POINTS]
        p = [(x*k, y*k) for x, y in points]
        pen.line(p+p[:2], fill=BLUE, width=round(stroke*k), joint="curve")
        pen.polygon(p, fill=YELLOW)
        coords = " ".join(f"{x:.5f},{y:.5f}" for x, y in points)
        svg.append(f'<polygon points="{coords}" fill="{BLUE}" stroke="{BLUE}" stroke-width="{stroke}" stroke-linejoin="round"/>')
        svg.append(f'<polygon points="{coords}" fill="{YELLOW}"/>')
    return image.resize((px, px), Image.LANCZOS), "".join(svg)


def save_svg(name, body, size="1024 1024"):
    (OUT / name).write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size}">{body}</svg>\n',
                            encoding="utf8", newline="\n")


if __name__ == "__main__":
    for name in ("bfile", "look"):
        frames = {px: draw(name == "look", px) for px in SIZES}
        raster, master = frames[256]
        raster.save(OUT / f"{name}.png")
        save_svg(f"{name}.svg", master)
        save_svg(f"{name}-small.svg", frames[32][1])
        path = OUT / f"{name}.ico"
        raster.save(path, sizes=[(s, s) for s in SIZES], append_images=[frames[s][0] for s in SIZES[:-1]])
        with Image.open(path) as ico:
            assert ico.ico.sizes() == {(s, s) for s in SIZES}
            for s in SIZES:
                assert ico.ico.getimage((s, s)).tobytes() == frames[s][0].tobytes()
        if name == "bfile":
            save_svg("wordmark.svg", f'<g transform="scale(0.09765625)">{master}</g>' + LETTERS, "354 100")
            # Static substitutions for dormant upstream resources; no startup splash.
            tile = raster.resize((128, 128), Image.LANCZOS)
            tile.save(OUT / "splash.webp", lossless=True)
            tile.save(OUT / "splash.gif")
