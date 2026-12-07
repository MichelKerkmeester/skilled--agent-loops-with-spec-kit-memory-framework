// ───────────────────────────────────────────────────────────────────
// MODULE: Pseudo-Terminal Smoke Test
// ───────────────────────────────────────────────────────────────────

//! Runs the built `bots-ui` binary in a pseudo-terminal against the crate's fake bots CLI.
//! It presses the keys that approve one inbox item and proves the answer was written, and it
//! proves the terminal title names the screen before the first read, names the waiting count and
//! is put back on exit.

use std::ffi::{CStr, CString};
use std::fs::File;
use std::io::{Read as _, Write as _};
use std::os::fd::{FromRawFd, OwnedFd, RawFd};
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The columns the pseudo-terminal is set to, so the screen draws a full frame.
const COLS: usize = 80;

/// The rows the pseudo-terminal is set to, so the screen draws a full frame.
const ROWS: usize = 24;

/// The columns the Orca phone app's key rail draws its terminal at.
const PHONE_COLS: usize = 46;

/// The rows the Orca phone app's key rail draws its terminal at.
const PHONE_ROWS: usize = 36;

/// The row the frame draws its top bar on, where the active tab's label stands.
const TOP_ROW: usize = 0;

/// The row the focused pane draws its title on, the top rule under the tab strip, where the Activity
/// pane counts what needs you.
const TITLE_ROW: usize = 1;

/// The row the frame draws its status bar on, the frame's last: the keys and, at its right end, a
/// failure while one stands.
const BAR_ROW: usize = PHONE_ROWS - 1;

/// How long a press of the phone rail may take to show on the screen.
const PHONE_LIMIT: Duration = Duration::from_secs(15);

/// The clear a repaint asks the terminal for, which leaves every cell of the frame to draw again.
const CLEAR: &[u8] = b"\x1b[2J";

/// The character the selection mark is drawn with.
const MARK: char = '❯';

/// The two ways the answer panel opens its first line, one for each shape an ask takes, with the
/// facts that date it standing two spaces after the title where a group heading has a count.
const PANEL_TITLES: [&str; 2] = ["Permission needed  ", "Question  "];

/// How often a wait looks at the screen or at the child.
const POLL: Duration = Duration::from_millis(50);

/// The fake bots CLI the shim hands every call to.
const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/bots");

/// The fixture's inbox payload, so the title's count comes from the file the screen reads.
const INBOX: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/payloads/inbox.json"
);

/// The fixture's first open item, so the first Enter selects it.
const ITEM: &str = "20261125T211204Z-7c1e9a40";

/// A spawned screen that is killed and reaped when the test leaves, however it leaves.
struct Running {
    /// The child the test drives.
    child: Child,
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Ok(None) = self.child.try_wait() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// A screen running on a pseudo-terminal, with the handles a test drives it with.
struct Screen {
    /// The child the test drives.
    running: Running,
    /// The key writer, which is the pseudo-terminal master.
    keys: File,
    /// Everything the terminal wrote.
    output: Arc<Mutex<Vec<u8>>>,
    /// The thread that collects the writes.
    reader: std::thread::JoinHandle<()>,
}

/// Opens a pseudo-terminal and returns its master and slave descriptors.
///
/// The slave is opened by path rather than through `openpty`, because `openpty` needs libutil on
/// Linux and this crate links nothing extra.
fn open_pty() -> (RawFd, RawFd) {
    // `ptsname` answers from one buffer the whole process shares, so two cases opening a terminal
    // at once could read each other's slave path. One case names its slave at a time.
    static NAMING: Mutex<()> = Mutex::new(());
    let _naming = NAMING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // Every descriptor here closes on exec. The cases run in parallel and each one starts a
    // screen, so a descriptor left inheritable would reach the screens of the other cases, and a
    // slave held there keeps a Linux master open after its own screen has gone.
    // SAFETY: `posix_openpt` takes flags only and returns a descriptor this function owns.
    let master = unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC) };
    assert!(
        master >= 0,
        "posix_openpt failed: {}",
        std::io::Error::last_os_error()
    );

    // SAFETY: `master` is the descriptor `posix_openpt` just returned.
    let granted = unsafe { libc::grantpt(master) };
    assert_eq!(
        granted,
        0,
        "grantpt failed: {}",
        std::io::Error::last_os_error()
    );

    // SAFETY: `master` is the descriptor `posix_openpt` just returned.
    let unlocked = unsafe { libc::unlockpt(master) };
    assert_eq!(
        unlocked,
        0,
        "unlockpt failed: {}",
        std::io::Error::last_os_error()
    );

    // SAFETY: `master` is an unlocked pseudo-terminal master, so `ptsname` returns a pointer to
    // a NUL-terminated path that stays valid until the next call on the same master.
    let name = unsafe { libc::ptsname(master) };
    assert!(
        !name.is_null(),
        "ptsname failed: {}",
        std::io::Error::last_os_error()
    );

    // SAFETY: `name` is a NUL-terminated string owned by the C library and only read here.
    let path = unsafe { CStr::from_ptr(name) }
        .to_string_lossy()
        .into_owned();
    let slave_path = CString::new(path).expect("the slave path holds no NUL");

    // SAFETY: `slave_path` is a NUL-terminated path and the flags ask for a read-write
    // descriptor that does not become this process's controlling terminal.
    let slave = unsafe {
        libc::open(
            slave_path.as_ptr(),
            libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC,
        )
    };
    assert!(
        slave >= 0,
        "opening the pseudo-terminal slave failed: {}",
        std::io::Error::last_os_error()
    );

    (master, slave)
}

/// Sets the pseudo-terminal to the size the other cases read, so the screen draws a full frame.
///
/// Without this the screen reads a zero size and draws nothing at all.
fn set_size(slave: RawFd) {
    set_size_to(slave, COLS, ROWS);
}

/// Sets the pseudo-terminal to `cols` by `rows`, so a case can draw the frame at a size of its own.
///
/// Without this the screen reads a zero size and draws nothing at all.
fn set_size_to(slave: RawFd, cols: usize, rows: usize) {
    let size = libc::winsize {
        ws_row: rows as libc::c_ushort,
        ws_col: cols as libc::c_ushort,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: `slave` is an open descriptor and `size` is a live `winsize` that `TIOCSWINSZ`
    // only reads.
    let result = unsafe { libc::ioctl(slave, libc::TIOCSWINSZ as _, &size) };
    assert_eq!(
        result,
        0,
        "TIOCSWINSZ failed: {}",
        std::io::Error::last_os_error()
    );
}

/// Duplicates the slave descriptor into a standard stream the child owns.
fn slave_stdio(slave: RawFd) -> Stdio {
    // The copy closes on exec like the slave itself. The child still gets it, because the
    // standard library places it on the child's own stream with `dup2`, which clears the flag.
    // SAFETY: `slave` is an open descriptor for the length of the call and the call returns a
    // fresh descriptor that nothing else owns.
    let copy = unsafe { libc::fcntl(slave, libc::F_DUPFD_CLOEXEC, 0) };
    assert!(copy >= 0, "dup of the pseudo-terminal slave failed");
    // SAFETY: `copy` is a fresh descriptor from `dup`, so the `OwnedFd` is its only owner.
    Stdio::from(unsafe { OwnedFd::from_raw_fd(copy) })
}

/// Writes the shim that hands every call to the fake bots CLI.
///
/// The two paths are baked into the text, so the screen's one fixed program path reaches the
/// fixture without an environment variable the screen would have to read.
fn write_shim(path: &Path, log: &Path) {
    let fixture = serde_json::to_string(FIXTURE).expect("the fixture path quotes");
    let log = serde_json::to_string(log.to_string_lossy().as_ref()).expect("the log path quotes");
    let text = format!(
        "const {{ spawnSync }} = require('node:child_process');\n\
         const result = spawnSync('bash', [{fixture}, '--fixture-log', {log}, \
         '--fixture-scenario', 'ok', ...process.argv.slice(2)], {{ stdio: 'inherit' }});\n\
         process.exit(result.status === null ? 1 : result.status);\n"
    );
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("the shim folder is created");
    }
    std::fs::write(path, text).expect("the shim is written");
}

/// The file whose presence lets the held shim show every open item, in the folder of its log.
const SHOWN_MARKER: &str = "show-every-item";

/// Writes a shim that hands every call to the fake bots CLI, as `write_shim` does, and holds back
/// the first open item of every inbox read until a marker file stands beside the log.
///
/// The open count then rises on the first read after the test makes the marker, which is the rise
/// `--bell` reports.
fn write_held_shim(path: &Path, log: &Path) {
    let fixture = serde_json::to_string(FIXTURE).expect("the fixture path quotes");
    let marker = log.with_file_name(SHOWN_MARKER);
    let marker =
        serde_json::to_string(marker.to_string_lossy().as_ref()).expect("the marker path quotes");
    let log = serde_json::to_string(log.to_string_lossy().as_ref()).expect("the log path quotes");
    let text = format!(
        "const {{ spawnSync }} = require('node:child_process');\n\
         const fs = require('node:fs');\n\
         const args = process.argv.slice(2);\n\
         const result = spawnSync('bash', [{fixture}, '--fixture-log', {log}, \
         '--fixture-scenario', 'ok', ...args], {{ encoding: 'utf8', \
         stdio: ['inherit', 'pipe', 'inherit'] }});\n\
         let out = result.stdout || '';\n\
         const hold = (text) => {{ const doc = JSON.parse(text); \
         const at = doc.items.findIndex((item) => item.state === 'open'); \
         if (at >= 0) doc.items.splice(at, 1); return JSON.stringify(doc); }};\n\
         if (args.includes('inbox') && !fs.existsSync({marker})) {{\n\
           try {{\n\
             const doc = JSON.parse(out);\n\
             if (Array.isArray(doc.items)) out = hold(out);\n\
             else if (doc.parts && doc.parts.inbox) {{\n\
               doc.parts.inbox.stdout = hold(doc.parts.inbox.stdout);\n\
               out = JSON.stringify(doc);\n\
             }}\n\
           }} catch (_) {{}}\n\
         }}\n\
         fs.writeSync(1, out);\n\
         process.exit(result.status === null ? 1 : result.status);\n"
    );
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("the shim folder is created");
    }
    std::fs::write(path, text).expect("the shim is written");
}

/// Starts the thread that collects everything the terminal writes.
///
/// The master returns an error once the child is gone, so a failed read ends the thread rather
/// than the test.
fn start_reader(master: RawFd, output: Arc<Mutex<Vec<u8>>>) -> std::thread::JoinHandle<()> {
    // SAFETY: `master` is an open descriptor and the call returns a fresh one the thread owns,
    // closed on exec so no screen started meanwhile inherits it.
    let copy = unsafe { libc::fcntl(master, libc::F_DUPFD_CLOEXEC, 0) };
    assert!(copy >= 0, "dup of the pseudo-terminal master failed");
    // SAFETY: `copy` is a fresh descriptor from `dup` and the thread is its only owner.
    let mut reader = unsafe { File::from_raw_fd(copy) };
    std::thread::spawn(move || {
        let mut chunk = [0u8; 4096];
        loop {
            match reader.read(&mut chunk) {
                Ok(0) => break,
                Ok(read) => {
                    let mut bytes = output
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    bytes.extend_from_slice(&chunk[..read]);
                }
                Err(_) => break,
            }
        }
    })
}

/// Writes one key press to the terminal and flushes it, so the screen sees it at once.
fn press(keys: &mut File, bytes: &[u8]) {
    keys.write_all(bytes).expect("the key press is written");
    keys.flush().expect("the key press is flushed");
}

/// Reads one CSI parameter, defaulting to 1 the way a terminal does.
fn number(param: Option<&str>) -> usize {
    param
        .and_then(|text| text.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(1)
}

/// Reads the drawn screen out of the bytes the terminal wrote, at the size the other cases run at.
fn screen(bytes: &[u8]) -> Vec<String> {
    screen_at(bytes, COLS, ROWS)
}

/// Reads the drawn screen out of the bytes the terminal wrote, drawn at `cols` by `rows`.
///
/// The model is deliberately small. The crossterm backend moves the cursor with a `CSI`
/// cursor-position sequence whose two parameters are the row and the column, clears with a
/// `CSI 2 J` and styles with a `CSI ... m`, so those three are all a frame needs. The grid is the
/// size the terminal was set to, so a character past the last cell of a frame is dropped rather
/// than carried onto a row the terminal never wrote it to.
fn screen_at(bytes: &[u8], cols: usize, rows: usize) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let mut grid = vec![vec![' '; cols]; rows];
    let mut row = 0usize;
    let mut col = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' => match chars.next() {
                Some('[') => {
                    let mut params = String::new();
                    let mut last = None;
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            last = Some(next);
                            break;
                        }
                        params.push(next);
                    }
                    match last {
                        Some('H') | Some('f') => {
                            let mut parts = params.split(';');
                            row = number(parts.next()).saturating_sub(1);
                            col = number(parts.next()).saturating_sub(1);
                        }
                        Some('J') if params == "2" => {
                            grid = vec![vec![' '; cols]; rows];
                        }
                        _ => {}
                    }
                }
                Some(']') => {
                    while let Some(next) = chars.next() {
                        if next == '\x07' {
                            break;
                        }
                        if next == '\x1b' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {}
                None => {}
            },
            '\r' => col = 0,
            '\n' => row = row.saturating_add(1),
            ch if (ch as u32) < 0x20 => {}
            ch => {
                if row < rows && col < cols {
                    grid[row][col] = ch;
                }
                col = col.saturating_add(1);
            }
        }
    }
    grid.into_iter()
        .map(|line| line.into_iter().collect())
        .collect()
}

/// Waits until some row of the drawn screen holds `text`, and returns the screen it found.
///
/// The panic prints every row of the last screen, so a timeout names what was on the screen
/// rather than only what was missing.
fn wait_screen(output: &Arc<Mutex<Vec<u8>>>, text: &str, limit: Duration) -> Vec<String> {
    let what = format!("{text:?}");
    wait_screen_from(output, 0, COLS, ROWS, &what, limit, |rows| {
        rows.iter().any(|row| row.contains(text))
    })
}

/// The screen opens on the Chat tab and focuses the composer once the first status read lands.
/// A case that reads the lists waits for that composer, then moves to Activity with Alt+1, which a
/// terminal sends as Esc then the digit, as an operator would, and waits for Activity to be drawn.
fn leave_chat_start(output: &Arc<Mutex<Vec<u8>>>, keys: &mut File, cols: usize, rows: usize) {
    wait_screen_from(
        output,
        0,
        cols,
        rows,
        "the Chat composer the screen opens on",
        Duration::from_secs(15),
        |drawn| drawn.iter().any(|row| row.contains("Enter send")),
    );
    press(keys, b"\x1b1");
    wait_screen_from(
        output,
        0,
        cols,
        rows,
        "the Activity tab after Alt+1",
        Duration::from_secs(15),
        |drawn| !drawn.iter().any(|row| row.contains("Enter send")),
    );
}

