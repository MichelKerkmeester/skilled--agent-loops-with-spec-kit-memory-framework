// Builds deltas/iter-006.jsonl for iteration 6. Writes only inside the lineage.
const fs = require('fs');
const path = require('path');

const RUN = 'fanout-vibe-1796225077167-4ecsfd';
const N = 6;
const FOCUS =
  'The terminal app survey over the context repos: which terminal interface, chat surface or approval surface in OpenBot-main, OpenGhost-main, OpenMausBot-main, turnstone-main, rakazo-main, buzz-main, hermes-muse-main, openhuman-main and tinychannels-main does something better than the bots-tui crate, and under which licence.';

const findings = [
  ['openhuman-tui is the only ratatui app in the context set: ratatui 0.30 with crossterm 0.29, 8024 lines across src, and it is GPL-3.0, so its patterns may be studied but no code or text may be lifted.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml']],
  ['Its theme is four named themes (System, Dark, Light, Mono) over a nine-role Palette, and Mono sets every role to Color::Reset, so no-colour is a first-class theme rather than a flag threaded through the renderer.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs']],
  ['The Dark palette is #111315 ground, #1b1e22 surface, #e7e9ec text, #a4abb5 muted, #3a424d border, #79a8f2 accent, #7cc99a success, #e7bd68 warning, #f18b8b error; Light is #fafaf9, #ffffff, #20242a, #59616e, #cdd2d9, #245eb5, #267746, #88620d, #b52e3d.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs']],
  ['It enforces the same 24x8 floor as the crate and prints a resize message instead of a broken frame, which corroborates the floor as a shared terminal convention rather than a local choice.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs']],
  ['Its header is a brand at x+1, a Chat button at x+13, then a right-aligned nav computed from area.right() - 39 where each button is label.len() + 2 wide and a button that would overflow is skipped rather than clipped, so the tab bar degrades by dropping its least important item.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs']],
  ['A single rule row sits under the header, a box-drawing dash repeated width - 2 in the border colour, so the header is separated by one line of ink rather than by a blank row.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs']],
  ['Its footer is one row carrying state first and hints second, all in the muted role.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs']],
  ['Its empty state is two lines inset three columns: a bold question and a muted next action, so the empty body names both the reason and the way out.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs']],
  ['A pending approval gets a one-row strip between the transcript and the composer, min(width - 20, 36) wide, and a waiting plan gets its own strip in the same slot, so the approval is visible without opening a modal.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs']],
  ['A Jump to latest button appears at the right of that same strip when the transcript is scrolled, and only at width 40 or more, so the scroll escape hatch is width-gated rather than always drawn.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs']],
  ['The composer is a bordered box whose border is the accent role when focused and the border role otherwise; its bottom row is a context bar of agent, model, Commands at width 64 or more, and Send or Queue plus Stop.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs']],
  ['The composer reserves 30 columns at width 64 or more, 19 while streaming and 10 otherwise, so the least important control drops first as the terminal narrows.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs']],
  ['One overlay system carries 22 kinds including Approvals, PlanReview, Diff, HistorySearch, Themes and ToolDetail, each with a title, rows, a selection, a filter string, a status line and an optional input.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs']],
  ['Activity and thinking entries carry a disclosure prefix, so a tool call folds to one row and expands in place rather than opening a second surface.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs']],
  ['OpenGhost approval card leads with what the step is for in plain words, says what it does to the computer and where, and keeps the command or the changes one click away; the details fold at 14 lines and the open state is remembered across cards.', ['specs/system-skilled-bots/context/OpenGhost-main/approval-card.js']],
  ['OpenGhost ask card caps itself at 4 questions, 4 options and a 24-character header, drops the model own Other option because the card has its own free-text line, and strips a model-written recommended mark into the card own mark, so the model cannot write the card chrome.', ['specs/system-skilled-bots/context/OpenGhost-main/ask-card.js']],
  ['OpenGhost turns the composer itself into the ask card while the agent waits and restores it once answered, leaving a short record in the chat, so the question occupies the place the answer will be typed rather than covering the conversation.', ['specs/system-skilled-bots/context/OpenGhost-main/ask-card.js']],
  ['turnstone gates colour on NO_COLOR and isatty() at import time, so every colour constant is an empty string when off and the colour-free path is the same code path rather than a second renderer.', ['specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py']],
  ['turnstone show_controls renders C0 controls as Control Pictures, DEL as U+2421 and a lone surrogate as U+FFFD, applied before the client adds its own colour, so model or tool text cannot rewrite the approval card or leave the terminal in a hidden-text mode.', ['specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py']],
  ['turnstone approval prompt is Allow label? [y/n/a(lways), optional message], a batch is one prompt naming the count and labels, and EOF is refused as unanswered while Ctrl-C is the person no.', ['specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py']],
  ['turnstone prints a one-line strip of active background workstreams, each symbol, index, name and label joined by two spaces, so background work is a strip rather than a pane.', ['specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py']],
  ['turnstone brackets its readline prompt SGR with \\001 and \\002, so the line editor computes the prompt width correctly and the cursor lands where the operator types.', ['specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py']],
  ['turnstone tabs have a lifecycle rule: resume opens a saved workstream in a tab of its own or switches to the tab that already has it, new starts one with the current tab settings, and a tab closes only once closing it loses nothing.', ['specs/system-skilled-bots/context/turnstone-main/tests/test_cli_tabs.py']],
  ['OpenBot terminal block folds output to its last 4 lines with a more row, and names the outcome in nine words each with a tone: Running, Computer starting, Stopped: too long, Exit 0, Exit N, Blocked, Declined, Done by you, Did not run.', ['specs/system-skilled-bots/context/OpenBot-main/app/src/components/computer/terminal-block.tsx']],
  ['OpenBot approval card names the tool as app/tool and the target as a human phrase such as click on example.com, and the same decision appears in two places: the card in the conversation and the row on the Bot page.', ['specs/system-skilled-bots/context/OpenBot-main/app/tests/approval-words.test.tsx']],
  ['rakazo approval card never blocks the chat: the operator keeps talking to the bot and answers the card whenever ready, and a notification says a bot is waiting.', ['specs/system-skilled-bots/context/rakazo-main/docs/approvals.md']],
  ['rakazo card offers Allow once, Always allow this tool or site, and Deny, where Deny means the bot does not do it and carries on, and a blocked action is refused without a card in every mode.', ['specs/system-skilled-bots/context/rakazo-main/docs/approvals.md']],
  ['rakazo expires a card from an unattended run after 30 minutes by default while a card from a chat someone is in stays open until answered, so the card lifetime follows whether anyone is present.', ['specs/system-skilled-bots/context/rakazo-main/docs/approvals.md']],
  ['tinychannels console channel is stdin and stdout with no rendered surface, hermes-muse dashboard is a plugin manifest plus a dist bundle, buzz admin surface is a Vite web app, and OpenMausBot ask preview is a web page, so none of the four contributes a terminal pattern.', ['specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-runtime/src/cli.rs']],
  ['Terminal translation: the crate overlay is modal and covers the body, while both openhuman-tui and rakazo keep the decision visible without covering the conversation, so the crate approval surface is the outlier among the apps studied.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs', 'specs/system-skilled-bots/context/rakazo-main/docs/approvals.md']],
  ['Terminal translation: openhuman-tui right-aligned, overflow-skipping nav is the terminal form of Orca tab bar and answers the header complaint without a new key, because the tabs are drawn from the same Tab list the crate already has.', ['specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs']],
  ['Terminal translation: turnstone show_controls is the one pattern in the survey the crate lacks entirely and that a chat surface cannot safely omit, because a bot tool output is untrusted text drawn on the same grid as the approval card.', ['specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py']],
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
  newInfoRatio: 0.94,
  noveltyJustification:
    'All 32 findings are new to this lineage: 29 are first reads of the nine context repos and 3 are first-time terminal translations of them.',
  keyQuestions: [FOCUS],
  answeredQuestions: [FOCUS],
  ruledOut: [
    'Reading buzz-main, hermes-muse-main, rakazo-main app code and OpenMausBot-main React surfaces for terminal patterns: none ships a terminal renderer.',
    'Treating openhuman-tui as a source of code: it is GPL-3.0, so only its patterns are usable.',
    'Proposing openhuman-tui four-theme model as a new crate feature: it collides with child 005 theme override contract.',
  ],
  focusTrack: 'terminal-survey',
  edgeCase: 'ambiguous-input',
  toolsUsed: ['Read', 'Bash', 'Grep'],
  sourcesQueried: [
    'specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml',
    'specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs',
    'specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs',
    'specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs',
    'specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/viewport.rs',
    'specs/system-skilled-bots/context/OpenGhost-main/approval-card.js',
    'specs/system-skilled-bots/context/OpenGhost-main/ask-card.js',
    'specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py',
    'specs/system-skilled-bots/context/turnstone-main/turnstone/ui/spinner.py',
    'specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py',
    'specs/system-skilled-bots/context/turnstone-main/tests/test_cli_tabs.py',
    'specs/system-skilled-bots/context/OpenBot-main/app/src/components/computer/terminal-block.tsx',
    'specs/system-skilled-bots/context/OpenBot-main/app/src/components/computer/terminal-theme.ts',
    'specs/system-skilled-bots/context/OpenBot-main/app/tests/approval-words.test.tsx',
    'specs/system-skilled-bots/context/rakazo-main/docs/approvals.md',
    'specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-runtime/src/cli.rs',
    'specs/system-skilled-bots/context/hermes-muse-main/dashboard/manifest.json',
    'specs/system-skilled-bots/context/buzz-main/admin-web/package.json',
    'specs/system-skilled-bots/context/OpenMausBot-main/computer-ask-preview.html',
  ],
  graphEvents: [],
};

const lines = [JSON.stringify(record)];
findings.forEach(([label, sources], i) => {
  lines.push(
    JSON.stringify({
      type: 'finding',
      id: `f-iter006-${String(i + 1).padStart(3, '0')}`,
      label,
      iteration: N,
      sources,
    })
  );
});
lines.push(
  JSON.stringify({
    type: 'ruled_out',
    direction:
      'Reading buzz-main, hermes-muse-main, rakazo-main app code and OpenMausBot-main React surfaces for terminal patterns',
    reason: 'None of the four ships a terminal renderer; only rakazo docs/approvals.md carries a usable contract.',
    iteration: N,
  })
);

const out = path.join(__dirname, '..', 'deltas', `iter-00${N}.jsonl`);
fs.writeFileSync(out, lines.join('\n') + '\n');
fs.writeFileSync(path.join(__dirname, '..', `iter-00${N}-event.json`), JSON.stringify(record) + '\n');
console.log('wrote', out, lines.length, 'lines');
