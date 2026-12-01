use leptos::prelude::*;
use leptos_meta::Title;

#[server(GetAbout, "/api")]
pub async fn get_about() -> Result<String, ServerFnError> {
    let about_html = expect_context::<std::sync::Arc<String>>();
    Ok((*about_html).clone())
}

const STACK_CHIPS: [&str; 10] = [
    "Rust", "Axum", "Leptos", "Tokio", "WASM", "Tower", "Moka", "Docker", "Linux", "tmux",
];

const TIMELINE: [(&str, &str); 4] = [
    (
        "0x01",
        "init: 9 owner ngaku males ngoding tapi langsung buka tmux",
    ),
    (
        "0x02",
        "feat: deklarasi doktrin \"Siap menghitamkan codebase!\"",
    ),
    (
        "0x03",
        "feat: mecut AI sampai kena 429 token limit & compact",
    ),
    (
        "HEAD",
        "release: website SSR + WASM full Rust tanpa JS bloat",
    ),
];

const AI_QUOTA_BARS: [(&str, &str, &str); 4] = [
    ("AI Whip", "98%", "98%"),
    ("Token", "99%", "99% (LIMIT!)"),
    ("Context", "94%", "94% (COMPACT)"),
    ("Ngopi", "100%", "100%"),
];

/// Window `3:about`: `cat README.md` + Hytam Tech story, org stats, stack, & timeline.
#[component]
pub fn AboutPage() -> impl IntoView {
    let about_res = OnceResource::new(get_about());

    view! {
        <section class="about-page" aria-labelledby="about-heading">
            <Title text="3:about — Hytam Tech"/>
            <p class="tmux-prompt">"guest@hytam:~$ cat README.md"</p>
            <h1 id="about-heading" class="sr-only">"Tentang Hytam Tech"</h1>

            <div class="doc-toolbar">
                <span>"Org: Hytam-Tech · Tagline: Rust On TOP!"</span>
                <a
                    href="https://github.com/Hytam-Tech"
                    target="_blank"
                    rel="noopener noreferrer"
                >
                    "github.com/Hytam-Tech ↗"
                </a>
            </div>

            <div class="about-grid">
                <div class="about-main">
                    <Suspense fallback=move || view! { <p class="tmux-muted">"loading README.md..."</p> }>
                        {move || {
                            about_res.get().map(|res| match res {
                                Err(err) => view! {
                                    <p class="tmux-danger">{format!("gagal memuat about.md: {err}")}</p>
                                }
                                .into_any(),
                                Ok(html) => view! {
                                    <article class="md-body" inner_html=html/>
                                }
                                .into_any(),
                            })
                        }}
                    </Suspense>

                    <div class="member-actions">
                        <a href="/members" class="tmux-vkey">"1:members"</a>
                        <a href="/repos" class="tmux-vkey">"2:repos"</a>
                        <a href="/memes" class="tmux-vkey">"4:memes"</a>
                        <a href="/contribute" class="tmux-vkey">"5:contribute"</a>
                    </div>
                </div>

                <aside class="about-aside" aria-label="Ringkasan organisasi Hytam Tech">
                    <div class="about-card">
                        <p class="tmux-prompt">"$ orgctl status --org Hytam-Tech"</p>
                        <div class="gh-stats-grid">
                            <div class="gh-stat-box">
                                <span class="gh-stat-val">"9"</span>
                                <span class="gh-stat-lbl">"Owners"</span>
                            </div>
                            <div class="gh-stat-box">
                                <span class="gh-stat-val">"100%"</span>
                                <span class="gh-stat-lbl">"Rust"</span>
                            </div>
                            <div class="gh-stat-box">
                                <span class="gh-stat-val">"2024"</span>
                                <span class="gh-stat-lbl">"Edition"</span>
                            </div>
                            <div class="gh-stat-box">
                                <span class="gh-stat-val">"0"</span>
                                <span class="gh-stat-lbl">"JS Frmwk"</span>
                            </div>
                        </div>
                        <dl class="about-kv">
                            <div>
                                <dt>"HQ"</dt>
                                <dd>"Ngawi / Remote"</dd>
                            </div>
                            <div>
                                <dt>"Motto"</dt>
                                <dd>"Siap menghitamkan repo!"</dd>
                            </div>
                            <div>
                                <dt>"Engine"</dt>
                                <dd>"Axum + Leptos SSR/WASM"</dd>
                            </div>
                            <div>
                                <dt>"License"</dt>
                                <dd>"MIT OR Apache-2.0"</dd>
                            </div>
                        </dl>
                    </div>

                    <div class="about-card">
                        <p class="tmux-prompt">"$ cargo tree --depth 1"</p>
                        <div class="member-stack">
                            {STACK_CHIPS
                                .into_iter()
                                .map(|chip| view! { <span class="member-chip">{chip}</span> })
                                .collect_view()}
                        </div>
                    </div>

                    <div class="about-card">
                        <p class="tmux-prompt">"$ git log --reverse --oneline"</p>
                        <ul class="about-timeline">
                            {TIMELINE
                                .into_iter()
                                .map(|(hash, msg)| {
                                    view! {
                                        <li>
                                            <span class="about-hash">{hash}</span>
                                            <span>{msg}</span>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </div>

                    <div class="about-card">
                        <p class="tmux-prompt">"$ ai-quota --live"</p>
                        <div class="htop-meters">
                            {AI_QUOTA_BARS
                                .into_iter()
                                .map(|(label, width, text)| {
                                    let style = format!("width: {width};");
                                    view! {
                                        <div class="htop-meter">
                                            <span class="htop-meter-label">{label}</span>
                                            <div class="htop-bar">
                                                <div class="htop-bar-fill" style=style></div>
                                            </div>
                                            <span class="htop-meter-val">{text}</span>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                </aside>
            </div>
        </section>
    }
}