/// On the Chat tab the screen returns to, with the composer focused on the bot it chose at
/// start-up, Esc leaves the composer and b opens the bot picker. Each press waits for its frame,
/// because Esc and b written together arrive as Alt+B.
fn open_the_picker(output: &Arc<Mutex<Vec<u8>>>, keys: &mut File, cols: usize, rows: usize) {
    let limit = Duration::from_secs(10);
    let shows =
        |text: &'static str| move |drawn: &[String]| drawn.iter().any(|row| row.contains(text));
    wait_screen_from(
        output,
        0,
        cols,
        rows,
        "the focused composer",
        limit,
        shows("Enter send"),
    );
    press(keys, b"\x1b");
    wait_screen_from(
        output,
        0,
        cols,
        rows,
        "the composer at rest",
        limit,
        shows("Enter to type"),
    );
    press(keys, b"b");
    wait_screen_from(
        output,
        0,
        cols,
        rows,
        "the bot picker",
        limit,
        shows("choose a bot"),
    );
}

/// Waits until the screen drawn from the bytes after `from` passes `ready`, and returns it.
///
/// `from` is the byte the frame to read starts at. Zero reads the session whole, because a screen
/// holds every cell the frames so far wrote, while the byte past a clear reads the frame that clear
/// left to draw. The panic names what the wait wanted and prints every row of the last screen, so a
/// timeout says what the terminal drew rather than only which condition never held.
fn wait_screen_from(
    output: &Arc<Mutex<Vec<u8>>>,
    from: usize,
    cols: usize,
    rows: usize,
    what: &str,
    limit: Duration,
    ready: impl Fn(&[String]) -> bool,
) -> Vec<String> {
    let started = Instant::now();
    loop {
        let drawn = screen_at(&after(output, from), cols, rows);
        if ready(&drawn) {
            return drawn;
        }
        assert!(
            started.elapsed() < limit,
            "the screen never drew {what} within {limit:?}. Last screen:\n{}",
            drawn.join("\n")
        );
        std::thread::sleep(POLL);
    }
}

/// Waits until the top bar names `tab` as the active one, and returns the screen it found.
///
/// The bar draws the active tab's label in every form it takes, so the label is what a press of a
/// tab key is read back by.
fn wait_top_tab(output: &Arc<Mutex<Vec<u8>>>, tab: &str) -> Vec<String> {
    let what = format!("the {tab} tab in the top bar");
    wait_screen_from(
        output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        &what,
        PHONE_LIMIT,
        |rows| row_holds(rows, TOP_ROW, tab),
    )
}

/// Whether `rows` draws `text` on `row`, so one band of the frame is read where the frame draws it.
fn row_holds(rows: &[String], row: usize, text: &str) -> bool {
    rows.get(row).is_some_and(|line| line.contains(text))
}

/// Whether any row of `rows` draws `text`.
fn holds(rows: &[String], text: &str) -> bool {
    rows.iter().any(|line| line.contains(text))
}

/// The row the selection mark stands on, absent while no row draws one.
fn mark_row(rows: &[String]) -> Option<usize> {
    rows.iter().position(|line| line.contains(MARK))
}

/// Whether the answer panel is open, which the two spaces between its title and its facts prove:
/// a group heading in the list puts one space between a word and its count.
fn panel_open(rows: &[String]) -> bool {
    PANEL_TITLES.iter().any(|title| holds(rows, title))
}

/// Waits until some row of the drawn screen holds the composer prompt with `first` and the row
/// under it holds `second`, and returns the screen it found.
///
/// The pair is what a draft holding two lines draws, so a line feed that reached the screen as a
/// send leaves neither row and the panic prints every row of the last screen.
fn wait_draft_rows(
    output: &Arc<Mutex<Vec<u8>>>,
    first: &str,
    second: &str,
    limit: Duration,
) -> Vec<String> {
    let prompt = format!("❯ {first}");
    // A row is read inside the pane's rule, so the rule's own glyphs never join the words.
    let inner = |row: &str| {
        let row = row.trim();
        let row = row.strip_prefix('\u{2502}').unwrap_or(row);
        let row = row.strip_suffix('\u{2502}').unwrap_or(row);
        row.trim().to_string()
    };
    let started = Instant::now();
    loop {
        let rows = {
            let bytes = output
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            screen(&bytes)
        };
        let drawn = rows
            .windows(2)
            .any(|pair| inner(&pair[0]) == prompt.as_str() && inner(&pair[1]) == second);
        if drawn {
            return rows;
        }
        assert!(
            started.elapsed() < limit,
            "the composer never drew {first:?} over {second:?} within {limit:?}. Last screen:\n{}",
            rows.join("\n")
        );
        std::thread::sleep(POLL);
    }
}

/// The offset of the first `needle` in `bytes`, absent when it never appears.
fn find(bytes: &[u8], needle: &[u8]) -> Option<usize> {
    bytes
        .windows(needle.len())
        .position(|window| window == needle)
}

/// How many times `needle` appears in `bytes`.
fn count(bytes: &[u8], needle: &[u8]) -> usize {
    bytes
        .windows(needle.len())
        .filter(|window| *window == needle)
        .count()
}

/// Whether one SGR parameter names a colour rather than a weight or the terminal's own default.
fn is_colour(parameter: &str) -> bool {
    match parameter.parse::<u16>() {
        // 39 and 49 clear a foreground and a background back to the terminal's default, so a mono
        // frame sets them without asking for a colour. 38 and 48 open the extended forms, whose
        // own arguments follow, so the opening number is what marks those as colour.
        Ok(value) => matches!(value, 30..=38 | 40..=48 | 90..=97 | 100..=107),
        Err(_) => false,
    }
}

/// Every colour sequence a byte stream holds.
///
/// A sequence is a colour only when its final byte is `m`, so every other escape is stepped over
/// whole rather than read as parameters up to the next `m`.
fn colour_sgr(bytes: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    let mut index = 0;
    while index + 2 < bytes.len() {
        if &bytes[index..index + 2] != b"\x1b[" {
            index += 1;
            continue;
        }
        let start = index + 2;
        let mut end = start;
        while end < bytes.len() && matches!(bytes[end], 0x30..=0x3f) {
            end += 1;
        }
        let mut last = end;
        while last < bytes.len() && matches!(bytes[last], 0x20..=0x2f) {
            last += 1;
        }
        let params = std::str::from_utf8(&bytes[start..end]).unwrap_or("");
        if last < bytes.len() && bytes[last] == b'm' && params.split(';').any(is_colour) {
            found.push(format!("{params}m"));
        }
        index = if last < bytes.len() { last + 1 } else { end }.max(index + 1);
    }
    found
}

/// The number of bytes the terminal has written so far, so a later read holds only newer bytes.
fn written(output: &Arc<Mutex<Vec<u8>>>) -> usize {
    output
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .len()
}

/// A copy of the bytes the terminal wrote after `offset`.
fn after(output: &Arc<Mutex<Vec<u8>>>, offset: usize) -> Vec<u8> {
    let bytes = output
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    bytes.get(offset..).unwrap_or_default().to_vec()
}

/// Waits until the bytes written after `offset` hold `needle`, and returns those bytes.
///
/// A timeout prints everything written after `offset`, so the panic names what the terminal drew
/// rather than only the sequence that never came.
fn wait_bytes(
    output: &Arc<Mutex<Vec<u8>>>,
    offset: usize,
    needle: &[u8],
    limit: Duration,
) -> Vec<u8> {
    let started = Instant::now();
    loop {
        let tail = after(output, offset);
        if find(&tail, needle).is_some() {
            return tail;
        }
        let wanted = String::from_utf8_lossy(needle);
        assert!(
            started.elapsed() < limit,
            "the terminal never wrote {wanted:?} within {limit:?}. Wrote:\n{}",
            String::from_utf8_lossy(&tail)
        );
        std::thread::sleep(POLL);
    }
}

/// Waits until the frame drawn from the bytes after `offset` holds `text`, and returns those bytes.
///
/// Only the bytes after `offset` are drawn into a frame, so a text the frame before already held
/// never counts as this frame's text.
fn wait_frame_after(
    output: &Arc<Mutex<Vec<u8>>>,
    offset: usize,
    text: &str,
    limit: Duration,
) -> Vec<u8> {
    let started = Instant::now();
    loop {
        let tail = after(output, offset);
        let rows = screen(&tail);
        if rows.iter().any(|row| row.contains(text)) {
            return tail;
        }
        assert!(
            started.elapsed() < limit,
            "the screen never drew {text:?} within {limit:?}. Wrote:\n{}",
            String::from_utf8_lossy(&tail)
        );
        std::thread::sleep(POLL);
    }
}

/// Answers every cursor position request the screen sends, until the test asks it to stop.
///
/// A real terminal answers that request itself, and a pseudo-terminal leaves it to the test. The
/// screen asks for the cursor before it clears the terminal, so an unanswered request turns its
/// clear into an error and the next frame paints only the cells that changed.
fn answer_cursor_requests(
    output: &Arc<Mutex<Vec<u8>>>,
    keys: &File,
    stop: &Arc<AtomicBool>,
    limit: Duration,
) -> std::thread::JoinHandle<()> {
    let mut writer = keys.try_clone().expect("the key writer clones");
    let output = Arc::clone(output);
    let stop = Arc::clone(stop);
    std::thread::spawn(move || {
        let started = Instant::now();
        let mut answered = 0usize;
        while !stop.load(Ordering::SeqCst) && started.elapsed() < limit {
            let requests = count(&after(&output, 0), b"\x1b[6n");
            while answered < requests {
                if writer.write_all(b"\x1b[1;1R").is_err() || writer.flush().is_err() {
                    return;
                }
                answered += 1;
            }
            std::thread::sleep(POLL);
        }
    })
}

/// The open items the fixture's inbox payload lists, which is the count the title names.
fn fixture_open_items() -> usize {
    let text = std::fs::read_to_string(INBOX).expect("the fixture inbox payload is readable");
    let payload: serde_json::Value =
        serde_json::from_str(&text).expect("the fixture inbox payload parses");
    payload["items"]
        .as_array()
        .expect("the fixture inbox payload lists items")
        .iter()
        .filter(|item| item["state"] == "open")
        .count()
}

/// The environment a background query case runs under: the query on, a 256-colour terminal and the
/// two variables a screen reads for a colour request cleared to nothing.
///
/// The query cases pin the environment themselves, so a runner's own `TERM` or `NO_COLOR` cannot
/// decide them.
fn query_envs() -> [(&'static str, &'static str); 4] {
    [
        ("BOTS_NO_BG_QUERY", "0"),
        ("TERM", "xterm-256color"),
        ("COLORTERM", ""),
        ("NO_COLOR", ""),
    ]
}

/// Starts the screen on a pseudo-terminal over the fixture CLI and returns what drives it.
///
/// The temp folder, the shim, the pseudo-terminal and the reader thread are all set up here, so a
/// test only presses keys and reads the bytes.
fn start_screen(dir: &Path) -> Screen {
    start_screen_at(dir, COLS, ROWS)
}

/// Starts the screen on a pseudo-terminal of `cols` by `rows` over the fixture CLI and returns what
/// drives it.
///
/// The frame is drawn at the size the terminal is set to, so a case that reads a phone's own frame
/// sets that size here instead of drawing a wide one and cutting it.
fn start_screen_at(dir: &Path, cols: usize, rows: usize) -> Screen {
    start_screen_with(dir, cols, rows, &[])
}

/// Starts the screen as `start_screen_at` does, with more flags after the two paths.
fn start_screen_with(dir: &Path, cols: usize, rows: usize, extra: &[&str]) -> Screen {
    start_screen_env(dir, cols, rows, extra, &[], write_shim)
}

/// Spawns the screen over the fixture CLI on a pseudo-terminal of `cols` by `rows`, with `extra`
/// after the two paths, `envs` set in its environment and the shim `shim` writes.
///
/// It returns as soon as the screen runs, before the first frame, so a test can answer what the
/// screen asks at start instead of hearing the question after the frame drew. A case that only
/// presses keys wants `start_screen_env`, which also waits for the Chat start to be left.
///
/// The screen picks its notifier from `TERM_PROGRAM` and `TMUX`, so both are taken out of the
/// environment the suite runs in, and a test that wants one sets it in `envs`. The suite then
/// behaves the same in iTerm, in tmux and in CI.
fn spawn_screen_env(
    dir: &Path,
    cols: usize,
    rows: usize,
    extra: &[&str],
    envs: &[(&str, &str)],
    shim: fn(&Path, &Path),
) -> Screen {
    let tree = dir.join("tree");
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).expect("the repo folder is created");
    let log = dir.join("argv.log");
    shim(&tree.join(".skilled/bin/bots.cjs"), &log);

    let (master, slave) = open_pty();
    set_size_to(slave, cols, rows);

    let mut command = Command::new(env!("CARGO_BIN_EXE_bots-ui"));
    command.arg("--repo").arg(&repo);
    command.arg("--skilled-tree").arg(&tree);
    command.args(extra);
    command.env_remove("TERM_PROGRAM");
    command.env_remove("TMUX");
    // Skips the start-up background query, so no test waits out its window.
    command.env("BOTS_NO_BG_QUERY", "1");
    command.envs(envs.iter().copied());
    command.stdin(slave_stdio(slave));
    command.stdout(slave_stdio(slave));
    command.stderr(slave_stdio(slave));
    // SAFETY: the closure runs in the child between `fork` and `exec`, and it only makes the
    // two async-signal-safe calls that give the child the slave as its controlling terminal.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().expect("the screen starts");
    let running = Running { child };
    // SAFETY: `slave` is the parent's own copy and the child holds its own duplicates, so
    // closing it here only lets the master read end when the child exits.
    unsafe {
        libc::close(slave);
    }

    let output = Arc::new(Mutex::new(Vec::new()));
    let reader = start_reader(master, Arc::clone(&output));
    // SAFETY: `master` is the descriptor `open_pty` returned and the writer is its only owner.
    let keys = unsafe { File::from_raw_fd(master) };
    Screen {
        running,
        keys,
        output,
        reader,
    }
}

/// Starts the screen as `start_screen_with` does, with `envs` set in its environment and the shim
/// `shim` writes.
///
/// It returns once the screen has left the Chat start, so a case that only presses keys begins on
/// Activity.
fn start_screen_env(
    dir: &Path,
    cols: usize,
    rows: usize,
    extra: &[&str],
    envs: &[(&str, &str)],
    shim: fn(&Path, &Path),
) -> Screen {
    let mut screen = spawn_screen_env(dir, cols, rows, extra, envs, shim);
    leave_chat_start(&screen.output, &mut screen.keys, cols, rows);
    screen
}

/// Runs the screen with its stdout on a pipe when `stdout_on_pipe` is true and on the terminal
/// otherwise, and returns everything stdout held once the screen quit.
///
/// The tree, the shim, the pseudo-terminal, its reader and the session setup are the ones
/// `start_screen_at` uses, so the only thing that changes between the two runs is the stream the
/// frames are written to. The environment never turns the colour off, because `TERM` names one
/// that asks for colour and the two variables a screen reads for a colour request are cleared.
/// Stdout on the write end of a pipe is read to its end on a thread of its own, so the screen
/// never blocks on a full pipe, and the master is always read too, so the terminal never fills.
fn piped_screen_bytes(dir: &Path, stdout_on_pipe: bool) -> Vec<u8> {
    piped_screen_steps(dir, stdout_on_pipe, &[])
}

