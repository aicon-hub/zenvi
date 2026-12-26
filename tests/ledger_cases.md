# Green Ledger — hand-checked cases

Each case is arithmetic a person can redo with a calculator. The Rust tests in
`crates/zenvi-core/src/ledger.rs` assert exactly these numbers.

## Case 1 — a 1B model on the phone, cloud would have been used
- Output tokens 500, server 50 tok/s → 10 s of server time.
- Server power 400 W, PUE 1.5 → 400 × 10 = 4000 J = 1.1111 Wh; × 1.5 = **1.6667 Wh** cloud estimate.
- Local measured 0.5 Wh.
- Electricity saving = 1.6667 − 0.5 = **+1.1667 Wh**.
- Water: cloud 1.6667 Wh = 0.0016667 kWh × 1.8 L/kWh = 0.003 L; local 0.5 Wh = 0.0005 kWh × 2.0 L/kWh = 0.001 L → **+0.002 L**.
- Money: 1000 in × ₹20/1M = ₹0.02; 500 out × ₹80/1M = ₹0.04 → ₹0.06 cloud. Local 0.5 Wh = 0.0005 kWh × ₹8 = ₹0.004. Saving = **+₹0.056**.

## Case 2 — a big local model on a power-hungry machine (must go negative)
- Same cloud estimate 1.6667 Wh, local 50 Wh.
- Electricity saving = 1.6667 − 50 = **−48.33 Wh** (shown with the minus sign).
- Money: cloud ₹0.06, local 0.05 kWh × ₹8 = ₹0.40 → **−₹0.34**.

## Case 3 — no sensor data
- Local energy unavailable: the line is marked *estimated* and the tile says so; the arithmetic still runs on the estimate.
