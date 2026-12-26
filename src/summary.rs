//! What the Joints panel shows, kept small enough for SolidCraft's design listener.
//!
//! SolidCraft 0.53 calls a plugin's listener after every change to the design, while its panel is
//! open, with at most 1,000,000 fuel. Parsing the plugin's own JSON document costs about 200 fuel a
//! byte, so a design with ten joints would already run out. So every run that changes the joints
//! also writes this summary, as plain text, in a file of its own (`panel.tsv`): one line per joint,
//! with its boards, and a print of each board. The listener reads it, measures the bodies once and
//! compares the prints, without parsing JSON. Nothing here needs SolidCraft: it is tested natively.

/// The file the summary is kept in, beside the plugin's document.
pub const FILE: &str = "panel.tsv";

const HEADER: &str = "wood-joinery panel 1";

/// One row of the panel: a joint made, or one an update stopped before.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// The joint's timeline folder; none for a joint waiting for an update.
    pub folder: Option<u64>,
    /// The entry that made it, as "mortise-tenon".
    pub entry: String,
    /// Its folder's name, as "Mortise and tenon: Rail / Stile".
    pub name: String,
    /// The boards it joins, by name.
    pub boards: Vec<String>,
}

/// The rows, the print of each board as the plugin last left it, and the joints whose boards were
/// changed by hand before another joint was made on them (that joint took a new print).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub rows: Vec<Row>,
    pub prints: Vec<(String, u64)>,
    pub stale: Vec<u64>,
    /// The design's signature when the plugin last changed the joints (see `signature`): what
    /// the listener compares on a design too large to compare board by board.
    pub sign: Option<u64>,
}

/// What a row shows in the State column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Made,
    /// Its boards changed since it was made: Update joints makes it again.
    ToUpdate,
    /// Its features are no longer in the timeline (its folder was deleted by hand).
    Gone,
}

impl State {
    /// The English text the panel shows (translated by the plugin's messages).
    pub fn text(self) -> &'static str {
        match self {
            State::Made => "made",
            State::ToUpdate => "to update",
            State::Gone => "gone",
        }
    }
}

/// A name with no tab and no line break, so that it fits in one field of a line.
fn clean(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

impl Summary {
    pub fn to_text(&self) -> String {
        let mut out = String::from(HEADER);
        out.push('\n');
        for r in &self.rows {
            out.push_str(&match r.folder {
                Some(f) => format!("J\t{f}"),
                None => "P\t-".to_owned(),
            });
            out.push('\t');
            out.push_str(&clean(&r.entry));
            out.push('\t');
            out.push_str(&clean(&r.name));
            for b in &r.boards {
                out.push('\t');
                out.push_str(&clean(b));
            }
            out.push('\n');
        }
        for (board, print) in &self.prints {
            out.push_str(&format!("B\t{}\t{print:016x}\n", clean(board)));
        }
        for f in &self.stale {
            out.push_str(&format!("S\t{f}\n"));
        }
        if let Some(g) = self.sign {
            out.push_str(&format!("H\t{g:016x}\n"));
        }
        out
    }

    /// None when the text is not a summary this version wrote.
    pub fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()? != HEADER {
            return None;
        }
        let mut s = Summary::default();
        for line in lines {
            let mut f = line.split('\t');
            match f.next() {
                Some(kind @ ("J" | "P")) => {
                    let folder = f.next()?;
                    let folder = if kind == "J" { Some(folder.parse().ok()?) } else { None };
                    let entry = f.next()?.to_owned();
                    let name = f.next()?.to_owned();
                    s.rows.push(Row { folder, entry, name, boards: f.map(str::to_owned).collect() });
                }
                Some("B") => {
                    let board = f.next()?.to_owned();
                    let print = u64::from_str_radix(f.next()?, 16).ok()?;
                    s.prints.push((board, print));
                }
                Some("S") => s.stale.push(f.next()?.parse().ok()?),
                Some("H") => s.sign = Some(u64::from_str_radix(f.next()?, 16).ok()?),
                // The signature up to 0.24.1, summed up another way: the next run that changes the
                // joints writes the new one.
                Some("G") => {}
                Some("") | None => {}
                Some(_) => return None,
            }
        }
        Some(s)
    }

    pub fn print_of(&self, board: &str) -> Option<u64> {
        self.prints.iter().find(|(b, _)| b == board).map(|(_, p)| *p)
    }

    fn set_print(&mut self, board: &str, print: Option<u64>) {
        self.prints.retain(|(b, _)| b != board);
        if let Some(p) = print {
            self.prints.push((board.to_owned(), p));
        }
    }

    /// After a run that made, changed or removed the joints on `touched` boards: those boards take
    /// their print as it is `now`. A joint on one of them that is not `exempt` (those just made)
    /// keeps showing "to update" when the board had changed by hand since its last print (`before`,
    /// measured when the run began): the run did not make that joint again. A board the summary
    /// has never seen takes its print as it is now.
    pub fn record(&mut self, touched: &[String], before: &[(String, u64)], now: &[(String, u64)], exempt: &[u64]) {
        let find = |list: &[(String, u64)], b: &str| list.iter().find(|(n, _)| n == b).map(|(_, p)| *p);
        // Each board once (a replaced joint and its replacement name the same boards), and every
        // comparison made with the prints as they were before this run.
        let mut boards: Vec<&String> = Vec::new();
        for b in touched {
            if !boards.contains(&b) {
                boards.push(b);
            }
        }
        let by_hand: Vec<bool> = boards
            .iter()
            .map(|b| matches!((self.print_of(b), find(before, b)), (Some(kept), Some(was)) if kept != was))
            .collect();
        for (board, changed_by_hand) in boards.into_iter().zip(by_hand) {
            if changed_by_hand {
                for r in &self.rows {
                    if let Some(f) = r.folder {
                        if !exempt.contains(&f) && r.boards.iter().any(|b| b == board) && !self.stale.contains(&f) {
                            self.stale.push(f);
                        }
                    }
                }
            }
            self.set_print(board, find(now, board));
        }
        let boards: Vec<String> = self.rows.iter().flat_map(|r| r.boards.iter().cloned()).collect();
        for (b, p) in now {
            if boards.contains(b) && self.print_of(b).is_none() {
                self.prints.push((b.clone(), *p));
            }
        }
        // Only the boards of a joint are worth a print; a stale mark goes with its joint.
        self.prints.retain(|(b, _)| boards.contains(b));
        let folders: Vec<u64> = self.rows.iter().filter_map(|r| r.folder).collect();
        self.stale.retain(|f| folders.contains(f));
    }

    /// After an update that made every joint again: every board takes its print as it is now.
    pub fn settle(&mut self, now: &[(String, u64)]) {
        self.stale.clear();
        let boards: Vec<String> = self.rows.iter().flat_map(|r| r.boards.iter().cloned()).collect();
        self.prints = now.iter().filter(|(b, _)| boards.contains(b)).cloned().collect();
    }

    /// Each row's state, with the bodies as they are `now`. `live`, when known, lists the folders
    /// still in the timeline (the listener does not read the timeline: a deleted folder shows on
    /// the next Refresh).
    pub fn states(&self, now: &[(String, u64)], live: Option<&[u64]>) -> Vec<State> {
        self.rows
            .iter()
            .map(|r| {
                let Some(folder) = r.folder else { return State::ToUpdate };
                if live.is_some_and(|l| !l.contains(&folder)) {
                    return State::Gone;
                }
                let moved = r.boards.iter().any(|b| {
                    let now = now.iter().find(|(n, _)| n == b).map(|(_, p)| *p);
                    now.is_none() || now != self.print_of(b)
                });
                if moved || self.stale.contains(&folder) {
                    State::ToUpdate
                } else {
                    State::Made
                }
            })
            .collect()
    }
}

