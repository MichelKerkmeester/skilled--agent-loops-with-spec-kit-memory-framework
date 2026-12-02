# Style survey: bots-tui view and state

Read-only survey of the production lines that decide how the terminal app looks.
Every line number below was read with `sed -n` in this session and re-checked against the quoted value.
Production stops at each file's `mod tests` line: panes.rs 1993, mod.rs 503, overlay.rs 416, footer.rs 214, header.rs 146, banner.rs 88, tabs.rs 66, state.rs 3977.
The `Today's value` column quotes the source verbatim, so its punctuation is the source's and not this report's.
`src/theme.rs` is out of scope for this survey. Where a row names `theme.rule()`, `theme.focus_mark()`, `theme.marker()` or `theme.colors()`, the value behind it lives there.

Row counts: panes.rs 207, mod.rs 55, overlay.rs 48, footer.rs 13, header.rs 20, banner.rs 8, tabs.rs 11, state.rs 27. Total 389.

Kind uses the eight names the brief lists, plus `separator` for the 22 rows whose value is a separator literal, since the brief names a separator literal as a thing to capture. The spread is size 84, spacing 82, text 79, glyph 67, colour 36, separator 22, weight 10, align 6, border 3.

## src/view/panes.rs

| Line | Function | Kind | Today's value | Proposed role name |
| --- | --- | --- | --- | --- |
| 36 | `WIDE (const)` | size | `const WIDE: u16 = 120;` | `wide_breakpoint` |
| 39 | `DETAIL_BAND (const)` | size | `const DETAIL_BAND: u16 = 48;` | `detail_band` |
| 42 | `DETAIL_WIDTH (const)` | size | `const DETAIL_WIDTH: usize = 47;` | `detail_width` |
| 45 | `EXPIRED_NOTE (const)` | text | `const EXPIRED_NOTE: &str = "Expired items stay listed and cannot be answered.";` | `expired_note` |
| 48 | `ROUTINE_LINES (const)` | size | `const ROUTINE_LINES: usize = 4;` | `routine_lines` |
| 52 | `ROUTINE_EMPTY_LINES (const)` | spacing | `"  No routine yet.",` | `empty_indent` |
| 53 | `ROUTINE_EMPTY_LINES (const)` | spacing | `"  A routine is the four-part block in a BOT.md: what it does,",` | `empty_indent` |
| 54 | `ROUTINE_EMPTY_LINES (const)` | spacing | `"  when it starts, whether it acts or tells, and when it is done.",` | `empty_indent` |
| 58 | `CHAT_ERROR_NOTE (const)` | spacing | `const CHAT_ERROR_NOTE: &str = "  No messages yet. The last read failed.";` | `empty_indent` |
| 61 | `CHAT_NO_BOTS (const)` | spacing | `const CHAT_NO_BOTS: &str = "  No bots installed.";` | `empty_indent` |
| 64 | `CHAT_NO_BOT (const)` | spacing | `const CHAT_NO_BOT: &str = "  No bot chosen. Press b to choose one.";` | `empty_indent` |
| 67 | `CHAT_EMPTY_NOTE (const)` | spacing | `const CHAT_EMPTY_NOTE: &str = "  No messages yet.";` | `empty_indent` |
| 70 | `PICKER_NOTE (const)` | spacing | `const PICKER_NOTE: &str = "  The bot you pick is the default bot of its own conversation.";` | `empty_indent` |
| 73 | `STALE_NOTE (const)` | spacing | `const STALE_NOTE: &str = "  Messages from the last successful read stay on screen.";` | `empty_indent` |
| 77 | `ACTIVITY (const)` | text | `name: "Activity",` | `pane_title` |
| 83 | `INBOX (const)` | text | `name: "Inbox",` | `pane_title` |
| 89 | `ROUTINES (const)` | text | `name: "Routines",` | `pane_title` |
| 95 | `ACTIVITY_EMPTY_LINES (const)` | spacing | `"  No activity yet.",` | `empty_indent` |
| 96 | `ACTIVITY_EMPTY_LINES (const)` | spacing | `"  A run appears here once a bot has run.",` | `empty_indent` |
| 101 | `INBOX_EMPTY_LINES (const)` | spacing | `"  No open or expired items.",` | `empty_indent` |
| 102 | `INBOX_EMPTY_LINES (const)` | spacing | `"  A bot that needs an answer appears here.",` | `empty_indent` |
| 106 | `FIRST_RUN_TITLE (const)` | separator | `const FIRST_RUN_TITLE: &str = "First run \u{b7} no bot in this repository yet";` | `title_separator` |
| 109 | `ERROR_NOTE (const)` | spacing | `const ERROR_NOTE: &str = "  No rows yet. The last read failed.";` | `empty_indent` |
| 112 | `NO_ROW_SELECTED (const)` | text | `const NO_ROW_SELECTED: &str = "No row selected.";` | `detail_empty_note` |
| 176 | `clip` | glyph | `let ellipsis = if ascii { "..." } else { "\u{2026}" };` | `ellipsis` |
| 208 | `clip_spans` | glyph | `let ellipsis = if ascii { "..." } else { "\u{2026}" };` | `ellipsis` |
| 244 | `pad` | spacing | `let fill = width.saturating_sub(UnicodeWidthStr::width(text)).max(1);` | `column_gap` |
| 252 | `instant` | glyph | `return "?".to_string();` | `unknown_mark` |
| 264 | `age` | glyph | `None => "?".to_string(),` | `unknown_mark` |
| 270 | `field` | size | `format!("{key:<9} {}", printable(value))` | `detail_label_width` |
| 276 | `count` | text | `format!("1 {one}")` | `count_singular` |
| 278 | `count` | text | `format!("{n} {many}")` | `count_plural` |
| 284 | `geometry` | size | `let wide = area.width >= WIDE;` | `wide_breakpoint` |
| 286 | `geometry` | size | `area.width.saturating_sub(DETAIL_BAND)` | `detail_band` |
| 292 | `geometry` | size | `area.y.saturating_add(2),` | `list_top` |
| 294 | `geometry` | size | `area.height.saturating_sub(2),` | `list_height` |
| 298 | `geometry` | size | `let width = area.width.saturating_sub(list_width).saturating_sub(1);` | `rule_column` |
| 302 | `geometry` | size | `column.saturating_add(1),` | `rule_column` |
| 315 | `geometry` | size | `visible: usize::from(area.height.saturating_sub(2)),` | `list_height` |
| 349 | `paint` | size | `let taken = rows + if framed { 2 } else { 0 };` | `composer_rows` |
| 353 | `paint` | size | `.saturating_sub(u16::from(framed));` | `composer_rows` |
| 370 | `paint` | size | `Rect::new(area.x, area.y, g.list.width, 1),` | `title_row` |
| 375 | `paint` | glyph | `let rule = if theme.ascii { "\|" } else { "\u{2502}" };` | `rule_glyph` |
| 380 | `paint` | colour | `cell.set_style(Style::default().fg(colors.dim));` | `rule_colour` |
| 395 | `paint` | size | `let height = u16::try_from(lines.len()).unwrap_or(u16::MAX).max(1);` | `composer_rows` |
| 430 | `loading_body` | glyph | `let ellipsis = if theme.ascii { "..." } else { "\u{2026}" };` | `ellipsis` |
| 432 | `loading_body` | spacing | `let line = format!("  Loading{ellipsis}  bots {verb} --json");` | `loading_line` |
| 447 | `error_body` | size | `let text = clip(&printable(first), g.width.saturating_sub(2), theme.ascii);` | `error_indent` |
| 451 | `error_body` | spacing | `Line::from(format!("  {text}")),` | `error_indent` |
| 452 | `error_body` | spacing | `Line::from(""),` | `blank_row` |
| 463 | `stale_title` | separator | `"{} \u{b7} {}",` | `title_separator` |
| 476 | `filtered_title` | separator | `format!("{title} \u{b7} filter {}", printable(filter))` | `title_separator` |
| 483 | `filter_miss_body` | spacing | `let line = format!("  Nothing matches {}.", printable(filter));` | `empty_indent` |
| 486 | `filter_miss_body` | text | `Line::from(clip("Detail", DETAIL_WIDTH, theme.ascii)),` | `detail_heading` |
| 487 | `filter_miss_body` | spacing | `Line::from(""),` | `blank_row` |
| 488 | `filter_miss_body` | text | `Line::from(clip(NO_ROW_SELECTED, DETAIL_WIDTH, theme.ascii)),` | `detail_empty_note` |
| 544 | `activity_pane` | separator | `"{} \u{b7} {} \u{b7} {}",` | `title_separator` |
| 546 | `activity_pane` | text | `count(kept.len(), "group", "groups"),` | `count_noun` |
| 547 | `activity_pane` | text | `count(rows, "row", "rows")` | `count_noun` |
| 577 | `activity_empty_body` | text | `Line::from(clip("Detail", DETAIL_WIDTH, theme.ascii)),` | `detail_heading` |
| 578 | `activity_empty_body` | spacing | `Line::from(""),` | `blank_row` |
| 579 | `activity_empty_body` | text | `Line::from(clip(NO_ROW_SELECTED, DETAIL_WIDTH, theme.ascii)),` | `detail_empty_note` |
| 596 | `first_run_body` | spacing | `Some(_) => format!("  {ok} status index   built"),` | `first_run_column` |
| 597 | `first_run_body` | spacing | `None => format!("  {miss} status index   not built yet: bots status --rebuild builds it"),` | `first_run_column` |
| 601 | `first_run_body` | spacing | `format!("  {ok} bots CLI       answered the status read"),` | `first_run_column` |
| 603 | `first_run_body` | spacing | `format!("  {miss} bot            none installed: /bots:create writes the first one"),` | `first_run_column` |
| 605 | `first_run_body` | spacing | `"  bots setup sets up this repository and its first bot.".to_string(),` | `empty_indent` |
| 606 | `first_run_body` | spacing | `"  The tabs fill in once a bot is installed.".to_string(),` | `empty_indent` |
| 613 | `first_run_body` | text | `Line::from(clip("Detail", DETAIL_WIDTH, theme.ascii)),` | `detail_heading` |
| 614 | `first_run_body` | spacing | `Line::from(""),` | `blank_row` |
| 615 | `first_run_body` | text | `Line::from(clip(NO_ROW_SELECTED, DETAIL_WIDTH, theme.ascii)),` | `detail_empty_note` |
| 618 | `first_run_body` | text | `title: Line::from(clip(FIRST_RUN_TITLE, g.width, theme.ascii)),` | `first_run_title` |
| 646 | `activity_body` | size | `let group_len = 1 + group.rows.len();` | `group_title_row` |
| 656 | `activity_body` | text | `vec![Span::raw(printable(&group.title))],` | `group_title` |
| 678 | `activity_body` | size | `Some(row) => activity_detail(row, DETAIL_WIDTH, ascii),` | `detail_width` |
| 722 | `state_word` | text | `"missing".to_string()` | `missing_word` |
| 731 | `activity_time` | text | `RunState::Working => "now".to_string(),` | `now_word` |
| 751 | `activity_row_line` | colour | `let mut mark = Style::default().fg(state_color(&colors, &row.state));` | `state_mark` |
| 752 | `activity_row_line` | colour | `let mut text = Style::default();` | `row_text` |
| 755 | `activity_row_line` | weight | `mark = mark.add_modifier(Modifier::REVERSED);` | `selected_row` |
| 756 | `activity_row_line` | weight | `text = text.add_modifier(Modifier::REVERSED);` | `selected_row` |
| 759 | `activity_row_line` | glyph | `format!("{} ", theme.focus_mark())` | `focus_mark` |
| 761 | `activity_row_line` | spacing | `"  ".to_string()` | `focus_gutter` |
| 764 | `activity_row_line` | spacing | `" {}{}{}",` | `row_lead` |
| 765 | `activity_row_line` | size | `pad(&printable(&row.bot_id), 17),` | `bot_column` |
| 766 | `activity_row_line` | size | `pad(&state_word(row), 12),` | `state_column` |
| 772 | `activity_row_line` | glyph | `Span::styled(theme.marker(&row.state), mark),` | `state_marker` |
| 784 | `activity_detail` | glyph | `let actor = row.actor.as_deref().unwrap_or("-");` | `absent_mark` |
| 785 | `activity_detail` | glyph | `let run_id = row.run_id.as_deref().unwrap_or("-");` | `absent_mark` |
| 794 | `activity_detail` | text | `let mut lines = vec![Line::from(clip("Detail", width, ascii)), Line::from("")];` | `detail_heading` |
| 808 | `answered_word` | text | `Outcome::Approved => "approved",` | `outcome_word` |
| 809 | `answered_word` | text | `Outcome::Denied => "denied",` | `outcome_word` |
| 810 | `answered_word` | text | `Outcome::Answered => "answered",` | `outcome_word` |
| 866 | `inbox_pane` | separator | `&format!("{} \u{b7} {open} open \u{b7} {expired} expired", pane.name),` | `title_separator` |
| 913 | `inbox_body` | size | `let total = items.len() + if expired > 0 { 2 } else { 0 };` | `expired_note_rows` |
| 922 | `inbox_body` | spacing | `lines.push(Line::from(""));` | `blank_row` |
| 924 | `inbox_body` | text | `lines.push(Line::from(clip(EXPIRED_NOTE, g.width, ascii)));` | `expired_note` |
| 947 | `inbox_row_line` | colour | `text = text.fg(colors.dim).add_modifier(Modifier::DIM);` | `muted_row` |
| 950 | `inbox_row_line` | weight | `text = text.add_modifier(Modifier::REVERSED);` | `selected_row` |
| 953 | `inbox_row_line` | colour | `Style::default().fg(colors.needs_you)` | `needs_you` |
| 958 | `inbox_row_line` | weight | `gutter = gutter.add_modifier(Modifier::REVERSED);` | `selected_row` |
| 960 | `inbox_row_line` | glyph | `let focus = if is_selected { theme.focus_mark() } else { " " };` | `focus_mark` |
| 961 | `inbox_row_line` | glyph | `let mark = if open { "!" } else { " " };` | `needs_you_mark` |
| 963 | `inbox_row_line` | spacing | `" {}{}{}{}",` | `row_lead` |
| 964 | `inbox_row_line` | size | `pad(&printable(&item.bot_id), 17),` | `bot_column` |
| 965 | `inbox_row_line` | size | `pad(&item_word(state, item), 9),` | `state_column` |
| 966 | `inbox_row_line` | size | `pad(&item_time(state, item), 9),` | `time_column` |
| 971 | `inbox_row_line` | spacing | `Span::styled(format!("  {focus} "), text),` | `focus_gutter` |
| 983 | `inbox_detail` | text | `let kind = item.kind.as_deref().unwrap_or("decision");` | `default_kind` |
| 987 | `inbox_detail` | text | `"none".to_string()` | `none_word` |
| 989 | `inbox_detail` | separator | `item.options.join(", ")` | `option_separator` |
| 1000 | `inbox_detail` | text | `let mut lines = vec![Line::from(clip("Detail", width, ascii)), Line::from("")];` | `detail_heading` |
| 1006 | `inbox_detail` | separator | `let value = format!("kind {} \u{b7} rung {}", grant.kind, grant.rung);` | `grant_line` |
| 1009 | `inbox_detail` | spacing | `lines.push(Line::from(""));` | `blank_row` |
| 1012 | `inbox_detail` | text | `"Enter opens the overlay."` | `detail_hint` |
| 1014 | `inbox_detail` | text | `"Enter shows it is no longer open."` | `detail_hint` |
| 1023 | `routine_start` | glyph | `return "-".to_string();` | `absent_mark` |
| 1036 | `routine_sentence` | spacing | `"    starts  {} \u{b7} does {}",` | `routine_indent` |
| 1041 | `routine_sentence` | glyph | `line.push_str(&format!(" \u{b7} until \"{}\"", printable(until)));` | `until_quote` |
| 1051 | `routine_state_line` | glyph | `.map_or_else(\|\| "-".to_string(), instant);` | `absent_mark` |
| 1055 | `routine_state_line` | glyph | `.map_or_else(\|\| "-".to_string(), \|run\| printable(&run.outcome));` | `absent_mark` |
| 1057 | `routine_state_line` | spacing | `"    state   {} \u{b7} streak {} \u{b7} next {next} \u{b7} last {last}",` | `routine_indent` |
| 1077 | `routine_line` | weight | `style = style.add_modifier(Modifier::REVERSED);` | `selected_row` |
| 1079 | `routine_line` | glyph | `let focus = if is_selected { theme.focus_mark() } else { " " };` | `focus_mark` |
| 1082 | `routine_line` | spacing | `format!("  {focus} {}", printable(&routine.bot_id.0)),` | `focus_gutter` |
| 1091 | `routine_line` | spacing | `_ => Line::from(""),` | `blank_row` |
| 1098 | `routines_detail` | glyph | `let until = routine.until.as_deref().unwrap_or("-");` | `absent_mark` |
| 1102 | `routines_detail` | glyph | `.map_or_else(\|\| "-".to_string(), instant);` | `absent_mark` |
| 1107 | `routines_detail` | glyph | `.map_or_else(\|\| "-".to_string(), instant);` | `absent_mark` |
| 1109 | `routines_detail` | glyph | `\|\| "-".to_string(),` | `absent_mark` |
| 1110 | `routines_detail` | spacing | `\|run\| format!("{} {}", printable(&run.run_id), printable(&run.outcome)),` | `inline_gap` |
| 1113 | `routines_detail` | glyph | `\|\| "-".to_string(),` | `absent_mark` |
| 1118 | `routines_detail` | glyph | `.map_or_else(\|\| "-".to_string(), instant);` | `absent_mark` |
| 1122 | `routines_detail` | glyph | `.map_or_else(\|\| "-".to_string(), printable);` | `absent_mark` |
| 1123 | `routines_detail` | spacing | `format!("{scheduled} {class}")` | `inline_gap` |
| 1129 | `routines_detail` | glyph | `.map_or_else(\|\| "-".to_string(), \|missed\| missed.count.to_string());` | `absent_mark` |
| 1144 | `routines_detail` | text | `let mut lines = vec![Line::from(clip("Detail", width, ascii)), Line::from("")];` | `detail_heading` |
| 1241 | `clock` | text | `format!("{:02}:{:02}", minutes / 60, minutes % 60)` | `clock_label` |
| 1243 | `clock` | glyph | `None => "?".to_string(),` | `unknown_mark` |
| 1249 | `chat_field` | size | `format!("{key:<13} {}", printable(value))` | `chat_label_width` |
| 1259 | `chat_file` | text | `format!("conversations/{}.jsonl", bot.0)` | `conversation_path` |
| 1292 | `chat_title` | separator | `return "Chat \u{b7} choose a bot".to_string();` | `title_separator` |
| 1295 | `chat_title` | text | `return "Chat".to_string();` | `pane_title` |
| 1298 | `chat_title` | separator | `return format!("Chat \u{b7} {}", printable(&bot.0));` | `title_separator` |
| 1301 | `chat_title` | separator | `"Chat \u{b7} {} \u{b7} {}",` | `title_separator` |
| 1307 | `chat_title` | glyph | `" \u{b7} sending{ellipsis} {}",` | `sending_suffix` |
| 1313 | `chat_title` | separator | `title.push_str(&format!(" \u{b7} {}", header::stale_label(state.now, at)));` | `title_separator` |
| 1327 | `chat_picker_row` | glyph | `format!("{} {name}", theme.focus_mark()),` | `focus_mark` |
| 1328 | `chat_picker_row` | weight | `Style::default().add_modifier(Modifier::REVERSED),` | `selected_row` |
| 1334 | `chat_picker_row` | spacing | `Line::from(clip(&format!("  {name}"), width, theme.ascii))` | `focus_gutter` |
| 1350 | `chat_picker_conversation_row` | spacing | `format!("  {} {name}", theme.focus_mark()),` | `conversation_indent` |
| 1351 | `chat_picker_conversation_row` | weight | `Style::default().add_modifier(Modifier::REVERSED),` | `selected_row` |
| 1357 | `chat_picker_conversation_row` | spacing | `Line::from(clip(&format!("    {name}"), width, theme.ascii))` | `conversation_indent` |
| 1399 | `chat_picker_lines` | size | `let (visible, note) = if list_rows >= 3 {` | `picker_note_rows` |
| 1400 | `chat_picker_lines` | size | `(list_rows - 2, true)` | `picker_note_rows` |
| 1414 | `chat_picker_lines` | spacing | `lines.push(Line::from(""));` | `blank_row` |
| 1415 | `chat_picker_lines` | text | `lines.push(Line::from(clip(PICKER_NOTE, width, ascii)));` | `picker_note` |
| 1424 | `chat_label` | spacing | `return Line::from("");` | `blank_row` |
| 1430 | `chat_label` | glyph | `"  {} \u{2192} {} \u{b7} {at}",` | `human_label` |
| 1435 | `chat_label` | separator | `text.push_str(" \u{b7} no reply yet");` | `no_reply_suffix` |
| 1452 | `chat_label` | colour | `Style::default().fg(state_color(&colors, &state_word)),` | `state_mark` |
| 1455 | `chat_label` | separator | `format!(" {} \u{b7} {at}", printable(&message.bot_id)),` | `bot_label` |
| 1456 | `chat_label` | colour | `Style::default(),` | `row_text` |
| 1465 | `chat_label` | glyph | `"? {} \u{b7} {} \u{b7} {at}",` | `unknown_label` |
| 1484 | `chat_line` | glyph | `let ellipsis = if ascii { "..." } else { "\u{2026}" };` | `ellipsis` |
| 1488 | `chat_line` | glyph | `"  \u{2191} {} \u{b7} PgUp",` | `earlier_marker` |
| 1514 | `chat_line` | colour | `Style::default().fg(state_color(&colors, &RunState::Working)),` | `state_mark` |
| 1518 | `chat_line` | glyph | `" {} \u{b7} working{ellipsis} {}",` | `working_line` |
| 1522 | `chat_line` | colour | `Style::default(),` | `row_text` |
| 1540 | `newer_marker` | glyph | `"  \u{2193} {} \u{b7} PgDn",` | `newer_marker` |
| 1546 | `newer_marker` | glyph | `let short = format!("  \u{2193} {n} newer \u{b7} PgDn");` | `newer_marker` |
| 1550 | `newer_marker` | glyph | `format!("  \u{2193} {n}")` | `newer_marker` |
| 1560 | `chat_hint` | text | `"Enter sends",` | `composer_hint` |
| 1561 | `chat_hint` | colour | `Style::default().fg(theme.colors().dim),` | `muted` |
| 1582 | `chat_composer` | glyph | `"> ".to_string()` | `composer_prompt` |
| 1584 | `chat_composer` | glyph | `format!("[{}] > ", printable(&bot.0))` | `composer_prompt` |
| 1587 | `chat_composer` | text | `let line = Line::from(clip(&format!("{prefix}(Enter to type)"), width, ascii));` | `composer_idle` |
| 1602 | `chat_composer` | glyph | `let lead = if index == 0 { "> " } else { "  " };` | `composer_prompt` |
| 1612 | `chat_composer` | size | `let caret = (caret_row.saturating_sub(start), 2 + column);` | `composer_prompt_width` |
| 1650 | `chat_bare_composer` | size | `let room = width.saturating_sub(lead);` | `composer_prompt_width` |
| 1662 | `chat_bare_composer` | size | `let room = room.saturating_sub(4).max(1);` | `hidden_count_width` |
| 1671 | `chat_bare_composer` | glyph | `let field = format!("+{hidden}");` | `hidden_count` |
| 1674 | `chat_bare_composer` | size | `let pad_to = width.saturating_sub(4);` | `hidden_count_width` |
| 1678 | `chat_bare_composer` | size | `if field_width < 4 {` | `hidden_count_width` |
| 1679 | `chat_bare_composer` | size | `text.push_str(&" ".repeat(4 - field_width));` | `hidden_count_width` |
| 1699 | `chat_rule` | glyph | `text.push_str(glyph);` | `rule_glyph` |
| 1700 | `chat_rule` | glyph | `text.push_str(glyph);` | `rule_glyph` |
| 1701 | `chat_rule` | spacing | `text.push(' ');` | `rule_title_gap` |
| 1702 | `chat_rule` | text | `text.push_str(title);` | `rule_title` |
| 1703 | `chat_rule` | spacing | `text.push(' ');` | `rule_title_gap` |
| 1706 | `chat_rule` | glyph | `("^", "v")` | `scroll_arrow` |
| 1708 | `chat_rule` | glyph | `("\u{2191}", "\u{2193}")` | `scroll_arrow` |
| 1712 | `chat_rule` | spacing | `Some(n) => format!(" {arrow}{n} {glyph}"),` | `rule_tail` |
| 1716 | `chat_rule` | glyph | `text.push_str(&glyph.repeat(width.saturating_sub(used)));` | `rule_glyph` |
| 1720 | `chat_rule` | colour | `Style::default().fg(color),` | `rule_colour` |
| 1734 | `chat_composer_block` | colour | `colors.accent` | `composer_active` |
| 1736 | `chat_composer_block` | colour | `colors.dim` | `composer_idle_colour` |
| 1785 | `chat_detail` | text | `let mut lines = vec![Line::from(clip("Detail", width, ascii)), Line::from("")];` | `detail_heading` |
| 1893 | `chat_pane` | glyph | `let ellipsis = if ascii { "..." } else { "\u{2026}" };` | `ellipsis` |
| 1923 | `chat_pane` | spacing | `"  Loading{ellipsis}  bots chat {} --transcript --json",` | `loading_line` |
| 1936 | `chat_pane` | size | `let text = clip(&printable(first), g.width.saturating_sub(2), ascii);` | `error_indent` |
| 1937 | `chat_pane` | spacing | `lines.push(Line::from(format!("  {text}")));` | `error_indent` |
| 1938 | `chat_pane` | spacing | `lines.push(Line::from(""));` | `blank_row` |
| 1944 | `chat_pane` | spacing | `"  Press Enter, type a line and press Enter to send it to {}.",` | `empty_indent` |
| 1951 | `chat_pane` | spacing | `lines.push(Line::from(""));` | `blank_row` |
| 1958 | `chat_pane` | spacing | `lines.push(Line::from(""));` | `blank_row` |
| 1965 | `chat_pane` | spacing | `lines.push(Line::from(""));` | `blank_row` |

