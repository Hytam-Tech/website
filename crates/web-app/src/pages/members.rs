use domain::{
    Member, MemberSortKey, SortDir, filter_and_sort_members, find_member, member_initials,
};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::{use_params_map, use_query_map};

#[server(GetMembers, "/api")]
pub async fn get_members() -> Result<Vec<Member>, ServerFnError> {
    let members = expect_context::<std::sync::Arc<Vec<Member>>>();
    Ok((*members).clone())
}

/// Window `1:members`: `htop` process table, `grep` filter, `sort -k`, and detail/`neofetch` pane.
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
            <Title text="1:members — Hytam Tech"/>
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
                                        <p class="htop-header">
                                            {format!("Tasks: {total} owners ({shown} shown) | Org: Hytam-Tech | Rust On TOP!")}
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
    let prompt = if neofetch {
        format!("{}@hytam:~$ neofetch", member.github)
    } else {
        format!("{}@hytam:~$ cat profile.txt", member.github)
    };

    view! {
        <p class="tmux-prompt">{prompt}</p>
        {if neofetch {
            view! { <MemberNeofetch pid=pid member=member/> }.into_any()
        } else {
            view! { <MemberProfileCard pid=pid member=member/> }.into_any()
        }}
    }
}

#[component]
fn MemberAvatar(github: String, display_name: String) -> impl IntoView {
    let img_failed = RwSignal::new(false);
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
fn MemberNeofetch(pid: u16, member: Member) -> impl IntoView {
    let initials = member_initials(&member.display_name);
    let ascii_emblem =
        format!("   /\\_/\\\n  ( o.o )  {initials}\n   > ^ <   HYTAM-TECH\n  /|   |\\\n (_|   |_)");

    view! {
        <div class="neofetch-grid">
            <pre class="tmux-ascii" aria-hidden="true">{ascii_emblem}</pre>
            <dl class="neofetch-specs">
                <div><dt>"User"</dt><dd>{format!("{}@hytam-hq", member.github)}</dd></div>
                <div><dt>"Name"</dt><dd>{member.display_name}</dd></div>
                <div><dt>"Role"</dt><dd>{format!("{} (PID {pid})", member.role)}</dd></div>
                <div><dt>"OS"</dt><dd>"HytamOS (Rust On TOP!)"</dd></div>
                <div><dt>"Stack"</dt><dd>{member.stack.join(" · ")}</dd></div>
                <div><dt>"Load"</dt><dd>{format!("CPU {:.1}% | MEM {:.1}%", member.cpu_pct, member.mem_pct)}</dd></div>
                <div><dt>"Status"</dt><dd>{member.status_joke}</dd></div>
                <div>
                    <dt>"GitHub"</dt>
                    <dd>
                        <a href=member.links.github target="_blank" rel="noopener noreferrer">
                            {format!("github.com/{}", member.github)}
                        </a>
                    </dd>
                </div>
            </dl>
        </div>
        <div class="neofetch-swatches" aria-hidden="true">
            <span class="swatch swatch--1"/>
            <span class="swatch swatch--2"/>
            <span class="swatch swatch--3"/>
            <span class="swatch swatch--4"/>
            <span class="swatch swatch--5"/>
            <span class="swatch swatch--6"/>
        </div>
    }
}

#[component]
fn MemberLinksList(links: domain::MemberLinks) -> impl IntoView {
    view! {
        <ul class="member-links">
            <li>
                <a href=links.github target="_blank" rel="noopener noreferrer">"GitHub ↗"</a>
            </li>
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
}
