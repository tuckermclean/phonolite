# F03 — zip

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | F02 | none | S |

**Owns:** `src/zip.rs`, `tests/data/skin.zip`

## Purpose

Imported from the code. `src/zip.rs` (the `zip` module) reads ZIP archives, which is what `.wsz` skins are: the
central directory, then stored and deflated members (F02's `inflate`), each checked against its size and CRC-32.
The `skin` area (not yet mapped) opens skins through it.

- **`Archive::parse(data)`**: finds the end-of-central-directory record in the last 22 + 65535 bytes (it may carry
  a comment), refuses ZIP64 (`Unsupported("ZIP64")`), and lists the members in central-directory order; no end
  record is `NotZip`, a short or bad directory is `Invalid`.
- **`Member`**: its `/`-separated `name`; `is_dir` for a name ending in `/`; `file_name`, the last path component
  (split at `/` or `\`).
- **`Archive::find(name)`**: the first file, not directory, whose last path component matches `name` ignoring
  ASCII case, since skins are made on Windows and are often zipped inside a folder.
- **`Archive::read(member)`**: refuses encryption and compression methods other than stored and deflate
  (`Unsupported`), and any member over `MAX_MEMBER` (32 MiB) before reading it (`Inflate(TooLarge)`, against zip
  bombs); skips the local header by its own name and extra lengths, which may differ from the directory's; and
  checks the output's size and CRC.
- **`store(files)`**: builds an archive of stored members, for tests and for packing a skin without a zip tool.
- **The fixture** `tests/data/skin.zip` is a skin-shaped archive Python's `zipfile` made (`tools/fixtures.py`): a
  folder entry, mixed-case names, deflated and stored members.

## Tests

Existing, inline in `src/zip.rs` (`zip::tests::`): `reads_a_python_made_archive`, `our_stored_archives_read_back`
and `damage_is_detected`. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- zip::tests::`. The `skin`
module's tests also build archives with `store` and load them as skins.

## Changes

none: imported

## Gate

- **F03-AC-1** — `tests/data/skin.zip` parses to the members `MySkin/`, `MySkin/Main.BMP`, `MySkin/viscolor.txt` and `readme.txt`, in that order; `find` matches a member's last path component ignoring ASCII case (`main.bmp`, `VISCOLOR.TXT`), never a directory (`myskin` finds nothing), and nothing for a name absent (`pledit.txt`); reading gives the deflated `Main.BMP` as the 20000 bytes of `runs` sample data, the stored `viscolor.txt` as 300 bytes of `text` sample data, and `readme.txt` as `made by tools/fixtures.py\n`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact zip::tests::reads_a_python_made_archive` passes.
- **F03-AC-2** — An archive `store` builds parses and reads back: `a/B.txt` holding `hello` is found as `b.TXT` and reads `hello`, an empty member `c` reads empty, and the first member's `file_name` is `B.txt`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact zip::tests::our_stored_archives_read_back` passes.
- **F03-AC-3** — Damage is detected, never a panic: `"not a zip"` and the empty input are `NotZip`; a changed data byte in a stored member reads as `Invalid("CRC mismatch")`; every truncation of `skin.zip`, and every copy of it with one byte XORed with `0x55`, either fails to parse or reads each of its members to a result without panicking. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact zip::tests::damage_is_detected` passes.
- **F03-AC-4** — ZIP64 is `Unsupported("ZIP64")`; a member over `MAX_MEMBER` is refused before it is read; the local header's own name and extra lengths are used to find the data; the particular error for an encrypted member, another compression method, a bad local header or a size mismatch (the damage test checks only that none panics); `file_name` splits at `\` too; the end record is found behind an archive comment of up to 65535 bytes. *Verify:* unpinned (a scratch edit dropping the ZIP64, size-limit, local-extra or comment handling passed the tests; neither archive has a ZIP64 record, a large member, a local extra field or a comment).

## Risks

- `skin.zip` holds no local extra fields, comment, or backslash names, which real skins made on Windows may have;
  only reading covers those paths.
- A skin whose bitmap is larger than `MAX_MEMBER` cannot be read, by design.
