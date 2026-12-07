const fs = require('fs');
const path = require('path');
const L = path.resolve(__dirname, '..');
const texts = [];
try {
  const reg = JSON.parse(fs.readFileSync(path.join(L, 'findings-registry.json'), 'utf8'));
  for (const q of (reg.keyQuestions || [])) if (q && typeof q.text === 'string') texts.push(q.text);
  for (const p of ((reg.rejectedPatternIndex || {}).entries || [])) if (p && typeof p.pattern === 'string') texts.push(p.pattern);
} catch (e) { /* absent registry gives an empty array */ }
try {
  const s = fs.readFileSync(path.join(L, 'deep-research-strategy.md'), 'utf8');
  const m = /<!-- ANCHOR:exhausted-approaches -->([\s\S]*?)<!-- \/ANCHOR:exhausted-approaches -->/.exec(s);
  if (m) for (const line of m[1].split('\n')) { const t = line.replace(/^[-*]\s*/, '').trim(); if (t && !t.startsWith('[') && !t.startsWith('#')) texts.push(t); }
} catch (e) { /* absent strategy gives no extra texts */ }
fs.writeFileSync(path.join(L, 'frontier-known-texts.json'), JSON.stringify(texts, null, 0));
console.log(JSON.stringify({ count: texts.length }));
