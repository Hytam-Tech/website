use domain::{ThemeId, WindowId};
use leptos::prelude::*;
use leptos_meta::{Meta, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    StaticSegment,
    components::{Route, Router, Routes},
    hooks::use_location,
};

const HYTAM_ASCII: &str = r#"
 _   _ __   __ _____  _    __  __   _____  _____  ____  _   _
| | | |\ \ / /|_   _|/ \  |  \/  | |_   _|| ____|/ ___|| | | |
| |_| | \ V /   | | / _ \ | |\/| |   | |  |  _| | |    | |_| |
|  _  |  | |    | |/ ___ \| |  | |   | |  | |___| |___ |  _  |
|_| |_|  |_|    |_/_/   \_\_|  |_|   |_|  |_____|\____||_| |_|
"#;

/// Document shell rendered by Axum SSR for every page request.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="id" class=ThemeId::default().css_class()>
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

/// Root isomorphic Leptos application with tmux shell and real SSR routes.
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="hytam-main" href="/style/main.css"/>
        <Title text="Hytam Tech — Rust On TOP!"/>
        <Meta name="description" content="Website resmi Hytam Tech bertema sesi tmux Linux, ditulis full Rust."/>

        <Router>
            <div class="tmux-viewport">
                <main class="tmux-pane tmux-pane--active" aria-label="Hytam Tech terminal workspace">
                    <Routes fallback=NotFoundPage>
                        <Route path=StaticSegment("") view=HomePage/>
                        <Route path=StaticSegment("members") view=|| view! { <PlaceholderWindow title="1:members" path="/members"/> }/>
                        <Route path=StaticSegment("repos") view=|| view! { <PlaceholderWindow title="2:repos" path="/repos"/> }/>
                        <Route path=StaticSegment("about") view=|| view! { <PlaceholderWindow title="3:about" path="/about"/> }/>
                        <Route path=StaticSegment("memes") view=|| view! { <PlaceholderWindow title="4:memes" path="/memes"/> }/>
                        <Route path=StaticSegment("contribute") view=|| view! { <PlaceholderWindow title="5:contribute" path="/contribute"/> }/>
                        <Route path=StaticSegment("security") view=|| view! { <PlaceholderWindow title="5:security" path="/security"/> }/>
                    </Routes>
                </main>
                <StatusBar/>
            </div>
        </Router>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    view! {
        <section aria-labelledby="home-heading">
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

#[component]
fn StatusBar() -> impl IntoView {
    let location = use_location();
    let active_window = move || WindowId::from_route(&location.pathname.get());

    view! {
        <nav class="tmux-status-bar" aria-label="Tmux window bar">
            <div class="tmux-status-left">
                <span class="tmux-session-badge">"[hytam]"</span>
                <div class="tmux-windows">
                    {WindowId::ALL
                        .into_iter()
                        .map(|win| {
                            let is_active = move || active_window() == win;
                            view! {
                                <a
                                    href=win.route()
                                    class="tmux-win-tab"
                                    class:tmux-win-tab--active=is_active
                                    aria-current=move || is_active().then_some("page")
                                >
                                    {win.label()}
                                </a>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
            <div class="tmux-status-right">
                <span>"hytam-hq"</span>
                <span>"rust 🦀"</span>
            </div>
        </nav>
    }
}
