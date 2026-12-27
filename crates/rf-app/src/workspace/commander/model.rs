//! Commander selection belongs to a specific painted listing, never a tab selection.
use std::collections::BTreeSet;

pub type Stamp = (u64, u64, u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Switch,
    Mark,
    MarkPattern(bool),
    Invert,
    Enter,
    Parent,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Help,
    View,
    Edit,
    Copy,
    Move,
    MkDir,
    Delete,
    Quit,
    Undo,
    Redo,
    Refresh,
    Clear,
}
impl Key {
    pub fn needs_destination(self) -> bool {
        matches!(self, Self::Copy | Self::Move)
    }
}

pub const BAR: [(Key, &str); 8] = [
    (Key::Help, "1 Help"),
    (Key::View, "3 View"),
    (Key::Edit, "4 Edit"),
    (Key::Copy, "5 Copy"),
    (Key::Move, "6 RenMov"),
    (Key::MkDir, "7 MkDir"),
    (Key::Delete, "8 Delete"),
    (Key::Quit, "10 Quit"),
];

pub fn key(s: &str, ctrl: bool, shift: bool, other: bool) -> Option<Key> {
    use Key::*;
    if other {
        return None;
    }
    if ctrl {
        return match (s, shift) {
            ("pageup", false) => Some(Parent),
            ("z", false) => Some(Undo),
            ("y", false) | ("z", true) => Some(Redo),
            ("r", false) => Some(Refresh),
            _ => None,
        };
    }
    if shift && !matches!(s, "+" | "*") {
        return None;
    }
    Some(match s {
        "tab" => Switch,
        "insert" => Mark,
        "enter" => Enter,
        "backspace" => Parent,
        "up" => Up,
        "down" => Down,
        "home" => Home,
        "end" => End,
        "pageup" => PageUp,
        "pagedown" => PageDown,
        "+" | "add" | "numpadadd" => MarkPattern(true),
        "-" | "subtract" | "numpadsubtract" => MarkPattern(false),
        "*" | "multiply" | "numpadmultiply" => Invert,
        "escape" => Clear,
        "f1" => Help,
        "f3" => View,
        "f4" => Edit,
        "f5" => Copy,
        "f6" => Move,
        "f7" => MkDir,
        "f8" => Delete,
        "f10" => Quit,
        _ => return None,
    })
}

