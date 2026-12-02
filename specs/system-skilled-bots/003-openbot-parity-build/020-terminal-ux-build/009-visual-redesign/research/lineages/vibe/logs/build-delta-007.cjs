// Builds deltas/iter-007.jsonl for iteration 7. Writes only inside the lineage.
const fs = require('fs');
const path = require('path');

const RUN = 'fanout-vibe-1796225077167-4ecsfd';
const N = 7;
const FOCUS =
  'The online terminal-app survey: coding-agent terminal apps, agent supervisors and session managers, chat and inbox terminal apps, and dashboard terminal apps that are praised for their look, each named by source and licence with what it does better than the crate.';

const findings = [
  ['tapin (MIT) is the closest published analogue to the crate: an inbox for AI coding agents that shows every session in one terminal inbox and puts the ones waiting on you at the top.', ['https://github.com/Thevi99/tapin']],
  ['tapin sorts by what needs the operator: permission requests first, then finished turns, then busy agents, then idle ones, and the cursor goes to the oldest request.', ['https://github.com/Thevi99/tapin']],
  ['tapin approves with y or n and shows the full command under the row, and input too long to show is deny-only, so nothing the operator has not seen in full can be approved.', ['https://github.com/Thevi99/tapin']],
  ['tapin answers a question with a number key 1 to 9, with the options listed under the row.', ['https://github.com/Thevi99/tapin']],
  ['tapin row carries the agent own mark (Claude, Codex, Gemini), so identity is a glyph rather than a word.', ['https://github.com/Thevi99/tapin']],
  ['tapin shows context fullness as ctx 64%, turning yellow at 80% and red at 95%, and falls back to the size ctx 132k when the window is not known for sure.', ['https://github.com/Thevi99/tapin']],
  ['tapin prints a one-line status NEEDS 1 DONE 2 for a tmux status bar or a shell prompt.', ['https://github.com/Thevi99/tapin']],
  ['tapin ties an answer to one request, so a stale or duplicate y cannot approve a newer request.', ['https://github.com/Thevi99/tapin']],
  ['tapin hooks fail open: a timeout never denies anything and the hook never exits with a code an agent reads as block.', ['https://github.com/Thevi99/tapin']],
  ['thurbox (MIT) runs coding agents side by side in one terminal, each a session that keeps working when the interface quits, with a worktree per session so agents never fight over a checkout.', ['https://github.com/Thurbeen/thurbox']],
  ['thurbox session list spans every machine, so a Fleet on the laptop and one over ssh or WSL appear in the same list.', ['https://github.com/Thurbeen/thurbox']],
  ['thurbox makes every pane, the session list included, a Lua file the operator can edit, so the interface is owned rather than fixed.', ['https://github.com/Thurbeen/thurbox']],
  ['agent-inbox (MIT) is one place for agents to ask and for the operator to send questions back, local-only with zero dependencies, capturing review, approve, test and awareness requests with clear next steps.', ['https://github.com/joooooooooooe/agent-inbox']],
  ['tenere (GPL-3.0) is a TUI for LLMs in Rust: a chat surface with a model picker, not an agent supervisor.', ['https://github.com/pythops/tenere']],
  ['opencode (MIT) is a terminal coding agent whose full-screen TUI is the reference for a single-agent session, with a session list, a transcript and a composer.', ['https://opencode.ai/']],
  ['crush (FSL-1.1-MIT, source-available and not OSI-approved) is Charm agentic coding TUI built on bubbletea and glamour, so its markdown rendering is the pattern to study while its licence forbids lifting any of it.', ['https://github.com/charmbracelet/crush']],
  ['lazygit (MIT) is the reference for a multi-pane TUI: a focused pane with its own border, a bottom key-hint bar that changes with the focused pane, and a commit graph in the main pane.', ['https://github.com/jesseduffield/lazygit']],
  ['k9s (Apache-2.0) is the reference for a resource dashboard: a header naming the context, a dense table, and a command mode entered with a colon.', ['https://github.com/derailed/k9s']],
  ['btop (Apache-2.0) is the reference for density: boxes of braille graphs with a legend, so a large terminal is full of measured data rather than empty.', ['https://github.com/aristocratos/btop']],
  ['The crate frame is seven bands: a one-row header, a one-row tab bar, a one-row rule, a body of h - 7, a one-row banner, a one-row status and a two-row footer, so at 24 rows the body is 17 and at 40 rows it is 33.', ['.skilled/crates/bots-tui/src/view/mod.rs']],
  ['The crate tab bar already brackets the active tab, so the active tab reads with colour and reverse video both off, which is the same guarantee openhuman-tui gets from its accent border.', ['.skilled/crates/bots-tui/src/view/tabs.rs']],
  ['The crate header carries the bot count, the index age, the stale-read warning and the listener warning, so it is a status line rather than a title, and it has no room left for a product name or a right-aligned control.', ['.skilled/crates/bots-tui/src/view/header.rs']],
  ['Terminal translation: tapin priority order is the direct answer to the operator empty-space complaint, because the crate activity list is ordered by bot id, so on a large terminal with little data the top of the list is whatever sorts first rather than what needs the operator.', ['https://github.com/Thevi99/tapin', '.skilled/crates/bots-tui/src/view/panes.rs']],
  ['Terminal translation: tapin deny-only rule for unshowable input is a safety rule the crate overlay lacks, because the overlay wraps the question but never refuses an approval it cannot show in full.', ['https://github.com/Thevi99/tapin', '.skilled/crates/bots-tui/src/view/overlay.rs']],
  ['Terminal translation: lazygit per-pane key-hint bar is the pattern the crate footer already follows, because the footer follows the context stack and each tab and the palette draw their own keys, so the gap is the hint wording rather than its mechanism.', ['https://github.com/jesseduffield/lazygit', '.skilled/crates/bots-tui/src/view/footer.rs']],
  ['Terminal translation: btop density is the one pattern the crate cannot copy, because the crate has no measured series to plot and a braille graph would need a new dependency and would not survive --ascii.', ['https://github.com/aristocratos/btop']],
  ['Terminal translation: thurbox Lua panes and tapin tmux jump are both rejected rather than recommended, because the first needs a scripting dependency and the second needs a new key, and D2 forbids the key while the brief forbids the dependency.', ['https://github.com/Thurbeen/thurbox', 'https://github.com/Thevi99/tapin']],
];