## src/view/mod.rs

| Line | Function | Kind | Today's value | Proposed role name |
| --- | --- | --- | --- | --- |
| 34 | `MIN_COLS (const)` | size | `pub const MIN_COLS: u16 = 24;` | `min_cols` |
| 37 | `MIN_ROWS (const)` | size | `pub const MIN_ROWS: u16 = 8;` | `min_rows` |
| 40 | `TOO_SMALL (const)` | text | `pub const TOO_SMALL: &str = "Too small · Ctrl+D exit";` | `too_small_line` |
| 84 | `bands` | size | `header: Rect::new(area.x, area.y, area.width, 1),` | `header_band` |
| 85 | `bands` | size | `tabs: Rect::new(area.x, area.y.saturating_add(1), area.width, 1),` | `tabs_band` |
| 86 | `bands` | size | `rule: Rect::new(area.x, area.y.saturating_add(2), area.width, 1),` | `rule_band` |
| 91 | `bands` | size | `h.saturating_sub(7),` | `body_band` |
| 95 | `bands` | size | `area.y.saturating_add(h.saturating_sub(4)),` | `banner_band` |
| 101 | `bands` | size | `area.y.saturating_add(h.saturating_sub(3)),` | `status_band` |
| 107 | `bands` | size | `area.y.saturating_add(h.saturating_sub(2)),` | `footer_band` |
| 109 | `bands` | size | `h.min(2),` | `footer_band` |
| 123 | `palette_rect` | size | `let width = body.width.saturating_sub(2).min(100);` | `panel_width` |
| 124 | `palette_rect` | align | `body.width.saturating_sub(width) / 2` | `panel_centre` |
| 131 | `palette_inner` | spacing | `.padding(Padding::horizontal(1))` | `panel_padding` |
| 158 | `confirm_text` | text | `"Send bots {} -- {}? Nothing is sent before Enter or y.",` | `confirm_line` |
| 163 | `confirm_text` | spacing | `format!("confirm  {line}")` | `confirm_label` |
| 171 | `confirm_view` | size | `Rect::new(body.x, body.y, body.width, body.height.saturating_add(2))` | `confirm_view_height` |
| 184 | `confirm_fit` | size | `let visible = usize::from(inner.height).saturating_sub(2);` | `panel_visible_rows` |
| 189 | `confirm_fit` | size | `if usize::from(inner.height) >= 2 + shown + 1 + rows {` | `confirm_fit_rows` |
| 222 | `draw` | size | `let line = Rect::new(area.x, area.y, area.width, area.height.min(1));` | `too_small_row` |
| 238 | `draw_shell` | glyph | `let rule = theme.rule().repeat(usize::from(b.rule.width));` | `rule_glyph` |
| 240 | `draw_shell` | colour | `Paragraph::new(rule).style(Style::default().fg(theme.colors().dim)),` | `rule_colour` |
| 268 | `draw_header` | spacing | `UnicodeWidthStr::width(title.as_str()) + 1 + UnicodeWidthStr::width(flag)` | `header_gap` |
| 282 | `draw_header` | colour | `colors.error` | `error` |
| 284 | `draw_header` | colour | `colors.stale` | `stale` |
| 288 | `draw_header` | colour | `.style(Style::default().fg(color))` | `flag_colour` |
| 289 | `draw_header` | align | `.alignment(Alignment::Right),` | `flag_align` |
| 314 | `draw_tabs` | colour | `let text = Style::default().fg(theme.colors().text);` | `tab_text` |
| 315 | `draw_tabs` | spacing | `let mut spans = vec![Span::styled(" ", text)];` | `tab_lead` |
| 318 | `draw_tabs` | spacing | `spans.push(Span::styled(" ", text));` | `tab_gap` |
| 321 | `draw_tabs` | weight | `text.add_modifier(Modifier::REVERSED)` | `active_tab` |
| 336 | `shortened_width` | size | `1 + kept + active.saturating_sub(start)` | `tab_lead` |
| 361 | `ascii_pass` | glyph | `buffer[(next, y)].set_symbol(" ");` | `ascii_fill` |
| 382 | `draw_palette` | text | `0 => " 0 matches ".to_string(),` | `panel_title_count` |
| 383 | `draw_palette` | text | `matches if !armed => format!(" {matches} matches "),` | `panel_title_count` |
| 384 | `draw_palette` | text | `matches => format!(" {} of {} ", palette.selected + 1, matches),` | `panel_title_position` |
| 386 | `draw_palette` | border | `let block = Block::bordered()` | `panel_border` |
| 387 | `draw_palette` | text | `.title(" Commands ")` | `panel_title` |
| 388 | `draw_palette` | align | `.title_top(Line::from(position).right_aligned())` | `panel_title_position` |
| 389 | `draw_palette` | spacing | `.padding(Padding::horizontal(1))` | `panel_padding` |
| 390 | `draw_palette` | colour | `.style(text);` | `panel_text` |
| 392 | `draw_palette` | size | `let visible = (inner.height as usize).saturating_sub(2);` | `panel_visible_rows` |
| 405 | `draw_palette` | glyph | `Line::from(format!("/{}", crate::theme::printable(&palette.filter))),` | `filter_prompt` |
| 406 | `draw_palette` | spacing | `Line::from(""),` | `blank_row` |
| 412 | `draw_palette` | text | `"Nothing matches {}.",` | `empty_match_line` |
| 423 | `draw_palette` | size | `"{} {:<9}{}",` | `entry_name_width` |
| 428 | `draw_palette` | weight | `text.add_modifier(Modifier::REVERSED),` | `selected_row` |
| 433 | `draw_palette` | spacing | `"  {:<9}{}",` | `entry_indent` |
| 443 | `draw_palette` | spacing | `lines.push(Line::from(""));` | `blank_row` |
| 479 | `draw_help` | border | `let mut block = Block::bordered()` | `panel_border` |
| 480 | `draw_help` | text | `.title(format!(" {} ", crate::state::help_title(state)))` | `panel_title` |
| 481 | `draw_help` | spacing | `.padding(Padding::horizontal(1))` | `panel_padding` |
| 482 | `draw_help` | colour | `.style(Style::default().fg(theme.colors().text));` | `panel_text` |
| 485 | `draw_help` | glyph | `block = block.title_top(Line::from(format!(" \u{2191}{above} ")).right_aligned());` | `scroll_up_mark` |
| 488 | `draw_help` | glyph | `block = block.title_bottom(Line::from(format!(" \u{2193}{below} ")).right_aligned());` | `scroll_down_mark` |

