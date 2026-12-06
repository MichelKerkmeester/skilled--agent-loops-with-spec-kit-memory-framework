// Checks that the report's table-cell escaper keeps a cell in one piece:
// a markdown table reader treats a backslash as escaping the next character
// and every unescaped pipe as a cell break.
const fs = require('fs');
const src = fs.readFileSync(process.argv[2], 'utf8');
const line = src.split('\n').find((l) => l.startsWith('const cell = '));
const cell = eval(line.replace('const cell = ', '(').replace(/;\s*$/, '') + ')');
const read = (s) => { let out = '', breaks = 0; for (let i = 0; i < s.length; i++) { if (s[i] === '\\' && i + 1 < s.length && '\\|'.includes(s[i + 1])) { out += s[++i]; } else if (s[i] === '|') { breaks++; } else { out += s[i]; } } return { out, breaks }; };
let ok = true;
for (const input of ['C:\\path\\| x', 'a | b', 'trailing \\', 'plain']) {
  const escaped = cell(input); const r = read(escaped);
  const pass = r.breaks === 0 && r.out === input; ok = ok && pass;
  console.log(JSON.stringify({ input, escaped, cellBreaks: r.breaks, readBack: r.out, pass }));
}
process.exit(ok ? 0 : 1);
