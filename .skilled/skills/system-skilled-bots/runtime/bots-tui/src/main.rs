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
    let no_bg_query = std::env::var_os("BOTS_NO_BG_QUERY");
    let no_motion = std::env::var_os("BOTS_NO_MOTION");
    std::process::exit(bots_tui::main_with_env(
        &argv,
        &bots_tui::Env {
            no_color: no_color.as_deref(),
            term: term.as_deref(),
            colorterm: colorterm.as_deref(),
            term_program: term_program.as_deref(),
            no_bg_query: no_bg_query.as_deref(),
            no_motion: no_motion.as_deref(),
        },
    ));
}
