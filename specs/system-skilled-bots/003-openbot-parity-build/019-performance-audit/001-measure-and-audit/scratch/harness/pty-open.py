#!/usr/bin/env python3
"""Runs the terminal screen on a pseudo-terminal that is not its controlling terminal.

The helper opens a pty, hands the slave to the screen as stdin, stdout and stderr and keeps the
master. It never calls setsid and never claims the terminal, so the pty stays a plain pair of file
descriptors. Closing the master therefore sends no hang-up signal, which is what a dead terminal
without a hang-up looks like. The controlling terminal is checked again once the pty is open, so the
started line rests on a second observation and not on the first check alone. One scenario runs per
invocation and every result is a JSON line on stdout. maxRssBytes and cpuMs count the screen with
every child it reaped, while screenPeakRssBytes and screenCpuMs count the screen alone, sampled with
ps on every pump pass until the first frame is drawn and every half second after that.
cpuAfterCloseMs in the dead-tty scenario is the difference between two ps samples of the screen
alone, so it never mixes the screen's own time with the time of the children it reaped. sighup
reports whether the screen was ended by a hang-up, read from the status it was reaped with. The
screen is killed and reaped on every exit path, a broken stdout included, so no run leaves it
behind.
"""

import argparse
import errno
import fcntl
import json
import os
import select
import signal
import struct
import subprocess
import sys
import termios
import time

# The bytes the screen writes into its terminal title once its first inbox read has landed.
READY_MARKER = b'waiting - bots'

# The bytes the first inbox frame carries, so a frame that names an item is a frame that drew.
INBOX_MARKER = b'perfq-'

# The window the pty is set to, so the screen draws a full frame.
ROWS = 24
COLS = 80

# How long one select waits, and how far back a marker search reaches into the bytes already seen.
POLL = 0.05
TAIL = 64

# How often the screen is sampled with ps for its own resident size and CPU time.
SAMPLE_INTERVAL = 0.5

# True until the screen has drawn its first frame, so every pump pass takes a sample and the
# start-up peak is not missed.
SAMPLE_EVERY_PASS = True

# How long the inbox tab gets to draw its first frame.
INBOX_TIMEOUT = 30.0

# The exit status each reason maps to.
EXIT_CODES = {
    'no-ready': 4,
    'no-inbox-frame': 4,
    'stopped': 5,
    'ps-failed': 6,
}

# The screen process, so the signal path can kill and reap it from anywhere.
CHILD = None

# The screen's own peak resident size and CPU time, sampled with ps while it runs.
screen_peak_rss_bytes = 0
screen_cpu_ms = None
screen_sample_at = None


class Screen:
    """What the pump has seen so far: the output, the stdin state and the marker cursors."""

    def __init__(self):
        """Starts with an empty buffer, nothing closed and no marker looked for yet."""
        self.output = bytearray()
        self.stdin_closed = False
        self.stdin_open_at_start = False
        self.master_gone = False
        self.cursors = {}

    def seen(self, marker):
        """Searches the bytes added since the last look, plus a short tail, for a marker."""
        end = len(self.output)
        begin = max(self.cursors.get(marker, 0) - TAIL, 0)
        hit = marker in self.output[begin:end]
        self.cursors[marker] = end
        return hit

    def skip_to_now(self, marker):
        """Moves a marker's cursor to the end, so only bytes written later can match it."""
        self.cursors[marker] = len(self.output)


class Result:
    """The fields the done line reports, filled in as the scenario runs."""

    def __init__(self, scenario):
        """Starts every reported field empty, with no reason set."""
        self.scenario = scenario
        self.reason = None
        self.ready_ms = None
        self.first_frame_ms = None
        self.cpu_per_key_ms = None
        self.exited = None
        self.exit_after_s = None
        self.exit_signal = None
        self.cpu_after_close_ms = None


