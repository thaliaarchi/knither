#title[Knither: Dithering for 2D Knitting]

Thalia Archibald and Jonas Regehr

- What you implemented
- How you implemented it
- What you fabricated (with pictures!)
- How you fabricated it
- Challenges you encountered, and how you dealt with them

We implemented a pipeline for machine-knitting 2D swatches of arbitrary images.
It is divided into two stages, a Python frontend for pre-processing and a Rust backend for converting to Knitout operations.

= Preprocessing

The knitting machine has 10 available yarn colors and can safely use 4 yarn carriers at once.
This limits any design to only use at most 4 colors at once.
For simplicity, we will use 4 colors for the entire image without dynamically swapping colors in and out.

#figure(
    image("../../images/palette.png", width: 60%),
    caption: [The palette of 10 yarn colors.],
)

To process the image, we first resize the image to the desired width using Pillow's Lancozs implementation.
Lancozs resamples an image by assigning each output pixel to be a weighted average of the nearby source pixels.
We then reduce the image to 4 colors using Pillow's Floyd--Steinberg dithering algorithm.
Floyd--Steinberg dithering processes each pixel from left-to-right, top-to-bottom, first choosing the closest color in the palette to the pixel color, and then distributing the error (origin - chosen), to the neighboring unprocessed pixels. 

The number of possible palette combinations is $binom(10, 4) = 210$, which is small enough to manually inspect.
A small script, `compare.py`, runs the dithering algorithm on all possible palettes and produces an image to visualize them all at once.

#figure(
    image("../../images/delicate-arch-combos-w320.png"),
    caption: [Delicate Arch dithered with all 210 possible palettes.],
)

#figure(
    columns(3)[
        #colbreak()
        #image("../../images/delicate-arch.jpg", width: 100%)
        #colbreak()
    ],
    caption: [Delicate Arch input image.],
)

The palette that we prefer uses red, salmon, dark green, and light blue:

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

= Knitout generation

The machine we have at our disposal is a Shima Seiki WholeGarment SWG 091 N2 industrial knitting machine.
Rather than reverse engineering its proprietary .000 file format, we used the Knitout file format, developed by researchers to unify various knitting machine architectures.
However, Knitout abstracts too much for our needs, so we have specialized it to only the SWGN2 machine.

We model a single Knitout operation as a Rust enum with auxiliary types to constrain the domain to only valid parameters:

```rust
/// A Knitout operation.
pub enum Op {
    In(CarrierSet),
    InHook(CarrierSet),
    ReleaseHook(CarrierSet),
    Out(CarrierSet),
    OutHook(CarrierSet),
    Stitch(u8),
    Rack(RackingValue),
    Knit(Direction, Needle, CarrierSet),
    Tuck(Direction, Needle, CarrierSet),
    Split(Direction, Needle, Needle, CarrierSet),
    Drop(Needle),
    Amiss(Needle),
    Xfer(Needle, Needle),
    Miss(Direction, Needle, CarrierSet),
    Pause,
    Speed(u8),
    SubRoller(u8),
    PresserMode(PresserMode),
    LoopStart(u8),
    LoopEnd(u8),
}
```
