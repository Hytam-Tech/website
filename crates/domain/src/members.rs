//! Pure filtering, sorting, PID assignment, and ASCII initials for `1:members`.

use crate::model::Member;

/// Column key for `sort -k` in the `htop` member table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MemberSortKey {
    #[default]
    Pid,
    User,
    Cpu,
    Mem,
}

impl MemberSortKey {
    /// Canonical query parameter value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pid => "pid",
            Self::User => "user",
            Self::Cpu => "cpu",
            Self::Mem => "mem",
        }
    }

    /// Parses a sort key case-insensitively, defaulting to [`MemberSortKey::Pid`].
    #[must_use]
    pub fn from_str_lossy(input: &str) -> Self {
        match input.trim().to_ascii_lowercase().as_str() {
            "user" | "github" => Self::User,
            "cpu" => Self::Cpu,
            "mem" => Self::Mem,
            _ => Self::Pid,
        }
    }
}

/// Sort direction for `htop` columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortDir {
    #[default]
    Asc,
    Desc,
}

impl SortDir {
    /// Flips between ascending and descending order.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Asc => Self::Desc,
            Self::Desc => Self::Asc,
        }
    }
}

/// Stable synthetic PID (`1001..`) derived from a member's index in `members.toml`.
#[must_use]
pub fn member_pid(index: usize) -> u16 {
    1001 + u16::try_from(index).unwrap_or(0)
}

/// Up to two uppercase initials for the ASCII avatar fallback box.
#[must_use]
pub fn member_initials(display_name: &str) -> String {
    let words: Vec<&str> = display_name.split_whitespace().collect();
    let initials: String = match words.as_slice() {
        [] => String::new(),
        [single] => single
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .take(2)
            .collect(),
        [first, .., last] => first
            .chars()
            .next()
            .into_iter()
            .chain(last.chars().next())
            .collect(),
    };

    if initials.is_empty() {
        "HT".to_string()
    } else {
        initials.to_ascii_uppercase()
    }
}

/// Filters `members` like `grep` (case-insensitive) and sorts them with stable PIDs.
#[must_use]
pub fn filter_and_sort_members<'a>(
    members: &'a [Member],
    query: &str,
    sort_key: MemberSortKey,
    sort_dir: SortDir,
) -> Vec<(u16, &'a Member)> {
    let q = query.trim().to_ascii_lowercase();
    let mut rows: Vec<(u16, &'a Member)> = members
        .iter()
        .enumerate()
        .map(|(idx, member)| (member_pid(idx), member))
        .filter(|(_, m)| {
            q.is_empty()
                || m.github.to_ascii_lowercase().contains(&q)
                || m.display_name.to_ascii_lowercase().contains(&q)
                || m.bio_one_liner_meme.to_ascii_lowercase().contains(&q)
                || m.status_joke.to_ascii_lowercase().contains(&q)
                || m.stack.iter().any(|s| s.to_ascii_lowercase().contains(&q))
        })
        .collect();

    rows.sort_by(|(pid_a, a), (pid_b, b)| {
        let ord = match sort_key {
            MemberSortKey::Pid => pid_a.cmp(pid_b),
            MemberSortKey::User => a
                .github
                .to_ascii_lowercase()
                .cmp(&b.github.to_ascii_lowercase()),
            MemberSortKey::Cpu => a.cpu_pct.total_cmp(&b.cpu_pct),
            MemberSortKey::Mem => a.mem_pct.total_cmp(&b.mem_pct),
        };
        let ordered = match sort_dir {
            SortDir::Asc => ord,
            SortDir::Desc => ord.reverse(),
        };
        ordered.then_with(|| pid_a.cmp(pid_b))
    });

    rows
}

/// Finds a member by GitHub handle (case-insensitive) together with their stable PID.
#[must_use]
pub fn find_member<'a>(members: &'a [Member], github: &str) -> Option<(u16, &'a Member)> {
    members
        .iter()
        .enumerate()
        .find(|(_, m)| m.github.eq_ignore_ascii_case(github))
        .map(|(idx, m)| (member_pid(idx), m))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::MemberLinks;

    fn sample_member(name: &str, github: &str, stack: &[&str], cpu: f32, mem: f32) -> Member {
        Member {
            display_name: name.to_string(),
            github: github.to_string(),
            role: "Owner".to_string(),
            bio_one_liner_meme: format!("bio of {github}"),
            stack: stack.iter().map(|s| (*s).to_string()).collect(),
            status_joke: "ngopi".to_string(),
            cpu_pct: cpu,
            mem_pct: mem,
            links: MemberLinks {
                github: format!("https://github.com/{github}"),
                ..Default::default()
            },
        }
    }

    fn sample_list() -> Vec<Member> {
        vec![
            sample_member("Lucians K.", "luciaans", &["Rust", "Leptos"], 91.2, 27.3),
            sample_member("awe", "aw4e", &["Rust", "CLI"], 88.1, 24.5),
            sample_member("Chandra Adi", "ScaredChallenger", &["Systems"], 64.0, 19.5),
        ]
    }

    #[test]
    fn filter_keeps_stable_pid_and_matches_stack_or_handle() {
        let members = sample_list();
        let res = filter_and_sort_members(&members, "cli", MemberSortKey::Pid, SortDir::Asc);
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].0, 1002);
        assert_eq!(res[0].1.github, "aw4e");

        let by_handle =
            filter_and_sort_members(&members, "SCARED", MemberSortKey::Pid, SortDir::Asc);
        assert_eq!(by_handle.len(), 1);
        assert_eq!(by_handle[0].0, 1003);
    }

    #[test]
    fn sorts_all_columns_asc_and_desc() {
        let members = sample_list();
        let cpu_desc = filter_and_sort_members(&members, "", MemberSortKey::Cpu, SortDir::Desc);
        assert_eq!(cpu_desc[0].1.github, "luciaans");
        assert_eq!(cpu_desc[2].1.github, "ScaredChallenger");

        let user_asc = filter_and_sort_members(&members, "", MemberSortKey::User, SortDir::Asc);
        assert_eq!(user_asc[0].1.github, "aw4e");
        assert_eq!(user_asc[2].1.github, "ScaredChallenger");

        let mem_asc = filter_and_sort_members(&members, "", MemberSortKey::Mem, SortDir::Asc);
        assert_eq!(mem_asc[0].1.github, "ScaredChallenger");
    }

    #[test]
    fn initials_handles_multi_single_and_empty() {
        assert_eq!(member_initials("Lucians K."), "LK");
        assert_eq!(member_initials("Adibayu Luthfiansyah Setyawan"), "AS");
        assert_eq!(member_initials("awe"), "AW");
        assert_eq!(member_initials("   "), "HT");
    }

    #[test]
    fn find_member_is_case_insensitive() {
        let members = sample_list();
        let found = find_member(&members, "AW4E").expect("aw4e found");
        assert_eq!(found.0, 1002);
        assert_eq!(found.1.display_name, "awe");
        assert!(find_member(&members, "nobody").is_none());
    }
}
