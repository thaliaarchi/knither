import argparse
from pathlib import Path

from PIL import Image, ImageOps


def prepare(img: Image.Image, width: int | None, aspect: float, stretch: bool) -> Image.Image:
    img = img.convert("L")
    width = width or img.width
    rows = max(1, round(width * img.height / img.width * aspect))
    if (width, rows) != img.size:
        img = img.resize((width, rows), Image.Resampling.LANCZOS)
    if stretch:
        img = ImageOps.autocontrast(img)
    return img


def dither(img: Image.Image, levels: int) -> Image.Image:
    greys = [round(i * 255 / (levels - 1)) for i in range(levels)]
    palette = Image.new("P", (1, 1))
    palette.putpalette([g for g in greys for _ in range(3)])
    return img.convert("RGB").quantize(palette=palette, dither=Image.Dither.FLOYDSTEINBERG)


def write_indices(img: Image.Image, path: str) -> None:
    data = img.tobytes()
    w = img.width
    rows = (" ".join(map(str, data[y * w : (y + 1) * w])) for y in range(img.height))
    Path(path).write_text("\n".join(rows) + "\n")


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("input")
    p.add_argument("output")
    p.add_argument("-n", "--levels", type=int, default=2)
    p.add_argument("-w", "--width", type=int)
    p.add_argument("-a", "--aspect", type=float, default=1.0)
    args = p.parse_args()

    if args.levels < 2:
        p.error("--levels must be at least 2")
    if args.levels > 256:
        p.error("--levels must be at most 256")
    if args.width is not None and (args.width < 2 or args.width % 2):
        p.error("--width must be even and at least 2")
    if args.aspect <= 0:
        p.error("--aspect must be positive")

    img = prepare(Image.open(args.input), args.width, args.aspect, not args.no_stretch)
    out = dither(img, args.levels)

    if Path(args.output).suffix.lower() == ".txt":
        write_indices(out, args.output)
    else:
        out.convert("L").save(args.output)


if __name__ == "__main__":
    main()
