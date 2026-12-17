#!/bin/sh -e

uv run python src/dither.py images/delicate-arch-3768200_1280-2796926974.jpg images/delicate-arch-w48.txt --palette arch --width 48
cargo run --quiet -- images/delicate-arch-w48.txt > images/delicate-arch-w48.k
echo 'Wrote images/delicate-arch-w48.k'
