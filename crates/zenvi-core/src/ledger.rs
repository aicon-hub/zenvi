//! Green Ledger: cloud estimate minus local use, in the user's currency.
//!
//! Every value here is one of the formulas shown to the user in Settings.
//! A value that cannot be computed from reliable data is `Unknown` with a
//! reason, and the UI renders that instead of a zero.

/// Where a number came from. Shown next to every figure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provenance {
    /// Read from a device counter (battery current, RAPL energy).
    Measured,
    /// Derived from a power model or a sourced constant.
    Estimated,
    /// No reliable input for this figure.
    Unknown,
}

/// A computed figure, or the reason it cannot be computed.
#[derive(Debug, Clone, PartialEq)]
pub enum Figure {
    Known(f64),
    Unknown(&'static str),
}

impl Figure {
    pub fn value(&self) -> Option<f64> {
        match self {
            Figure::Known(v) => Some(*v),
            Figure::Unknown(_) => None,
        }
    }
}

/// Grouping style for money. Indian grouping is 2,2,3; most others are 3,3,3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grouping {
    Western,
    Indian,
}

/// How money is written for the user's locale.
#[derive(Debug, Clone, PartialEq)]
pub struct MoneyFormat {
    pub currency_symbol: String,
    pub grouping: Grouping,
    pub decimal_separator: char,
    pub group_separator: char,
    pub decimals: usize,
}

impl MoneyFormat {
    pub fn for_locale(locale: &str, currency: &str) -> MoneyFormat {
        let symbol = match currency {
            "INR" => "₹",
            "USD" => "$",
            "EUR" => "€",
            "GBP" => "£",
            "JPY" => "¥",
            "AED" => "د.إ",
            "SAR" => "﷼",
            _ => "",
        };
        let indian = currency == "INR" || locale.ends_with("-IN") || locale.ends_with("_IN");
        let decimal_separator = if locale.starts_with("de")
            || locale.starts_with("fr")
            || locale.starts_with("es")
            || locale.starts_with("it")
            || locale.starts_with("pt")
            || locale.starts_with("ru")
        {
            ','
        } else {
            '.'
        };
        let group_separator = if decimal_separator == ',' { '.' } else { ',' };
        MoneyFormat {
            currency_symbol: symbol.to_string(),
            grouping: if indian { Grouping::Indian } else { Grouping::Western },
            decimal_separator,
            group_separator,
            decimals: if currency == "JPY" { 0 } else { 2 },
        }
    }
}

/// Formats an amount with the locale's grouping and separators.
///
/// The sign is kept: a negative saving is written as a negative number.
pub fn format_money(amount: f64, fmt: &MoneyFormat) -> String {
    let negative = amount < 0.0;
    let abs = amount.abs();
    let scaled = format!("{:.*}", fmt.decimals, abs);
    let (int_part, frac_part) = match scaled.split_once('.') {
        Some((i, f)) => (i.to_string(), Some(f.to_string())),
        None => (scaled, None),
    };

    let grouped = match fmt.grouping {
        Grouping::Western => group_western(&int_part, fmt.group_separator),
        Grouping::Indian => group_indian(&int_part, fmt.group_separator),
    };

    let mut out = String::new();
    if negative {
        out.push('-');
    }
    out.push_str(&fmt.currency_symbol);
    out.push_str(&grouped);
    if let Some(f) = frac_part {
        out.push(fmt.decimal_separator);
        out.push_str(&f);
    }
    out
}

fn group_western(digits: &str, sep: char) -> String {
    let chars: Vec<char> = digits.chars().collect();
    let mut out = String::new();
    for (i, c) in chars.iter().enumerate() {
        if i > 0 && (chars.len() - i) % 3 == 0 {
            out.push(sep);
        }
        out.push(*c);
    }
    out
}

