//! Parser for the plain-text indexed image format used by the knit generator.

use std::{error::Error, fmt};

/// A palette entry declared in an indexed image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteEntry {
    /// Red, green, and blue components from the `#RRGGBB` color.
    pub rgb: [u8; 3],
    /// The palette entry's human-readable name.
    pub name: String,
}

/// An indexed image and its palette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub palette: Vec<PaletteEntry>,
    /// Palette indices, stored from top row to bottom row.
    pub pixels: Vec<Vec<usize>>,
}

/// An error encountered while parsing an indexed image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseImageError {
    pub line: usize,
    message: String,
}

impl fmt::Display for ParseImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl Error for ParseImageError {}

/// Parse the indexed image text format.
pub fn parse(input: &str) -> Result<Image, ParseImageError> {
    let mut lines = input.split('\n').enumerate();
    let mut next_line = 1;

    let mut palette = Vec::new();
    loop {
        let Some((line_number, line)) = lines.next() else {
            return Err(error(next_line, "missing blank line after palette"));
        };
        next_line = line_number + 2;
        if line.is_empty() {
            break;
        }
        palette.push(parse_palette_entry(line_number + 1, line)?);
    }

    let (header_line, header) = lines
        .next()
        .ok_or_else(|| error(next_line, "missing header"))?;
    next_line = header_line + 2;
    let (width, height) = parse_dimensions(header_line + 1, header)?;

    let mut pixels = Vec::with_capacity(height);
    for _ in 0..height {
        let Some((line_number, line)) = lines.next() else {
            return Err(error(next_line, "missing pixel row"));
        };
        next_line = line_number + 2;
        pixels.push(parse_row(line_number + 1, line, width, palette.len())?);
    }

    if let Some((line_number, line)) = lines.next() {
        if !line.is_empty() || lines.next().is_some() {
            return Err(error(line_number + 1, "unexpected extra pixel row"));
        }
    }

    Ok(Image {
        width,
        height,
        palette,
        pixels,
    })
}

fn parse_dimensions(line_number: usize, line: &str) -> Result<(usize, usize), ParseImageError> {
    let (width, height) = line.split_once(' ').ok_or_else(|| {
        error(
            line_number,
            "expected width and height separated by a space",
        )
    })?;
    if height.contains(' ') {
        return Err(error(
            line_number,
            "expected exactly one space between width and height",
        ));
    }
    let width = parse_positive_usize(line_number, width, "width")?;
    let height = parse_positive_usize(line_number, height, "height")?;
    Ok((width, height))
}

fn parse_palette_entry(line_number: usize, line: &str) -> Result<PaletteEntry, ParseImageError> {
    let (color, name) = line
        .split_once(' ')
        .ok_or_else(|| error(line_number, "expected hexadecimal color followed by a name"))?;
    let Some(hex) = color.strip_prefix('#') else {
        return Err(error(line_number, "expected a #RRGGBB color"));
    };
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(error(line_number, "expected a #RRGGBB color"));
    }

    Ok(PaletteEntry {
        rgb: [
            u8::from_str_radix(&hex[0..2], 16).unwrap(),
            u8::from_str_radix(&hex[2..4], 16).unwrap(),
            u8::from_str_radix(&hex[4..6], 16).unwrap(),
        ],
        name: name.to_owned(),
    })
}

fn parse_row(
    line_number: usize,
    line: &str,
    width: usize,
    palette_len: usize,
) -> Result<Vec<usize>, ParseImageError> {
    let pixels = line
        .split(' ')
        .map(|pixel| {
            let pixel = pixel
                .parse::<usize>()
                .map_err(|_| error(line_number, "expected a non-negative palette index"))?;
            if pixel >= palette_len {
                return Err(error(line_number, "palette index is out of bounds"));
            }
            Ok(pixel)
        })
        .collect::<Result<Vec<_>, _>>()?;
    if pixels.len() != width {
        return Err(error(
            line_number,
            &format!("expected {width} pixel indices, found {}", pixels.len()),
        ));
    }
    Ok(pixels)
}

fn parse_positive_usize(
    line_number: usize,
    value: &str,
    name: &str,
) -> Result<usize, ParseImageError> {
    match value.parse() {
        Ok(value) if value > 0 => Ok(value),
        _ => Err(error(line_number, &format!("expected a positive {name}"))),
    }
}

fn error(line: usize, message: &str) -> ParseImageError {
    ParseImageError {
        line,
        message: message.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_image() {
        let image = parse("#ff0000 Red\n#00ff00 Grass green\n\n2 2\n0 1\n1 0\n").unwrap();

        assert_eq!(image.width, 2);
        assert_eq!(image.height, 2);
        assert_eq!(image.palette[0].rgb, [255, 0, 0]);
        assert_eq!(image.palette[1].name, "Grass green");
        assert_eq!(image.pixels, vec![vec![0, 1], vec![1, 0]]);
    }

    #[test]
    fn rejects_invalid_dimensions_and_pixels() {
        assert_eq!(parse("\n0 1\n").unwrap_err().line, 2);
        assert_eq!(parse("#ff0000 Red\n\n1 1\n1\n").unwrap_err().line, 4);
        assert_eq!(parse("#ff0000 Red\n\n2 1\n0\n").unwrap_err().line, 4);
        assert_eq!(parse("ff0000 Red\n\n1 1\n0\n").unwrap_err().line, 1);
    }
}