## src/view/overlay.rs

| Line | Function | Kind | Today's value | Proposed role name |
| --- | --- | --- | --- | --- |
| 28 | `LABEL_WIDTH (const)` | size | `pub const LABEL_WIDTH: usize = 9;` | `label_width` |
| 31 | `MARK (const)` | glyph | `const MARK: &str = "\u{276f} ";` | `cursor_mark` |
| 55 | `field` | size | `format!("{key:<9}{value}")` | `label_width` |
| 60 | `overlay_rect` | size | `let width = body.width.saturating_sub(2).min(100);` | `panel_width` |
| 61 | `overlay_rect` | size | `let height = body.height.min(17);` | `panel_height` |
| 62 | `overlay_rect` | align | `body.width.saturating_sub(width) / 2` | `panel_centre` |
| 65 | `overlay_rect` | align | `.saturating_add(body.height.saturating_sub(height) / 2);` | `panel_centre` |
| 72 | `status_text` | text | `Phase::Idle => "ready".to_string(),` | `status_ready` |
| 73 | `status_text` | separator | `Phase::Typing => "typing \u{b7} single-key shortcuts paused".to_string(),` | `status_typing` |
| 74 | `status_text` | glyph | `Phase::Sending => "sending\u{2026}  keys locked".to_string(),` | `status_sending` |
| 76 | `status_text` | text | `Phase::Gone => "This item is no longer open. Esc closes.".to_string(),` | `status_gone` |
| 94 | `grant_confirm_text` | text | `"Approve this and stop asking for {} from {} until {}?",` | `grant_confirm_line` |
| 109 | `answer_value` | size | `let budget = width.saturating_sub(LABEL_WIDTH + 2);` | `answer_budget` |
| 114 | `answer_value` | size | `let column = 2 + UnicodeWidthStr::width(before.as_str());` | `answer_mark_width` |
| 115 | `answer_value` | glyph | `return (format!("> {text}"), column);` | `answer_prompt` |
| 119 | `answer_value` | size | `let column = 2 + UnicodeWidthStr::width(tail.as_str());` | `answer_mark_width` |
| 120 | `answer_value` | glyph | `return (format!("> {tail}"), column);` | `answer_prompt` |
| 127 | `answer_value` | glyph | `(format!("> {tail}{rest}"), 2 + kept)` | `answer_prompt` |
| 168 | `view_size` | size | `usize::from(rect.width.saturating_sub(4)),` | `panel_inner_width` |
| 169 | `view_size` | size | `usize::from(rect.height.saturating_sub(3)),` | `panel_inner_height` |
| 216 | `content_rows` | spacing | `lines.push(String::new());` | `blank_row` |
| 218 | `content_rows` | spacing | `lines.push(String::new());` | `blank_row` |
| 225 | `content_rows` | spacing | `let indent = 2 + number_width + 2;` | `option_indent` |
| 232 | `content_rows` | glyph | `lines.push(format!("  {:>number_width$}. {piece}", index + 1));` | `option_number` |
| 234 | `content_rows` | spacing | `lines.push(format!("{}{piece}", " ".repeat(indent)));` | `option_indent` |
| 243 | `content_rows` | spacing | `lines.push(String::new());` | `blank_row` |
| 249 | `content_rows` | separator | `"kind {} \u{b7} rung {}",` | `grant_line` |
| 259 | `content_rows` | spacing | `lines.push(String::new());` | `blank_row` |
| 260 | `content_rows` | text | `lines.extend(wrap(&format!("Re-run: {rerun}"), width));` | `rerun_line` |
| 265 | `content_rows` | spacing | `lines.push(String::new());` | `blank_row` |
| 272 | `content_rows` | spacing | `lines.push(String::new());` | `blank_row` |
| 282 | `gone_options` | text | `return field("options", "none");` | `none_word` |
| 289 | `gone_options` | separator | `field("options", &joined.join(", "))` | `option_separator` |
| 295 | `mark_line` | size | `let rest: String = line.chars().skip(2).collect();` | `cursor_mark_width` |
| 296 | `mark_line` | glyph | `*line = format!("{MARK}{rest}");` | `cursor_mark` |
| 312 | `head` | separator | `"{} \u{b7} {} \u{b7} {}",` | `head_separator` |
| 329 | `draw` | colour | `colors.dim` | `sending_dim` |
| 331 | `draw` | colour | `colors.text` | `panel_text` |
| 333 | `draw` | colour | `let style = Style::default().fg(base);` | `panel_text` |
| 345 | `draw` | text | `" Approval "` | `panel_title` |
| 347 | `draw` | text | `" Question "` | `panel_title` |
| 349 | `draw` | border | `let mut block = Block::bordered()` | `panel_border` |
| 351 | `draw` | spacing | `.padding(Padding::horizontal(1))` | `panel_padding` |
| 354 | `draw` | glyph | `block = block.title_top(Line::from(format!(" \u{2191}{hidden_above} ")).right_aligned());` | `scroll_up_mark` |
| 357 | `draw` | glyph | `block = block.title_bottom(Line::from(format!(" \u{2193}{hidden_below} ")).right_aligned());` | `scroll_down_mark` |
| 381 | `draw` | separator | `field("status", "waiting for Enter \u{b7} nothing is written yet")` | `status_confirming` |
| 386 | `draw` | colour | `Style::default().fg(colors.error)` | `error` |
| 401 | `draw` | size | `.saturating_add(u16::try_from(LABEL_WIDTH + column).unwrap_or(u16::MAX));` | `label_width` |