/// Runs the screen as `piped_screen_bytes` does and, before the quit, presses each step's bytes
/// and waits until the screen drawn from stdout holds the step's text, so a key never lands
/// before the frame it answers.
fn piped_screen_steps(dir: &Path, stdout_on_pipe: bool, steps: &[(&[u8], &str)]) -> Vec<u8> {
    let tree = dir.join("tree");
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).expect("the repo folder is created");
    let log = dir.join("argv.log");
    write_shim(&tree.join(".skilled/bin/bots.cjs"), &log);

    let (master, slave) = open_pty();
    set_size(slave);

    let mut command = Command::new(env!("CARGO_BIN_EXE_bots-ui"));
    command.arg("--repo").arg(&repo);
    command.arg("--skilled-tree").arg(&tree);
    // The environment alone must never turn the colour off, so the two variables a screen reads
    // for a colour request are cleared and TERM names one that asks for colour.
    command.env_remove("NO_COLOR");
    command.env("TERM", "xterm-256color");
    command.env_remove("COLORTERM");
    // Skips the start-up background query, so no test waits out its window.
    command.env("BOTS_NO_BG_QUERY", "1");
    command.stdin(slave_stdio(slave));
    // Stdout is the stream under test: the write end of a pipe, whose bytes a thread of its own
    // collects, or the terminal, whose bytes the reader on the master collects.
    let piped = if stdout_on_pipe {
        let (reader, writer) = std::io::pipe().expect("the pipe opens");
        command.stdout(writer);
        let output = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&output);
        let collecting = std::thread::spawn(move || {
            let mut reader = reader;
            let mut chunk = [0u8; 4096];
            loop {
                match reader.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(read) => {
                        let mut bytes =
                            sink.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                        bytes.extend_from_slice(&chunk[..read]);
                    }
                    Err(_) => break,
                }
            }
        });
        Some((output, collecting))
    } else {
        command.stdout(slave_stdio(slave));
        None
    };
    command.stderr(slave_stdio(slave));
    // SAFETY: the closure runs in the child between `fork` and `exec`, and it only makes the
    // two async-signal-safe calls that give the child the slave as its controlling terminal.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().expect("the screen starts");
    let mut running = Running { child };
    // The command holds the parent's own copy of the child's streams, so a piped stdout only
    // reaches its end of the file once it is dropped and the screen is gone.
    drop(command);
    // SAFETY: `slave` is the parent's own copy and the child holds its own duplicates, so
    // closing it here only lets the master read end when the child exits.
    unsafe {
        libc::close(slave);
    }

    let output = Arc::new(Mutex::new(Vec::new()));
    let reader = start_reader(master, Arc::clone(&output));
    // SAFETY: `master` is the descriptor `open_pty` returned and the writer is its only owner.
    let mut keys = unsafe { File::from_raw_fd(master) };

    // A frame is what stdout carries either way, so waiting for the first tab's label proves one
    // landed before the quit presses are sent.
    let stdout = match &piped {
        Some((bytes, _)) => Arc::clone(bytes),
        None => Arc::clone(&output),
    };
    let limit = Duration::from_secs(10);
    let started = Instant::now();
    loop {
        let so_far = stdout
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        if find(&so_far, b"Activity").is_some() {
            break;
        }
        assert!(
            started.elapsed() < limit,
            "stdout never held a frame within {limit:?}. Wrote:\n{}",
            String::from_utf8_lossy(&so_far)
        );
        std::thread::sleep(POLL);
    }

    for (bytes, text) in steps {
        press(&mut keys, bytes);
        let started = Instant::now();
        loop {
            let so_far = stdout
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .clone();
            if screen(&so_far).iter().any(|row| row.contains(text)) {
                break;
            }
            if started.elapsed() >= limit {
                // SAFETY: the pid is the child this test spawned and `SIGKILL` only ends it.
                unsafe {
                    libc::kill(running.child.id() as libc::pid_t, libc::SIGKILL);
                }
                let _ = running.child.wait();
                panic!(
                    "stdout never drew {text:?} within {limit:?} after {bytes:?}:\n{:#?}",
                    screen(&so_far)
                );
            }
            std::thread::sleep(POLL);
        }
    }

    // The first press draws the exit hint, and the second one leaves.
    press(&mut keys, &[0x04]);
    std::thread::sleep(Duration::from_millis(300));
    press(&mut keys, &[0x04]);
    let Some(status) = wait_exit(&mut running, limit) else {
        kill_and_fail(&mut running, "its second Ctrl+D")
    };
    assert_eq!(status.code(), Some(0), "the screen exits cleanly");

    let _ = reader.join();
    match piped {
        Some((bytes, collecting)) => {
            collecting.join().expect("the stdout reader ends");
            let bytes = bytes
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            bytes.clone()
        }
        None => output
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone(),
    }
}

/// Starts an interactive shell on a pseudo-terminal over the same fixture the screen reads.
///
/// The shell holds job control over the terminal, so a screen it starts as a job is a child the
/// shell can stop and continue, which is the only way a `Ctrl+Z` press reaches a shell. The temp
/// folder, the shim, the pseudo-terminal and the reader thread are set up here, so a test only
/// types a command line and reads the bytes.
fn start_shell(dir: &Path) -> Screen {
    let tree = dir.join("tree");
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).expect("the repo folder is created");
    let log = dir.join("argv.log");
    write_shim(&tree.join(".skilled/bin/bots.cjs"), &log);

    let (master, slave) = open_pty();
    set_size(slave);

    let mut command = Command::new("bash");
    command.arg("--norc");
    command.arg("--noprofile");
    command.arg("-i");
    // The environment is cleared and then filled with the few values the shell needs, so a job it
    // starts finds the tools on disk, writes its history under the temp folder and draws on the
    // pseudo-terminal rather than on whatever the machine's own settings name.
    command.env_clear();
    command.env("PATH", std::env::var("PATH").unwrap_or_default());
    command.env("HOME", dir);
    command.env("TERM", "xterm-256color");
    command.env("PS1", "$ ");
    // Skips the start-up background query, so no test waits out its window.
    command.env("BOTS_NO_BG_QUERY", "1");
    command.stdin(slave_stdio(slave));
    command.stdout(slave_stdio(slave));
    command.stderr(slave_stdio(slave));
    // SAFETY: the closure runs in the child between `fork` and `exec`, and it only makes the
    // two async-signal-safe calls that give the child the slave as its controlling terminal.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().expect("the shell starts");
    let running = Running { child };
    // SAFETY: `slave` is the parent's own copy and the child holds its own duplicates, so
    // closing it here only lets the master read end when the child exits.
    unsafe {
        libc::close(slave);
    }

    let output = Arc::new(Mutex::new(Vec::new()));
    let reader = start_reader(master, Arc::clone(&output));
    // SAFETY: `master` is the descriptor `open_pty` returned and the writer is its only owner.
    let keys = unsafe { File::from_raw_fd(master) };
    Screen {
        running,
        keys,
        output,
        reader,
    }
}

/// Types `line` at a fresh shell's prompt and presses Ctrl+Z, then proves the job it starts stops,
/// leaves the alternate screen and is named stopped by the shell.
///
/// A `fg` after that must draw the frame whole again, and the presses that follow must leave the
/// screen with the shell's prompt written once more. `answer` says whether a thread answers the
/// screen's cursor position requests, so a test can leave them unanswered the way a terminal that
/// never reports its cursor would.
fn suspend_the_job_and_continue_it(dir: &Path, line: &str, answer: bool) {
    let mut session = start_shell(dir);
    let stop = Arc::new(AtomicBool::new(false));
    let answering = answer.then(|| {
        answer_cursor_requests(
            &session.output,
            &session.keys,
            &stop,
            Duration::from_secs(120),
        )
    });

    // The prompt is the shell's own first write, so waiting for it proves the shell reads a
    // command line before the typed line reaches it.
    wait_bytes(&session.output, 0, b"$ ", Duration::from_secs(15));
    press(&mut session.keys, line.as_bytes());

    // The status row's notice comes from the inbox read, so waiting for it on Activity proves the
    // first frame landed.
    leave_chat_start(&session.output, &mut session.keys, COLS, ROWS);
    wait_screen(&session.output, "need you", Duration::from_secs(15));

    let pressed = written(&session.output);
    press(&mut session.keys, &[0x1a]);
    let left = wait_bytes(
        &session.output,
        pressed,
        b"\x1b[?1049l",
        Duration::from_secs(5),
    );
    assert!(
        find(&left, b"\x1b[?1049l").is_some(),
        "the stopped screen never left the alternate screen"
    );
    // The shell names the job it stopped, so the word proves the press reached the job control a
    // shell holds and not only the screen's own process.
    wait_bytes(&session.output, pressed, b"Stopped", Duration::from_secs(5));

    let continued = written(&session.output);
    press(&mut session.keys, b"fg\n");
    let redrawn = wait_frame_after(
        &session.output,
        continued,
        "need you",
        Duration::from_secs(10),
    );
    assert!(
        find(&redrawn, b"\x1b[?1049h").is_some(),
        "the continued screen never took the alternate screen again. Wrote:\n{}",
        String::from_utf8_lossy(&redrawn)
    );

    // The title stack was popped on the way out, so the count is written again on the way back.
    let titled = wait_bytes(
        &session.output,
        continued,
        b"\x1b]2;",
        Duration::from_secs(5),
    );
    assert!(
        find(&titled, b"\x1b]2;").is_some(),
        "the continued screen never wrote its title again, so the count was lost. Wrote:\n{}",
        String::from_utf8_lossy(&titled)
    );

    // The first press draws the exit hint, and the second one leaves.
    let exiting = written(&session.output);
    press(&mut session.keys, b"\x04");
    std::thread::sleep(Duration::from_millis(200));
    press(&mut session.keys, b"\x04");
    // The shell draws its prompt once the job ends, so a prompt after the presses proves the
    // terminal came back to the shell rather than leaving it with a screen that is gone.
    wait_bytes(&session.output, exiting, b"$ ", Duration::from_secs(10));
    press(&mut session.keys, b"exit\n");

    let started = Instant::now();
    while !session.reader.is_finished() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the shell did not exit after the exit line"
        );
        std::thread::sleep(POLL);
    }
    let _ = session.reader.join();
    stop.store(true, Ordering::SeqCst);
    if let Some(answering) = answering {
        let _ = answering.join();
    }
}

