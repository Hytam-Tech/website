//! Pure command palette tokenizer, AST parser, Tab autocomplete, and safe executor.

use crate::model::{ThemeId, WindowId};

/// All supported command names for help and Tab autocomplete.
pub const COMMAND_NAMES: [&str; 16] = [
    "help", "ls", "cd", "cat", "whoami", "neofetch", "fortune", "cowsay", "sudo", "rm", "theme",
    "crt", "matrix", "boot", "clear", "exit",
];

const VIRTUAL_FILES: [&str; 4] = ["README.md", "CONTRIBUTING.md", "SECURITY.md", "profile.txt"];

const WINDOW_TARGETS: [&str; 7] = [
    "home",
    "members",
    "repos",
    "about",
    "gallery",
    "contribute",
    "security",
];

// TODO(edit-me): tambah/ubah koleksi fortune lokal.
const FORTUNES: [&str; 6] = [
    "WHEN YAH JAGO NGODING — sementara `cargo check` dulu.",
    "Borrow checker bukan musuh; dia cuma temen yang terlalu protektif.",
    "It works on my machine -> yaudah kirim laptopnya ke server.",
    "Senior: jangan pakai `.unwrap()` di prod. Junior: `.expect(\"plis jalan\")`.",
    "100 compile errors hilang sekaligus gara-gara satu titik koma.",
    "Males belajar ngoding, tapi `Cargo.lock`-nya 400 crate.",
];

/// Parsed command palette AST.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    Ls,
    Cd(String),
    Cat(String),
    Whoami,
    Neofetch,
    Fortune,
    Cowsay(String),
    Sudo(Vec<String>),
    RmRfRoot,
    Theme(Option<String>),
    Crt,
    Matrix,
    Boot,
    Clear,
    Exit,
}

/// Side effect produced after executing a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandEffect {
    Navigate(&'static str),
    SetTheme(ThemeId),
    ToggleCrt,
    ToggleMatrix,
    ReplayBoot,
    Clear,
    Close,
}

/// Console output + optional UI effect from executing a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutcome {
    pub output: Option<String>,
    pub effect: Option<CommandEffect>,
}

/// Quote-aware whitespace tokenizer (`cowsay "Rust On TOP!"` -> `["cowsay", "Rust On TOP!"]`).
#[must_use]
pub fn tokenize(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;

    for ch in input.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => current.push(ch),
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch.is_whitespace() => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            None => current.push(ch),
        }
    }

    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// Parses raw command palette input into a [`Command`].
pub fn parse_command(input: &str) -> Result<Command, String> {
    let tokens = tokenize(input);
    let Some(head) = tokens.first() else {
        return Err("ketik `help` untuk daftar perintah".to_string());
    };
    let args = &tokens[1..];
    let cmd = head.to_ascii_lowercase();

    match cmd.as_str() {
        "help" | "?" => Ok(Command::Help),
        "ls" | "dir" => Ok(Command::Ls),
        "cd" => Ok(Command::Cd(args.first().cloned().unwrap_or_default())),
        "cat" => Ok(Command::Cat(args.first().cloned().unwrap_or_default())),
        "whoami" => Ok(Command::Whoami),
        "neofetch" => Ok(Command::Neofetch),
        "fortune" => Ok(Command::Fortune),
        "cowsay" => {
            let text = if args.is_empty() {
                "Rust On TOP!".to_string()
            } else {
                args.join(" ")
            };
            Ok(Command::Cowsay(text))
        }
        "sudo" => {
            if is_rm_rf_root(args) {
                Ok(Command::RmRfRoot)
            } else {
                Ok(Command::Sudo(args.to_vec()))
            }
        }
        "rm" if is_rm_rf_root(&tokens) => Ok(Command::RmRfRoot),
        "rm" => Err("rm: hanya mendukung easter egg `rm -rf /` (aman)".to_string()),
        "theme" => Ok(Command::Theme(args.first().cloned())),
        "crt" => Ok(Command::Crt),
        "matrix" => Ok(Command::Matrix),
        "boot" => Ok(Command::Boot),
        "clear" | "cls" => Ok(Command::Clear),
        "exit" | "quit" | "q" => Ok(Command::Exit),
        other => Err(format!(
            "zsh: command not found: {other}. Ketik `help` untuk bantuan."
        )),
    }
}

fn is_rm_rf_root(tokens: &[String]) -> bool {
    let has_rf = tokens
        .iter()
        .any(|t| t == "-rf" || t == "-fr" || t == "-rf/" || t == "--no-preserve-root");
    let has_root = tokens.iter().any(|t| t == "/" || t == "/*" || t == "-rf/");
    has_rf && has_root
}

