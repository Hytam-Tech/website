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
    view! {
        <section class="home-grid" aria-labelledby="home-heading">
            <div class="home-copy">
                <p class="tmux-prompt">"guest@hytam:~$ ssh markas@hytam.tech"</p>
                <pre class="tmux-ascii" aria-hidden="true">{HYTAM_ASCII}</pre>
                <h1 id="home-heading" class="tmux-tagline">"Rust On TOP! — Hytam Tech"</h1>
                <p>
                    "Selamat datang di sesi tmux markas Hytam Tech. Pilih window lewat tab di bawah atau klik link langsung:"
                </p>
                <ul class="tmux-nav-list">
                    <li><a href="/members">"1:members — Lihat 9 owner ala htop"</a></li>
                    <li><a href="/repos">"2:repos — Repo publik GitHub Hytam-Tech"</a></li>
                    <li><a href="/about">"3:about — Kenapa Rust & cat README.md"</a></li>
                    <li><a href="/memes">"4:memes — tail -f /var/log/meme.log"</a></li>
                    <li><a href="/contribute">"5:contribute — CONTRIBUTING.md & SECURITY.md"</a></li>
                </ul>
                // TODO(edit-me): copy petunjuk keybinding.
                <p class="tmux-muted">
                    "Tips: tekan "<kbd>"Ctrl+B"</kbd>" lalu "<kbd>"?"</kbd>" buat daftar keybinding, atau "
                    <kbd>":"</kbd>" buat command palette."
                </p>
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
