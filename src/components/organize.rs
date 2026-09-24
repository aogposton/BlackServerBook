// Organize (2026-09-14) — walks every open moment one at a time with a
// compact set of quick-edit controls (priority, due date, time estimate,
// project, entity, tags), for triaging a backlog fast instead of opening
// each moment individually through the normal detail panel. Every control
// here writes through the exact same storage calls ab_task_cmp's own
// fields use (patch_moment_metadata / update_moment_field /
// reassign_moment_entity) — this is a faster front door onto the same
// data, not a separate editing path.
use dioxus::prelude::*;
use crate::AppState;
use crate::theme::*;
use crate::ui::*;
use crate::api::ActiveStorage;
use super::patch_moment_metadata;

// Same duration presets as the detail panel's "Estimate (minutes)" field
// accepts by hand — just the common ones, as one-tap buttons.
const ESTIMATE_PRESETS: &[(i64, &str)] = &[(15, "15m"), (30, "30m"), (60, "1h"), (120, "2h"), (240, "4h")];

#[component]
pub fn OrganizeCmp() -> Element {
    let state = use_context::<AppState>();
    let mut open = state.organize_open;
    let mut moments = state.moments;
    let entities = state.entities;
    let auth_token = state.auth_token;
    let active_vault = state.active_vault;

    // A stable snapshot of which moments to walk through, taken once per
    // closed -> open transition (not recomputed every render) — otherwise
    // editing the current moment's priority/project/etc could reshuffle it
    // out of a live-filtered list mid-flow. Held as ids, not owned
    // MomentTypes, so every field still reads live off `moments` and
    // reflects edits made here (or anywhere else) immediately.
    let mut queue_ids = use_signal(Vec::<String>::new);
    let mut index = use_signal(|| 0usize);
    let mut was_open = use_signal(|| *open.read());
    use_effect(move || {
        let now_open = *open.read();
        if now_open && !*was_open.read() {
            let ids: Vec<String> = moments.read().iter()
                .filter(|m| m.completed_at.is_none() && m.deleted_at.is_none())
                .map(|m| m.id.clone())
                .collect();
            queue_ids.set(ids);
            index.set(0);
        }
        if *was_open.read() != now_open {
            was_open.set(now_open);
        }
    });

    if !*open.read() {
        return rsx! {};
    }

    let ids = queue_ids.read().clone();
    // Skip past anything completed/deleted elsewhere since the queue was
    // snapshotted, rather than showing a blank panel for a stale id.
    let mut i = *index.read();
    while i < ids.len() && !moments.read().iter().any(|m| m.id == ids[i] && m.completed_at.is_none() && m.deleted_at.is_none()) {
        i += 1;
    }
    if i != *index.read() {
        index.set(i);
    }

    let total = ids.len();
    let current = if i < ids.len() {
        moments.read().iter().find(|m| m.id == ids[i]).cloned()
    } else {
        None
    };

    let Some(current) = current else {
        return rsx! {
            div {
                class: "fixed inset-0 z-[60] flex items-center justify-center bg-black/40",
                onclick: move |_| open.set(false),
                div {
                    class: "rounded-xl border border-border bg-background shadow-xl p-8 text-center max-w-sm mx-4",
                    onclick: move |e| e.stop_propagation(),
                    p { class: "text-sm text-muted-foreground mb-4", "Nothing left to organize — every open moment's been through here." }
                    button {
                        class: "rounded-md px-4 py-2 text-sm font-semibold text-white cursor-pointer",
                        style: "background-color:{HL};",
                        onclick: move |_| open.set(false),
                        "Done"
                    }
                }
            }
        };
    };

    let id = current.id.clone();
    let meta = current.metadata.clone().unwrap_or_default();
    let entity_name = entities.read().iter().find(|e| e.id == current.entity_id).map(|e| e.name.clone()).unwrap_or_default();
    let due_label = current.due_at.as_deref()
        .and_then(crate::urgency::parse_moment_datetime)
        .map(|dt| dt.format("%b %d, %Y").to_string());

    let set_due = move |val: Option<&'static str>| {
        let id = id.clone();
        let token = auth_token;
        let vault = active_vault;
        let new_due = val.and_then(|v| crate::taskwarrior_date::parse_taskwarrior_date(v, chrono::Utc::now()));
        spawn(async move {
            let storage = ActiveStorage::for_vault(*vault.read(), token.read().clone());
            if storage.update_moment_field(id.clone(), "due_at", serde_json::json!(new_due)).await.is_ok() {
                if let Some(m) = moments.write().iter_mut().find(|m| m.id == id) {
                    m.due_at = new_due;
                }
            }
        });
    };

    let id2 = current.id.clone();
    let set_priority = move |val: Option<&'static str>| {
        let id = id2.clone();
        let token = auth_token;
        let vault = active_vault;
        spawn(async move {
            let storage = ActiveStorage::for_vault(*vault.read(), token.read().clone());
            patch_moment_metadata(&storage, moments, id, move |m| {
                m.priority = val.map(str::to_string);
            }).await;
        });
    };

    let id3 = current.id.clone();
    let set_estimate = move |val: Option<i64>| {
        let id = id3.clone();
        let token = auth_token;
        let vault = active_vault;
        spawn(async move {
            let storage = ActiveStorage::for_vault(*vault.read(), token.read().clone());
            patch_moment_metadata(&storage, moments, id, move |m| {
                m.estimate_minutes = val;
            }).await;
        });
    };

    let id4 = current.id.clone();
    let set_project = move |val: String| {
        let id = id4.clone();
        let token = auth_token;
        let vault = active_vault;
        spawn(async move {
            let storage = ActiveStorage::for_vault(*vault.read(), token.read().clone());
            patch_moment_metadata(&storage, moments, id, move |m| {
                m.project = if val.trim().is_empty() { None } else { Some(val.trim().to_string()) };
            }).await;
        });
    };

    let id5 = current.id.clone();
    let set_entity = move |new_entity_id: String| {
        let id = id5.clone();
        let token = auth_token;
        let vault = active_vault;
        spawn(async move {
            let storage = ActiveStorage::for_vault(*vault.read(), token.read().clone());
            if storage.reassign_moment_entity(id.clone(), new_entity_id.clone()).await.is_ok() {
                if let Some(m) = moments.write().iter_mut().find(|m| m.id == id) {
                    m.entity_id = new_entity_id;
                }
            }
        });
    };

    let id6 = current.id.clone();
    let add_tag = move |tag: String| {
        let id = id6.clone();
        let token = auth_token;
        let vault = active_vault;
        let tag = tag.trim().to_string();
        if tag.is_empty() {
            return;
        }
        spawn(async move {
            let storage = ActiveStorage::for_vault(*vault.read(), token.read().clone());
            patch_moment_metadata(&storage, moments, id, move |m| {
                if !m.tags.contains(&tag) {
                    m.tags.push(tag.clone());
                }
            }).await;
        });
    };

    let id7 = current.id.clone();
    let remove_tag = move |tag: String| {
        let id = id7.clone();
        let token = auth_token;
        let vault = active_vault;
        spawn(async move {
            let storage = ActiveStorage::for_vault(*vault.read(), token.read().clone());
            patch_moment_metadata(&storage, moments, id, move |m| {
                m.tags.retain(|t| t != &tag);
            }).await;
        });
    };

    let mut tag_input = use_signal(String::new);

    rsx! {
        div {
            class: "fixed inset-0 z-[60] flex items-center justify-center bg-black/40",
            div {
                class: "w-full max-w-xl mx-4 rounded-xl border border-border bg-background shadow-xl overflow-hidden max-h-[90vh] flex flex-col",
                div {
                    class: "flex items-center justify-between px-4 py-3 border-b border-border shrink-0",
                    span { class: "text-xs font-medium text-muted-foreground", "{i + 1} of {total}" }
                    button {
                        class: "text-xs text-muted-foreground hover:text-foreground cursor-pointer px-2 py-1 rounded border border-border",
                        onclick: move |_| open.set(false),
                        "Close"
                    }
                }
                div {
                    class: "px-4 py-4 overflow-y-auto flex flex-col gap-4",
                    div {
                        h2 { class: "text-base font-semibold", style: "color: {BaseFont};", "{current.title}" }
                        span { class: "text-xs text-muted-foreground", "{entity_name}" }
                    }

                    div {
                        class: "flex flex-col gap-y-1.5",
                        label { class: "text-xs font-medium text-foreground", "Priority" }
                        div {
                            class: "flex gap-2",
                            for (val, label) in [(None, "None"), (Some("L"), "Low"), (Some("M"), "Medium"), (Some("H"), "High")] {
                                button {
                                    key: "{label}",
                                    class: if meta.priority.as_deref() == val {
                                        "rounded-md px-3 py-1.5 text-xs font-semibold text-white cursor-pointer"
                                    } else {
                                        "rounded-md px-3 py-1.5 text-xs font-medium border border-input text-foreground hover:bg-muted cursor-pointer"
                                    },
                                    style: if meta.priority.as_deref() == val { "background-color:{HL};" } else { "" },
                                    onclick: {
                                        let mut set_priority = set_priority.clone();
                                        move |_| set_priority(val)
                                    },
                                    "{label}"
                                }
                            }
                        }
                    }

                    div {
                        class: "flex flex-col gap-y-1.5",
                        label { class: "text-xs font-medium text-foreground",
                            if let Some(d) = &due_label { "Due — {d}" } else { "Due" }
                        }
                        div {
                            class: "flex gap-2 flex-wrap",
                            button {
                                class: "rounded-md px-3 py-1.5 text-xs font-medium border border-input text-foreground hover:bg-muted cursor-pointer",
                                onclick: {
                                    let mut set_due = set_due.clone();
                                    move |_| set_due(Some("today"))
                                },
                                "Today"
                            }
                            button {
                                class: "rounded-md px-3 py-1.5 text-xs font-medium border border-input text-foreground hover:bg-muted cursor-pointer",
                                onclick: {
                                    let mut set_due = set_due.clone();
                                    move |_| set_due(Some("tomorrow"))
                                },
                                "Tomorrow"
                            }
                            button {
                                class: "rounded-md px-3 py-1.5 text-xs font-medium border border-input text-foreground hover:bg-muted cursor-pointer",
                                onclick: {
                                    let mut set_due = set_due.clone();
                                    move |_| set_due(Some("1w"))
                                },
                                "Next week"
                            }
                            if current.due_at.is_some() {
                                button {
                                    class: "rounded-md px-3 py-1.5 text-xs font-medium border border-input text-muted-foreground hover:bg-muted cursor-pointer",
                                    onclick: {
                                        let mut set_due = set_due.clone();
                                        move |_| set_due(None)
                                    },
                                    "Clear"
                                }
                            }
                        }
                    }

                    div {
                        class: "flex flex-col gap-y-1.5",
                        label { class: "text-xs font-medium text-foreground", "Estimate" }
                        div {
                            class: "flex gap-2 flex-wrap",
                            for (mins, label) in ESTIMATE_PRESETS.iter().copied() {
                                button {
                                    key: "{label}",
                                    class: if meta.estimate_minutes == Some(mins) {
                                        "rounded-md px-3 py-1.5 text-xs font-semibold text-white cursor-pointer"
                                    } else {
                                        "rounded-md px-3 py-1.5 text-xs font-medium border border-input text-foreground hover:bg-muted cursor-pointer"
                                    },
                                    style: if meta.estimate_minutes == Some(mins) { "background-color:{HL};" } else { "" },
                                    onclick: {
                                        let mut set_estimate = set_estimate.clone();
                                        move |_| set_estimate(Some(mins))
                                    },
                                    "{label}"
                                }
                            }
                            if meta.estimate_minutes.is_some() {
                                button {
                                    class: "rounded-md px-3 py-1.5 text-xs font-medium border border-input text-muted-foreground hover:bg-muted cursor-pointer",
                                    onclick: {
                                        let mut set_estimate = set_estimate.clone();
                                        move |_| set_estimate(None)
                                    },
                                    "Clear"
                                }
                            }
                        }
                    }

                    div {
                        class: "flex flex-col gap-y-1.5",
                        label { class: "text-xs font-medium text-foreground", "Project" }
                        input {
                            r#type: "text",
                            class: "w-full rounded-md border border-input bg-background text-sm text-foreground px-3 py-2 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                            placeholder: "e.g. Home.Garden",
                            value: "{meta.project.clone().unwrap_or_default()}",
                            oninput: move |e| set_project(e.value()),
                        }
                    }

                    div {
                        class: "flex flex-col gap-y-1.5",
                        label { class: "text-xs font-medium text-foreground", "Entity" }
                        select {
                            class: "w-full rounded-md border border-input bg-background text-sm text-foreground px-3 py-2 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                            oninput: move |e| set_entity(e.value()),
                            for e in entities.read().iter() {
                                option { value: "{e.id}", selected: e.id == current.entity_id, "{e.name}" }
                            }
                        }
                    }

                    div {
                        class: "flex flex-col gap-y-1.5",
                        label { class: "text-xs font-medium text-foreground", "Tags" }
                        div {
                            class: "flex gap-2 flex-wrap",
                            for tag in meta.tags.iter() {
                                span {
                                    key: "{tag}",
                                    class: "text-xs px-2 py-1 rounded bg-muted text-muted-foreground flex items-center gap-1.5",
                                    "+{tag}"
                                    span {
                                        class: "cursor-pointer opacity-60 hover:opacity-100",
                                        onclick: {
                                            let tag = tag.clone();
                                            let mut remove_tag = remove_tag.clone();
                                            move |_| remove_tag(tag.clone())
                                        },
                                        "×"
                                    }
                                }
                            }
                        }
                        input {
                            r#type: "text",
                            class: "w-full rounded-md border border-input bg-background text-sm text-foreground px-3 py-2 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                            placeholder: "Add a tag, press Enter",
                            value: "{tag_input}",
                            oninput: move |e| tag_input.set(e.value()),
                            onkeydown: move |e: Event<KeyboardData>| {
                                if e.key() == Key::Enter {
                                    e.prevent_default();
                                    add_tag(tag_input.read().clone());
                                    tag_input.set(String::new());
                                }
                            }
                        }
                    }
                }
                div {
                    class: "flex items-center justify-between gap-2 px-4 py-3 border-t border-border shrink-0",
                    button {
                        class: if i == 0 { "rounded-md px-4 py-2 text-sm font-medium border border-input text-muted-foreground cursor-not-allowed opacity-50" } else { "rounded-md px-4 py-2 text-sm font-medium border border-input text-foreground hover:bg-muted cursor-pointer" },
                        disabled: i == 0,
                        onclick: move |_| { if i > 0 { index.set(i - 1); } },
                        "Previous"
                    }
                    button {
                        class: "rounded-md px-4 py-2 text-sm font-semibold text-white cursor-pointer",
                        style: "background-color:{HL};",
                        onclick: move |_| {
                            if i + 1 >= total {
                                open.set(false);
                            } else {
                                index.set(i + 1);
                            }
                        },
                        if i + 1 >= total { "Done" } else { "Next" }
                    }
                }
            }
        }
    }
}
