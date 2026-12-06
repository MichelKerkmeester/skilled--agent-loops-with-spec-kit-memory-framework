// ───────────────────────────────────────────────────────────────────
// MODULE: Report Filter
// ───────────────────────────────────────────────────────────────────

//! The byte filter the interposer runs between the real terminal and crossterm's reader.
//!
//! It takes exactly two sequences out of the stream, the colour-scheme reports a terminal sends
//! under mode 2031, and passes every other byte on unchanged and in order. A strict prefix of a
//! report is held until it completes or breaks; only a lone escape byte is let go after a short
//! hold, because only it is a whole key. Inside a bracketed paste nothing is held or taken, so a
//! pasted report stays the operator's text.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::time::Duration;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The report a terminal sends under mode 2031 when it switches to a dark scheme.
pub const DARK_REPORT: &[u8] = b"\x1b[?997;1n";

/// The report a terminal sends under mode 2031 when it switches to a light scheme.
pub const LIGHT_REPORT: &[u8] = b"\x1b[?997;2n";

/// The bytes that open a bracketed paste.
const PASTE_START: &[u8] = b"\x1b[200~";

/// The bytes that close a bracketed paste.
const PASTE_END: &[u8] = b"\x1b[201~";

/// How long a lone escape byte is held before it goes on as the Esc key. A key never writes its
/// escape and its rest apart, so only a bare Esc waits, and 15 ms is under one frame. A slow link
/// that cuts a report right after its escape by more than this has the report typed.
///
/// A longer prefix, such as `ESC [ ? 9 9`, has no hold limit: it is an unfinished control sequence,
/// which crossterm's own parser would hold until its final byte as well, so waiting costs no key
/// crossterm would have delivered, and a report cut there completes however late its rest comes.
pub const ESC_HOLD: Duration = Duration::from_millis(15);

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The filter's state between reads: the bytes held as a possible report, and how far the bytes
/// passed on have matched the paste marker the stream waits for next.
#[derive(Debug, Default)]
pub struct Filter {
    /// A strict prefix of a report, held until it completes or breaks, or a lone escape's hold runs
    /// out.
    held: Vec<u8>,
    /// Whether the bytes passed on are inside a bracketed paste.
    in_paste: bool,
    /// How many bytes of the next paste marker the bytes passed on end with.
    marker: usize,
    /// Whether the held bytes are an escape that ended an earlier read on its own, which may be
    /// the Esc key.
    carried: bool,
    /// Where in `out` a lone escape released by a timeout, a pause or a byte that does not
    /// continue it ends. The bytes after it must reach crossterm in a later read, or its parser
    /// takes the escape and the next sequence as one and types the rest.
    cuts: Vec<usize>,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl Filter {
    /// Feeds one read's bytes. Bytes that are no report are appended to `out` in order, and each
    /// whole report pushes its scheme, dark or not, onto `reports`.
    pub fn feed(&mut self, bytes: &[u8], out: &mut Vec<u8>, reports: &mut Vec<bool>) {
        for &byte in bytes {
            self.feed_byte(byte, out, reports);
        }
        self.carried = self.held == [0x1b];
    }

    /// The places in `out` since the last call where a released lone escape ends, in order.
    pub fn take_cuts(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.cuts)
    }

    /// Readies the filter for a pause: a held lone escape is passed on as the Esc key, and a
    /// report prefix of three bytes or more is dropped. Such a prefix is never a key, its tail goes
    /// to the program that holds the terminal next, and passed on with the first key after the
    /// resume it would leave crossterm's parser waiting for a final byte, losing every key between.
    pub fn ready_for_pause(&mut self, out: &mut Vec<u8>) {
        match self.held.len() {
            1 => self.flush(out),
            n if n >= 3 => {
                self.held.clear();
                self.carried = false;
            }
            _ => {}
        }
    }

    /// How long the held bytes may wait for the rest of a report: the lone escape's hold, or `None`
    /// when nothing is held or a longer prefix waits for its rest with no limit.
    pub fn hold(&self) -> Option<Duration> {
        (self.held.len() == 1).then_some(ESC_HOLD)
    }

    /// Whether any bytes are held.
    pub fn holding(&self) -> bool {
        !self.held.is_empty()
    }

