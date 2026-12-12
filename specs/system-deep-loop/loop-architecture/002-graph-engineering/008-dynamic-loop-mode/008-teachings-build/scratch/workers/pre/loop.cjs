// ───────────────────────────────────────────────────────────────────
// MODULE: Loop contract checker
// ───────────────────────────────────────────────────────────────────
'use strict';

const fs = require('node:fs');
const path = require('node:path');
const childProcess = require('node:child_process');

const EXPECTED_COLUMNS = ['id', 'after', 'executor', 'mutates', 'evidence bar', 'verify'];
const ID_PATTERN = /^[a-z0-9][a-z0-9-]*$/;
const CAP_PATTERN = /\b(one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|\d+)\s+(rounds?|rotations?|cycles?|passes?|generations?)\b/i;
// Keep this exit wording in step with the goal lint.
const LOOP_EXIT_PATTERN = /\bno[- ]progress\b|\bstall(?:s|ed)?\b|\bfollow-?ups?\b|\b(?:stops?|halts?) and (?:asks?|escalates?|reports?)\b|\bremaining findings (?:go|are reported|are recorded)\b|\bthe review stops\b/iu;
const NUMBER_WORDS = Object.freeze({
  one: 1,
  two: 2,
  three: 3,
  four: 4,
  five: 5,
  six: 6,
  seven: 7,
  eight: 8,
  nine: 9,
  ten: 10,
  eleven: 11,
  twelve: 12,
});

class UsageError extends Error {
  constructor(message) {
    super(message);
    this.name = 'UsageError';
  }
}

function addError(errors, message) {
  if (!errors.includes(message)) {
    errors.push(message);
  }
}

function splitMarkdownRow(line) {
  let text = line.trim();
  if (text.startsWith('|')) {
    text = text.slice(1);
  }
  if (text.endsWith('|') && !text.endsWith('\\|')) {
    text = text.slice(0, -1);
  }

  const cells = [];
  let cell = '';
  for (let index = 0; index < text.length; index += 1) {
    const character = text[index];
    if (character === '\\' && text[index + 1] === '|') {
      cell += '|';
      index += 1;
    } else if (character === '|') {
      cells.push(cell.trim());
      cell = '';
    } else {
      cell += character;
    }
  }
  cells.push(cell.trim());
  return cells;
}

