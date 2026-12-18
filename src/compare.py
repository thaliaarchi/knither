import argparse
from itertools import combinations
from math import ceil, comb, sqrt
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

from dither import COLORS, dither, prepare, rgb

PAD = 8
FONT_SIZE = 12
LINE = FONT_SIZE + 4
SWATCH = 10


def tile(img: Image.Image, names: tuple[str, ...], palette: dict[str, str], scale: int, font) -> Image.Image:
    out = dither(img, [rgb(palette[n]) for n in names]).convert("RGB")
    out = out.resize((out.width * scale, out.height * scale), Image.Resampling.NEAREST)
    t = Image.new("RGB", (out.width, out.height + PAD + LINE * len(names)), "white")
    t.paste(out)
    d = ImageDraw.Draw(t)
    for i, name in enumerate(names):
        y = out.height + PAD + i * LINE
        d.rectangle([0, y, SWATCH, y + SWATCH], fill=palette[name], outline="black")
        d.text((SWATCH + 4, y - 1), name, fill="black", font=font)
    return t


def main() -> None:
    p = argparse.ArgumentParser(description="Dither an image with every combination of yarn colors.")
    p.add_argument("input")
    p.add_argument("output", nargs="?")
    p.add_argument("-p", "--palette", choices=COLORS, required=True)
    p.add_argument("-k", type=int, default=4, help="colors per combination")
    p.add_argument("-w", "--width", type=int, default=100)
    p.add_argument("-a", "--aspect", type=float, default=1.0)
    p.add_argument("-s", "--scale", type=int, default=2, help="pixel upscale for viewing")
    p.add_argument("--cols", type=int, help="tiles per row")
    p.add_argument("--include-colors", default="", help="comma-separated colors included in every combination")
    p.add_argument("--exclude-colors", default="", help="comma-separated colors excluded from every combination")
    p.add_argument("--no-stretch", action="store_true")
    args = p.parse_args()

    palette = COLORS[args.palette]
    forced = list(dict.fromkeys(name.strip() for name in args.include_colors.split(",") if name.strip()))
    excluded = list(dict.fromkeys(name.strip() for name in args.exclude_colors.split(",") if name.strip()))
    if unknown := [name for name in forced if name not in palette]:
        p.error(f"unknown forced color: {unknown[0]}")
    if unknown := [name for name in excluded if name not in palette]:
        p.error(f"unknown excluded color: {unknown[0]}")
    if overlap := set(forced) & set(excluded):
        p.error(f"color cannot be both forced and excluded: {overlap.pop()}")
    colors = [name for name in palette if name not in excluded]
    if not 1 <= args.k <= len(colors):
        p.error(f"-k must be between 1 and the number of available colors ({len(colors)})")
    if len(forced) > args.k:
        p.error("--include-colors cannot contain more colors than -k")
    if args.width < 1 or args.scale < 1 or args.aspect <= 0:
        p.error("--width and --scale must be at least 1, --aspect positive")

    output = args.output or str(Path(args.input).with_name(Path(args.input).stem + "-combos.png"))
    img = prepare(Image.open(args.input), args.width, args.aspect, not args.no_stretch)
    font = ImageFont.load_default(size=FONT_SIZE)

    other_colors = [name for name in colors if name not in forced]
    n = comb(len(other_colors), args.k - len(forced))
    print(f"{n} combinations")
    tiles = [
        tile(img, (*forced, *names), palette, args.scale, font)
        for names in combinations(other_colors, args.k - len(forced))
    ]

    cols = args.cols or ceil(sqrt(n))
    rows = ceil(n / cols)
    tw, th = tiles[0].size
    sheet = Image.new("RGB", (PAD + cols * (tw + PAD), PAD + rows * (th + PAD)), "white")
    for i, t in enumerate(tiles):
        r, c = divmod(i, cols)
        sheet.paste(t, (PAD + c * (tw + PAD), PAD + r * (th + PAD)))
    sheet.save(output)
    print(f"wrote {output}")


if __name__ == "__main__":
    main()
