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
- Registering the Noto fonts with `.font(...)` did not change the rendering on
  the first attempt, so glyph fallback is unresolved. Next step is to register
  them as a named family and set it on the text, then look again.