    /// Passes the held bytes on unchanged, because a lone escape's hold ran out or the reader is
    /// pausing.
    pub fn flush(&mut self, out: &mut Vec<u8>) {
        let lone = self.carried && self.held.len() == 1;
        self.carried = false;
        let held = std::mem::take(&mut self.held);
        for byte in held {
            self.pass(byte, out);
        }
        if lone {
            self.cuts.push(out.len());
        }
    }

    /// One byte through the filter.
    fn feed_byte(&mut self, byte: u8, out: &mut Vec<u8>, reports: &mut Vec<bool>) {
        if self.in_paste {
            self.pass(byte, out);
            return;
        }
        self.held.push(byte);
        if let Some(dark) = report(&self.held) {
            reports.push(dark);
            self.held.clear();
            self.carried = false;
            return;
        }
        if is_report_prefix(&self.held) {
            return;
        }
        // The held bytes are no report. All but the last go on as they came, and the last starts
        // afresh, because an escape that broke one report may open the next.
        let last = self.held.pop().unwrap_or(byte);
        self.flush(out);
        if last == 0x1b && !self.in_paste {
            self.held.push(last);
        } else {
            self.pass(last, out);
        }
    }

    /// Appends one byte to `out` and follows the paste markers in the bytes passed on.
    fn pass(&mut self, byte: u8, out: &mut Vec<u8>) {
        out.push(byte);
        let marker = if self.in_paste {
            PASTE_END
        } else {
            PASTE_START
        };
        self.marker = if marker[self.marker] == byte {
            self.marker + 1
        } else if byte == marker[0] {
            1
        } else {
            0
        };
        if self.marker == marker.len() {
            self.in_paste = !self.in_paste;
            self.marker = 0;
        }
    }
}

/// The scheme a whole report names: dark or light. Any other bytes name none.
fn report(held: &[u8]) -> Option<bool> {
    match held {
        DARK_REPORT => Some(true),
        LIGHT_REPORT => Some(false),
        _ => None,
    }
}

