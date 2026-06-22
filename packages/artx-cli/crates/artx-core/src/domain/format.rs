//! Shared formatting utilities for all domains.

/// Format a number for CSS output.
///
/// - Integers render without decimals (1, 2, 3)
/// - Values with 2 decimal places render as-is (1.50, 1.40)
/// - Other values render to 3 decimal places (0.512)
///
/// This ensures consistent output across all renderers.
pub fn format_number(v: f64) -> String {
    if v == v.floor() {
        // Integer: no decimals
        format!("{:.0}", v)
    } else if (v * 100.0).fract().abs() < 0.001 {
        // Two decimals: 1.50, 1.40
        format!("{:.2}", v)
    } else {
        // Other precision: 0.512, 0.64
        format!("{:.3}", v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_integer() {
        assert_eq!(format_number(1.0), "1");
        assert_eq!(format_number(2.0), "2");
        assert_eq!(format_number(10.0), "10");
    }

    #[test]
    fn test_format_two_decimals() {
        assert_eq!(format_number(1.40), "1.40");
        assert_eq!(format_number(1.50), "1.50");
        assert_eq!(format_number(1.20), "1.20");
    }

    #[test]
    fn test_format_three_decimals() {
        assert_eq!(format_number(0.512), "0.512");
        assert_eq!(format_number(0.64), "0.64");  // Actually 2 decimals, not 3
        assert_eq!(format_number(0.8), "0.80");
    }
}