/// Proves the built binary answers one inbox item when it runs on a real terminal.
#[test]
fn answers_one_item_in_a_pseudo_terminal() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");
    let tree = dir.join("tree");
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).expect("the repo folder is created");
    let log = dir.join("argv.log");
    write_shim(&tree.join(".skilled/bin/bots.cjs"), &log);

    let (master, slave) = open_pty();
    set_size(slave);

    let mut command = Command::new(env!("CARGO_BIN_EXE_bots-ui"));
    command.arg("--repo").arg(&repo);
    command.arg("--skilled-tree").arg(&tree);
    command.stdin(slave_stdio(slave));
    command.stdout(slave_stdio(slave));
    command.stderr(slave_stdio(slave));
    // SAFETY: the closure runs in the child between `fork` and `exec`, and it only makes the
    // two async-signal-safe calls that give the child the slave as its controlling terminal.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().expect("the screen starts");
    // The command still owns the three slave handles it gave the child. Left open here, they
    // keep a Linux master open after the screen exits, so the reader thread never ends.
    drop(command);
    let mut running = Running { child };
    // SAFETY: `slave` is the parent's own copy and the child holds its own duplicates, so
    // closing it here only lets the master read end when the child exits.
    unsafe {
        libc::close(slave);
    }

    let output = Arc::new(Mutex::new(Vec::new()));
    let reader = start_reader(master, Arc::clone(&output));
    // SAFETY: `master` is the descriptor `open_pty` returned and the writer is its only owner.
    let mut keys = unsafe { File::from_raw_fd(master) };

    leave_chat_start(&output, &mut keys, COLS, ROWS);
    wait_screen(&output, "hello", Duration::from_secs(15));
    press(&mut keys, b"]");
    wait_screen(&output, "Ship the release?", Duration::from_secs(10));
    press(&mut keys, b"\r");
    wait_screen(&output, "Permission needed", Duration::from_secs(10));
    press(&mut keys, b"y");
    wait_screen(&output, "approved", Duration::from_secs(15));

    let written = std::fs::read_to_string(&log).expect("the fixture log is readable");
    let answers: Vec<&str> = written
        .lines()
        .filter(|line| line.starts_with("answer"))
        .collect();
    assert_eq!(answers.len(), 1, "one answer is written, log:\n{written}");
    assert_eq!(
        answers[0],
        format!(
            "answer --scope once --repo {} -- {ITEM} approve",
            repo.display()
        )
    );

    // The first press draws the exit hint, and the second one leaves.
    press(&mut keys, b"\x04");
    press(&mut keys, b"\x04");
    let started = Instant::now();
    let status = loop {
        match running.child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(error) => panic!("waiting for the screen failed: {error}"),
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the screen did not exit after Ctrl+D"
        );
        std::thread::sleep(POLL);
    };
    assert_eq!(status.code(), Some(0), "the screen exits cleanly");

    let _ = reader.join();
    drop(keys);
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves the screen saves the terminal title, names itself before the first read, names the
/// waiting count in it and restores it.
#[test]
fn ui_16_the_title_names_the_waiting_count_and_exit_restores_it() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-title-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut session = start_screen(&dir);

    let open = fixture_open_items();
    assert!(
        open >= 1,
        "the fixture lists an open item, so the title names a count"
    );
    // The status row's notice counts the same rows the title does, so waiting for it proves the
    // inbox read landed and the title was written before the quit.
    wait_screen(&session.output, "need you", Duration::from_secs(15));
    // The first press draws the exit hint, and the second one leaves.
    press(&mut session.keys, b"\x04");
    press(&mut session.keys, b"\x04");
    let started = Instant::now();
    let status = loop {
        match session.running.child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(error) => panic!("waiting for the screen failed: {error}"),
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the screen did not exit after Ctrl+D"
        );
        std::thread::sleep(POLL);
    };
    assert_eq!(status.code(), Some(0), "the screen exits cleanly");

    let _ = session.reader.join();
    let bytes = session
        .output
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();

    let title = format!("\x1b]2;! {open} waiting - bots\x1b\\");
    let saved = find(&bytes, b"\x1b[22;0t").expect("the title is saved on entry");
    let start = find(&bytes, b"\x1b]2;bots\x1b\\").unwrap_or_else(|| {
        panic!(
            "the title never named the screen before the first read. Captured bytes:\n{}",
            String::from_utf8_lossy(&bytes)
        )
    });
    let named = find(&bytes, title.as_bytes()).unwrap_or_else(|| {
        panic!(
            "the title never read {title:?}. Captured bytes:\n{}",
            String::from_utf8_lossy(&bytes)
        )
    });
    let restored = find(&bytes, b"\x1b[23;0t").expect("the title is restored on exit");
    assert!(saved < start, "the title is saved before it is set");
    assert!(
        start < named,
        "the screen names itself before the first read names the count"
    );
    assert!(named < restored, "the title is restored after it is set");

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves the binary wires the notifier from its environment: under `--bell` on a listed terminal
/// outside tmux, a refresh that raises the open count writes one OSC 9 notification naming it.
#[test]
fn tx_01_the_binary_posts_osc9_on_a_listed_terminal_when_a_refresh_raises_the_count() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-osc9-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let open = fixture_open_items();
    assert!(
        open >= 2,
        "the fixture lists two open items, so holding one back still leaves a count to rise from"
    );
    let mut session = start_screen_env(
        &dir,
        COLS,
        ROWS,
        &["--bell"],
        &[("TERM_PROGRAM", "iTerm.app")],
        write_held_shim,
    );
    // The Inbox tab counts the open items, so its exact count proves the first read landed with
    // one item held back. The Activity title also says `need you`, but it counts activity rows
    // rather than the held inbox read.
    let held = open - 1;
    let notice_text = format!("Inbox ({held})");
    wait_screen(&session.output, &notice_text, Duration::from_secs(15));
    let offset = written(&session.output);
    std::fs::write(dir.join(SHOWN_MARKER), b"").expect("the marker is written");
    press(&mut session.keys, b"r");
    // The notice names the item the held read kept back, by its bot and its question.
    let tail = wait_bytes(&session.output, offset, b" asks: ", Duration::from_secs(15));
    assert!(
        find(&tail, b"\x1b]9;bots: ").is_some(),
        "the notice names the item it rings for: {:?}",
        String::from_utf8_lossy(&tail)
    );
    // A `TMUX` inherited from the shell that runs the suite would wrap the sequence for tmux.
    assert!(
        find(&tail, b"\x1bPtmux;").is_none(),
        "outside tmux the sequence is not wrapped: {:?}",
        String::from_utf8_lossy(&tail)
    );

    drop(session);
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves Ctrl+Z hands the terminal back: a screen running as a job of an interactive shell stops
/// through the shell's own job control, leaves the alternate screen and draws the tab whole again
/// on a continue.
#[test]
fn ui_32_ctrl_z_stops_the_screen_and_a_continue_redraws_it() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-suspend-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let repo = dir.join("repo");
    let tree = dir.join("tree");
    let line = format!(
        "'{}' --repo '{}' --skilled-tree '{}'\n",
        env!("CARGO_BIN_EXE_bots-ui"),
        repo.display(),
        tree.display(),
    );
    suspend_the_job_and_continue_it(&dir, &line, true);

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A screen that follows the theme, with the interposer in front of crossterm, stops on Ctrl+Z
/// and hands the terminal to the shell, which reads the `fg` typed at its prompt, and after the
/// continue the keys reach the screen through the interposer again.
#[test]
fn interposer_ctrl_z_stops_and_continues_a_following_screen() {
    let dir = case_dir("interposer-suspend");
    let repo = dir.join("repo");
    let tree = dir.join("tree");
    let line = format!(
        "BOTS_NO_BG_QUERY=0 COLORTERM= NO_COLOR= '{}' --repo '{}' --skilled-tree '{}'\n",
        env!("CARGO_BIN_EXE_bots-ui"),
        repo.display(),
        tree.display(),
    );
    suspend_the_job_and_continue_it(&dir, &line, true);
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves a terminal that never answers a cursor position request still gets the whole frame back
/// after a continue, because the repaint asks the terminal nothing.
#[test]
fn ui_32_a_terminal_that_never_answers_still_gets_its_frame_back() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-silent-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let repo = dir.join("repo");
    let tree = dir.join("tree");
    let line = format!(
        "'{}' --repo '{}' --skilled-tree '{}'\n",
        env!("CARGO_BIN_EXE_bots-ui"),
        repo.display(),
        tree.display(),
    );
    suspend_the_job_and_continue_it(&dir, &line, false);

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves Ctrl+Z stops the screen's whole process group, so a launcher parent that shares the
/// group stops with it and the shell gets the terminal back.
///
/// A parent in the screen's group stands in for the node launcher. The typed line runs the screen
/// under `sh -c` and its trailing `:` keeps `sh` from replacing itself with the screen, so `sh`
/// stays that parent in the same group.
#[test]
fn ui_32_ctrl_z_stops_a_launcher_parent_with_the_screen() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-launcher-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let repo = dir.join("repo");
    let tree = dir.join("tree");
    let screen = format!(
        "'{}' --repo '{}' --skilled-tree '{}'",
        env!("CARGO_BIN_EXE_bots-ui"),
        repo.display(),
        tree.display(),
    );
    // The outer quotes are single, so every quote the screen's own line holds is closed, escaped
    // and opened again, and `sh` reads back the same command line.
    let quoted = screen.replace('\'', r"'\''");
    let line = format!("sh -c '{quoted}; :'\n");
    suspend_the_job_and_continue_it(&dir, &line, true);

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves a screen that leads its own session keeps running after Ctrl+Z, because no shell holds
/// job control over it and a stop nothing could continue would freeze the screen.
#[test]
fn ui_32_an_orphaned_screen_keeps_running_after_ctrl_z() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-orphan-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut session = start_screen(&dir);
    let pid = session.running.child.id() as libc::pid_t;
    let stop = Arc::new(AtomicBool::new(false));
    let answering = answer_cursor_requests(
        &session.output,
        &session.keys,
        &stop,
        Duration::from_secs(60),
    );

    // The status row's notice comes from the inbox read, so waiting for it proves the first
    // frame landed.
    wait_screen(&session.output, "need you", Duration::from_secs(15));
    press(&mut session.keys, &[0x1a]);
    // The status row carries the screen's own word that it found no shell to stop to, so waiting
    // for it proves the press was handled before the process is inspected.
    wait_screen(
        &session.output,
        "no shell to suspend to",
        Duration::from_secs(10),
    );

    let mut status = 0;
    // SAFETY: `status` is a live integer and `pid` is the child this test spawned, so the call
    // writes only into `status` and reaps nothing while the child runs.
    let waited = unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG | libc::WUNTRACED) };
    assert_eq!(
        waited, 0,
        "the screen stopped or exited although no shell could continue it, status {status}"
    );

    // The first press draws the exit hint, and the second one leaves.
    press(&mut session.keys, b"\x04");
    std::thread::sleep(Duration::from_millis(200));
    press(&mut session.keys, b"\x04");
    let started = Instant::now();
    while !session.reader.is_finished() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the screen did not exit after Ctrl+D"
        );
        std::thread::sleep(POLL);
    }
    let _ = session.reader.join();
    stop.store(true, Ordering::SeqCst);
    let _ = answering.join();

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves `Ctrl+J` reaches the screen as its own key: in raw mode the terminal sends byte 0x0A and
/// the key map reads that byte as `Ctrl+J`, so the key types a second draft row instead of sending
/// the first one.
#[test]
fn ui_19_ctrl_j_reaches_the_screen_as_its_own_key() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-ctrl-j-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");
    let log = dir.join("argv.log");

    let mut session = start_screen(&dir);

    // The status row's notice comes from the inbox read, so waiting for it proves the first
    // frame landed and the status read named the bots the Chat tab picks from.
    wait_screen(&session.output, "need you", Duration::from_secs(15));
    // A terminal sends Alt+4 as Esc then the digit. The screen chose the first bot, archive, at
    // start-up, so the picker is opened on it with b. Two Downs reach hello, the bot whose
    // transcript the fixture prints, and Enter keeps it.
    press(&mut session.keys, b"\x1b4");
    open_the_picker(&session.output, &mut session.keys, COLS, ROWS);
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Enter to type", Duration::from_secs(10));
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Message hello", Duration::from_secs(10));

    // The three bytes are the one key, a line feed and the next character. A line feed read as
    // Enter would send "a" and clear the draft, so the two rows would never be drawn.
    press(&mut session.keys, b"a");
    press(&mut session.keys, b"\n");
    press(&mut session.keys, b"b");
    wait_draft_rows(&session.output, "a", "b", Duration::from_secs(10));

    let logged = std::fs::read_to_string(&log).unwrap_or_default();
    let sent: Vec<&str> = logged
        .lines()
        .filter(|line| line.contains("chat --message"))
        .collect();
    assert!(
        sent.is_empty(),
        "Ctrl+J sent a message instead of typing a line feed: {sent:?}"
    );

    // The first press draws the exit hint, and the second one leaves.
    press(&mut session.keys, b"\x04");
    std::thread::sleep(Duration::from_millis(200));
    press(&mut session.keys, b"\x04");
    let started = Instant::now();
    while !session.reader.is_finished() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the screen did not exit after Ctrl+D"
        );
        std::thread::sleep(POLL);
    }
    let _ = session.reader.join();

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves `--version` still exits cleanly when nothing is left to read its output.
///
/// The reader is dropped before the child starts, so the child's one write finds no reader and
/// fails. A version request that panics on that failure exits 101 rather than 0.
#[test]
fn version_exits_cleanly_when_the_reader_is_gone() {
    let (reader, writer) = std::io::pipe().expect("the pipe opens");
    drop(reader);

    let status = Command::new(env!("CARGO_BIN_EXE_bots-ui"))
        .arg("--version")
        .stdout(Stdio::from(writer))
        .status()
        .expect("the version request runs");

    assert_eq!(status.code(), Some(0), "the version request exits cleanly");
}

/// How long the screen may take to quit after its terminal hangs up or a signal arrives.
const HANGUP_LIMIT: Duration = Duration::from_secs(3);

/// A screen running on a pseudo-terminal whose master one holder thread owns alone.
struct HeldScreen {
    /// The child the test drives.
    running: Running,
    /// Everything the terminal wrote.
    output: Arc<Mutex<Vec<u8>>>,
    /// Set when the test wants the holder to end, which closes the master.
    stop: Arc<AtomicBool>,
    /// The thread that owns the master and answers the screen's cursor requests.
    holder: std::thread::JoinHandle<()>,
}

/// Starts the screen on a pseudo-terminal over the fixture CLI and returns what drives it.
///
/// The master has one holder and no other copy, so ending the holder thread hangs the terminal
/// up the way a closed terminal does. The temp folder, the shim, the pseudo-terminal and the
/// holder thread are all set up here, so a test only waits for a frame and then hangs up.
///
/// `stderr_on_terminal` puts stderr on the pseudo-terminal too, so a case can prove nothing
/// written on the way out panics on the hung-up terminal. `own_session` gives the child a session
/// of its own with the slave as its controlling terminal, so the kernel sends the hang-up signal
/// itself. A child left in the test's own session takes no signal from the hang-up, so only the
/// screen's own watch on its input can end it.
fn start_held_screen(dir: &Path, stderr_on_terminal: bool, own_session: bool) -> HeldScreen {
    let tree = dir.join("tree");
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).expect("the repo folder is created");
    let log = dir.join("argv.log");
    write_shim(&tree.join(".skilled/bin/bots.cjs"), &log);

    let (master, slave) = open_pty();
    // The master must have one holder only, so no child may inherit a copy that would keep the
    // terminal from hanging up when the holder closes it.
    // SAFETY: `master` is the descriptor `open_pty` just returned and `F_SETFD` only sets its
    // close-on-exec flag.
    let flagged = unsafe { libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC) };
    assert_eq!(
        flagged,
        0,
        "setting close-on-exec on the pseudo-terminal master failed: {}",
        std::io::Error::last_os_error()
    );
    set_size(slave);

    let mut command = Command::new(env!("CARGO_BIN_EXE_bots-ui"));
    command.arg("--repo").arg(&repo);
    command.arg("--skilled-tree").arg(&tree);
    // Skips the start-up background query, so no test waits out its window.
    command.env("BOTS_NO_BG_QUERY", "1");
    command.stdin(slave_stdio(slave));
    command.stdout(slave_stdio(slave));
    // Stderr is not the terminal unless a case asks for it, so a write on the way out cannot
    // panic on the hung-up terminal and change the exit code a case reads.
    if stderr_on_terminal {
        command.stderr(slave_stdio(slave));
    } else {
        command.stderr(Stdio::null());
    }
    if own_session {
        // SAFETY: the closure runs in the child between `fork` and `exec`, and it only makes the
        // two async-signal-safe calls that give the child the slave as its controlling terminal.
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
    let child = command.spawn().expect("the screen starts");
    let running = Running { child };
    // SAFETY: `slave` is the parent's own copy and the child holds its own duplicates, so
    // closing it here only lets the master read end when the child exits.
    unsafe {
        libc::close(slave);
    }

    let output = Arc::new(Mutex::new(Vec::new()));
    let stop = Arc::new(AtomicBool::new(false));
    // SAFETY: `master` is the descriptor `open_pty` returned and the holder thread is its only
    // owner.
    let mut file = unsafe { File::from_raw_fd(master) };
    let holder = {
        let output = Arc::clone(&output);
        let stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            let mut chunk = [0u8; 4096];
            let mut answered = 0usize;
            'holder: loop {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let mut polled = libc::pollfd {
                    fd: master,
                    events: libc::POLLIN,
                    revents: 0,
                };
                // SAFETY: `polled` is one live `pollfd` and the call reads and writes only it.
                let ready = unsafe { libc::poll(&mut polled, 1, 50) };
                if ready < 0 {
                    break;
                }
                if polled.revents != 0 {
                    match file.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(read) => {
                            let mut bytes = output
                                .lock()
                                .unwrap_or_else(|poisoned| poisoned.into_inner());
                            bytes.extend_from_slice(&chunk[..read]);
                        }
                        Err(_) => break,
                    }
                }
                let requests = {
                    let bytes = output
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    count(&bytes, b"\x1b[6n")
                };
                while answered < requests {
                    if file.write_all(b"\x1b[1;1R").is_err() || file.flush().is_err() {
                        break 'holder;
                    }
                    answered += 1;
                }
            }
        })
    };

    HeldScreen {
        running,
        output,
        stop,
        holder,
    }
}

/// Waits until the screen exits, and returns its status, or `None` when `limit` passes first.
fn wait_exit(running: &mut Running, limit: Duration) -> Option<ExitStatus> {
    let started = Instant::now();
    loop {
        match running.child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) => {}
            Err(error) => panic!("waiting for the screen failed: {error}"),
        }
        if started.elapsed() >= limit {
            return None;
        }
        std::thread::sleep(POLL);
    }
}

/// Kills the screen and fails the test, so the test never leaves a spinning screen behind and
/// never hangs the suite.
fn kill_and_fail(running: &mut Running, what: &str) -> ! {
    // SAFETY: `running.child.id()` is the pid of the child this test spawned and `SIGKILL` only
    // ends that process.
    unsafe {
        libc::kill(running.child.id() as libc::pid_t, libc::SIGKILL);
    }
    let _ = running.child.wait();
    panic!("the screen was still running {HANGUP_LIMIT:?} after {what} and was killed");
}