/// Whether the held bytes are a strict prefix of a report.
fn is_report_prefix(held: &[u8]) -> bool {
    held.len() < DARK_REPORT.len()
        && (DARK_REPORT.starts_with(held) || LIGHT_REPORT.starts_with(held))
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// What the reads come out as: the bytes passed on and the reports taken. The held bytes are
    /// flushed at the end, as the hold running out would.
    fn run(reads: &[&[u8]]) -> (Vec<u8>, Vec<bool>) {
        let mut filter = Filter::default();
        let mut out = Vec::new();
        let mut reports = Vec::new();
        for read in reads {
            filter.feed(read, &mut out, &mut reports);
        }
        filter.flush(&mut out);
        (out, reports)
    }

    /// A dark and a light report are taken out and named, and the keys around them pass on.
    #[test]
    fn a_report_is_taken_out_and_named() {
        assert_eq!(run(&[b"\x1b[?997;1n"]), (Vec::new(), vec![true]));
        assert_eq!(run(&[b"\x1b[?997;2nab"]), (b"ab".to_vec(), vec![false]));
    }

    /// A report split across reads at every byte is still one report, and nothing of it passes.
    #[test]
    fn a_report_split_across_reads_is_one_report() {
        for at in 1..LIGHT_REPORT.len() {
            let (head, tail) = LIGHT_REPORT.split_at(at);
            assert_eq!(
                run(&[head, tail, b"q"]),
                (b"q".to_vec(), vec![false]),
                "split after {at} bytes"
            );
        }
    }

    /// Keys on both sides of reports, in one read and across reads, all pass in order, once.
    #[test]
    fn reports_between_keys_lose_no_key() {
        assert_eq!(
            run(&[b"hi\x1b[?997;1nyo\x1b[?997;2n!"]),
            (b"hiyo!".to_vec(), vec![true, false])
        );
        assert_eq!(
            run(&[b"a\x1b[?99", b"7;1", b"nb"]),
            (b"ab".to_vec(), vec![true])
        );
    }

    /// Every other escape sequence passes byte for byte, an unknown `CSI ?` one and a report with a
    /// value outside dark and light included, and an escape that breaks a report opens the next.
    #[test]
    fn every_other_sequence_passes_unchanged() {
        for bytes in [
            &b"\x1b[A\x1b[1;5C\x1bOP\x1b4"[..],
            b"\x1b[?997;3nx",
            b"\x1b[?5;1z",
            b"\x1b[<0;3;4M\x1b[I\x1b[97u",
            b"\x1b[?99\x1b[B",
            b"\x1b\x1b",
        ] {
            assert_eq!(run(&[bytes]), (bytes.to_vec(), Vec::new()), "{bytes:?}");
        }
        assert_eq!(
            run(&[b"\x1b[?99\x1b[?997;2n"]),
            (b"\x1b[?99".to_vec(), vec![false])
        );
    }

    /// A bracketed paste holding escape sequences, a report among them, passes byte for byte, and
    /// a report after the paste is taken again.
    #[test]
    fn a_paste_passes_whole() {
        let paste = b"\x1b[200~one\x1b[?997;2ntwo\x1b[Bthree\x1b\x1b[201~";
        assert_eq!(run(&[paste]), (paste.to_vec(), Vec::new()));
        let mut after = paste.to_vec();
        after.extend_from_slice(b"\x1b[?997;1nz");
        let mut wanted = paste.to_vec();
        wanted.push(b'z');
        assert_eq!(run(&[&after]), (wanted, vec![true]));
        let (head, tail) = paste.split_at(4);
        assert_eq!(run(&[head, tail]), (paste.to_vec(), Vec::new()));
    }

    /// Only a strict prefix of a report is held: a lone escape for the short hold, a longer prefix
    /// with no limit, and nothing once the bytes break the match.
    #[test]
    fn the_hold_covers_only_a_report_prefix() {
        let mut filter = Filter::default();
        let mut out = Vec::new();
        let mut reports = Vec::new();
        filter.feed(b"\x1b", &mut out, &mut reports);
        assert_eq!(filter.hold(), Some(ESC_HOLD));
        assert!(out.is_empty());
        filter.feed(b"[?9", &mut out, &mut reports);
        assert_eq!(filter.hold(), None);
        assert!(filter.holding());
        assert!(out.is_empty());
        filter.feed(b"x", &mut out, &mut reports);
        assert!(!filter.holding());
        assert_eq!(out, b"\x1b[?9x");
        filter.feed(b"\x1b", &mut out, &mut reports);
        filter.flush(&mut out);
        assert_eq!(filter.hold(), None);
        assert_eq!(out, b"\x1b[?9x\x1b");
        assert!(reports.is_empty());
    }

    /// A lone escape that ended its read and is let go, by a byte that does not continue it or by
    /// its hold running out, ends at a cut, so the next sequence reaches crossterm apart from it.
    /// An escape a read continues as a sequence, or one inside a read, has no cut.
    #[test]
    fn a_released_lone_escape_ends_at_a_cut() {
        let mut filter = Filter::default();
        let (mut out, mut reports) = (Vec::new(), Vec::new());
        filter.feed(b"\x1b", &mut out, &mut reports);
        filter.feed(b"\x1b[<35;10;5M", &mut out, &mut reports);
        assert_eq!(out, b"\x1b\x1b[<35;10;5M");
        assert_eq!(filter.take_cuts(), vec![1]);
        out.clear();
        filter.feed(b"\x1b", &mut out, &mut reports);
        filter.flush(&mut out);
        assert_eq!(filter.take_cuts(), vec![1]);
        out.clear();
        filter.feed(b"\x1b", &mut out, &mut reports);
        filter.feed(b"[A", &mut out, &mut reports);
        filter.feed(b"x\x1bq", &mut out, &mut reports);
        assert_eq!(out, b"\x1b[Ax\x1bq");
        assert!(filter.take_cuts().is_empty());
    }

    /// A pause lets a lone escape go and drops a report prefix of three bytes or more, so the
    /// first key after it passes alone.
    #[test]
    fn a_pause_lets_only_a_lone_escape_go() {
        let mut filter = Filter::default();
        let (mut out, mut reports) = (Vec::new(), Vec::new());
        filter.feed(b"\x1b", &mut out, &mut reports);
        filter.ready_for_pause(&mut out);
        assert_eq!(out, b"\x1b");
        out.clear();
        filter.feed(b"\x1b[?99", &mut out, &mut reports);
        filter.ready_for_pause(&mut out);
        assert!(out.is_empty() && !filter.holding());
        filter.feed(b"zab", &mut out, &mut reports);
        assert_eq!((out, reports), (b"zab".to_vec(), Vec::new()));
    }
}
