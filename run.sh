#!/usr/bin/env bash
set -eEuo pipefail

IMAGES=(
    delicate-arch.jpg:old:'red,salmon,dark green,light blue':48
    delicate-arch.jpg:old:'red,salmon,dark green,light blue':102
    delicate-arch.jpg:old:'red,salmon,dark green,light blue':320
)

for image in "${IMAGES[@]}"; do
    IFS=: read -r -a parts <<< "$image"
    filename="${parts[0]}"
    palette="${parts[1]}"
    colors="${parts[2]}"
    width="${parts[3]}"
    output="${filename%.*}-w${width}"

    echo "Processing $output"
    uv run python src/dither.py "images/$filename" "images/$output.txt" --palette "$palette" --colors "$colors" --width "$width" --png
    cargo run --quiet -- "images/$output.txt" > "images/$output.k"
    [ -d ../knitout-backend-swg ] && node ../knitout-backend-swg/knitout-to-dat.js "images/$output.k" "images/$output.dat"
done
