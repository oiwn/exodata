use leptos::{html, prelude::*};

#[component]
pub fn Tabs(
    id: &'static str,
    label: &'static str,
    labels: &'static [&'static str],
    active: RwSignal<usize>,
) -> impl IntoView {
    let buttons = labels
        .iter()
        .map(|_| NodeRef::<html::Button>::new())
        .collect::<Vec<_>>();

    view! {
        <div role="tablist" aria-label=label class="flex flex-wrap gap-2 border-b border-slate-700 pb-2">
            {labels.iter().enumerate().map(|(index, text)| {
                let focus_targets = buttons.clone();
                view! {
                    <button
                        type="button"
                        role="tab"
                        id=format!("{id}-tab-{index}")
                        aria-controls=format!("{id}-panel-{index}")
                        aria-selected=move || (active.get() == index).to_string()
                        tabindex=move || if active.get() == index { 0 } else { -1 }
                        class="rounded-md px-3 py-2 text-sm font-semibold text-slate-200 hover:bg-slate-800 focus-visible:outline focus-visible:outline-2 aria-selected:bg-sky-200 aria-selected:text-slate-950"
                        node_ref=buttons[index]
                        on:click=move |_| active.set(index)
                        on:keydown=move |event| {
                            let last = labels.len() - 1;
                            let next = match event.key().as_str() {
                                "ArrowLeft" => index.checked_sub(1).unwrap_or(last),
                                "ArrowRight" => (index + 1) % labels.len(),
                                "Home" => 0,
                                "End" => last,
                                _ => return,
                            };
                            event.prevent_default();
                            active.set(next);
                            if let Some(button) = focus_targets[next].get() {
                                let _ = button.focus();
                            }
                        }
                    >{*text}</button>
                }
            }).collect_view()}
        </div>
    }
}

#[component]
pub fn TabPanel(
    id: &'static str,
    index: usize,
    active: RwSignal<usize>,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            id=format!("{id}-panel-{index}")
            role="tabpanel"
            aria-labelledby=format!("{id}-tab-{index}")
            hidden=move || active.get() != index
            tabindex="0"
        >
            {children()}
        </div>
    }
}
