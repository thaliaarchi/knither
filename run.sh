#!/bin/sh -e

echo 'Processing delicate-arch-w320'
uv run python src/dither.py images/delicate-arch-3768200_1280-2796926974.jpg images/delicate-arch-w320.txt --palette arch --width 320
cargo run --quiet -- images/delicate-arch-w320.txt > images/delicate-arch-w320.k
[ -d ../knitout-backend-swg ] && node ../knitout-backend-swg/knitout-to-dat.js images/delicate-arch-w320.k images/delicate-arch-w320.dat
