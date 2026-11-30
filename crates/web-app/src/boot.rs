//! Humorous systemd boot sequence overlay and matrix rain easter egg.

use leptos::prelude::*;

/// Marks the boot sequence as seen in `sessionStorage` and hides the overlay.
pub fn dismiss_boot_overlay(show_boot: RwSignal<bool>) {
    show_boot.set(false);
    #[cfg(feature = "hydrate")]
    {
        if let Ok(Some(storage)) = leptos::prelude::window().session_storage() {
            let _ = storage.set_item("hytam_booted", "1");
        }
    }
}

/// Returns true only on the first visit to `/` when `prefers-reduced-motion` is off.
#[must_use]
pub fn should_run_boot_sequence() -> bool {
    #[cfg(feature = "hydrate")]
    {
        if crate::palette::prefers_reduced_motion() {
            return false;
        }
        let win = leptos::prelude::window();
        let on_home = win.location().pathname().map(|p| p == "/").unwrap_or(false);
        let already_booted = win
            .session_storage()
            .ok()
            .flatten()
            .and_then(|s| s.get_item("hytam_booted").ok().flatten())
            .is_some();
        on_home && !already_booted
    }
    #[cfg(not(feature = "hydrate"))]
    {
        false
    }
}

/// Skippable systemd/dmesg-style boot sequence overlay.
#[component]
pub fn BootOverlay(show: RwSignal<bool>) -> impl IntoView {
    move || {
        show.get().then(|| {
            view! {
                <div
                    class="tmux-overlay tmux-overlay--solid boot-overlay"
                    role="dialog"
                    aria-modal="true"
                    aria-label="HytamOS boot sequence"
                >
                    <div class="tmux-dialog boot-box">
                        <pre class="tmux-ascii" aria-hidden="true">
                            "HYTAM-OS 0.8.23 LTS (tty1)\nKernel: rustc 1.100.0-x86_64 | Rust On TOP!"
                        </pre>
                        // TODO(edit-me): log boot sequence palsu.
                        <ul class="boot-log">
                            <li><span class="boot-ok">"[  OK  ]"</span>" Started Borrow Checker daemon."</li>
                            <li><span class="boot-ok">"[  OK  ]"</span>" Mounted /dev/kopi-sachet."</li>
                            <li><span class="boot-fail">"[FAILED]"</span>" Motivasi ngoding (retrying with .unwrap_or_default()...)"</li>
                            <li><span class="boot-ok">"[  OK  ]"</span>" Loaded 9 Hytam Tech Owners."</li>
                            <li><span class="boot-ok">"[  OK  ]"</span>" Reached target Rust On TOP!."</li>
                        </ul>
                        <button
                            type="button"
                            class="tmux-vkey"
                            on:click=move |_| dismiss_boot_overlay(show)
                        >
                            "[ SKIP (Esc / Enter) ]"
                        </button>
                    </div>
                </div>
            }
        })
    }
}

/// Matrix rain easter egg toggled via `:matrix` (disabled when reduced motion is enabled).
#[component]
pub fn MatrixOverlay(active: RwSignal<bool>) -> impl IntoView {
    let columns = [
        "0 1 R U S T 0 1 🦀",
        "H Y T A M T E C H 1",
        "C A R G O B U I L D",
        "B O R R O W C H K 0",
        "🦀 0 1 0 1 1 0 🦀",
        "T M U X H Q R U S T",
    ];

    move || {
        active.get().then(|| {
            view! {
                <div class="matrix-overlay" role="dialog" aria-label="Matrix easter egg">
                    <div class="matrix-streams" aria-hidden="true">
                        {columns
                            .into_iter()
                            .map(|col| view! { <pre class="matrix-col">{col}</pre> })
                            .collect_view()}
                    </div>
                    <button
                        type="button"
                        class="tmux-vkey matrix-close"
                        on:click=move |_| active.set(false)
                    >
                        "[ Esc ] tutup matrix"
                    </button>
                </div>
            }
        })
    }
}
