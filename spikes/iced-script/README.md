# iced script spike

Throwaway app that renders the languages Zenvi must support, so the result can be
inspected as pixels instead of assumed. It is not part of the product.

Run:

```
cargo run --release
```

Status, 2026-12-26:

- Default fonts: Latin renders; Malayalam, Arabic, Hebrew and Devanagari show as
  empty boxes.
- Arabic and Hebrew are laid out **right to left, in the correct order**, which
  egui does not do. That is the reason this spike exists.
- Registering the Noto fonts with `.font(...)` did not change the rendering.
- A second attempt set each sample's font family explicitly, using the family
  names read from the font files ("Noto Sans Malayalam" and so on). The build
  did not finish inside the time available, so no binary from that attempt was
  ever run. **Unresolved, and not claimed either way.**
- Next attempt: build to completion, run, and compare the pixels. If glyphs
  still fail, iced is out and the text pipeline question goes back to the plan.