impl Summary {
    /// The boards renamed since the summary was written: a board of a joint that no body is
    /// called any more, and the one body, named nothing the summary knows, that has its print
    /// (a body renamed keeps its volume, area and box). A board renamed and changed at once is
    /// not found here.
    pub fn renames(&self, now: &[(String, u64)], measure: &str) -> Vec<(String, String)> {
        // The listener's usual case, at the cost of one pass: every board is still there.
        if self.prints.iter().all(|(b, _)| now.iter().any(|(n, _)| n == b)) {
            return Vec::new();
        }
        let known = |n: &str| self.prints.iter().any(|(b, _)| b == n);
        let mut found: Vec<(String, String)> = Vec::new();
        for (old, print) in &self.prints {
            if now.iter().any(|(n, _)| n == old) {
                continue;
            }
            // A print holds the body's name: each new body is printed again under the old name.
            let same: Vec<&String> = now
                .iter()
                .filter(|(n, _)| !known(n) && print_as(measure, n, old) == Some(*print))
                .map(|(n, _)| n)
                .collect();
            if let [new] = same.as_slice() {
                if !found.iter().any(|(_, n)| n == *new) {
                    found.push((old.clone(), (*new).clone()));
                }
            }
        }
        found
    }

    /// Renames boards in the rows and their joints' names. A board renamed takes its print as it
    /// is `now` (a print holds the name), which is the one it had under its old name.
    pub fn rename(&mut self, renames: &[(String, String)], now: &[(String, u64)]) {
        if renames.is_empty() {
            return;
        }
        for r in &mut self.rows {
            for b in &mut r.boards {
                *b = renamed(b, renames);
            }
            r.name = renamed_joint(&r.name, renames);
        }
        for (b, p) in &mut self.prints {
            if let Some((_, new)) = renames.iter().find(|(old, _)| old == b) {
                *b = new.clone();
                if let Some((_, print)) = now.iter().find(|(n, _)| n == new) {
                    *p = *print;
                }
            }
        }
    }
}

/// A board's name after `renames`.
pub fn renamed(board: &str, renames: &[(String, String)]) -> String {
    renames.iter().find(|(old, _)| old == board).map_or_else(|| board.to_owned(), |(_, new)| new.clone())
}