/// Proves the screen quits by itself within three seconds once its terminal hangs up, with no
/// SIGTERM needed.
#[test]
fn hangup_the_screen_exits_when_its_terminal_hangs_up() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-hangup-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut held = start_held_screen(&dir, false, true);

    // The Inbox tab's count comes from the inbox read, so the first frame has landed.
    wait_screen(&held.output, "Inbox (", Duration::from_secs(15));

    // The start-up reads must land before the hang-up, so no late reply fails a draw on the dead
    // terminal, and the next poll is five seconds away.
    std::thread::sleep(Duration::from_secs(1));

    // The holder owned the only copy of the master, so ending it closes the master and the
    // kernel hangs the terminal up.
    held.stop.store(true, Ordering::SeqCst);
    held.holder.join().expect("the holder thread ends");

    let Some(status) = wait_exit(&mut held.running, HANGUP_LIMIT) else {
        kill_and_fail(&mut held.running, "its terminal hung up")
    };
    assert_eq!(
        status.code(),
        Some(128 + libc::SIGHUP),
        "the screen quits through the hang-up signal"
    );

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves a SIGTERM still ends the screen while its terminal stays open.
#[test]
fn hangup_a_sigterm_with_the_terminal_open_still_ends_the_screen() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-sigterm-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut held = start_held_screen(&dir, false, true);

    // The Inbox tab's count comes from the inbox read, so the first frame has landed.
    wait_screen(&held.output, "Inbox (", Duration::from_secs(15));

    // SAFETY: `held.running.child.id()` is the pid of the child this test spawned and `SIGTERM`
    // only asks that process to end.
    let sent = unsafe { libc::kill(held.running.child.id() as libc::pid_t, libc::SIGTERM) };
    assert_eq!(
        sent,
        0,
        "the SIGTERM is sent: {}",
        std::io::Error::last_os_error()
    );

    let Some(status) = wait_exit(&mut held.running, HANGUP_LIMIT) else {
        kill_and_fail(&mut held.running, "a SIGTERM")
    };
    assert_eq!(
        status.code(),
        Some(128 + libc::SIGTERM),
        "the screen quits with the signal's code"
    );

    held.stop.store(true, Ordering::SeqCst);
    held.holder.join().expect("the holder thread ends");

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves a hang-up still ends the screen with the hang-up signal's code when stderr is the
/// hung-up terminal too, so no write on the way out panics and turns the code into 101.
#[test]
fn hangup_with_stderr_on_the_terminal_still_quits_with_the_hangup_code() {
    let dir =
        std::env::temp_dir().join(format!("bots-tui-pty-hangup-stderr-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut held = start_held_screen(&dir, true, true);

    // The Inbox tab's count comes from the inbox read, so the first frame has landed.
    wait_screen(&held.output, "Inbox (", Duration::from_secs(15));

    // The start-up reads must land before the hang-up, so no late reply fails a draw on the dead
    // terminal, and the next poll is five seconds away.
    std::thread::sleep(Duration::from_secs(1));

    // The holder owned the only copy of the master, so ending it closes the master and the
    // kernel hangs the terminal up.
    held.stop.store(true, Ordering::SeqCst);
    held.holder.join().expect("the holder thread ends");

    let Some(status) = wait_exit(&mut held.running, HANGUP_LIMIT) else {
        kill_and_fail(&mut held.running, "its terminal hung up")
    };
    assert_eq!(
        status.code(),
        Some(128 + libc::SIGHUP),
        "the screen quits through the hang-up signal, not through a panic on the dead terminal"
    );

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves a closed terminal ends the screen with the hang-up code even when the kernel sends no
/// signal, because the child keeps the test's own session and only the screen's own watch sees it.
#[test]
fn pf_01_a_closed_terminal_without_a_signal_ends_the_screen() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-closed-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut held = start_held_screen(&dir, false, false);

    // The Inbox tab's count comes from the inbox read, so the first frame has landed.
    wait_screen(&held.output, "Inbox (", Duration::from_secs(15));

    // The start-up reads must land before the hang-up, so no late reply fails a draw on the dead
    // terminal.
    std::thread::sleep(Duration::from_secs(1));

    // The holder owned the only copy of the master, so ending it closes the master and the
    // terminal hangs up with no signal, because the child never left the test's own session.
    held.stop.store(true, Ordering::SeqCst);
    held.holder.join().expect("the holder thread ends");

    let Some(status) = wait_exit(&mut held.running, HANGUP_LIMIT) else {
        kill_and_fail(&mut held.running, "its terminal closed without a signal")
    };
    assert_eq!(
        status.code(),
        Some(128 + libc::SIGHUP),
        "the screen quits through its own hang-up watch"
    );

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves every byte the Orca phone app's key rail sends reaches the action the operator needs with
/// the screen running in the phone's own 46 by 36 terminal.
///
/// The rail is drawn by the phone, so a key the screen stops binding is a button that still looks
/// live and does nothing at all. Each sequence is pressed through a real pseudo-terminal and the
/// screen has to show its effect before the next one is sent, so a press that lost its action fails
/// here instead of on a phone.
#[test]
fn vr_16_phone_rail_bytes_reach_every_action() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-phone-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut session = start_screen_at(&dir, PHONE_COLS, PHONE_ROWS);
    // The waits read the bytes through a handle of their own, so a press can hold the session while
    // the frame it caused is read.
    let output = Arc::clone(&session.output);

    // The status row's notice comes from the inbox read, so waiting for it beside the top bar
    // proves the first frame landed whole at the phone's size.
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the first frame at the phone's size",
        PHONE_LIMIT,
        |rows| row_holds(rows, TOP_ROW, "Activity") && row_holds(rows, TITLE_ROW, "need you"),
    );

    // Alt plus a digit is what the rail sends for the four tab keys. The Chat tab keeps the bot the
    // screen chose at start-up, so b opens the picker, and an open picker holds every key, so its
    // own arrows and Enter pick the bot before the last digit is pressed. The picker lists the bots in the status order, so two
    // Downs reach hello, the one bot whose conversation the fixture prints.
    press(&mut session.keys, b"\x1b2");
    wait_top_tab(&output, "Inbox");
    press(&mut session.keys, b"\x1b3");
    wait_top_tab(&output, "Routines");
    press(&mut session.keys, b"\x1b4");
    wait_top_tab(&output, "Chat");
    open_the_picker(&output, &mut session.keys, PHONE_COLS, PHONE_ROWS);
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the Chat tab with its bot picker",
        PHONE_LIMIT,
        |rows| row_holds(rows, TOP_ROW, "Chat") && holds(rows, "choose a bot"),
    );
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\r");
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the Chat composer at rest",
        PHONE_LIMIT,
        |rows| holds(rows, "Enter to type"),
    );
    press(&mut session.keys, b"\x1b1");
    wait_top_tab(&output, "Activity");

    // The two brackets step one tab either way. Neither press lands on Chat, where an open composer
    // would take the bracket as a typed character instead of a tab step.
    press(&mut session.keys, b"]");
    wait_top_tab(&output, "Inbox");
    press(&mut session.keys, b"[");
    wait_top_tab(&output, "Activity");

    // The two arrows move the list's selection, which only the selected row's own mark shows, so the
    // row the mark stands on is what proves the press reached the list.
    let screen = wait_top_tab(&output, "Activity");
    let Some(marked) = mark_row(&screen) else {
        panic!(
            "the Activity list marks no selected row. Last screen:\n{}",
            screen.join("\n")
        );
    };
    press(&mut session.keys, b"\x1b[B");
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the selection mark on another row",
        PHONE_LIMIT,
        |rows| mark_row(rows) != Some(marked),
    );
    press(&mut session.keys, b"\x1b[A");
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the selection mark back on the first row",
        PHONE_LIMIT,
        |rows| mark_row(rows) == Some(marked),
    );

    // The two paging keys page the same list. The status bar draws no failure while nothing has
    // failed, so a page that raised one is caught by the mark it would draw there.
    press(&mut session.keys, b"\x1b[5~");
    press(&mut session.keys, b"\x1b[6~");
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the paged list with no failure in the status row",
        PHONE_LIMIT,
        |rows| {
            mark_row(rows) != Some(marked)
                && row_holds(rows, TITLE_ROW, "need you")
                && !row_holds(rows, BAR_ROW, "\u{2717}")
        },
    );
    press(&mut session.keys, b"\x1b[5~");
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the list back on its first row",
        PHONE_LIMIT,
        |rows| {
            mark_row(rows) == Some(marked)
                && row_holds(rows, TITLE_ROW, "need you")
                && !row_holds(rows, BAR_ROW, "\u{2717}")
        },
    );

    // Enter on the inbox opens the answer panel, whose first line puts two spaces between the ask and
    // the facts that date it, and Esc closes it again. The two spaces are what tells the panel from
    // the group heading the list draws with the same word.
    press(&mut session.keys, b"]");
    wait_top_tab(&output, "Inbox");
    press(&mut session.keys, b"\r");
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the answer panel",
        PHONE_LIMIT,
        panel_open,
    );
    press(&mut session.keys, b"\x1b");
    // A lone Esc is one byte, so the pause keeps it out of the read that carries the next key, where
    // the parser would read the pair as Alt with that key.
    std::thread::sleep(Duration::from_millis(250));
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the inbox list with the panel closed",
        PHONE_LIMIT,
        |rows| !panel_open(rows),
    );

    // Enter on Chat opens the composer, which the pane words with `Message hello` once a line is being
    // written. The typed line, its last character removed and the draft the clear key empties all
    // land on the composer row, where the phone shows them.
    press(&mut session.keys, b"\x1b4");
    wait_top_tab(&output, "Chat");
    press(&mut session.keys, b"\r");
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the composer taking a line",
        PHONE_LIMIT,
        |rows| holds(rows, "Message hello"),
    );
    press(&mut session.keys, b"hi");
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the typed draft",
        PHONE_LIMIT,
        |rows| holds(rows, "❯ hi"),
    );
    press(&mut session.keys, b"\x7f");
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the draft with its last character removed",
        PHONE_LIMIT,
        |rows| holds(rows, "❯ h") && !holds(rows, "❯ hi"),
    );
    press(&mut session.keys, b"\x15");
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the draft cleared",
        PHONE_LIMIT,
        |rows| holds(rows, "Message hello") && !holds(rows, "❯ h"),
    );
    // A bracketed paste arrives as one event, so its five letters land in the draft together.
    press(&mut session.keys, b"\x1b[200~hello\x1b[201~");
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the pasted draft",
        PHONE_LIMIT,
        |rows| holds(rows, "❯ hello"),
    );
    press(&mut session.keys, b"\x1b");
    std::thread::sleep(Duration::from_millis(250));
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the composer at rest with the draft kept",
        PHONE_LIMIT,
        |rows| holds(rows, "Enter to type") && !holds(rows, "❯ hello"),
    );

    // The redraw asks the terminal to clear and then draws the frame whole, so the bytes past that
    // clear have to hold a band of the frame on their own. It is pressed on Activity, the tab this
    // session started on, where the status row carries the notice the check reads back.
    press(&mut session.keys, b"\x1b1");
    wait_top_tab(&output, "Activity");
    let before = written(&output);
    press(&mut session.keys, &[0x0c]);
    let tail = wait_bytes(&output, before, CLEAR, PHONE_LIMIT);
    let cleared = before + find(&tail, CLEAR).expect("the tail holds the clear") + CLEAR.len();
    wait_screen_from(
        &output,
        cleared,
        PHONE_COLS,
        PHONE_ROWS,
        "the top bar the redraw draws again",
        PHONE_LIMIT,
        |rows| row_holds(rows, TOP_ROW, "Activity"),
    );
    wait_screen_from(
        &output,
        cleared,
        PHONE_COLS,
        PHONE_ROWS,
        "the status bar the redraw draws again",
        PHONE_LIMIT,
        |rows| row_holds(rows, BAR_ROW, "exit"),
    );

    // The first Ctrl+C draws the exit hint and the second one leaves. The chat draft is kept when the
    // composer closed, so the hint names the draft the second press would drop.
    press(&mut session.keys, &[0x03]);
    wait_screen_from(
        &output,
        0,
        PHONE_COLS,
        PHONE_ROWS,
        "the exit hint",
        PHONE_LIMIT,
        |rows| holds(rows, "Ctrl+C again drops draft"),
    );
    press(&mut session.keys, &[0x03]);
    let started = Instant::now();
    let status = loop {
        match session.running.child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(error) => panic!("waiting for the screen failed: {error}"),
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the screen did not exit after the second Ctrl+C"
        );
        std::thread::sleep(POLL);
    };
    assert_eq!(status.code(), Some(0), "the screen exits cleanly");

    let _ = session.reader.join();
    drop(session.keys);
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A screen whose stdout is a pipe draws in mono, so a frame written to a file or a pager holds
/// no colour, while the same screen on a terminal does colour its frame.
#[test]
fn tx_23_a_screen_whose_stdout_is_a_pipe_writes_no_colour() {
    let piped_dir =
        std::env::temp_dir().join(format!("bots-tui-pty-tx23-piped-{}", std::process::id()));
    if piped_dir.exists() {
        std::fs::remove_dir_all(&piped_dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&piped_dir).expect("the temp folder is created");

    let piped = piped_screen_bytes(&piped_dir, true);
    assert!(
        !piped.is_empty(),
        "the piped screen wrote nothing, so an empty run proves nothing"
    );
    assert!(colour_sgr(&piped).is_empty(), "{:?}", colour_sgr(&piped));
    std::fs::remove_dir_all(&piped_dir).expect("the piped temp folder is removed");

    let tty_dir =
        std::env::temp_dir().join(format!("bots-tui-pty-tx23-tty-{}", std::process::id()));
    if tty_dir.exists() {
        std::fs::remove_dir_all(&tty_dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&tty_dir).expect("the temp folder is created");

    let tty = piped_screen_bytes(&tty_dir, false);
    // The same scan has to see colour on a terminal, or an empty result above would prove nothing.
    assert!(!colour_sgr(&tty).is_empty(), "{:?}", colour_sgr(&tty));
    std::fs::remove_dir_all(&tty_dir).expect("the tty temp folder is removed");
}

/// The screen asks for disambiguated keys on entry and gives them back on exit, and the sequences a
/// terminal sends for Shift+Enter, once granted the flags, and for Alt+Enter each add a line feed
/// to the draft and send nothing.
#[test]
fn tx_11_shift_enter_adds_a_line_feed_and_exit_pops_the_flags() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-shift-enter-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");
    let log = dir.join("argv.log");

    let mut session = start_screen(&dir);

    // The same path to the Chat draft as the Ctrl+J case: Alt+4, two Downs to hello, Enter keeps
    // it and Enter starts typing.
    wait_screen(&session.output, "need you", Duration::from_secs(15));
    press(&mut session.keys, b"\x1b4");
    open_the_picker(&session.output, &mut session.keys, COLS, ROWS);
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Enter to type", Duration::from_secs(10));
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Message hello", Duration::from_secs(10));

    // A terminal that grants the flags sends Shift+Enter as CSI 13;2u. Read as a plain Enter it
    // would send "a" and clear the draft, so the two rows would never be drawn.
    press(&mut session.keys, b"a");
    press(&mut session.keys, b"\x1b[13;2u");
    press(&mut session.keys, b"b");
    wait_draft_rows(&session.output, "a", "b", Duration::from_secs(10));

    // Every terminal sends Alt+Enter as ESC and a carriage return, the new-line key that needs no
    // flags. Ctrl+U clears the draft first, so the two rows can only come from this key.
    press(&mut session.keys, b"\x15");
    press(&mut session.keys, b"x");
    press(&mut session.keys, b"\x1b\r");
    press(&mut session.keys, b"y");
    wait_draft_rows(&session.output, "x", "y", Duration::from_secs(10));

    let logged = std::fs::read_to_string(&log).unwrap_or_default();
    let sent: Vec<&str> = logged
        .lines()
        .filter(|line| line.contains("chat --message"))
        .collect();
    assert!(
        sent.is_empty(),
        "Shift+Enter or Alt+Enter sent a message instead of typing a line feed: {sent:?}"
    );

    // The first press draws the exit hint, and the second one leaves.
    press(&mut session.keys, b"\x04");
    std::thread::sleep(Duration::from_millis(200));
    press(&mut session.keys, b"\x04");
    let started = Instant::now();
    while !session.reader.is_finished() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the screen did not exit after Ctrl+D"
        );
        std::thread::sleep(POLL);
    }
    let _ = session.reader.join();
    let bytes = session
        .output
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();

    // The push asks for the disambiguate flag alone, and the pop after it gives the stack back.
    let pushed = find(&bytes, b"\x1b[>1u").unwrap_or_else(|| {
        panic!(
            "the screen never pushed the flags. Captured bytes:\n{}",
            String::from_utf8_lossy(&bytes)
        )
    });
    let popped = bytes
        .windows(5)
        .rposition(|window| window == b"\x1b[<1u")
        .unwrap_or_else(|| {
            panic!(
                "the screen never popped the flags. Captured bytes:\n{}",
                String::from_utf8_lossy(&bytes)
            )
        });
    assert!(
        pushed < popped,
        "the flags are popped after they are pushed"
    );
    assert_eq!(count(&bytes, b"\x1b[>1u"), count(&bytes, b"\x1b[<1u"));

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A terminal that reports its colour scheme under mode 2031 gets the mode turned on at start and
/// off at exit. A light report written together with keys, and a dark report split across two
/// writes, each redraw the frame, and every key typed around them lands in the draft as typed,
/// with no byte of a report typed into it.
#[test]
fn scheme_reports_retheme_the_frame_and_lose_no_key() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-scheme-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut session = start_screen_env(&dir, COLS, ROWS, &[], &query_envs(), write_shim);
    wait_screen(&session.output, "need you", Duration::from_secs(15));
    press(&mut session.keys, b"\x1b4");
    open_the_picker(&session.output, &mut session.keys, COLS, ROWS);
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Enter to type", Duration::from_secs(10));
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Message hello", Duration::from_secs(10));
    let dark_colours = colour_sgr(&after(&session.output, 0));

    let light_from = written(&session.output);
    press(&mut session.keys, b"\x1b[?997;2nab");
    wait_screen(&session.output, "\u{276f} ab", Duration::from_secs(10));
    press(&mut session.keys, b"\x1b[?99");
    std::thread::sleep(Duration::from_millis(30));
    press(&mut session.keys, b"7;1n");
    press(&mut session.keys, b"cd");
    let rows = wait_screen(&session.output, "\u{276f} abcd", Duration::from_secs(10));
    assert!(
        !rows
            .iter()
            .any(|row| row.contains("997") || row.contains("[?")),
        "a report was typed into the screen:\n{}",
        rows.join("\n")
    );
    let light_colours = colour_sgr(&after(&session.output, light_from));
    assert!(
        light_colours
            .iter()
            .any(|colour| !dark_colours.contains(colour)),
        "the light report drew no colour the dark frame had not drawn"
    );

    let bytes = quit_and_read(session);
    let on = find(&bytes, b"\x1b[?2031h").unwrap_or_else(|| {
        panic!(
            "the screen never turned scheme reports on. Captured bytes:\n{}",
            String::from_utf8_lossy(&bytes)
        )
    });
    let off = bytes
        .windows(8)
        .rposition(|window| window == b"\x1b[?2031l")
        .expect("the screen turned scheme reports off at exit");
    assert!(
        on < off,
        "the reports are turned off after they are turned on"
    );
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// The path of the terminal a running process has as its controlling terminal, read with `ps`.
fn controlling_tty(pid: u32) -> String {
    let out = Command::new("ps")
        .args(["-o", "tty=", "-p", &pid.to_string()])
        .output()
        .expect("ps runs");
    let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert!(!name.is_empty(), "ps named no terminal for {pid}");
    format!("/dev/{name}")
}

