// ───────────────────────────────────────────────────────────────────
// MODULE: Terminal Screen Binary
// ───────────────────────────────────────────────────────────────────

//! Passes argv in and the exit code out.

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(bots_tui::main_with(&argv));
}
