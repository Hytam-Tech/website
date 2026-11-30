use leptos::prelude::*;
use leptos_meta::Title;

#[server(GetAbout, "/api")]
pub async fn get_about() -> Result<String, ServerFnError> {
    let about_html = expect_context::<std::sync::Arc<String>>();
    Ok((*about_html).clone())
}

/// Window `3:about`: `cat README.md` + Hytam Tech story & why Rust.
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
                <a href="/contribute" class="tmux-vkey">"5:contribute"</a>
            </div>
        </section>
    }
}
