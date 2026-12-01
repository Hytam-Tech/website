use domain::{
    GitHubUserProfile, Member, MemberSortKey, SortDir, average_usage, filter_and_sort_members,
    find_member, format_iso_date, member_activity_grid, member_initials,
};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::{use_params_map, use_query_map};

const NEOFETCH_ASCII: &str = include_str!("../neofetch.txt");

#[cfg(feature = "ssr")]
pub type UserProfileFetcher = std::sync::Arc<
    dyn Fn(
            String,
        )
            -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<GitHubUserProfile>> + Send>>
        + Send
        + Sync,
>;

#[server(name = GetMembers, prefix = "/api", endpoint = "get_members")]
pub async fn get_members() -> Result<Vec<Member>, ServerFnError> {
    let members = expect_context::<std::sync::Arc<Vec<Member>>>();
    Ok((*members).clone())
}

#[server(name = GetMemberProfile, prefix = "/api", endpoint = "get_member_profile")]
pub async fn get_member_profile(
    handle: String,
) -> Result<Option<GitHubUserProfile>, ServerFnError> {
    let fetcher = expect_context::<UserProfileFetcher>();
    Ok(fetcher(handle).await)
}

/// Window `1:members`: full-height `htop` table, `grep` filter, `sort -k`, GitHub card & heatmap.
#[component]
pub fn MembersPage() -> impl IntoView {
    let params = use_params_map();
    let query_map = use_query_map();

    let initial_q = query_map.with_untracked(|m| m.get("q")).unwrap_or_default();
    let initial_sort = query_map
        .with_untracked(|m| m.get("sort"))
        .map(|s| MemberSortKey::from_str_lossy(&s))
        .unwrap_or_default();

    let query = RwSignal::new(initial_q);
    let sort_key = RwSignal::new(initial_sort);
    let sort_dir = RwSignal::new(SortDir::Asc);
    let neofetch_mode = RwSignal::new(false);

    let members_res = OnceResource::new(get_members());

    let toggle_sort = move |target: MemberSortKey| {
        if sort_key.get_untracked() == target {
            sort_dir.update(|d| *d = d.toggle());
        } else {
            sort_key.set(target);
            sort_dir.set(SortDir::Asc);
        }
    };

    view! {
        <section class="members-page" aria-labelledby="members-heading">
            <Title text="Members — Hytam Tech"/>
            <p class="tmux-prompt">"guest@hytam:~$ htop -u hytam-owners"</p>
            <h1 id="members-heading" class="sr-only">"Daftar 9 Owner Hytam Tech"</h1>

            <form method="get" action="/members" class="members-toolbar" role="search">
                <label class="members-grep">
                    <span class="tmux-muted">"grep:"</span>
                    <input
                        type="search"
                        name="q"
                        placeholder="cari handle, stack, bio..."
                        aria-label="Filter member ala grep"
                        prop:value=move || query.get()
                        on:input=move |ev| query.set(event_target_value(&ev))
                    />
                    <noscript>
                        <button type="submit" class="tmux-vkey">"[grep]"</button>
                    </noscript>
                </label>

                <div class="members-sort-group" role="group" aria-label="Urutkan tabel htop">
                    <span class="tmux-muted">"sort -k:"</span>
                    {[
                        (MemberSortKey::Pid, "PID"),
                        (MemberSortKey::User, "USER"),
                        (MemberSortKey::Cpu, "CPU%"),
                        (MemberSortKey::Mem, "MEM%"),
                    ]
                    .into_iter()
                    .map(|(key, label)| {
                        let active = move || sort_key.get() == key;
                        let arrow = move || {
                            if !active() {
                                ""
                            } else if sort_dir.get() == SortDir::Asc {
                                " ▲"
                            } else {
                                " ▼"
                            }
                        };
                        view! {
                            <button
                                type="button"
                                class="tmux-vkey"
                                class:tmux-vkey--armed=active
                                on:click=move |_| toggle_sort(key)
                            >
                                {label}
                                {arrow}
                            </button>
                        }
                    })
                    .collect_view()}
                </div>

                <div class="members-sort-group" role="group" aria-label="Mode tampilan detail">
                    <button
                        type="button"
                        class="tmux-vkey"
                        class:tmux-vkey--armed=move || !neofetch_mode.get()
                        on:click=move |_| neofetch_mode.set(false)
                    >
                        "cat profile.txt"
                    </button>
                    <button
                        type="button"
                        class="tmux-vkey"
                        class:tmux-vkey--armed=move || neofetch_mode.get()
                        on:click=move |_| neofetch_mode.set(true)
                    >
                        "neofetch"
                    </button>
                </div>
            </form>

            <Suspense fallback=move || view! { <p class="tmux-muted">"loading htop..."</p> }>
                {move || {
                    members_res.get().map(|res| match res {
                        Err(err) => view! {
                            <p class="tmux-danger">{format!("gagal memuat data member: {err}")}</p>
                        }
                        .into_any(),
                        Ok(all_members) => {
                            let q = query.get();
                            let sk = sort_key.get();
                            let sd = sort_dir.get();
                            let (avg_cpu, avg_mem) = average_usage(&all_members);
                            let rows = filter_and_sort_members(&all_members, &q, sk, sd);
                            let total = all_members.len();
                            let shown = rows.len();

                            let requested_handle = params.with(|p| p.get("github"));
                            let selected = requested_handle
                                .as_deref()
                                .and_then(|h| find_member(&all_members, h))
                                .or_else(|| rows.first().copied())
                                .or_else(|| {
                                    all_members
                                        .first()
                                        .map(|m| (domain::member_pid(0), m))
                                });

                            let selected_github =
                                selected.map(|(_, m)| m.github.clone()).unwrap_or_default();

                            view! {
                                <div class="members-grid">
                                    <div class="members-list-pane">
                                        <div class="htop-meters">
                                            <div class="htop-meter-row">
                                                <span class="htop-meter-label">"CPU"</span>
                                                <progress class="htop-meter-wide" value=avg_cpu max="100" aria-label="Average CPU"/>
                                                <span class="htop-num">{format!("{avg_cpu:.1}%")}</span>
                                            </div>
                                            <div class="htop-meter-row">
                                                <span class="htop-meter-label">"MEM"</span>
                                                <progress class="htop-meter-wide" value=avg_mem max="100" aria-label="Average MEM"/>
                                                <span class="htop-num">{format!("{avg_mem:.1}%")}</span>
                                            </div>
                                        </div>
                                        <p class="htop-header">
                                            {format!("Tasks: {total} owners, {total} running ({shown} shown) | Org: Hytam-Tech | Rust On TOP!")}
                                        </p>
                                        {if rows.is_empty() {
                                            view! {
                                                <p class="tmux-muted">
                                                    {format!("grep: tidak ada owner yang cocok dengan \"{q}\"")}
                                                </p>
                                            }
                                            .into_any()
                                        } else {
                                            view! {
                                                <div class="htop-scroll">
                                                    <table class="htop-table">
                                                        <thead>
                                                            <tr>
                                                                <th scope="col">"PID"</th>
                                                                <th scope="col">"USER"</th>
                                                                <th scope="col">"CPU%"</th>
                                                                <th scope="col">"MEM%"</th>
                                                                <th scope="col">"COMMAND"</th>
                                                            </tr>
                                                        </thead>
                                                        <tbody>
                                                            {rows
                                                                .into_iter()
                                                                .map(|(pid, m)| {
                                                                    let handle = m.github.clone();
                                                                    let is_selected = handle.eq_ignore_ascii_case(&selected_github);
                                                                    let href = format!("/members/{handle}");
                                                                    let stack_str = m.stack.join(",");
                                                                    let cmd = format!("[{stack_str}] {}", m.bio_one_liner_meme);
                                                                    view! {
                                                                        <tr class:htop-row--selected=is_selected>
                                                                            <td class="htop-num">{pid}</td>
                                                                            <td class="htop-user">
                                                                                <a
                                                                                    href=href
                                                                                    aria-current=is_selected.then_some("true")
                                                                                >
                                                                                    {handle}
                                                                                </a>
                                                                            </td>
                                                                            <td class="htop-cpu">
                                                                                <span>{format!("{:.1}%", m.cpu_pct)}</span>
                                                                                <progress
                                                                                    class="htop-meter"
                                                                                    value=m.cpu_pct
                                                                                    max="100"
                                                                                    aria-label=format!("CPU {:.1}%", m.cpu_pct)
                                                                                />
                                                                            </td>
                                                                            <td class="htop-num">{format!("{:.1}%", m.mem_pct)}</td>
                                                                            <td class="htop-cmd">{cmd}</td>
                                                                        </tr>
                                                                    }
                                                                })
                                                                .collect_view()}
                                                        </tbody>
                                                    </table>
                                                </div>
                                            }
                                            .into_any()
                                        }}
                                        <div class="htop-footer" aria-hidden="true">
                                            <span><kbd>"Enter"</kbd>" Profile"</span>
                                            <span><kbd>"grep"</kbd>" Filter"</span>
                                            <span><kbd>"sort"</kbd>" Order"</span>
                                            <span><kbd>":"</kbd>" Palette"</span>
                                            <span><kbd>"Ctrl+B ?"</kbd>" Keys"</span>
                                        </div>
                                    </div>

                                    <aside class="member-detail" aria-label="Detail profil member">
                                        {match selected {
                                            None => view! { <p class="tmux-muted">"Tidak ada member."</p> }.into_any(),
                                            Some((pid, member)) => {
                                                let member = member.clone();
                                                let fetch_mode = neofetch_mode.get();
                                                view! {
                                                    <MemberDetailPane
                                                        pid=pid
                                                        member=member
                                                        neofetch=fetch_mode
                                                    />
                                                }
                                                .into_any()
                                            }
                                        }}
                                    </aside>
                                </div>
                            }
                            .into_any()
                        }
                    })
                }}
            </Suspense>
        </section>
    }
}

