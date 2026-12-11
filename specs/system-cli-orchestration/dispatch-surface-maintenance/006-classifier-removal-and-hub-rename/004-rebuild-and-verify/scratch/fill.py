import sys, re, json, os
root=sys.argv[1]; spec=json.load(open(sys.argv[2]))
def body_after(s, marker):
    i=s.index(marker); return s[:i]
for child,c in spec.items():
    d=os.path.join(root,child)
    # spec.md
    p=os.path.join(d,'spec.md'); s=open(p).read()
    s=re.sub(r'^description: ".*"$', 'description: "'+c['desc']+'"', s, count=1, flags=re.M)
    head=body_after(s,'<!-- ANCHOR:metadata -->')
    reqs='\n'.join(f"| REQ-{i+1:03d} | {r[0]} | {r[1]} |" for i,r in enumerate(c['reqs']))
    files='\n'.join(f"| {f[0]} | {f[1]} | {f[2]} |" for f in c['files'])
    s=head+f'''<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Draft |
| **Created** | 2026-12-11 |
| **Branch** | `worktrees/674-cli-hub-rename` |
| **Parent Spec** | ../spec.md |
| **Phase** | {c['n']} of 4 |
| **Predecessor** | {c['pred']} |
| **Successor** | {c['succ']} |
| **Handoff Criteria** | {c['handoff']} |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase {c['n']}** of the classifier removal and hub rename program.

**Scope Boundary**: {c['boundary']}

**Dependencies**:
- {c['deps']}

**Deliverables**:
{chr(10).join('- '+x for x in c['deliv'])}
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
{c['problem']}

### Purpose
{c['purpose']}
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
{c['measured']}
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
{chr(10).join('- '+x for x in c['in'])}

### Out of Scope
{chr(10).join('- '+x for x in c['out'])}

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
{files}
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
{reqs}

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-{len(c['reqs'])+1:03d} | {c['p1'][0]} | {c['p1'][1]} |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

{chr(10).join(f"- **SC-{i+1:03d}**: {x}" for i,x in enumerate(c['sc']))}
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | {c['risk_dep'][0]} | {c['risk_dep'][1]} | {c['risk_dep'][2]} |
| Risk | {c['risk'][0]} | {c['risk'][1]} | {c['risk'][2]} |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- {c['q']}
<!-- /ANCHOR:questions -->

---
'''
    open(p,'w').write(s)
    # plan.md
    p=os.path.join(d,'plan.md'); s=open(p).read()
    s=re.sub(r'^description: ".*"$', 'description: "'+c['plan_desc']+'"', s, count=1, flags=re.M)
    head=body_after(s,'<!-- ANCHOR:summary -->')
    s=head+f'''<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | {c['stack']} |
| **Framework** | None |
| **Storage** | {c['storage']} |
| **Testing** | {c['testing']} |

### Overview
{c['plan_desc']}
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] {c['dod']}
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
{c['pattern']}

### Key Components
{chr(10).join(f"- **{k}**: {v}" for k,v in c['components'])}

### Data Flow
{c['flow']}
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

{c['phases']} The ordered work and each task's check live in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

{c['test_strategy']}
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

{c['plan_deps']}
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

{c['rollback']}
<!-- /ANCHOR:rollback -->

---
'''
    open(p,'w').write(s)
    # tasks.md
    p=os.path.join(d,'tasks.md'); s=open(p).read()
    head=body_after(s,'<!-- ANCHOR:notation -->')
    def tl(lst,start):
        out=[];n=start
        for t in lst:
            out.append(f"- [{t[0]}] T{n:03d} {t[1]} ({t[2]}). Verify: {t[3]}"); n+=1
        return '\n'.join(out),n
    a,n=tl(c['t_setup'],1); b,n=tl(c['t_impl'],n); v,n=tl(c['t_verify'],n)
    s=head+f'''<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

{a}
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

{b}
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

{v}
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] {c['completion']}
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
'''
    open(p,'w').write(s)
    print('filled',child)
