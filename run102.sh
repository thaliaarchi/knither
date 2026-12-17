#!/bin/sh -e

echo 'Processing delicate-arch-w102'
uv run python src/dither.py images/delicate-arch-3768200_1280-2796926974.jpg images/delicate-arch-w102.txt --palette arch --width 102
cargo run --quiet -- images/delicate-arch-w102.txt > images/delicate-arch-w102.k
[ -d ../knitout-backend-swg ] && node ../knitout-backend-swg/knitout-to-dat.js images/delicate-arch-w102.k images/delicate-arch-w102.dat