#[component]
fn MemberDetailPane(pid: u16, member: Member, neofetch: bool) -> impl IntoView {
    let handle = StoredValue::new(member.github.clone());
    let gh_profile_res = Resource::new(move || handle.get_value(), get_member_profile);

    let prompt = if neofetch {
        format!(
            "{}@hytam:~$ neofetch --member {}",
            member.github, member.github
        )
    } else {
        format!("{}@hytam:~$ cat profile.txt", member.github)
    };

    let gh_handle = member.github.clone();
    let heatmap_cells = member_activity_grid(&member.github, 20);

    view! {
        <div class="member-detail-inner">
            <p class="tmux-prompt">{prompt}</p>
            {if neofetch {
                view! {
                    <MemberNeofetch pid=pid member=member.clone() gh_profile_res=gh_profile_res/>
                }
                .into_any()
            } else {
                view! {
                    <>
                        <MemberProfileCard pid=pid member=member.clone()/>

                        <div class="gh-card-section">
                            <p class="tmux-prompt">{format!("$ gh user view {gh_handle}")}</p>
                            <Suspense fallback=move || view! { <p class="tmux-muted">"fetching github profile..."</p> }>
                                {move || {
                                    gh_profile_res.get().map(|res| match res {
                                        Ok(Some(gh)) => view! { <GitHubProfileSummary profile=gh/> }.into_any(),
                                        _ => view! { <p class="tmux-muted">"GitHub stats tidak tersedia."</p> }.into_any(),
                                    })
                                }}
                            </Suspense>
                        </div>

                        <div class="heatmap-section" aria-label="Grafik aktivitas GitHub">
                            <div class="heatmap-head">
                                <span class="tmux-muted">"contributions (20w)"</span>
                                <div class="heatmap-legend" aria-hidden="true">
                                    <span class="tmux-muted">"Less"</span>
                                    <span class="heat-cell heat-0"/>
                                    <span class="heat-cell heat-1"/>
                                    <span class="heat-cell heat-2"/>
                                    <span class="heat-cell heat-3"/>
                                    <span class="heat-cell heat-4"/>
                                    <span class="tmux-muted">"More"</span>
                                </div>
                            </div>
                            <div class="heatmap-grid" aria-hidden="true">
                                {heatmap_cells
                                    .into_iter()
                                    .map(|lvl| view! { <span class=format!("heat-cell heat-{lvl}")/> })
                                    .collect_view()}
                            </div>
                        </div>
                    </>
                }
                .into_any()
            }}

            <div class="member-actions">
                <a
                    href=member.links.github.clone()
                    target="_blank"
                    rel="noopener noreferrer"
                    class="tmux-vkey"
                >
                    "Open GitHub ↗"
                </a>
                <a
                    href=format!("https://github.com/{}?tab=repositories", member.github)
                    target="_blank"
                    rel="noopener noreferrer"
                    class="tmux-vkey"
                >
                    "Repositories ↗"
                </a>
                <a
                    href=format!("https://github.com/{}", member.github)
                    target="_blank"
                    rel="noopener noreferrer"
                    class="tmux-vkey"
                >
                    {format!("Follow @{} ↗", member.github)}
                </a>
            </div>
        </div>
    }
}

