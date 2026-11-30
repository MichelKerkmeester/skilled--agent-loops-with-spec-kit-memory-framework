const fs = require("fs");
const path = require("path");
const L = process.argv[2];
const doc = fs.readFileSync(path.join(L, "research.md"), "utf8");
const lines = doc.split("\n");

function tableAfter(header) {
  const start = lines.findIndex((l) => l.trim() === header);
  if (start === -1) throw new Error("header not found: " + header);
  const rows = [];
  for (let i = start + 2; i < lines.length; i += 1) {
    if (!lines[i].startsWith("|")) break;
    rows.push(lines[i]);
  }
  return rows;
}

const problems = [];
const cmpHeader = "| Repo | Memory kept | Writer | Bounding and tidying | Recall | User modelling | Secrets and privacy |";
const recHeader = "| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |";
const cmpRows = tableAfter(cmpHeader);
const recRows = tableAfter(recHeader);
if (cmpRows.length !== 9) problems.push("comparison rows: " + cmpRows.length);
if (recRows.length !== 7) problems.push("recommendation rows: " + recRows.length);

for (const row of cmpRows) {
  const pipes = (row.match(/\|/g) || []).length;
  if (pipes !== 8) problems.push("comparison pipe count " + pipes + ": " + row.slice(0, 60));
  if (!/\[SOURCE: specs\/system-skilled-bots\/context\/[^\]]+:\d+/.test(row)) problems.push("comparison row lacks context SOURCE: " + row.slice(0, 60));
}
for (const row of recRows) {
  const pipes = (row.match(/\|/g) || []).length;
  if (pipes !== 8) problems.push("recommendation pipe count " + pipes + ": " + row.slice(0, 60));
  const cells = row.split("|").slice(1, -1).map((c) => c.trim());
  const [id, opp, area, value, cost, evidence, plan] = cells;
  if (!/^LM-0[1-7]$/.test(id)) problems.push("bad id " + id);
  if (!opp.startsWith("Repo: ")) problems.push(id + " opportunity does not start with Repo:");
  const ours = opp.indexOf("Ours:");
  const target = opp.indexOf("Target:");
  if (ours === -1 || target === -1 || ours > target) problems.push(id + " Ours/Target order");
  if (!["High", "Medium", "Low"].includes(value)) problems.push(id + " value " + value);
  if (!["S", "M", "L"].includes(cost)) problems.push(id + " cost " + cost);
  if (!/\[SOURCE: specs\/system-skilled-bots\/context\/[^\]]+:\d+(-\d+)?\]/.test(evidence)) problems.push(id + " lacks context SOURCE");
  if (!/\[SOURCE: \.skilled\/[^\]]+:\d+(-\d+)?\]/.test(evidence)) problems.push(id + " lacks .skilled SOURCE");
  if (!/^018: (new child|extends) 018-0\d\d\. Frozen: (none|D\d)\. Confirmation: (kept|needs decision row)\./.test(plan)) problems.push(id + " plan seed shape: " + plan.slice(0, 60));
}

const sourcePattern = /\[SOURCE: ([^\]:]+):(\d+)(?:-(\d+))?\]/g;
let m;
const checked = new Set();
while ((m = sourcePattern.exec(doc)) !== null) {
  const file = m[1];
  const line = Number(m[2]);
  const end = m[3] ? Number(m[3]) : line;
  if (checked.has(file + ":" + line + ":" + end)) continue;
  checked.add(file + ":" + line + ":" + end);
  if (!fs.existsSync(file)) {
    problems.push("missing file " + file);
    continue;
  }
  const total = fs.readFileSync(file, "utf8").split("\n").length;
  if (end > total) problems.push("line past end " + file + ":" + end + " of " + total);
}

console.log(problems.length === 0 ? "ALL CHECKS PASS" : problems.join("\n"));