fn group_indian(digits: &str, sep: char) -> String {
    let chars: Vec<char> = digits.chars().collect();
    if chars.len() <= 3 {
        return digits.to_string();
    }
    let mut out = String::new();
    let head = chars.len() - 3;
    for (i, c) in chars[..head].iter().enumerate() {
        if i > 0 && (head - i) % 2 == 0 {
            out.push(sep);
        }
        out.push(*c);
    }
    out.push(sep);
    for c in &chars[head..] {
        out.push(*c);
    }
    out
}

/// Inputs for one ledger calculation. `None` means "no reliable figure",
/// which renders as unknown rather than zero.
#[derive(Debug, Clone)]
pub struct LedgerInputs {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub server_tokens_per_second: Option<f64>,
    pub server_power_w: Option<f64>,
    pub pue: Option<f64>,
    pub local_wh: Option<f64>,
    pub local_provenance: Provenance,
    pub datacentre_litres_per_kwh: Option<f64>,
    pub grid_litres_per_kwh: Option<f64>,
    pub rupees_per_kwh: Option<f64>,
    pub cloud_price_in_per_mtok: Option<f64>,
    pub cloud_price_out_per_mtok: Option<f64>,
    pub money: MoneyFormat,
}

/// Cloud energy a server would spend on the same output.
/// `Wh = (output_tokens / tokens_per_second) * server_power_w / 3600 * pue`
pub fn cloud_energy_wh(
    output_tokens: u64,
    tokens_per_second: f64,
    server_power_w: f64,
    pue: f64,
) -> f64 {
    if tokens_per_second <= 0.0 || !tokens_per_second.is_finite() {
        return 0.0;
    }
    (output_tokens as f64 / tokens_per_second) * server_power_w / 3600.0 * pue
}

/// Local energy from battery samples: `sum(current_a * voltage_v) * dt_s / 3600`.
pub fn local_energy_from_samples(samples: &[(f64, f64, f64)]) -> f64 {
    samples.iter().map(|(a, v, dt)| a * v * dt / 3600.0).sum()
}

/// Local energy from average package power over a duration.
pub fn local_energy_from_power(avg_power_w: f64, seconds: f64) -> f64 {
    avg_power_w * seconds / 3600.0
}

/// Water in litres from energy in Wh and a litres-per-kWh factor.
pub fn water_litres(energy_wh: f64, litres_per_kwh: f64) -> f64 {
    energy_wh / 1000.0 * litres_per_kwh
}

/// What the same tokens would have cost on the cloud, in the user's currency.
/// `price_in` and `price_out` are per one million tokens.
pub fn cloud_cost(input_tokens: u64, output_tokens: u64, price_in: f64, price_out: f64) -> f64 {
    (input_tokens as f64 / 1_000_000.0) * price_in + (output_tokens as f64 / 1_000_000.0) * price_out
}

/// Local electricity cost. 1 unit = 1 kWh.
pub fn local_cost(local_wh: f64, price_per_kwh: f64) -> f64 {
    local_wh / 1000.0 * price_per_kwh
}

/// One line of the ledger as the UI renders it.
#[derive(Debug, Clone, PartialEq)]
pub struct LedgerLine {
    pub label: &'static str,
    pub figure: Figure,
    pub unit: &'static str,
    pub formula: &'static str,
    pub provenance: Provenance,
}

impl LedgerLine {
    /// The text the tile shows. Unknown states carry their reason.
    pub fn render(&self) -> String {
        match &self.figure {
            Figure::Unknown(reason) => format!("unknown ({reason})"),
            Figure::Known(v) => match self.unit {
                "Wh" => format!("{v:.2} Wh"),
                "L" => format!("{v:.3} L"),
                "money" => format_money(*v, &MoneyFormat::for_locale("en-US", "USD")),
                _ => format!("{v:.4}"),
            },
        }
    }

    /// Money lines render with the user's own format.
    pub fn render_money(&self, fmt: &MoneyFormat) -> String {
        match &self.figure {
            Figure::Unknown(reason) => format!("unknown ({reason})"),
            Figure::Known(v) => format_money(*v, fmt),
        }
    }

    pub fn is_saving(&self) -> Option<bool> {
        self.figure.value().map(|v| v > 0.0)
    }
}

