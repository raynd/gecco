//! WCAG 2.1 contrast ratio computation.
//!
//! Implements the W3C relative luminance and contrast ratio algorithms
//! for pre-computing accessibility data in color token manifests.
//!
//! # References
//!
//! - Relative luminance: <https://www.w3.org/TR/WCAG21/#dfn-relative-luminance>
//! - Contrast ratio: <https://www.w3.org/TR/WCAG21/#dfn-contrast-ratio>

use crate::schema::ManifestWcag;

/// Compute WCAG contrast data for a hex color string.
///
/// Returns `None` if the hex string cannot be parsed.
///
/// # Examples
///
/// ```
/// use artx_adapter_render_manifest::wcag::wcag_for_hex;
/// let wcag = wcag_for_hex("#25408F").unwrap();
/// assert!(wcag.contrast_on_white > 4.5); // dark color — good on white
/// ```
pub fn wcag_for_hex(hex: &str) -> Option<ManifestWcag> {
    let (r, g, b) = parse_hex(hex)?;
    let lum = relative_luminance(r, g, b);
    let black_lum = 0.0_f64;
    let white_lum = 1.0_f64;

    let contrast_on_black = contrast_ratio(lum, black_lum);
    let contrast_on_white = contrast_ratio(lum, white_lum);

    Some(ManifestWcag {
        contrast_on_black: round2(contrast_on_black),
        contrast_on_white: round2(contrast_on_white),
        aa_normal_on_black: contrast_on_black >= 4.5,
        aa_large_on_black: contrast_on_black >= 3.0,
        aaa_normal_on_black: contrast_on_black >= 7.0,
        aa_normal_on_white: contrast_on_white >= 4.5,
        aa_large_on_white: contrast_on_white >= 3.0,
        aaa_normal_on_white: contrast_on_white >= 7.0,
    })
}

/// Parse a hex color string (#RGB, #RRGGBB) into (r, g, b) as 0.0–1.0 floats.
fn parse_hex(hex: &str) -> Option<(f64, f64, f64)> {
    let hex = hex.trim_start_matches('#');
    match hex.len() {
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some((r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0))
        }
        3 => {
            let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
            let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
            let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
            Some((r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0))
        }
        _ => None,
    }
}

/// Convert a linear sRGB channel value to linearized luminance contribution.
///
/// Per WCAG 2.1: <https://www.w3.org/TR/WCAG21/#dfn-relative-luminance>
fn linearize(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Compute relative luminance of an sRGB color (0.0–1.0 channels).
///
/// Formula: L = 0.2126 R + 0.7152 G + 0.0722 B
pub fn relative_luminance(r: f64, g: f64, b: f64) -> f64 {
    0.2126 * linearize(r) + 0.7152 * linearize(g) + 0.0722 * linearize(b)
}

/// Compute WCAG contrast ratio between two luminance values.
///
/// Formula: (lighter + 0.05) / (darker + 0.05)
pub fn contrast_ratio(l1: f64, l2: f64) -> f64 {
    let lighter = l1.max(l2);
    let darker = l1.min(l2);
    (lighter + 0.05) / (darker + 0.05)
}

/// Round to 2 decimal places for clean JSON output.
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_has_max_contrast_on_black() {
        let w = wcag_for_hex("#ffffff").unwrap();
        assert_eq!(w.contrast_on_black, 21.0);
        assert_eq!(w.contrast_on_white, 1.0);
        assert!(w.aa_normal_on_black);
        assert!(w.aaa_normal_on_black);
        assert!(!w.aa_normal_on_white);
    }

    #[test]
    fn black_has_max_contrast_on_white() {
        let b = wcag_for_hex("#000000").unwrap();
        assert_eq!(b.contrast_on_white, 21.0);
        assert_eq!(b.contrast_on_black, 1.0);
        assert!(b.aa_normal_on_white);
        assert!(b.aaa_normal_on_white);
    }

    #[test]
    fn short_hex_works() {
        let w = wcag_for_hex("#fff").unwrap();
        assert_eq!(w.contrast_on_black, 21.0);
    }

    #[test]
    fn dark_blue_passes_aa_on_white() {
        // #25408F — deep blue from palette
        let c = wcag_for_hex("#25408F").unwrap();
        assert!(c.contrast_on_white >= 4.5, "expected AA on white");
    }

    #[test]
    fn invalid_hex_returns_none() {
        assert!(wcag_for_hex("not-a-color").is_none());
        assert!(wcag_for_hex("#ZZZZZZ").is_none());
    }
}
