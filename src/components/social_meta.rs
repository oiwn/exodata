use leptos::prelude::*;
use leptos_meta::Meta;

use crate::metadata_helpers::canonical_url;

/// Open Graph and Twitter card metadata for link previews.
#[component]
pub fn SocialMeta(
    #[prop(into)] title: String,
    #[prop(into)] description: String,
    path: &'static str,
) -> impl IntoView {
    let url = canonical_url(path);

    view! {
        <Meta property="og:title" content=title.clone()/>
        <Meta property="og:description" content=description.clone()/>
        <Meta property="og:type" content="article"/>
        <Meta property="og:url" content=url/>
        <Meta name="twitter:card" content="summary"/>
        <Meta name="twitter:title" content=title/>
        <Meta name="twitter:description" content=description/>
    }
}
