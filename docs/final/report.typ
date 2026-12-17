#title[Knither: Dithering for 2D Knitting]

Thalia Archibald and Jonas Regehr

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

We output the dithered image using a simple file, similar to [PGM](https://en.wikipedia.org/wiki/Netpbm), but with a palette. Briefly, its grammar is:

```
("#" <hex6> SP <name (arbitrary)> LF)*
LF
<width> SP <height> LF
(<integer> (SP <integer>)* LF)*
```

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

Upon that, we built up some simple abstractions like knitting a row or a tube, which were then combined to produce the final sheets:

```rust
pub fn waste_yarn_tube(&mut self, carrier: Carrier, width: i32) {
    assert!(self.carriers.contains(carrier));
    self.tube(carrier, width, 20, LeftRight::Right, true);
    self.emit(Op::Rack(0.0.into()));
    for n in 0..width {
        self.xfer(back(n), front(n));
    }
    self.row(Minus, front, 0..width, carrier);
    self.row(Plus, front, 0..width, carrier);
    self.miss(Plus, front(width), carrier);
    self.emit(Op::Rack(0.25.into()));
}
```

The result is a Knitout file that starts as such:

```knitout
;!knitout-2
;;Carriers: 1 2 3 4 5 6 7 8 9 10
;;Yarn-1: Nylon draw thread
;;Yarn-2: #52120c red old
;;Yarn-3: #c7675c salmon old
;;Yarn-4: #315559 dark green old
;;Yarn-5: #afd5fb light blue old
x-stitch-number 50
inhook 2
knit - f318 2
x-stitch-number 53
knit - b319 2
knit - f318 2
knit - b317 2
knit - f316 2
knit - b315 2
knit - f314 2
knit - b313 2
knit - f312 2
knit - b311 2
knit - f310 2
knit - b309 2
knit - f308 2
knit - b307 2
knit - f306 2
knit - b305 2
knit - f304 2
knit - b303 2
knit - f302 2
...
```

= Fabrication

We started by fabricating a small 48 x 32 design. We did not specifically choose the colors of the top and bottom bands, so we modified our code to use red for future fabrication.

#figure(
    image("fabricated_test.jpg", width: 70%),
    caption: [Test fabrication.],
)

We fabricated the Delicate Arch design in three sizes: 48 x 32, 102 x 68, and 320 x 214.

#figure(
    image("fabricated_all.jpg", width: 70%),
    caption: [Fabricated Delicate Arch designs in three sizes.],
)

The back is a Jacquard birds-eye pattern, which, unintentionally, reveals the front design:

#figure(
    image("fabricated_back.jpg", width: 70%),
    caption: [Back of large Delicate Arch.],
)

The yarn broke partway through fabricating the sky of the large design. This was corrected and does not significantly detract from the final design.

#figure(
    image("fabricated_broken_yarn.jpg", width: 70%),
    caption: [Broken yarn in large Delicate Arch.],
)
