# B02 — i486-build

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | B01 | B03, B06 | S |

**Owns:** `targets/`, `tools/build-i486.sh`

## Purpose

Imported from the code. The build that counts (SPEC.md's principle 2): phonolite for a 486, and its size budget.

- **`targets/i486-monolith-linux-musl.json`**, a custom target (copied from Stele, the script's comment says; its
  description calls it the Stele i486 floor): 32-bit x86 Linux with static musl, `cpu` `i486` with MMX, SSE and SSE2
  off (no CMPXCHG8B, x87 float in hardware; the 486SX's missing FPU is a documented gap), LLVM target
  `i586-unknown-linux-musl`, atomics up to 32 bits, panics that abort, static relocation, no position-independent
  executables, inline stack probes, linked through a GNU cc with `-m32 -Wl,-melf_i386` (the script names
  `i486-linux-musl-gcc`).
- **`tools/build-i486.sh`**: outside the builder it re-runs itself in the monolith-builder image (pinned by digest,
  through podman), with the repository mounted and `../protolith` mounted read-only; `STRIP` (default `true`) is
  passed in. Inside (`INSIDE_BUILDER=1`) it builds `cargo +nightly-2026-07-15 build --release` for the target JSON
  with `-Zbuild-std=std,panic_abort -Zjson-target-spec`, `-Cpanic=immediate-abort`, `-Cforce-unwind-tables=no`, an
  empty `libunwind.a` so that std links without an unwinder, the linker `i486-linux-musl-gcc` and
  `CARGO_TARGET_DIR=target-i486`. It lists the binary,
  `target-i486/i486-monolith-linux-musl/release/phonolite`, and, when stripped, fails (exit 1, a message on stderr)
  if it is over the budget of 520000 bytes. The comment above the budget records how it got there and says it is
  raised only with a reason in the commit.

## Tests

None. CI's `i486` job (B03) runs the script inside the builder image; no test in the suite builds for the target.

## Changes

none: imported

## Gate

- **B02-AC-1** — The target JSON describes a static musl i486 target: `arch` `x86`, `cpu` `i486`, `features` `-mmx,-sse,-sse2`, `llvm-target` `i586-unknown-linux-musl`, `env` `musl`, `crt-static-default` true, `max-atomic-width` 32, `panic-strategy` `abort`, `relocation-model` `static`, `position-independent-executables` false, `target-pointer-width` 32. *Verify:* unpinned (no test reads it; CI's `i486` job builds with it).
- **B02-AC-2** — `tools/build-i486.sh` builds the release binary for the target JSON with nightly-2026-07-15, std rebuilt (`-Zbuild-std=std,panic_abort`), `-Cpanic=immediate-abort` and `-Cforce-unwind-tables=no`, against an empty `libunwind.a`, into `target-i486/`; outside the builder image it runs itself in that image (pinned by digest) through podman with `../protolith` mounted read-only. *Verify:* unpinned (needs podman and the builder image; CI's `i486` job runs it).
- **B02-AC-3** — With `STRIP=true` (the default when run outside the builder; inside, `set -u` stops the script with `STRIP` unset) the script exits 1 with `phonolite is <size> bytes, over the 520000-byte budget` on stderr when the binary is larger than 520000 bytes; with `STRIP=false` it checks no budget. *Verify:* unpinned (not run here; CI's `i486` job fails on it).

## Risks

- The nightly version, the image digest and the target JSON must agree: a newer nightly may reject the JSON's
  fields or `-Zjson-target-spec`, and the musl cross toolchain lives only in that image.
- `tools/bench-86box.sh` (B06) repeats this script's flags inline rather than calling it; a change to one is not
  seen by the other.
- The budget is a fixed number in the script; a node that grows the binary past it must raise it with a reason.
