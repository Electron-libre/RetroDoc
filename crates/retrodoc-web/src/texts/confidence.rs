//! The fixed text of the levels of confidence and their legend (WIT-30).

/// The names of the three levels of a confidence badge, and the legend that bounds them.
#[derive(Debug)]
pub struct ConfidenceTexts {
    /// Low, medium, high.
    pub levels: [&'static str; 3],
    /// The legend at the foot of every page.
    pub legend: &'static str,
    /// The bounds the badges of the legend show, low, medium, high.
    pub bounds: [&'static str; 3],
}

impl ConfidenceTexts {
    pub const ENGLISH: Self = Self {
        levels: ["low confidence", "medium confidence", "high confidence"],
        legend: "Confidence: low under 50 %, medium under 80 %, high from 80 %.",
        bounds: ["< 50 %", "< 80 %", "≥ 80 %"],
    };

    pub const FRENCH: Self = Self {
        levels: ["confiance basse", "confiance moyenne", "confiance haute"],
        legend: "Confiance : basse sous 50 %, moyenne sous 80 %, haute à partir de 80 %.",
        bounds: ["< 50 %", "< 80 %", "≥ 80 %"],
    };
}

#[cfg(test)]
mod tests {
    use super::ConfidenceTexts;
    use crate::view::HIGH_CONFIDENCE;
    use retrodoc_core::model::LOW_CONFIDENCE_THRESHOLD;

    // spec: WIT-30 (internal: the bounds the legend writes are those the badges apply)
    #[test]
    fn the_legend_names_the_bounds_of_the_levels() {
        for texts in [ConfidenceTexts::ENGLISH, ConfidenceTexts::FRENCH] {
            for bound in [LOW_CONFIDENCE_THRESHOLD, HIGH_CONFIDENCE] {
                let percent = format!("{:.0} %", bound * 100.0);
                assert!(
                    texts.legend.contains(&percent),
                    "{percent} in {}",
                    texts.legend
                );
                assert!(
                    texts.bounds.iter().any(|b| b.contains(&percent)),
                    "{percent} in {:?}",
                    texts.bounds
                );
            }
        }
    }
}
