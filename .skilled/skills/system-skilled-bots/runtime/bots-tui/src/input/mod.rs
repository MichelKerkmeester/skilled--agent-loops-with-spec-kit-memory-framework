// ───────────────────────────────────────────────────────────────────
// MODULE: Terminal Input
// ───────────────────────────────────────────────────────────────────

//! The terminal's input, read by the crate itself rather than by crossterm's event reader.
//!
//! The reader takes the bytes from the descriptor crossterm would read and keeps one kind of
//! sequence for itself: the colour-scheme report a terminal sends under mode 2031 when it switches
//! between light and dark. Every other byte goes to crossterm's own parser, lifted into `parse.rs`,
//! so a key, a paste, a mouse report and a resize reach the screen as crossterm would report them.
//! crossterm 0.29's reader cannot be used for this, because it holds a `CSI ?` sequence ending in
//! `n` until a later `u` or `c` arrives and every key typed in between is lost.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::collections::VecDeque;
use std::io;
use std::os::fd::RawFd;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Once;
use std::time::{Duration, Instant};

use crossterm::event::Event;

mod parse;

use parse::{parse_event, InternalEvent};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The most bytes one read takes, crossterm's own size, so a read that fills it says more bytes
/// are waiting exactly where crossterm's reader would say so.
const TTY_BUFFER_SIZE: usize = 1024;

/// The report a terminal sends under mode 2031 when it switches to a dark scheme.
const DARK_REPORT: &[u8] = b"\x1b[?997;1n";

/// The report a terminal sends under mode 2031 when it switches to a light scheme.
const LIGHT_REPORT: &[u8] = b"\x1b[?997;2n";

/// How long the reader waits for the rest of a sequence after a read that ends on a lone escape
/// byte. A key never writes a lone escape and its rest apart, but a slow link can cut a report
/// there, and the wait is short enough that the Esc key itself still answers at once.
const ESCAPE_GRACE: Duration = Duration::from_millis(15);

/// The write end of the pipe the resize signal handler writes one byte to, or -1 before it exists.
static WAKE_WRITE: AtomicI32 = AtomicI32::new(-1);

/// The read end of the same pipe, which the reader polls beside the terminal.
static WAKE_READ: AtomicI32 = AtomicI32::new(-1);

/// Guards the one-time pipe and handler install.
static WAKE_INSTALL: Once = Once::new();

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// One thing the terminal sent: an event crossterm would report, or a colour-scheme report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    /// A key, a paste, a mouse report, a focus change or a resize, as crossterm reports it.
    Event(Event),
    /// The terminal switched its colour scheme, dark or light.
    Scheme {
        /// The scheme is dark.
        dark: bool,
    },
}

/// Turns the terminal's bytes into inputs, holding the start of a sequence until it completes.
#[derive(Debug, Default)]
pub struct Parser {
    /// The bytes of the sequence read so far.
    buffer: Vec<u8>,
    /// The inputs parsed and not yet taken.
    ready: VecDeque<Input>,
}

