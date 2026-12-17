#title[Knither: Dithering for 2D Knitting]

Thalia Archibald and Jonas Regehr

- What you implemented
- How you implemented it
- What you fabricated (with pictures!)
- How you fabricated it
- Challenges you encountered, and how you dealt with them

We implemented a pipeline for machine-knitting 2D swatches of arbitrary images.
It is divided into two stages, a Python frontend for pre-processing and a Rust backend for converting to Knitout operations.

The knitting machine has 10 available yarn colors and can safely use 4 yarn carriers at once.
This limits any design to only use at most 4 colors at once.
For simplicity, we will use 4 colors for the entire image without dynamically swapping colors in and out.

#figure(
    image("../../images/palette.png", width: 60%),
    caption: [The palette of 10 yarn colors.],
)

To reduce the input image to the 4-color palette, we use a technique called dithering.

TODO: Scales the input image to the desired width

TODO: Floyd--Steinberg dithering

The number of possible palette combinations is $binom(10, 4) = 210$, which is small enough to manually inspect.
A small script, `compare.py`, runs the dithering algorithm on all possible palettes and produces an image to visualize them all at once.

#figure(
    image("../../images/delicate-arch-combos-w320.png"),
    caption: [Delicate Arch dithered with all 210 possible palettes.],
)

#figure(
    columns(3)[
        #image("../../images/delicate-arch-w320.png", scaling: "pixelated", width: 100%)
        #colbreak()
        #image("../../images/delicate-arch-w102.png", scaling: "pixelated", width: 100%)
        #colbreak()
        #image("../../images/delicate-arch-w48.png", scaling: "pixelated", width: 100%)
    ],
    caption: [Delicate Arch dithered with a palette of red, salmon, dark green, and light blue \
    at 320 x 214, 102 x 68, and 48 x 32 pixels.]
)
