#!/bin/sh -e

for image_width in \
    delicate-arch.jpg:'red old,salmon old,dark green old,light blue old':48 \
    delicate-arch.jpg:'red old,salmon old,dark green old,light blue old':102 \
    delicate-arch.jpg:'red old,salmon old,dark green old,light blue old':320
do
    filename="${image_width%%:*}"
    palette="${image_width#*:}"
    palette="${palette%:*}"
    width="${image_width##*:}"
    output="${filename%.*}-w${width}"

    echo "Processing $output"
    uv run python src/dither.py "images/$filename" "images/$output.txt" --palette "$palette" --width "$width" --png
    cargo run --quiet -- "images/$output.txt" > "images/$output.k"
    [ -d ../knitout-backend-swg ] && node ../knitout-backend-swg/knitout-to-dat.js "images/$output.k" "images/$output.dat"
done
