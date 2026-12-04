// ───────────────────────────────────────────────────────────────────
// MODULE: Terminal Screen Binary
// ───────────────────────────────────────────────────────────────────

//! Passes argv in and the exit code out.

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let no_color = std::env::var_os("NO_COLOR");
    let term = std::env::var_os("TERM");
    let colorterm = std::env::var_os("COLORTERM");
    let term_program = std::env::var_os("TERM_PROGRAM");
    std::process::exit(bots_tui::main_with_env(
        &argv,
        no_color.as_deref(),
        term.as_deref(),
        colorterm.as_deref(),
        term_program.as_deref(),
    ));
}