/// A joint's name after `renames`: "Mortise and tenon: Rail / Stile" names its boards after the colon.
pub fn renamed_joint(name: &str, renames: &[(String, String)]) -> String {
    match name.split_once(": ") {
        Some((kind, boards)) => {
            let boards: Vec<String> = boards.split(" / ").map(|b| renamed(b, renames)).collect();
            format!("{kind}: {}", boards.join(" / "))
        }
        None => name.to_owned(),
    }
}

impl Summary {
    /// Each row's state as the last run that changed the joints left it, without measuring.
    pub fn stored_states(&self) -> Vec<State> {
        self.rows
            .iter()
            .map(|r| match r.folder {
                Some(f) if !self.stale.contains(&f) => State::Made,
                _ => State::ToUpdate,
            })
            .collect()
    }
}

/// Whether the listener can compare the boards one by one within its 1,000,000 fuel: about
/// 130,000 to start, 11,000 a row of the panel and 48 a byte of the measure (measured with
/// SolidCraft 0.53 on 60 grooves and on a bedside table of 40 bodies). Else it compares the
/// design's signature.
pub fn affordable(rows: usize, measure_bytes: usize) -> bool {
    130_000 + rows * 11_000 + BLANK_UNTIL.saturating_sub(rows) * 5_000 + measure_bytes * 48 <= 900_000
}

/// What the listener can do on a design too large to compare board by board, by the length of the
/// user's parameters: `(sign, table)`, whether it can compare the signature, and whether it can also
/// fill the table. Reading and signing the parameters costs some 2.2 fuel a byte, counted as 2.5
/// (measured on 300 and 1,000 parameters).
pub fn signable(rows: usize, parameter_bytes: usize) -> (bool, bool) {
    let sign = 140_000 + parameter_bytes * 5 / 2;
    (sign <= 900_000, sign + rows * 11_000 + BLANK_UNTIL.saturating_sub(rows) * 5_000 <= 900_000)
}

/// What the listener says when the parameters are too many to compare.
pub const UNKNOWN: &str = "Press Refresh to check the joints.";

/// The listener empties the rows past the last one up to this one: it may not clear the table.
pub const BLANK_UNTIL: usize = 64;

/// Above this many rows, the listener leaves the table as the last run or Refresh filled it and
/// only says whether the design changed: each row costs it about 11,000 fuel.
pub const LISTEN_ROWS: usize = 60;

/// What the listener says when the signature changed: it cannot tell which joints.
pub const CHANGED: &str = "Changed: press Update joints. Refresh shows which joints.";

/// The design's signature: the total area and volume of the bodies (the end of the measure text,
/// rounded to a thousandth) and the user's parameters (their text). A change of size, or of a
/// parameter, changes it; a board moved by hand without a parameter may not.
pub fn signature(measure: &str, parameters: &str) -> u64 {
    let mut p = Print::new();
    if let Some(at) = measure.rfind("\"total\":") {
        let mut s = Scan { b: measure.as_bytes(), i: at };
        s.key();
        if s.eat(b'{') {
            loop {
                s.ws();
                if s.eat(b'}') || s.i >= s.b.len() {
                    break;
                }
                let Some(k) = s.key() else { break };
                match k {
                    b"area_mm2" => p.milli(b'a', s.milli()),
                    b"volume_mm3" => p.milli(b'v', s.milli()),
                    _ => s.skip(),
                }
                s.ws();
                s.eat(b',');
            }
        }
    }
    p.text(parameters.as_bytes());
    p.0
}

/// The line under the table, in English (translated by the plugin's messages).
pub fn status(summary: &Summary, states: &[State]) -> &'static str {
    if summary.rows.is_empty() {
        "No joint yet."
    } else if summary.rows.iter().any(|r| r.folder.is_none()) {
        "Unfinished: press Update joints."
    } else if states.contains(&State::ToUpdate) {
        "Changed: press Update joints."
    } else if states.contains(&State::Gone) {
        "A joint's folder was deleted: press Update joints to forget it."
    } else {
        "Up to date."
    }
}

/// The fields of an entry's form that name its boards, in order: what "Replace with…" fills in
/// when it opens another kind of joint on the same boards.
pub fn pick_fields(entry: &str) -> &'static [&'static str] {
    match entry {
        "mortise-tenon" => &["rail", "stile"],
        "groove" => &["body"],
        _ => &["first", "second"],
    }
}

/// The boards of a joint's record, in the order of its form's fields.
pub fn ordered_boards(fields: &[(String, String)]) -> Vec<String> {
    let order = ["rail", "stile", "first", "second", "body", "panel"];
    let mut out = Vec::new();
    for want in order {
        for (field, name) in fields {
            if field == want && !name.is_empty() && !out.contains(name) {
                out.push(name.clone());
            }
        }
    }
    out
}

/// A print of each body from the text `inspect.measure` returns: its name, volume, area and box,
/// each rounded to a thousandth (equal after a parameter changed back, different after anything
/// moved, grew or was cut). It reads the text in one pass, compares keys as bytes, reads numbers
/// straight into thousandths and copies only the names: SolidCraft measures each body with a
/// dozen other figures, some 500 bytes a body, and the listener's fuel goes by the byte.
pub fn body_prints(measure: &str) -> Vec<(String, u64)> {
    fast_prints(measure.as_bytes()).unwrap_or_else(|| scanned_prints(measure))
}

