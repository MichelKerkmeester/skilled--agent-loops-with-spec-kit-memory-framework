const out = {};
const p1 = await openTab('https://example.com');
out.title = await p1.title(); out.url = p1.url();
for (const ev of ['console','request','response']) {
  try { p1.on(ev, () => {}); out['on_'+ev] = 'ok'; } catch (e) { out['on_'+ev] = 'throws: ' + String(e.message).slice(0,200); }
}
try { out.console_logs_type = typeof p1.console; if (p1.console && p1.console.logs) { await p1.evaluate(() => console.log('probe-line')); const l = await p1.console.logs(); out.console_logs = JSON.stringify(l).slice(0,300); } } catch (e) { out.console_logs = 'throws: ' + String(e.message).slice(0,200); }
try { out.context_type = typeof p1.context; const c = p1.context(); out.context = typeof c; out.cookies = typeof (c && c.cookies); if (c && c.cookies) out.cookie_count = (await c.cookies()).length; } catch (e) { out.context = 'throws: ' + String(e.message).slice(0,200); }
try { const s1 = await snapshot(p1, { interactive: true }); out.snapshot_keys = Object.keys(s1); out.tree_head = s1.tree.slice(0,160); } catch (e) { out.snapshot = 'throws: ' + String(e.message).slice(0,200); }
try { await fs.mkdir('./artifacts', { recursive: true }); await p1.screenshot({ path: './artifacts/probe.png' }); const b = await fs.readFile('./artifacts/probe.png'); out.png_bytes = b.length; out.png_magic = b.subarray(0,4).toString('hex'); out.pwd = typeof pwd === 'function' ? await pwd() : String(pwd); } catch (e) { out.screenshot = 'throws: ' + String(e.message).slice(0,200); }
out.globals = ['subProfiles','annotatedScreenshot','attachActiveBrowserTab','listBrowserTabs','fetch','display'].map(g => g + ':' + (typeof globalThis[g]));
await closeTab(p1);
console.log(JSON.stringify(out, null, 1));