/// The production reader: the terminal's descriptor and the resize pipe, polled together.
pub struct TtyInput {
    /// The descriptor the bytes come from.
    fd: RawFd,
    /// Whether the reader opened the descriptor itself and closes it on drop.
    owned: bool,
    /// The read end of the resize pipe.
    wake: RawFd,
    /// The parser the bytes go through.
    parser: Parser,
    /// One read's bytes.
    buffer: Box<[u8; TTY_BUFFER_SIZE]>,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl Parser {
    /// Feeds one read's bytes. `more` says the read filled its buffer, so further bytes are
    /// waiting and a lone escape at the end is the start of a sequence rather than the Esc key.
    pub fn advance(&mut self, bytes: &[u8], more: bool) {
        for (idx, byte) in bytes.iter().enumerate() {
            let more = idx + 1 < bytes.len() || more;
            self.buffer.push(*byte);
            // The reader's own sequence is taken before crossterm's parser sees it whole, and its
            // first bytes wait in the buffer as any unfinished sequence does.
            if let Some(dark) = scheme_report(&self.buffer) {
                self.ready.push_back(Input::Scheme { dark });
                self.buffer.clear();
                continue;
            }
            match parse_event(&self.buffer, more) {
                Ok(Some(InternalEvent::Event(event))) => {
                    self.ready.push_back(Input::Event(event));
                    self.buffer.clear();
                }
                // A terminal answer the screen never asked through this reader is dropped whole.
                Ok(Some(_)) => self.buffer.clear(),
                // The sequence is not whole yet, so its bytes are kept for the next one.
                Ok(None) => {}
                // A sequence that cannot be parsed is dropped, and the next byte starts afresh.
                Err(_) => self.buffer.clear(),
            }
        }
    }

    /// Adds an input that did not come from the bytes, such as a resize.
    pub fn push(&mut self, input: Input) {
        self.ready.push_back(input);
    }

    /// Takes the oldest parsed input.
    pub fn next_input(&mut self) -> Option<Input> {
        self.ready.pop_front()
    }

    /// Whether an input is ready to take.
    pub fn has_input(&self) -> bool {
        !self.ready.is_empty()
    }
}

/// The scheme a whole colour-scheme report names: dark or light. Any other bytes name none.
fn scheme_report(buffer: &[u8]) -> Option<bool> {
    match buffer {
        DARK_REPORT => Some(true),
        LIGHT_REPORT => Some(false),
        _ => None,
    }
}

/// Writes one byte to the resize pipe, so the reader's poll wakes for the new size. It touches no
/// lock and only calls `write`, which is safe inside a signal handler, and it keeps `errno`.
extern "C" fn on_resize(_signal: libc::c_int) {
    let fd = WAKE_WRITE.load(Ordering::SeqCst);
    if fd < 0 {
        return;
    }
    let saved = io::Error::last_os_error().raw_os_error();
    let byte = 1u8;
    // SAFETY: `byte` lives for the call and the count is one, so the write reads one byte.
    unsafe {
        libc::write(fd, (&byte as *const u8).cast(), 1);
    }
    if let Some(errno) = saved {
        set_errno(errno);
    }
}

/// Puts `errno` back after the handler's write.
fn set_errno(value: i32) {
    // SAFETY: each call returns this thread's own `errno` slot, which lives as long as the thread.
    unsafe {
        #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd"))]
        {
            *libc::__error() = value;
        }
        #[cfg(target_os = "linux")]
        {
            *libc::__errno_location() = value;
        }
    }
}

/// Makes the resize pipe and installs the handler that writes to it, once per process. Both ends
/// close on exec, so no child the screen starts holds them.
fn install_resize_pipe() -> io::Result<RawFd> {
    WAKE_INSTALL.call_once(|| {
        let mut ends = [0 as libc::c_int; 2];
        // SAFETY: `ends` is two live integers, which `pipe` fills with the two descriptors.
        if unsafe { libc::pipe(ends.as_mut_ptr()) } != 0 {
            return;
        }
        for fd in ends {
            // SAFETY: each call reads and sets the flags of a descriptor this function just made.
            unsafe {
                let flags = libc::fcntl(fd, libc::F_GETFL);
                libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
                libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);
            }
        }
        WAKE_READ.store(ends[0], Ordering::SeqCst);
        WAKE_WRITE.store(ends[1], Ordering::SeqCst);
        // SAFETY: `sigaction` is a plain C struct of integers and a handler pointer, so an all-zero
        // value is a valid start and every field the call reads is set before it.
        let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
        action.sa_sigaction = on_resize as usize;
        // SAFETY: `sa_mask` is a live `sigset_t` inside `action`.
        unsafe {
            libc::sigemptyset(&mut action.sa_mask);
        }
        // A resize must not cut short a read or a write elsewhere, so the calls it lands in restart.
        action.sa_flags = libc::SA_RESTART;
        // SAFETY: `action` outlives the call and names a handler with the C calling convention.
        unsafe {
            libc::sigaction(libc::SIGWINCH, &action, std::ptr::null_mut());
        }
    });
    match WAKE_READ.load(Ordering::SeqCst) {
        -1 => Err(io::Error::other("the resize pipe could not be made")),
        fd => Ok(fd),
    }
}

