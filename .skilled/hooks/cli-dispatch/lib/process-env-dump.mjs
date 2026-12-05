// ───────────────────────────────────────────────────────────────────
// MODULE: Process Environment Dump Rule
// ───────────────────────────────────────────────────────────────────
// Dependency-free check that a shell command would print a process environment.
//
// A key handed to a process through its environment sits in that listing, so a command that
// prints one puts the key in the session transcript. On macOS `pgrep -fl` lists each match with
// its arguments and its environment, which is how an LLM Gateway key once reached a transcript
// with no dotenv file involved. The rule reads command text only and applies to every shell
// command, not just a dispatch. The dispatch engine appends its verdict to `evaluateDispatch`, so
// every runtime preflight that already runs the engine enforces it.
//
// The shell tokenizer below follows the one the dotenv guard uses (`env-secret-guard`), cut down
// to what this rule reads. That guard refuses an agent's edits to its own folder, so the helpers
// cannot be exported from there and are kept here instead.
// ───────────────────────────────────────────────────────────────────

// ─────────────────────────────────────────────────────────────────────────────
// 1. CONSTANTS
// ─────────────────────────────────────────────────────────────────────────────

/** Stands in for a skill name in a verdict, since this rule belongs to no skill. */
export const PROCESS_ENV_DUMP_GUARD = 'env-dump-guard';
export const PROCESS_ENV_DUMP_RULE_ID = 'process-env-dump';

const MAX_SHELL_NESTING = 4;

// Words that run the next word as the program, so `sudo env` is judged as `env`.
const PASS_THROUGH = new Set(['sudo', 'command', 'exec', 'nohup', 'time', 'env', 'xargs']);
// Options of those wrappers that take the following word as their value, so
// `env -u X cmd` skips `X` and still finds `cmd`.
const WRAPPER_VALUE_OPTIONS = {
  sudo: new Set(['-u', '-g', '-C', '-D', '-h', '-p', '-r', '-t', '-T', '-U', '--user', '--group', '--chdir']),
  env: new Set(['-u', '-C', '--unset', '--chdir']),
  xargs: new Set([
    '-I', '-n', '-P', '-L', '-d', '-E', '-s', '-a', '--arg-file', '--max-args', '--max-procs', '--delimiter',
  ]),
  time: new Set(['-f', '-o', '--format', '--output']),
};
const NO_OPTIONS = new Set();
// Words that open a compound command. The program follows them, so
// `if true; then env; fi` runs `env` after `then`.
const SHELL_KEYWORDS = new Set(['if', 'then', 'else', 'elif', 'do', 'while', 'until', '!', '{', '(']);
// Shells whose `-c` argument is a script of its own, judged like the outer line.
const SCRIPT_SHELLS = new Set(['bash', 'sh', 'zsh', 'dash', 'ksh', 'fish']);

// Options of `ps` that take a value, so `ps -p 123 -o etime=` does not read `etime=` as an
// option bundle. BSD-style bundles, written without a dash, carry fewer of them because `u` is
// a format flag there.
const PS_VALUE_OPTIONS = new Set(['o', 'O', 'p', 't', 'u', 'U', 'G', 'g', 'N', 'n']);
const PS_BSD_VALUE_OPTIONS = new Set(['o', 'O', 'p', 't', 'U', 'G']);
// Options of `pgrep` and `pkill` that take a value.
const PGREP_VALUE_OPTIONS = new Set(['F', 'G', 'P', 'U', 'd', 'g', 't', 'u']);
// A path to the kernel's per-process environment file, however the pid is written.
const PROC_ENVIRON = /\/proc\/(?:[^/\s]+\/){1,3}environ(?![\w.-])/;
// Wrapper programs that may be written with a directory in front of them.
const PATH_WRAPPER = /^\S*\/(?:env|sudo|command|nohup|time|xargs)$/;
// A redirection word, with the target glued on or left for the next word.
const REDIRECTION = /^\d*(?:<|>>?)(.*)$/;