## src/view/footer.rs

| Line | Function | Kind | Today's value | Proposed role name |
| --- | --- | --- | --- | --- |
| 27 | `SEPARATOR (const)` | separator | `pub const SEPARATOR: &str = " \u{b7} ";` | `footer_separator` |
| 71 | `drawn_width` | separator | `.join(SEPARATOR);` | `footer_separator` |
| 95 | `key_line` | separator | `.join(SEPARATOR)` | `footer_separator` |
| 119 | `status_text` | text | `"{} working{SEPARATOR}read {}",` | `status_line` |
| 152 | `status_row` | text | `format!("{line} Re-run: {rerun}")` | `rerun_suffix` |
| 166 | `status_color` | colour | `return theme.colors().text;` | `status_text_colour` |
| 169 | `status_color` | colour | `Some(line) if crate::state::is_notice(line) => theme.colors().text,` | `status_text_colour` |
| 170 | `status_color` | colour | `Some(_) => theme.colors().error,` | `error` |
| 171 | `status_color` | colour | `None => theme.colors().text,` | `status_text_colour` |
| 181 | `row` | size | `height: area.height.saturating_sub(index).min(1),` | `footer_row_height` |
| 187 | `draw` | colour | `Style::default().fg(theme.colors().text)` | `footer_text` |
| 193 | `draw` | size | `if area.height >= 2 {` | `footer_two_lines` |
| 205 | `draw_status` | colour | `Style::default().fg(status_color(state, theme))` | `status_colour` |

