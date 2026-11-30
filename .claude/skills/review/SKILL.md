---
name: review
description: Review a diff, branch or pull request for bugs, for the AGENTS.md rules and, when there is one, against its ticket. Ends with a verdict (ready, needs changes, blocked). Reports only; never edits, comments, approves or merges.
argument-hint: "optional: PR number or branch, issue number (#n), code-review level (default: current branch vs main, linked issue, medium)"
---

# Review

Answer in one short report: is the code correct, does it follow the rules, and
does it do what was asked? Do not edit, comment on GitHub, approve or merge.

## Arguments

All optional. A bare number is a PR, `#n` or `issue n` is a ticket, `low` to
`max` is the level (default `medium`; `max` only when asked for).

## Steps

1. **Pick the change.**
   - PR: `gh api repos/{owner}/{repo}/pulls/{n}`, `git fetch origin
     pull/{n}/head`, `git diff origin/<base>...FETCH_HEAD`.
   - Branch: `git fetch origin <branch>`, `git diff origin/main...FETCH_HEAD`.
   - Default: `git diff origin/main...HEAD`. Without a remote, use `main`.

   An empty diff is **blocked**.
2. **Code review.** Invoke the built-in `code-review` skill with the level and the
   same change (for the default, the current branch name). Never pass `--comment`
   or `--fix`. Keep its findings unchanged. Do not add bug rules of your own.
3. **Rules.** Check the diff against `AGENTS.md`, above all: logic outside the
   core, dependency direction, protocol and migration compatibility, weakened or
   missing tests, secrets and new licences. Check any matching file in
   `.claude/rules/`. Cite the rule for each finding.
4. **Ticket.** Use the argument, else `Closes`, `Fixes` or `Resolves #n` in the PR
   body or commits. Mark each task and acceptance criterion **met**, **not met**
   or **unclear**, with file and line, judged from the code and not from the
   description. List unrequested changes. Without a ticket, say so and skip this
   step; do not ask for one.
5. **Verdict.**
   - **blocked:** the change cannot be reviewed.
   - **needs changes:** the change introduces a bug or breaks a MUST rule, a
     criterion is not met or unclear, or there are unrequested changes.
   - **ready:** otherwise. Nits, pre-existing findings and explained SHOULD
     departures are listed but do not block.

## Output

```text
Review: PR 42 against #3
Code review (level medium):
- crates/core/src/state.rs:58 drops the draft on reconnect [important]
Rules:
- apps/web/src/main.ts:40 validates messages in the shell [rule 9]
Ticket:
- [met] Retry button on failed messages: crates/core/src/actor.rs:210
- [unclear] Works offline: no test covers it
Unrequested changes: none
Verdict: needs changes
```

Write `none` or `no ticket` for an empty section.
