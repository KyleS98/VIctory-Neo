//! `VICTORY_MEMORY_SAVER=1` (experimental, off): less memory at the peak.
//!
//! One switch over the parts measured to pay, each of which works by itself
//! too. So far there is one:
//!
//! - `VICTORY_CACHE_FILES_EARLY=1`: the display driver's shader cache files
//!   leave the process's memory a few seconds after the start instead of
//!   when the PC runs short (`crate::residency`). On the test PC that is the
//!   10-11 GB Neo's peak held above Mandy's: NVIDIA's file for the
//!   executable's name, 16 GiB, read whole when the device is made.
//!
//! Under the umbrella a part is for NVIDIA's cards only (the file is
//! NVIDIA's), and only where the driver's background shader work is off
//! (`crate::host`: the stalls after early passes in November were that work
//! opening a second file; a driver that refuses the switch, or
//! `VICTORY_D3D12_BACKGROUND=1`, leaves the part out). Set by hand, a part
//! works on any card, and a value set by hand (`0` included) always wins
//! over the umbrella.
//!
//! Not a member: the stream bound after SandBar-developer/VIctory-SandBar
//! e4142045 (`VICTORY_STREAM_BOUND=1` with `VICTORY_WINDOW_KB=256` and
//! `VICTORY_WINDOW_TAILS=1`). It was built on 2 December (commit 8aadcd2e)
//! and taken out again: in its one run beside main it committed 2.1 GB more
//! (39.8 against 37.7 GB) and held 0.8 GB more of the PC memory shared with
//! the card, because each stream address named a window of its own (17,004
//! pieces against 1,600 windows). `docs/neo-changes.md`, item 50, has what a
//! second try needs.

use std::sync::OnceLock;

const NVIDIA: u32 = 0x10DE;

/// The umbrella's members: the switch, the value the umbrella gives it, and
/// what it does (for the start-up line).
const MEMBERS: [(&str, &str, &str); 1] = [(
    "VICTORY_CACHE_FILES_EARLY",
    "1",
    "the display driver's shader cache files leave the game's memory a few seconds after the start",
)];

/// The adapter's PCI vendor and whether the driver's background shader work
/// is off, from where the host is made ([`start`]).
static CARD: OnceLock<(Option<u32>, bool)> = OnceLock::new();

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

/// Where the host is made, before anything reads a member: the card's
/// vendor, and whether the driver's background shader work is off (asked
/// for and taken). A member read before this (none is: the first reader is
/// the submissions' sweep) takes the card as unknown, which leaves the
/// umbrella out.
pub(crate) fn start(vendor: Option<u32>, background_off: bool) {
    let _ = CARD.set((vendor, background_off));
}

/// Why the umbrella leaves its parts out on this card, if it does.
fn left_out() -> Option<&'static str> {
    let (vendor, background_off) = CARD.get().copied().unwrap_or((None, false));
    why_left_out(vendor, background_off)
}

fn why_left_out(vendor: Option<u32>, background_off: bool) -> Option<&'static str> {
    if vendor != Some(NVIDIA) {
        Some("not an NVIDIA card")
    } else if !background_off {
        Some("the driver's background shader work is on")
    } else {
        None
    }
}

/// A member's value: its own if set (always, `0` included); else the
/// umbrella's if the umbrella is on and the card takes it; else none.
/// For any other name, its own value.
pub(crate) fn setting(name: &str) -> Option<String> {
    member(name, std::env::var(name).ok().as_deref(), umbrella(), left_out().is_none())
}

fn member(name: &str, own: Option<&str>, umbrella: bool, card: bool) -> Option<String> {
    if let Some(own) = own {
        return Some(own.to_owned());
    }
    if !(umbrella && card) {
        return None;
    }
    MEMBERS.iter().find(|m| m.0 == name).map(|m| m.1.to_owned())
}

/// The start-up line: once, where the host is made (after [`start`]).
pub(crate) fn announce() {
    let own: Vec<Option<String>> = MEMBERS.iter().map(|m| std::env::var(m.0).ok()).collect();
    if let Some(text) = announce_text(umbrella(), left_out(), &own) {
        tracing::info!(target: "victory_gpu::memory", "{text}");
    }
}

