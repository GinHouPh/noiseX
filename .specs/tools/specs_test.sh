#!/usr/bin/env bash
# Tests for specs.sh — pure bash, no network, no git needed.
# Run: bash .specs/tools/specs_test.sh
# Each test builds a small fixture in a temp folder and runs specs.sh there.
# Every specs.sh call has a timeout, so a hang fails the test instead of blocking.
set -u

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SCRIPT="$HERE/specs.sh"
[ -f "$SCRIPT" ] || { echo "specs.sh not found next to this test script" >&2; exit 2; }

TIMEOUT_SECONDS=30
PASS=0
FAIL=0

ok() { PASS=$((PASS+1)); printf 'ok    %s\n' "$1"; }
not_ok() { FAIL=$((FAIL+1)); printf 'FAIL  %s%s\n' "$1" "${2:+: $2}"; }

# ---------- fixtures ----------
FX=""
cleanup_fx() { [ -n "$FX" ] && rm -rf "$FX"; FX=""; }
trap cleanup_fx EXIT

new_fixture() {
  cleanup_fx
  FX="$(mktemp -d)"
  mkdir -p "$FX/.specs/tools" "$FX/.specs/foundation" "$FX/.specs/execution" \
           "$FX/.specs/state" "$FX/.specs/domain"
  cp "$SCRIPT" "$FX/.specs/tools/specs.sh"
  printf '| File | Tier |\n|---|---|\n' > "$FX/.specs/_index.md"
  printf 'Phase: planning\nProfile: Standard\n' > "$FX/.specs/state/current_state.md"
  write_brief_template
  write_stories
  write_decisions
}

write_brief_template() {
  cat > "$FX/.specs/foundation/brief.md" <<'EOF'
# Product brief
**Product name:** [Name]
**Goal statement (verbatim from the human):**
> [Paste the original request here. It is never edited.]
EOF
}

write_brief_filled() {
  cat > "$FX/.specs/foundation/brief.md" <<'EOF'
# Product brief
**Product name:** Demo
**Goal statement (verbatim from the human):**
> Build a demo product.
EOF
}

write_stories() {
  cat > "$FX/.specs/domain/user_stories.md" <<'EOF'
### US-001: Do the thing
EOF
}

write_decisions() {
  cat > "$FX/.specs/state/decisions_log.md" <<'EOF'
# Decisions

<!-- sample:start -->
## ADR-001: Sample decision
Date: YYYY-MM-DD
<!-- sample:end -->
<!-- Append new ADRs below this line. Increment the number. -->
EOF
}

