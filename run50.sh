#!/bin/sh -e

uv run python src/dither.py images/delicate-arch-3768200_1280-2796926974.jpg images/delicate-arch-w50.txt --palette arch --width 50
cargo run --quiet -- images/delicate-arch-w50.txt > images/delicate-arch-w50.k
echo 'Wrote images/delicate-arch-w50.k'
