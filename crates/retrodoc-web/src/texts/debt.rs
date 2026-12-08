//! The fixed text of the rows of the debt list, one value per language (WEB-77).

/// The fixed text of a row of the debt list (DBT-27, DBT-40).
#[derive(Debug)]
pub struct DebtRowTexts {
    /// Before the value of the priority, in the summary of its gauge.
    pub priority: &'static str,
    /// The action of an item that has a page and no form.
    pub open: &'static str,
    /// Above the list: how many of the items the filters keep are settled, out of how many (DRV-3).
    pub settled: fn(usize, usize) -> String,
}

impl DebtRowTexts {
    pub const ENGLISH: Self = Self {
        priority: "Priority",
        open: "Open",
        settled: |settled, all| format!("{settled} of {all} settled"),
    };

    pub const FRENCH: Self = Self {
        priority: "Priorité",
        open: "Ouvrir",
        settled: |settled, all| format!("{settled} sur {all} réglés"),
    };
}