/// The path a running process's descriptor 0 names, read with `lsof`.
fn stdin_path(pid: u32) -> String {
    let out = Command::new("lsof")
        .args(["-a", "-p", &pid.to_string(), "-d", "0", "-Fn"])
        .output()
        .expect("lsof runs");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|line| line.strip_prefix('n'))
        .unwrap_or_default()
        .to_string()
}

/// Moves a following screen to the Chat composer on the `hello` bot and waits for it.
fn open_hello_composer(session: &mut Screen) {
    wait_screen(&session.output, "need you", Duration::from_secs(15));
    press(&mut session.keys, b"\x1b4");
    open_the_picker(&session.output, &mut session.keys, COLS, ROWS);
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Enter to type", Duration::from_secs(10));
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Message hello", Duration::from_secs(10));
}

/// A fresh temp folder for one case.
fn case_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-{name}-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");
    dir
}

/// The screen reads its keys through a pseudo-terminal in front of crossterm: its descriptor 0 is a
/// terminal other than the one it runs on, which stays its controlling terminal, whether or not it
/// follows the terminal's theme.
#[test]
fn interposer_puts_a_pseudo_terminal_on_stdin() {
    let dir = case_dir("interposer-stdin");
    let session = start_screen_env(&dir, COLS, ROWS, &[], &query_envs(), write_shim);
    wait_screen(&session.output, "need you", Duration::from_secs(15));
    let pid = session.running.child.id();
    let real = controlling_tty(pid);
    let stdin = stdin_path(pid);
    assert!(
        stdin.starts_with("/dev/tty") || stdin.starts_with("/dev/pts/"),
        "descriptor 0 is no terminal: {stdin:?}"
    );
    assert_ne!(
        stdin, real,
        "descriptor 0 is still the real terminal, so no interposer stands in front of crossterm"
    );
    drop(quit_and_read(session));

    let plain = start_screen_env(&dir, COLS, ROWS, &[], &[], write_shim);
    wait_screen(&plain.output, "need you", Duration::from_secs(15));
    let pid = plain.running.child.id();
    let stdin = stdin_path(pid);
    assert!(
        !stdin.is_empty() && stdin != controlling_tty(pid),
        "a screen that does not follow reads the real terminal directly: {stdin:?}"
    );
    drop(quit_and_read(plain));
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A report whose escape byte arrives alone, a few milliseconds before its rest, is still one
/// report: the frame re-themes and nothing of it is typed, and a lone Esc pressed on its own still
/// leaves the composer.
#[test]
fn interposer_holds_a_report_cut_after_its_escape() {
    let dir = case_dir("interposer-split");
    let mut session = start_screen_env(&dir, COLS, ROWS, &[], &query_envs(), write_shim);
    open_hello_composer(&mut session);
    let dark_colours = colour_sgr(&after(&session.output, 0));
    let from = written(&session.output);
    press(&mut session.keys, b"\x1b");
    std::thread::sleep(Duration::from_millis(3));
    press(&mut session.keys, b"[?997;2nxy");
    let rows = wait_screen(&session.output, "\u{276f} xy", Duration::from_secs(10));
    assert!(
        !rows
            .iter()
            .any(|row| row.contains("997") || row.contains("[?")),
        "a report was typed into the screen:\n{}",
        rows.join("\n")
    );
    let light_colours = colour_sgr(&after(&session.output, from));
    assert!(
        light_colours
            .iter()
            .any(|colour| !dark_colours.contains(colour)),
        "the light report drew no colour the dark frame had not drawn"
    );
    press(&mut session.keys, b"\x1b");
    wait_screen(&session.output, "Enter to type", Duration::from_secs(10));
    drop(quit_and_read(session));
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A report cut after `ESC [ ? 9 9` whose rest comes a tenth of a second later, as a slow link or a
/// terminal multiplexer can deliver it, is still one report: the frame re-themes and the keys after
/// it land as typed.
#[test]
fn interposer_holds_a_report_split_for_a_tenth_of_a_second() {
    let dir = case_dir("interposer-slow-split");
    let mut session = start_screen_env(&dir, COLS, ROWS, &[], &query_envs(), write_shim);
    open_hello_composer(&mut session);
    let dark_colours = colour_sgr(&after(&session.output, 0));
    let from = written(&session.output);
    press(&mut session.keys, b"\x1b[?99");
    std::thread::sleep(Duration::from_millis(100));
    press(&mut session.keys, b"7;2njk");
    let rows = wait_screen(&session.output, "\u{276f} jk", Duration::from_secs(10));
    assert!(
        !rows
            .iter()
            .any(|row| row.contains("997") || row.contains("[?")),
        "a report was typed into the screen:\n{}",
        rows.join("\n")
    );
    let light_colours = colour_sgr(&after(&session.output, from));
    assert!(
        light_colours
            .iter()
            .any(|colour| !dark_colours.contains(colour)),
        "the light report drew no colour the dark frame had not drawn"
    );
    drop(quit_and_read(session));
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A screen that does not follow the theme never turns the reports on, but a report that reaches it
/// anyway costs no key: the keys after it land as typed and the screen still quits on `Ctrl+D`.
#[test]
fn a_report_to_a_screen_that_does_not_follow_loses_no_key() {
    let dir = case_dir("interposer-unasked");
    let mut session = start_screen_env(&dir, COLS, ROWS, &[], &[], write_shim);
    open_hello_composer(&mut session);
    press(&mut session.keys, b"\x1b[?997;2nab");
    let rows = wait_screen(&session.output, "\u{276f} ab", Duration::from_secs(10));
    assert!(
        !rows.iter().any(|row| row.contains("997")),
        "a report was typed into the screen:\n{}",
        rows.join("\n")
    );
    drop(quit_and_read(session));
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A bracketed paste whose text holds escape sequences, a report among them, reaches the screen as
/// one paste: the frame keeps its colours, the paste's plain text lands in the draft and the key
/// typed after it lands too.
#[test]
fn interposer_passes_a_paste_with_escapes_whole() {
    let dir = case_dir("interposer-paste");
    let mut session = start_screen_env(&dir, COLS, ROWS, &[], &query_envs(), write_shim);
    open_hello_composer(&mut session);
    let from = written(&session.output);
    press(
        &mut session.keys,
        b"\x1b[200~one\x1b[?997;2ntwo\x1b[Bthree\x1b[201~z",
    );
    let rows = wait_screen(&session.output, "three", Duration::from_secs(10));
    let draft = rows
        .iter()
        .find(|row| row.contains("three"))
        .cloned()
        .unwrap_or_default();
    assert!(
        draft.contains("one") && draft.contains("two") && draft.contains("z"),
        "the paste or the key after it did not land whole: {draft:?}"
    );
    let colours = colour_sgr(&after(&session.output, from));
    let dark_colours = colour_sgr(&after(&session.output, 0)[..from]);
    assert!(
        colours.iter().all(|colour| dark_colours.contains(colour)),
        "a report inside a paste re-themed the frame"
    );
    drop(quit_and_read(session));
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// `Ctrl+G` on a following screen hands the real terminal to the editor as its stdin: the editor
/// reads every byte typed while it runs from descriptor 0, holds no descriptor of any other
/// terminal, and once it is gone the screen takes keys again with none lost.
#[test]
fn interposer_hands_the_real_terminal_to_the_editor() {
    let dir = case_dir("interposer-editor");
    let tmp = dir.join("tmp");
    std::fs::create_dir_all(&tmp).expect("the temp folder is created");
    let ttys = dir.join("ttys.txt");
    let stdin = dir.join("stdin.txt");
    let editor = dir.join("edit.sh");
    std::fs::write(
        &editor,
        format!(
            "#!/bin/sh\ntty > '{}'\nfor n in $(ls /dev/fd); do if [ -t \"$n\" ]; then eval \"tty <&$n\" >> '{}'; fi; done\nprintf 'editor-reads\\n'\nIFS= read -r line\nprintf '\\n%s\\n' \"$line\" >> \"$1\"\n",
            stdin.display(),
            ttys.display()
        ),
    )
    .expect("the editor script is written");
    let status = Command::new("chmod")
        .arg("755")
        .arg(&editor)
        .status()
        .expect("chmod runs");
    assert!(status.success());
    let editor_path = editor.to_string_lossy().into_owned();
    let tmp_path = tmp.to_string_lossy().into_owned();
    let mut envs = query_envs().to_vec();
    envs.extend([
        ("TMPDIR", tmp_path.as_str()),
        ("EDITOR", editor_path.as_str()),
        ("VISUAL", ""),
    ]);
    let mut session = start_screen_env(&dir, COLS, ROWS, &[], &envs, write_shim);
    open_hello_composer(&mut session);
    let real = controlling_tty(session.running.child.id());
    let interposed = stdin_path(session.running.child.id());
    assert_ne!(
        interposed, real,
        "the screen reads the real terminal directly"
    );
    press(&mut session.keys, b"draft");
    wait_screen(&session.output, "\u{276f} draft", Duration::from_secs(10));
    std::thread::sleep(Duration::from_millis(300));

    let before = written(&session.output);
    press(&mut session.keys, b"\x07");
    wait_bytes(
        &session.output,
        before,
        b"editor-reads",
        Duration::from_secs(15),
    );
    press(&mut session.keys, b"typed in the editor\r");
    wait_draft_rows(
        &session.output,
        "draft",
        "typed in the editor",
        Duration::from_secs(15),
    );
    // The editor reads the real terminal on its stdin. The suite opens its own pseudo-terminals
    // without close-on-exec, so a screen and its editor may inherit the ends of cases running
    // beside this one, but never the interposer's own slave.
    let read_from = std::fs::read_to_string(&stdin).expect("the editor named its stdin");
    assert_eq!(
        read_from.trim(),
        real,
        "the editor's stdin is not the real terminal"
    );
    let listed = std::fs::read_to_string(&ttys).expect("the editor listed its terminals");
    assert!(
        !listed.lines().any(|line| line.trim() == interposed),
        "the editor holds the interposer's pseudo-terminal {interposed}: {listed}"
    );
    press(&mut session.keys, b"xyz");
    wait_screen(&session.output, "xyz", Duration::from_secs(10));
    drop(quit_and_read(session));
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A resize of the real terminal reaches a following screen as a resize to the new size: the frame
/// is drawn again at 100 by 30, with its status bar on the new last row.
#[test]
fn interposer_passes_a_resize_at_the_new_size() {
    let dir = case_dir("interposer-resize");
    let mut session = start_screen_env(&dir, COLS, ROWS, &[], &query_envs(), write_shim);
    let rows = wait_screen(&session.output, "need you", Duration::from_secs(15));
    let bar = rows[ROWS - 1].trim().to_string();
    assert!(!bar.is_empty(), "the 80 by 24 frame drew no status bar");
    let word = bar
        .split_whitespace()
        .next()
        .expect("the bar holds a word")
        .to_string();
    let from = written(&session.output);
    use std::os::fd::AsRawFd as _;
    set_size_to(session.keys.as_raw_fd(), 100, 30);
    wait_screen_from(
        &session.output,
        from,
        100,
        30,
        "the status bar on row 30 after the resize",
        Duration::from_secs(10),
        |drawn| drawn[29].contains(&word),
    );
    press(&mut session.keys, b"\x1b4");
    drop(quit_and_read(session));
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A terminal without bracketed paste sends a paste as a run of keys in one write. The loop takes
/// the run as one paste, so its carriage return adds a line to the draft and sends nothing.
#[test]
fn tx_10_a_pasted_run_with_a_return_lands_in_the_draft_and_sends_nothing() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-burst-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");
    let log = dir.join("argv.log");

    let mut session = start_screen(&dir);

    // The same path to the Chat draft as the Shift+Enter case.
    wait_screen(&session.output, "need you", Duration::from_secs(15));
    press(&mut session.keys, b"\x1b4");
    open_the_picker(&session.output, &mut session.keys, COLS, ROWS);
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Enter to type", Duration::from_secs(10));
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Message hello", Duration::from_secs(10));

    // Read key by key, the return would send "ab" and leave "cd" alone in the draft.
    press(&mut session.keys, b"ab\rcd");
    wait_draft_rows(&session.output, "ab", "cd", Duration::from_secs(10));

    let logged = std::fs::read_to_string(&log).unwrap_or_default();
    let sent: Vec<&str> = logged
        .lines()
        .filter(|line| line.contains("chat --message"))
        .collect();
    assert!(
        sent.is_empty(),
        "the pasted return sent a message: {sent:?}"
    );

    drop(quit_and_read(session));
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Leaves the screen with two Ctrl+D presses and returns every byte it wrote.
fn quit_and_read(mut session: Screen) -> Vec<u8> {
    press(&mut session.keys, b"\x04");
    std::thread::sleep(Duration::from_millis(200));
    press(&mut session.keys, b"\x04");
    let started = Instant::now();
    while !session.reader.is_finished() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the screen did not exit after Ctrl+D"
        );
        std::thread::sleep(POLL);
    }
    let _ = session.reader.join();
    let bytes = session
        .output
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    bytes
}

/// With --mouse the screen turns capture on, a wheel step moves the selection one row and the exit
/// turns capture off. Without the flag the screen never turns capture on.
#[test]
fn tx_26_mouse_capture_by_default_off_under_no_mouse_and_the_wheel_moves_a_row() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-mouse-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let session = start_screen_with(&dir, COLS, ROWS, &[]);
    wait_screen(&session.output, "need you", Duration::from_secs(15));
    let started = Instant::now();
    let first = loop {
        let bytes = session
            .output
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        let rows = screen(&bytes);
        if let Some(row) = mark_row(&rows) {
            break row;
        }
        assert!(
            started.elapsed() < Duration::from_secs(15),
            "no selected row: {rows:#?}"
        );
        std::thread::sleep(POLL);
    };
    // SGR wheel-down at column 20, row 8, the report a capturing terminal sends.
    let mut session = session;
    press(&mut session.keys, b"\x1b[<65;20;8M");
    let started = Instant::now();
    let moved = loop {
        let bytes = session
            .output
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        let rows = screen(&bytes);
        if mark_row(&rows).is_some_and(|row| row != first) {
            break rows;
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the wheel moved no row: {rows:#?}"
        );
        std::thread::sleep(POLL);
    };
    assert!(
        mark_row(&moved).is_some_and(|row| row > first),
        "the wheel did not move the selection down: {moved:#?}"
    );
    let bytes = quit_and_read(session);
    let on = find(&bytes, b"\x1b[?1000h").unwrap_or_else(|| {
        panic!(
            "the default start never turned capture on:\n{}",
            String::from_utf8_lossy(&bytes)
        )
    });
    let off = bytes
        .windows(8)
        .rposition(|window| window == b"\x1b[?1000l")
        .unwrap_or_else(|| panic!("the exit never turned capture off"));
    assert!(on < off, "capture went off before it went on");

    let plain_dir = dir.join("plain");
    std::fs::create_dir_all(&plain_dir).expect("the second temp folder is created");
    let plain = start_screen_with(&plain_dir, COLS, ROWS, &["--no-mouse"]);
    wait_screen(&plain.output, "need you", Duration::from_secs(15));
    let bytes = quit_and_read(plain);
    assert_eq!(
        count(&bytes, b"\x1b[?1000h"),
        0,
        "the screen captured the mouse under --no-mouse"
    );

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// The conversation `print` writes for the transcript fixture: each operator turn after `> `, each
/// reply as it was written, one blank line between two turns.
const PRINTED: &str = "> what changed on main since yesterday?\n\n\
Three merges: the lint fix, the changelog and the CI cache bump.\n\n\
> @digest summarize the open review threads\n\n\
Two threads wait on you: the release notes and the cache key.\n";

/// The keys that choose `print` from the menu on the Chat tab the screen opens on: wait for the
/// transcript, leave the composer, open the menu, type the command and run it.
const PRINT_STEPS: &[(&[u8], &str)] = &[
    (b"", "the cache key."),
    (b"\x1b", "Enter to type"),
    (b"\x10", "Commands"),
    // One key per step, because a run of keys inside the paste window reads as a paste.
    (b"p", "/p "),
    (b"r", "/pr "),
    (b"i", "/pri "),
    (b"n", "/prin "),
    (b"t", "/print "),
    (b"\r", "prints on exit"),
];

/// What the screen wrote after it left the alternate screen for the last time, with the line feed
/// the terminal turns into a carriage return and a line feed read back as a line feed.
fn after_the_screen(bytes: &[u8]) -> String {
    let left = bytes
        .windows(8)
        .rposition(|window| window == b"\x1b[?1049l")
        .unwrap_or_else(|| panic!("the screen never left the alternate screen"));
    String::from_utf8_lossy(&bytes[left + 8..]).replace("\r\n", "\n")
}

/// `print` from the menu, then two Ctrl+D presses, leave the conversation in the shell's
/// scrollback as plain text, on a terminal and on a piped stdout alike, after every mode the
/// screen set is off.
#[test]
fn tx_25_print_writes_the_conversation_to_the_scrollback_on_exit() {
    for stdout_on_pipe in [false, true] {
        let dir = std::env::temp_dir().join(format!(
            "bots-tui-pty-tx25-{stdout_on_pipe}-{}",
            std::process::id()
        ));
        if dir.exists() {
            std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
        }
        std::fs::create_dir_all(&dir).expect("the temp folder is created");

        let bytes = piped_screen_steps(&dir, stdout_on_pipe, PRINT_STEPS);
        let tail = after_the_screen(&bytes);
        let at = tail.find(PRINTED).unwrap_or_else(|| {
            panic!("pipe {stdout_on_pipe}: the shell output holds no conversation:\n{tail:?}")
        });
        assert!(
            !tail[at..].contains('\x1b'),
            "pipe {stdout_on_pipe}: the printed conversation is not plain text: {tail:?}"
        );
        std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
    }
}

/// The file whose presence lets the holding shim finish the chat send it holds open.
const RELEASE_MARKER: &str = "release-the-send";

/// Writes a shim that hands every call to the fake bots CLI, as `write_shim` does, and holds every
/// chat send open until a marker file stands beside the log. Each chat send writes a start line to
/// `starts.log` before it waits, so a test counts the sends the screen started.
fn write_holding_shim(path: &Path, log: &Path) {
    let fixture = serde_json::to_string(FIXTURE).expect("the fixture path quotes");
    let marker = log.with_file_name(RELEASE_MARKER);
    let marker =
        serde_json::to_string(marker.to_string_lossy().as_ref()).expect("the marker path quotes");
    let starts = log.with_file_name("starts.log");
    let starts =
        serde_json::to_string(starts.to_string_lossy().as_ref()).expect("the starts path quotes");
    let log = serde_json::to_string(log.to_string_lossy().as_ref()).expect("the log path quotes");
    let text = format!(
        "const {{ spawnSync }} = require('node:child_process');\n\
         const fs = require('node:fs');\n\
         const args = process.argv.slice(2);\n\
         if (args.includes('--message')) {{\n\
           fs.appendFileSync({starts}, 'start\\n');\n\
           const nap = new Int32Array(new SharedArrayBuffer(4));\n\
           const until = Date.now() + 30000;\n\
           while (!fs.existsSync({marker}) && Date.now() < until) Atomics.wait(nap, 0, 0, 50);\n\
         }}\n\
         const result = spawnSync('bash', [{fixture}, '--fixture-log', {log}, \
         '--fixture-scenario', 'ok', ...args], {{ stdio: 'inherit' }});\n\
         process.exit(result.status === null ? 1 : result.status);\n"
    );
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("the shim folder is created");
    }
    std::fs::write(path, text).expect("the shim is written");
}

/// With the fake CLI holding a send open, `Enter` on a second draft draws it as the queued line
/// and starts no second send, and the fake CLI reads the queued line on stdin only after the
/// first send exits.
#[test]
fn tx_06_a_line_queued_during_a_held_send_goes_out_after_it() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-queue-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");
    let log = dir.join("argv.log");
    let starts = dir.join("starts.log");

    let mut session = start_screen_env(&dir, COLS, ROWS, &[], &[], write_holding_shim);
    wait_screen(&session.output, "need you", Duration::from_secs(15));
    press(&mut session.keys, b"\x1b4");
    open_the_picker(&session.output, &mut session.keys, COLS, ROWS);
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Enter to type", Duration::from_secs(10));
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Message hello", Duration::from_secs(10));

    // Each run of keys waits for its frame, so the paste detector reads them as typed keys.
    press(&mut session.keys, b"first");
    wait_screen(&session.output, "first", Duration::from_secs(10));
    std::thread::sleep(Duration::from_millis(300));
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Enter queue", Duration::from_secs(10));
    press(&mut session.keys, b"second");
    wait_screen(&session.output, "second", Duration::from_secs(10));
    std::thread::sleep(Duration::from_millis(300));
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "queued", Duration::from_secs(10));

    let started = std::fs::read_to_string(&starts).unwrap_or_default();
    assert_eq!(
        started.lines().count(),
        1,
        "the queued line started no send"
    );
    let logged = std::fs::read_to_string(&log).unwrap_or_default();
    assert!(
        !logged.contains("fixture-chat-stdin second"),
        "the queued line went out early:\n{logged}"
    );

    std::fs::write(dir.join(RELEASE_MARKER), "").expect("the marker is written");
    let begun = Instant::now();
    let logged = loop {
        let logged = std::fs::read_to_string(&log).unwrap_or_default();
        if logged.contains("fixture-chat-stdin second") {
            break logged;
        }
        assert!(
            begun.elapsed() < Duration::from_secs(20),
            "the queued line never went out:\n{logged}"
        );
        std::thread::sleep(POLL);
    };
    let first = logged
        .find("fixture-chat-stdin first")
        .expect("the first line went out");
    let second = logged
        .find("fixture-chat-stdin second")
        .expect("the queued line went out");
    assert!(
        first < second,
        "the queued line goes out after the first:\n{logged}"
    );

    drop(quit_and_read(session));
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// The draft files a screen's temporary folder holds.
fn drafts_in(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
                .filter(|name| name.starts_with("bots-ui-draft-"))
                .collect()
        })
        .unwrap_or_default()
}

/// `Ctrl+G` hands the terminal to `EDITOR` on an owner-only draft file and brings the edited file
/// back as the draft, with the file gone. The screen leaves its modes before the editor starts and
/// stops reading keys, so a line typed on the terminal reaches the editor. An editor that exits 1
/// leaves the draft as it was, the status row says so and no file is left. Each return puts
/// bracketed paste and mouse capture back on, and a start removes the draft a dead screen left.
#[test]
fn tx_15_ctrl_g_edits_the_draft_in_editor_and_leaves_no_file() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-editor-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    let tmp = dir.join("tmp");
    std::fs::create_dir_all(&tmp).expect("the temp folder is created");
    let mut child = Command::new("true").spawn().expect("true starts");
    let dead = child.id();
    child.wait().expect("true exits");
    let stale = tmp.join(format!("bots-ui-draft-{dead}-0.md"));
    std::fs::write(&stale, "left by a crash").expect("the stale draft is planted");

    let mode = dir.join("mode.txt");
    let fail = dir.join("fail");
    let editor = dir.join("edit.sh");
    std::fs::write(
        &editor,
        format!(
            "#!/bin/sh\nls -l \"$1\" > '{}'\nif [ -f '{}' ]; then exit 1; fi\nprintf 'editor-reads\\n'\nsleep 1\nread line < /dev/tty\nprintf '\\n%s\\n' \"$line\" >> \"$1\"\n",
            mode.display(),
            fail.display()
        ),
    )
    .expect("the editor script is written");
    let status = Command::new("chmod")
        .arg("755")
        .arg(&editor)
        .status()
        .expect("chmod runs");
    assert!(status.success());

    let editor_path = editor.to_string_lossy().into_owned();
    let tmp_path = tmp.to_string_lossy().into_owned();
    let envs = [
        ("TMPDIR", tmp_path.as_str()),
        ("EDITOR", editor_path.as_str()),
        ("VISUAL", ""),
    ];
    let mut session = start_screen_env(&dir, COLS, ROWS, &[], &envs, write_shim);
    assert!(!stale.exists(), "the start left the dead screen's draft");

    wait_screen(&session.output, "need you", Duration::from_secs(15));
    press(&mut session.keys, b"\x1b4");
    open_the_picker(&session.output, &mut session.keys, COLS, ROWS);
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Enter to type", Duration::from_secs(10));
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Message hello", Duration::from_secs(10));
    press(&mut session.keys, b"hello draft");
    wait_screen(&session.output, "hello draft", Duration::from_secs(10));
    std::thread::sleep(Duration::from_millis(300));

    let before = written(&session.output);
    press(&mut session.keys, b"\x07");
    // The editor waits a second before it reads its line from the terminal, so a screen still
    // reading keys would take the line first, and the modes must be off before the editor writes.
    let handed = wait_bytes(
        &session.output,
        before,
        b"editor-reads",
        Duration::from_secs(15),
    );
    let started = find(&handed, b"editor-reads").expect("the editor wrote its marker");
    for (mode, what) in [
        (&b"\x1b[?1049l"[..], "the alternate screen"),
        (&b"\x1b[?1006l"[..], "mouse capture"),
        (&b"\x1b[?2004l"[..], "bracketed paste"),
    ] {
        assert!(
            find(&handed[..started], mode).is_some(),
            "{what} was still on when the editor started"
        );
    }
    press(&mut session.keys, b"from editor\r");
    wait_draft_rows(
        &session.output,
        "hello draft",
        "from editor",
        Duration::from_secs(15),
    );
    let listing = std::fs::read_to_string(&mode).expect("the editor listed its file");
    assert!(
        listing.starts_with("-rw-------"),
        "the draft file is not owner-only: {listing}"
    );
    assert_eq!(
        drafts_in(&tmp),
        Vec::<String>::new(),
        "a draft file is left"
    );
    let back = after(&session.output, before);
    assert!(
        find(&back, b"\x1b[?2004h").is_some(),
        "bracketed paste is not back on after the editor"
    );
    assert!(
        find(&back, b"\x1b[?1006h").is_some(),
        "mouse capture is not back on after the editor"
    );

    std::fs::write(&fail, "").expect("the fail marker is written");
    std::thread::sleep(Duration::from_millis(300));
    press(&mut session.keys, b"\x07");
    wait_screen(
        &session.output,
        "exited with status 1",
        Duration::from_secs(15),
    );
    assert_eq!(
        drafts_in(&tmp),
        Vec::<String>::new(),
        "a failed edit left its file"
    );

    drop(quit_and_read(session));
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A `Ctrl+C` typed while the editor runs reaches the editor, which the terminal's own line rules
/// interrupt, and never the screen: once the editor is gone the screen stays up with the draft and
/// says why it is unchanged.
#[test]
fn tx_15_a_ctrl_c_in_the_editor_leaves_the_screen_up() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-editor-int-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    let tmp = dir.join("tmp");
    std::fs::create_dir_all(&tmp).expect("the temp folder is created");
    let editor = dir.join("edit.sh");
    std::fs::write(&editor, "#!/bin/sh\nprintf 'editor-sleeps\\n'\nsleep 5\n")
        .expect("the editor script is written");
    let status = Command::new("chmod")
        .arg("755")
        .arg(&editor)
        .status()
        .expect("chmod runs");
    assert!(status.success());

    let editor_path = editor.to_string_lossy().into_owned();
    let tmp_path = tmp.to_string_lossy().into_owned();
    let envs = [
        ("TMPDIR", tmp_path.as_str()),
        ("EDITOR", editor_path.as_str()),
        ("VISUAL", ""),
    ];
    let mut session = start_screen_env(&dir, COLS, ROWS, &[], &envs, write_shim);
    wait_screen(&session.output, "need you", Duration::from_secs(15));
    press(&mut session.keys, b"\x1b4");
    open_the_picker(&session.output, &mut session.keys, COLS, ROWS);
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Enter to type", Duration::from_secs(10));
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Message hello", Duration::from_secs(10));
    press(&mut session.keys, b"kept draft");
    wait_screen(&session.output, "kept draft", Duration::from_secs(10));
    std::thread::sleep(Duration::from_millis(300));

    let before = written(&session.output);
    press(&mut session.keys, b"\x07");
    wait_bytes(
        &session.output,
        before,
        b"editor-sleeps",
        Duration::from_secs(15),
    );
    press(&mut session.keys, b"\x03");
    wait_screen(
        &session.output,
        "exited with a signal",
        Duration::from_secs(15),
    );
    std::thread::sleep(Duration::from_millis(500));
    assert!(
        matches!(session.running.child.try_wait(), Ok(None)),
        "the Ctrl+C typed into the editor quit the screen"
    );
    wait_screen(&session.output, "kept draft", Duration::from_secs(5));

    drop(quit_and_read(session));
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// The screen asks the terminal for its background colour once, before it draws the first frame, and
/// a mono look or the switch that turns the query off leaves the query out whole.
#[test]
fn dl_02_query_is_sent_once_before_the_first_frame() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-bg-query-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let session = start_screen_env(&dir, COLS, ROWS, &[], &query_envs(), write_shim);
    // The Activity heading comes from the inbox read, so waiting for it beside the bar proves the
    // first frame landed whole at this size.
    wait_screen_from(
        &session.output,
        0,
        COLS,
        ROWS,
        "the first frame with its top tab row drawn",
        Duration::from_secs(15),
        |rows| row_holds(rows, TOP_ROW, "Activity") && holds(rows, "Needs you"),
    );
    let asked = quit_and_read(session);

    // The query is written before the terminal is built, so no text the frame draws can come first.
    // The count proves the start does not ask a second time.
    let query = b"\x1b]11;?\x1b\\";
    assert_eq!(
        count(&asked, query),
        1,
        "the background query went out {} times",
        count(&asked, query)
    );
    let query_at = find(&asked, query).expect("the screen asked for its background");
    let frame_at = find(&asked, b"Activity").expect("the first frame drew its top tab row");
    assert!(
        query_at < frame_at,
        "the query came at {query_at}, after the frame's own text at {frame_at}"
    );

    // A mono look draws no colour from the page, so the query would cost a wait for an answer that
    // nothing reads. The start returns only once a frame drew, so this screen reached the choice the
    // query hangs on before it quit.
    let mut mono = query_envs().to_vec();
    mono.push(("NO_COLOR", "1"));
    let mono_screen = start_screen_env(&dir, COLS, ROWS, &[], &mono, write_shim);
    let quiet = quit_and_read(mono_screen);
    assert!(
        find(&quiet, b"\x1b]11;?").is_none(),
        "the mono screen asked for its background. Wrote:\n{}",
        String::from_utf8_lossy(&quiet)
    );

    // The switch that keeps the start from querying is the last word, so it wins over the case's
    // own environment.
    let mut off = query_envs().to_vec();
    off.push(("BOTS_NO_BG_QUERY", "1"));
    let off_screen = start_screen_env(&dir, COLS, ROWS, &[], &off, write_shim);
    let switched_off = quit_and_read(off_screen);
    assert!(
        find(&switched_off, b"\x1b]11;?").is_none(),
        "the start asked for its background with the query switched off. Wrote:\n{}",
        String::from_utf8_lossy(&switched_off)
    );

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A terminal that answers the start-up query inside its window is measured, so the first frame
/// draws the light pairs from the white page it reported.
#[test]
fn dl_02_a_pty_that_answers_gets_the_light_pairs() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-bg-answer-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut session = spawn_screen_env(&dir, COLS, ROWS, &[], &query_envs(), write_shim);

    // The session is spawned before the frame that waits on the query, so the poll can be fast and
    // the write can follow the question at once. The device attributes reply closes the window, the
    // way a real terminal ends the answers it gives a start.
    let asked = Instant::now();
    loop {
        if find(&after(&session.output, 0), b"\x1b]11;?").is_some() {
            break;
        }
        assert!(
            // A loaded machine can take seconds to start the screen, so the wait is the one the
            // slowest start in this file gets.
            asked.elapsed() < PHONE_LIMIT,
            "no background query was seen in time. Wrote:\n{}",
            String::from_utf8_lossy(&after(&session.output, 0))
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    press(
        &mut session.keys,
        b"\x1b]11;rgb:ffff/ffff/ffff\x1b\\\x1b[?62c",
    );

    leave_chat_start(&session.output, &mut session.keys, 80, 24);
    wait_top_tab(&session.output, "Activity");
    let bytes = quit_and_read(session);

    // Crossterm joins the ink and the fill into one sequence, so the active tab's chip is matched
    // without its escape prefix. The chip draws on the first frame, before any read lands, and
    // its pair is the light sheet's own, which the dark sheet never draws.
    assert!(
        find(&bytes, b"38;5;232;48;5;252m").is_some(),
        "the answering terminal drew no light tab chip. Wrote:\n{}",
        String::from_utf8_lossy(&bytes)
    );
    assert!(
        find(&bytes, b"48;5;59m").is_none(),
        "the answering terminal also drew the dark tab chip. Wrote:\n{}",
        String::from_utf8_lossy(&bytes)
    );

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A background reply that misses the start-up read window is the terminal's and not the operator's,
/// so it types nothing: no tab moves, no panel opens and a key pressed after it still reaches the
/// screen.
#[test]
fn dl_02_a_late_reply_is_not_typed() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-bg-late-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    // The screen is started without waiting for a frame, because the reply has to be written right
    // after the query, before the slow first reads.
    let mut session = spawn_screen_env(&dir, COLS, ROWS, &[], &query_envs(), write_shim);
    // The start writes its query before it draws anything, so waiting for it here names the write
    // the reply is timed from.
    wait_bytes(
        &session.output,
        0,
        b"\x1b]11;?\x1b\\",
        Duration::from_secs(15),
    );
    // The start reads answers for 200 ms after it writes the query, so half a second after the
    // query is past that window. The key loop starts when the window ends, so the answer written
    // here still lands in the first moments of the two seconds the loop drops a late answer.
    std::thread::sleep(Duration::from_millis(500));
    press(&mut session.keys, b"\x1b]11;rgb:1e1e/1e1e/1e1e\x1b\\");
    // The screen opens on Chat, so the case leaves it for Activity the way every other case does,
    // and a reply typed as keys would have opened something over the composer this wait needs.
    leave_chat_start(&session.output, &mut session.keys, COLS, ROWS);

    let drawn = wait_screen_from(
        &session.output,
        0,
        COLS,
        ROWS,
        "the first frame with its top tab row drawn",
        Duration::from_secs(15),
        |rows| row_holds(rows, TOP_ROW, "Activity") && holds(rows, "Needs you"),
    );
    assert!(
        !panel_open(&drawn),
        "the late reply opened a panel. Last screen:\n{}",
        drawn.join("\n")
    );
    // The rule under the top bar carries the focused pane's title, which names the tab the screen
    // is on, and no clock reaches that row, so the tab a frame shows is read there where a terminal
    // without colour still draws it.
    let tab = drawn[TOP_ROW + 1].clone();

    // A key pressed after the reply still reaches the screen, so the rule let go of nothing it
    // could not prove was the terminal's.
    press(&mut session.keys, b"\x1b4");
    let chat = wait_screen_from(
        &session.output,
        0,
        COLS,
        ROWS,
        "the Chat composer after Alt+4",
        Duration::from_secs(15),
        |rows| holds(rows, "Enter send"),
    );
    // The composer keeps its draft, so a reply typed as keys before the first frame would still
    // stand in it.
    assert!(
        !holds(&chat, "rgb:"),
        "the late reply was typed into the composer. Last screen:\n{}",
        chat.join("\n")
    );
    assert!(
        chat[TOP_ROW + 1] != tab,
        "Alt+4 did not move the tab underline"
    );

    press(&mut session.keys, b"\x1b1");
    let activity = wait_screen_from(
        &session.output,
        0,
        COLS,
        ROWS,
        "the Activity tab after Alt+1",
        Duration::from_secs(15),
        |rows| rows[TOP_ROW + 1] != chat[TOP_ROW + 1] && holds(rows, "Needs you"),
    );
    // The reply is written before the first frame, so the tab that frame showed is the tab Alt+1
    // selects again, and a reply typed as keys would have switched the tab before that frame drew.
    assert_eq!(
        activity[TOP_ROW + 1],
        tab,
        "the late reply switched the tab before the first frame"
    );

    drop(quit_and_read(session));
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Every frame the screen draws on a terminal sits inside the terminal's synchronized-output
/// bracket, so the terminal shows the frame whole rather than half painted, and no frame opens
/// inside another.
#[test]
fn dl_03_each_frame_sits_in_a_sync_bracket() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-dl03-tty-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut session = start_screen_with(&dir, COLS, ROWS, &[]);
    // The Activity heading comes from the inbox read, so waiting for it beside the bar proves the
    // first frame landed whole at this size.
    wait_screen_from(
        &session.output,
        0,
        COLS,
        ROWS,
        "the first frame with its top tab row drawn",
        Duration::from_secs(15),
        |rows| row_holds(rows, TOP_ROW, "Activity") && holds(rows, "Needs you"),
    );
    // The bracket key steps one tab right and draws a frame of its own, so the run holds a second
    // pair after the pairs the start wrote.
    press(&mut session.keys, b"]");
    wait_top_tab(&session.output, "Inbox");
    let bytes = quit_and_read(session);

    let open: &[u8] = b"\x1b[?2026h";
    let close: &[u8] = b"\x1b[?2026l";
    let opens = count(&bytes, open);
    let closes = count(&bytes, close);
    assert!(
        opens >= 2,
        "the screen bracketed {opens} frames, so a run of one frame proves no pairing"
    );
    assert_eq!(
        opens, closes,
        "the screen opened {opens} brackets and closed {closes}"
    );

    // Walking the two kinds in byte order is what proves no frame opened inside another. A nesting
    // would put two opens in a row, and the terminal would wait for a close that came too late.
    let offsets = |needle: &[u8]| {
        let mut found = Vec::new();
        let mut from = 0usize;
        while let Some(at) = find(&bytes[from..], needle) {
            found.push(from + at);
            from += at + needle.len();
        }
        found
    };
    let mut marks: Vec<(usize, bool)> = offsets(open)
        .into_iter()
        .map(|at| (at, true))
        .chain(offsets(close).into_iter().map(|at| (at, false)))
        .collect();
    marks.sort_unstable();
    assert_eq!(
        marks.len(),
        opens + closes,
        "the walk found {} brackets where the counts found {}",
        marks.len(),
        opens + closes
    );
    assert!(
        marks.first().is_some_and(|(_, is_open)| *is_open),
        "the first bracket closed before it opened: {marks:?}"
    );
    for (index, pair) in marks.windows(2).enumerate() {
        assert!(
            pair[0].1 != pair[1].1,
            "bracket {index} at {} and bracket {} at {} are both {}",
            pair[0].0,
            index + 1,
            pair[1].0,
            if pair[1].1 { "opens" } else { "closes" }
        );
    }

    // The open is written before the frame it holds, so the first label the frame draws comes
    // after the first open.
    let first_open = find(&bytes, open).expect("the terminal wrote a frame");
    let first_label = find(&bytes, b"Activity").expect("the first frame drew its top tab row");
    assert!(
        first_open < first_label,
        "the first open came at {first_open}, after the frame's own text at {first_label}"
    );

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A screen whose stdout is a pipe writes no synchronized-output bracket at all, because the pipe
/// feeds a file or a pager that would keep the escape as text where no terminal reads it.
#[test]
fn dl_03_a_piped_stdout_gets_no_bracket() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-dl03-piped-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let bytes = piped_screen_bytes(&dir, true);
    assert!(
        !bytes.is_empty(),
        "the piped screen wrote nothing, so an empty run proves nothing"
    );
    for bracket in [b"\x1b[?2026h", b"\x1b[?2026l"] {
        assert!(
            find(&bytes, bracket).is_none(),
            "the piped screen wrote a bracket the pipe cannot honour: {bracket:?}"
        );
    }

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// A screen left alone for a minute starts no more bots calls than its refresh budget allows: a
/// quiet poll every ten seconds, after the first at five, each one merged read and the chat's own
/// read. The fixture answers every read the same and no key lands in the minute, so the screen
/// stays at the quiet pace, and a pace back at five seconds fails here as a storm on every tick
/// does. The count comes from the starts the fake CLI logs.
#[test]
fn a_quiet_minute_starts_few_cli_calls() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-quiet-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut session = start_screen(&dir);
    let stop = Arc::new(AtomicBool::new(false));
    let answering = answer_cursor_requests(
        &session.output,
        &session.keys,
        &stop,
        Duration::from_secs(120),
    );
    wait_screen(&session.output, "need you", Duration::from_secs(15));
    let log = dir.join("argv.log");
    let calls = || {
        std::fs::read_to_string(&log)
            .map(|text| text.lines().count())
            .unwrap_or(0)
    };
    let before = calls();
    std::thread::sleep(Duration::from_secs(60));
    let started = calls() - before;
    // One merged read per poll at the quiet ten-second pace, one more for a poll on the minute's
    // first edge and one for the five-second poll the minute may open with, plus the chat's one
    // title list read and two for start-up reads that land after the count began. A pace back at
    // five seconds starts at least thirteen, and a refresh on every quarter-second tick some two
    // hundred.
    let budget = 60 / 10 + 1 + 1 + 1 + 2;
    let logged = std::fs::read_to_string(&log).unwrap_or_default();

    // The screen is quit and the folder removed before the count is judged, so a failure leaves
    // neither behind. The quit is bounded: a screen that ignores Ctrl+D is killed, so the reader
    // sees its end and the count below is still reported instead of the case hanging.
    press(&mut session.keys, b"\x04");
    std::thread::sleep(Duration::from_millis(200));
    press(&mut session.keys, b"\x04");
    let quit = wait_exit(&mut session.running, Duration::from_secs(10));
    if quit.is_none() {
        let _ = session.running.child.kill();
        let _ = session.running.child.wait();
    }
    let _ = session.reader.join();
    stop.store(true, Ordering::SeqCst);
    let _ = answering.join();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(
        started <= budget,
        "a quiet minute started {started} bots calls, over the budget of {budget}:\n{}",
        logged.lines().skip(before).collect::<Vec<_>>().join("\n")
    );
    assert!(quit.is_some(), "the screen did not exit after Ctrl+D");
}
