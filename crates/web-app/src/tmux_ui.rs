//! Interactive tmux shell: pane tree, status bar, prefix hints, and overlays.
//!
//! All state transitions live in `domain::tmux`; this module only maps DOM events to
//! [`Action`]s and renders the resulting [`TmuxState`].

use domain::{
    Action, Effect as TmuxEffect, InputMode, KeyInput, LayoutNode, PaneId, SplitDir, ThemeId,
    TmuxState, WindowId, key_to_action,
};
use leptos::{ev, prelude::*, wasm_bindgen::JsCast, web_sys};
use leptos_router::{
    NavigateOptions,
    hooks::{use_location, use_navigate},
};

use crate::{
    app::AppRoutes,
    boot::{BootOverlay, MatrixOverlay, dismiss_boot_overlay, should_run_boot_sequence},
    palette::PaletteDialog,
};

/// Prefix commands as `(key, short_hint, tmux_cmd, action)`; shared by hint strip and help dialog.
const BINDINGS: [(&str, &str, &str, Action); 10] = [
    ("n", "next", "next-window", Action::NextWindow),
    ("p", "prev", "previous-window", Action::PrevWindow),
    (
        "%",
        "v-split",
        "split-window -h",
        Action::Split(SplitDir::LeftRight),
    ),
    (
        "\"",
        "h-split",
        "split-window -v",
        Action::Split(SplitDir::TopBottom),
    ),
    ("o", "pane", "select-pane -t :.+", Action::NextPane),
    ("z", "zoom", "resize-pane -Z", Action::ToggleZoom),
    ("d", "detach", "detach-client", Action::Detach),
    ("c", "new", "new-window", Action::NewWindow),
    (":", "cmd", "command-prompt", Action::OpenPalette),
    ("?", "keys", "list-keys", Action::OpenHelp),
];

/// Shared handle every tmux component reads from context.
#[derive(Clone, Copy)]
struct Tmux {
    state: RwSignal<TmuxState>,
    notice: RwSignal<Option<&'static str>>,
    dispatch: Callback<Action>,
    theme: RwSignal<ThemeId>,
    crt: RwSignal<bool>,
    matrix: RwSignal<bool>,
    show_boot: RwSignal<bool>,
}

/// Opens the `:` command palette from any child component inside [`TmuxShell`].
pub fn open_palette() {
    if let Some(tmux) = use_context::<Tmux>() {
        tmux.dispatch.run(Action::OpenPalette);
    }
}

/// True when the key event comes from a form field the user is typing into.
fn in_text_field(event: &web_sys::KeyboardEvent) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok())
        .is_some_and(|el| {
            el.is_content_editable()
                || matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
        })
}

