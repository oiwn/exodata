use crate::components::learn::LearnPage;

pub mod astrometry;
pub mod imaging;
pub mod microlensing;
pub mod radial_velocity;
pub mod timing;
pub mod transit;

pub static PAGES: &[&LearnPage] = &[
    &transit::PAGE,
    &radial_velocity::PAGE,
    &microlensing::PAGE,
    &imaging::PAGE,
    &timing::PAGE,
    &astrometry::PAGE,
];

pub fn find_page(slug: &str) -> Option<&'static LearnPage> {
    PAGES.iter().copied().find(|page| page.slug == slug)
}
