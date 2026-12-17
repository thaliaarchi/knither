import argparse
from math import ceil

from PIL import Image, ImageDraw, ImageFont

from dither import COLORS

PAD = 16


def main() -> None:
    p = argparse.ArgumentParser(description="Draw the yarn colors as labeled swatches.")
    p.add_argument("output", nargs="?", default="images/palette.png")
    p.add_argument("-c", "--colors", nargs="+", choices=COLORS, default=[n for n in COLORS if not n.endswith(" old")])
    p.add_argument("-s", "--size", type=int, default=120, help="swatch side in pixels")
    p.add_argument("--cols", type=int, default=5, help="swatches per row")
    args = p.parse_args()

    if args.size < 1 or args.cols < 1:
        p.error("--size and --cols must be at least 1")

    colors = list(dict.fromkeys(args.colors))
    font_size = max(10, args.size // 8)
    font = ImageFont.load_default(size=font_size)
    label = 2 * (font_size + 4)

    cols = min(args.cols, len(colors))
    rows = ceil(len(colors) / cols)
    cell_w, cell_h = args.size + PAD, args.size + label + PAD
    sheet = Image.new("RGB", (PAD + cols * cell_w, PAD + rows * cell_h), "white")
    d = ImageDraw.Draw(sheet)

    for i, name in enumerate(colors):
        r, c = divmod(i, cols)
        x, y = PAD + c * cell_w, PAD + r * cell_h
        hex_color = COLORS[name]
        d.rectangle([x, y, x + args.size, y + args.size], fill=hex_color, outline="black")
        d.text((x, y + args.size + 4), name, fill="black", font=font)
        d.text((x, y + args.size + 4 + font_size + 4), hex_color, fill="gray", font=font)

    sheet.save(args.output)
    print(f"wrote {args.output}")


if __name__ == "__main__":
    main()
