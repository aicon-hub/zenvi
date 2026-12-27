//! The first run: what the app needs to know, what counts as done, and the one
//! decision that depends on the device.
//!
//! No drawing, no files, no device access. The interface asks this module what
//! step comes next and whether the answers are usable; it draws whatever it
//! likes around that. Keeping it here means a different interface asks the same
//! questions and cannot quietly skip one.

use crate::i18n;

/// How the app answers questions: on this device, or through a service the
/// person pays for with their own key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Everything on the device. The default, and the only mode that needs
    /// nothing from anyone.
    Local,
    /// A cloud service with the person's own key. Never chosen for them.
    Cloud,
}

impl Mode {
    pub fn key(self) -> &'static str {
        match self {
            Mode::Local => "local",
            Mode::Cloud => "cloud",
        }
    }

    pub fn from_key(key: &str) -> Option<Mode> {
        match key.trim() {
            "local" => Some(Mode::Local),
            "cloud" => Some(Mode::Cloud),
            _ => None,
        }
    }
}

/// The order the first run asks things in. The model comes after the mode,
/// because the mode decides whether a model is needed at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Language,
    Name,
    Country,
    Currency,
    Mode,
    Model,
    Done,
}

impl Step {
    pub fn key(self) -> &'static str {
        match self {
            Step::Language => "language",
            Step::Name => "name",
            Step::Country => "country",
            Step::Currency => "currency",
            Step::Mode => "mode",
            Step::Model => "model",
            Step::Done => "done",
        }
    }
}

/// Something the answers cannot be used without, said as a problem rather than
/// as a missing field, so the interface can show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The language is not one this build ships.
    UnknownLanguage(String),
    /// The country is not a two-letter code.
    UnknownCountry(String),
    /// The currency is not a three-letter code.
    UnknownCurrency(String),
    /// Cloud was chosen but there is no key for it yet.
    CloudWithoutKey,
}

impl Problem {
    /// What to show, in words a person reads once.
    pub fn message(&self) -> String {
        match self {
            Problem::UnknownLanguage(code) => format!("This build does not have the language \"{code}\"."),
            Problem::UnknownCountry(code) => format!("\"{code}\" is not a two-letter country code."),
            Problem::UnknownCurrency(code) => format!("\"{code}\" is not a three-letter currency code."),
            Problem::CloudWithoutKey => "Cloud needs your own API key before it can be chosen.".to_string(),
        }
    }
}

/// Whether a model fits the device, and what that answer rests on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    Fits,
    DoesNotFit,
    /// The device's memory could not be read. Nothing is claimed either way.
    Unknown,
}

/// Decides whether a model fits, given what it needs and what the device will
/// give a model.
///
/// `budget_mb` is `None` when the device's memory could not be read, and then
/// the answer is [`Fit::Unknown`] rather than a guess in either direction.
pub fn model_fit(needed_mb: u32, budget_mb: Option<u32>) -> Fit {
    match budget_mb {
        None => Fit::Unknown,
        Some(budget) if needed_mb <= budget => Fit::Fits,
        Some(_) => Fit::DoesNotFit,
    }
}

/// The answers, as given so far. Empty strings mean "not answered yet".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Onboarding {
    pub language: String,
    pub name: String,
    pub country: String,
    pub currency: String,
    pub mode: Option<Mode>,
    /// The model chosen for local mode, as its catalogue id.
    pub model: Option<String>,
}

impl Default for Onboarding {
    fn default() -> Self {
        // Nothing is pre-answered. A first run that starts with English already
        // chosen asks the language question and then ignores the answer, and a
        // person who reads Malayalam would have to notice and change it.
        Self {
            language: String::new(),
            name: String::new(),
            country: String::new(),
            currency: String::new(),
            mode: None,
            model: None,
        }
    }
}

impl Onboarding {
    /// The next thing to ask. The first unanswered question wins, so a person
    /// who goes back and clears an answer is asked it again rather than skipped.
    pub fn step(&self) -> Step {
        if i18n::by_code(&self.language).is_none() {
            return Step::Language;
        }
        if self.name.trim().is_empty() {
            return Step::Name;
        }
        if !is_country_code(&self.country) {
            return Step::Country;
        }
        if !is_currency_code(&self.currency) {
            return Step::Currency;
        }
        if self.mode.is_none() {
            return Step::Mode;
        }
        if self.mode == Some(Mode::Local) && self.model.is_none() {
            return Step::Model;
        }
        Step::Done
    }

    /// Everything wrong with the answers as they stand. Empty means usable.
    pub fn problems(&self) -> Vec<Problem> {
        let mut out = Vec::new();
        // An empty language is a question not yet asked, not a mistake.
        if !self.language.is_empty() && i18n::by_code(&self.language).is_none() {
            out.push(Problem::UnknownLanguage(self.language.clone()));
        }
        if !self.country.is_empty() && !is_country_code(&self.country) {
            out.push(Problem::UnknownCountry(self.country.clone()));
        }
        if !self.currency.is_empty() && !is_currency_code(&self.currency) {
            out.push(Problem::UnknownCurrency(self.currency.clone()));
        }
        out
    }

