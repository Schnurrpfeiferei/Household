---
name: ux-review
description: Check the screens of the mobile app, or the screens a change touches, for UI and UX problems against a written checklist, and print a pass/fail report with evidence and a verdict. Use when asked for a UI, UX, usability, design or accessibility check of a screen, diff, branch or pull request, or before merging a visible change. Reports only; never edits, comments, approves or merges.
argument-hint: "optional: screen names (e.g. Shopping, Settings), PR number or branch (default: screens changed on the current branch vs main; if none, all screens)"
---

# UX review

Answer in one short report: is each screen clear, consistent and easy to use?
Look at the running app, not only at the code. This skill only reports. It does
not edit code, comment on GitHub, approve or merge anything, and it never
changes the app's design.

The app is `apps/mobile` (React Native, Expo). Screens are in `src/screens`,
shared building blocks in `src/ui/kit.tsx`, design values (colors, type sizes,
spacing, control sizes) in `src/ui/tokens.json`, visible text in
`src/i18n/locales/*.json`.

## Steps

1. **Pick the screens.**
   - Names given: those screens.
   - PR number or branch: `git diff origin/main...HEAD --name-only` (for a PR,
     `git fetch origin pull/{n}/head` and diff against `FETCH_HEAD`), then the
     screens in `src/screens`, `src/ui` and `src/*.tsx` that changed. A change to
     `src/ui` or `tokens.json` touches every screen: check the three most used
     (Home, Today, Settings) and say so.
   - Nothing given and no screen changed: all screens in `src/screens`.
   - No screens found at all: report **blocked** and say why.

2. **Look at the app.** `AGENTS.md` asks that anything visible is run and looked at.
   - `bun install --cwd apps/mobile` once, then `bun run --cwd apps/mobile web`
     (port 8081). The server on port 8080 is needed for real data; without it,
     use the stand-in described in the README and say so in the report.
   - With Playwright (Chromium is pre-installed), open each screen and take a
     screenshot at 360 x 640 (small phone), 412 x 915 (large phone), light and
     dark appearance. Save screenshots in the scratchpad, never in the repository.
   - Also open the empty, loading and error state of each screen: empty account,
     server stopped, a slow response.
   - If the app cannot be started, still run the checks that need only code
     (marked *code* below), mark the others `not checked`, and say why. A report
     with no visual evidence cannot have the verdict **ready**.

3. **Run every check** below on every picked screen. Mark each `pass`, `fail`
   or `n/a` (with a reason). A check is `fail` when there is at least one
   finding. Do not invent findings: each one needs evidence.

4. **Judge severity** of each finding:
   - **blocker**: a person cannot finish a task, loses data, or cannot read or
     reach something (for example a button under 44 pt that is the only way
     forward, an error with no way out).
   - **should fix**: the task works but is confusing, inconsistent or slow.
   - **nice to have**: polish.

## Checks

1. **Consistency** (*code*): spacing, type sizes, colors, radii and components
   come from `tokens.json` and `src/ui/kit.tsx` (`space`, `type`, `colors`,
   `Button`, `Field`, `Card`, `Empty`, `ErrorText`), not one-off numbers, hex
   colors or hand-made copies. Same action, same look and wording on every screen.
2. **Touch targets** (*code*, confirm in the screenshot): every tappable item is
   at least 44 x 44 pt (`size.control`) with spacing between neighbours.
3. **Readability**: text contrast is at least 4.5:1 (3:1 for text of 24 pt or
   larger, and for icons that carry meaning), in light and dark. Body text is
   at least 15 pt. Text is not clipped when the system font size is raised to 200 %.
4. **Accessibility** (*code*): every `Pressable` and icon button has an
   `accessibilityLabel` and role, state (selected, checked, disabled) is exposed,
   inputs are tied to a label, images that matter have alt text, color is never
   the only signal, and focus order follows reading order. On the web, every
   control can be reached and used with the keyboard and shows a visible focus ring.
5. **States**: a screen that loads data has a loading state, an empty state that
   says what the screen is for and offers the first step (`Empty`), and an error
   state that says what went wrong in plain words and what to do next (retry,
   check connection). No blank screen, no endless spinner, no raw error codes.
6. **Feedback**: an action that takes time shows progress and cannot be
   triggered twice by accident; success and failure are both visible; a
   destructive action asks for confirmation or can be undone.
7. **Forms**: every field has a visible label (not only a placeholder); the
   keyboard type fits (email, number, url); required fields are marked; errors
   appear next to the field, in words, on submit or on leaving the field;
   input is kept when an error occurs; the primary button is clear and the
   keyboard does not hide it.
8. **Navigation**: the user always knows where they are, can go back from every
   screen, and reaches the main tasks (add a task, add to a list, open a recipe)
   in few taps. Names of menu entries match the titles of the screens they open.
9. **Offline** (*code* + screenshot): when the server is unreachable the screen
   says so (`SyncNotice`), shows how many changes wait, and still works where
   the app promises offline use.
10. **Text** (*code*): no visible text outside `src/i18n/locales/*.json`; all five
    languages have the key; copy is short, plain and the same term is used for
    the same thing. Check the German and French screenshot (longest texts) for
    clipping or overlap.
11. **Platforms and sizes**: no clipped, overlapping or off-screen content at
    360 x 640 or 412 x 915, in light and dark; safe areas (notch, home bar) are
    respected; lists scroll; nothing relies on hover.
12. **Hierarchy and density**: one clear primary action per screen; related
    things are grouped; the screen is not a wall of equal-looking items or
    controls; the most important information is visible without scrolling.

## Output

Keep it short, in this shape:

```text
UX review: Shopping, Settings (branch feature/x)
Seen in: web build, 360x640 and 412x915, light and dark   (or: not run, why)
1 Consistency: fail
- Shopping.tsx:88 hard-coded #cc0000 and padding 10, use colors.danger, space.s3 (should fix)
2 Touch targets: pass
...
5 States: fail
- Settings, server stopped: blank screen, no message (blocker) [screenshot: settings-offline.png]
...
Findings: 1 blocker, 3 should fix, 2 nice to have
Verdict: needs changes
```

Every finding names the screen, the check, the evidence (`file:line` or a
screenshot path) and the severity. End with exactly one verdict:

- **ready**: no blocker, no should-fix, and the app was seen running.
- **needs changes**: at least one blocker or should-fix.
- **blocked**: no screens to check, or nothing could be examined.

If the only findings are nice-to-have and the app was seen running, the verdict
is **ready**; list them anyway.

## Rules

- Evidence over opinion: "feels cluttered" is not a finding; "9 equal-weight
  buttons above the fold on Today (Today.tsx:40-120)" is.
- Report what is, not a redesign. Suggest a fix in one line at most; leave
  visual style and brand choices to the maintainers.
- A finding that already has an open ticket is listed with its number.
- Never put personal data in the report; use test accounts and fake data.
- Findings that are bigger than a quick fix should become tickets
  (`create-ticket`); this skill does not file them.
