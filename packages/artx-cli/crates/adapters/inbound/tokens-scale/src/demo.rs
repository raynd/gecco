//! The standalone typography command's fixed demo, not project generation.

use crate::{ScaleConfig, ScaleGenerator, TypographyGenerator};
use anyhow::Result;
use artx_application_tokens::TokenLoader;
use artx_domain_tokens::{ast::DimensionValue, TokenRegistry};

pub struct DemoTypographyLoader;

impl TokenLoader for DemoTypographyLoader {
    fn load(&self, _: &[String]) -> Result<TokenRegistry> {
        let config = ScaleConfig {
            ratio: TypographyGenerator::preset_ratio("major-third")?,
            base: DimensionValue {
                value: 1.0,
                unit: "rem".into(),
            },
            steps: [
                ("caption".into(), -2.0),
                ("body".into(), 0.0),
                ("heading".into(), 2.0),
                ("display".into(), 3.0),
            ]
            .into(),
            font_family: None,
            font_weights: None,
            line_heights: Some(
                [
                    ("caption".into(), 1.4),
                    ("body".into(), 1.6),
                    ("heading".into(), 1.3),
                    ("display".into(), 1.1),
                ]
                .into(),
            ),
            viewports: Some(vec!["sm".into(), "md".into(), "lg".into()]),
            responsive: Some(
                [
                    ("sm".into(), 1.0),
                    ("md".into(), 1.067),
                    ("lg".into(), 1.15),
                ]
                .into(),
            ),
            breakpoints: None,
            step_responsive: None,
        };
        ScaleGenerator::new(config).generate()
    }

    fn name(&self) -> &'static str {
        "scale-generator"
    }
}
