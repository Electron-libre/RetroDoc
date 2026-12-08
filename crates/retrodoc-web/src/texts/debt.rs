//! The fixed text of the rows of the debt list, one value per language (WEB-77).

/// The fixed text of a row of the debt list (DBT-27, DBT-40).
#[derive(Debug)]
pub struct DebtRowTexts {
    /// Before the value of the priority, in the summary of its gauge.
    pub priority: &'static str,
    /// The action of an item that has a page and no form.
    pub open: &'static str,
}

impl DebtRowTexts {
    pub const ENGLISH: Self = Self {
        priority: "Priority",
        open: "Open",
    };

    pub const FRENCH: Self = Self {
        priority: "Priorité",
        open: "Ouvrir",
    };
}
