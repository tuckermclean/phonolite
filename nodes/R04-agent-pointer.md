# R04 — agent-pointer

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | none | S |

**Owns:** `CLAUDE.md`

## Purpose

Imported from the code. `CLAUDE.md` is the file some coding agents read first. It holds no rules: it sends the
reader to AGENTS.md, the operating manual, "so guidance can't drift between two places".

## Tests

None. No test, CI step or script reads `CLAUDE.md`.

## Changes

none: imported

## Gate

- **R04-AC-1** — `CLAUDE.md` holds no rules of its own and points to AGENTS.md as the operating manual, to be read first. *Verify:* unpinned (no test reads the file).

## Risks

- A rule added here instead of AGENTS.md would split the guidance the file exists to keep in one place.
