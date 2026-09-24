// Find (2026-09-14) — a searchable overlay over every moment in the active
// vault, not scoped to whichever view/entity happens to be current. Gated
// by AppState::find_open, same "toggle signal + top-level render" pattern
// as OnTheFlyCmp/FullScreenEditorModalCmp (see components/moment.rs) — a
// real button in the sidebar opens it (layouts::Navbar's global keyboard
// shortcuts are web-only, see that listener's own cfg gate, so this can't
// be keyboard-only or desktop would have no way to reach it at all).
use dioxus::prelude::*;
use crate::AppState;
use crate::ABView;
use crate::theme::*;
use crate::ui::*;
use crate::types::MomentType;

#[component]
pub fn FindCmp() -> Element {
    let state = use_context::<AppState>();
    let mut open = state.find_open;
    let moments = state.moments;
    let entities = state.entities;
    let mut current_moment = state.current_moment;
    let mut activity_bar_view = state.activity_bar_view;
    let mut activity_bar_tgl = state.activity_bar_tgl;
    let mut backdropTgl = state.backdropTgl;
    let mut query = use_signal(String::new);
    let mut input_el = use_signal(|| None::<std::rc::Rc<MountedData>>);

    // Resets the query and refocuses the input on every closed -> open
    // transition — same change-guarded effect shape as OnTheFlyCmp's
    // was_open (writing every run with no guard would loop forever, see
    // that component's own doc comment for the bug this avoids).
    let mut was_open = use_signal(|| *open.read());
    use_effect(move || {
        let now_open = *open.read();
        if now_open && !*was_open.read() {
            query.set(String::new());
            let el = input_el.read().clone();
            spawn(async move {
                if let Some(el) = el {
                    let _ = el.set_focus(true).await;
                }
            });
        }
        if *was_open.read() != now_open {
            was_open.set(now_open);
        }
    });

    if !*open.read() {
        return rsx! {};
    }

    let entity_name = move |id: &str| entities.read().iter().find(|e| e.id == id).map(|e| e.name.clone()).unwrap_or_default();

    let q = query.read().trim().to_lowercase();
    let mut results: Vec<MomentType> = if q.is_empty() {
        Vec::new()
    } else {
        moments.read().iter()
            .filter(|m| m.deleted_at.is_none())
            .filter(|m| {
                m.title.to_lowercase().contains(&q)
                    || entity_name(&m.entity_id).to_lowercase().contains(&q)
                    || m.metadata.as_ref().is_some_and(|meta| {
                        meta.tags.iter().any(|t| t.to_lowercase().contains(&q))
                            || meta.project.as_deref().is_some_and(|p| p.to_lowercase().contains(&q))
                    })
            })
            .cloned()
            .collect()
    };
    // Title-prefix matches first, then everything else; open moments
    // before completed ones within each group — completed matches still
    // show up (useful for "did I already do this?"), just not first.
    results.sort_by_key(|m| (!m.title.to_lowercase().starts_with(&q), m.completed_at.is_some()));
    results.truncate(50);

    rsx! {
        div {
            class: "fixed inset-0 z-[60] flex items-start justify-center pt-24 bg-black/40",
            onclick: move |_| open.set(false),
            div {
                class: "w-full max-w-lg mx-4 rounded-xl border border-border bg-background shadow-xl overflow-hidden",
                onclick: move |e| e.stop_propagation(),
                div {
                    class: "flex items-center gap-2 px-4 py-3 border-b border-border",
                    fa_search {}
                    input {
                        r#type: "text",
                        class: "flex-1 bg-transparent text-sm focus-visible:outline-none",
                        style: "color: {BaseFont};",
                        placeholder: "Find a moment by title, tag, project, or person...",
                        value: "{query}",
                        onmounted: move |e| input_el.set(Some(e.data())),
                        oninput: move |e| query.set(e.value()),
                        onkeydown: move |e: Event<KeyboardData>| {
                            if e.key() == Key::Escape {
                                open.set(false);
                            }
                        }
                    }
                    button {
                        class: "text-xs text-muted-foreground hover:text-foreground cursor-pointer px-2 py-1 rounded border border-border",
                        onclick: move |_| open.set(false),
                        "Esc"
                    }
                }
                div {
                    class: "max-h-96 overflow-y-auto",
                    if q.is_empty() {
                        div { class: "px-4 py-6 text-sm text-muted-foreground text-center", "Start typing to search every moment." }
                    } else if results.is_empty() {
                        div { class: "px-4 py-6 text-sm text-muted-foreground text-center", "No matches." }
                    } else {
                        for m in results.iter() {
                            div {
                                key: "{m.id}",
                                class: "px-4 py-2.5 hover:bg-muted cursor-pointer border-b border-border last:border-b-0",
                                onclick: {
                                    let m = m.clone();
                                    move |_| {
                                        current_moment.set(Some(m.clone()));
                                        activity_bar_view.set(ABView::Task);
                                        backdropTgl.set(true);
                                        activity_bar_tgl.set(true);
                                        open.set(false);
                                    }
                                },
                                div {
                                    class: "text-sm font-medium truncate",
                                    style: if m.completed_at.is_some() {
                                        "color: {BaseFont}; opacity: 0.5; text-decoration: line-through;"
                                    } else {
                                        "color: {BaseFont};"
                                    },
                                    "{m.title}"
                                }
                                div {
                                    class: "text-xs text-muted-foreground truncate",
                                    "{entity_name(&m.entity_id)}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