/// The last OS error, so a caller can tell an interrupted call from a failed one.
fn last_error() -> io::Error {
    io::Error::last_os_error()
}

impl TtyInput {
    /// Opens the reader on the descriptor crossterm reads: stdin when it is a terminal, the
    /// controlling terminal otherwise.
    ///
    /// # Errors
    ///
    /// Returns an error when no terminal can be opened or the resize pipe cannot be made.
    pub fn open() -> io::Result<TtyInput> {
        // SAFETY: `isatty` reads the flags of descriptor 0 and touches no memory.
        let (fd, owned) = if unsafe { libc::isatty(0) } == 1 {
            (0, false)
        } else {
            let path = c"/dev/tty";
            // SAFETY: `path` is a NUL-terminated string that lives for the call.
            let fd = unsafe { libc::open(path.as_ptr(), libc::O_RDWR | libc::O_CLOEXEC) };
            if fd < 0 {
                return Err(last_error());
            }
            (fd, true)
        };
        TtyInput::on_fd(fd, owned)
    }

    /// Builds the reader around a descriptor already open, which a test points at a pipe.
    fn on_fd(fd: RawFd, owned: bool) -> io::Result<TtyInput> {
        let wake = install_resize_pipe()?;
        Ok(TtyInput {
            fd,
            owned,
            wake,
            parser: Parser::default(),
            buffer: Box::new([0; TTY_BUFFER_SIZE]),
        })
    }

