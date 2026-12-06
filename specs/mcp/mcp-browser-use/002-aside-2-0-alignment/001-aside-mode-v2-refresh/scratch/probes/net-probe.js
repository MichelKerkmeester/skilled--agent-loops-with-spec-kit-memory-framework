const o2 = {};
const p2 = await openTab('https://example.com');
try { p2.on('console', () => {}); } catch (e) { o2.console_error = String(e.message); }
const reqs = [], resps = [];
p2.on('request', r => reqs.push(r.method() + ' ' + r.url()));
p2.on('response', r => resps.push(r.status() + ' ' + r.url()));
await p2.goto('https://example.com/?probe=1');
await sleep(1500);
o2.requests = reqs.slice(0,5); o2.responses = resps.slice(0,5);
try { o2.cookie_names = await p2.evaluate(() => document.cookie.split(';').map(c => c.split('=')[0].trim()).filter(Boolean)); } catch (e) { o2.cookie = String(e.message); }
try { o2.perf = await p2.evaluate(() => performance.getEntriesByType('navigation').map(n => Math.round(n.duration))); } catch (e) { o2.perf = String(e.message); }
try { const pdf = await p2.pdf({ path: './artifacts/p.pdf' }); const b2 = await fs.readFile('./artifacts/p.pdf'); o2.pdf_magic = b2.subarray(0,4).toString(); } catch (e) { o2.pdf = String(e.message).slice(0,200); }
await closeTab(p2);
console.log(JSON.stringify(o2, null, 1));
