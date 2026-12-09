#!/usr/bin/env python3
"""Tests for sk-create-repo-rule's check-repo-rules.cjs run against fixture trees through --root."""

import subprocess
from pathlib import Path

CHECKER = Path(__file__).resolve().parents[2] / "sk-create-repo-rule" / "scripts" / "check-repo-rules.cjs"

RULE = """---
title: "Rule: Alpha"
description: "Alpha settles deploys."
trigger_phrases:
  - "alpha deploy"
importance_tier: "normal"
contextType: "general"
version: 1.0.0
---
# Rule: Alpha

## Fires when

- About to deploy a service.
- You notice a stale comment outside the files in scope.

## The rule

**Deploy carefully.**

## 1. BODY

Text.

---
"""

def make_tree(root: Path) -> Path:
    rules = root / ".skilled" / "repo-rules"
    rules.mkdir(parents=True)
    (rules / "alpha.md").write_text(RULE)
    return root


def run(root: Path) -> subprocess.CompletedProcess:
    return subprocess.run(["node", str(CHECKER), "--root", str(root)], capture_output=True, text=True)


def test_a_well_formed_rule_passes_every_check(tmp_path: Path) -> None:
    result = run(make_tree(tmp_path))

    assert result.returncode == 0, result.stdout + result.stderr
    assert "1/7 PASS phrase uniqueness" in result.stdout
    assert "7/7 PASS card sync" in result.stdout
    assert "no cards directory" in result.stdout
    assert "RESULT: PASSED (7/7 checks)" in result.stdout


# A card carries the rule's links into every session brief, so a dead link in a
# rule must fail here instead of reaching sessions.
def test_a_rule_linking_a_missing_file_fails_the_rule_links_check(tmp_path: Path) -> None:
    root = make_tree(tmp_path)
    rule = root / ".skilled" / "repo-rules" / "alpha.md"
    rule.write_text(RULE.replace("Text.", "See [`removed.md`](../../removed%20file.md)."))

    result = run(root)

    assert result.returncode == 1
    line = next(row for row in result.stdout.splitlines() if "rule links" in row)
    assert "FAIL" in line and "unresolved ../../removed file.md" in line
    assert "RESULT: FAILED (6/7 checks)" in result.stdout


def test_root_without_a_rules_directory_is_an_error(tmp_path: Path) -> None:
    result = run(tmp_path)

    assert result.returncode == 2
    assert "no .skilled/repo-rules or repo-rules directory found at" in result.stderr


def test_a_readme_in_the_rules_folder_is_not_counted_as_a_rule(tmp_path: Path) -> None:
    root = make_tree(tmp_path)
    (root / ".skilled" / "repo-rules" / "README.md").write_text("# Repo Rules\n\n> What this folder holds.\n")

    result = run(root)

    assert result.returncode == 0, result.stdout + result.stderr
    assert "files=1 keys=6" in result.stdout
    assert "RESULT: PASSED (7/7 checks)" in result.stdout