#[component]
fn GitHubProfileSummary(profile: GitHubUserProfile) -> impl IntoView {
    let badge = profile.source.badge();
    let joined = format_iso_date(profile.created_at.as_deref()).to_string();
    let meta_line = [profile.location, profile.company]
        .into_iter()
        .flatten()
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" · ");

    view! {
        <div class="gh-stats-wrap">
            <div class="gh-stats-grid">
                <div class="gh-stat-box">
                    <span class="gh-stat-val">{profile.public_repos}</span>
                    <span class="gh-stat-lbl">"Repos"</span>
                </div>
                <div class="gh-stat-box">
                    <span class="gh-stat-val">{profile.followers}</span>
                    <span class="gh-stat-lbl">"Followers"</span>
                </div>
                <div class="gh-stat-box">
                    <span class="gh-stat-val">{profile.following}</span>
                    <span class="gh-stat-lbl">"Following"</span>
                </div>
                <div class="gh-stat-box">
                    <span class="gh-stat-val">{joined}</span>
                    <span class="gh-stat-lbl">{format!("[{badge}]")}</span>
                </div>
            </div>

            {(!meta_line.is_empty()).then(|| view! {
                <p class="tmux-muted gh-meta-line">{meta_line}</p>
            })}
            {profile.bio.filter(|b| !b.trim().is_empty()).map(|bio| view! {
                <p class="gh-bio">{bio}</p>
            })}

            {(!profile.top_repos.is_empty()).then(|| view! {
                <ul class="gh-top-repos">
                    {profile.top_repos.into_iter().map(|repo| {
                        let lang = repo.language.unwrap_or_else(|| "Code".to_string());
                        view! {
                            <li class="gh-top-repo">
                                <a href=repo.html_url target="_blank" rel="noopener noreferrer" class="repo-name">
                                    {repo.name}
                                </a>
                                <span class="member-chip">{lang}</span>
                                <span class="repo-stars">{format!("★ {}", repo.stargazers_count)}</span>
                            </li>
                        }
                    }).collect_view()}
                </ul>
            })}
        </div>
    }
}

