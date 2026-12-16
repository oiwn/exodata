use leptos::prelude::*;

/// Inline SVG pictograms shared by the homepage science blocks and learn pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pictogram {
    Star,
    Transit,
    Wobble,
    Microlensing,
    DirectImaging,
    PulsarTiming,
    Astrometry,
    Web,
    RestApi,
    Mcp,
    Cli,
}

pub fn star_class_color(class: &str) -> &'static str {
    match class.trim().to_ascii_uppercase().as_str() {
        "O" => "var(--color-star-o)",
        "B" => "var(--color-star-b)",
        "A" => "var(--color-star-a)",
        "F" => "var(--color-star-f)",
        "G" => "var(--color-star-g)",
        "K" => "var(--color-star-k)",
        "M" => "var(--color-star-m)",
        _ => "var(--color-accent-soft)",
    }
}

pub fn method_pictogram(slug: &str) -> Pictogram {
    match slug {
        "transit" => Pictogram::Transit,
        "radial-velocity" => Pictogram::Wobble,
        "microlensing" => Pictogram::Microlensing,
        "imaging" => Pictogram::DirectImaging,
        "timing" => Pictogram::PulsarTiming,
        "astrometry" => Pictogram::Astrometry,
        _ => Pictogram::Star,
    }
}

#[component]
pub fn PictogramIcon(kind: Pictogram) -> impl IntoView {
    let body: AnyView = match kind {
        Pictogram::Star => star_glyph(),
        Pictogram::Transit => transit(),
        Pictogram::Wobble => wobble(),
        Pictogram::Microlensing => microlensing(),
        Pictogram::DirectImaging => direct_imaging(),
        Pictogram::PulsarTiming => pulsar_timing(),
        Pictogram::Astrometry => astrometry(),
        Pictogram::Web => web(),
        Pictogram::RestApi => rest_api(),
        Pictogram::Mcp => mcp(),
        Pictogram::Cli => cli(),
    };

    view! {
        <svg
            class="pictogram"
            viewBox="0 0 64 64"
            fill="none"
            stroke="currentColor"
            stroke-width="1.5"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            focusable="false"
            xmlns="http://www.w3.org/2000/svg"
        >
            {body}
        </svg>
    }
}

fn star_glyph() -> AnyView {
    view! {
        <g>
            <circle cx="32" cy="32" r="10"/>
            <circle
                cx="32"
                cy="32"
                r="3"
                fill="currentColor"
                stroke="none"
                class="pictogram__pulse"
            />
            <path d="M32 16v-8M32 48v8M16 32H8M48 32h8M43.3 20.7l5.7-5.7M20.7 43.3l-5.7 5.7M43.3 43.3l5.7 5.7M20.7 20.7l-5.7-5.7"/>
        </g>
    }
    .into_any()
}

fn transit() -> AnyView {
    view! {
        <g>
            <path
                d="M6 27h52"
                stroke-dasharray="2 5"
                opacity="0.35"
            />
            <path d="M6 27h13c4 0 4 19 13 19s9-19 13-19h13"/>
            <circle
                cx="32"
                cy="46"
                r="1.8"
                fill="currentColor"
                stroke="none"
                class="pictogram__pulse"
            />
        </g>
    }
    .into_any()
}

fn wobble() -> AnyView {
    view! {
        <g>
            <path d="M6 32h52" stroke-dasharray="2 5" opacity="0.35"/>
            <path d="M6 32C12 16 18 16 24 32S36 48 42 32S54 16 58 32"/>
            <circle
                cx="24"
                cy="32"
                r="2.2"
                fill="currentColor"
                stroke="none"
                class="pictogram__pulse"
            />
        </g>
    }
    .into_any()
}

fn microlensing() -> AnyView {
    view! {
        <g>
            <ellipse cx="32" cy="32" rx="8.5" ry="18"/>
            <path d="M7 25c11 0 13-9 25-9s14 9 25 9"/>
            <path d="M7 39c11 0 13 9 25 9s14-9 25-9"/>
            <circle
                cx="32"
                cy="32"
                r="3.4"
                fill="currentColor"
                stroke="none"
                class="pictogram__pulse"
            />
        </g>
    }
    .into_any()
}

fn direct_imaging() -> AnyView {
    view! {
        <g>
            <circle
                cx="26"
                cy="34"
                r="12"
                stroke-dasharray="3 4"
                opacity="0.6"
            />
            <circle cx="26" cy="34" r="4" fill="currentColor" stroke="none"/>
            <circle
                cx="48"
                cy="18"
                r="3.5"
                fill="currentColor"
                stroke="none"
                class="pictogram__pulse"
            />
            <path d="M48 9V6M48 27v3M39 18h-3M57 18h3"/>
        </g>
    }
    .into_any()
}

fn pulsar_timing() -> AnyView {
    view! {
        <g>
            <circle
                cx="32"
                cy="32"
                r="3.6"
                fill="currentColor"
                stroke="none"
                class="pictogram__pulse"
            />
            <path d="M29.2 28.2l-8-18M34.8 28.2l8-18M29.2 35.8l-8 18M34.8 35.8l8 18"/>
            <path d="M46 24a16 16 0 0 1 0 16M51 21a22 22 0 0 1 0 22M18 24a16 16 0 0 0 0 16M13 21a22 22 0 0 0 0 22"/>
        </g>
    }
    .into_any()
}

fn astrometry() -> AnyView {
    view! {
        <g>
            <path d="M6 32h12M46 32h12M32 6v12M32 46v12" opacity="0.6"/>
            <ellipse
                cx="32"
                cy="32"
                rx="13"
                ry="5.5"
                transform="rotate(-25 32 32)"
            />
            <path d="M29 32h6M32 29v6" opacity="0.45"/>
            <circle
                cx="20.22"
                cy="37.49"
                r="2.8"
                fill="currentColor"
                stroke="none"
                class="pictogram__pulse"
            />
            <circle
                cx="43.78"
                cy="26.51"
                r="1.8"
                fill="currentColor"
                stroke="none"
            />
        </g>
    }
    .into_any()
}

fn web() -> AnyView {
    view! {
        <g>
            <circle cx="32" cy="32" r="20"/>
            <ellipse cx="32" cy="32" rx="9" ry="20"/>
            <path d="M12 32h40M16 22c9 4 23 4 32 0M16 42c9-4 23-4 32 0"/>
        </g>
    }
    .into_any()
}

fn rest_api() -> AnyView {
    view! {
        <g>
            <path d="M25 12c-6 0-8 4-8 9v5c0 4-2 6-6 6 4 0 6 2 6 6v5c0 5 2 9 8 9"/>
            <path d="M39 12c6 0 8 4 8 9v5c0 4 2 6 6 6-4 0-6 2-6 6v5c0 5-2 9-8 9"/>
            <path d="M27 26l-4 6 4 6M37 26l4 6-4 6"/>
        </g>
    }
    .into_any()
}

fn mcp() -> AnyView {
    view! {
        <g>
            <rect x="22" y="25" width="20" height="18" rx="4"/>
            <path d="M26 25v-9M38 25v-9M32 43v11"/>
            <path d="M27 34h10" opacity="0.6"/>
        </g>
    }
    .into_any()
}

fn cli() -> AnyView {
    view! {
        <g>
            <rect x="8" y="14" width="48" height="36" rx="4"/>
            <path d="M8 24h48"/>
            <path d="M17 33l5 4-5 4M27 41h11"/>
        </g>
    }
    .into_any()
}