task_block() { # $1 id, $2 title, $3 governs, $4 depends, $5 included, $6 complexity
  cat <<EOF
### $1: $2
**Slice:** S-001              **Lane:** core          **Complexity:** $6
**Governs:** $3
**Depends on:** $4
**Spec refs:** \`foundation/brief.md\`
**Scope boundary:**
  - INCLUDED: \`$5\`
  - EXCLUDED: \`src/z/**\`
**Verification target:** true
**Execution mode:** ai_executable
**Done when:** tests pass
EOF
}

write_tasks() { # sample task TASK-001 plus real tasks TASK-900, TASK-901
  {
    echo "# Task definitions"
    echo
    echo "<!-- sample:start -->"
    task_block TASK-001 "Sample task" "US-001" "—" "src/sample/**" "XS"
    echo "<!-- sample:end -->"
    echo
    task_block TASK-900 "First task" "US-001" "—" "src/a/**" "S"
    echo
    task_block TASK-901 "Second task" "US-001" "TASK-900" "src/b/**" "S"
    echo
    echo "<!-- Append new tasks below this line. -->"
  } > "$FX/.specs/execution/tasks.md"
}

write_tasks_only_sample() {
  {
    echo "# Task definitions"
    echo "<!-- sample:start -->"
    task_block TASK-001 "Sample task" "US-001" "—" "src/sample/**" "XS"
    echo "<!-- sample:end -->"
  } > "$FX/.specs/execution/tasks.md"
}

write_system_design_todo() {
  mkdir -p "$FX/.specs/architecture"
  cat > "$FX/.specs/architecture/system_design.md" <<'EOF'
# System design

<!-- coverage:start -->
| ID | Component | L | S | D | Status | Where / reason |
|---|---|:-:|:-:|:-:|---|---|
| ARCH-01 | Architecture overview | ● | ● | ● | todo | #architecture-overview |
<!-- coverage:end -->

## Architecture overview

Real content.
EOF
}

# Run specs.sh in fixture $1 with the remaining args. Sets OUT and RC.
# RC 124 means the timeout fired (a hang).
run_specs() {
  local fx="$1"; shift
  local tf; tf="$(mktemp)"
  if command -v timeout >/dev/null 2>&1; then
    timeout "$TIMEOUT_SECONDS" bash "$fx/.specs/tools/specs.sh" "$@" > "$tf" 2>&1
  else
    bash "$fx/.specs/tools/specs.sh" "$@" > "$tf" 2>&1
  fi
  RC=$?
  OUT="$(cat "$tf")"
  rm -f "$tf"
}

# Call a function inside a sourced copy of specs.sh in the fixture. Sets OUT and RC.
src_specs() {
  ( a=("$@"); set --
    # shellcheck disable=SC1091
    source "$FX/.specs/tools/specs.sh" >/dev/null 2>&1
    "${a[@]}" )
}

src_out() { OUT="$(src_specs "$@" 2>/dev/null)"; RC=$?; }
src_rc() { src_specs "$@" >/dev/null 2>&1; RC=$?; }

# ---------- assertions ----------
eq() { # $1 name, $2 got, $3 want
  if [ "$2" = "$3" ]; then ok "$1"; else not_ok "$1" "got [$2], want [$3]"; fi
}
has() { # $1 name, $2 text
  case "$OUT" in *"$2"*) ok "$1" ;; *) not_ok "$1" "missing [$2] in output: $OUT" ;; esac
}
has_not() { # $1 name, $2 text
  case "$OUT" in *"$2"*) not_ok "$1" "unexpected [$2] in output: $OUT" ;; *) ok "$1" ;; esac
}
rc_is() { # $1 name, $2 expected exit code
  if [ "$RC" = "$2" ]; then ok "$1"; else not_ok "$1" "exit $RC, want $2; output: $OUT"; fi
}
rc_not_zero() {
  if [ "$RC" -ne 0 ] && [ "$RC" -ne 124 ]; then ok "$1"; else not_ok "$1" "exit $RC; output: $OUT"; fi
}

# ---------- 1. parsers ----------
echo "== parsers =="
new_fixture
write_tasks

src_out task_ids; eq "task_ids lists only real tasks" "$OUT" "$(printf 'TASK-900\nTASK-901')"
src_out task_title TASK-900; eq "task_title" "$OUT" "First task"
src_out field TASK-900 "Governs"; eq "field Governs" "$OUT" "US-001"
src_out field TASK-900 "Depends on"; eq "field Depends on" "$OUT" "—"
src_out field TASK-900 "Execution mode"; eq "field Execution mode" "$OUT" "ai_executable"
src_out inline_field TASK-900 "Complexity"; eq "inline_field Complexity" "$OUT" "S"
src_out deps TASK-901; eq "deps" "$OUT" "TASK-900"
src_out deps TASK-900; eq "deps empty for no dependencies" "$OUT" ""
src_out deps_list TASK-901; eq "deps_list" "$OUT" "TASK-900"
src_out spec_refs TASK-900; eq "spec_refs" "$OUT" "foundation/brief.md"
src_out included TASK-900; eq "included" "$OUT" "src/a/**"
src_rc block_has TASK-900 "Scope boundary"; eq "block_has finds text" "$RC" 0
src_rc block_has TASK-900 "not-there"; eq "block_has rejects missing text" "$RC" 1
src_rc governed US-001; eq "governed finds governed story" "$RC" 0
src_rc governed US-999; eq "governed rejects unknown story" "$RC" 1
src_rc same_scope TASK-900 TASK-901; eq "same_scope rejects different scopes" "$RC" 1
src_rc same_scope TASK-900 TASK-900; eq "same_scope accepts identical scopes" "$RC" 0
src_out trim "  hi  "; eq "trim" "$OUT" "hi"

# ---------- 2. sample-block skipping ----------
echo "== sample blocks =="
new_fixture
write_tasks

src_out sample_tasks; eq "sample_tasks counts the sample task" "$OUT" "1"
src_out sample_adrs; eq "sample_adrs counts the sample ADR" "$OUT" "1"
src_out sample_markers_unbalanced; eq "balanced markers report nothing" "$OUT" ""

run_specs "$FX" status
rc_is "status exit 0" 0
has "status lists real task TASK-900 as todo" "todo      First task"
has "status lists TASK-901 as blocked" "blocked   Second task"
has_not "status hides sample task TASK-001" "TASK-001"

new_fixture
write_tasks_only_sample
run_specs "$FX" status
rc_is "status with only samples exits 0" 0
has "status reports no tasks" "no tasks defined yet (1 sample task(s) ignored)"
has_not "status hides sample task when no real task exists" "TASK-001"

# ---------- 3. marker balance ----------
echo "== marker balance =="
new_fixture
write_tasks
printf '<!-- sample:start -->\n' >> "$FX/.specs/execution/tasks.md"
run_specs "$FX" check
rc_is "unbalanced markers make check fail" 1
has "unbalanced markers are named" "FAIL  unbalanced sample markers in execution/tasks.md"

new_fixture
write_tasks
printf '<!-- sample:end -->\n' >> "$FX/.specs/state/decisions_log.md"
run_specs "$FX" check
rc_is "unbalanced ADR markers make check fail" 1
has "unbalanced ADR markers are named" "FAIL  unbalanced sample markers in state/decisions_log.md"

# ---------- 4. check and check --strict exit codes ----------
echo "== check exit codes =="
new_fixture
write_tasks

run_specs "$FX" check
rc_is "check on template fixture exits 0" 0
has "check reports no failures" "0 failure(s)"
has "template brief skips coverage rows" "coverage rows skipped: foundation/brief.md is still a template"

run_specs "$FX" check --strict
rc_is "check --strict on template fixture exits 0" 0
has "check --strict reports no failures" "0 failure(s)"

write_brief_filled
write_system_design_todo

run_specs "$FX" check
rc_is "check with todo coverage row exits 0 (warning only)" 0
has "check warns about the todo row" "WARN  architecture/system_design.md ARCH-01 is required for the Standard profile but still todo"

run_specs "$FX" check --strict
rc_is "check --strict with todo coverage row exits 1" 1
has "check --strict fails the todo row" "FAIL  architecture/system_design.md ARCH-01 is required for the Standard profile but still todo"

# a missing real task field must fail check
new_fixture
write_tasks
awk '!/Verification target/' "$FX/.specs/execution/tasks.md" > "$FX/tasks.tmp"
mv "$FX/tasks.tmp" "$FX/.specs/execution/tasks.md"
run_specs "$FX" check
rc_is "missing task field makes check fail" 1
has "missing field is named" "FAIL  TASK-900: missing field 'Verification target'"

# ---------- summary ----------
echo
echo "tests complete: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
