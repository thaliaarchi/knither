# Knither

An image processing pipeline for 2D swatches with dithering on an SWGN2
industrial knitting machine.

1. `src/dither.py`: image → dithered text image (`docs/image_format.md`)
2. `backend`: text image → Knitout (`.k`)
3. `knitout-to-dat.js` (optional): Knitout → `.dat`

## Tested on

- macOS 26.5 (Apple Silicon) and Ubuntu 26.04
- Rust 1.99
- Python 3.14 via `uv` 0.13
- Node.js 26

## Downloads

- Rust 1.85 or newer
- uv (fetches Python 3.14 and Pillow on first run)
- Optional: Node.js and knitout-backend-swg

## Running

```sh
./run.sh
```

Outputs go to `images/`. If `knitout-backend-swg` is cloned at
`../knitout-backend-swg`, `run.sh` also writes `.dat` files.

By hand (`--width` must be even):

```sh
uv run python src/dither.py images/delicate-arch.jpg out.txt \
    --palette 'red old,salmon old,dark green old,light blue old' \
    --width 48 --png
cargo run --quiet -- out.txt > out.k
node ../knitout-backend-swg/knitout-to-dat.js out.k out.dat  # optional
```

Tests:

```sh
cargo test
```
