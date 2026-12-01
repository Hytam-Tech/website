use domain::{DocKind, ThemeId};
use leptos::prelude::*;
use leptos_meta::{Link, Meta, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    ParamSegment, StaticSegment,
    components::{Route, Router, Routes},
};

use crate::{
    pages::{
        about::AboutPage, contribute::ContributePage, members::MembersPage, memes::MemesPage,
        repos::ReposPage,
    },
    tmux_ui::TmuxShell,
};

const HYTAM_ASCII: &str = r#"
██╗  ██╗██╗   ██╗████████╗ █████╗ ███╗   ███╗    ████████╗███████╗ ██████╗██╗  ██╗
██║  ██║╚██╗ ██╔╝╚══██╔══╝██╔══██╗████╗ ████║    ╚══██╔══╝██╔════╝██╔════╝██║  ██║
███████║ ╚████╔╝    ██║   ███████║██╔████╔██║       ██║   █████╗  ██║     ███████║
██╔══██║  ╚██╔╝     ██║   ██╔══██║██║╚██╔╝██║       ██║   ██╔══╝  ██║     ██╔══██║
██║  ██║   ██║      ██║   ██║  ██║██║ ╚═╝ ██║       ██║   ███████╗╚██████╗██║  ██║
╚═╝  ╚═╝   ╚═╝      ╚═╝   ╚═╝  ╚═╝╚═╝     ╚═╝       ╚═╝   ╚══════╝ ╚═════╝╚═╝  ╚═╝
"#;

/// Document shell rendered by Axum SSR for every page request.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    let theme = ssr_theme_from_cookie();

    view! {
        <!DOCTYPE html>
        <html lang="id" class=theme.css_class()>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

fn ssr_theme_from_cookie() -> ThemeId {
    #[cfg(feature = "ssr")]
    {
        if let Some(parts) = use_context::<http::request::Parts>()
            && let Some(cookie) = parts
                .headers
                .get(http::header::COOKIE)
                .and_then(|v| v.to_str().ok())
        {
            return domain::parse_theme_cookie(cookie);
        }
    }
    ThemeId::default()
}

/// Root isomorphic Leptos application: meta tags plus the tmux shell inside the router.
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="hytam-main" href="/style/main.css?v=14"/>
        <Link rel="icon" type_="image/png" href="/media/memes/hytam-logo.png"/>
        <Title text="Hytam Tech"/>
        <Meta name="description" content="Markas resmi Hytam Tech berbasis full Rust & tmux terminal — kenalan dengan 9 admin, repo GitHub live, galeri kelam, dan command palette."/>
        <Meta name="theme-color" content="#e11d48"/>
        <Meta property="og:site_name" content="Hytam Tech"/>
        <Meta property="og:url" content="https://hytamtech.web.id/"/>
        <Meta property="og:title" content="Hytam Tech — Rust On TOP!"/>
        <Meta property="og:description" content="Markas resmi Hytam Tech berbasis full Rust & tmux terminal — kenalan dengan 9 admin, repo GitHub live, galeri kelam, dan command palette."/>
        <Meta property="og:image" content="https://hytamtech.web.id/media/memes/og-preview.jpg"/>
        <Meta property="og:image:type" content="image/jpeg"/>
        <Meta property="og:type" content="website"/>
        <Meta name="twitter:card" content="summary_large_image"/>
        <Meta name="twitter:title" content="Hytam Tech — Rust On TOP!"/>
        <Meta name="twitter:description" content="Markas resmi Hytam Tech berbasis full Rust & tmux terminal — kenalan dengan 9 admin, repo GitHub live, galeri kelam, dan command palette."/>
        <Meta name="twitter:image" content="https://hytamtech.web.id/media/memes/og-preview.jpg"/>

        <Router>
            <TmuxShell/>
        </Router>
    }
}