/// The start-up line for the umbrella, why the card leaves its parts out (if
/// it does) and the members' own values (in the order of [`MEMBERS`]);
/// `None` when it says nothing: the umbrella off and no part set on by hand.
fn announce_text(umbrella: bool, left_out: Option<&str>, own: &[Option<String>]) -> Option<String> {
    let mut on = Vec::new();
    let mut out = Vec::new();
    let mut by_hand = Vec::new();
    for (i, &(name, _, what)) in MEMBERS.iter().enumerate() {
        let mine = own.get(i).cloned().flatten();
        let value = member(name, mine.as_deref(), umbrella, left_out.is_none());
        match (&mine, value) {
            (Some(v), _) if v == "1" => {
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
                    out.push(format!("{what} ({name}: {})", left_out.unwrap_or("off")));
                }
            }
        }
    }
    if !umbrella && by_hand.is_empty() {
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
    // (A part set on by hand stays on without the umbrella: both are named.)
    let mut without = Vec::new();
    if umbrella {
        without.push("VICTORY_MEMORY_SAVER");
    }
    without.extend(by_hand);
    text.push_str(&format!(". If the game crashes or the picture is wrong, start it without {}", without.join(" and ")));
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_members_own_value_wins_and_the_umbrella_is_for_cards_that_take_it() {
        for &(name, value, _) in &MEMBERS {
            // Its own value wins, `0` included, with or without the umbrella.
            assert_eq!(member(name, Some("0"), true, true).as_deref(), Some("0"));
            assert_eq!(member(name, Some("1"), false, false).as_deref(), Some("1"));
            // The umbrella on a card that takes it gives the member's value.
            assert_eq!(member(name, None, true, true).as_deref(), Some(value));
            // Not on another card (or one not known), nor without the umbrella.
            assert_eq!(member(name, None, true, false), None);
            assert_eq!(member(name, None, false, true), None);
        }
        assert_eq!(member("VICTORY_CACHE_FILES_EARLY", None, true, true).as_deref(), Some("1"));
        // Names that are not members get nothing from the umbrella: the
        // stream bound and the window switches were taken out of it.
        for name in ["VICTORY_STREAM_BOUND", "VICTORY_WINDOW_KB", "VICTORY_WINDOW_TAILS", "VICTORY_WINDOW_REACH_KB"] {
            assert_eq!(member(name, None, true, true), None, "{name}");
        }
    }

    #[test]
    fn the_umbrella_is_left_out_off_nvidia_and_with_the_drivers_background_work_on() {
        assert_eq!(why_left_out(Some(NVIDIA), true), None);
        assert_eq!(why_left_out(Some(NVIDIA), false), Some("the driver's background shader work is on"));
        // (AMD, Intel, not known: whatever the background work.)
        for vendor in [Some(0x1002), Some(0x8086), None] {
            assert_eq!(why_left_out(vendor, true), Some("not an NVIDIA card"));
            assert_eq!(why_left_out(vendor, false), Some("not an NVIDIA card"));
        }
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
        let none: Vec<Option<String>> = vec![None; MEMBERS.len()];
        // Silent with nothing on.
        assert_eq!(announce_text(false, None, &none), None);
        assert_eq!(announce_text(false, Some("not an NVIDIA card"), &none), None);
        let zero = vec![Some("0".to_owned())];
        assert_eq!(announce_text(false, None, &zero), None);

        let all = announce_text(true, None, &none).unwrap();
        assert!(all.contains("VICTORY_CACHE_FILES_EARLY=1"), "{all}");
        assert!(!all.contains("left out"), "{all}");
        assert!(!all.contains("VICTORY_STREAM_BOUND") && !all.contains("VICTORY_WINDOW"), "{all}");
        assert!(all.ends_with("start it without VICTORY_MEMORY_SAVER"), "{all}");

        // A card that does not take it: left out, and why.
        for why in ["not an NVIDIA card", "the driver's background shader work is on"] {
            let t = announce_text(true, Some(why), &none).unwrap();
            assert!(t.contains("nothing on"), "{t}");
            assert!(t.contains(&format!("VICTORY_CACHE_FILES_EARLY: {why}")), "{t}");
        }

        // Set by hand to 0: left out and said so.
        let t = announce_text(true, None, &zero).unwrap();
        assert!(t.contains("nothing on"), "{t}");
        assert!(t.contains("VICTORY_CACHE_FILES_EARLY: set by hand to 0"), "{t}");

        // The part by itself names its own switch, on any card.
        let early = vec![Some("1".to_owned())];
        let t = announce_text(false, Some("not an NVIDIA card"), &early).unwrap();
        assert!(t.contains("VICTORY_CACHE_FILES_EARLY=1, set by hand"), "{t}");
        assert!(t.ends_with("start it without VICTORY_CACHE_FILES_EARLY"), "{t}");
        // With the umbrella too, both are named: the part stays on without the umbrella.
        let t = announce_text(true, Some("not an NVIDIA card"), &early).unwrap();
        assert!(t.contains("VICTORY_CACHE_FILES_EARLY=1, set by hand"), "{t}");
        assert!(t.ends_with("start it without VICTORY_MEMORY_SAVER and VICTORY_CACHE_FILES_EARLY"), "{t}");
    }
}
