# Green Ledger — hand-checked cases

The arithmetic a person can redo with a calculator. The tests in
`crates/zenvi-core/src/ledger.rs` assert these numbers.

## Case 1 — local model cheaper than the cloud
- 500 output tokens at 50 tokens/s on the server = 10 s of server time.
- 400 W × 10 s = 4000 J = 1.1111 Wh; × PUE 1.5 = 1.6667 Wh cloud estimate.
- Local measured 0.5 Wh.
- Electricity = 1.6667 − 0.5 = **+1.1667 Wh**.
- Water: cloud 0.0016667 kWh × 1.8 L/kWh = 0.003 L; local 0.0005 kWh × 2.0 L/kWh = 0.001 L → **+0.002 L**.
- Money: 1000 input × ₹20 per million = ₹0.02; 500 output × ₹80 per million = ₹0.04; cloud ₹0.06. Local 0.0005 kWh × ₹8 = ₹0.004. Saving **+₹0.056**.

## Case 2 — a big local model on a power-hungry machine
- Same cloud estimate 1.6667 Wh, local 50 Wh.
- Electricity = 1.6667 − 50 = **−48.33 Wh**, shown with the minus sign.
- Money: cloud ₹0.06, local 0.05 kWh × ₹8 = ₹0.40 → **−₹0.34**, also negative.

## Case 3 — no grid water figure for the country
- The water tile reads **unknown (no grid water figure for this country)**.
- It is not zero and not blank, and `is_saving` returns nothing rather than "no saving".

## Case 4 — no local energy measurement
- All three tiles read unknown. The reason is different for each.

## Case 5 — formatting
- ₹12,34,567.50 uses Indian grouping; -₹1,234.50 keeps the sign.
- $1,234,567.50 and €1.234.567,50 use their own separators.
- ¥1,234 has no decimals.
