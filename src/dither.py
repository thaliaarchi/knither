import argparse
from pathlib import Path

from PIL import Image, ImageOps

RGB = tuple[int, int, int]

COLORS = {
    "new": {
        "green": "#84c559",
        "dark green": "#006358",
        "salmon": "#e05940",
        "purple": "#6d1e7c",
        "lavender": "#c996ba",
        "light blue": "#b4eff4",
        "navy": "#252737",
        "red": "#c90000",
        "white": "#f7e1c0",
        "black": "#1e190c",
    },
    "old": {
        "green": "#80a96d",
        "dark green": "#315559",
        "salmon": "#c7675c",
        "purple": "#2b1d59",
        "lavender": "#baace5",
        "light blue": "#afd5fb",
        "navy": "#090c1b",
        "red": "#52120c",
        "white": "#ffffff",
        "black": "#010101",
    },
}


def rgb(hex_color: str) -> RGB:
    red, green, blue = bytes.fromhex(hex_color.removeprefix("#"))
    return red, green, blue


def prepare(img: Image.Image, width: int | None, aspect: float, stretch: bool) -> Image.Image:
    img = img.convert("RGB")
    width = width or img.width
    rows = max(1, round(width * img.height / img.width * aspect))
    if (width, rows) != img.size:
        img = img.resize((width, rows), Image.Resampling.LANCZOS)
    if stretch:
        img = ImageOps.autocontrast(img)
    return img


def dither(img: Image.Image, colors: list[tuple[int, int, int]]) -> Image.Image:
    palette = Image.new("P", (1, 1))
    palette.putpalette([c for rgb in colors for c in rgb])
    return img.quantize(palette=palette, dither=Image.Dither.FLOYDSTEINBERG)


def write_image(img: Image.Image, colors: list[RGB], palette: dict[str, str], path: str) -> None:
    """Write one `"#" <hex6> <name>` line per palette color, a blank line, `<w> <h>`, then index rows."""
    names = {rgb(hex_color): name for name, hex_color in palette.items()}
    w = img.width
    data = img.tobytes()
    lines = [f"#{bytes(rgb).hex()} {names.get(rgb, f'color{i}')}" for i, rgb in enumerate(colors)]
    lines += ["", f"{w} {img.height}"]
    lines += [" ".join(map(str, data[y * w : (y + 1) * w])) for y in range(img.height)]
    Path(path).write_text("\n".join(lines) + "\n")


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("input")
    p.add_argument("output", nargs="?")
    p.add_argument("-p", "--palette", choices=COLORS, required=True)
    p.add_argument("-c", "--colors", required=True, help="comma-separated color names")
    p.add_argument("-w", "--width", type=int)
    p.add_argument("-a", "--aspect", type=float, default=1.0)
    p.add_argument("--no-stretch", action="store_true")
    p.add_argument("--png", action="store_true", help="also write the dithered image as a PNG")
    args = p.parse_args()

    if args.width is not None and (args.width < 2 or args.width % 2):
        p.error("--width must be even and at least 2")
    if args.aspect <= 0:
        p.error("--aspect must be positive")
    color_map = COLORS[args.palette]
    try:
        palette = [rgb(color_map[name.strip()]) for name in args.colors.split(",")]
    except KeyError as error:
        p.error(f"unknown color: {error.args[0]}")

    output = args.output or str(Path(args.input).with_suffix(".ppm"))
    if Path(output).resolve() == Path(args.input).resolve():
        p.error("output would overwrite input; pass an output path")
    img = prepare(Image.open(args.input), args.width, args.aspect, not args.no_stretch)
    out = dither(img, palette)

    if Path(output).suffix.lower() == ".txt":
        write_image(out, palette, color_map, output)
    else:
        out.convert("RGB").save(output)
    if args.png and Path(output).suffix.lower() != ".png":
        out.convert("RGB").save(Path(output).with_suffix(".png"))


if __name__ == "__main__":
    main()
