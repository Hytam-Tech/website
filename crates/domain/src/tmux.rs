//! Pure tmux session state machine: windows, pane layout tree, prefix keymap, and reducer.
//!
//! No framework or browser types live here, so every transition is unit-testable.

use crate::model::WindowId;

/// Upper bound of panes per window; keeps splits readable (tmux: "no space for new pane").
pub const MAX_PANES: usize = 6;

/// Identifier of a pane inside one window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaneId(pub u16);

impl PaneId {
    /// The first pane of every window; it renders the routed page content.
    pub const PRIMARY: Self = Self(0);
}

/// Direction of a split, named after the resulting pane arrangement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDir {
    /// `Ctrl+B %`: panes side by side.
    LeftRight,
    /// `Ctrl+B "`: panes stacked.
    TopBottom,
}

/// Binary tree of panes; every split is 50/50.
// shortcut: no resize ratios, add a `ratio` field when pane resizing is requested.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutNode {
    Leaf(PaneId),
    Split {
        dir: SplitDir,
        first: Box<LayoutNode>,
        second: Box<LayoutNode>,
    },
}

impl LayoutNode {
    /// Panes in visual order (left-to-right, top-to-bottom).
    #[must_use]
    pub fn panes(&self) -> Vec<PaneId> {
        match self {
            Self::Leaf(id) => vec![*id],
            Self::Split { first, second, .. } => {
                let mut all = first.panes();
                all.extend(second.panes());
                all
            }
        }
    }

    /// Replaces leaf `target` with a split holding `target` and `new`. Returns whether it was found.
    fn split(&mut self, target: PaneId, dir: SplitDir, new: PaneId) -> bool {
        match self {
            Self::Leaf(id) if *id == target => {
                *self = Self::Split {
                    dir,
                    first: Box::new(Self::Leaf(target)),
                    second: Box::new(Self::Leaf(new)),
                };
                true
            }
            Self::Leaf(_) => false,
            Self::Split { first, second, .. } => {
                first.split(target, dir, new) || second.split(target, dir, new)
            }
        }
    }
}

/// Pane layout and focus of one tmux window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowState {
    pub layout: LayoutNode,
    pub focus: PaneId,
    pub zoomed: bool,
    next_pane: u16,
}

impl WindowState {
    fn new() -> Self {
        Self {
            layout: LayoutNode::Leaf(PaneId::PRIMARY),
            focus: PaneId::PRIMARY,
            zoomed: false,
            next_pane: 1,
        }
    }

    fn pane_count(&self) -> usize {
        self.layout.panes().len()
    }
}

/// What the keyboard currently means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputMode {
    #[default]
    Normal,
    /// `Ctrl+B` was pressed; the next key is a tmux command.
    PrefixArmed,
    Palette,
    Help,
    Detached,
}

/// A keyboard event reduced to what the keymap needs.
#[derive(Debug, Clone, Copy)]
pub struct KeyInput<'a> {
    /// `KeyboardEvent.key` value (`"n"`, `"%"`, `"Escape"`, `"Shift"`, ...).
    pub key: &'a str,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

/// Everything that can change the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    ArmPrefix,
    /// Leave prefix mode or close an overlay.
    Cancel,
    SelectWindow(usize),
    NextWindow,
    PrevWindow,
    Split(SplitDir),
    NextPane,
    ToggleZoom,
    Detach,
    Reattach,
    NewWindow,
    OpenPalette,
    OpenHelp,
    /// The URL changed outside the keymap (link click, back button).
    SyncRoute(WindowId),
}

/// Side effect the UI layer must perform after a reduction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Navigate(WindowId),
    Notice(&'static str),
}

/// Whole tmux session `hytam`: six fixed windows, each with its own pane tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TmuxState {
    pub active: usize,
    pub mode: InputMode,
    windows: [WindowState; WindowId::ALL.len()],
}

impl TmuxState {
    /// Fresh session attached to `window`.
    #[must_use]
    pub fn new(window: WindowId) -> Self {
        Self {
            active: window.index(),
            mode: InputMode::Normal,
            windows: std::array::from_fn(|_| WindowState::new()),
        }
    }

    /// Currently active window.
    #[must_use]
    pub fn window(&self) -> &WindowState {
        &self.windows[self.active]
    }

    fn window_mut(&mut self) -> &mut WindowState {
        &mut self.windows[self.active]
    }