/// Whole tmux viewport: panes, status bar, and overlays. Must live inside a `<Router>`.
#[component]
pub fn TmuxShell() -> impl IntoView {
    let location = use_location();
    let navigate = use_navigate();
    let state = RwSignal::new(TmuxState::new(WindowId::from_route(
        &location.pathname.get_untracked(),
    )));
    let notice = RwSignal::new(None::<&'static str>);
    let theme = RwSignal::new(ThemeId::default());
    let crt = RwSignal::new(false);
    let matrix = RwSignal::new(false);
    let show_boot = RwSignal::new(false);

    let dispatch = Callback::new(move |action: Action| {
        notice.set(None);
        match state.try_update(|s| s.reduce(action)).flatten() {
            Some(TmuxEffect::Navigate(window)) => {
                navigate(window.route(), NavigateOptions::default());
            }
            Some(TmuxEffect::Notice(message)) => notice.set(Some(message)),
            None => {}
        }
    });
    provide_context(Tmux {
        state,
        notice,
        dispatch,
        theme,
        crt,
        matrix,
        show_boot,
    });

    // Run boot sequence once per browser session on `/`, and sync initial theme class.
    Effect::new(move |_| {
        if cfg!(feature = "hydrate") {
            if let Some(root) = leptos::prelude::window()
                .document()
                .and_then(|d| d.document_element())
            {
                let cls = root.class_name();
                if let Some(found) = ThemeId::ALL
                    .into_iter()
                    .find(|t| cls.contains(t.css_class()))
                {
                    theme.set(found);
                }
            }
            if should_run_boot_sequence() {
                show_boot.set(true);
                leptos::prelude::set_timeout(
                    move || dismiss_boot_overlay(show_boot),
                    std::time::Duration::from_millis(2600),
                );
            }
        }
    });

    // URL is the source of truth for the active window (links, back button, SSR).
    Effect::new(move |_| {
        dispatch.run(Action::SyncRoute(WindowId::from_route(
            &location.pathname.get(),
        )));
    });

    let _ = window_event_listener(ev::keydown, move |event: web_sys::KeyboardEvent| {
        let key = event.key();
        if show_boot.get_untracked() {
            if matches!(key.as_str(), "Escape" | "Enter") {
                event.prevent_default();
                dismiss_boot_overlay(show_boot);
            }
            return;
        }
        if matrix.get_untracked() && key == "Escape" {
            event.prevent_default();
            matrix.set(false);
            return;
        }
        let input = KeyInput {
            key: &key,
            ctrl: event.ctrl_key(),
            alt: event.alt_key(),
            meta: event.meta_key(),
        };
        // Typing in a field keeps its keys, except the prefix and Escape.
        let is_prefix = input.ctrl && key.eq_ignore_ascii_case("b");
        if in_text_field(&event) && !is_prefix && key != "Escape" {
            return;
        }
        let mode = state.with_untracked(|s| s.mode);
        if let Some(action) = key_to_action(mode, &input) {
            event.prevent_default();
            dispatch.run(action);
        }
    });

    // Re-render the tree only when the layout or zoom target changes, not on focus or mode,
    // so the routed page inside the primary pane is not remounted on every keypress.
    let panes = Memo::new(move |_| {
        state.with(|s| {
            let window = s.window();
            (window.layout.clone(), window.zoomed.then_some(window.focus))
        })
    });

    view! {
        <div class="tmux-viewport">
            <a href="#main-content" class="skip-link">"Langsung ke konten"</a>
            <main id="main-content" class="tmux-panes" aria-label="Hytam Tech terminal workspace">
                {move || match panes.get() {
                    (_, Some(focus)) => view! { <Pane id=focus/> }.into_any(),
                    (layout, None) => render_node(&layout),
                }}
            </main>
            <Overlays/>
            <BootOverlay show=show_boot/>
            <MatrixOverlay active=matrix/>
            <StatusBar/>
        </div>
    }
}

fn render_node(node: &LayoutNode) -> AnyView {
    match node {
        LayoutNode::Leaf(id) => view! { <Pane id=*id/> }.into_any(),
        LayoutNode::Split { dir, first, second } => {
            let class = match dir {
                SplitDir::LeftRight => "tmux-split tmux-split--lr",
                SplitDir::TopBottom => "tmux-split tmux-split--tb",
            };
            view! {
                <div class=class>{render_node(first)}{render_node(second)}</div>
            }
            .into_any()
        }
    }
}

#[component]
fn Pane(id: PaneId) -> impl IntoView {
    let tmux = expect_context::<Tmux>();
    let active = move || tmux.state.with(|s| s.window().focus == id);

    view! {
        <section
            class="tmux-pane"
            class:tmux-pane--active=active
            aria-label=format!("pane {}", id.0)
        >
            {if id == PaneId::PRIMARY {
                view! { <AppRoutes/> }.into_any()
            } else {
                view! { <ShellPane/> }.into_any()
            }}
        </section>
    }
}

/// Extra panes created by splits: an idle shell prompt for now.
#[component]
fn ShellPane() -> impl IntoView {
    view! {
        <p class="tmux-prompt">
            "guest@hytam:~$ "<span class="tmux-cursor" aria-hidden="true">"▮"</span>
        </p>
        <p class="tmux-muted">"Empty pane. Press Ctrl+B then o to switch panes."</p>
    }
}

#[component]
fn StatusBar() -> impl IntoView {
    let tmux = expect_context::<Tmux>();
    let location = use_location();
    let active_window = move || WindowId::from_route(&location.pathname.get());
    let zoomed = move || tmux.state.with(|s| s.window().zoomed);
    let armed = move || tmux.state.with(|s| s.mode == InputMode::PrefixArmed);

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
                                    {move || (is_active() && zoomed()).then_some(" Z")}
                                </a>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
            <span class="tmux-notice" role="status" aria-live="polite">
                {move || tmux.notice.get()}
            </span>
            <div class="tmux-status-keys">
                <button
                    type="button"
                    class="tmux-vkey"
                    class:tmux-vkey--armed=armed
                    aria-label="Tmux prefix Ctrl+B"
                    aria-pressed=move || if armed() { "true" } else { "false" }
                    on:click=move |_| tmux.dispatch.run(Action::ArmPrefix)
                >
                    "[ ^B ]"
                </button>
                <button
                    type="button"
                    class="tmux-vkey"
                    aria-label="Buka command palette"
                    on:click=move |_| tmux.dispatch.run(Action::OpenPalette)
                >
                    "[:]"
                </button>
                <button
                    type="button"
                    class="tmux-vkey"
                    aria-label="Daftar keybinding"
                    on:click=move |_| tmux.dispatch.run(Action::OpenHelp)
                >
                    "[?]"
                </button>
            </div>
            <div class="tmux-status-right">
                <span>"rust · main"</span>
                <img
                    src="/media/memes/hytam-logo.png"
                    alt="Hytam Tech"
                    class="tmux-status-logo"
                />
            </div>
        </nav>
    }
}