/// SolidCraft writes each body's keys in alphabetical order: `area_mm2`, `bbox` (`max`, `min`),
/// …, `name`, …, `volume_mm3`. This reads the text once, hopping from quote to quote, and looks
/// only at the keys it needs: an area opens a body, a volume closes it. A body measured with an
/// error has a name and no area; the totals after the list have an area and no name. `None` when
/// the names do not all fall in place (another key order): then the whole text is read
/// (`scanned_prints`), with the same prints.
fn fast_prints(b: &[u8]) -> Option<Vec<(String, u64)>> {
    struct Body<'a> {
        area: Option<i64>,
        corners: [[Option<i64>; 3]; 2],
        name: Option<&'a [u8]>,
    }
    let mut out = Vec::new();
    let mut open: Option<Body> = None;
    let (mut names, mut errors) = (0usize, 0usize);
    let mut i = 0;
    let key = |i: usize, k: &[u8]| b.len() > i + k.len() + 2 && &b[i + 1..i + 1 + k.len()] == k && b[i + 1 + k.len()] == b'"' && b[i + 2 + k.len()] == b':';
    while let Some(k) = b.get(i + 1..).and_then(|rest| rest.iter().position(|&c| c == b'"')) {
        i += 1 + k;
        let Some(&c) = b.get(i + 1) else { break };
        // Only the keys this needs; any other quote is passed over.
        match c {
            b'a' if key(i, b"area_mm2") => {
                let mut s = Scan { b, i: i + 11 };
                s.ws();
                open = Some(Body { area: s.milli(), corners: [[None; 3]; 2], name: None });
            }
            b'm' if key(i, b"max") || key(i, b"min") => {
                let k = usize::from(b[i + 2] == b'a');
                if let Some(body) = open.as_mut() {
                    let mut s = Scan { b, i: i + 6 };
                    s.ws();
                    if s.eat(b'[') {
                        for slot in &mut body.corners[k] {
                            s.ws();
                            *slot = s.milli();
                            s.ws();
                            s.eat(b',');
                        }
                    }
                }
            }
            b'n' if key(i, b"name") => {
                names += 1;
                let mut s = Scan { b, i: i + 7 };
                s.ws();
                let raw = s.raw_string()?;
                if let Some(body) = open.as_mut() {
                    body.name = Some(raw);
                }
                i = s.i - 1;
            }
            b'e' if key(i, b"error") => errors += 1,
            b'v' if key(i, b"volume_mm3") => {
                let mut s = Scan { b, i: i + 13 };
                s.ws();
                let volume = s.milli();
                if let Some(Body { area, corners, name: Some(raw) }) = open.take() {
                    let name = unescape(std::str::from_utf8(raw).ok()?);
                    let mut p = Print::new();
                    p.add(name.as_bytes());
                    p.milli(b'v', volume);
                    p.milli(b'a', area);
                    for (k, corner) in corners.iter().enumerate() {
                        for v in corner {
                            p.milli(b"nx"[k], *v);
                        }
                    }
                    out.push((name, p.0));
                }
            }
            _ => {}
        }
    }
    (names == out.len() + errors).then_some(out)
}

/// The same prints, from a full reading of the text: any key order.
/// The print body `body` of the measure would have if it were called `under`: a board renamed
/// has, under its old name, the print the summary kept for it.
pub fn print_as(measure: &str, body: &str, under: &str) -> Option<u64> {
    let mut s = Scan { b: measure.as_bytes(), i: 0 };
    s.ws();
    if !s.eat(b'{') {
        return None;
    }
    loop {
        s.ws();
        let key = s.key()?;
        if key == b"bodies" && s.eat(b'[') {
            loop {
                s.ws();
                if s.eat(b']') || s.i >= s.b.len() {
                    return None;
                }
                if let Some((name, print)) = s.body_as(Some((body, under))) {
                    if name == body {
                        return Some(print);
                    }
                }
                s.ws();
                s.eat(b',');
            }
        }
        s.skip();
        s.ws();
        if !s.eat(b',') {
            return None;
        }
    }
}

fn scanned_prints(measure: &str) -> Vec<(String, u64)> {
    let mut s = Scan { b: measure.as_bytes(), i: 0 };
    let mut out = Vec::new();
    s.ws();
    if !s.eat(b'{') {
        return out;
    }
    loop {
        s.ws();
        let Some(key) = s.key() else { break };
        if key == b"bodies" && s.eat(b'[') {
            loop {
                s.ws();
                if s.eat(b']') || s.i >= s.b.len() {
                    break;
                }
                if let Some(body) = s.body() {
                    out.push(body);
                }
                s.ws();
                s.eat(b',');
            }
        } else {
            s.skip();
        }
        s.ws();
        if !s.eat(b',') {
            break;
        }
    }
    out
}

struct Scan<'a> {
    b: &'a [u8],
    i: usize,
}

/// FNV-1a over the rounded values.
struct Print(u64);

