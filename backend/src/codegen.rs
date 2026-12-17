use std::fmt;

use enumset::EnumSet;

use crate::knitout::{Carrier, CarrierSet, Direction, Needle, NeedleKind, Op, PresserMode};

// Notes:
// - Needle numbering:
//   - Needles are numbered relative to an initial origin that cannot be changed
//     mid-design.
//   - Racking shifts the back bed to change which needles are aligned, but does
//     not renumber them. Thus the Knitout producer must keep track of the
//     current racking value.

// TODO:
// - There's a lot of repetitive codegen. I should make an abstraction for
//   loops.

pub struct Builder {
    /// Map from carrier number to yarn header string.
    yarns: Vec<(Carrier, String)>,
    carriers: EnumSet<Carrier>,
    image: Vec<Vec<Carrier>>,
    ops: Vec<Op>,
    stitch_state_rib: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftRight {
    Left,
    Right,
}

impl Builder {
    pub fn new(yarns: Vec<(Carrier, String)>, image: Vec<Vec<Carrier>>) -> Self {
        let mut carriers = EnumSet::new();
        for (carrier, _) in &yarns {
            carriers.insert(*carrier);
        }
        assert_eq!(carriers.len(), yarns.len());
        let mut image_carriers = EnumSet::new();
        for row in &image {
            for &color in row {
                image_carriers.insert(color);
            }
        }
        assert!(carriers.is_superset(image_carriers));
        Builder {
            yarns,
            carriers,
            image,
            ops: Vec::new(),
            stitch_state_rib: false,
        }
    }

    pub fn cast_on(&mut self, carrier: Carrier, width: i32) {
        assert!(self.carriers.contains(carrier));
        self.shima_waste_yarn_cast_on(carrier, width);
        self.waste_yarn_tube(carrier, width);
        // TODO: Avoid hard-coded C1.
        self.draw_thread(Carrier::C1, width);
        self.french_welt_cast_on(carrier, width);
        self.emit(Op::OutHook(Carrier::C1.into()));
        self.emit(Op::PresserMode(PresserMode::Auto));
    }

