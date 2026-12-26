//! Script spike: can iced render the languages Zenvi needs, including RTL?
//!
//! This is a throwaway app whose only job is to produce a window that can be
//! inspected as pixels. It is not part of the product.

use iced::widget::{column, text};
use iced::{Element, Font, Length, Task};

fn main() -> iced::Result {
    iced::application("Zenvi script spike", update, view)
        .font(include_bytes!("../NotoSansMalayalam.ttf").as_slice())
        .font(include_bytes!("../NotoSansArabic.ttf").as_slice())
        .font(include_bytes!("../NotoSansHebrew.ttf").as_slice())
        .font(include_bytes!("../NotoSansDevanagari.ttf").as_slice())
        .window_size((520.0, 700.0))
        .run()
}

#[derive(Debug, Clone, Copy, Default)]
struct State {
    font: usize,
}

const SAMPLE: &[(&str, &str)] = &[
    ("English", "The quick brown fox jumps over the lazy dog."),
    ("Malayalam", "മലയാളം എഴുത്ത് ഇവിടെ പരിശോധിക്കുന്നു. 1234"),
    ("Arabic", "الذكاء الاصطناعي على جهازك. 1234"),
    ("Hebrew", "בינה מלאכותית במכשיר שלך. 1234"),
    ("Devanagari", "हिन्दी लिखावट यहाँ जाँची जा रही है।"),
    ("Mixed", "Ask Zenvi / സെൻവി / زنفي / זנוי"),
];

fn update(state: &mut State, message: usize) -> Task<usize> {
    state.font = message;
    Task::none()
}

fn view(state: &State) -> Element<'_, usize> {
    let _ = state;
    let mut col = column![text("Script spike").size(22)].spacing(10).padding(16);
    for (name, sample) in SAMPLE {
        col = col
            .push(text(*name).size(13))
            .push(text(*sample).size(20).font(Font::default()).width(Length::Fill));
    }
    col.into()
}