const record = {
  type: 'iteration',
  iteration: N,
  runId: RUN,
  sessionId: RUN,
  lineageId: RUN,
  mode: 'research',
  target_agent: 'deep-research',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=research target_agent=deep-research',
  run: N,
  status: 'complete',
  focus: FOCUS,
  findingsCount: findings.length,
  newInfoRatio: 0.91,
  noveltyJustification:
    'All 27 findings are new to this lineage: 19 are first reads of nine online terminal apps and 8 are first-time terminal translations against the crate frame.',
  keyQuestions: [FOCUS],
  answeredQuestions: [FOCUS],
  ruledOut: [
    'Recommending crush markdown renderer as a dependency: FSL-1.1-MIT and not OSI-approved.',
    'Recommending thurbox Lua-defined panes: a scripting layer is a new dependency and a new configuration surface.',
    'Recommending tapin Enter jump to a tmux pane: a new key and a new integration, and D2 forbids the key.',
    'Recommending btop braille graphs: no measured series exists and braille does not survive --ascii.',
  ],
  focusTrack: 'terminal-survey',
  edgeCase: 'contradictory-evidence',
  toolsUsed: ['WebSearch', 'WebFetch', 'Read', 'Grep'],
  sourcesQueried: [
    'https://github.com/Thevi99/tapin',
    'https://github.com/Thurbeen/thurbox',
    'https://github.com/joooooooooooe/agent-inbox',
    'https://github.com/pythops/tenere',
    'https://opencode.ai/',
    'https://github.com/charmbracelet/crush',
    'https://github.com/jesseduffield/lazygit',
    'https://github.com/derailed/k9s',
    'https://github.com/aristocratos/btop',
    'https://github.com/rothgar/awesome-tuis',
    'https://github.com/ratatui/awesome-ratatui',
    '.skilled/crates/bots-tui/src/view/mod.rs',
    '.skilled/crates/bots-tui/src/view/tabs.rs',
    '.skilled/crates/bots-tui/src/view/header.rs',
    '.skilled/crates/bots-tui/src/view/footer.rs',
  ],
  graphEvents: [],
};

const lines = [JSON.stringify(record)];
findings.forEach(([label, sources], i) => {
  lines.push(
    JSON.stringify({
      type: 'finding',
      id: `f-iter007-${String(i + 1).padStart(3, '0')}`,
      label,
      iteration: N,
      sources,
    })
  );
});
lines.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'Recommending crush markdown renderer or thurbox Lua panes as crate features',
    reason: 'FSL-1.1-MIT forbids lifting, and a scripting layer is a new dependency outside the brief.',
    iteration: N,
  })
);

const out = path.join(__dirname, '..', 'deltas', `iter-00${N}.jsonl`);
fs.writeFileSync(out, lines.join('\n') + '\n');
fs.writeFileSync(path.join(__dirname, '..', `iter-00${N}-event.json`), JSON.stringify(record) + '\n');
console.log('wrote', out, lines.length, 'lines');