## src/view/header.rs

| Line | Function | Kind | Today's value | Proposed role name |
| --- | --- | --- | --- | --- |
| 28 | `span` | text | `format!("{s}s")` | `age_unit` |
| 30 | `span` | text | `format!("{}m", s / 60)` | `age_unit` |
| 32 | `span` | text | `format!("{}h", s / 3_600)` | `age_unit` |
| 34 | `span` | text | `format!("{}d", s / 86_400)` | `age_unit` |
| 41 | `age_label` | text | `format!("{} ago", span(now - at))` | `age_label` |
| 43 | `age_label` | text | `format!("in {}", span(at - now))` | `age_label` |
| 49 | `stale_label` | text | `format!("stale {}", span(now - last_ok_at))` | `stale_label` |
| 67 | `title` | text | `"1 bot".to_string()` | `bot_count` |
| 69 | `title` | text | `format!("{count} bots")` | `bot_count` |
| 77 | `title` | text | `None => "never".to_string(),` | `never_label` |
| 80 | `title` | glyph | `None => "?".to_string(),` | `unknown_mark` |
| 83 | `title` | glyph | `format!("bots \u{b7} {bots} \u{b7} index {age}")` | `header_title` |
| 90 | `flag` | text | `return Some("status failed".to_string());` | `error_flag` |
| 97 | `flag` | text | `None => Some("stale".to_string()),` | `stale_flag` |
| 116 | `listener_flag` | spacing | `Some(format!("listener down: {}", down.join(", ")))` | `listener_separator` |
| 124 | `draw` | colour | `Style::default().fg(colors.text)` | `header_text` |
| 129 | `draw` | colour | `colors.error` | `error` |
| 131 | `draw` | colour | `colors.stale` | `stale` |
| 135 | `draw` | colour | `Style::default().fg(color)` | `flag_colour` |
| 136 | `draw` | align | `.alignment(Alignment::Right),` | `flag_align` |