    /// Applies `action` and returns the side effect the UI must run, if any.
    pub fn reduce(&mut self, action: Action) -> Option<Effect> {
        // Only these keep the current mode; every other command ends prefix/overlay state.
        match action {
            Action::ArmPrefix => {
                self.mode = InputMode::PrefixArmed;
                return None;
            }
            Action::OpenPalette => {
                self.mode = InputMode::Palette;
                return None;
            }
            Action::OpenHelp => {
                self.mode = InputMode::Help;
                return None;
            }
            Action::Detach => {
                self.mode = InputMode::Detached;
                return None;
            }
            Action::SyncRoute(window) => {
                self.active = window.index();
                return None;
            }
            _ => self.mode = InputMode::Normal,
        }

        match action {
            Action::SelectWindow(index) => {
                WindowId::ALL
                    .get(index)
                    .map_or(Some(Effect::Notice("no such window")), |window| {
                        self.active = index;
                        Some(Effect::Navigate(*window))
                    })
            }
            Action::NextWindow => self.step_window(1),
            Action::PrevWindow => self.step_window(WindowId::ALL.len() - 1),
            Action::Split(dir) => self.split_focused(dir),
            Action::NextPane => {
                let window = self.window_mut();
                let panes = window.layout.panes();
                let current = panes.iter().position(|id| *id == window.focus).unwrap_or(0);
                window.focus = panes[(current + 1) % panes.len()];
                window.zoomed = false;
                None
            }
            Action::ToggleZoom => {
                let window = self.window_mut();
                if window.pane_count() > 1 {
                    window.zoomed = !window.zoomed;
                    None
                } else {
                    Some(Effect::Notice("only one pane, nothing to zoom"))
                }
            }
            // TODO(edit-me): pesan easter egg `Ctrl+B c`.
            Action::NewWindow => Some(Effect::Notice(
                "no more windows: ini website, bukan VPS beneran 🦀",
            )),
            Action::Cancel | Action::Reattach => None,
            Action::ArmPrefix
            | Action::OpenPalette
            | Action::OpenHelp
            | Action::Detach
            | Action::SyncRoute(_) => None,
        }
    }

    fn step_window(&mut self, offset: usize) -> Option<Effect> {
        let count = WindowId::ALL.len();
        self.active = (self.active + offset) % count;
        Some(Effect::Navigate(WindowId::ALL[self.active]))
    }

    fn split_focused(&mut self, dir: SplitDir) -> Option<Effect> {
        let window = self.window_mut();
        if window.pane_count() >= MAX_PANES {
            return Some(Effect::Notice("no space for new pane"));
        }
        let new = PaneId(window.next_pane);
        window.next_pane += 1;
        if window.layout.split(window.focus, dir, new) {
            window.focus = new;
            window.zoomed = false;
        }
        None
    }
}

/// Keys that only modify other keys and must never cancel the prefix.
fn is_modifier_key(key: &str) -> bool {
    matches!(
        key,
        "Shift" | "Control" | "Alt" | "AltGraph" | "Meta" | "OS" | "CapsLock"
    )
}