class Child:
    """The screen process, with the one place that kills and reaps it."""

    def __init__(self, process):
        """Takes the Popen object the screen was started with and keeps its pid."""
        self.process = process
        self.pid = process.pid
        self.reaped = None

    def kill_and_reap(self):
        """Kills the screen by pid and reaps it, once, and returns its status and rusage."""
        if self.reaped is not None:
            return self.reaped
        try:
            os.kill(self.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        try:
            _, status, rusage = os.wait4(self.pid, 0)
        except ChildProcessError:
            self.reaped = (0, None)
        else:
            self.reaped = (status, rusage)
        self.sync_returncode()
        return self.reaped

    def sync_returncode(self):
        """Tells the Popen object the screen is gone, so it never warns about a live child."""
        status = self.reaped[0]
        if os.WIFSIGNALED(status):
            self.process.returncode = -os.WTERMSIG(status)
        else:
            self.process.returncode = os.WEXITSTATUS(status)


def emit(obj):
    """Writes one JSON object as a line on stdout and flushes it at once."""
    print(json.dumps(obj), flush=True)


def ctty_reason():
    """Returns None when this process has no controlling terminal, else the reason string."""
    try:
        fd = os.open('/dev/tty', os.O_RDWR | os.O_NOCTTY)
    except OSError as error:
        if error.errno == errno.ENXIO:
            return None
        return 'ctty-check-%d' % error.errno
    os.close(fd)
    return 'ctty-present'


def open_pty():
    """Opens a pty, sets it to 24 rows by 80 columns and returns the master and slave."""
    master, slave = os.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', ROWS, COLS, 0, 0))
    return master, slave


def read_master(state, master):
    """Reads one chunk from the master and stops reading it once the far side is gone."""
    try:
        chunk = os.read(master, 65536)
    except OSError:
        state.master_gone = True
        return
    if not chunk:
        state.master_gone = True
        return
    state.output.extend(chunk)


def read_stdin(state):
    """Reads one chunk from stdin and records end of input."""
    try:
        chunk = os.read(0, 4096)
    except OSError:
        state.stdin_closed = True
        return
    if not chunk:
        state.stdin_closed = True


def pump(state, master, seconds, until, child):
    """Reads the master and stdin until the seconds pass or until() returns true.

    A seconds of None waits with no deadline, which is what the idle scenario needs. The screen is
    sampled with ps on every pass until its first frame is drawn and every half second after that,
    so its own resident size and CPU time are known while the pump is the only thing running.
    """
    deadline = None if seconds is None else time.monotonic() + seconds
    while True:
        sample_screen(child, force=SAMPLE_EVERY_PASS)
        if until is not None and until():
            return True
        if deadline is None:
            wait = POLL
        else:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                return until is not None and until()
            wait = min(POLL, remaining)
        readers = []
        if master is not None and not state.master_gone:
            readers.append(master)
        if not state.stdin_closed:
            readers.append(0)
        if not readers:
            time.sleep(wait)
            continue
        ready, _, _ = select.select(readers, [], [], wait)
        for fd in ready:
            if fd == master:
                read_master(state, master)
            else:
                read_stdin(state)


def stopped(state):
    """True when stdin was open at the start of the scenario and has closed since."""
    return state.stdin_open_at_start and state.stdin_closed


def parse_ps_time(text):
    """Parses a ps time value such as 1:02.34 into milliseconds, or None when it cannot."""
    parts = text.split(':')
    try:
        seconds = float(parts[-1])
        minutes = int(parts[-2]) if len(parts) >= 2 else 0
        hours = int(parts[-3]) if len(parts) >= 3 else 0
    except ValueError:
        return None
    return ((hours * 3600) + (minutes * 60) + seconds) * 1000.0


def ps_cpu_ms(pid):
    """Reads the screen's CPU time from ps in milliseconds, or None when ps cannot say."""
    try:
        done = subprocess.run(['/bin/ps', '-o', 'time=', '-p', str(pid)],
                              capture_output=True, text=True)
    except OSError:
        return None
    if done.returncode != 0:
        return None
    text = done.stdout.strip()
    if not text:
        return None
    return parse_ps_time(text)


def ps_rss_cpu(pid):
    """Reads the screen's own resident size and CPU time from ps, or None when ps cannot say."""
    try:
        done = subprocess.run(['/bin/ps', '-o', 'rss=,time=', '-p', str(pid)],
                              capture_output=True, text=True)
    except OSError:
        return None
    if done.returncode != 0:
        return None
    text = done.stdout.strip()
    if not text:
        return None
    fields = text.split()
    if len(fields) < 2:
        return None
    try:
        rss_bytes = int(fields[0]) * 1024
    except ValueError:
        return None
    cpu_ms = parse_ps_time(fields[1])
    if cpu_ms is None:
        return None
    return rss_bytes, cpu_ms


def sample_screen(child, force=False):
    """Takes one ps sample of the screen's own resident size and CPU time when it is alive.

    The sample is throttled to one every half second unless force is set, so the pump loop can call
    it on every pass and the last sample before the kill is never skipped.
    """
    global screen_peak_rss_bytes, screen_cpu_ms, screen_sample_at
    if child is None or child.reaped is not None:
        return
    now = time.monotonic()
    if not force and screen_sample_at is not None and now - screen_sample_at < SAMPLE_INTERVAL:
        return
    screen_sample_at = now
    sample = ps_rss_cpu(child.pid)
    if sample is None:
        return
    rss_bytes, cpu_ms = sample
    screen_peak_rss_bytes = max(screen_peak_rss_bytes, rss_bytes)
    # CPU time never goes down, and ps reads 0 for a screen that exited but is not yet reaped.
    screen_cpu_ms = cpu_ms if screen_cpu_ms is None else max(screen_cpu_ms, cpu_ms)


def scenario_idle(state, master, args, result, t0, child):
    """Waits for the caller to close stdin, with no timeout."""
    pump(state, master, None, lambda: state.stdin_closed, child)
    return master


def scenario_inbox(state, master, args, result, t0, child):
    """Switches to the inbox tab and times the first frame that names an item."""
    global SAMPLE_EVERY_PASS
    try:
        os.write(master, b'\x1b2')
    except OSError:
        result.reason = 'stopped'
        return master
    state.skip_to_now(INBOX_MARKER)
    hit = pump(state, master, INBOX_TIMEOUT,
               lambda: state.seen(INBOX_MARKER) or stopped(state), child)
    if stopped(state):
        result.reason = 'stopped'
        return master
    if not hit:
        result.reason = 'no-inbox-frame'
        return master
    SAMPLE_EVERY_PASS = False
    result.first_frame_ms = int((time.monotonic() - t0) * 1000)
    pump(state, master, args.hold, lambda: stopped(state), child)
    if stopped(state):
        result.reason = 'stopped'
    return master


def scenario_redraw(state, master, args, result, t0, child):
    """Presses arrow keys at a fixed rate and reports the CPU each key costs."""
    pump(state, master, 1.0, lambda: stopped(state), child)
    if stopped(state):
        result.reason = 'stopped'
        return master
    cpu0 = ps_cpu_ms(child.pid)
    step = 1.0 / args.rate if args.rate > 0 else 0.0
    for index in range(args.keys):
        if stopped(state):
            result.reason = 'stopped'
            return master
        try:
            os.write(master, b'\x1b[B' if index % 2 == 0 else b'\x1b[A')
        except OSError:
            result.reason = 'stopped'
            return master
        pump(state, master, step, lambda: stopped(state), child)
    pump(state, master, 1.0, lambda: stopped(state), child)
    if stopped(state):
        result.reason = 'stopped'
        return master
    cpu1 = ps_cpu_ms(child.pid)
    if cpu0 is None or cpu1 is None:
        result.reason = 'ps-failed'
        return master
    if args.keys > 0:
        result.cpu_per_key_ms = round((cpu1 - cpu0) / args.keys, 3)
    return master


def scenario_dead_tty(state, master, args, result, t0, child):
    """Closes the master and reports whether the screen exits and what CPU it holds after."""
    pump(state, master, 2.0, lambda: stopped(state), child)
    if stopped(state):
        result.reason = 'stopped'
        return master
    sample_screen(child, force=True)
    cpu_at_close = screen_cpu_ms
    os.close(master)
    master = None
    state.master_gone = True
    closed = time.monotonic()
    deadline = closed + args.after
    while time.monotonic() < deadline:
        sample_screen(child, force=True)
        if stopped(state):
            result.reason = 'stopped'
            return master
        try:
            got, status, rusage = os.wait4(child.pid, os.WNOHANG)
        except ChildProcessError:
            got = child.pid
            status = 0
            rusage = None
        if got == child.pid:
            child.reaped = (status, rusage)
            child.sync_returncode()
            result.exited = True
            result.exit_after_s = round(time.monotonic() - closed, 3)
            if cpu_at_close is not None and screen_cpu_ms is not None:
                result.cpu_after_close_ms = round(screen_cpu_ms - cpu_at_close, 3)
            result.exit_signal = os.WTERMSIG(status) if os.WIFSIGNALED(status) else None
            return master
        time.sleep(POLL)
    cpu_end = ps_cpu_ms(child.pid)
    if cpu_at_close is not None and cpu_end is not None:
        result.cpu_after_close_ms = round(cpu_end - cpu_at_close, 3)
    result.exited = False
    result.exit_after_s = None
    result.exit_signal = None
    return master


SCENARIOS = {
    'idle': scenario_idle,
    'inbox': scenario_inbox,
    'redraw': scenario_redraw,
    'dead-tty': scenario_dead_tty,
}


def finish(child, result, master):
    """Kills and reaps the screen if it is still running, then prints the done line."""
    sample_screen(child, force=True)
    status, rusage = child.kill_and_reap()
    # The dead-tty scenario watches the screen exit itself, so its own reading of the signal stands.
    if result.exited is None:
        result.exit_signal = os.WTERMSIG(status) if os.WIFSIGNALED(status) else None
    if master is not None:
        try:
            os.close(master)
        except OSError:
            pass
    max_rss = rusage.ru_maxrss if rusage is not None else 0
    cpu_ms = round((rusage.ru_utime + rusage.ru_stime) * 1000, 1) if rusage is not None else 0.0
    emit({
        'event': 'done',
        'scenario': result.scenario,
        'pid': child.pid,
        'ctty': 'none',
        'sighup': result.exit_signal == signal.SIGHUP,
        'reason': result.reason,
        'readyMs': result.ready_ms,
        'firstFrameMs': result.first_frame_ms,
        'cpuPerKeyMs': result.cpu_per_key_ms,
        'exited': result.exited,
        'exitAfterS': result.exit_after_s,
        'exitSignal': result.exit_signal,
        'cpuAfterCloseMs': result.cpu_after_close_ms,
        'maxRssBytes': max_rss,
        'cpuMs': cpu_ms,
        'screenPeakRssBytes': screen_peak_rss_bytes,
        'screenCpuMs': round(screen_cpu_ms, 1) if screen_cpu_ms is not None else None,
    })
    return EXIT_CODES.get(result.reason, 0)


def run(args):
    """Checks the controlling terminal, starts the screen and runs the scenario."""
    global CHILD, SAMPLE_EVERY_PASS
    SAMPLE_EVERY_PASS = True
    reason = ctty_reason()
    if reason is not None:
        emit({'event': 'error', 'reason': reason})
        return 3

    master, slave = open_pty()
    # The started line claims no controlling terminal, so the claim is checked once the pty exists.
    reason = ctty_reason()
    if reason is not None:
        emit({'event': 'error', 'reason': reason})
        os.close(master)
        os.close(slave)
        return 3

    state = Screen()
    t0 = time.monotonic()
    process = subprocess.Popen(args.screen, stdin=slave, stdout=slave, stderr=slave,
                               close_fds=True)
    os.close(slave)
    CHILD = Child(process)
    emit({'event': 'started', 'pid': CHILD.pid, 'ctty': 'none'})

    result = Result(args.scenario)
    if not pump(state, master, args.ready_timeout, lambda: state.seen(READY_MARKER), CHILD):
        result.reason = 'no-ready'
        return finish(CHILD, result, master)
    result.ready_ms = int((time.monotonic() - t0) * 1000)
    emit({'event': 'ready', 'readyMs': result.ready_ms})
    sample_screen(CHILD)
    # The inbox scenario keeps sampling every pass until its first frame names an item.
    if args.scenario != 'inbox':
        SAMPLE_EVERY_PASS = False

    state.stdin_open_at_start = not state.stdin_closed
    master = SCENARIOS[args.scenario](state, master, args, result, t0, CHILD)
    return finish(CHILD, result, master)


def parse_args(argv):
    """Splits the screen command off the options and parses the options."""
    if '--' not in argv:
        sys.stderr.write('pty-open: the screen command must follow --\n')
        raise SystemExit(2)
    split = argv.index('--')
    screen = argv[split + 1:]
    if not screen:
        sys.stderr.write('pty-open: the screen command is empty\n')
        raise SystemExit(2)
    parser = argparse.ArgumentParser(
        prog='pty-open.py',
        description='Runs the terminal screen on a pty that is not its controlling terminal.')
    parser.add_argument('--scenario', required=True,
                        choices=['idle', 'inbox', 'redraw', 'dead-tty'])
    parser.add_argument('--keys', type=int, default=200)
    parser.add_argument('--rate', type=float, default=20.0)
    parser.add_argument('--hold', type=float, default=5.0)
    parser.add_argument('--after', type=float, default=30.0)
    parser.add_argument('--ready-timeout', type=float, default=30.0)
    args = parser.parse_args(argv[:split])
    args.screen = screen
    return args


def on_terminate(signum, frame):
    """Turns a termination request into the same path a keyboard interrupt takes."""
    raise KeyboardInterrupt


def main(argv):
    """Parses the command line, runs the scenario and returns the exit status."""
    args = parse_args(argv)
    signal.signal(signal.SIGTERM, on_terminate)
    try:
        return run(args)
    except KeyboardInterrupt:
        if CHILD is not None:
            CHILD.kill_and_reap()
        return 5
    finally:
        # A broken stdout or any other error must not leave the screen running behind the caller.
        if CHILD is not None and CHILD.reaped is None:
            CHILD.kill_and_reap()


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