## src/view/banner.rs

| Line | Function | Kind | Today's value | Proposed role name |
| --- | --- | --- | --- | --- |
| 43 | `inbox_key` | text | `format!("Alt+{c}")` | `key_label` |
| 44 | `inbox_key` | text | `format!("Ctrl+{}", c.to_uppercase())` | `key_label` |
| 46 | `inbox_key` | glyph | `_ => "?".to_string(),` | `unknown_mark` |
| 49 | `inbox_key` | glyph | `"?".to_string()` | `unknown_mark` |
| 63 | `text` | text | `"pending approval"` | `needs_you_noun` |
| 65 | `text` | text | `"pending approvals"` | `needs_you_noun` |
| 68 | `text` | glyph | `"! {count} {noun} \u{b7} {} \u{2192} inbox",` | `banner_line` |
| 79 | `draw` | colour | `Style::default().fg(theme.colors().needs_you)` | `needs_you` |

## src/view/tabs.rs

| Line | Function | Kind | Today's value | Proposed role name |
| --- | --- | --- | --- | --- |
| 18 | `TABS (const)` | text | `(Tab::Activity, "1 Activity"),` | `tab_label` |
| 19 | `TABS (const)` | text | `(Tab::Inbox, "2 Inbox"),` | `tab_label` |
| 20 | `TABS (const)` | text | `(Tab::Routines, "3 Routines"),` | `tab_label` |
| 21 | `TABS (const)` | text | `(Tab::Chat, "4 Chat"),` | `tab_label` |
| 32 | `segments` | glyph | `format!("[{label}]")` | `active_bracket` |
| 34 | `segments` | spacing | `format!(" {label} ")` | `inactive_pad` |
| 42 | `tab_line` | spacing | `format!(" {}", segments(active).join(" "))` | `tab_lead` |
| 49 | `draw` | colour | `Style::default().fg(theme.colors().text)` | `tab_text` |
| 51 | `draw` | spacing | `Span::styled(" ", text)` | `tab_lead` |
| 54 | `draw` | spacing | `Span::styled(" ", text)` | `tab_gap` |
| 57 | `draw` | weight | `text.add_modifier(Modifier::REVERSED)` | `active_tab` |