#[derive(Default)]
pub struct List {
    pub stamp: Option<Stamp>,
    pub cursor: Option<usize>,
    pub marks: BTreeSet<usize>,
    pub changed: bool,
}
impl List {
    pub fn paint(&mut self, stamp: Option<Stamp>, n: usize) {
        if self.stamp != stamp {
            // A watcher can replace an item at the same index. Require an explicit new
            // selection after a refresh; never fall through from lost marks to row 0.
            self.changed |= self.cursor.is_some() || !self.marks.is_empty();
            self.marks.clear();
            self.cursor = (stamp.is_some() && n > 0 && !self.changed).then_some(0);
            self.stamp = stamp;
        }
    }
    pub fn point(&mut self, i: usize, n: usize) {
        if self.stamp.is_some() && i < n {
            self.cursor = Some(i);
            self.changed = false;
        }
    }
    pub fn step(&mut self, k: Key, n: usize) {
        if self.stamp.is_none() || n == 0 {
            return;
        }
        let i = self.cursor.unwrap_or(0);
        let j = match k {
            Key::Mark if self.cursor.is_some() => {
                if !self.marks.remove(&i) {
                    self.marks.insert(i);
                }
                i + 1
            }
            Key::Down if self.cursor.is_some() => i + 1,
            Key::Up => i.saturating_sub(1),
            Key::PageDown => i + 10,
            Key::PageUp => i.saturating_sub(10),
            Key::End => n - 1,
            Key::Clear => {
                self.marks.clear();
                return;
            }
            Key::Mark => return,
            _ => 0,
        };
        self.point(j.min(n - 1), n)
    }
    pub fn targets(&self, live: Option<Stamp>, n: usize) -> Option<Vec<usize>> {
        if live.is_none() || self.stamp != live {
            return None;
        }
        if self.marks.is_empty() {
            return self.cursor.filter(|&i| i < n).map(|i| vec![i]);
        }
        (self.marks.last()? < &n).then(|| self.marks.iter().copied().collect())
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ticket {
    pub side: usize,
    pub session: u64,
    pub action: u64,
    pub source: Stamp,
    pub dest: Option<Stamp>,
}
pub fn ticket(
    side: usize,
    session: u64,
    action: u64,
    painted: [Option<Stamp>; 2],
    live: [Option<Stamp>; 2],
    transfer: bool,
) -> Option<Ticket> {
    let source = live[side]?;
    if painted[side] != Some(source) {
        return None;
    }
    let dest = if transfer {
        if live[1 - side] != painted[1 - side] {
            return None;
        }
        Some(live[1 - side]?)
    } else {
        None
    };
    Some(Ticket {
        side,
        session,
        action,
        source,
        dest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: Option<Stamp> = Some((1, 1, 1));
    const B: Option<Stamp> = Some((2, 2, 2));
    #[test]
    fn symbols_with_shift_and_keypad_aliases() {
        for (symbol, keypad, expected) in [
            ("+", "add", Key::MarkPattern(true)),
            ("*", "multiply", Key::Invert),
            ("-", "subtract", Key::MarkPattern(false)),
        ] {
            assert_eq!(key(symbol, false, symbol != "-", false), Some(expected));
            assert_eq!(key(keypad, false, false, false), Some(expected));
            assert_eq!(key(symbol, false, false, true), None);
        }
    }
    #[test]
    fn every_key_routes_to_current_painted_pane() {
        let mut lists = [List::default(), List::default()];
        lists[0].paint(A, 4);
        lists[1].paint(B, 4);
        lists[0].step(Key::Mark, 4);
        lists[0].step(Key::Mark, 4);
        lists[1].point(3, 4);
        for (k, label) in BAR {
            let name = format!("f{}", label.split_whitespace().next().unwrap());
            assert_eq!(key(&name, false, false, false), Some(k));
            assert_eq!(key(&name, true, false, false), None);
            for i in [0, 1, 0] {
                let t = ticket(i, 1, 1, [A, B], [A, B], k.needs_destination()).unwrap();
                let rows = lists[t.side].targets([A, B][i], 4).unwrap();
                assert_eq!(rows, if i == 0 { vec![0, 1] } else { vec![3] });
                assert!(lists[i].targets(None, 4).is_none());
                assert!(lists[i].targets([B, A][i], 4).is_none());
            }
        }
        assert_eq!(lists[0].cursor, Some(2));
        assert_eq!(key("tab", false, false, false), Some(Key::Switch));
        assert_eq!(key("pageup", true, false, false), Some(Key::Parent));
        assert_eq!(key("delete", false, true, false), None);
    }
    #[test]
    fn blocked_keys_never_borrow_the_opposite_listing() {
        for symbol in [
            "insert", "enter", "+", "-", "*", "up", "down", "home", "end", "pageup", "pagedown",
            "escape", "f3", "f4", "f5", "f6", "f7", "f8",
        ] {
            let k = key(symbol, false, false, false).unwrap();
            for i in 0..2 {
                let live = [A, B];
                let mut one_loading = live;
                one_loading[i] = None;
                assert_eq!(
                    ticket(i, 1, 1, live, one_loading, k.needs_destination()),
                    None
                );
                assert_eq!(
                    ticket(i, 1, 1, one_loading, live, k.needs_destination()),
                    None
                );
                let opposite = ticket(1 - i, 1, 1, live, one_loading, k.needs_destination());
                assert_eq!(opposite.is_none(), matches!(symbol, "f5" | "f6"));
            }
        }
    }

    #[test]
    fn navigation_keeps_marks_until_explicit_clear() {
        let mut list = List::default();
        list.paint(A, 12);
        for (k, expected) in [
            (Key::Mark, 1),
            (Key::End, 11),
            (Key::PageUp, 1),
            (Key::Up, 0),
            (Key::Down, 1),
            (Key::PageDown, 11),
            (Key::Home, 0),
            (Key::End, 11),
        ] {
            list.step(k, 12);
            assert_eq!(list.cursor, Some(expected));
            assert_eq!(list.targets(A, 12), Some(vec![0]));
        }
        list.step(Key::Clear, 12);
        assert_eq!(list.targets(A, 12), Some(vec![11]));
        list.step(Key::Mark, 12);
        assert_eq!(list.cursor, Some(11));
        list.paint(B, 12);
        assert_eq!(list.targets(B, 12), None);
    }
    #[test]
    fn no_retarget_after_refresh_or_during_load() {
        let mut list = List::default();
        list.paint(A, 4);
        list.step(Key::Mark, 4);
        list.paint(None, 4);
        list.step(Key::Mark, 4);
        list.paint(B, 4);
        assert_eq!(list.targets(B, 4), None);
        list.point(3, 4);
        assert_eq!(list.targets(B, 3), None);
        assert_eq!(list.targets(B, 4), Some(vec![3]));
        assert!(ticket(0, 0, 0, [A, B], [None, B], false).is_none());
        for dest in [None, A] {
            assert!(ticket(0, 0, 0, [A, B], [A, dest], true).is_none());
        }
    }
    #[test]
    fn switches_new_sessions_and_changes_revoke_prompts() {
        let get = |i, s, a| ticket(i, s, a, [A, B], [A, B], true).unwrap();
        let t = get(0, 1, 1);
        for other in [get(1, 1, 1), get(0, 2, 1), get(0, 1, 2)] {
            assert_ne!(t, other)
        }
    }
}
