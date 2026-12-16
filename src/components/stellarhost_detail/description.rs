use leptos::prelude::*;

/// Generated prose description for a stellar host, rendered after the hero
/// when a description exists. Absent descriptions render nothing.
#[component]
pub fn DescriptionSection(description: Option<String>) -> impl IntoView {
    move || {
        description.as_ref().map(|html| {
            let html = html.replace("<h1>", "<h2>").replace("</h1>", "</h2>");
            view! {
                <section class="host-description">
                    <div
                        class="host-description__prose"
                        inner_html=html
                    ></div>
                </section>
            }
        })
    }
}