// ─────────────────────────────────────────────────────────────────────────────
// 2. SHELL TOKENIZER
// ─────────────────────────────────────────────────────────────────────────────

/** The last segment of a path, split on both separators. */
function baseName(candidate) {
  return candidate.split(/[\\/]/).pop();
}

/**
 * Split a command line into simple commands, each a list of words. Quotes group a word and
 * are removed, a backslash escapes the next character, and `|`, `;`, `&`, a newline and
 * parentheses end a command. Quoting a pattern keeps `"a|b"` one word.
 * @param {string} command
 * @returns {string[][]}
 */
function simpleCommands(command) {
  const commands = [];
  let words = [];
  let word = null;
  let quote = null;
  const endWord = () => {
    if (word !== null) words.push(word);
    word = null;
  };
  const endCommand = () => {
    endWord();
    if (words.length) commands.push(words);
    words = [];
  };
  for (let i = 0; i < command.length; i += 1) {
    const c = command[i];
    if (quote === "'") {
      if (c === "'") quote = null;
      else word += c;
    } else if (quote === '"') {
      if (c === '"') quote = null;
      else if (c === '\\' && i + 1 < command.length) word += command[++i];
      else word += c;
    } else if (c === "'" || c === '"') {
      quote = c;
      word = word ?? '';
    } else if (c === '\\' && i + 1 < command.length) {
      word = (word ?? '') + command[++i];
    } else if (c === '|' || c === ';' || c === '&' || c === '\n') {
      endCommand();
    } else if (c === ')' || (c === '(' && !(i > 0 && '$<>'.includes(command[i - 1])))) {
      // A subshell's parentheses bound a command: `(env)` runs `env`.
      endCommand();
    } else if (/\s/.test(c)) {
      endWord();
    } else {
      word = (word ?? '') + c;
    }
  }
  endCommand();
  return commands;
}

/**
 * The bodies of every command substitution in a command line: `$(...)`, backticks and the
 * process substitutions `<(...)` and `>(...)`. The shell runs each body as its own command, so
 * each is judged as one. Single-quoted text holds none.
 * @param {string} command
 * @returns {string[]}
 */
function substitutionBodies(command) {
  const bodies = [];
  let quote = null;
  for (let i = 0; i < command.length; i += 1) {
    const c = command[i];
    if (quote === "'") {
      if (c === "'") quote = null;
      continue;
    }
    if (c === '\\') {
      i += 1;
      continue;
    }
    if (c === "'" && quote === null) {
      quote = "'";
    } else if (c === '"') {
      quote = quote === '"' ? null : '"';
    } else if (c === '`') {
      const end = command.indexOf('`', i + 1);
      if (end < 0) break;
      bodies.push(command.slice(i + 1, end));
      i = end;
    } else if (c === '(' && i > 0 && '$<>'.includes(command[i - 1])) {
      let depth = 1;
      let j = i + 1;
      for (; j < command.length && depth > 0; j += 1) {
        if (command[j] === '(') depth += 1;
        else if (command[j] === ')') depth -= 1;
      }
      bodies.push(command.slice(i + 1, depth === 0 ? j - 1 : j));
      i = j - 1;
    }
  }
  return bodies;
}

/**
 * The index of the program a command runs. Assignments, compound-command keywords, wrappers
 * such as `sudo` and `env`, and each wrapper's options and their values are skipped, so
 * `sudo -u root ps` runs `ps`. An index past the last word means no program follows.
 * @param {string[]} words
 * @returns {number}
 */
function programIndex(words) {
  let index = 0;
  while (index < words.length) {
    const word = words[index];
    if (/^[A-Za-z_][A-Za-z0-9_]*=/.test(word) || SHELL_KEYWORDS.has(word)) {
      index += 1;
      continue;
    }
    if (!PASS_THROUGH.has(word)) break;
    const valueOptions = WRAPPER_VALUE_OPTIONS[word] || NO_OPTIONS;
    index += 1;
    while (index < words.length && words[index].startsWith('-')) {
      const option = words[index];
      if (option === '--') {
        index += 1;
        break;
      }
      index += valueOptions.has(option) ? 2 : 1;
    }
  }
  return index;
}