#[component]
fn MemberAvatar(github: String, display_name: String) -> impl IntoView {
    let img_failed = RwSignal::new(false);
    let current = StoredValue::new(github.clone());
    Effect::new(move |_| {
        let _ = current.get_value();
        img_failed.set(false);
    });

    let initials = member_initials(&display_name);
    let url = format!("https://github.com/{github}.png?size=128");
    let ascii_box = format!("+--------+\n|  {initials:^4}  |\n| @hytam |\n+--------+");

    if img_failed.get() {
        view! {
            <pre class="member-avatar-ascii" aria-label=format!("Inisial {display_name}")>
                {ascii_box}
            </pre>
        }
        .into_any()
    } else {
        view! {
            <img
                src=url
                alt=format!("Avatar {display_name}")
                width="96"
                height="96"
                loading="lazy"
                class="member-avatar-img"
                on:error=move |_| img_failed.set(true)
            />
        }
        .into_any()
    }
}

#[component]
fn MemberProfileCard(pid: u16, member: Member) -> impl IntoView {
    let stack_chips = member
        .stack
        .iter()
        .map(|tech| view! { <span class="member-chip">{tech.clone()}</span> })
        .collect_view();

    view! {
        <div class="member-card-head">
            <MemberAvatar github=member.github.clone() display_name=member.display_name.clone()/>
            <div>
                <h2 class="member-name">{member.display_name.clone()}</h2>
                <p class="tmux-muted">{format!("@{} · {} · PID {}", member.github, member.role, pid)}</p>
                <p class="member-status">{format!("Status: {}", member.status_joke)}</p>
            </div>
        </div>

        <blockquote class="member-bio">{member.bio_one_liner_meme.clone()}</blockquote>

        <div class="member-stack" aria-label="Tech stack">
            {stack_chips}
        </div>

        <MemberLinksList links=member.links/>
    }
}

