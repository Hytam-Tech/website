use std::collections::BTreeSet;

use domain::{Meme, MemesPayload};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;

#[cfg(feature = "ssr")]
pub type MemesFetcher = std::sync::Arc<
    dyn Fn() -> std::pin::Pin<Box<dyn std::future::Future<Output = MemesPayload> + Send>>
        + Send
        + Sync,
>;

#[server(name = GetMemes, prefix = "/api", endpoint = "get_memes")]
pub async fn get_memes() -> Result<MemesPayload, ServerFnError> {
    let fetcher = expect_context::<MemesFetcher>();
    Ok(fetcher().await)
}

/// Window `4:memes`: `ls -la ~/gallery` 16-photo grid, category filter, and lightbox with prev/next.
#[component]
pub fn MemesPage() -> impl IntoView {
    let query_map = use_query_map();
    let initial_cat = query_map
        .with_untracked(|m| m.get("cat"))
        .unwrap_or_else(|| "all".to_string());

    let selected_cat = RwSignal::new(initial_cat);
    let zoomed_idx = RwSignal::new(Option::<usize>::None);
    let gallery_res = OnceResource::new(get_memes());

    view! {
        <section class="memes-page" aria-labelledby="memes-heading">
            <Title text="Gallery — Hytam Tech"/>
            <p class="tmux-prompt">"guest@hytam:~$ ls -la ~/gallery"</p>
            <h1 id="memes-heading" class="sr-only">"Galeri Foto Hytam Tech"</h1>

            <Suspense fallback=move || view! { <p class="tmux-muted">"loading ~/gallery..."</p> }>
                {move || {
                    gallery_res.get().map(|res| match res {
                        Err(err) => view! {
                            <p class="tmux-danger">{format!("gagal memuat galeri: {err}")}</p>
                        }
                        .into_any(),
                        Ok(payload) => {
                            let all_items = payload.memes;
                            let total = all_items.len();
                            let categories: Vec<String> = all_items
                                .iter()
                                .map(|m| m.category.clone())
                                .collect::<BTreeSet<_>>()
                                .into_iter()
                                .collect();

                            let current_cat = selected_cat.get();
                            let filtered: Vec<Meme> = if current_cat == "all" {
                                all_items
                            } else {
                                all_items
                                    .into_iter()
                                    .filter(|m| m.category == current_cat)
                                    .collect()
                            };
                            let shown = filtered.len();
                            let modal_items = filtered.clone();

                            view! {
                                <div class="meme-toolbar">
                                    <div class="members-sort-group" role="group" aria-label="Filter kategori galeri">
                                        <span class="tmux-muted">"grep:"</span>
                                        <button
                                            type="button"
                                            class="tmux-vkey"
                                            class:tmux-vkey--armed=move || selected_cat.get() == "all"
                                            on:click=move |_| {
                                                zoomed_idx.set(None);
                                                selected_cat.set("all".to_string());
                                            }
                                        >
                                            "all"
                                        </button>
                                        {categories
                                            .into_iter()
                                            .map(|cat| {
                                                let cat_cmp = cat.clone();
                                                let cat_set = cat.clone();
                                                view! {
                                                    <button
                                                        type="button"
                                                        class="tmux-vkey"
                                                        class:tmux-vkey--armed=move || selected_cat.get() == cat_cmp
                                                        on:click=move |_| {
                                                            zoomed_idx.set(None);
                                                            selected_cat.set(cat_set.clone());
                                                        }
                                                    >
                                                        {cat}
                                                    </button>
                                                }
                                            })
                                            .collect_view()}
                                    </div>

                                    <span class="tmux-muted">{format!("{shown} / {total} photos")}</span>
                                </div>

                                <ul class="gallery-grid">
                                    {filtered
                                        .into_iter()
                                        .enumerate()
                                        .map(|(idx, item)| {
                                            let title = item.title;
                                            let alt_text = title.clone();
                                            let aria = format!("Buka foto: {title}");
                                            let src = item.image_path.unwrap_or_default();
                                            let num = format!("{:02}", idx + 1);
                                            view! {
                                                <li class="gallery-card">
                                                    <button
                                                        type="button"
                                                        class="gallery-btn"
                                                        aria-label=aria
                                                        on:click=move |_| zoomed_idx.set(Some(idx))
                                                    >
                                                        <div class="gallery-frame">
                                                            <img
                                                                src=src
                                                                alt=alt_text
                                                                class="gallery-img"
                                                                loading="lazy"
                                                            />
                                                        </div>
                                                        <div class="gallery-caption">
                                                            <span class="gallery-num">{num}</span>
                                                            <strong class="gallery-title">{title}</strong>
                                                            <span class="member-chip">{item.category}</span>
                                                        </div>
                                                    </button>
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>

                                {move || {
                                    zoomed_idx.get().and_then(|idx| modal_items.get(idx).cloned()).map(|item| {
                                        let count = modal_items.len().max(1);
                                        let cur = zoomed_idx.get().unwrap_or(0) % count;
                                        let prev_idx = (cur + count - 1) % count;
                                        let next_idx = (cur + 1) % count;
                                        let src = item.image_path.unwrap_or_default();
                                        let alt = item.title.clone();
                                        view! {
                                            <div
                                                class="tmux-overlay"
                                                role="dialog"
                                                aria-modal="true"
                                                aria-label="Pratinjau foto galeri"
                                                on:click=move |_| zoomed_idx.set(None)
                                            >
                                                <div
                                                    class="tmux-dialog meme-lightbox"
                                                    on:click=move |ev| ev.stop_propagation()
                                                >
                                                    <div class="palette-head">
                                                        <strong class="meme-title">
                                                            {format!("{:02}/{:02} · {}", cur + 1, count, item.title)}
                                                        </strong>
                                                        <div class="members-sort-group">
                                                            <button
                                                                type="button"
                                                                class="tmux-vkey"
                                                                aria-label="Foto sebelumnya"
                                                                on:click=move |_| zoomed_idx.set(Some(prev_idx))
                                                            >
                                                                "[ < ]"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="tmux-vkey"
                                                                aria-label="Foto berikutnya"
                                                                on:click=move |_| zoomed_idx.set(Some(next_idx))
                                                            >
                                                                "[ > ]"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="tmux-vkey"
                                                                aria-label="Tutup pratinjau"
                                                                on:click=move |_| zoomed_idx.set(None)
                                                            >
                                                                "[ x ]"
                                                            </button>
                                                        </div>
                                                    </div>
                                                    <img src=src alt=alt class="meme-lightbox-img"/>
                                                    <p class="tmux-muted">{item.body}</p>
                                                </div>
                                            </div>
                                        }
                                    })
                                }}
                            }
                            .into_any()
                        }
                    })
                }}
            </Suspense>
        </section>
    }
}