impl Print {
    fn new() -> Self {
        Print(0xcbf2_9ce4_8422_2325)
    }
    fn add(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
    /// A long text, eight bytes at a time: a kitchen has hundreds of parameters, some 200 bytes each,
    /// and byte by byte they alone would use up the listener's fuel.
    fn text(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        let mut h = self.0;
        for word in words {
            // The high half goes back into the low one: a product alone never moves a bit down.
            h = (h ^ u64::from_le_bytes(*word)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            h ^= h >> 32;
        }
        self.0 = h;
        self.add(rest);
    }
    /// A value in thousandths; `None` (no value, or `null`) counts as its own mark.
    fn milli(&mut self, tag: u8, v: Option<i64>) {
        self.add(&[tag]);
        match v {
            Some(v) => self.add(&v.to_le_bytes()),
            None => self.add(b"-"),
        }
    }
}

impl<'a> Scan<'a> {
    #[inline(always)]
    fn ws(&mut self) {
        while let Some(b' ' | b'\n' | b'\r' | b'\t') = self.b.get(self.i) {
            self.i += 1;
        }
    }

    #[inline(always)]
    fn eat(&mut self, c: u8) -> bool {
        if self.b.get(self.i) == Some(&c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    /// A string's raw bytes, between its quotes, escapes left as they are.
    #[inline(always)]
    fn raw_string(&mut self) -> Option<&'a [u8]> {
        if !self.eat(b'"') {
            return None;
        }
        let start = self.i;
        while let Some(&c) = self.b.get(self.i) {
            match c {
                b'\\' => self.i += 2,
                b'"' => {
                    self.i += 1;
                    return Some(&self.b[start..self.i - 1]);
                }
                _ => self.i += 1,
            }
        }
        None
    }

    /// An object's key and its colon.
    #[inline(always)]
    fn key(&mut self) -> Option<&'a [u8]> {
        let k = self.raw_string()?;
        self.ws();
        self.eat(b':');
        self.ws();
        Some(k)
    }

    /// A number in thousandths, rounded half away from zero; `None` for `null` or anything else.
    /// "400.0000000000001" and "399.9999999999" both read 400000.
    #[inline(always)]
    fn milli(&mut self) -> Option<i64> {
        let start = self.i;
        let neg = self.eat(b'-');
        let mut int: i64 = 0;
        let mut digits = false;
        while let Some(&c @ b'0'..=b'9') = self.b.get(self.i) {
            int = int.saturating_mul(10).saturating_add(i64::from(c - b'0'));
            self.i += 1;
            digits = true;
        }
        let mut frac: i64 = 0;
        let mut places = 0;
        let mut round_up = false;
        if self.eat(b'.') {
            while let Some(&c @ b'0'..=b'9') = self.b.get(self.i) {
                if places < 3 {
                    frac = frac * 10 + i64::from(c - b'0');
                } else if places == 3 {
                    round_up = c >= b'5';
                }
                places += 1;
                self.i += 1;
                digits = true;
            }
        }
        if matches!(self.b.get(self.i), Some(b'e' | b'E')) {
            // Rare: a very large or small figure. Read it the long way.
            while let Some(b'e' | b'E' | b'+' | b'-' | b'0'..=b'9') = self.b.get(self.i) {
                self.i += 1;
            }
            let v: f64 = std::str::from_utf8(&self.b[start..self.i]).ok()?.parse().ok()?;
            return Some((v * 1000.0).round() as i64);
        }
        if !digits {
            self.skip();
            return None;
        }
        while places < 3 {
            frac *= 10;
            places += 1;
        }
        let m = int.saturating_mul(1000).saturating_add(frac) + i64::from(round_up);
        Some(if neg { -m } else { m })
    }

    /// Skips one value of any kind.
    #[inline(always)]
    fn skip(&mut self) {
        self.ws();
        match self.b.get(self.i) {
            Some(b'"') => {
                self.raw_string();
            }
            Some(b'{' | b'[') => {
                let mut depth = 0usize;
                while let Some(&c) = self.b.get(self.i) {
                    match c {
                        b'"' => {
                            self.raw_string();
                            continue;
                        }
                        b'{' | b'[' => depth += 1,
                        b'}' | b']' => {
                            depth -= 1;
                            if depth == 0 {
                                self.i += 1;
                                return;
                            }
                        }
                        _ => {}
                    }
                    self.i += 1;
                }
            }
            _ => {
                while let Some(&c) = self.b.get(self.i) {
                    if matches!(c, b',' | b'}' | b']') {
                        break;
                    }
                    self.i += 1;
                }
            }
        }
    }

    /// One body of `bodies`: its name and the print of its sizes.
    fn body(&mut self) -> Option<(String, u64)> {
        self.body_as(None)
    }

    /// A body and its print; with `alias` (a body's name, the name to print it under), the print
    /// that body would have under the other name.
    fn body_as(&mut self, alias: Option<(&str, &str)>) -> Option<(String, u64)> {
        if !self.eat(b'{') {
            self.skip();
            return None;
        }
        let mut name = None;
        let mut volume = None;
        let mut area = None;
        let mut corners: [[Option<i64>; 3]; 2] = [[None; 3]; 2];
        loop {
            self.ws();
            if self.eat(b'}') || self.i >= self.b.len() {
                break;
            }
            let key = self.key()?;
            match key {
                b"name" => name = self.raw_string(),
                b"volume_mm3" => volume = self.milli(),
                b"area_mm2" => area = self.milli(),
                b"bbox" if self.eat(b'{') => loop {
                    self.ws();
                    if self.eat(b'}') || self.i >= self.b.len() {
                        break;
                    }
                    let corner = self.key()?;
                    let at = match corner {
                        b"min" => Some(0),
                        b"max" => Some(1),
                        _ => None,
                    };
                    match at {
                        Some(k) if self.eat(b'[') => {
                            for slot in &mut corners[k] {
                                self.ws();
                                *slot = self.milli();
                                self.ws();
                                self.eat(b',');
                            }
                            self.ws();
                            self.eat(b']');
                        }
                        _ => self.skip(),
                    }
                    self.ws();
                    self.eat(b',');
                },
                _ => self.skip(),
            }
            self.ws();
            self.eat(b',');
        }
        // A body SolidCraft could not measure (it has an error, no area) gets no print: the joints
        // on it show "to update".
        area?;
        let name = unescape(std::str::from_utf8(name?).ok()?);
        let mut p = Print::new();
        match alias {
            Some((body, under)) if body == name => p.add(under.as_bytes()),
            _ => p.add(name.as_bytes()),
        }
        p.milli(b'v', volume);
        p.milli(b'a', area);
        for (k, corner) in corners.iter().enumerate() {
            for v in corner {
                p.milli(b"nx"[k], *v);
            }
        }
        Some((name, p.0))
    }
}

/// The few escapes a body name may hold.
fn unescape(s: &str) -> String {
    if !s.contains('\\') {
        return s.to_owned();
    }
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    out.push(ch);
                }
            }
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEASURE: &str = r#"{"bodies":[{"area_mm2":71500.0,"bbox":{"max":[35.0,35.0,830.0],"min":[0.0,0.0,0.0]},"centroid":[17.5,17.5,415.0],"name":"Stile","volume_mm3":1016750.0},
        {"name": "Rail", "volume_mm3": 291600.00000001, "area_mm2": 50000, "bbox": {"min": [35, 0, 400], "max": [395, 18, 445]}, "tags": ["a", {"b": "]"}]}],
        "total_volume_mm3": 1308350.0}"#;

    fn row(folder: u64, boards: &[&str]) -> Row {
        Row { folder: Some(folder), entry: "mortise-tenon".into(), name: format!("Mortise and tenon: {}", boards.join(" / ")), boards: boards.iter().map(|b| b.to_string()).collect() }
    }

    #[test]
    fn a_board_renamed_is_found_by_its_print() {
        let body = |name: &str, z: f64| format!(r#"{{"area_mm2":500,"bbox":{{"max":[10,10,{z}],"min":[0,0,0]}},"name":"{name}","volume_mm3":100}}"#);
        let measure = |bodies: &[String]| format!(r#"{{"bodies":[{}]}}"#, bodies.join(","));
        let before = measure(&[body("Rail", 1.0), body("Stile", 2.0), body("Rail2", 3.0)]);
        let mut s = Summary { rows: vec![row(1, &["Rail", "Stile"]), row(2, &["Rail2", "Stile"])], ..Default::default() };
        s.settle(&body_prints(&before));
        // Rail renamed Front rail; Rail2 renamed and resized at once; Other is new, of Rail's size elsewhere.
        let after = measure(&[body("Front rail", 1.0), body("Stile", 2.0), body("Back rail", 9.0), body("Other", 3.5)]);
        let now = body_prints(&after);
        let renames = s.renames(&now, &after);
        assert_eq!(renames, [("Rail".to_owned(), "Front rail".to_owned())]);
        s.rename(&renames, &now);
        assert_eq!(s.rows[0].name, "Mortise and tenon: Front rail / Stile");
        assert_eq!(s.rows[0].boards, ["Front rail", "Stile"]);
        assert_eq!(s.states(&now, None), [State::Made, State::ToUpdate]);
        // Two bodies the same as the board gone (one copied from it): none is taken for it.
        let twins = measure(&[body("A", 1.0), body("B", 1.0), body("Stile", 2.0), body("Rail2", 3.0)]);
        let mut s = Summary { rows: vec![row(1, &["Rail", "Stile"])], ..Default::default() };
        s.settle(&body_prints(&before));
        assert!(s.renames(&body_prints(&twins), &twins).is_empty());
        assert_eq!(renamed_joint("Dowels: Rail / Rail", &[("Rail".into(), "R".into())]), "Dowels: R / R");
        assert_eq!(renamed_joint("Groove", &[("Rail".into(), "R".into())]), "Groove");
    }

    #[test]
    fn reads_each_body_and_ignores_the_rest() {
        let p = body_prints(MEASURE);
        assert_eq!(p.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["Stile", "Rail"]);
        assert_ne!(p[0].1, p[1].1);
    }

    #[test]
    fn a_print_ignores_noise_and_key_order_but_not_a_change() {
        let a = body_prints(r#"{"bodies":[{"name":"R","volume_mm3":100.0,"area_mm2":5,"bbox":{"min":[0,0,0],"max":[1,2,3]}}]}"#);
        let noisy = body_prints(r#"{"bodies":[{"bbox":{"max":[1.0000001,2,3],"min":[0,-0.0000002,0]},"area_mm2":5.0,"volume_mm3":100.0000001,"name":"R"}]}"#);
        let grown = body_prints(r#"{"bodies":[{"name":"R","volume_mm3":100.0,"area_mm2":5,"bbox":{"min":[0,0,0],"max":[1,2,4]}}]}"#);
        assert_eq!(a, noisy);
        assert_ne!(a, grown);
    }

    #[test]
    fn the_quick_reading_gives_the_prints_of_the_full_one() {
        let real = r#"{"bodies":[{"area_mm2":50276.05274570932,"bbox":{"max":[-140.0,-98.0,400.0000000000001],"min":[-160.0,-173.0,0.0]},"center_of_mass":[-150.0,-139.0,214.8],"closed":true,"density_g_cm3":0.65,"edges":36,"face_types":{"cylinder":1,"plane":14},"faces":15,"kernel":{"edges":39,"faces":16,"shells":1,"vertices":26},"mass_g":195.8,"material":"Noyer","measured_by":"smlib","name":"Pied_AV_G","notes":["a \"name\":\"x\" note"],"vertices":24,"volume_mm3":301301.16221495206},{"error":"no geometry","name":"Broken"},{"area_mm2":1,"bbox":{"max":[1,1,1],"min":[0,0,0]},"closed":false,"name":"Sheet","volume_mm3":null}],"body_count":3,"total":{"area_mm2":50277.0,"volume_mm3":301301.2}}"#;
        let quick = fast_prints(real.as_bytes()).expect("the keys run in SolidCraft's order");
        assert_eq!(quick, scanned_prints(real));
        assert_eq!(quick.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["Pied_AV_G", "Sheet"]);
        // Another order: the full reading takes over.
        let shuffled = r#"{"bodies":[{"name":"R","volume_mm3":100.0,"area_mm2":5,"bbox":{"min":[0,0,0],"max":[1,2,3]}}]}"#;
        assert_eq!(fast_prints(shuffled.as_bytes()), None);
        assert_eq!(body_prints(shuffled), scanned_prints(shuffled));
    }

    #[test]
    fn odd_text_gives_no_print() {
        assert!(body_prints("").is_empty());
        assert!(body_prints("[1,2]").is_empty());
        assert!(body_prints(r#"{"bodies":[{"volume_mm3":1}]}"#).is_empty());
    }

    #[test]
    fn a_name_with_escapes_is_read_as_written() {
        let p = body_prints(r#"{"bodies":[{"name":"Pied \"A\"é","volume_mm3":1,"area_mm2":1}]}"#);
        assert_eq!(p[0].0, "Pied \"A\"é");
    }

    #[test]
    fn the_text_reads_back() {
        let s = Summary {
            rows: vec![row(12, &["Rail", "Stile"]), Row { folder: None, entry: "groove".into(), name: "Groove: Stile".into(), boards: vec!["Stile".into()] }],
            prints: vec![("Rail".into(), 1), ("Stile".into(), u64::MAX)],
            stale: vec![12],
            sign: Some(u64::MAX - 1),
        };
        assert_eq!(Summary::parse(&s.to_text()), Some(s));
        assert_eq!(Summary::parse("something else\n"), None);
    }

    #[test]
    fn a_tab_in_a_name_does_not_split_the_line() {
        let s = Summary { rows: vec![row(3, &["A\tB", "C"])], ..Default::default() };
        let back = Summary::parse(&s.to_text()).unwrap();
        assert_eq!(back.rows[0].boards, ["A B", "C"]);
    }

    #[test]
    fn states_follow_the_boards() {
        let mut s = Summary { rows: vec![row(1, &["Rail", "Stile"]), row(2, &["Rail2", "Stile"])], ..Default::default() };
        let now = vec![("Rail".into(), 10), ("Rail2".into(), 20), ("Stile".into(), 30)];
        s.settle(&now);
        assert_eq!(s.states(&now, None), [State::Made, State::Made]);
        assert_eq!(status(&s, &s.states(&now, None)), "Up to date.");
        // The rail grew: only its joint is to update.
        let grown = vec![("Rail".into(), 11), ("Rail2".into(), 20), ("Stile".into(), 30)];
        assert_eq!(s.states(&grown, None), [State::ToUpdate, State::Made]);
        assert_eq!(status(&s, &s.states(&grown, None)), "Changed: press Update joints.");
        // A board deleted: its joint is to update. A folder gone from the timeline: gone.
        assert_eq!(s.states(&now[1..], None), [State::ToUpdate, State::Made]);
        assert_eq!(s.states(&now, Some(&[1])), [State::Made, State::Gone]);
    }

    #[test]
    fn a_new_joint_on_a_board_changed_by_hand_leaves_the_others_to_update() {
        let mut s = Summary { rows: vec![row(1, &["Rail", "Stile"])], ..Default::default() };
        s.settle(&[("Rail".into(), 10), ("Stile".into(), 30)]);
        // The stile was made taller by hand (30 -> 31), then a second joint cut it (31 -> 32).
        s.rows.push(row(2, &["Rail2", "Stile"]));
        let before = vec![("Rail".into(), 10), ("Stile".into(), 31)];
        let now = vec![("Rail".into(), 10), ("Rail2".into(), 20), ("Stile".into(), 32)];
        s.record(&["Rail2".into(), "Stile".into()], &before, &now, &[2]);
        assert_eq!(s.states(&now, None), [State::ToUpdate, State::Made]);
        // Without the change by hand, the second joint leaves the first one made.
        let mut t = Summary { rows: vec![row(1, &["Rail", "Stile"])], ..Default::default() };
        t.settle(&[("Rail".into(), 10), ("Stile".into(), 30)]);
        t.rows.push(row(2, &["Rail2", "Stile"]));
        t.record(&["Rail2".into(), "Stile".into()], &[("Rail".into(), 10), ("Stile".into(), 30)], &now, &[2]);
        assert_eq!(t.states(&now, None), [State::Made, State::Made]);
        // An update that ran to its end makes everything made again.
        s.settle(&now);
        assert_eq!(s.states(&now, None), [State::Made, State::Made]);
    }

    #[test]
    fn the_signature_follows_sizes_and_parameters_not_noise() {
        let m = |v: &str| format!(r#"{{"bodies":[],"body_count":0,"total":{{"area_mm2":5.0,"edges":3,"volume_mm3":{v}}}}}"#);
        let p = r#"{"parameters":[{"name":"H","value":60.0}]}"#;
        assert_eq!(signature(&m("100.0"), p), signature(&m("100.0000001"), p));
        assert_ne!(signature(&m("100.0"), p), signature(&m("101.0"), p));
        assert_ne!(signature(&m("100.0"), p), signature(&m("100.0"), r#"{"parameters":[{"name":"H","value":45.0}]}"#));
        // Wherever the change is in the text, the last bytes included.
        let long = |k: usize| (0..203).map(|i| if i == k { 'x' } else { 'a' }).collect::<String>();
        let signs: std::collections::HashSet<u64> = (0..=203).map(|k| signature(&m("100.0"), &long(k))).collect();
        assert_eq!(signs.len(), 204);
    }

    #[test]
    fn the_listener_measures_board_by_board_only_when_it_can() {
        assert!(affordable(60, 600));
        assert!(!affordable(30, 19_319));
        // A kitchen: 300 parameters, some 200 bytes each. Then 60 rows, then far more parameters.
        assert_eq!(signable(1, 61_134), (true, true));
        assert_eq!(signable(60, 61_134), (true, false));
        assert_eq!(signable(1, 400_000), (false, false));
        let s = Summary { rows: vec![row(1, &["A", "B"]), Row { folder: None, entry: "groove".into(), name: "Groove: A".into(), boards: vec!["A".into()] }], stale: vec![], prints: vec![], sign: Some(7) };
        assert_eq!(s.stored_states(), [State::Made, State::ToUpdate]);
        assert_eq!(Summary::parse(&s.to_text()), Some(s));
    }

    #[test]
    fn a_joint_replaced_on_the_same_boards_leaves_the_others_made() {
        let mut s = Summary { rows: vec![row(1, &["A", "B"]), row(2, &["B", "C"])], ..Default::default() };
        let was = vec![("A".into(), 1), ("B".into(), 2), ("C".into(), 3)];
        s.settle(&was);
        // Joint 1 replaced by joint 3 on the same boards: both name A and B.
        s.rows[0].folder = Some(3);
        let now = vec![("A".into(), 11), ("B".into(), 12), ("C".into(), 3)];
        s.record(&["A".into(), "B".into(), "A".into(), "B".into()], &was, &now, &[3]);
        assert_eq!(s.states(&now, None), [State::Made, State::Made]);
    }

    #[test]
    fn rows_waiting_for_an_update_say_so() {
        let s = Summary { rows: vec![Row { folder: None, entry: "groove".into(), name: "Groove: Stile".into(), boards: vec!["Stile".into()] }], ..Default::default() };
        assert_eq!(s.states(&[], None), [State::ToUpdate]);
        assert_eq!(status(&s, &s.states(&[], None)), "Unfinished: press Update joints.");
        assert_eq!(status(&Summary::default(), &[]), "No joint yet.");
    }

    #[test]
    fn boards_keep_the_order_of_the_form() {
        let fields = vec![("stile".into(), "Stile".into()), ("face".into(), "+x".into()), ("rail".into(), "Rail".into())];
        assert_eq!(ordered_boards(&fields), ["Rail", "Stile"]);
        assert_eq!(pick_fields("mortise-tenon"), ["rail", "stile"]);
        assert_eq!(pick_fields("groove"), ["body"]);
        assert_eq!(pick_fields("dovetail"), ["first", "second"]);
    }
}