/// Maps a key press to an [`Action`] for the given [`InputMode`].
#[must_use]
pub fn key_to_action(mode: InputMode, input: &KeyInput) -> Option<Action> {
    let KeyInput {
        key,
        ctrl,
        alt,
        meta,
    } = *input;

    match mode {
        InputMode::Normal => {
            if ctrl && !alt && !meta && key.eq_ignore_ascii_case("b") {
                Some(Action::ArmPrefix)
            } else if ctrl || alt || meta {
                None
            } else {
                match key {
                    ":" => Some(Action::OpenPalette),
                    "?" => Some(Action::OpenHelp),
                    _ => None,
                }
            }
        }
        InputMode::PrefixArmed => {
            if is_modifier_key(key) {
                return None;
            }
            Some(match key {
                "n" => Action::NextWindow,
                "p" => Action::PrevWindow,
                "%" => Action::Split(SplitDir::LeftRight),
                "\"" => Action::Split(SplitDir::TopBottom),
                "o" => Action::NextPane,
                "z" => Action::ToggleZoom,
                "d" => Action::Detach,
                "c" => Action::NewWindow,
                ":" => Action::OpenPalette,
                "?" => Action::OpenHelp,
                digit if digit.len() == 1 && digit.as_bytes()[0].is_ascii_digit() => {
                    Action::SelectWindow(usize::from(digit.as_bytes()[0] - b'0'))
                }
                // Escape and any unknown key cancel, like real tmux.
                _ => Action::Cancel,
            })
        }
        InputMode::Palette => (key == "Escape").then_some(Action::Cancel),
        InputMode::Help => (key == "Escape" || key == "?").then_some(Action::Cancel),
        InputMode::Detached => (key == "Enter").then_some(Action::Reattach),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key: &str) -> KeyInput<'_> {
        KeyInput {
            key,
            ctrl: false,
            alt: false,
            meta: false,
        }
    }

    fn press(state: &mut TmuxState, input: KeyInput) -> Option<Effect> {
        key_to_action(state.mode, &input).and_then(|action| state.reduce(action))
    }

    fn prefix(state: &mut TmuxState, k: &str) -> Option<Effect> {
        state.reduce(Action::ArmPrefix);
        press(state, key(k))
    }

    #[test]
    fn ctrl_b_arms_prefix_and_plain_b_does_not() {
        let ctrl_b = KeyInput {
            ctrl: true,
            ..key("b")
        };
        assert_eq!(
            key_to_action(InputMode::Normal, &ctrl_b),
            Some(Action::ArmPrefix)
        );
        assert_eq!(key_to_action(InputMode::Normal, &key("b")), None);
    }

    #[test]
    fn shift_does_not_cancel_prefix_before_percent() {
        let mut state = TmuxState::new(WindowId::Home);
        state.reduce(Action::ArmPrefix);
        assert_eq!(press(&mut state, key("Shift")), None);
        assert_eq!(state.mode, InputMode::PrefixArmed);
        press(&mut state, key("%"));
        assert_eq!(state.window().layout.panes().len(), 2);
        assert_eq!(state.mode, InputMode::Normal);
    }

    #[test]
    fn unknown_key_and_escape_cancel_prefix() {
        for k in ["Escape", "x", "b"] {
            let mut state = TmuxState::new(WindowId::Home);
            prefix(&mut state, k);
            assert_eq!(state.mode, InputMode::Normal, "key {k}");
        }
    }

    #[test]
    fn digits_select_windows_and_out_of_range_notifies() {
        let mut state = TmuxState::new(WindowId::Home);
        assert_eq!(
            prefix(&mut state, "3"),
            Some(Effect::Navigate(WindowId::About))
        );
        assert_eq!(state.active, 3);
        assert_eq!(
            prefix(&mut state, "9"),
            Some(Effect::Notice("no such window"))
        );
        assert_eq!(state.active, 3);
    }

    #[test]
    fn next_and_prev_window_wrap_around() {
        let mut state = TmuxState::new(WindowId::Contribute);
        assert_eq!(
            prefix(&mut state, "n"),
            Some(Effect::Navigate(WindowId::Home))
        );
        assert_eq!(
            prefix(&mut state, "p"),
            Some(Effect::Navigate(WindowId::Contribute))
        );
    }

    #[test]
    fn split_adds_pane_focuses_it_and_caps_at_max() {
        let mut state = TmuxState::new(WindowId::Home);
        prefix(&mut state, "\"");
        assert_eq!(state.window().focus, PaneId(1));
        assert_eq!(
            state.window().layout,
            LayoutNode::Split {
                dir: SplitDir::TopBottom,
                first: Box::new(LayoutNode::Leaf(PaneId(0))),
                second: Box::new(LayoutNode::Leaf(PaneId(1))),
            }
        );
        for _ in 0..MAX_PANES {
            prefix(&mut state, "%");
        }
        assert_eq!(state.window().layout.panes().len(), MAX_PANES);
        assert_eq!(
            prefix(&mut state, "%"),
            Some(Effect::Notice("no space for new pane"))
        );
    }

    #[test]
    fn next_pane_cycles_and_unzooms() {
        let mut state = TmuxState::new(WindowId::Home);
        prefix(&mut state, "%");
        prefix(&mut state, "z");
        assert!(state.window().zoomed);
        prefix(&mut state, "o");
        assert_eq!(state.window().focus, PaneId(0));
        assert!(!state.window().zoomed);
    }

    #[test]
    fn zoom_needs_more_than_one_pane() {
        let mut state = TmuxState::new(WindowId::Home);
        assert_eq!(
            prefix(&mut state, "z"),
            Some(Effect::Notice("only one pane, nothing to zoom"))
        );
        assert!(!state.window().zoomed);
    }

    #[test]
    fn layouts_are_independent_per_window() {
        let mut state = TmuxState::new(WindowId::Home);
        prefix(&mut state, "%");
        prefix(&mut state, "1");
        assert_eq!(state.window().layout.panes().len(), 1);
        prefix(&mut state, "0");
        assert_eq!(state.window().layout.panes().len(), 2);
    }

    #[test]
    fn detach_blocks_keys_until_enter() {
        let mut state = TmuxState::new(WindowId::Home);
        prefix(&mut state, "d");
        assert_eq!(state.mode, InputMode::Detached);
        assert_eq!(press(&mut state, key("n")), None);
        assert_eq!(state.mode, InputMode::Detached);
        press(&mut state, key("Enter"));
        assert_eq!(state.mode, InputMode::Normal);
    }

    #[test]
    fn overlays_open_and_close_with_escape() {
        let mut state = TmuxState::new(WindowId::Home);
        press(&mut state, key(":"));
        assert_eq!(state.mode, InputMode::Palette);
        press(&mut state, key("Escape"));
        assert_eq!(state.mode, InputMode::Normal);
        press(&mut state, key("?"));
        assert_eq!(state.mode, InputMode::Help);
        press(&mut state, key("?"));
        assert_eq!(state.mode, InputMode::Normal);
    }

    #[test]
    fn sync_route_changes_window_without_touching_mode() {
        let mut state = TmuxState::new(WindowId::Home);
        state.reduce(Action::OpenHelp);
        state.reduce(Action::SyncRoute(WindowId::Repos));
        assert_eq!(state.active, 2);
        assert_eq!(state.mode, InputMode::Help);
    }

    #[test]
    fn new_window_is_an_easter_egg_notice() {
        let mut state = TmuxState::new(WindowId::Home);
        assert!(matches!(prefix(&mut state, "c"), Some(Effect::Notice(_))));
        assert_eq!(state.active, 0);
    }
}