    /// True when every question has an answer that can be used.
    pub fn complete(&self) -> bool {
        self.step() == Step::Done && self.problems().is_empty()
    }

    /// Cloud is only allowed once a key exists. Kept separate from `problems`
    /// because a key is stored elsewhere and this module does not hold secrets.
    pub fn choose_mode(&mut self, mode: Mode, has_cloud_key: bool) -> Result<(), Problem> {
        if mode == Mode::Cloud && !has_cloud_key {
            return Err(Problem::CloudWithoutKey);
        }
        self.mode = Some(mode);
        Ok(())
    }

    /// The language's own name, for the interface to show once it is chosen.
    pub fn language_name(&self) -> &'static str {
        i18n::by_code(&self.language).map(|l| l.native_name).unwrap_or("English")
    }
}

fn is_country_code(code: &str) -> bool {
    let c = code.trim();
    c.len() == 2 && c.chars().all(|ch| ch.is_ascii_alphabetic())
}

fn is_currency_code(code: &str) -> bool {
    let c = code.trim();
    c.len() == 3 && c.chars().all(|ch| ch.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answered() -> Onboarding {
        Onboarding {
            language: "ml".to_string(),
            name: "Salman".to_string(),
            country: "IN".to_string(),
            currency: "INR".to_string(),
            mode: Some(Mode::Local),
            model: Some("qwen05".to_string()),
        }
    }

    #[test]
    fn a_fresh_first_run_asks_for_the_language_first() {
        let o = Onboarding::default();
        assert_eq!(o.step(), Step::Language, "nothing is pre-answered, so the language is asked first");
        assert!(!o.complete());
        assert!(o.problems().is_empty(), "an unanswered question is not a mistake");
    }

    #[test]
    fn the_steps_follow_the_answers_and_a_cleared_answer_is_asked_again() {
        let mut o = Onboarding::default();
        o.language = "ml".to_string();
        assert_eq!(o.step(), Step::Name);
        o.name = "Salman".to_string();
        assert_eq!(o.step(), Step::Country);
        o.country = "IN".to_string();
        assert_eq!(o.step(), Step::Currency);
        o.currency = "INR".to_string();
        assert_eq!(o.step(), Step::Mode);
        o.mode = Some(Mode::Local);
        assert_eq!(o.step(), Step::Model);
        o.model = Some("qwen05".to_string());
        assert_eq!(o.step(), Step::Done);
        assert!(o.complete());
        // Going back and clearing the name asks for it again rather than
        // skipping to the end.
        o.name.clear();
        assert_eq!(o.step(), Step::Name);
        assert!(!o.complete());
    }

    #[test]
    fn cloud_is_never_chosen_without_a_key() {
        let mut o = Onboarding::default();
        assert_eq!(o.choose_mode(Mode::Cloud, false), Err(Problem::CloudWithoutKey));
        assert_eq!(o.mode, None, "a refused choice does not become the answer");
        assert_eq!(o.choose_mode(Mode::Cloud, true), Ok(()));
        assert_eq!(o.mode, Some(Mode::Cloud));
        // Cloud needs no model, so the model question is not asked.
        o.language = "en".into();
        o.name = "S".into();
        o.country = "IN".into();
        o.currency = "INR".into();
        assert_eq!(o.step(), Step::Done);
        assert!(o.complete());
    }

    #[test]
    fn a_language_this_build_does_not_have_is_a_problem_not_a_fallback() {
        let mut o = answered();
        o.language = "xx".to_string();
        assert_eq!(o.problems(), vec![Problem::UnknownLanguage("xx".to_string())]);
        assert_eq!(o.step(), Step::Language);
        assert!(!o.complete());
        assert!(o.problems()[0].message().contains("xx"));
    }

    #[test]
    fn country_and_currency_are_checked_by_shape_and_empty_is_not_an_error_yet() {
        let mut o = answered();
        o.country = "India".to_string();
        o.currency = "rupees".to_string();
        let problems = o.problems();
        assert_eq!(problems.len(), 2);
        assert!(matches!(problems[0], Problem::UnknownCountry(_)));
        assert!(matches!(problems[1], Problem::UnknownCurrency(_)));
        // An empty answer is a question not yet asked, not a mistake.
        o.country.clear();
        o.currency.clear();
        assert!(o.problems().is_empty());
        assert_eq!(o.step(), Step::Country);
    }

    #[test]
    fn a_model_fit_is_unknown_when_the_device_cannot_say() {
        assert_eq!(model_fit(2100, Some(3600)), Fit::Fits);
        assert_eq!(model_fit(6500, Some(3600)), Fit::DoesNotFit);
        assert_eq!(model_fit(2100, None), Fit::Unknown, "an unreadable device is not a no");
    }

    #[test]
    fn the_language_name_comes_back_in_its_own_script() {
        let mut o = Onboarding::default();
        assert_eq!(o.language_name(), "English");
        o.language = "ml".to_string();
        assert_eq!(o.language_name(), "മലയാളം");
    }
}