## src/state.rs

| Line | Function | Kind | Today's value | Proposed role name |
| --- | --- | --- | --- | --- |
| 853 | `too_small` | size | `self.size.cols < 24 \|\| self.size.rows < 8` | `min_cols` |
| 858 | `body_rows` | size | `usize::from(self.size.rows).saturating_sub(7)` | `body_band` |
| 863 | `page_rows` | size | `self.body_rows().saturating_sub(2).max(1)` | `list_height` |
| 868 | `wide` | size | `self.size.cols >= 120` | `wide_breakpoint` |
| 1235 | `exit_hint_text` | text | `let long = format!("Second {key} quits and drops the unsent draft to {}", bot.0);` | `exit_hint_long` |
| 1239 | `exit_hint_text` | text | `Some(format!("{key} again drops draft"))` | `exit_hint_short` |
| 1242 | `exit_hint_text` | text | `_ => Some(format!("Second {key} quits")),` | `exit_hint_plain` |
| 1431 | `palette_visible` | size | `state.body_rows().saturating_sub(4)` | `panel_visible_rows` |
| 1501 | `help_groups` | text | `let exits = ["Ctrl+D exit", "Ctrl+L redraw", "Ctrl+Z suspend"];` | `exit_labels` |
| 1563 | `help_title` | separator | `format!("Keys \u{b7} {tab} tab")` | `help_title` |
| 1569 | `help_lines` | size | `let width = usize::from(state.size.cols)` | `panel_width` |
| 1570 | `help_lines` | size | `.saturating_sub(2)` | `panel_width` |
| 1571 | `help_lines` | size | `.min(100)` | `panel_width` |
| 1572 | `help_lines` | size | `.saturating_sub(4);` | `panel_padding` |
| 1574 | `help_lines` | size | `let cells = (width.saturating_sub(2) / 24).max(1);` | `help_cell_width` |
| 1581 | `help_lines` | spacing | `let mut row = String::from("  ");` | `help_indent` |
| 1584 | `help_lines` | size | `row.push_str(&" ".repeat(24usize.saturating_sub(UnicodeWidthStr::width(*label))));` | `help_cell_width` |
| 1594 | `help_visible` | size | `state.body_rows().saturating_sub(2)` | `panel_visible_rows` |
| 2940 | `row_label` | glyph | `ListRow::Type => "Type an answer\u{2026}".to_string(),` | `type_row_label` |
| 3534 | `chat_width` | size | `usize::from(state.size.cols).saturating_sub(48)` | `detail_band` |
| 3542 | `chat_composer_framed` | size | `state.body_rows() >= 6` | `composer_framed_rows` |
| 3561 | `chat_window_rows_one_row` | size | `let taken = if chat_composer_framed(state) { 5 } else { 4 };` | `composer_rows` |
| 3562 | `chat_window_rows_one_row` | size | `state.body_rows().saturating_sub(taken).max(1)` | `composer_rows` |
| 3567 | `chat_draft_width` | size | `chat_width(state).saturating_sub(2).max(1)` | `composer_prompt_width` |
| 3581 | `chat_draft_drawn_rows` | size | `chat_draft_rows(state).len().min(5).min(room).max(1)` | `draft_max_rows` |
| 3755 | `chat_text_lines` | spacing | `let budget = width.saturating_sub(4).max(1);` | `message_indent` |
| 3760 | `chat_text_lines` | spacing | `lines.push(format!("    {line}"));` | `message_indent` |

## Duplicates

Values written in more than one place, with every line that writes them.
A line appears under each value it writes, so the groups overlap where one literal carries two roles.

