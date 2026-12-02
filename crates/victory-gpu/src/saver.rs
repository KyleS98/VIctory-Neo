//! `VICTORY_MEMORY_SAVER=1` (experimental, off): less memory at the peak.
//!
//! One switch for four that each work by themselves too:
//!
//! - `VICTORY_CACHE_FILES_EARLY=1`: the display driver's shader cache files
//!   leave the process's memory a few seconds after the start instead of
//!   when the PC runs short (`crate::residency`). On the test PC that is the
//!   10-11 GB Neo's peak held above Mandy's: NVIDIA's file for the
//!   executable's name, 16 GiB, read whole when the device is made.
//! - `VICTORY_STREAM_BOUND=1`, with `VICTORY_WINDOW_KB=256` and
//!   `VICTORY_WINDOW_TAILS=1`: a mesh's vertex stream read through a root
//!   view is copied up to the next texture in use, not its 4 MiB cell and
//!   2 MiB on (`crate::shadow::find_stream`). After
//!   SandBar-developer/VIctory-SandBar e4142045 (the bound and the index of
//!   live textures) and 9de6e35f (the three together), GPL-3.0.
//!
//! Under the umbrella all four are for NVIDIA's cards only: the first is
//! NVIDIA's file by nature, the other three came from a fork measured on one
//! NVIDIA card. Set by hand, each works on any card, and a value set by hand
//! (`0` included) always wins over the umbrella.

use std::sync::OnceLock;

const NVIDIA: u32 = 0x10DE;

/// The umbrella's members: the switch, the value the umbrella gives it, and
/// what it does (for the start-up line).
const MEMBERS: [(&str, &str, &str); 4] = [
    (
        "VICTORY_CACHE_FILES_EARLY",
        "1",
        "the display driver's shader cache files leave the game's memory a few seconds after the start",
    ),
    (
        "VICTORY_STREAM_BOUND",
        "1",
        "vertex streams are copied up to the next texture in use (after SandBar-developer/VIctory-SandBar e4142045)",
    ),
    ("VICTORY_WINDOW_KB", "256", "windows of title memory on a 256 KiB grid"),
    ("VICTORY_WINDOW_TAILS", "1", "windows of root views begin at the first byte asked for"),
];

/// The adapter's PCI vendor, from where the host is made ([`start`]).
static VENDOR: OnceLock<Option<u32>> = OnceLock::new();

/// The umbrella from its value and the shared experimental switch's: on for
/// `1` only; any other value of its own wins over the experimental one (as
/// `crate::region`'s census switch).
fn umbrella_on(own: Option<&str>, experimental: Option<&str>) -> bool {
    match own.map(str::trim) {
        Some("1") => true,
        Some(_) => false,
        None => experimental.map(str::trim) == Some("1"),
    }
}

fn umbrella() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        // (No shared experimental switch exists yet: when one does, it is
        // passed here.)
        umbrella_on(std::env::var("VICTORY_MEMORY_SAVER").ok().as_deref(), None)
    })
}

/// Where the host is made, before anything reads a member: whether the
/// card is NVIDIA's. A member read before this (none is) takes the card as
/// unknown, which leaves the umbrella out.
pub(crate) fn start(vendor: Option<u32>) {
    let _ = VENDOR.set(vendor);
}

fn nvidia() -> bool {
    VENDOR.get().copied().flatten() == Some(NVIDIA)
}

/// A member's value: its own if set (always, `0` included); else the
/// umbrella's if the umbrella is on and the card is NVIDIA's; else none.
/// For any other name, its own value.
pub(crate) fn setting(name: &str) -> Option<String> {
    member(name, std::env::var(name).ok().as_deref(), umbrella(), nvidia())
}

fn member(name: &str, own: Option<&str>, umbrella: bool, nvidia: bool) -> Option<String> {
    if let Some(own) = own {
        return Some(own.to_owned());
    }
    if !(umbrella && nvidia) {
        return None;
    }
    MEMBERS.iter().find(|m| m.0 == name).map(|m| m.1.to_owned())
}

/// Whether a member's value turns its part on.
fn is_on(name: &str, value: &str) -> bool {
    if name == "VICTORY_WINDOW_KB" {
        value.trim().parse::<u64>().is_ok_and(|kb| kb.is_power_of_two() && (64..4096).contains(&kb))
    } else {
        value == "1"
    }
}

/// The start-up line: once, where the host is made (after [`start`]).
pub(crate) fn announce() {
    let own: Vec<Option<String>> = MEMBERS.iter().map(|m| std::env::var(m.0).ok()).collect();
    if let Some(text) = announce_text(umbrella(), nvidia(), &own) {
        tracing::info!(target: "victory_gpu::memory", "{text}");
    }
}

