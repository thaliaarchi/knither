use std::{env, fs};

use knither::{codegen::Builder, image, knitout::Carrier};

const COLOR_CARRIERS: [Carrier; 9] = [
    Carrier::C2,
    Carrier::C3,
    Carrier::C4,
    Carrier::C5,
    Carrier::C6,
    Carrier::C7,
    Carrier::C8,
    Carrier::C9,
    Carrier::C10,
];

fn main() {
    let args = env::args().collect::<Vec<_>>();
    if args.len() != 2 {
        panic!("Usage: knither IMAGE");
    }
    let image = image::parse(&fs::read_to_string(&args[1]).unwrap()).unwrap();
    assert!(
        image.palette.len() <= COLOR_CARRIERS.len(),
        "images support at most {} colors",
        COLOR_CARRIERS.len()
    );

    let color_carriers = &COLOR_CARRIERS[..image.palette.len()];
    let start_carrier = color_carriers[0];
    let width = i32::try_from(image.width).expect("image width is too large");
    let yarns = std::iter::once((Carrier::C1, "Nylon draw thread".into()))
        .chain(
            image
                .palette
                .iter()
                .zip(color_carriers)
                .map(|(entry, &carrier)| {
                    let [red, green, blue] = entry.rgb;
                    (
                        carrier,
                        format!("#{red:02x}{green:02x}{blue:02x} {}", entry.name),
                    )
                }),
        )
        .collect();
    let pixels = image
        .pixels
        .into_iter()
        .map(|row| row.into_iter().map(|index| color_carriers[index]).collect())
        .collect();

    let mut builder = Builder::new(yarns, pixels);
    builder.cast_on(start_carrier, width);
    builder.intro_carriers(start_carrier, width);
    let end_carrier_front = builder.birdseye_jacquard();
    builder.bind_off(end_carrier_front, width);
    print!("{builder}");
}
