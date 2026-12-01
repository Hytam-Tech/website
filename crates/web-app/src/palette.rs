//! Interactive `:` command palette, Tab autocomplete, history, and theme persistence.

use domain::{CommandEffect, ThemeId, autocomplete, execute_command, parse_command};
use leptos::{ev, html, prelude::*};
use leptos_router::{NavigateOptions, hooks::use_navigate};

/// Applies `theme` and optional CRT scanline class to `<html>`, persisting to cookie + `localStorage`.
pub fn apply_theme_to_dom(theme: ThemeId, crt: bool) {
    #[cfg(feature = "hydrate")]
    {
        use leptos::wasm_bindgen::JsCast;
        let win = leptos::prelude::window();
        if let Some(doc) = win.document() {
            if let Some(root) = doc.document_element() {
                let mut cls = theme.css_class().to_string();
                if crt {
                    cls.push_str(" crt-enabled");
                }
                root.set_class_name(&cls);
            }
            if let Ok(html_doc) = doc.dyn_into::<web_sys::HtmlDocument>() {
                let _ = html_doc.set_cookie(&format!(
                    "hytam_theme={}; path=/; max-age=31536000; SameSite=Lax",
                    theme.as_str()
                ));
            }
        }
        if let Ok(Some(storage)) = win.local_storage() {
            let _ = storage.set_item("hytam_theme", theme.as_str());
        }
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = (theme, crt);
}

/// Checks `prefers-reduced-motion: reduce` in the browser (defaults to `true` on SSR).
#[must_use]
pub fn prefers_reduced_motion() -> bool {
    #[cfg(feature = "hydrate")]
    {
        leptos::prelude::window()
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches())
    }
    #[cfg(not(feature = "hydrate"))]
    {
        true
    }
}