/// Returns Tab autocomplete candidates for the current input buffer.
#[must_use]
pub fn autocomplete(input: &str) -> Vec<String> {
    let trimmed_start = input.trim_start();
    let ends_with_space = input.chars().last().is_some_and(char::is_whitespace);
    let tokens = tokenize(trimmed_start);

    if tokens.is_empty() || (tokens.len() == 1 && !ends_with_space) {
        let prefix = tokens
            .first()
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        return COMMAND_NAMES
            .iter()
            .filter(|name| name.starts_with(&prefix))
            .map(|name| (*name).to_string())
            .collect();
    }

    let head = tokens[0].to_ascii_lowercase();
    let arg_prefix = if ends_with_space {
        String::new()
    } else {
        tokens.last().cloned().unwrap_or_default()
    };
    let arg_lower = arg_prefix.to_ascii_lowercase();

    match head.as_str() {
        "cd" => WINDOW_TARGETS
            .iter()
            .filter(|w| w.starts_with(&arg_lower))
            .map(|w| format!("cd {w}"))
            .collect(),
        "cat" => VIRTUAL_FILES
            .iter()
            .filter(|f| f.to_ascii_lowercase().starts_with(&arg_lower))
            .map(|f| format!("cat {f}"))
            .collect(),
        "theme" => ThemeId::ALL
            .iter()
            .map(|t| t.as_str())
            .filter(|name| name.starts_with(&arg_lower))
            .map(|name| format!("theme {name}"))
            .collect(),
        _ => Vec::new(),
    }
}

/// Executes a parsed [`Command`] into deterministic text output and an optional UI effect.
#[must_use]
pub fn execute_command(cmd: &Command, fortune_idx: usize) -> CommandOutcome {
    match cmd {
        Command::Help => CommandOutcome {
            output: Some(
                "Perintah tersedia:\n  help            daftar perintah\n  ls              daftar window & file virtual\n  cd <window>     pindah ke home|members|repos|about|memes|contribute|security\n  cat <file>      baca README.md|CONTRIBUTING.md|SECURITY.md|profile.txt\n  whoami          info session\n  neofetch        ringkasan sistem HytamOS\n  fortune         meme/quote acak\n  cowsay <teks>   Ferris berkata\n  theme [nama]    ganti tema (hytam, tokyo-night, gruvbox, catppuccin, dracula, solarized)\n  crt             toggle efek scanline CRT tipis\n  matrix          toggle efek matrix rain\n  boot            putar ulang boot sequence\n  sudo / rm -rf / easter egg aman\n  clear / exit    bersihkan log / tutup palette"
                    .to_string(),
            ),
            effect: None,
        },
        Command::Ls => CommandOutcome {
            output: Some(
                "windows:  0:home  1:members  2:repos  3:about  4:gallery  5:contribute\nfiles:    README.md  CONTRIBUTING.md  SECURITY.md  profile.txt"
                    .to_string(),
            ),
            effect: None,
        },
        Command::Cd(target) => match resolve_window_route(target) {
            Some(route) => CommandOutcome {
                output: Some(format!("cd {route}")),
                effect: Some(CommandEffect::Navigate(route)),
            },
            None => CommandOutcome {
                output: Some(format!(
                    "cd: no such window: {target} (coba: home, members, repos, about, memes, contribute, security)"
                )),
                effect: None,
            },
        },
        Command::Cat(file) => match file.to_ascii_lowercase().as_str() {
            "readme.md" | "about.md" => CommandOutcome {
                output: Some("Hytam Tech — Rust On TOP! (membuka /about)".to_string()),
                effect: Some(CommandEffect::Navigate("/about")),
            },
            "contributing.md" => CommandOutcome {
                output: Some("Membuka panduan kontribusi di /contribute".to_string()),
                effect: Some(CommandEffect::Navigate("/contribute")),
            },
            "security.md" => CommandOutcome {
                output: Some("Membuka Security Policy di /security".to_string()),
                effect: Some(CommandEffect::Navigate("/security")),
            },
            "profile.txt" => CommandOutcome {
                output: Some("Membuka profil 9 Owner di /members".to_string()),
                effect: Some(CommandEffect::Navigate("/members")),
            },
            "" => CommandOutcome {
                output: Some("usage: cat <README.md|CONTRIBUTING.md|SECURITY.md|profile.txt>".to_string()),
                effect: None,
            },
            other => CommandOutcome {
                output: Some(format!("cat: {other}: No such file or directory")),
                effect: None,
            },
        },
        Command::Whoami => CommandOutcome {
            output: Some("guest@hytam-hq (uid=1000 groups=visitors,rust-enjoyers)".to_string()),
            effect: None,
        },
        Command::Neofetch => CommandOutcome {
            output: Some(
                "OS: HytamOS (Rust On TOP!)\nHost: hytam-hq (github.com/Hytam-Tech)\nShell: tmux-rs + Leptos 0.8 + Axum 0.8\nOwners: 9 Rustaceans\nStatus: menunggu cargo build --release"
                    .to_string(),
            ),
            effect: None,
        },
        Command::Fortune => CommandOutcome {
            output: Some(FORTUNES[fortune_idx % FORTUNES.len()].to_string()),
            effect: None,
        },
        Command::Cowsay(text) => CommandOutcome {
            output: Some(format_cowsay(text)),
            effect: None,
        },
        Command::Sudo(args) => {
            let what = if args.is_empty() {
                "anything".to_string()
            } else {
                args.join(" ")
            };
            CommandOutcome {
                output: Some(format!(
                    "[sudo] password for guest: \nguest is not in the sudoers file for `{what}`. This incident will be reported to 9 Hytam Tech Owners."
                )),
                effect: None,
            }
        }
        Command::RmRfRoot => CommandOutcome {
            output: Some(
                "error[E0502]: cannot borrow `/` as mutable because it is also borrowed by 9 Hytam Owners.\nNice try, tidak ada yang terhapus."
                    .to_string(),
            ),
            effect: None,
        },
        Command::Theme(None) => {
            let names: Vec<&str> = ThemeId::ALL.iter().map(|t| t.as_str()).collect();
            CommandOutcome {
                output: Some(format!("Tema tersedia: {}", names.join(", "))),
                effect: None,
            }
        }
        Command::Theme(Some(name)) => match ThemeId::from_name(name) {
            Some(theme) => CommandOutcome {
                output: Some(format!("theme switched -> {}", theme.as_str())),
                effect: Some(CommandEffect::SetTheme(theme)),
            },
            None => CommandOutcome {
                output: Some(format!(
                    "theme tidak dikenal: {name}. Pilihan: hytam, tokyo-night, gruvbox, catppuccin, dracula, solarized"
                )),
                effect: None,
            },
        },
        Command::Crt => CommandOutcome {
            output: Some("toggled CRT scanline overlay".to_string()),
            effect: Some(CommandEffect::ToggleCrt),
        },
        Command::Matrix => CommandOutcome {
            output: Some("toggled matrix mode".to_string()),
            effect: Some(CommandEffect::ToggleMatrix),
        },
        Command::Boot => CommandOutcome {
            output: None,
            effect: Some(CommandEffect::ReplayBoot),
        },
        Command::Clear => CommandOutcome {
            output: None,
            effect: Some(CommandEffect::Clear),
        },
        Command::Exit => CommandOutcome {
            output: None,
            effect: Some(CommandEffect::Close),
        },
    }
}

