use domain::{DocKind, DocPayload};
use leptos::prelude::*;
use leptos_meta::Title;

#[cfg(feature = "ssr")]
pub type DocFetcher = std::sync::Arc<
    dyn Fn(DocKind) -> std::pin::Pin<Box<dyn std::future::Future<Output = DocPayload> + Send>>
        + Send
        + Sync,
>;

#[server(GetDoc, "/api")]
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
            "5:contribute — Hytam Tech",
            "guest@hytam:~$ cat .github/CONTRIBUTING.md",
        ),
        DocKind::Security => (
            "5:security — Hytam Tech",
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
        </section>
    }
}