    /// Waits at most `wait` for an input and reports whether one is ready.
    ///
    /// # Errors
    ///
    /// Returns an error when the terminal is closed or the poll or the read fails.
    pub fn poll(&mut self, wait: Duration) -> io::Result<bool> {
        let deadline = Instant::now() + wait;
        while !self.parser.has_input() {
            let left = deadline.saturating_duration_since(Instant::now());
            // Whole milliseconds, rounded up, so a short wait never turns into a spin.
            let millis = left.as_micros().div_ceil(1000);
            let millis = i32::try_from(millis).unwrap_or(i32::MAX);
            let mut asked = [
                libc::pollfd {
                    fd: self.fd,
                    events: libc::POLLIN,
                    revents: 0,
                },
                libc::pollfd {
                    fd: self.wake,
                    events: libc::POLLIN,
                    revents: 0,
                },
            ];
            // SAFETY: `asked` is two live `pollfd`s and the count says two.
            let ready = unsafe { libc::poll(asked.as_mut_ptr(), 2, millis) };
            if ready < 0 {
                let error = last_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(error);
            }
            if asked[1].revents & libc::POLLIN != 0 {
                self.take_resize();
            }
            let terminal = libc::POLLIN | libc::POLLHUP | libc::POLLERR | libc::POLLNVAL;
            if asked[0].revents & terminal != 0 {
                self.read_once()?;
            }
            if ready == 0 && left.is_zero() {
                return Ok(false);
            }
            if ready == 0 && Instant::now() >= deadline {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Takes the next input, waiting for one as long as it takes.
    ///
    /// # Errors
    ///
    /// Returns an error when the terminal is closed or the poll or the read fails.
    pub fn read(&mut self) -> io::Result<Input> {
        loop {
            if let Some(input) = self.parser.next_input() {
                return Ok(input);
            }
            self.poll(Duration::from_secs(60))?;
        }
    }

    /// Empties the resize pipe and queues one resize for the terminal's new size.
    fn take_resize(&mut self) {
        let mut sink = [0u8; 64];
        // SAFETY: `sink` is a live buffer and the count is its own length. The pipe does not block.
        while unsafe { libc::read(self.wake, sink.as_mut_ptr().cast(), sink.len()) } > 0 {}
        if let Ok((cols, rows)) = crossterm::terminal::size() {
            self.parser.push(Input::Event(Event::Resize(cols, rows)));
        }
    }

    /// Reads what the terminal has written and feeds it to the parser.
    fn read_once(&mut self) -> io::Result<()> {
        loop {
            // SAFETY: the buffer is live and the count is its own length.
            let count =
                unsafe { libc::read(self.fd, self.buffer.as_mut_ptr().cast(), self.buffer.len()) };
            if count > 0 {
                let count = self.rest_after_escape(count as usize);
                self.parser
                    .advance(&self.buffer[..count], count == TTY_BUFFER_SIZE);
                return Ok(());
            }
            if count == 0 {
                return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
            }
            let error = last_error();
            match error.kind() {
                io::ErrorKind::Interrupted => continue,
                io::ErrorKind::WouldBlock => return Ok(()),
                _ => return Err(error),
            }
        }
    }
}

impl TtyInput {
    /// Reads on while the bytes so far end on a lone escape byte and more arrive within the grace,
    /// so a sequence cut after its escape is parsed whole. Returns the bytes now in the buffer.
    fn rest_after_escape(&mut self, mut filled: usize) -> usize {
        while filled < TTY_BUFFER_SIZE && self.buffer[filled - 1] == 0x1b {
            let mut asked = libc::pollfd {
                fd: self.fd,
                events: libc::POLLIN,
                revents: 0,
            };
            let millis = i32::try_from(ESCAPE_GRACE.as_millis()).unwrap_or(i32::MAX);
            // SAFETY: `asked` is one live `pollfd` and the count says one.
            if unsafe { libc::poll(&mut asked, 1, millis) } <= 0
                || asked.revents & libc::POLLIN == 0
            {
                break;
            }
            let rest = &mut self.buffer[filled..];
            // SAFETY: `rest` is the live tail of the buffer and the count is its own length.
            let count = unsafe { libc::read(self.fd, rest.as_mut_ptr().cast(), rest.len()) };
            if count <= 0 {
                break;
            }
            filled += count as usize;
        }
        filled
    }
}

impl Drop for TtyInput {
    fn drop(&mut self) {
        if self.owned {
            // SAFETY: the reader opened this descriptor itself and nothing else holds it.
            unsafe {
                libc::close(self.fd);
            }
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    /// Every input the bytes parse to, fed as one read per slice in `reads`, the last of which says
    /// no more bytes are waiting.
    fn parse_reads(reads: &[&[u8]]) -> Vec<Input> {
        let mut parser = Parser::default();
        for read in reads {
            parser.advance(read, false);
        }
        let mut inputs = Vec::new();
        while let Some(input) = parser.next_input() {
            inputs.push(input);
        }
        inputs
    }

    /// One plain key press.
    fn key(c: char) -> Input {
        Input::Event(Event::Key(KeyEvent::new(
            KeyCode::Char(c),
            KeyModifiers::NONE,
        )))
    }

    /// A dark report and a light report each turn into one scheme input, and the keys after
    /// them arrive as typed.
    #[test]
    fn a_scheme_report_turns_into_a_scheme_input() {
        assert_eq!(
            parse_reads(&[b"\x1b[?997;1n"]),
            vec![Input::Scheme { dark: true }]
        );
        assert_eq!(
            parse_reads(&[b"\x1b[?997;2nab"]),
            vec![Input::Scheme { dark: false }, key('a'), key('b')]
        );
    }

    /// A report split across reads, at every byte, is still one scheme input.
    #[test]
    fn a_report_split_across_reads_is_one_input() {
        let report: &[u8] = b"\x1b[?997;2n";
        // A split right after the escape byte is the reader's to settle, as crossterm's own parser
        // reads a lone escape at the end of a read as the Esc key.
        for at in 2..report.len() {
            let (head, tail) = report.split_at(at);
            assert_eq!(
                parse_reads(&[head, tail, b"q"]),
                vec![Input::Scheme { dark: false }, key('q')],
                "split after {at} bytes"
            );
        }
    }

    /// Keys on both sides of reports, in one read and across reads, all arrive in order, and
    /// nothing of a report is typed.
    #[test]
    fn reports_between_keys_lose_no_key() {
        assert_eq!(
            parse_reads(&[b"hi\x1b[?997;1nyo\x1b[?997;2n!"]),
            vec![
                key('h'),
                key('i'),
                Input::Scheme { dark: true },
                key('y'),
                key('o'),
                Input::Scheme { dark: false },
                key('!'),
            ]
        );
        assert_eq!(
            parse_reads(&[b"a\x1b[?99", b"7;1", b"nb"]),
            vec![key('a'), Input::Scheme { dark: true }, key('b')]
        );
    }

    /// An unknown `CSI ?` sequence ends at its final byte and is dropped there, and the keys after
    /// it arrive. A known report with a value outside dark and light is dropped the same way.
    #[test]
    fn an_unknown_private_sequence_eats_no_following_key() {
        assert_eq!(parse_reads(&[b"\x1b[?5;1zab"]), vec![key('a'), key('b')]);
        assert_eq!(parse_reads(&[b"\x1b[?997;3nab"]), vec![key('a'), key('b')]);
        assert_eq!(parse_reads(&[b"\x1b[?10nx"]), vec![key('x')]);
        assert_eq!(parse_reads(&[b"\x1b[99;9zx"]), vec![key('x')]);
    }

    /// A bracketed paste, Alt with a key, a lone Esc and an arrow parse as crossterm parses them.
    #[test]
    fn paste_alt_and_escape_keys_parse_as_crossterm_parses_them() {
        assert_eq!(
            parse_reads(&[b"\x1b[200~y\nline two\x1b[201~"]),
            vec![Input::Event(Event::Paste("y\nline two".to_string()))]
        );
        assert_eq!(
            parse_reads(&[b"\x1b4"]),
            vec![Input::Event(Event::Key(KeyEvent::new(
                KeyCode::Char('4'),
                KeyModifiers::ALT
            )))]
        );
        assert_eq!(
            parse_reads(&[b"\x1b"]),
            vec![Input::Event(Event::Key(KeyEvent::new(
                KeyCode::Esc,
                KeyModifiers::NONE
            )))]
        );
        assert_eq!(
            parse_reads(&[b"\x1b[B"]),
            vec![Input::Event(Event::Key(KeyEvent::new(
                KeyCode::Down,
                KeyModifiers::NONE
            )))]
        );
        assert_eq!(
            parse_reads(&[b"\x1b]"]),
            vec![Input::Event(Event::Key(KeyEvent::new(
                KeyCode::Char(']'),
                KeyModifiers::ALT
            )))]
        );
    }

    /// A report whose escape byte ends one write and whose rest comes a moment later is still one
    /// scheme input through the reader, and the key after it arrives as typed.
    #[test]
    fn a_report_split_after_its_escape_reaches_the_reader_whole() {
        let mut ends = [0 as libc::c_int; 2];
        // SAFETY: `ends` is two live integers, which `pipe` fills.
        assert_eq!(unsafe { libc::pipe(ends.as_mut_ptr()) }, 0);
        let [read_end, write_end] = ends;
        let write = |bytes: &[u8]| {
            // SAFETY: `bytes` lives for the call and the count is its own length.
            let wrote = unsafe { libc::write(write_end, bytes.as_ptr().cast(), bytes.len()) };
            assert_eq!(wrote, bytes.len() as isize);
        };
        let mut reader = TtyInput::on_fd(read_end, true).expect("the reader opens on the pipe");
        write(b"\x1b");
        let writer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(3));
            // SAFETY: the bytes live for the call and the count is their own length.
            unsafe { libc::write(write_end, b"[?997;2nq".as_ptr().cast(), 9) };
            write_end
        });
        let mut inputs = Vec::new();
        while inputs.len() < 2 {
            assert!(reader.poll(Duration::from_secs(2)).expect("the poll works"));
            inputs.push(reader.read().expect("the read works"));
        }
        let write_end = writer.join().expect("the writer ends");
        // SAFETY: the test made this descriptor and nothing else holds it.
        unsafe { libc::close(write_end) };
        assert_eq!(inputs, vec![Input::Scheme { dark: false }, key('q')]);
    }

    /// A paste that holds a report's bytes is the operator's text, so it stays one paste.
    #[test]
    fn a_report_inside_a_paste_stays_pasted_text() {
        assert_eq!(
            parse_reads(&[b"\x1b[200~a\x1b[?997;1nb\x1b[201~"]),
            vec![Input::Event(Event::Paste("a\x1b[?997;1nb".to_string()))]
        );
    }
}
