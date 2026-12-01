use domain::{ReposPayload, format_iso_date};
use leptos::prelude::*;
use leptos_meta::Title;

#[cfg(feature = "ssr")]
pub type ReposFetcher = std::sync::Arc<
    dyn Fn() -> std::pin::Pin<Box<dyn std::future::Future<Output = ReposPayload> + Send>>
        + Send
        + Sync,
>;

#[server(name = GetRepos, prefix = "/api", endpoint = "get_repos")]
pub async fn get_repos() -> Result<ReposPayload, ServerFnError> {
    let fetcher = expect_context::<ReposFetcher>();
    Ok(fetcher().await)
}

/// Window `2:repos`: public Hytam-Tech repositories in `git log --oneline` and `tree` views.
#[component]
pub fn ReposPage() -> impl IntoView {
    let tree_mode = RwSignal::new(false);
    let repos_res = OnceResource::new(get_repos());

    let prompt = move || {
        if tree_mode.get() {
            "guest@hytam:~$ tree Hytam-Tech/"
        } else {
            "guest@hytam:~$ git log --oneline --org=Hytam-Tech"
        }
    };

    view! {
        <section class="repos-page" aria-labelledby="repos-heading">
            <Title text="Repos — Hytam Tech"/>
            <p class="tmux-prompt">{prompt}</p>
            <h1 id="repos-heading" class="sr-only">"Repositori Publik Hytam Tech"</h1>

            <div class="repos-toolbar">
                <div class="members-sort-group" role="group" aria-label="Mode tampilan repos">
                    <button
                        type="button"
                        class="tmux-vkey"
                        class:tmux-vkey--armed=move || !tree_mode.get()
                        on:click=move |_| tree_mode.set(false)
                    >
                        "git log --oneline"
                    </button>
                    <button
                        type="button"
                        class="tmux-vkey"
                        class:tmux-vkey--armed=move || tree_mode.get()
                        on:click=move |_| tree_mode.set(true)
                    >
                        "tree"
                    </button>
                </div>

                <a
                    href="https://github.com/orgs/Hytam-Tech/repositories"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="tmux-muted"
                >
                    "github.com/Hytam-Tech ↗"
                </a>
            </div>

            <Suspense fallback=move || view! { <p class="tmux-muted">"fetching Hytam-Tech/repos..."</p> }>
                {move || {
                    repos_res.get().map(|res| match res {
                        Err(err) => view! {
                            <p class="tmux-danger">{format!("gagal memuat repos: {err}")}</p>
                        }
                        .into_any(),
                        Ok(payload) => {
                            let badge = payload.source.badge();
                            let count = payload.repos.len();
                            let is_tree = tree_mode.get();

                            view! {
                                <p class="repos-status-line">
                                    <span>{format!("total {count} public repos")}</span>
                                    <span class="source-badge">{format!("[{badge}]")}</span>
                                </p>

                                {if payload.repos.is_empty() {
                                    view! {
                                        <p class="tmux-muted">"Belum ada repositori publik."</p>
                                    }
                                    .into_any()
                                } else if is_tree {
                                    let last_idx = count.saturating_sub(1);
                                    view! {
                                        <div class="repo-tree">
                                            <p class="repo-tree-root">"Hytam-Tech/"</p>
                                            <ul class="repo-tree-list">
                                                {payload
                                                    .repos
                                                    .into_iter()
                                                    .enumerate()
                                                    .map(|(idx, repo)| {
                                                        let branch = if idx == last_idx { "└── " } else { "├── " };
                                                        let lang = repo.language.unwrap_or_else(|| "Text".to_string());
                                                        let desc = repo.description.unwrap_or_else(|| "No description".to_string());
                                                        view! {
                                                            <li class="repo-tree-row">
                                                                <span class="tmux-muted" aria-hidden="true">{branch}</span>
                                                                <a
                                                                    href=repo.html_url
                                                                    target="_blank"
                                                                    rel="noopener noreferrer"
                                                                    class="repo-name"
                                                                >
                                                                    {format!("{}/", repo.name)}
                                                                </a>
                                                                <span class="member-chip">{lang}</span>
                                                                <span class="repo-stars">{format!("★ {}", repo.stargazers_count)}</span>
                                                                <span class="tmux-muted">{format!("— {desc}")}</span>
                                                            </li>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </ul>
                                        </div>
                                    }
                                    .into_any()
                                } else {
                                    view! {
                                        <ul class="repo-log-list">
                                            {payload
                                                .repos
                                                .into_iter()
                                                .map(|repo| {
                                                    let lang = repo.language.unwrap_or_else(|| "Text".to_string());
                                                    let desc = repo.description.unwrap_or_else(|| "No description".to_string());
                                                    let date = format_iso_date(repo.updated_at.as_deref()).to_string();
                                                    view! {
                                                        <li class="repo-log-item">
                                                            <div class="repo-head">
                                                                <span class="repo-date">{date}</span>
                                                                <a
                                                                    href=repo.html_url
                                                                    target="_blank"
                                                                    rel="noopener noreferrer"
                                                                    class="repo-name"
                                                                >
                                                                    {repo.name}
                                                                </a>
                                                                <span class="member-chip">{lang}</span>
                                                                <span class="repo-stars">{format!("★ {}", repo.stargazers_count)}</span>
                                                            </div>
                                                            <p class="repo-desc">{desc}</p>
                                                        </li>
                                                    }
                                                })
                                                .collect_view()}
                                        </ul>
                                    }
                                    .into_any()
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