#[component]
fn MemberNeofetch(
    pid: u16,
    member: Member,
    gh_profile_res: Resource<Result<Option<GitHubUserProfile>, ServerFnError>>,
) -> impl IntoView {
    let header = format!("{}@hytam-hq", member.github);
    let sep = "-".repeat(header.len().max(16));

    view! {
        <div class="neofetch-grid">
            <pre class="neofetch-logo" aria-hidden="true">{NEOFETCH_ASCII}</pre>
            <div>
                <p class="neofetch-title">{header}</p>
                <p class="neofetch-sep">{sep}</p>
                <dl class="neofetch-specs">
                    <div><dt>"Name"</dt><dd>{member.display_name}</dd></div>
                    <div><dt>"Role"</dt><dd>{format!("{} (PID {pid})", member.role)}</dd></div>
                    <div><dt>"OS"</dt><dd>"HytamOS (Rust On TOP!)"</dd></div>
                    <div><dt>"Kernel"</dt><dd>"rustc 1.100.1-x86_64"</dd></div>
                    <div><dt>"WM"</dt><dd>"tmux-rs (hytam session)"</dd></div>
                    <div><dt>"Stack"</dt><dd>{member.stack.join(" · ")}</dd></div>
                    <div><dt>"Load"</dt><dd>{format!("CPU {:.1}% | MEM {:.1}%", member.cpu_pct, member.mem_pct)}</dd></div>
                    <div>
                        <dt>"GitHub"</dt>
                        <dd>
                            <Suspense fallback=move || view! { <span class="tmux-muted">"..."</span> }>
                                {move || {
                                    gh_profile_res.get().map(|res| match res {
                                        Ok(Some(gh)) => format!(
                                            "{} repos · {} followers · {} following",
                                            gh.public_repos, gh.followers, gh.following
                                        ),
                                        _ => "offline".to_string(),
                                    })
                                }}
                            </Suspense>
                        </dd>
                    </div>
                    <div><dt>"Status"</dt><dd>{member.status_joke}</dd></div>
                    <div><dt>"Bio"</dt><dd>{member.bio_one_liner_meme}</dd></div>
                    <div>
                        <dt>"URL"</dt>
                        <dd>
                            <a href=member.links.github target="_blank" rel="noopener noreferrer">
                                {format!("github.com/{}", member.github)}
                            </a>
                        </dd>
                    </div>
                </dl>
                <div class="neofetch-palette" aria-hidden="true">
                    <div class="neofetch-swatches">
                        <span class="swatch swatch--1"/>
                        <span class="swatch swatch--2"/>
                        <span class="swatch swatch--3"/>
                        <span class="swatch swatch--4"/>
                        <span class="swatch swatch--5"/>
                        <span class="swatch swatch--6"/>
                    </div>
                    <div class="neofetch-swatches">
                        <span class="swatch swatch--6"/>
                        <span class="swatch swatch--5"/>
                        <span class="swatch swatch--4"/>
                        <span class="swatch swatch--3"/>
                        <span class="swatch swatch--2"/>
                        <span class="swatch swatch--1"/>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
fn MemberLinksList(links: domain::MemberLinks) -> impl IntoView {
    let has_extra = links.website.is_some() || links.x.is_some() || links.linkedin.is_some();
    has_extra.then(|| {
        view! {
            <ul class="member-links">
                {links.website.map(|url| view! {
                    <li><a href=url target="_blank" rel="noopener noreferrer">"Website ↗"</a></li>
                })}
                {links.x.map(|url| view! {
                    <li><a href=url target="_blank" rel="noopener noreferrer">"X ↗"</a></li>
                })}
                {links.linkedin.map(|url| view! {
                    <li><a href=url target="_blank" rel="noopener noreferrer">"LinkedIn ↗"</a></li>
                })}
            </ul>
        }
    })
}