/** The command line `env -S "..."` or `env --split-string=...` runs, or null. */
function envSplitString(words) {
  const at = words.findIndex((word) => baseName(word) === 'env');
  if (at < 0) return null;
  for (let i = at + 1; i < words.length && words[i].startsWith('-'); i += 1) {
    const word = words[i];
    if (word === '-S' || word === '--split-string') return words[i + 1] ?? null;
    if (word.startsWith('--split-string=')) return word.slice('--split-string='.length);
    if (/^-[A-Za-z]*S./.test(word)) return word.slice(word.indexOf('S') + 1);
  }
  return null;
}

/**
 * The text with every here-document body removed, unless a shell reads it. A body is data for
 * `cat` or an interpreter, so a line such as `env` in it is not a command. Handed to `bash`
 * or `sh` it is a script and stays.
 * @param {string} text
 * @returns {string}
 */
function withoutHeredocBodies(text) {
  const lines = text.split('\n');
  const kept = [];
  for (let i = 0; i < lines.length; i += 1) {
    kept.push(lines[i]);
    for (const marker of lines[i].matchAll(/(?<!<)<<-?\s*(['"]?)([A-Za-z_][\w-]*)\1/g)) {
      const before = simpleCommands(lines[i].slice(0, marker.index)).pop() ?? [];
      if (SCRIPT_SHELLS.has(baseName(before[programIndex(before)] ?? '').toLowerCase())) continue;
      while (i + 1 < lines.length && lines[i + 1].trim() !== marker[2]) i += 1;
    }
  }
  return kept.join('\n');
}

// ─────────────────────────────────────────────────────────────────────────────
// 3. PROGRAM CHECKS
// ─────────────────────────────────────────────────────────────────────────────

/** The words of a command without its redirections and the target words they take. */
function withoutRedirections(args) {
  const kept = [];
  for (let i = 0; i < args.length; i += 1) {
    const redirect = args[i].match(REDIRECTION);
    if (!redirect) kept.push(args[i]);
    else if (!redirect[1]) i += 1;
  }
  return kept;
}

/** True when the arguments of `ps` ask it to print each process's environment. */
function psPrintsEnvironment(args) {
  for (let i = 0; i < args.length; i += 1) {
    const word = args[i];
    const dashed = /^-[A-Za-z]/.test(word);
    // Without a dash the word is a BSD option bundle: `ps eww`, `ps auxe`.
    if (!dashed && !/^[A-Za-z]+$/.test(word)) continue;
    const options = dashed ? word.slice(1) : word;
    const valueOptions = dashed ? PS_VALUE_OPTIONS : PS_BSD_VALUE_OPTIONS;
    for (let j = 0; j < options.length; j += 1) {
      const option = options[j];
      // `-e` selects every process. Only a bare `e` and `-E` print the environment.
      if (option === 'E' || (!dashed && option === 'e')) return true;
      if (valueOptions.has(option)) {
        if (j === options.length - 1) i += 1;
        break;
      }
    }
  }
  return false;
}

/**
 * True when the arguments of `pgrep` or `pkill` combine `-l` with `-f`. On macOS that pair
 * lists each match with its full argument list and its environment, which is where a key
 * passed to a process sits.
 */
function pgrepPrintsCommandLines(args) {
  const flags = new Set();
  for (let i = 0; i < args.length; i += 1) {
    const word = args[i];
    if (word === '--') break;
    if (!/^-[A-Za-z]/.test(word)) continue;
    for (let j = 1; j < word.length; j += 1) {
      if (PGREP_VALUE_OPTIONS.has(word[j])) {
        if (j === word.length - 1) i += 1;
        break;
      }
      flags.add(word[j]);
    }
  }
  return flags.has('f') && flags.has('l');
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. EVALUATION
// ─────────────────────────────────────────────────────────────────────────────

/**
 * What a shell command would print from a process environment, or null: the environment of
 * this shell (`env`, `printenv`, `export -p`, `declare -p`, a bare `set`) or of another process
 * (`ps` with an environment flag, `pgrep -fl`, `pkill -fl`, `/proc/<pid>/environ`). The check
 * reads command text. A program or script that dumps the environment from inside, such as
 * inline code, is not judged.
 * @param {string} command
 * @param {number} [depth] - Nesting level of a substitution or `-c` script. Callers pass 0.
 * @returns {string|null} The form that would print, for the refusal to name.
 */
export function processEnvDumpTarget(command, depth = 0) {
  if (typeof command !== 'string' || !command || depth > MAX_SHELL_NESTING) return null;
  const text = withoutHeredocBodies(command);
  for (const body of substitutionBodies(text)) {
    const hit = processEnvDumpTarget(body, depth + 1);
    if (hit) return hit;
  }
  for (const original of simpleCommands(text)) {
    if (original.some((word) => PROC_ENVIRON.test(word))) return '/proc/<pid>/environ';
    const words = original.map((word) => (PATH_WRAPPER.test(word) ? baseName(word) : word));
    const split = envSplitString(words);
    if (split) {
      const hit = processEnvDumpTarget(split, depth + 1);
      if (hit) return hit;
      continue;
    }
    // `command -v env` looks a program up and runs nothing.
    if (words.some((word, i) => word === 'command' && /^-[A-Za-z]*[vV]/.test(words[i + 1] ?? ''))) continue;
    const index = programIndex(words);
    // `env` with no program after it prints the environment.
    if (index >= words.length) {
      if (words.slice(0, index).includes('env')) return 'env';
      continue;
    }
    const verb = baseName(words[index]).toLowerCase();
    const args = words.slice(index + 1);
    const plain = withoutRedirections(args);
    const operands = plain.filter((word) => !word.startsWith('-'));
    const flags = plain.filter((word) => /^-[A-Za-z]/.test(word)).join('');
    if (verb === 'printenv') {
      return 'printenv';
    } else if (verb === 'set') {
      // `set -e` and `set -- a b` change the shell. The bare form lists every variable.
      if (!plain.length) return 'set';
    } else if (verb === 'export') {
      if (/p/.test(flags)) return 'export -p';
      if (!operands.length) return 'export with no variable name';
    } else if (verb === 'declare' || verb === 'typeset') {
      // `declare -x NAME=value` defines. The bare form and `-p` list. `-f` lists functions only.
      if (/p/.test(flags)) return `${verb} -p`;
      if (!operands.length && !/[fF]/.test(flags)) return `${verb} with no variable name`;
    } else if (verb === 'ps') {
      if (psPrintsEnvironment(plain)) return 'ps with an environment flag';
    } else if (verb === 'pgrep' || verb === 'pkill') {
      if (pgrepPrintsCommandLines(plain)) return `${verb} -fl`;
    } else if (verb === 'eval') {
      const hit = processEnvDumpTarget(operands.join(' '), depth + 1);
      if (hit) return hit;
    } else if (SCRIPT_SHELLS.has(verb)) {
      const flag = args.findIndex((word) => /^-[A-Za-z]*c$/.test(word));
      const hit = flag >= 0 && args[flag + 1] ? processEnvDumpTarget(args[flag + 1], depth + 1) : null;
      if (hit) return hit;
    }
  }
  return null;
}

/**
 * The refusal text for one form `processEnvDumpTarget` named. It names the three safe
 * replacements, so the agent that asked for a listing has a way to get what it wanted.
 * @param {string} target
 * @returns {string}
 */
export function processEnvDumpMessage(target) {
  return `${target} prints a process environment or a full command line, and a key passed to a process sits there. `
    + 'To find process ids, run pgrep -f <pattern> without -l. '
    + 'To test that a process is alive, run kill -0 <pid>. '
    + 'To test that a variable is set without printing it, run [ -n "${NAME-}" ] && echo set. '
    + "To search variable names without their values, run awk 'BEGIN{for(k in ENVIRON) print k}' | grep <pattern>.";
}