fn resolve_window_route(target: &str) -> Option<&'static str> {
    let clean = target.trim().trim_start_matches('/').to_ascii_lowercase();
    match clean.as_str() {
        "" | "~" | "home" | "0" => Some(WindowId::Home.route()),
        "members" | "1" => Some(WindowId::Members.route()),
        "repos" | "2" => Some(WindowId::Repos.route()),
        "about" | "3" => Some(WindowId::About.route()),
        "gallery" | "memes" | "4" => Some(WindowId::Memes.route()),
        "contribute" | "5" => Some(WindowId::Contribute.route()),
        "security" => Some("/security"),
        _ => None,
    }
}

fn format_cowsay(text: &str) -> String {
    let len = text.chars().count().max(1);
    let border = "-".repeat(len + 2);
    format!(
        " {border}\n< {text} >\n {border}\n        \\   ^__^\n         \\  (oo)\\_______\n            (__)\\       )\\/\\\n                ||----w |\n                ||     ||"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_handles_quotes_and_spaces() {
        assert_eq!(
            tokenize(r#"cowsay "Rust On TOP!"   'oke'"#),
            vec!["cowsay", "Rust On TOP!", "oke"]
        );
        assert!(tokenize("   ").is_empty());
    }

    #[test]
    fn parse_supports_easter_eggs_and_themes() {
        assert_eq!(parse_command("rm -rf /"), Ok(Command::RmRfRoot));
        assert_eq!(parse_command("sudo rm -rf /*"), Ok(Command::RmRfRoot));
        assert_eq!(
            parse_command("sudo apt update"),
            Ok(Command::Sudo(vec!["apt".into(), "update".into()]))
        );
        assert_eq!(
            parse_command("theme gruvbox"),
            Ok(Command::Theme(Some("gruvbox".into())))
        );
        assert!(parse_command("unknown_cmd").is_err());
    }

    #[test]
    fn autocomplete_completes_commands_and_arguments() {
        assert_eq!(autocomplete("neo"), vec!["neofetch"]);
        assert_eq!(autocomplete("cd mem"), vec!["cd members"]);
        assert_eq!(autocomplete("cd gal"), vec!["cd gallery"]);
        assert_eq!(autocomplete("cd memb"), vec!["cd members"]);
        assert_eq!(autocomplete("theme dr"), vec!["theme dracula"]);
        assert_eq!(autocomplete("cat SEC"), vec!["cat SECURITY.md"]);
    }

    #[test]
    fn execute_produces_expected_effects() {
        let cd = execute_command(&Command::Cd("repos".into()), 0);
        assert_eq!(cd.effect, Some(CommandEffect::Navigate("/repos")));

        let th = execute_command(&Command::Theme(Some("dracula".into())), 0);
        assert_eq!(th.effect, Some(CommandEffect::SetTheme(ThemeId::Dracula)));

        let cow = execute_command(&Command::Cowsay("Halo".into()), 0);
        assert!(cow.output.unwrap().contains("< Halo >"));

        let rm = execute_command(&Command::RmRfRoot, 0);
        assert!(rm.output.unwrap().contains("E0502"));
    }
}