/// Real SSR routes; rendered inside the primary pane of every tmux window.
#[component]
pub fn AppRoutes() -> impl IntoView {
    view! {
        <Routes fallback=NotFoundPage>
            <Route path=StaticSegment("") view=HomePage/>
            <Route path=StaticSegment("members") view=MembersPage/>
            <Route path=(StaticSegment("members"), ParamSegment("github")) view=MembersPage/>
            <Route path=StaticSegment("repos") view=ReposPage/>
            <Route path=StaticSegment("about") view=AboutPage/>
            <Route path=StaticSegment("gallery") view=MemesPage/>
            <Route path=StaticSegment("memes") view=MemesPage/>
            <Route path=StaticSegment("contribute") view=|| view! { <ContributePage doc=DocKind::Contributing/> }/>
            <Route path=StaticSegment("security") view=|| view! { <ContributePage doc=DocKind::Security/> }/>
        </Routes>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    let login_time = RwSignal::new("just now".to_string());
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        let formatted: String = js_sys::Date::new_0().to_string().into();
        let short = formatted.chars().take(24).collect::<String>();
        if !short.is_empty() {
            login_time.set(short);
        }
    });

    view! {
        <section class="home-grid" aria-labelledby="home-heading">
            <Title text="Home — Hytam Tech"/>
            <div class="home-copy">
                <p class="tmux-prompt">"guest@hytam:~$ ssh markas@hytam.tech"</p>
                <pre class="tmux-ascii" aria-hidden="true">{HYTAM_ASCII}</pre>
                <p class="home-motd">
                    {move || format!(
                        "Last login: {} on pts/0 from ngawi-hq (ssh-ed25519)",
                        login_time.get()
                    )}
                </p>
                <h1 id="home-heading" class="tmux-tagline home-heading">"Rusdi On TOP!"</h1>
                <p class="home-subtitle">"(typo? bukan, Rust-nya emang di-Rusdi-kan)"</p>
                <p>
                    "Selamat datang di markas, Mas. Suki liar mending keluar aja sebelum dihitamkan — ini khusus para member!"
                    <br/>
                    "Borrow checker-nya galak, tapi Mas Rusdi lebih galak."
                </p>
                <ul class="tmux-nav-list">
                    <li>
                        <a href="/members" class="home-menu-item">
                            <span class="home-menu-key">"1:members"</span>
                            <span class="home-menu-desc">"— 100% warga Ngawi, 0% paham lifetime 'a"</span>
                        </a>
                    </li>
                    <li>
                        <a href="/repos" class="home-menu-item">
                            <span class="home-menu-key">"2:repos"</span>
                            <span class="home-menu-desc">"— Repo publik. Cargo build-nya lama, Mas Amba sampai ketiduran"</span>
                        </a>
                    </li>
                    <li>
                        <a href="/about" class="home-menu-item">
                            <span class="home-menu-key">"3:about"</span>
                            <span class="home-menu-desc">"— Kenapa Rust? Karena Rusdi. Titik."</span>
                        </a>
                    </li>
                    <li>
                        <a href="/gallery" class="home-menu-item">
                            <span class="home-menu-key">"4:gallery"</span>
                            <span class="home-menu-desc">"— ls -la ~/gallery (foto kenangan kelam para admin)"</span>
                        </a>
                    </li>
                    <li>
                        <a href="/contribute" class="home-menu-item">
                            <span class="home-menu-key">"5:contribute"</span>
                            <span class="home-menu-desc">"— Bikin PR, Mas. Kalau error, bilang aja \"Ambasing\", lalu cargo clean"</span>
                        </a>
                    </li>
                </ul>
                <p class="tmux-muted">
                    "Tips: "<kbd>"Ctrl+B"</kbd>" lalu "<kbd>"?"</kbd>" buat keybinding, "
                    <kbd>":"</kbd>" buat command palette."
                    <br/>
                    "Kalau panik, "<kbd>":q!"</kbd>" lalu pura-pura gak kenal sama kodenya."
                </p>
                <div class="home-status-box" aria-label="Hytam status">
                    <p class="home-status-title">"┌─ hytam status"</p>
                    <dl class="home-status-grid">
                        <div>
                            <dt>"org"</dt>
                            <dd>
                                <a
                                    href="https://github.com/Hytam-Tech"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                >
                                    "github.com/Hytam-Tech"
                                </a>
                            </dd>
                        </div>
                        <div><dt>"stack"</dt><dd>"Rust 2024"</dd></div>
                        <div><dt>"admin"</dt><dd>"9 admin aktif"</dd></div>
                        <div><dt>"shell"</dt><dd>"tmux-rs"</dd></div>
                        <div class="home-status-wide">
                            <dt>"status"</dt>
                            <dd><span class="boot-ok">"[ OK ]"</span>" siap menghitamkan prod"</dd>
                        </div>
                    </dl>
                </div>
                <button
                    type="button"
                    class="home-prompt-btn"
                    aria-label="Buka command palette"
                    on:click=move |_| crate::tmux_ui::open_palette()
                >
                    "guest@hytam:~$ "
                    <span class="tmux-cursor" aria-hidden="true">"▮"</span>
                </button>
            </div>
            <div class="home-art" aria-hidden="true">
                <img
                    src="/media/memes/hytam-mascot.png"
                    alt=""
                    class="home-mascot-img"
                    decoding="async"
                />
            </div>
        </section>
    }
}

#[component]
fn NotFoundPage() -> impl IntoView {
    view! {
        <section>
            <Title text="404 — Hytam Tech"/>
            <p class="tmux-prompt">"guest@hytam:~$ cd ?"</p>
            <h1>"zsh: no such file or directory (404)"</h1>
            <p><a href="/">"Kembali ke 0:home"</a></p>
        </section>
    }
}
