// ───────────────────────────────────────────────────────────────────
// MODULE: Terminal Screen Binary
// ───────────────────────────────────────────────────────────────────

//! Passes argv in and the exit code out.

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let no_color = std::env::var_os("NO_COLOR");
    let term = std::env::var_os("TERM");
    let colorterm = std::env::var_os("COLORTERM");
    std::process::exit(bots_tui::main_with_env(
        &argv,
        no_color.as_deref(),
        term.as_deref(),
        colorterm.as_deref(),
    ));
}
