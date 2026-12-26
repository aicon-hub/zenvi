//! Green Ledger: cloud estimate minus measured local use.
//!
//! Every value here is one of the formulas shown to the user in Settings.
//! Nothing is clamped: a negative saving is a real answer and is returned as a
//! negative number.

/// Where a number came from. Shown next to every figure in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provenance {
    /// Read from a device counter (battery current, RAPL energy).
    Measured,
    /// Derived from a power model or a sourced constant.
    Estimated,
}

/// Energy accounting for one run, in watt-hours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Energy {
    pub cloud_estimate_wh: f64,
    pub local_wh: f64,
    pub local_provenance: Provenance,
}

impl Energy {
    /// Electricity saving in Wh. Negative when local use costs more energy.
    pub fn saving_wh(&self) -> f64 {
        self.cloud_estimate_wh - self.local_wh
    }
}

/// Cloud energy a server would spend on the same output.
///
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

/// Local energy from a battery: `Wh = sum(current_a * voltage_v) * dt_s / 3600`.
pub fn local_energy_from_samples(samples: &[(f64, f64, f64)]) -> f64 {
    // (current_amps, voltage_volts, seconds_since_previous_sample)
    samples
        .iter()
        .map(|(a, v, dt)| a * v * dt / 3600.0)
        .sum()
}

/// Local energy from average package power.
pub fn local_energy_from_power(avg_power_w: f64, seconds: f64) -> f64 {
    avg_power_w * seconds / 3600.0
}

/// Water, in litres, from energy in Wh and a litres-per-kWh factor.
pub fn water_litres(energy_wh: f64, litres_per_kwh: f64) -> f64 {
    energy_wh / 1000.0 * litres_per_kwh
}

/// Water saving in litres. Negative when local water use is higher.
///
/// The cloud and the local side use different factors: datacentre cooling per
/// kWh, and the grid's water per kWh (which includes generation cooling).
pub fn water_saving_litres(
    cloud_wh: f64,
    local_wh: f64,
    datacentre_litres_per_kwh: f64,
    grid_litres_per_kwh: f64,
) -> f64 {
    water_litres(cloud_wh, datacentre_litres_per_kwh) - water_litres(local_wh, grid_litres_per_kwh)
}

/// What the same tokens would have cost on the cloud, in rupees.
///
/// `price_in` and `price_out` are rupees per one million tokens.
pub fn cloud_cost_inr(input_tokens: u64, output_tokens: u64, price_in: f64, price_out: f64) -> f64 {
    (input_tokens as f64 / 1_000_000.0) * price_in
        + (output_tokens as f64 / 1_000_000.0) * price_out
}

/// Local electricity cost in rupees. 1 unit = 1 kWh.
pub fn local_cost_inr(local_wh: f64, rupees_per_kwh: f64) -> f64 {
    local_wh / 1000.0 * rupees_per_kwh
}

/// Money saving in rupees. Negative when local is more expensive.
pub fn money_saving_inr(cloud_inr: f64, local_inr: f64) -> f64 {
    cloud_inr - local_inr
}

/// One line of the ledger as the UI renders it: value, unit, formula and
/// whether it is measured or estimated. The UI must show all four.
#[derive(Debug, Clone, PartialEq)]
pub struct LedgerLine {
    pub label: &'static str,
    pub value: f64,
    pub unit: &'static str,
    pub formula: &'static str,
    pub provenance: Provenance,
}

impl LedgerLine {
    pub fn render_value(&self) -> String {
        // Negative numbers keep their sign; nothing is clamped or hidden.
        match self.unit {
            "Wh" => format!("{:.2} Wh", self.value),
            "L" => format!("{:.3} L", self.value),
            "₹" => format!("₹{:.4}", self.value),
            _ => format!("{:.4}", self.value),
        }
    }

    pub fn is_saving(&self) -> bool {
        self.value > 0.0
    }
}

/// The three savings lines for one run, built from one set of inputs.
pub struct LedgerInputs {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub server_tokens_per_second: f64,
    pub server_power_w: f64,
    pub pue: f64,
    pub local_wh: f64,
    pub local_provenance: Provenance,
    pub datacentre_litres_per_kwh: f64,
    pub grid_litres_per_kwh: f64,
    pub rupees_per_kwh: f64,
    pub cloud_price_in_per_mtok: f64,
    pub cloud_price_out_per_mtok: f64,
}