#[component]
fn Overlays() -> impl IntoView {
    let tmux = expect_context::<Tmux>();
    let mode = Memo::new(move |_| tmux.state.with(|s| s.mode));

    move || match mode.get() {
        InputMode::Normal => ().into_any(),
        InputMode::PrefixArmed => view! { <PrefixHints/> }.into_any(),
        InputMode::Palette => view! {
            <PaletteDialog
                on_close=Callback::new(move |()| tmux.dispatch.run(Action::Cancel))
                theme=tmux.theme
                crt=tmux.crt
                matrix=tmux.matrix
                show_boot=tmux.show_boot
            />
        }
        .into_any(),
        InputMode::Help => view! { <HelpDialog/> }.into_any(),
        InputMode::Detached => view! { <DetachedDialog/> }.into_any(),
    }
}

/// Clickable version of the prefix keymap so touch users never need a keyboard.
#[component]
fn PrefixHints() -> impl IntoView {
    let tmux = expect_context::<Tmux>();

    view! {
        <div class="tmux-hints" role="group" aria-label="Select tmux command">
            <span class="tmux-hints-title">"^B →"</span>
            <span class="tmux-muted">"0-5 win"</span>
            {BINDINGS
                .into_iter()
                .map(|(key, short_hint, _, action)| {
                    view! {
                        <button
                            type="button"
                            class="tmux-vkey"
                            on:click=move |_| tmux.dispatch.run(action)
                        >
                            <kbd>{key}</kbd>
                            " "
                            {short_hint}
                        </button>
                    }
                })
                .collect_view()}
            <button
                type="button"
                class="tmux-vkey"
                on:click=move |_| tmux.dispatch.run(Action::Cancel)
            >
                <kbd>"Esc"</kbd>
                " cancel"
            </button>
        </div>
    }
}

#[component]
fn HelpDialog() -> impl IntoView {
    let tmux = expect_context::<Tmux>();

    view! {
        <div class="tmux-overlay" on:click=move |_| tmux.dispatch.run(Action::Cancel)>
            <div
                class="tmux-dialog"
                role="dialog"
                aria-modal="true"
                aria-labelledby="help-title"
                on:click=move |ev| ev.stop_propagation()
            >
                <div class="palette-head">
                    <h2 id="help-title">"tmux keybindings"</h2>
                    <button
                        type="button"
                        class="tmux-vkey"
                        on:click=move |_| tmux.dispatch.run(Action::Cancel)
                    >
                        "[ Esc ]"
                    </button>
                </div>
                <p>
                    "Prefix: "<kbd>"Ctrl+B"</kbd>" (or [ ^B ] in status bar):"
                </p>
                <ul class="tmux-keylist">
                    <li><kbd>"0-5"</kbd>" — select-window"</li>
                    {BINDINGS
                        .into_iter()
                        .map(|(key, _, tmux_cmd, _)| {
                            view! { <li><kbd>{key}</kbd>" — "{tmux_cmd}</li> }
                        })
                        .collect_view()}
                </ul>
                <p class="tmux-muted">
                    "Direct: "<kbd>":"</kbd>" command-prompt, "<kbd>"?"</kbd>
                    " list-keys, "<kbd>"Esc"</kbd>" close."
                </p>
            </div>
        </div>
    }
}

#[component]
fn DetachedDialog() -> impl IntoView {
    let tmux = expect_context::<Tmux>();

    view! {
        <div class="tmux-overlay tmux-overlay--solid">
            <div
                class="tmux-dialog"
                role="dialog"
                aria-modal="true"
                aria-labelledby="detached-title"
            >
                <pre id="detached-title">"[detached (from session hytam)]"</pre>
                <p>"Session still running in background. Press Enter or click to reattach:"</p>
                <button
                    type="button"
                    class="tmux-vkey"
                    on:click=move |_| tmux.dispatch.run(Action::Reattach)
                >
                    "$ tmux attach -t hytam"
                </button>
            </div>
        </div>
    }
}
