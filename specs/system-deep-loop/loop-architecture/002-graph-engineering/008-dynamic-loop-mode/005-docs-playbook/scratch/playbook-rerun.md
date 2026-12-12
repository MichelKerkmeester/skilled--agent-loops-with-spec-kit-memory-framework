# Playbook rerun after the run 2 review fixes (2026-12-10T22:15:10Z)
## check-contract-shape
```
{"ok":true,"shape":"rotation","cap":3,"items":[{"id":"inspect","after":[],"executor":"local agent","mutates":false,"evidenceBar":"findings are recorded","verify":"node inspect.cjs"},{"id":"repair","after":["inspect"],"executor":"local agent","mutates":true,"evidenceBar":"each selected fix has a diff","verify":"git diff --check"}],"repeat":{"items":["inspect","repair"],"areas":["source files"]}}
valid_exit=0
{"ok":false,"errors":["list shape does not allow after edges"]}
invalid_exit=1
exit=0
```
## rotation-stop-status
```
{"ts":"2026-12-10T22:15:10.999Z","packet_path":"done","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/tmp.3E23AumnwD","round":1,"item":"inspect","area":"source files","status":"verified","verify":{"cmd":"true","exit":0,"diff_read":false},"findings":null,"repair":null,"note":null}
{"ts":"2026-12-10T22:15:11.053Z","packet_path":"done","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/tmp.3E23AumnwD","round":1,"item":"repair","area":"source files","status":"verified","verify":{"cmd":"git diff --check","exit":0,"diff_read":false},"findings":{"p0":0,"p1":0,"fixed":0},"repair":null,"note":null}
{"shape":"rotation","cap":1,"round":2,"items_done":2,"items_total":2,"stop":"done","reason":"the last completed round has no open findings"}
{"ts":"2026-12-10T22:15:11.154Z","packet_path":"no-progress","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/tmp.3E23AumnwD","round":1,"item":"inspect","area":"source files","status":"verified","verify":{"cmd":"true","exit":0,"diff_read":false},"findings":null,"repair":null,"note":null}
{"ts":"2026-12-10T22:15:11.203Z","packet_path":"no-progress","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/tmp.3E23AumnwD","round":1,"item":"repair","area":"source files","status":"verified","verify":{"cmd":"git diff --check","exit":0,"diff_read":false},"findings":{"p0":0,"p1":1,"fixed":0},"repair":null,"note":null}
{"shape":"rotation","cap":1,"round":2,"items_done":2,"items_total":2,"stop":"no_progress","reason":"the last completed round left findings and fixed none"}
exit=0
```
## single-writer-next
```
{"round":1,"ready":[{"id":"write-first","area":null,"mutates":true,"executor":"local agent","evidence_bar":"first diff is present","verify":"git diff --check"}],"stop":"continue"}
exit=0
```
## verified-record-guard
```
{"ts":"2026-12-10T22:15:11.470Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/tmp.T5BxxWPtfU","round":1,"item":"inspect","area":null,"status":"failed","verify":{"cmd":null,"exit":null,"diff_read":false},"findings":null,"repair":null,"note":null}
{"ok":false,"errors":["verified status requires --verify-cmd and --exit 0"]}
missing_both_exit=1
state_unchanged_after_missing_both=yes
{"ok":false,"errors":["verified status requires --verify-cmd and --exit 0"]}
missing_command_exit=1
state_unchanged_after_missing_command=yes
{"ok":false,"errors":["verified status requires --verify-cmd and --exit 0"]}
missing_exit_status=1
state_unchanged_after_missing_exit=yes
exit=0
```

## Verdicts

- check-contract-shape: PASS (valid exit 0, list-with-edge exit 1 with the expected error)
- rotation-stop-status: PASS (done, then no_progress)
- single-writer-next: PASS (ready holds only write-first)
- verified-record-guard: PASS (three refusals exit 1, state byte-identical)