fn require(value: Option<f64>, reason: &'static str) -> Result<f64, Figure> {
    match value {
        Some(v) if v.is_finite() => Ok(v),
        _ => Err(Figure::Unknown(reason)),
    }
}

/// Builds the three savings lines for one run.
pub fn ledger_lines(i: &LedgerInputs) -> Vec<LedgerLine> {
    let cloud_wh = (|| -> Result<f64, Figure> {
        let tps = require(i.server_tokens_per_second, "no server speed set")?;
        let power = require(i.server_power_w, "no server power set")?;
        let pue = require(i.pue, "no PUE set")?;
        Ok(cloud_energy_wh(i.output_tokens, tps, power, pue))
    })();

    let electricity = match (cloud_wh.clone(), i.local_wh) {
        (Ok(cloud), Some(local)) => Figure::Known(cloud - local),
        (Err(f), _) => f,
        (_, None) => Figure::Unknown("no local energy measurement"),
    };

    let water = (|| -> Result<f64, Figure> {
        let cloud = cloud_wh.clone()?;
        let local = require(i.local_wh, "no local energy measurement")?;
        let dc = require(i.datacentre_litres_per_kwh, "no data-centre water figure")?;
        let grid = require(i.grid_litres_per_kwh, "no grid water figure for this country")?;
        Ok(water_litres(cloud, dc) - water_litres(local, grid))
    })()
    .map(Figure::Known)
    .unwrap_or_else(|f| f);

    let money = (|| -> Result<f64, Figure> {
        let local = require(i.local_wh, "no local energy measurement")?;
        let tariff = require(i.rupees_per_kwh, "no electricity tariff set")?;
        let price_in = require(i.cloud_price_in_per_mtok, "no API input price set")?;
        let price_out = require(i.cloud_price_out_per_mtok, "no API output price set")?;
        let cloud = cloud_cost(i.input_tokens, i.output_tokens, price_in, price_out);
        Ok(cloud - local_cost(local, tariff))
    })()
    .map(Figure::Known)
    .unwrap_or_else(|f| f);

    vec![
        LedgerLine {
            label: "Electricity",
            figure: electricity,
            unit: "Wh",
            formula: "(out_tok / server_tok_per_s) * server_W / 3600 * PUE - local_Wh",
            provenance: i.local_provenance,
        },
        LedgerLine {
            label: "Water",
            figure: water,
            unit: "L",
            formula: "cloud_kWh * DC_L_per_kWh - local_kWh * grid_L_per_kWh",
            provenance: Provenance::Estimated,
        },
        LedgerLine {
            label: "Money",
            figure: money,
            unit: "money",
            formula: "(in_tok/1e6*price_in + out_tok/1e6*price_out) - local_kWh * tariff",
            provenance: i.local_provenance,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> LedgerInputs {
        LedgerInputs {
            input_tokens: 1000,
            output_tokens: 500,
            server_tokens_per_second: Some(50.0),
            server_power_w: Some(400.0),
            pue: Some(1.5),
            local_wh: Some(2.0),
            local_provenance: Provenance::Measured,
            datacentre_litres_per_kwh: Some(1.8),
            grid_litres_per_kwh: Some(2.0),
            rupees_per_kwh: Some(8.0),
            cloud_price_in_per_mtok: Some(20.0),
            cloud_price_out_per_mtok: Some(80.0),
            money: MoneyFormat::for_locale("en-IN", "INR"),
        }
    }

    fn known(line: &LedgerLine) -> f64 {
        line.figure.value().expect("expected a known figure")
    }

    #[test]
    fn cloud_energy_matches_hand_calculation() {
        // 500 tokens / 50 tok/s = 10 s; 400 W * 10 s = 1.1111 Wh; * 1.5 = 1.6667 Wh
        let wh = cloud_energy_wh(500, 50.0, 400.0, 1.5);
        assert!((wh - 1.666_666_7).abs() < 1e-5, "got {wh}");
    }

    #[test]
    fn zero_tokens_is_zero_energy() {
        assert_eq!(cloud_energy_wh(0, 50.0, 400.0, 1.5), 0.0);
    }

    #[test]
    fn local_cheaper_gives_positive_saving() {
        let mut i = inputs();
        i.local_wh = Some(0.5);
        let lines = ledger_lines(&i);
        assert!(known(&lines[0]) > 0.0);
        assert_eq!(lines[0].is_saving(), Some(true));
    }

    #[test]
    fn cloud_cheaper_gives_negative_saving_with_the_sign_kept() {
        let mut i = inputs();
        i.local_wh = Some(50.0);
        let lines = ledger_lines(&i);
        assert!(known(&lines[0]) < 0.0);
        assert_eq!(lines[0].is_saving(), Some(false));
        let money = lines[2].render_money(&i.money);
        assert!(money.starts_with('-'), "sign lost: {money}");
    }

    #[test]
    fn battery_samples_integrate_to_watt_hours() {
        let wh = local_energy_from_samples(&[(2.0, 4.0, 1800.0)]);
        assert!((wh - 4.0).abs() < 1e-9, "got {wh}");
    }

    #[test]
    fn power_times_time_is_watt_hours() {
        assert!((local_energy_from_power(15.0, 240.0) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn money_uses_price_per_million_tokens() {
        assert!((cloud_cost(1000, 500, 20.0, 80.0) - 0.06).abs() < 1e-9);
    }

    #[test]
    fn one_unit_is_one_kwh() {
        assert!((local_cost(1000.0, 8.0) - 8.0).abs() < 1e-9);
    }

    #[test]
    fn water_uses_different_factors_on_each_side() {
        let cloud = water_litres(1000.0, 1.8);
        let local = water_litres(1000.0, 2.0);
        assert!((cloud - local - (-0.2)).abs() < 1e-9);
    }

    #[test]
    fn missing_grid_water_renders_unknown_not_zero() {
        let mut i = inputs();
        i.grid_litres_per_kwh = None;
        let lines = ledger_lines(&i);
        assert!(matches!(lines[1].figure, Figure::Unknown(_)));
        assert!(lines[1].render().starts_with("unknown"));
        assert!(lines[1].render().contains("no grid water figure"));
        assert_eq!(lines[1].is_saving(), None);
    }

    #[test]
    fn missing_local_energy_makes_every_line_unknown() {
        let mut i = inputs();
        i.local_wh = None;
        let lines = ledger_lines(&i);
        for line in &lines {
            assert!(matches!(line.figure, Figure::Unknown(_)), "{} was known", line.label);
        }
    }

    #[test]
    fn every_line_shows_a_formula_and_unit() {
        for line in ledger_lines(&inputs()) {
            assert!(!line.formula.is_empty());
            assert!(!line.unit.is_empty());
        }
    }

    #[test]
    fn zero_token_run_is_not_a_divide_by_zero() {
        let mut i = inputs();
        i.input_tokens = 0;
        i.output_tokens = 0;
        for line in ledger_lines(&i) {
            if let Some(v) = line.figure.value() {
                assert!(v.is_finite());
            }
        }
    }

    #[test]
    fn indian_grouping_is_used_for_rupees() {
        let fmt = MoneyFormat::for_locale("en-IN", "INR");
        assert_eq!(format_money(1234567.5, &fmt), "₹12,34,567.50");
        assert_eq!(format_money(-1234.5, &fmt), "-₹1,234.50");
    }

    #[test]
    fn western_grouping_and_comma_decimal_for_german_locale() {
        let usd = MoneyFormat::for_locale("en-US", "USD");
        assert_eq!(format_money(1234567.5, &usd), "$1,234,567.50");
        let eur = MoneyFormat::for_locale("de-DE", "EUR");
        assert_eq!(format_money(1234567.5, &eur), "€1.234.567,50");
    }

    #[test]
    fn jpy_has_no_decimals() {
        let jpy = MoneyFormat::for_locale("ja-JP", "JPY");
        assert_eq!(format_money(1234.0, &jpy), "¥1,234");
    }
}