pub fn ledger_lines(i: &LedgerInputs) -> Vec<LedgerLine> {
    let cloud_wh = cloud_energy_wh(
        i.output_tokens,
        i.server_tokens_per_second,
        i.server_power_w,
        i.pue,
    );
    let electricity = Energy {
        cloud_estimate_wh: cloud_wh,
        local_wh: i.local_wh,
        local_provenance: i.local_provenance,
    };
    let water = water_saving_litres(
        cloud_wh,
        i.local_wh,
        i.datacentre_litres_per_kwh,
        i.grid_litres_per_kwh,
    );
    let cloud_inr = cloud_cost_inr(
        i.input_tokens,
        i.output_tokens,
        i.cloud_price_in_per_mtok,
        i.cloud_price_out_per_mtok,
    );
    let local_inr = local_cost_inr(i.local_wh, i.rupees_per_kwh);
    let money = money_saving_inr(cloud_inr, local_inr);

    vec![
        LedgerLine {
            label: "Electricity",
            value: electricity.saving_wh(),
            unit: "Wh",
            formula: "(out_tok / server_tok_per_s) * server_W / 3600 * PUE - local_Wh",
            provenance: Provenance::Estimated,
        },
        LedgerLine {
            label: "Water",
            value: water,
            unit: "L",
            formula: "cloud_kWh * DC_L_per_kWh - local_kWh * grid_L_per_kWh",
            provenance: Provenance::Estimated,
        },
        LedgerLine {
            label: "Money",
            value: money,
            unit: "₹",
            formula: "(in_tok/1e6*price_in + out_tok/1e6*price_out) - local_kWh * ₹/kWh",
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
            server_tokens_per_second: 50.0,
            server_power_w: 400.0,
            pue: 1.5,
            local_wh: 2.0,
            local_provenance: Provenance::Measured,
            datacentre_litres_per_kwh: 1.8,
            grid_litres_per_kwh: 2.0,
            rupees_per_kwh: 8.0,
            cloud_price_in_per_mtok: 20.0,
            cloud_price_out_per_mtok: 80.0,
        }
    }

    #[test]
    fn cloud_energy_matches_hand_calculation() {
        // 500 tokens / 50 tok/s = 10 s; 400 W * 10 s = 4000 J = 1.1111 Wh; * 1.5 = 1.6667 Wh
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
        i.local_wh = 0.5; // local uses less than the 1.6667 Wh cloud estimate
        let lines = ledger_lines(&i);
        assert!(lines[0].value > 0.0);
        assert!(lines[0].is_saving());
    }

    #[test]
    fn cloud_cheaper_gives_negative_saving_and_keeps_the_sign() {
        let mut i = inputs();
        i.local_wh = 50.0; // a big local model on a power-hungry machine
        let lines = ledger_lines(&i);
        assert!(lines[0].value < 0.0, "electricity must be negative");
        assert!(!lines[0].is_saving());
        assert!(lines[0].render_value().starts_with('-'), "sign must survive rendering");
        assert!(lines[2].value < 0.0, "money must be negative too");
    }

    #[test]
    fn battery_samples_integrate_to_watt_hours() {
        // 2 A at 4 V for 1800 s = 4 Wh
        let wh = local_energy_from_samples(&[(2.0, 4.0, 1800.0)]);
        assert!((wh - 4.0).abs() < 1e-9, "got {wh}");
    }

    #[test]
    fn power_times_time_is_watt_hours() {
        assert!((local_energy_from_power(15.0, 240.0) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn money_uses_rupees_per_million_tokens() {
        // 1000 in at ₹20/Mtok = ₹0.02, 500 out at ₹80/Mtok = ₹0.04
        let inr = cloud_cost_inr(1000, 500, 20.0, 80.0);
        assert!((inr - 0.06).abs() < 1e-9, "got {inr}");
    }

    #[test]
    fn one_unit_is_one_kwh() {
        // 1000 Wh at ₹8/unit = ₹8
        assert!((local_cost_inr(1000.0, 8.0) - 8.0).abs() < 1e-9);
    }

    #[test]
    fn water_includes_generation() {
        // 1 kWh cloud at 1.8 L/kWh, 1 kWh local at 2.0 L/kWh
        assert!((water_saving_litres(1000.0, 1000.0, 1.8, 2.0) - (-0.2)).abs() < 1e-9);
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
        let lines = ledger_lines(&i);
        assert!(lines.iter().all(|l| l.value.is_finite()));
    }
}
