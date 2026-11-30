use domain::ThemeId;
use leptos::prelude::*;
use leptos_meta::{Meta, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    ParamSegment, StaticSegment,
    components::{Route, Router, Routes},
};

use crate::{
    pages::{members::MembersPage, repos::ReposPage},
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
        <Stylesheet id="hytam-main" href="/style/main.css"/>
        <Title text="Hytam Tech — Rust On TOP!"/>
        <Meta name="description" content="Website resmi Hytam Tech bertema sesi tmux Linux, ditulis full Rust."/>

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
            <Route path=StaticSegment("about") view=|| view! { <PlaceholderWindow title="3:about" path="/about"/> }/>
            <Route path=StaticSegment("memes") view=|| view! { <PlaceholderWindow title="4:memes" path="/memes"/> }/>
            <Route path=StaticSegment("contribute") view=|| view! { <PlaceholderWindow title="5:contribute" path="/contribute"/> }/>
            <Route path=StaticSegment("security") view=|| view! { <PlaceholderWindow title="5:security" path="/security"/> }/>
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
                    "Selamat datang di markas, Mas. Jangan kaget, di sini semua serba Ngawi."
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
                        <a href="/memes" class="home-menu-item">
                            <span class="home-menu-key">"4:memes"</span>
                            <span class="home-menu-desc">"— tail -f /var/log/meme.log (kualitas jomok, sertifikasi Sungut Lele)"</span>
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
                <div class="home-status-box" aria-label="Ngawi status">
                    <p class="home-status-title">"┌─ ngawi status"</p>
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
                        <div><dt>"lang"</dt><dd>"Rust 2024"</dd></div>
                        <div><dt>"crew"</dt><dd>"9 aktif (Ngawi)"</dd></div>
                        <div><dt>"wm"</dt><dd>"tmux-rs"</dd></div>
                        <div class="home-status-wide">
                            <dt>"health"</dt>
                            <dd><span class="boot-ok">"[ OK ]"</span>" borrow checker galak"</dd>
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
fn PlaceholderWindow(title: &'static str, path: &'static str) -> impl IntoView {
    view! {
        <section>
            <Title text=format!("{title} — Hytam Tech")/>
            <p class="tmux-prompt">{format!("guest@hytam:~$ open {path}")}</p>
            <h1>{title}</h1>
            <p>"Window ini sudah terhubung ke SSR route nyata dan akan diisi penuh di fase berikutnya."</p>
            <p><a href="/">"<- Kembali ke 0:home"</a></p>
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
