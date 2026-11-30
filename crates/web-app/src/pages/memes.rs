use std::collections::BTreeSet;

use domain::{Command, Meme, MemesPayload, execute_command};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;

#[cfg(feature = "ssr")]
pub type MemesFetcher = std::sync::Arc<
    dyn Fn(bool) -> std::pin::Pin<Box<dyn std::future::Future<Output = MemesPayload> + Send>>
        + Send
        + Sync,
>;

#[server(GetMemes, "/api")]
pub async fn get_memes(force_refresh: bool) -> Result<MemesPayload, ServerFnError> {
    let fetcher = expect_context::<MemesFetcher>();
    Ok(fetcher(force_refresh).await)
}

/// Window `4:memes`: `tail -f /var/log/meme.log` stream, category filter, and `fortune | cowsay`.
#[component]
pub fn MemesPage() -> impl IntoView {
    let query_map = use_query_map();
    let initial_cat = query_map
        .with_untracked(|m| m.get("cat"))
        .unwrap_or_else(|| "all".to_string());

    let selected_cat = RwSignal::new(initial_cat);
    let random_pick = RwSignal::new(Option::<usize>::None);
    let refresh_nonce = RwSignal::new(0u32);
    let zoomed = RwSignal::new(Option::<(String, String)>::None);
    let memes_res = Resource::new(move || refresh_nonce.get(), |n| get_memes(n > 0));

    view! {
        <section class="memes-page" aria-labelledby="memes-heading">
            <Title text="4:memes — Hytam Tech"/>
            <p class="tmux-prompt">"guest@hytam:~$ tail -f /var/log/meme.log"</p>
            <h1 id="memes-heading" class="sr-only">"Log Meme Developer Hytam Tech"</h1>

            <Suspense fallback=move || view! { <p class="tmux-muted">"loading /var/log/meme.log..."</p> }>
                {move || {
                    memes_res.get().map(|res| match res {
                        Err(err) => view! {
                            <p class="tmux-danger">{format!("gagal memuat memes: {err}")}</p>
                        }
                        .into_any(),
                        Ok(payload) => {
                            let badge = payload.source.badge();
                            let all_memes = payload.memes;
                            let categories: Vec<String> = all_memes
                                .iter()
                                .map(|m| m.category.clone())
                                .collect::<BTreeSet<_>>()
                                .into_iter()
                                .collect();

                            let current_cat = selected_cat.get();
                            let filtered: Vec<Meme> = if current_cat == "all" {
                                all_memes.clone()
                            } else {
                                all_memes
                                    .iter()
                                    .filter(|m| m.category == current_cat)
                                    .cloned()
                                    .collect()
                            };

                            let total = all_memes.len();
                            let cowsay_box = random_pick.get().and_then(|idx| {
                                let meme = all_memes.get(idx % total.max(1))?;
                                let msg = format!("[{}] {}", meme.title, meme.body);
                                execute_command(&Command::Cowsay(msg), 0).output
                            });

                            let show_filters = categories.len() > 1;
                            view! {
                                <div class="meme-toolbar">
                                    {if show_filters {
                                        view! {
                                            <div class="members-sort-group" role="group" aria-label="Filter kategori meme">
                                                <span class="tmux-muted">"grep:"</span>
                                                <button
                                                    type="button"
                                                    class="tmux-vkey"
                                                    class:tmux-vkey--armed=move || selected_cat.get() == "all"
                                                    on:click=move |_| selected_cat.set("all".to_string())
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
                                                                on:click=move |_| selected_cat.set(cat_set.clone())
                                                            >
                                                                {cat}
                                                            </button>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        }
                                        .into_any()
                                    } else {
                                        view! {
                                            <span class="tmux-muted">
                                                {format!("feed: r/WkwkwkLand + r/memeindonesia ({total} memes)")}
                                            </span>
                                        }
                                        .into_any()
                                    }}

                                    <div class="members-sort-group">
                                        <span class="member-chip">{format!("[{badge}]")}</span>
                                        <button
                                            type="button"
                                            class="tmux-vkey"
                                            on:click=move |_| {
                                                refresh_nonce.update(|n| *n = n.wrapping_add(1));
                                            }
                                        >
                                            "refresh"
                                        </button>
                                        <button
                                            type="button"
                                            class="tmux-vkey"
                                            on:click=move |_| {
                                                random_pick.update(|cur| {
                                                    let next = cur.map_or(0, |i| (i + 1) % total.max(1));
                                                    *cur = Some(next);
                                                });
                                            }
                                        >
                                            "fortune | cowsay"
                                        </button>
                                    </div>
                                </div>

                                {cowsay_box.map(|cow| view! {
                                    <pre class="meme-cowsay" aria-live="polite">{cow}</pre>
                                })}

                                <ul class="meme-feed">
                                    {filtered
                                        .into_iter()
                                        .map(|meme| {
                                            let is_live = meme.category == "live-feed";
                                            let alt_text = meme.title.clone();
                                            let zoom_title = meme.title.clone();
                                            view! {
                                                <li class="meme-entry">
                                                    <div class="meme-meta">
                                                        <span class="boot-ok">"[INFO]"</span>
                                                        {(!is_live).then(|| view! {
                                                            <span class="member-chip">{meme.category}</span>
                                                        })}
                                                        <strong class="meme-title">{meme.title}</strong>
                                                    </div>
                                                    {(!is_live).then(|| view! {
                                                        <p class="meme-body">{meme.body}</p>
                                                    })}
                                                    {meme.ascii.map(|art| view! {
                                                        <pre class="meme-ascii">{art}</pre>
                                                    })}
                                                    {meme.image_path.map(|src| {
                                                        let zoom_src = src.clone();
                                                        let zoom_aria = format!("Perbesar meme: {zoom_title}");
                                                        view! {
                                                            <button
                                                                type="button"
                                                                class="meme-img-btn"
                                                                aria-label=zoom_aria
                                                                on:click=move |_| {
                                                                    zoomed.set(Some((zoom_title.clone(), zoom_src.clone())));
                                                                }
                                                            >
                                                                <img
                                                                    src=src
                                                                    alt=alt_text
                                                                    class="meme-img"
                                                                    loading="lazy"
                                                                    referrerpolicy="no-referrer"
                                                                />
                                                            </button>
                                                        }
                                                    })}
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                            }
                            .into_any()
                        }
                    })
                }}
            </Suspense>

            {move || {
                zoomed.get().map(|(title, src)| {
                    view! {
                        <div
                            class="tmux-overlay"
                            role="dialog"
                            aria-modal="true"
                            aria-label="Pratinjau meme"
                            on:click=move |_| zoomed.set(None)
                        >
                            <div
                                class="tmux-help-box meme-lightbox"
                                on:click=move |ev| ev.stop_propagation()
                            >
                                <div class="palette-head">
                                    <strong class="meme-title">{title.clone()}</strong>
                                    <button
                                        type="button"
                                        class="tmux-vkey"
                                        aria-label="Tutup pratinjau meme"
                                        on:click=move |_| zoomed.set(None)
                                    >
                                        "[ x ]"
                                    </button>
                                </div>
                                <img
                                    src=src
                                    alt=title
                                    class="meme-lightbox-img"
                                    referrerpolicy="no-referrer"
                                />
                            </div>
                        </div>
                    }
                })
            }}
        </section>
    }
}
