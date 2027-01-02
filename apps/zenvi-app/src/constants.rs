//! The numbers the Green Ledger needs and only a person can supply.
//!
//! Six constants and two prices, kept in the same sealed file as the rest of
//! the app's data. Nothing here is guessed: a value that has not been entered is
//! absent, and the ledger says what it is missing rather than filling in a
//! default that would look like a measurement.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::sealed::{escape, unescape, SealedFile};

const DATA_FILE: &str = "constants.bin";

/// The inputs, in the order they are asked for. The name is what is stored; the
/// label and unit are what the screen shows. These labels are English on
/// purpose: they are the names of the figures in the formula above them, and
/// inventing translations for "PUE" would be worse than leaving them.
pub const FIELDS: &[(&str, &str, &str)] = &[
    ("server_tps", "Server speed", "tokens/s"),
    ("server_w", "Server power", "W"),
    ("pue", "PUE", "times"),
    ("dc_l_per_kwh", "Data-centre water", "L/kWh"),
    ("grid_l_per_kwh", "Grid water", "L/kWh"),
    ("tariff", "Electricity price", "per kWh"),
    ("api_in", "API input price", "per million tokens"),
    ("api_out", "API output price", "per million tokens"),
];

pub struct Constants {
    values: BTreeMap<String, f64>,
    file: SealedFile,
}

impl Constants {
    pub fn open(dir: &Path) -> Result<Constants, String> {
        let file = SealedFile::open(dir, DATA_FILE)?;
        let mut values = BTreeMap::new();
        for line in file.read_lines()? {
            let mut parts = line.splitn(2, '\t');
            let (Some(name), Some(value)) = (parts.next(), parts.next()) else {
                continue;
            };
            if let Ok(v) = unescape(value).trim().parse::<f64>() {
                if v.is_finite() {
                    values.insert(name.to_string(), v);
                }
            }
        }
        Ok(Constants { values, file })
    }

    pub fn get(&self, name: &str) -> Option<f64> {
        self.values.get(name).copied()
    }

    /// Sets one value, or clears it when the text is empty or not a number.
    /// Returns what it did, so the screen can say so.
    pub fn set(&mut self, name: &str, text: &str) -> Result<(), String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            self.values.remove(name);
            return self.save();
        }
        let value = trimmed
            .parse::<f64>()
            .map_err(|_| "That is not a number.".to_string())?;
        if !value.is_finite() || value < 0.0 {
            return Err("That has to be a number of zero or more.".to_string());
        }
        self.values.insert(name.to_string(), value);
        self.save()
    }

    /// Removes every figure and writes the empty file.
    pub fn clear(&mut self) -> Result<(), String> {
        self.values.clear();
        self.save()
    }

    fn save(&self) -> Result<(), String> {
        let lines: Vec<String> = self
            .values
            .iter()
            .map(|(name, value)| format!("{}\t{}", name, escape(&value.to_string())))
            .collect();
        self.file.write_lines(&lines)
    }
}

/// The folder a caller asked for, kept so a test can name it.
pub type Dir = PathBuf;

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-constants-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_value_survives_a_reopen() {
        let d = dir("reopen");
        {
            let mut c = Constants::open(&d).unwrap();
            c.set("pue", "1.2").unwrap();
            c.set("tariff", "8.5").unwrap();
        }
        let c = Constants::open(&d).unwrap();
        assert_eq!(c.get("pue"), Some(1.2));
        assert_eq!(c.get("tariff"), Some(8.5));
        assert_eq!(c.get("server_w"), None);
    }

    #[test]
    fn an_empty_field_clears_the_value() {
        let d = dir("clear");
        let mut c = Constants::open(&d).unwrap();
        c.set("pue", "1.2").unwrap();
        c.set("pue", "   ").unwrap();
        assert_eq!(Constants::open(&d).unwrap().get("pue"), None);
    }

    #[test]
    fn text_that_is_not_a_number_is_refused_and_keeps_the_old_value() {
        let d = dir("bad");
        let mut c = Constants::open(&d).unwrap();
        c.set("pue", "1.2").unwrap();
        assert!(c.set("pue", "about one").is_err());
        assert_eq!(Constants::open(&d).unwrap().get("pue"), Some(1.2));
    }

    #[test]
    fn a_negative_number_is_refused() {
        let d = dir("negative");
        let mut c = Constants::open(&d).unwrap();
        assert!(c.set("server_w", "-5").is_err());
        assert_eq!(c.get("server_w"), None);
    }
}
