use crate::i18n::*;
use leptos::prelude::*;

/// A loading overlay that appears on top of content while data is loading.
/// Uses fixed positioning so the spinner is always visible in the viewport.
#[component]
pub fn LoadingOverlay(
    /// Signal indicating whether loading is in progress
    loading: Signal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Show when=move || loading.get()>
            // Overlay covers the table area with subtle dimming
            <div class="loading-overlay__backdrop"></div>
            // Spinner is fixed to viewport center so it's always visible
            <div class="loading-overlay">
                <div class="loading-overlay__card">
                    <div class="relative">
                        <div class="loading-overlay__spinner"></div>
                        <div class="loading-overlay__planet">
                            "🪐"
                        </div>
                    </div>
                    <span class="loading-overlay__label">{t!(i18n, table_controls.loading)}</span>
                </div>
            </div>
        </Show>
    }
}