    pub fn shima_waste_yarn_cast_on(&mut self, carrier: Carrier, width: i32) {
        assert!(self.carriers.contains(carrier));
        assert!(width > 2 && width % 2 == 0);

        // Shima waste yarn cast on:
        self.emit(Op::Stitch(50));
        self.emit(Op::InHook(carrier.into()));
        // Yarn insertion needs to start with front knit.
        self.emit(Op::Knit(
            Direction::Minus,
            Needle::new(NeedleKind::FrontHook, width - 2),
            carrier.into(),
        ));
        self.emit(Op::Stitch(53));
        for n in (0..width).step_by(2).rev() {
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::BackHook, n + 1),
                carrier.into(),
            ));
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ));
        }
        self.emit(Op::Stitch(54));
        self.emit(Op::PresserMode(PresserMode::On));
        for n in (0..width).step_by(2) {
            self.emit(Op::Miss(
                Direction::Plus,
                Needle::new(NeedleKind::BackHook, n),
                carrier.into(),
            ));
            self.emit(Op::Knit(
                Direction::Plus,
                Needle::new(NeedleKind::BackHook, n + 1),
                carrier.into(),
            ));
        }
        self.emit(Op::Stitch(55));
        for n in (0..width).step_by(2).rev() {
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::BackHook, n + 1),
                carrier.into(),
            ));
            self.emit(Op::Miss(
                Direction::Minus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ));
        }
        self.emit(Op::Stitch(56));
        self.emit(Op::PresserMode(PresserMode::Off));

        for n in (0..width).step_by(2) {
            self.emit(Op::Knit(
                Direction::Plus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ));
        }
        self.emit(Op::Miss(
            Direction::Plus,
            Needle::new(NeedleKind::FrontHook, width - 1),
            carrier.into(),
        ));

        self.emit(Op::ReleaseHook(carrier.into()));
        self.emit(Op::Stitch(22));
        self.emit(Op::PresserMode(PresserMode::On));
        for n in (0..width).step_by(2).rev() {
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::BackHook, n + 1),
                carrier.into(),
            ));
            self.emit(Op::Miss(
                Direction::Minus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ));
        }
        self.emit(Op::PresserMode(PresserMode::Off));
        for n in (0..width).step_by(2) {
            self.emit(Op::Knit(
                Direction::Plus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ));
            self.emit(Op::Miss(
                Direction::Plus,
                Needle::new(NeedleKind::BackHook, n + 1),
                carrier.into(),
            ));
        }
    }

    pub fn waste_yarn_tube(&mut self, carrier: Carrier, width: i32) {
        assert!(self.carriers.contains(carrier));
        self.tube(carrier, width, 20, LeftRight::Right, true);
        self.emit(Op::Rack(0.0.into()));
        for n in 0..width {
            self.emit(Op::Xfer(
                Needle::new(NeedleKind::BackHook, n),
                Needle::new(NeedleKind::FrontHook, n),
            ));
        }
        for n in (0..width).rev() {
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ));
        }
        for n in 0..width {
            self.emit(Op::Knit(
                Direction::Plus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ));
        }
        self.emit(Op::Miss(
            Direction::Plus,
            Needle::new(NeedleKind::FrontHook, width),
            carrier.into(),
        ));
        self.emit(Op::Rack(0.25.into()));
    }

    /// Insert the nylon draw thread separating the waste yarn from the piece.
    pub fn draw_thread(&mut self, carrier: Carrier, width: i32) {
        assert!(self.carriers.contains(carrier));
        self.emit(Op::InHook(carrier.into()));
        self.emit(Op::Knit(
            Direction::Minus,
            Needle::new(NeedleKind::FrontHook, width),
            carrier.into(),
        ));
        self.emit(Op::Knit(
            Direction::Plus,
            Needle::new(NeedleKind::FrontHook, width - 1),
            carrier.into(),
        ));
        for n in (0..width - 1).rev() {
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ));
        }
        for n in 0..width {
            self.emit(Op::Knit(
                Direction::Plus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ));
        }
        self.emit(Op::Miss(
            Direction::Plus,
            Needle::new(NeedleKind::FrontHook, width),
            carrier.into(),
        ));
        self.emit(Op::ReleaseHook(carrier.into()));
        self.emit(Op::Drop(Needle::new(NeedleKind::FrontHook, width)));
    }

    pub fn french_welt_cast_on(&mut self, carrier: Carrier, width: i32) {
        assert!(self.carriers.contains(carrier));
        self.emit(Op::Stitch(101));
        self.emit(Op::Rack(0.25.into()));
        for n in (0..width).rev() {
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::BackHook, n),
                carrier.into(),
            ));
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ));
        }
        self.emit(Op::Stitch(103));
        self.emit(Op::Miss(
            Direction::Plus,
            Needle::new(NeedleKind::FrontHook, 0),
            carrier.into(),
        ));
        for n in 1..width {
            self.emit(Op::Knit(
                Direction::Plus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ))
        }
        for n in (0..width).rev() {
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::BackHook, n),
                carrier.into(),
            ))
        }
        for n in 0..width {
            self.emit(Op::Knit(
                Direction::Plus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ))
        }
        self.emit(Op::Miss(
            Direction::Plus,
            Needle::new(NeedleKind::FrontHook, width),
            carrier.into(),
        ));
    }

    /// Introduce all carriers.
    pub fn intro_carriers(&mut self, start_carrier: Carrier, width: i32) {
        assert!(self.carriers.contains(start_carrier));
        assert!(width >= 2);
        // Fancy introduction to hide introduction lines and add a small
        // loop for a rod to keep the picture spread out for display.
        let mut color_carriers = self.carriers;
        color_carriers.remove(Carrier::C1);
        for (i, c) in color_carriers.iter().enumerate() {
            if c == start_carrier {
                continue;
            }
            self.emit(Op::InHook(c.into()));

            // Back side of the loop (new color):
            // Yarn insertion needs to start with a front knit.
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::FrontHook, width),
                c.into(),
            ));
            // E-wrap one needle.
            self.emit(Op::Knit(
                Direction::Plus,
                Needle::new(NeedleKind::BackHook, width - 1),
                c.into(),
            ));
            for n in (0..width - 1).rev() {
                self.emit(Op::Knit(
                    Direction::Minus,
                    Needle::new(NeedleKind::BackHook, n),
                    c.into(),
                ));
            }
            for n in 0..width {
                self.emit(Op::Knit(
                    Direction::Plus,
                    Needle::new(NeedleKind::BackHook, n),
                    c.into(),
                ));
            }
            if i % 2 == 1 {
                // Put odd carriers on the left.
                self.emit(Op::ReleaseHook(c.into()));
                for n in (0..width).rev() {
                    self.emit(Op::Knit(
                        Direction::Minus,
                        Needle::new(NeedleKind::BackHook, n),
                        c.into(),
                    ));
                }
            } else {
                // Leave even carriers on the right.
                self.emit(Op::Miss(
                    Direction::Plus,
                    Needle::new(NeedleKind::FrontHook, width),
                    c.into(),
                ));
                self.emit(Op::ReleaseHook(c.into()));
            }
            // Drop the insertion holding stitch.
            self.emit(Op::Drop(Needle::new(NeedleKind::FrontHook, width)));

            // Front side of the loop (base/background color).
            for n in (0..width).rev() {
                self.emit(Op::Knit(
                    Direction::Minus,
                    Needle::new(NeedleKind::FrontHook, n),
                    start_carrier.into(),
                ));
            }
            for n in 0..width {
                self.emit(Op::Knit(
                    Direction::Plus,
                    Needle::new(NeedleKind::FrontHook, n),
                    start_carrier.into(),
                ));
            }
            self.emit(Op::Miss(
                Direction::Plus,
                Needle::new(NeedleKind::FrontHook, width),
                start_carrier.into(),
            ));
        }
        // Once we have enough waste yarn, make the roller pull the piece down
        // to provide tension and stop floats from bubbling too much.
        self.emit(Op::SubRoller(4));
    }

    /// Knit the image using bird's-eye Jacquard passes.
    pub fn birdseye_jacquard(&mut self) -> Carrier {
        let width = self.image[0].len();
        assert!(width > 0);
        assert!(self.image.iter().all(|row| row.len() == width));

        let mut colors = EnumSet::new();
        for row in &self.image {
            for &color in row {
                colors.insert(color);
            }
        }
        let color_count = colors.len();
        let end_color_back = 1;
        let end_color_front = 0;
        let end_carrier_back = colors.iter().nth(end_color_back).unwrap();
        let end_carrier_front = colors.iter().nth(end_color_front).unwrap();

        for y in (0..self.image.len()).rev() {
            for visit_index in 0..color_count {
                // On even rows, visit each odd-indexed carrier immediately
                // before its even-indexed neighbor. Leave an unpaired final
                // carrier in place for palettes with an odd number of colors.
                let color_index = if y % 2 == 0 && (visit_index ^ 1) < color_count {
                    visit_index ^ 1
                } else {
                    visit_index
                };
                let color = colors.iter().nth(color_index).unwrap();
                let going_left = (y + color_index) % 2 == 1;

                if going_left {
                    for x in (0..width).rev() {
                        self.set_stitch_state(color, x, y, true);
                        if (x + y) % color_count == color_index {
                            self.emit(Op::Knit(
                                Direction::Minus,
                                Needle::new(NeedleKind::BackHook, x as i32),
                                color.into(),
                            ));
                        }
                        if self.image[y][x] == color {
                            self.emit(Op::Knit(
                                Direction::Minus,
                                Needle::new(NeedleKind::FrontHook, x as i32),
                                color.into(),
                            ));
                        }
                    }
                    if self.image[y][0] != color {
                        self.emit(Op::Miss(
                            Direction::Minus,
                            Needle::new(NeedleKind::BackHook, 0),
                            color.into(),
                        ));
                    }
                } else {
                    for x in 0..width {
                        self.set_stitch_state(color, x, y, false);
                        if self.image[y][x] == color {
                            self.emit(Op::Knit(
                                Direction::Plus,
                                Needle::new(NeedleKind::FrontHook, x as i32),
                                color.into(),
                            ));
                        }
                        if (x + y) % color_count == color_index {
                            self.emit(Op::Knit(
                                Direction::Plus,
                                Needle::new(NeedleKind::BackHook, x as i32),
                                color.into(),
                            ));
                        }
                    }
                    if self.image[y][width - 1] != color
                        && (width - 1 + y) % color_count != color_index
                    {
                        self.emit(Op::Miss(
                            Direction::Plus,
                            Needle::new(NeedleKind::BackHook, (width - 1) as i32),
                            color.into(),
                        ));
                    }
                }

                // Outhook right end yarns on their last row.
                if y == 0
                    && color_index != end_color_front
                    && color_index != end_color_back
                    && color_index % 2 == 0
                {
                    self.emit(Op::OutHook(color.into()));
                }
            }
        }

        // Outhook left end yarns.
        let mut extra_front_rows: usize = 0;
        for (color_index, color) in colors.iter().enumerate() {
            if color_index != end_color_front
                && color_index != end_color_back
                && color_index % 2 == 1
            {
                for n in 0..width {
                    self.emit(Op::Knit(
                        Direction::Plus,
                        Needle::new(NeedleKind::BackHook, n as i32),
                        color.into(),
                    ));
                }
                self.emit(Op::OutHook(color.into()));
                extra_front_rows += 1;
            }
        }

        // Fancy picture spreading rod loop for the top as well.
        if self.stitch_state_rib {
            self.emit(Op::Stitch(103));
        }
        if end_color_back % 2 == 1 {
            for n in 0..width {
                self.emit(Op::Knit(
                    Direction::Plus,
                    Needle::new(NeedleKind::BackHook, n as i32),
                    end_carrier_back.into(),
                ));
            }
        }
        if end_color_front % 2 == 1 {
            for n in 0..width {
                self.emit(Op::Knit(
                    Direction::Plus,
                    Needle::new(NeedleKind::FrontHook, n as i32),
                    end_carrier_front.into(),
                ));
            }
        }
        for _ in 0..extra_front_rows.div_ceil(2) {
            for n in (0..width).rev() {
                self.emit(Op::Knit(
                    Direction::Minus,
                    Needle::new(NeedleKind::FrontHook, n as i32),
                    end_carrier_front.into(),
                ));
            }
            for n in 0..width {
                self.emit(Op::Knit(
                    Direction::Plus,
                    Needle::new(NeedleKind::FrontHook, n as i32),
                    end_carrier_front.into(),
                ));
            }
        }
        for _ in 0..3 {
            for n in (0..width).rev() {
                self.emit(Op::Knit(
                    Direction::Minus,
                    Needle::new(NeedleKind::FrontHook, n as i32),
                    end_carrier_front.into(),
                ));
            }
            for n in 0..width {
                self.emit(Op::Knit(
                    Direction::Plus,
                    Needle::new(NeedleKind::FrontHook, n as i32),
                    end_carrier_front.into(),
                ));
            }
            for n in (0..width).rev() {
                self.emit(Op::Knit(
                    Direction::Minus,
                    Needle::new(NeedleKind::BackHook, n as i32),
                    end_carrier_back.into(),
                ));
            }
            for n in 0..width {
                self.emit(Op::Knit(
                    Direction::Plus,
                    Needle::new(NeedleKind::BackHook, n as i32),
                    end_carrier_back.into(),
                ));
            }
        }
        self.emit(Op::OutHook(end_carrier_back.into()));
        for n in (0..width).rev() {
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::BackHook, n as i32),
                end_carrier_front.into(),
            ));
        }
        for n in 0..width {
            self.emit(Op::Knit(
                Direction::Plus,
                Needle::new(NeedleKind::FrontHook, n as i32),
                end_carrier_front.into(),
            ));
        }

        end_carrier_front
    }

    /// Select and emit the stitch state required for the next Jacquard stitch.
    pub fn set_stitch_state(&mut self, color: Carrier, x: usize, y: usize, going_left: bool) {
        let next_stitch_state_rib = self.is_next_stitch_rib(color, x, y, going_left);
        if next_stitch_state_rib != self.stitch_state_rib {
            self.emit(Op::Stitch(if next_stitch_state_rib { 102 } else { 103 }));
        }
        self.stitch_state_rib = next_stitch_state_rib;
    }

    /// Decide whether the local color density calls for rib stitching.
    fn is_next_stitch_rib(&self, color: Carrier, x: usize, y: usize, going_left: bool) -> bool {
        const DISTANCE: usize = 10;
        const THRESHOLD: usize = 7;
        let width = self.image[y].len();

        if going_left {
            // Don't change stitch state near the edge.
            if x < THRESHOLD {
                return self.stitch_state_rib;
            }
            let here_amount = self.color_amount(color, x, y, true);
            let next_amount = self.color_amount(color, x - 1, y, true);
            if x == width - 1 {
                // A stitch change is free at the edge.
                if here_amount >= next_amount {
                    here_amount >= THRESHOLD
                } else {
                    here_amount > DISTANCE - THRESHOLD
                }
            } else if !self.stitch_state_rib {
                here_amount >= THRESHOLD && here_amount >= next_amount
            } else {
                here_amount > DISTANCE - THRESHOLD || here_amount > next_amount
            }
        } else {
            // Don't change stitch state near the edge.
            if x.saturating_add(THRESHOLD) >= width {
                return self.stitch_state_rib;
            }
            let here_amount = self.color_amount(color, x, y, false);
            let next_amount = self.color_amount(color, x + 1, y, false);
            if x == 0 {
                // A stitch change is free at the edge.
                if here_amount >= next_amount {
                    here_amount >= THRESHOLD
                } else {
                    here_amount > DISTANCE - THRESHOLD
                }
            } else if !self.stitch_state_rib {
                here_amount >= THRESHOLD && here_amount >= next_amount
            } else {
                here_amount > DISTANCE - THRESHOLD || here_amount > next_amount
            }
        }
    }

    /// Count occurrences of the color in the next window of pixels.
    fn color_amount(&self, color: Carrier, x: usize, y: usize, going_left: bool) -> usize {
        const DISTANCE: usize = 10;
        let row = &self.image[y];
        let start = if going_left {
            (x + 1).saturating_sub(DISTANCE)
        } else {
            x
        };
        let end = if going_left {
            (x + 1).min(row.len())
        } else {
            (x + DISTANCE).min(row.len())
        };
        row[start..end]
            .iter()
            .filter(|&&pixel| pixel == color)
            .count()
    }

    pub fn bind_off(&mut self, carrier: Carrier, width: i32) {
        assert!(self.carriers.contains(carrier));
        self.combine_beds(carrier, width);
        self.two_stitch_bind_off(carrier, width);
        self.finishing_tag(carrier, width);
        self.emit(Op::OutHook(carrier.into()));
    }

    // Transfer to front and knit once to combine top, leaving one loop per needle
    fn combine_beds(&mut self, carrier: Carrier, width: i32) {
        assert!(self.carriers.contains(carrier));
        self.emit(Op::Rack(0.0.into()));
        for n in 0..width {
            self.emit(Op::Xfer(
                Needle::new(NeedleKind::BackHook, n),
                Needle::new(NeedleKind::FrontHook, n),
            ));
        }
        for n in (0..width).rev() {
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ));
        }
    }

    fn two_stitch_bind_off(&mut self, carrier: Carrier, width: i32) {
        assert!(self.carriers.contains(carrier));
        assert!(width >= 2);
        self.emit(Op::Stitch(104));
        self.emit(Op::SubRoller(2));
        self.emit(Op::PresserMode(PresserMode::Off));
        self.emit(Op::Speed(3));
        for n in 0..width - 2 {
            self.emit(Op::Knit(
                Direction::Plus,
                Needle::new(NeedleKind::FrontHook, n),
                carrier.into(),
            ));
            self.emit(Op::Knit(
                Direction::Plus,
                Needle::new(NeedleKind::FrontHook, n + 1),
                carrier.into(),
            ));
            // avoid extra compiler-inserted kickbacks
            self.emit(Op::Miss(
                Direction::Plus,
                Needle::new(NeedleKind::FrontHook, n + 2),
                carrier.into(),
            ));
            self.emit(Op::Xfer(
                Needle::new(NeedleKind::FrontHook, n),
                Needle::new(NeedleKind::BackHook, n),
            ));
            self.emit(Op::Xfer(
                Needle::new(NeedleKind::FrontHook, n + 1),
                Needle::new(NeedleKind::BackHook, n + 1),
            ));
            self.emit(Op::Rack(1.0.into()));
            self.emit(Op::Xfer(
                Needle::new(NeedleKind::BackHook, n),
                Needle::new(NeedleKind::FrontHook, n + 1),
            ));
            self.emit(Op::Xfer(
                Needle::new(NeedleKind::BackHook, n + 1),
                Needle::new(NeedleKind::FrontHook, n + 2),
            ));
            self.emit(Op::Rack(0.0.into()));
        }
    }

    // Finishing tag/chain
    fn finishing_tag(&mut self, carrier: Carrier, width: i32) {
        assert!(self.carriers.contains(carrier));
        assert!(width >= 4);
        self.emit(Op::Stitch(103));
        self.emit(Op::Speed(7));
        self.emit(Op::Knit(
            Direction::Plus,
            Needle::new(NeedleKind::FrontHook, width - 2),
            carrier.into(),
        ));
        self.emit(Op::Knit(
            Direction::Plus,
            Needle::new(NeedleKind::FrontHook, width - 1),
            carrier.into(),
        ));
        // avoid extra compiler-inserted kickbacks
        self.emit(Op::Miss(
            Direction::Plus,
            Needle::new(NeedleKind::FrontHook, width),
            carrier.into(),
        ));
        self.emit(Op::Xfer(
            Needle::new(NeedleKind::FrontHook, width - 2),
            Needle::new(NeedleKind::BackHook, width - 2),
        ));
        self.emit(Op::Rack(1.0.into()));
        self.emit(Op::Xfer(
            Needle::new(NeedleKind::BackHook, width - 2),
            Needle::new(NeedleKind::FrontHook, width - 1),
        ));
        self.emit(Op::Rack(0.0.into()));
        // add bigger loop to help pull finishing tag through
        self.emit(Op::Knit(
            Direction::Plus,
            Needle::new(NeedleKind::FrontHook, width - 4),
            carrier.into(),
        ));
        self.emit(Op::Knit(
            Direction::Plus,
            Needle::new(NeedleKind::FrontHook, width - 1),
            carrier.into(),
        ));
        self.emit(Op::Knit(
            Direction::Minus,
            Needle::new(NeedleKind::BackHook, width - 2),
            carrier.into(),
        ));
        self.emit(Op::Speed(1));
        self.emit(Op::Knit(
            Direction::Plus,
            Needle::new(NeedleKind::FrontHook, width - 1),
            carrier.into(),
        ));
        self.emit(Op::Knit(
            Direction::Minus,
            Needle::new(NeedleKind::BackHook, width - 2),
            carrier.into(),
        ));
        self.emit(Op::Speed(7));
        self.emit(Op::Drop(Needle::new(NeedleKind::FrontHook, width - 4)));
        self.emit(Op::Speed(1));
        for _ in 0..20 {
            self.emit(Op::Knit(
                Direction::Plus,
                Needle::new(NeedleKind::FrontHook, width - 1),
                carrier.into(),
            ));
            self.emit(Op::Knit(
                Direction::Minus,
                Needle::new(NeedleKind::BackHook, width - 2),
                carrier.into(),
            ));
        }
    }

    pub fn tube(
        &mut self,
        carrier: Carrier,
        width: i32,
        rows: i32,
        start_edge: LeftRight,
        clockwise: bool,
    ) {
        assert!(self.carriers.contains(carrier));
        let left_going = if clockwise {
            NeedleKind::FrontHook
        } else {
            NeedleKind::BackHook
        };
        let right_going = if clockwise {
            NeedleKind::BackHook
        } else {
            NeedleKind::FrontHook
        };
        for _ in 0..rows {
            if start_edge == LeftRight::Right {
                for n in (0..width).rev() {
                    self.emit(Op::Knit(
                        Direction::Minus,
                        Needle::new(left_going, n),
                        carrier.into(),
                    ));
                }
            }
            for n in 0..width {
                self.emit(Op::Knit(
                    Direction::Plus,
                    Needle::new(right_going, n),
                    carrier.into(),
                ));
            }
            if start_edge == LeftRight::Left {
                for n in (0..width).rev() {
                    self.emit(Op::Knit(
                        Direction::Minus,
                        Needle::new(left_going, n),
                        carrier.into(),
                    ));
                }
            }
        }
    }

    pub fn finish(&mut self, carrier: Carrier, width: i32, rows: i32) {
        self.tube(carrier, width, rows, LeftRight::Right, true);
        self.emit(Op::OutHook(carrier.into()));
        for n in 0..width {
            self.emit(Op::Drop(Needle::new(NeedleKind::FrontHook, n)));
        }
        for n in 0..width {
            self.emit(Op::Drop(Needle::new(NeedleKind::BackHook, n)));
        }
    }

    fn emit(&mut self, op: Op) {
        self.ops.push(op);
    }
}

impl fmt::Display for Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, ";!knitout-2")?;
        writeln!(f, ";;Carriers: {}", CarrierSet::from(EnumSet::all()))?;
        for (carrier, yarn) in &self.yarns {
            writeln!(f, ";;Yarn-{carrier}: {yarn}")?;
        }
        for op in &self.ops {
            writeln!(f, "{op}")?;
        }
        Ok(())
    }
}
