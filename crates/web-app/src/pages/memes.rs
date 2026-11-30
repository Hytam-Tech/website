use std::collections::BTreeSet;

use domain::{Command, Meme, execute_command};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;

#[server(GetMemes, "/api")]
pub async fn get_memes() -> Result<Vec<Meme>, ServerFnError> {
    let memes = expect_context::<std::sync::Arc<Vec<Meme>>>();
    Ok((*memes).clone())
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
    let memes_res = OnceResource::new(get_memes());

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
                        Ok(all_memes) => {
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

                            view! {
                                <div class="meme-toolbar">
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

                                {cowsay_box.map(|cow| view! {
                                    <pre class="meme-cowsay" aria-live="polite">{cow}</pre>
                                })}

                                <ul class="meme-feed">
                                    {filtered
                                        .into_iter()
                                        .map(|meme| {
                                            view! {
                                                <li class="meme-entry">
                                                    <div class="meme-meta">
                                                        <span class="boot-ok">"[INFO]"</span>
                                                        <span class="member-chip">{meme.category}</span>
                                                        <strong class="meme-title">{meme.title}</strong>
                                                    </div>
                                                    <p class="meme-body">{meme.body}</p>
                                                    {meme.ascii.map(|art| view! {
                                                        <pre class="meme-ascii">{art}</pre>
                                                    })}
                                                    {meme.image_path.map(|src| view! {
                                                        <img src=src alt=meme.id class="meme-img" loading="lazy"/>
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
        </section>
    }
}