/// Interactive `:` command palette dialog with Tab autocomplete, history, and quick theme bar.
#[component]
pub fn PaletteDialog(
    on_close: Callback<()>,
    theme: RwSignal<ThemeId>,
    crt: RwSignal<bool>,
    matrix: RwSignal<bool>,
    show_boot: RwSignal<bool>,
) -> impl IntoView {
    let navigate = use_navigate();
    let input_ref = NodeRef::<html::Input>::new();
    let input = RwSignal::new(String::new());
    let log = RwSignal::new(vec![(
        "welcome".to_string(),
        "Type help for commands, Tab to autocomplete, ↑/↓ for history.".to_string(),
    )]);
    let history = RwSignal::new(Vec::<String>::new());
    let hist_pos = RwSignal::new(None::<usize>);
    let fortune_tick = RwSignal::new(0usize);

    Effect::new(move |_| {
        if let Some(el) = input_ref.get() {
            let _ = el.focus();
        }
    });

    let switch_theme = move |next: ThemeId| {
        theme.set(next);
        apply_theme_to_dom(next, crt.get_untracked());
    };

    let run_line = move |raw: String| {
        let trimmed = raw.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        history.update(|h| {
            if h.last().map(String::as_str) != Some(&trimmed) {
                h.push(trimmed.clone());
            }
        });
        hist_pos.set(None);
        input.set(String::new());

        match parse_command(&trimmed) {
            Err(err) => {
                log.update(|entries| entries.push((trimmed, err)));
            }
            Ok(cmd) => {
                let tick = fortune_tick.get_untracked();
                fortune_tick.set(tick.wrapping_add(1));
                let outcome = execute_command(&cmd, tick);

                if let Some(out) = outcome.output {
                    log.update(|entries| entries.push((trimmed.clone(), out)));
                }

                if let Some(effect) = outcome.effect {
                    match effect {
                        CommandEffect::Navigate(route) => {
                            navigate(route, NavigateOptions::default());
                            on_close.run(());
                        }
                        CommandEffect::SetTheme(next) => switch_theme(next),
                        CommandEffect::ToggleCrt => {
                            let next_crt = !crt.get_untracked();
                            crt.set(next_crt);
                            apply_theme_to_dom(theme.get_untracked(), next_crt);
                        }
                        CommandEffect::ToggleMatrix => {
                            if prefers_reduced_motion() {
                                log.update(|entries| {
                                    entries.push((
                                        "matrix".to_string(),
                                        "prefers-reduced-motion active: matrix animation disabled."
                                            .to_string(),
                                    ));
                                });
                            } else {
                                matrix.update(|m| *m = !*m);
                                on_close.run(());
                            }
                        }
                        CommandEffect::ReplayBoot => {
                            on_close.run(());
                            show_boot.set(true);
                        }
                        CommandEffect::Clear => log.set(Vec::new()),
                        CommandEffect::Close => on_close.run(()),
                    }
                }
            }
        }
    };

    let on_keydown = move |ev: ev::KeyboardEvent| match ev.key().as_str() {
        "Tab" => {
            ev.prevent_default();
            let current = input.get_untracked();
            let candidates = autocomplete(&current);
            if candidates.len() == 1 {
                input.set(candidates[0].clone());
            } else if candidates.len() > 1 {
                log.update(|entries| {
                    entries.push((format!("{current}<Tab>"), candidates.join("  ")));
                });
            }
        }
        "ArrowUp" => {
            ev.prevent_default();
            let hist = history.get_untracked();
            if hist.is_empty() {
                return;
            }
            let next_idx = match hist_pos.get_untracked() {
                None => hist.len() - 1,
                Some(idx) => idx.saturating_sub(1),
            };
            hist_pos.set(Some(next_idx));
            if let Some(val) = hist.get(next_idx) {
                input.set(val.clone());
            }
        }
        "ArrowDown" => {
            ev.prevent_default();
            let hist = history.get_untracked();
            match hist_pos.get_untracked() {
                None => {}
                Some(idx) if idx + 1 < hist.len() => {
                    let next_idx = idx + 1;
                    hist_pos.set(Some(next_idx));
                    if let Some(val) = hist.get(next_idx) {
                        input.set(val.clone());
                    }
                }
                Some(_) => {
                    hist_pos.set(None);
                    input.set(String::new());
                }
            }
        }
        "Escape" => {
            ev.prevent_default();
            on_close.run(());
        }
        _ => {}
    };

    view! {
        <div class="tmux-overlay" on:click=move |_| on_close.run(())>
            <div
                class="tmux-dialog palette-dialog"
                role="dialog"
                aria-modal="true"
                aria-labelledby="palette-title"
                on:click=move |ev| ev.stop_propagation()
            >
                <div class="palette-head">
                    <h2 id="palette-title">"command palette (:)"</h2>
                    <button
                        type="button"
                        class="tmux-vkey"
                        on:click=move |_| on_close.run(())
                    >
                        "[ Esc ]"
                    </button>
                </div>

                <div class="palette-log" aria-live="polite">
                    {move || {
                        log.get()
                            .into_iter()
                            .map(|(cmd, out)| {
                                view! {
                                    <div class="palette-entry">
                                        <p class="palette-cmd">{format!(": {cmd}")}</p>
                                        <pre class="palette-out">{out}</pre>
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </div>

                <form
                    class="palette-form"
                    on:submit=move |ev| {
                        ev.prevent_default();
                        run_line(input.get_untracked());
                    }
                >
                    <label class="palette-prompt-label" for="palette-input">":"</label>
                    <input
                        id="palette-input"
                        node_ref=input_ref
                        type="text"
                        class="palette-input"
                        autocomplete="off"
                        spellcheck="false"
                        placeholder="help, cd members, theme gruvbox, cowsay hello..."
                        prop:value=move || input.get()
                        on:input=move |ev| input.set(event_target_value(&ev))
                        on:keydown=on_keydown
                    />
                    <button type="submit" class="tmux-vkey">"[Enter]"</button>
                </form>

                <div class="palette-themes" role="group" aria-label="Pilih tema cepat">
                    <span class="tmux-muted">"theme:"</span>
                    {ThemeId::ALL
                        .into_iter()
                        .map(|t| {
                            let active = move || theme.get() == t;
                            view! {
                                <button
                                    type="button"
                                    class="tmux-vkey"
                                    class:tmux-vkey--armed=active
                                    on:click=move |_| switch_theme(t)
                                >
                                    {t.as_str()}
                                </button>
                            }
                        })
                        .collect_view()}
                    <button
                        type="button"
                        class="tmux-vkey"
                        class:tmux-vkey--armed=move || crt.get()
                        on:click=move |_| {
                            let next_crt = !crt.get_untracked();
                            crt.set(next_crt);
                            apply_theme_to_dom(theme.get_untracked(), next_crt);
                        }
                    >
                        "crt"
                    </button>
                </div>
            </div>
        </div>
    }
}
