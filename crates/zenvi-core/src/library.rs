//! What the model list offers for a given device, and why.
//!
//! The catalogue says what exists. This says what a particular device can do
//! with each entry: use it because it is already here, download it because it
//! fits, or leave it alone because it does not. The interface draws the answer;
//! the answer itself is decided here so two interfaces cannot disagree about
//! whether a model fits.

use crate::models::{Licence, ModelEntry, CATALOGUE};
use crate::onboarding::{model_fit, Fit};

/// What the person can do with a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// The file is on this device already.
    Use,
    /// It fits, or its fit is unknown, so it can be fetched.
    Download,
    /// It needs more memory than this device will give a model.
    Blocked,
}

/// One line of the list, as data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: &'static str,
    pub family: &'static str,
    pub params_b: u32,
    pub quant: &'static str,
    pub bytes: u64,
    pub needed_mb: u32,
    pub licence: &'static str,
    pub on_disk: bool,
    pub fit: Fit,
    /// What the memory figure was, so a blocked row can say what it compared.
    pub budget_mb: Option<u32>,
    pub action: Action,
}

impl Row {
    /// True when this row can be used or fetched without asking about memory.
    pub fn is_actionable(&self) -> bool {
        self.action != Action::Blocked
    }

    /// The reason a blocked row is blocked, with both figures, or `None` when
    /// it is not blocked. A verdict without figures cannot be checked.
    pub fn blocked_because(&self) -> Option<String> {
        if self.action != Action::Blocked {
            return None;
        }
        match self.budget_mb {
            Some(budget) => Some(format!("needs {} MB, this device allows {} MB", self.needed_mb, budget)),
            // Blocked only ever comes from a real budget, so this is unreachable
            // in practice; saying so is better than inventing a number.
            None => Some(format!("needs {} MB", self.needed_mb)),
        }
    }
}

/// The licence as it is written on the row. A model whose weights carry their own
/// terms shows those terms rather than the word "Custom".
pub fn licence_name(licence: Licence) -> &'static str {
    match licence {
        Licence::Apache2 => "Apache-2.0",
        Licence::Mit => "MIT",
        Licence::Custom(name) => name,
    }
}

/// Decides one row.
pub fn row_for(entry: &'static ModelEntry, on_disk: bool, budget_mb: Option<u32>) -> Row {
    let fit = model_fit(entry.ram_needed_mb, budget_mb);
    let action = if on_disk {
        Action::Use
    } else if fit == Fit::DoesNotFit {
        Action::Blocked
    } else {
        Action::Download
    };
    Row {
        id: entry.id,
        family: entry.family,
        params_b: entry.params_b as u32,
        quant: entry.quant,
        bytes: entry.total_bytes(),
        needed_mb: entry.ram_needed_mb,
        licence: licence_name(entry.licence),
        on_disk,
        fit,
        budget_mb,
        action,
    }
}

/// Every row the list shows, given what is on disk and what the device allows.
///
/// `on_disk` is asked as a function rather than as a set so the caller decides
/// where the files live and this module never touches the filesystem.
pub fn rows(budget_mb: Option<u32>, on_disk: impl Fn(&ModelEntry) -> bool) -> Vec<Row> {
    CATALOGUE.iter().map(|e| row_for(e, on_disk(e), budget_mb)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry() -> &'static ModelEntry {
        &CATALOGUE[0]
    }

    #[test]
    fn a_file_that_is_here_can_be_used_whatever_the_memory_says() {
        let e = entry();
        let row = row_for(e, true, Some(1));
        assert_eq!(row.action, Action::Use);
        assert!(row.is_actionable());
        assert!(row.blocked_because().is_none());
    }

    #[test]
    fn a_model_that_fits_can_be_fetched() {
        let e = entry();
        let row = row_for(e, false, Some(e.ram_needed_mb + 100));
        assert_eq!(row.fit, Fit::Fits);
        assert_eq!(row.action, Action::Download);
    }

    #[test]
    fn a_model_that_does_not_fit_is_blocked_and_says_what_it_compared() {
        let e = entry();
        let budget = e.ram_needed_mb - 1;
        let row = row_for(e, false, Some(budget));
        assert_eq!(row.fit, Fit::DoesNotFit);
        assert_eq!(row.action, Action::Blocked);
        assert!(!row.is_actionable());
        let why = row.blocked_because().unwrap();
        assert!(why.contains(&e.ram_needed_mb.to_string()), "the need is shown: {why}");
        assert!(why.contains(&budget.to_string()), "the budget is shown: {why}");
    }

    #[test]
    fn an_unreadable_device_offers_the_download_and_claims_nothing() {
        let e = entry();
        let row = row_for(e, false, None);
        assert_eq!(row.fit, Fit::Unknown, "unknown memory is not a no");
        assert_eq!(row.action, Action::Download);
        assert!(row.budget_mb.is_none());
    }

    #[test]
    fn every_catalogue_entry_becomes_a_row_with_its_licence() {
        let rows = rows(Some(2048), |_| false);
        assert_eq!(rows.len(), CATALOGUE.len());
        for row in &rows {
            assert!(!row.id.is_empty());
            assert!(!row.licence.is_empty(), "{} has no licence on its row", row.id);
            assert!(row.bytes > 0);
        }
    }
}