| Value | Written at | Note |
| --- | --- | --- |
| `\u{b7}` middle dot | banner.rs:68, header.rs:83, footer.rs:27, footer.rs:119, overlay.rs:73, overlay.rs:249, overlay.rs:312, overlay.rs:381, panes.rs:106, panes.rs:463, panes.rs:476, panes.rs:544, panes.rs:866, panes.rs:1006, panes.rs:1036, panes.rs:1041, panes.rs:1057, panes.rs:1292, panes.rs:1298, panes.rs:1301, panes.rs:1307, panes.rs:1313, panes.rs:1430, panes.rs:1435, panes.rs:1455, panes.rs:1465, panes.rs:1488, panes.rs:1518, panes.rs:1540, panes.rs:1546, state.rs:1563 | 31 sites. Only footer.rs:27 names it once as `SEPARATOR`, and footer.rs:119 reaches it through that constant. Every other site retypes the escape. |
| `\u{2026}` with `"..."` as the ASCII fallback | panes.rs:176, panes.rs:208, panes.rs:430, panes.rs:1484, panes.rs:1893, overlay.rs:74, state.rs:2940 | The `if ascii` pair is retyped five times in panes.rs. overlay.rs:74 and state.rs:2940 hardcode the Unicode form with no ASCII branch. |
| `\u{2191}` and `\u{2193}` scroll arrows | mod.rs:485, mod.rs:488, overlay.rs:354, overlay.rs:357, panes.rs:1488, panes.rs:1540, panes.rs:1546, panes.rs:1550, panes.rs:1708 | panes.rs:1706 supplies the ASCII pair `("^", "v")` for the same two arrows. The other eight sites have no ASCII branch of their own. |
| `"  "` two-space indent | mod.rs:163, mod.rs:433, overlay.rs:232, panes.rs:52, panes.rs:58, panes.rs:61, panes.rs:64, panes.rs:67, panes.rs:70, panes.rs:73, panes.rs:95, panes.rs:101, panes.rs:109, panes.rs:432, panes.rs:451, panes.rs:483, panes.rs:596, panes.rs:601, panes.rs:605, panes.rs:606, panes.rs:761, panes.rs:971, panes.rs:1082, panes.rs:1334, panes.rs:1350, panes.rs:1923, panes.rs:1937, panes.rs:1944, state.rs:1581 | 29 sites. panes.rs:53, panes.rs:54, panes.rs:96 and panes.rs:102 carry the same indent inside their own array literals. |
| `"    "` four-space indent | panes.rs:1036, panes.rs:1057, panes.rs:1357, state.rs:3760 | Two different meanings share the literal. panes.rs:1036 and panes.rs:1057 align a routine's sub-lines. panes.rs:1357 nests a conversation under its bot. state.rs:3760 indents a message body. |
| blank row `Line::from("")` or `String::new()` | mod.rs:406, mod.rs:443, overlay.rs:216, overlay.rs:218, overlay.rs:243, overlay.rs:259, overlay.rs:265, overlay.rs:272, panes.rs:452, panes.rs:487, panes.rs:578, panes.rs:614, panes.rs:794, panes.rs:922, panes.rs:1000, panes.rs:1009, panes.rs:1091, panes.rs:1144, panes.rs:1414, panes.rs:1424, panes.rs:1785, panes.rs:1938, panes.rs:1951, panes.rs:1958, panes.rs:1965 | 25 sites in two spellings. overlay.rs uses `String::new()` and the view files use `Line::from("")`. |
| `Modifier::REVERSED` | tabs.rs:57, mod.rs:321, mod.rs:428, panes.rs:755, panes.rs:756, panes.rs:950, panes.rs:958, panes.rs:1077, panes.rs:1328, panes.rs:1351 | 10 sites, all meaning the selected or active row. panes.rs:755 and panes.rs:756 apply it twice in one function, once to the mark and once to the text. |
| `theme.focus_mark()` | mod.rs:424, panes.rs:759, panes.rs:960, panes.rs:1079, panes.rs:1327, panes.rs:1350 | 6 sites. panes.rs:960 and panes.rs:1079 pair it with a `" "` fallback in the same expression. |
| `"?"` unknown mark | banner.rs:46, banner.rs:49, header.rs:80, panes.rs:252, panes.rs:264, panes.rs:1243 | 6 sites for one meaning, an unreadable value. |
| `"-"` absent mark | panes.rs:784, panes.rs:785, panes.rs:1023, panes.rs:1051, panes.rs:1055, panes.rs:1098, panes.rs:1102, panes.rs:1107, panes.rs:1109, panes.rs:1113, panes.rs:1118, panes.rs:1122, panes.rs:1129 | 13 sites, all in the detail column builders. |
| `"Detail"` heading | panes.rs:486, panes.rs:577, panes.rs:613, panes.rs:794, panes.rs:1000, panes.rs:1144, panes.rs:1785 | 7 sites, one per detail builder. |
| `DETAIL_WIDTH` 47 | panes.rs:42, panes.rs:488, panes.rs:579, panes.rs:615, panes.rs:678, panes.rs:929, panes.rs:1212, panes.rs:1983 | The constant is named once and read eight times. `DETAIL_BAND` 48 at panes.rs:39 and 48 at state.rs:3534 are a separate pair of the same number. |
| `Block::bordered()` | mod.rs:130, mod.rs:386, mod.rs:479, overlay.rs:349 | 4 sites. Three panels and one inner-rect helper. |
| `Padding::horizontal(1)` | mod.rs:131, mod.rs:389, mod.rs:481, overlay.rs:351 | 4 sites, always beside a `Block::bordered()`. |
| panel width `saturating_sub(2).min(100)` | mod.rs:123, overlay.rs:60, state.rs:1569, state.rs:1570, state.rs:1571 | The same three numbers are written twice as one expression and once split across three lines. |
| right alignment | header.rs:136, mod.rs:289, mod.rs:388, mod.rs:485, mod.rs:488, overlay.rs:354, overlay.rs:357 | Two spellings. header.rs:136 and mod.rs:289 use `Alignment::Right`. The other five use `right_aligned()`. |
| `colors.error` | header.rs:129, mod.rs:282, footer.rs:170, overlay.rs:386 | 4 sites. |
| `colors.stale` | header.rs:131, mod.rs:284 | 2 sites, both in a flag colour branch. |
| `colors.dim` | mod.rs:240, overlay.rs:329, panes.rs:380, panes.rs:947, panes.rs:1561, panes.rs:1736 | 6 sites. panes.rs:947 also adds `Modifier::DIM` on top of the colour. |
| `colors.text` | tabs.rs:49, header.rs:124, footer.rs:166, footer.rs:169, footer.rs:171, footer.rs:187, mod.rs:314, mod.rs:482, overlay.rs:331 | 9 sites. footer.rs:166, footer.rs:169 and footer.rs:171 are three branches of one function that all return the same colour. |
| `colors.needs_you` | banner.rs:79, panes.rs:953 | 2 sites. |
| `pad(..., 17)` bot column | panes.rs:765, panes.rs:964 | 2 sites. |
| `pad(..., 9)` state and time column | panes.rs:965, panes.rs:966 | 2 sites in one function. |
| `{key:<9}` label width | overlay.rs:28, overlay.rs:55, panes.rs:270 | overlay.rs names it `LABEL_WIDTH` and then retypes the 9 in the format string. panes.rs:270 retypes it a third time. |
| `"  Loading{ellipsis}"` loading line | panes.rs:432, panes.rs:1923 | 2 sites with different verbs and flags. |
| `g.width.saturating_sub(2)` error indent | panes.rs:447, panes.rs:1936 | 2 sites, both taking the indent out of the clip width. |
| `"  {text}"` error line | panes.rs:451, panes.rs:1937 | 2 sites. |
| `"none"` | overlay.rs:282, panes.rs:987 | 2 sites for an empty option list. |
| `", "` | header.rs:116, overlay.rs:289, panes.rs:989 | 3 sites joining a list. |
| `"1 {one}"` and `"{n} {many}"` | header.rs:67, header.rs:69, panes.rs:276, panes.rs:278 | The singular and plural pair is written twice. header.rs:67 hardcodes `"1 bot"` and panes.rs:276 takes the noun as an argument. |
| `"stale"` | header.rs:49, header.rs:97 | header.rs:49 builds `"stale {}"` and header.rs:97 writes the bare word for the case where the timestamp does not parse. |
| `"  {focus} "` focus gutter | panes.rs:971, panes.rs:1082 | 2 sites. |
| `"  \u{2191}"` and `"  \u{2193}"` indented arrow | panes.rs:1488, panes.rs:1540, panes.rs:1546, panes.rs:1550 | 4 sites. panes.rs:1546 and panes.rs:1550 are the shortened forms of panes.rs:1540. |
| first-run column gaps | panes.rs:596, panes.rs:597, panes.rs:601, panes.rs:603 | The column is padded by hand with three and seven spaces rather than by a width. |
| empty-note constants | panes.rs:52, panes.rs:53, panes.rs:54, panes.rs:58, panes.rs:61, panes.rs:64, panes.rs:67, panes.rs:70, panes.rs:73, panes.rs:95, panes.rs:96, panes.rs:101, panes.rs:102, panes.rs:109 | 14 constants that each carry the two-space indent inside the literal. |
| picker indent | panes.rs:1334, panes.rs:1350 | 2 sites. |
| focus gutter | panes.rs:761, panes.rs:971, panes.rs:1082 | 3 sites. panes.rs:761 writes the gutter as a bare `"  "` and the other two fold it into a format string. |
| sending double space | overlay.rs:74 | The only site that puts two spaces after an ellipsis. |
| confirm label | mod.rs:163 | The only site that puts two spaces after a word label. |
| palette entry indent | mod.rs:433 | The only site that indents a palette entry. |
| option indent | overlay.rs:232 | The only site that indents a numbered option. |
| help indent | state.rs:1581 | The only site that indents a help row. |
| message indent | state.rs:3760 | The only site that indents a message body. |
| routine indent | panes.rs:1036, panes.rs:1057 | 2 sites. |
| conversation indent | panes.rs:1350, panes.rs:1357 | 2 sites, one marked and one not. |
| error indent | panes.rs:451, panes.rs:1937 | 2 sites. |
| loading indent | panes.rs:432, panes.rs:1923 | 2 sites. |
| press-enter indent | panes.rs:1944 | The only site that indents the press-enter hint. |
| first-run prose indent | panes.rs:605, panes.rs:606 | 2 sites. |

### Duplicates that are not literal repeats

Three values are duplicated by arithmetic rather than by a shared literal.

- The seven-band split is written twice. mod.rs:91 takes 7 rows off the body and state.rs:858 takes the same 7 off `body_rows`. mod.rs:95, mod.rs:101 and mod.rs:107 take 4, 3 and 2 off the height and state.rs:858 does not restate those.
- The wide breakpoint is written twice. panes.rs:36 sets `WIDE` to 120 and state.rs:868 compares against a bare 120.
- The detail band is written twice. panes.rs:39 sets `DETAIL_BAND` to 48 and state.rs:3534 subtracts a bare 48.