/// The start-up line for the umbrella and the members' own values (in the
/// order of [`MEMBERS`]); `None` when it says nothing: the umbrella off and
/// neither new part set on by hand (the window switches by themselves are
/// older than this and keep their silence).
fn announce_text(umbrella: bool, nvidia: bool, own: &[Option<String>]) -> Option<String> {
    let mut on = Vec::new();
    let mut out = Vec::new();
    let mut by_hand = Vec::new();
    for (i, &(name, _, what)) in MEMBERS.iter().enumerate() {
        let mine = own.get(i).cloned().flatten();
        let value = member(name, mine.as_deref(), umbrella, nvidia);
        match (&mine, value) {
            (Some(v), Some(_)) if is_on(name, v) => {
                on.push(format!("{what} ({name}={v}, set by hand)"));
                by_hand.push(name);
            }
            (Some(v), _) => {
                if umbrella {
                    out.push(format!("{what} ({name}: set by hand to {v})"));
                }
            }
            (None, Some(v)) => on.push(format!("{what} ({name}={v})")),
            (None, None) => {
                if umbrella {
                    out.push(format!("{what} ({name}: not an NVIDIA card)"));
                }
            }
        }
    }
    // Without the umbrella only the two new parts make it speak.
    if !umbrella && !by_hand.iter().any(|n| *n == "VICTORY_CACHE_FILES_EARLY" || *n == "VICTORY_STREAM_BOUND") {
        return None;
    }
    let mut text = if umbrella {
        String::from("memory saver (VICTORY_MEMORY_SAVER=1, experimental):")
    } else {
        String::from("memory saver parts set by hand:")
    };
    if on.is_empty() {
        text.push_str(" nothing on");
    } else {
        text.push_str(" on: ");
        text.push_str(&on.join("; "));
    }
    if !out.is_empty() {
        text.push_str("; left out: ");
        text.push_str(&out.join("; "));
    }
    let without = if umbrella { "VICTORY_MEMORY_SAVER".to_owned() } else { by_hand.join(" and ") };
    text.push_str(&format!(". If the game crashes or the picture is wrong, start it without {without}"));
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_members_own_value_wins_and_the_umbrella_is_for_nvidia_only() {
        for &(name, value, _) in &MEMBERS {
            // Its own value wins, `0` included, with or without the umbrella.
            assert_eq!(member(name, Some("0"), true, true).as_deref(), Some("0"));
            assert_eq!(member(name, Some("1"), false, false).as_deref(), Some("1"));
            // The umbrella on an NVIDIA card gives the member's value.
            assert_eq!(member(name, None, true, true).as_deref(), Some(value));
            // Not on another card (or one not known), nor without the umbrella.
            assert_eq!(member(name, None, true, false), None);
            assert_eq!(member(name, None, false, true), None);
        }
        assert_eq!(member("VICTORY_CACHE_FILES_EARLY", None, true, true).as_deref(), Some("1"));
        assert_eq!(member("VICTORY_STREAM_BOUND", None, true, true).as_deref(), Some("1"));
        assert_eq!(member("VICTORY_WINDOW_KB", None, true, true).as_deref(), Some("256"));
        assert_eq!(member("VICTORY_WINDOW_TAILS", None, true, true).as_deref(), Some("1"));
        // A name that is not a member gets nothing from the umbrella.
        assert_eq!(member("VICTORY_WINDOW_REACH_KB", None, true, true), None);
    }

    #[test]
    fn the_umbrella_is_on_for_1_only_and_0_wins_over_experimental() {
        assert!(umbrella_on(Some("1"), None));
        assert!(umbrella_on(Some(" 1 "), Some("0")));
        assert!(!umbrella_on(Some("0"), Some("1")));
        assert!(!umbrella_on(Some("yes"), None));
        assert!(!umbrella_on(None, None));
        assert!(umbrella_on(None, Some("1")));
        assert!(!umbrella_on(None, Some("0")));
    }

    #[test]
    fn the_start_up_line_names_each_part_and_how_to_go_back() {
        let none: Vec<Option<String>> = vec![None; 4];
        // Silent with nothing on, and for the older window switches alone.
        assert_eq!(announce_text(false, true, &none), None);
        let windows = vec![None, None, Some("256".to_owned()), Some("1".to_owned())];
        assert_eq!(announce_text(false, true, &windows), None);

        let all = announce_text(true, true, &none).unwrap();
        for name in ["VICTORY_CACHE_FILES_EARLY=1", "VICTORY_STREAM_BOUND=1", "VICTORY_WINDOW_KB=256", "VICTORY_WINDOW_TAILS=1"] {
            assert!(all.contains(name), "{all}");
        }
        assert!(!all.contains("left out"), "{all}");
        assert!(all.ends_with("start it without VICTORY_MEMORY_SAVER"), "{all}");

        // Another card: all four left out, and why.
        let amd = announce_text(true, false, &none).unwrap();
        assert!(amd.contains("nothing on"), "{amd}");
        assert_eq!(amd.matches("not an NVIDIA card").count(), 4, "{amd}");

        // One set by hand to 0 is left out and said so.
        let zero = vec![None, Some("0".to_owned()), None, None];
        let t = announce_text(true, true, &zero).unwrap();
        assert!(t.contains("VICTORY_STREAM_BOUND: set by hand to 0"), "{t}");
        assert!(t.contains("VICTORY_CACHE_FILES_EARLY=1"), "{t}");

        // A new part by itself names its own switch.
        let early = vec![Some("1".to_owned()), None, None, None];
        let t = announce_text(false, false, &early).unwrap();
        assert!(t.contains("VICTORY_CACHE_FILES_EARLY=1, set by hand"), "{t}");
        assert!(t.ends_with("start it without VICTORY_CACHE_FILES_EARLY"), "{t}");
    }
}