function maskQuotedText(text) {
  return String(text).replace(/`[^`]*`/g, ' ').replace(/"[^"]*"/g, ' ');
}

function findDecisionLoopRows(goalText) {
  const lines = goalText.split(/\r?\n/);
  const headingIndex = lines.findIndex((line) => /^#{1,6}\s+(?:\d+\.\s*)?Decisions\s*$/i.test(line.trim()));
  if (headingIndex < 0) {
    return [];
  }

  const headingLevel = lines[headingIndex].trim().match(/^#+/)[0].length;
  let endIndex = lines.length;
  for (let index = headingIndex + 1; index < lines.length; index += 1) {
    const nextHeading = lines[index].trim().match(/^(#+)\s+/);
    if (nextHeading && nextHeading[1].length <= headingLevel) {
      endIndex = index;
      break;
    }
  }

  const rows = [];
  const section = lines.slice(headingIndex + 1, endIndex).join('\n');
  for (const block of collectPipeBlocks(section)) {
    const tableRows = block.map(splitMarkdownRow);
    const separatorIndex = tableRows.findIndex((cells, index) => index > 0 && cells.length > 1 && cells.every(isSeparatorCell));
    if (separatorIndex < 1) {
      continue;
    }
    for (const cells of tableRows.slice(separatorIndex + 1)) {
      const text = cells.join(' | ');
      if (/\bLoop\s*:\s*(?:list|rotation|graph)\b/i.test(maskQuotedText(text))) {
        rows.push({ cells, text });
      }
    }
  }
  return rows;
}

function parseGoal(goalText) {
  const errors = [];
  const loopRows = findDecisionLoopRows(goalText);
  if (loopRows.length === 0) {
    addError(errors, 'goal.md Decisions table has no Loop row declaring list, rotation or graph');
    return { shape: null, cap: null, errors };
  }
  if (loopRows.length > 1) {
    addError(errors, 'goal.md Decisions table must contain only one Loop row');
  }

  const row = maskQuotedText(loopRows[0].text);
  const shapeMatch = /\bLoop\s*:\s*(list|rotation|graph)\b/i.exec(row);
  if (!shapeMatch) {
    addError(errors, 'goal.md Loop row must declare list, rotation or graph');
    return { shape: null, cap: null, errors };
  }

  const shape = shapeMatch[1].toLowerCase();
  const capMatch = CAP_PATTERN.exec(row);
  let cap = null;
  if (!capMatch) {
    addError(errors, 'goal.md Loop row must include a cap before rounds, rotations, cycles, passes or generations');
  } else {
    const rawCap = capMatch[1].toLowerCase();
    cap = Object.prototype.hasOwnProperty.call(NUMBER_WORDS, rawCap) ? NUMBER_WORDS[rawCap] : Number(rawCap);
    if (!Number.isFinite(cap)) {
      addError(errors, 'goal.md Loop row cap must be a finite number');
      cap = null;
    }
  }

  if (!LOOP_EXIT_PATTERN.test(row)) {
    addError(errors, 'goal.md Loop row must name a no-progress exit');
  }

  return { shape, cap, errors };
}

function collectPipeBlocks(text) {
  const blocks = [];
  let current = [];
  for (const line of text.split(/\r?\n/)) {
    if (line.includes('|')) {
      current.push(line);
    } else if (current.length > 0) {
      blocks.push(current);
      current = [];
    }
  }
  if (current.length > 0) {
    blocks.push(current);
  }
  return blocks;
}

function normalizeHeaderCell(cell) {
  return cell.trim();
}

function isSeparatorCell(cell) {
  return /^:?-{3,}:?$/.test(cell.trim());
}

function parseRepeatLine(line, errors) {
  const match = /^\s*repeat:\s*(.*?)\s+over(?:\s+(.*?))?\s*$/i.exec(line);
  if (!match) {
    addError(errors, 'loop.md repeat line must use the form repeat: <id>, <id> over <area>, <area>');
    return null;
  }

  const items = match[1].split(',').map((item) => item.trim());
  const areas = (match[2] || '').split(',').map((area) => area.trim()).filter((area) => area.length > 0);
  if (items.some((item) => item.length === 0)) {
    addError(errors, 'loop.md repeat line must name at least one non-empty item id');
  }
  if (areas.length === 0) {
    addError(errors, 'loop.md repeat line must name a non-empty area list');
  }
  return { items, areas };
}

function detectCycle(items) {
  const firstItemById = new Map();
  for (const item of items) {
    if (!firstItemById.has(item.id)) {
      firstItemById.set(item.id, item);
    }
  }

  const state = new Map();
  let hasCycle = false;
  function visit(id) {
    state.set(id, 1);
    const item = firstItemById.get(id);
    for (const dependency of item.after) {
      if (!firstItemById.has(dependency)) {
        continue;
      }
      if (state.get(dependency) === 1) {
        hasCycle = true;
      } else if (state.get(dependency) !== 2) {
        visit(dependency);
      }
    }
    state.set(id, 2);
  }

  for (const id of firstItemById.keys()) {
    if (state.get(id) === undefined) {
      visit(id);
    }
  }
  return hasCycle;
}

function parseLoop(loopText) {
  const errors = [];
  const tableBlocks = collectPipeBlocks(loopText);
  if (tableBlocks.length === 0) {
    addError(errors, 'loop.md must contain one six-column markdown table');
    return { items: [], repeat: null, hasRepeatLine: false, errors };
  }
  if (tableBlocks.length > 1) {
    addError(errors, 'loop.md must contain exactly one markdown table');
  }

  const rows = tableBlocks[0].map(splitMarkdownRow);
  const header = rows[0] || [];
  const normalizedHeader = header.map(normalizeHeaderCell);
  const hasExpectedColumns = normalizedHeader.length === EXPECTED_COLUMNS.length
    && EXPECTED_COLUMNS.every((column, index) => normalizedHeader[index] === column);
  if (!hasExpectedColumns) {
    addError(errors, 'loop.md table columns must be exactly id, after, executor, mutates, evidence bar, verify in that order');
  }

  const separator = rows[1] || [];
  const hasSeparator = separator.length === EXPECTED_COLUMNS.length && separator.every(isSeparatorCell);
  if (!hasSeparator) {
    addError(errors, 'loop.md table must have a six-column markdown separator row');
  }

  const items = [];
  const dataRows = rows.slice(hasSeparator ? 2 : 1);
  for (const cells of dataRows) {
    if (cells.length !== EXPECTED_COLUMNS.length) {
      addError(errors, 'each loop.md table row must contain six columns');
      continue;
    }

    const [id, afterCell, executor, mutatesCell, evidenceBar, verify] = cells;
    if (!ID_PATTERN.test(id)) {
      addError(errors, 'loop.md item id "' + id + '" must match ^[a-z0-9][a-z0-9-]*$');
    }
    if (executor.trim().length === 0) {
      addError(errors, 'loop.md item "' + id + '" has an empty executor');
    }
    if (mutatesCell !== 'yes' && mutatesCell !== 'no') {
      addError(errors, 'loop.md item "' + id + '" mutates value must be yes or no');
    }
    if (evidenceBar.trim().length === 0) {
      addError(errors, 'loop.md item "' + id + '" has an empty evidence bar');
    }
    if (verify.trim().length === 0) {
      addError(errors, 'loop.md item "' + id + '" has an empty verify value');
    }

    let after = [];
    if (afterCell.trim().length > 0) {
      after = afterCell.split(',').map((dependency) => dependency.trim());
      if (after.some((dependency) => dependency.length === 0)) {
        addError(errors, 'loop.md item "' + id + '" has an empty after id');
        after = after.filter((dependency) => dependency.length > 0);
      }
    }

    items.push({
      id,
      after,
      executor: executor.trim(),
      mutates: mutatesCell === 'yes',
      evidenceBar: evidenceBar.trim(),
      verify: verify.trim(),
    });
  }

  const ids = new Set();
  for (const item of items) {
    if (ids.has(item.id)) {
      addError(errors, 'loop.md item id "' + item.id + '" is duplicated');
    }
    ids.add(item.id);
  }
  for (const item of items) {
    for (const dependency of item.after) {
      if (!ids.has(dependency)) {
        addError(errors, 'loop.md item "' + item.id + '" has unknown after id "' + dependency + '"');
      }
    }
  }
  if (detectCycle(items)) {
    addError(errors, 'loop.md after edges must not form a cycle');
  }

  const repeatLines = loopText.split(/\r?\n/).filter((line) => /^\s*repeat\b/i.test(line));
  const hasRepeatLine = repeatLines.length > 0;
  let repeat = null;
  if (repeatLines.length > 1) {
    addError(errors, 'loop.md may contain only one repeat line');
  }
  if (repeatLines.length > 0) {
    repeat = parseRepeatLine(repeatLines[0], errors);
    if (repeat) {
      for (const id of repeat.items) {
        if (!ids.has(id)) {
          addError(errors, 'loop.md repeat line names unknown item id "' + id + '"');
        }
      }
    }
  }

  return { items, repeat, hasRepeatLine, errors };
}

function checkPacket(packetDir) {
  if (typeof packetDir !== 'string' || packetDir.trim().length === 0) {
    throw new UsageError('missing --packet directory');
  }

  const resolvedDir = path.resolve(packetDir);
  let directoryStat;
  try {
    directoryStat = fs.statSync(resolvedDir);
  } catch (error) {
    throw new UsageError('packet directory not found');
  }
  if (!directoryStat.isDirectory()) {
    throw new UsageError('packet path is not a directory');
  }

  const contents = {};
  for (const filename of ['goal.md', 'loop.md']) {
    const filePath = path.join(resolvedDir, filename);
    try {
      const fileStat = fs.statSync(filePath);
      if (!fileStat.isFile()) {
        throw new UsageError('packet is missing ' + filename);
      }
      contents[filename] = fs.readFileSync(filePath, 'utf8');
    } catch (error) {
      if (error instanceof UsageError) {
        throw error;
      }
      throw new UsageError('packet is missing or cannot read ' + filename);
    }
  }

  const goal = parseGoal(contents['goal.md']);
  const loop = parseLoop(contents['loop.md']);
  const errors = [...goal.errors, ...loop.errors];

  if (goal.shape === 'list') {
    if (loop.items.some((item) => item.after.length > 0)) {
      addError(errors, 'list shape does not allow after edges');
    }
    if (loop.hasRepeatLine) {
      addError(errors, 'list shape does not allow a repeat line');
    }
  } else if (goal.shape === 'rotation') {
    if (!loop.hasRepeatLine) {
      addError(errors, 'rotation shape requires a repeat line');
    }
  } else if (goal.shape === 'graph') {
    if (!loop.items.some((item) => item.after.length > 0)) {
      addError(errors, 'graph shape requires at least one after edge');
    }
    if (loop.hasRepeatLine) {
      addError(errors, 'graph shape does not allow a repeat line');
    }
  }

  if (errors.length > 0) {
    return { ok: false, errors };
  }

  return {
    ok: true,
    shape: goal.shape,
    cap: goal.cap,
    items: loop.items,
    repeat: loop.repeat,
  };
}

function printResult(result) {
  process.stdout.write(JSON.stringify(result) + '\n');
}

class RefusalError extends Error {
  constructor(message) {
    super(message);
    this.name = 'RefusalError';
  }
}

function parseRunnerArgs(command, argv) {
  const allowed = new Set(['--packet']);
  const required = ['packet'];
  if (command === 'record') {
    for (const flag of ['--item', '--status', '--area', '--verify-cmd', '--exit', '--p0', '--p1', '--fixed', '--old-cmd', '--reason', '--new-cmd', '--note', '--diff-read']) {
      allowed.add(flag);
    }
    required.push('item', 'status');
  }

  const values = {};
  for (let index = 0; index < argv.length; index += 1) {
    const flag = argv[index];
    if (!allowed.has(flag) || Object.prototype.hasOwnProperty.call(values, flag)) {
      throw new UsageError('usage: ' + command + ' --packet <dir>' + (command === 'record' ? ' --item <id> --status <verified|failed|repaired> [options]' : ''));
    }
    if (flag === '--diff-read') {
      values[flag] = true;
      continue;
    }
    if (index + 1 >= argv.length || argv[index + 1].startsWith('--')) {
      throw new UsageError('missing value for ' + flag);
    }
    values[flag] = argv[index + 1];
    index += 1;
  }

  const options = {
    packet: values['--packet'] || null,
    item: values['--item'] || null,
    status: values['--status'] || null,
    area: values['--area'],
    verifyCmd: values['--verify-cmd'],
    exit: undefined,
    diffRead: values['--diff-read'] === true,
    p0: undefined,
    p1: undefined,
    fixed: undefined,
    oldCmd: values['--old-cmd'],
    reason: values['--reason'],
    newCmd: values['--new-cmd'],
    note: values['--note'] === undefined ? null : values['--note'],
  };

  for (const name of required) {
    if (options[name] === null) {
      throw new UsageError('missing --' + name + (name === 'packet' ? ' directory' : ' value'));
    }
  }
  if (command === 'record' && !['verified', 'failed', 'repaired'].includes(options.status)) {
    throw new UsageError('--status must be verified, failed or repaired');
  }

  for (const [flag, key] of [['--exit', 'exit'], ['--p0', 'p0'], ['--p1', 'p1'], ['--fixed', 'fixed']]) {
    if (values[flag] !== undefined) {
      if (!/^-?\d+$/.test(values[flag])) {
        throw new UsageError(flag + ' must be an integer');
      }
      const number = Number(values[flag]);
      if (!Number.isSafeInteger(number) || (key !== 'exit' && number < 0)) {
        throw new UsageError(flag + ' is outside the supported range');
      }
      options[key] = number;
    }
  }

  return options;
}

function resolveBinding(packetDir) {
  const resolvedDir = path.resolve(packetDir);
  try {
    const repositoryRoot = path.resolve(childProcess.execFileSync('git', ['rev-parse', '--show-toplevel'], {
      cwd: resolvedDir,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
    }).trim());
    const relativeDir = path.relative(repositoryRoot, fs.realpathSync(resolvedDir)).split(path.sep).join('/');
    return {
      packet_path: relativeDir || '.',
      worktree: repositoryRoot,
    };
  } catch (error) {
    // When Git lookup fails, both binding values use the resolved packet directory.
    return {
      packet_path: resolvedDir,
      worktree: resolvedDir,
    };
  }
}

function readState(packetDir, binding) {
  const statePath = path.join(path.resolve(packetDir), 'loop-state.jsonl');
  let contents = '';
  try {
    if (fs.existsSync(statePath)) {
      contents = fs.readFileSync(statePath, 'utf8');
    }
  } catch (error) {
    throw new RefusalError('unable to read loop-state.jsonl');
  }

  const rows = [];
  const lines = contents.split(/\r?\n/);
  for (let index = 0; index < lines.length; index += 1) {
    if (lines[index].trim().length === 0) continue;
    let row;
    try {
      row = JSON.parse(lines[index]);
    } catch (error) {
      throw new RefusalError('loop-state.jsonl contains invalid JSON on line ' + (index + 1));
    }
    if (!row || row.packet_path !== binding.packet_path || row.worktree !== binding.worktree) {
      throw new RefusalError('loop-state.jsonl is bound to a different packet or worktree');
    }
    rows.push(row);
  }
  return { rows, statePath };
}

// A hand-edited or copied state file can end without a newline; appending then
// merges two JSON objects into one invalid line.
function ensureTrailingNewline(statePath) {
  if (!fs.existsSync(statePath)) return;
  const existing = fs.readFileSync(statePath, 'utf8');
  if (existing.length > 0 && !existing.endsWith('\n')) {
    fs.appendFileSync(statePath, '\n', 'utf8');
  }
}

function latestRowsByItem(rows) {
  const latest = new Map();
  for (const row of rows) {
    latest.set(row.item, row);
  }
  return latest;
}

function latestUnitRow(rows, itemId, area, round) {
  let latest = null;
  for (const row of rows) {
    if (row.item === itemId && row.area === area && (round === undefined || row.round === round)) {
      latest = row;
    }
  }
  return latest;
}

function repeatItemSet(contract) {
  return new Set(contract.repeat ? contract.repeat.items : []);
}

function isRepeatUnitDone(rows, itemId, area, round) {
  const row = latestUnitRow(rows, itemId, area, round);
  return Boolean(row && row.status === 'verified');
}

function isRoundComplete(contract, rows, round) {
  return contract.repeat.items.every((itemId) => contract.repeat.areas.every((area) => isRepeatUnitDone(rows, itemId, area, round)));
}

function completedRounds(contract, rows) {
  if (contract.shape !== 'rotation' || !contract.repeat) return 0;
  let maximumRound = 0;
  for (const row of rows) {
    if (Number.isInteger(row.round) && row.round > maximumRound) maximumRound = row.round;
  }
  let completed = 0;
  while (completed < maximumRound && isRoundComplete(contract, rows, completed + 1)) {
    completed += 1;
  }
  return completed;
}

function countValue(value) {
  return Number.isFinite(value) && value >= 0 ? value : 0;
}

function roundFindings(contract, rows, round) {
  let p0 = 0;
  let p1 = 0;
  let fixed = 0;
  const repeatSet = repeatItemSet(contract);
  const latestNonRepeatRows = latestRowsByItem(rows.filter((row) => row.round === round));
  const rowsToCount = [];
  for (const itemId of contract.repeat.items) {
    for (const area of contract.repeat.areas) {
      rowsToCount.push(latestUnitRow(rows, itemId, area, round));
    }
  }
  for (const item of contract.items) {
    if (!repeatSet.has(item.id)) {
      rowsToCount.push(latestNonRepeatRows.get(item.id));
    }
  }
  for (const row of rowsToCount) {
    const findings = row && row.findings;
    p0 += countValue(findings && findings.p0);
    p1 += countValue(findings && findings.p1);
    fixed += countValue(findings && findings.fixed);
  }
  return { p0, p1, fixed };
}

function isNonRepeatDone(latestByItem, itemId) {
  const row = latestByItem.get(itemId);
  return Boolean(row && row.status === 'verified');
}

function getStatus(contract, rows) {
  const latestByItem = latestRowsByItem(rows);
  const repeatSet = repeatItemSet(contract);
  const failedItem = contract.items.find((item) => {
    if (repeatSet.has(item.id)) {
      return contract.repeat.areas.some((area) => {
        const row = latestUnitRow(rows, item.id, area);
        return row && row.status === 'failed';
      });
    }
    const row = latestByItem.get(item.id);
    return row && row.status === 'failed';
  });
  const completed = completedRounds(contract, rows);
  const round = contract.shape === 'rotation' ? completed + 1 : 1;
  let stop = 'continue';
  let reason = 'work remains';

  if (failedItem) {
    stop = 'blocked';
    reason = 'latest row for ' + failedItem.id + ' is failed';
  } else if (contract.shape === 'rotation') {
    const findings = completed > 0 ? roundFindings(contract, rows, completed) : null;
    if (findings && findings.p0 + findings.p1 === 0) {
      stop = 'done';
      reason = 'the last completed round has no open findings';
    } else if (findings && findings.fixed === 0 && findings.p0 + findings.p1 > 0) {
      stop = 'no_progress';
      reason = 'the last completed round left findings and fixed none';
    } else if (completed >= contract.cap) {
      stop = 'capped';
      reason = 'the completed round count reached the cap';
    }
  } else if (contract.shape !== 'rotation' && contract.items.every((item) => isNonRepeatDone(latestByItem, item.id))) {
    stop = 'done';
    reason = 'every item is verified';
  }

  const totalUnits = contract.shape === 'rotation'
    ? contract.items.filter((item) => !repeatSet.has(item.id)).length + contract.repeat.items.length * contract.repeat.areas.length
    : contract.items.length;
  const progressRound = contract.shape === 'rotation' && stop !== 'continue' && stop !== 'blocked' && completed > 0
    ? completed
    : round;
  let doneUnits = 0;
  for (const item of contract.items) {
    if (repeatSet.has(item.id)) {
      if (contract.repeat.areas.every((area) => isRepeatUnitDone(rows, item.id, area, progressRound))) {
        doneUnits += contract.repeat.areas.length;
      } else {
        doneUnits += contract.repeat.areas.filter((area) => isRepeatUnitDone(rows, item.id, area, progressRound)).length;
      }
    } else if (isNonRepeatDone(latestByItem, item.id)) {
      doneUnits += 1;
    }
  }

  return {
    shape: contract.shape,
    cap: contract.cap,
    round,
    items_done: doneUnits,
    items_total: totalUnits,
    stop,
    reason,
    completedRounds: completed,
  };
}

function dependencyIsDone(contract, rows, dependencyId, round, area) {
  if (!repeatItemSet(contract).has(dependencyId)) {
    return isNonRepeatDone(latestRowsByItem(rows), dependencyId);
  }
  // Repeat units complete per area, so the dependency is read in the active area.
  return isRepeatUnitDone(rows, dependencyId, area, round);
}

function getReadyItems(contract, rows, status) {
  if (status.stop !== 'continue') return [];
  const latestByItem = latestRowsByItem(rows);
  const repeatSet = repeatItemSet(contract);
  const currentArea = contract.repeat
    ? contract.repeat.areas.find((area) => contract.repeat.items.some((itemId) => !isRepeatUnitDone(rows, itemId, area, status.round)))
    : null;
  const ready = [];

  for (const item of contract.items) {
    let area = null;
    if (repeatSet.has(item.id)) {
      area = currentArea;
      if (area === null || isRepeatUnitDone(rows, item.id, area, status.round)) continue;
    } else if (isNonRepeatDone(latestByItem, item.id)) {
      continue;
    }

    const dependencyArea = area === null ? currentArea : area;
    const dependenciesDone = item.after.every((dependencyId) => dependencyIsDone(contract, rows, dependencyId, status.round, dependencyArea));
    if (!dependenciesDone) continue;
    ready.push({
      id: item.id,
      area,
      mutates: item.mutates,
      executor: item.executor,
      evidence_bar: item.evidenceBar,
      verify: item.verify,
    });
  }

  const firstWriter = ready.find((item) => item.mutates);
  return firstWriter ? [firstWriter] : ready;
}

function validateRecordOptions(contract, options) {
  const item = contract.items.find((candidate) => candidate.id === options.item);
  if (!item) {
    throw new RefusalError('unknown loop item: ' + options.item);
  }

  const isRepeat = Boolean(contract.repeat && contract.repeat.items.includes(item.id));
  if (isRepeat) {
    if (options.area === undefined) {
      throw new RefusalError('repeat item requires --area');
    }
    if (!contract.repeat.areas.includes(options.area)) {
      throw new RefusalError('area is not listed for repeat item ' + item.id);
    }
  } else if (options.area !== undefined) {
    throw new RefusalError('non-repeat item does not accept --area');
  }

  if (options.status === 'verified' && contract.shape === 'rotation' && isRepeat && (
    options.p0 === undefined || options.p1 === undefined || options.fixed === undefined
  )) {
    throw new RefusalError('verified rotation record requires --p0, --p1 and --fixed');
  }
  if (options.status === 'verified' && (!options.verifyCmd || options.exit !== 0)) {
    throw new RefusalError('verified status requires --verify-cmd and --exit 0');
  }
  if (options.status === 'repaired' && (!options.oldCmd || !options.reason || !options.newCmd)) {
    throw new RefusalError('repaired status requires --old-cmd, --reason and --new-cmd');
  }
  return item;
}

function runRunner(command, argv) {
  let options;
  try {
    options = parseRunnerArgs(command, argv);
    const contract = checkPacket(options.packet);
    if (!contract.ok) {
      printResult(contract);
      return 1;
    }

    const binding = resolveBinding(options.packet);
    const { rows, statePath } = readState(options.packet, binding);
    if (command === 'status') {
      const { completedRounds: completed, ...status } = getStatus(contract, rows);
      printResult(status);
      return 0;
    }
    if (command === 'next') {
      const status = getStatus(contract, rows);
      printResult({ round: status.round, ready: getReadyItems(contract, rows, status), stop: status.stop });
      return 0;
    }

    const item = validateRecordOptions(contract, options);
    const status = getStatus(contract, rows);
    const repairProvided = options.oldCmd !== undefined && options.reason !== undefined && options.newCmd !== undefined;
    const findingsProvided = options.p0 !== undefined || options.p1 !== undefined || options.fixed !== undefined;
    const row = {
      ts: new Date().toISOString(),
      packet_path: binding.packet_path,
      worktree: binding.worktree,
      round: status.round,
      item: item.id,
      area: options.area === undefined ? null : options.area,
      status: options.status,
      verify: {
        cmd: options.verifyCmd === undefined ? null : options.verifyCmd,
        exit: options.exit === undefined ? null : options.exit,
        diff_read: options.diffRead,
      },
      findings: findingsProvided ? {
        p0: options.p0 === undefined ? 0 : options.p0,
        p1: options.p1 === undefined ? 0 : options.p1,
        fixed: options.fixed === undefined ? 0 : options.fixed,
      } : null,
      repair: repairProvided ? {
        old_cmd: options.oldCmd,
        reason: options.reason,
        new_cmd: options.newCmd,
      } : null,
      note: options.note,
    };

    ensureTrailingNewline(statePath);
    fs.appendFileSync(statePath, JSON.stringify(row) + '\n', 'utf8');
    printResult(row);
    return 0;
  } catch (error) {
    if (error instanceof UsageError) {
      printResult({ ok: false, errors: [error.message] });
      return 2;
    }
    if (error instanceof RefusalError) {
      printResult({ ok: false, errors: [error.message] });
      return 1;
    }
    printResult({ ok: false, errors: ['unable to run loop ' + command] });
    return 1;
  }
}

function main(args) {
  const argv = Array.isArray(args) ? args : process.argv.slice(2);
  if (['next', 'record', 'status'].includes(argv[0])) {
    return runRunner(argv[0], argv.slice(1));
  }
  if (argv[0] !== 'check') {
    printResult({ ok: false, errors: ['unknown subcommand'] });
    return 2;
  }

  let packetDir = null;
  for (let index = 1; index < argv.length; index += 1) {
    if (argv[index] === '--packet' && packetDir === null && index + 1 < argv.length && !argv[index + 1].startsWith('--')) {
      packetDir = argv[index + 1];
      index += 1;
    } else {
      printResult({ ok: false, errors: ['usage: check --packet <dir>'] });
      return 2;
    }
  }

  if (packetDir === null) {
    printResult({ ok: false, errors: ['missing --packet directory'] });
    return 2;
  }

  try {
    const result = checkPacket(packetDir);
    printResult(result);
    return result.ok ? 0 : 1;
  } catch (error) {
    if (error instanceof UsageError) {
      printResult({ ok: false, errors: [error.message] });
      return 2;
    }
    printResult({ ok: false, errors: ['unable to check packet'] });
    return 1;
  }
}

module.exports = { parseGoal, parseLoop, checkPacket, main };

if (require.main === module) {
  process.exitCode = main(process.argv.slice(2));
}
