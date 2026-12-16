use crate::components::learn::LearnPage;

pub mod a;
pub mod b;
pub mod f;
pub mod g;
pub mod k;
pub mod m;
pub mod o;

pub static PAGES: &[&LearnPage] = &[
    &o::PAGE,
    &b::PAGE,
    &a::PAGE,
    &f::PAGE,
    &g::PAGE,
    &k::PAGE,
    &m::PAGE,
];

pub fn find_page(slug: &str) -> Option<&'static LearnPage> {
    PAGES.iter().copied().find(|page| page.slug == slug)
}

pub fn class_letter(slug: &str) -> &'static str {
    match slug {
        "o" => "O",
        "b" => "B",
        "a" => "A",
        "f" => "F",
        "g" => "G",
        "k" => "K",
        "m" => "M",
        _ => "?",
    }
}

pub fn temperature_range(slug: &str) -> &'static str {
    match slug {
        "o" => "> 30,000 K",
        "b" => "10,000–30,000 K",
        "a" => "7,500–10,000 K",
        "f" => "6,000–7,500 K",
        "g" => "5,200–6,000 K",
        "k" => "3,700–5,200 K",
        "m" => "2,400–3,700 K",
        _ => "",
    }
}
