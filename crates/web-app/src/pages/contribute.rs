use domain::{DocKind, DocPayload};
use leptos::prelude::*;
use leptos_meta::Title;

#[cfg(feature = "ssr")]
pub type DocFetcher = std::sync::Arc<
    dyn Fn(DocKind) -> std::pin::Pin<Box<dyn std::future::Future<Output = DocPayload> + Send>>
        + Send
        + Sync,
>;

const PR_CHECKS: [(&str, &str); 4] = [
    ("01", "cargo fmt --all -- --check"),
    ("02", "cargo clippy --all-targets -- -D warnings"),
    ("03", "cargo test --workspace"),
    (
        "04",
        "Conventional Commits: feat/fix/docs/refactor/test/chore",
    ),
];

const QUICKSTART_CMD: &str = "\
git clone https://github.com/Hytam-Tech/website.git
cd website
cargo leptos watch";

const CONTRIB_IDEAS: [(&str, &str); 3] = [
    (
        "ui",
        "Tambah tema terminal, poles tampilan/a11y, atau ide easter egg command palette (:)",
    ),
    (
        "rs",
        "Fix bug di crates/domain, content, web-app, atau tambah unit/HTTP smoke test",
    ),
    (
        "doc",
        "Rapikan docs, tambah foto galeri di data/memes.toml, atau lapor bug di Issues",
    ),
];

const ISSUE_LABELS: [&str; 7] = [
    "good-first-issue",
    "bug",
    "enhancement",
    "rust",
    "ui-tmux",
    "security",
    "docs",
];

#[server(name = GetDoc, prefix = "/api", endpoint = "get_doc")]
pub async fn get_doc(kind: DocKind) -> Result<DocPayload, ServerFnError> {
    let fetcher = expect_context::<DocFetcher>();
    Ok(fetcher(kind).await)
}

/// Window `5:contribute` (`/contribute` and `/security`): sanitized `.github` community docs.
#[component]
pub fn ContributePage(#[prop(default = DocKind::Contributing)] doc: DocKind) -> impl IntoView {
    let doc_res = Resource::new(move || doc, get_doc);

    let (title_text, prompt) = match doc {
        DocKind::Contributing => (
            "Contribute — Hytam Tech",
            "guest@hytam:~$ cat .github/CONTRIBUTING.md",
        ),
        DocKind::Security => (
            "Security — Hytam Tech",
            "guest@hytam:~$ cat .github/SECURITY.md",
        ),
    };

    view! {
        <section class="contribute-page" aria-labelledby="doc-heading">
            <Title text=title_text/>
            <p class="tmux-prompt">{prompt}</p>
            <h1 id="doc-heading" class="sr-only">{title_text}</h1>

            <div class="doc-toolbar">
                <div class="members-sort-group" role="navigation" aria-label="Dokumen komunitas">
                    <a
                        href="/contribute"
                        class="tmux-vkey"
                        class:tmux-vkey--armed=move || doc == DocKind::Contributing
                    >
                        "CONTRIBUTING.md"
                    </a>
                    <a
                        href="/security"
                        class="tmux-vkey"
                        class:tmux-vkey--armed=move || doc == DocKind::Security
                    >
                        "SECURITY.md"
                    </a>
                </div>

                <div class="members-sort-group">
                    <a
                        href="https://github.com/Hytam-Tech/website/issues/new"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="tmux-vkey"
                    >
                        "Buka Issue Baru ↗"
                    </a>
                    <a
                        href="https://github.com/Hytam-Tech/website/security/advisories/new"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="tmux-vkey"
                    >
                        "Report Vulnerability (Private) ↗"
                    </a>
                </div>
            </div>

            <div class="about-grid">
                <div class="about-main">
                    <Suspense fallback=move || view! { <p class="tmux-muted">"fetching .github doc..."</p> }>
                        {move || {
                            doc_res.get().map(|res| match res {
                                Err(err) => view! {
                                    <p class="tmux-danger">{format!("gagal memuat dokumen: {err}")}</p>
                                }
                                .into_any(),
                                Ok(payload) => {
                                    let badge = payload.source.badge();
                                    view! {
                                        <p class="repos-status-line">
                                            <span>"source: Hytam-Tech/.github"</span>
                                            <span class="source-badge">{format!("[{badge}]")}</span>
                                        </p>
                                        <article class="md-body" inner_html=payload.html/>
                                    }
                                    .into_any()
                                }
                            })
                        }}
                    </Suspense>

                    <div class="about-card">
                        <p class="tmux-prompt">"$ contrib --ideas"</p>
                        <ul class="about-timeline">
                            {CONTRIB_IDEAS
                                .into_iter()
                                .map(|(tag, desc)| {
                                    view! {
                                        <li>
                                            <span class="about-hash">{tag}</span>
                                            <span>{desc}</span>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </div>

                    <div class="member-actions">
                        <a
                            href="https://github.com/Hytam-Tech/website"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="tmux-vkey"
                        >
                            "Fork / Repo ↗"
                        </a>
                        <a
                            href="https://github.com/Hytam-Tech/website/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="tmux-vkey"
                        >
                            "Good First Issues ↗"
                        </a>
                        <a href="/repos" class="tmux-vkey">"2:repos"</a>
                        <a href="/about" class="tmux-vkey">"3:about"</a>
                    </div>
                </div>

                <aside class="about-aside" aria-label="Panduan cepat kontribusi">
                    <div class="about-card">
                        <p class="tmux-prompt">"$ gh pr checks --required"</p>
                        <ul class="about-timeline">
                            {PR_CHECKS
                                .into_iter()
                                .map(|(step, cmd)| {
                                    view! {
                                        <li>
                                            <span class="about-hash">{step}</span>
                                            <span>{cmd}</span>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </div>

                    <div class="about-card">
                        <p class="tmux-prompt">"$ git clone --quickstart"</p>
                        <pre class="meme-ascii">{QUICKSTART_CMD}</pre>
                    </div>

                    <div class="about-card">
                        <p class="tmux-prompt">"$ contrib --rules"</p>
                        <dl class="about-kv">
                            <div>
                                <dt>"Branch"</dt>
                                <dd>"main"</dd>
                            </div>
                            <div>
                                <dt>"MSRV"</dt>
                                <dd>"Rust 1.88+ (Edition 2024)"</dd>
                            </div>
                            <div>
                                <dt>"License"</dt>
                                <dd>"MIT OR Apache-2.0"</dd>
                            </div>
                            <div>
                                <dt>"Security"</dt>
                                <dd>"Private Advisory Only"</dd>
                            </div>
                            <div>
                                <dt>"Review"</dt>
                                <dd>"PR ngawur = dihitamkan!"</dd>
                            </div>
                        </dl>
                    </div>

                    <div class="about-card">
                        <p class="tmux-prompt">"$ gh label list"</p>
                        <div class="member-stack">
                            {ISSUE_LABELS
                                .into_iter()
                                .map(|lbl| view! { <span class="member-chip">{lbl}</span> })
                                .collect_view()}
                        </div>
                        <p class="tmux-muted">
                            "Sertakan ringkasan perubahan + hasil cargo test di deskripsi PR biar cepat di-merge."
                        </p>
                    </div>
                </aside>
            </div>
        </section>
    }
}
