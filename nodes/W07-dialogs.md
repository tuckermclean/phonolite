# W07 — dialogs

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | F04 | W08 | M |

**Owns:** `src/app/dialog.rs`

## Purpose

Imported from the code. `src/app/dialog.rs` (the `app::dialog` module) is the dialogs: ordinary decorated windows,
380×282, built from protolith's stock widgets. Each has a text field on top, a list under it and buttons at the
bottom. The application (W08) opens one at a time, gives it its window's events with the playlist (F04's entries),
and carries out the `Outcome` it returns.

- **`Kind`** and its window title: add files (Up, Add, Play, Cancel), choose a skin (Up, Use skin, Cancel), load a
  playlist (Up, Load, Cancel), save the playlist (Up, Save, Cancel), add a URL (Add, Play, Cancel) and jump to file
  (Play, Cancel).
- **`Outcome`**: close; add paths (and play the first, if its flag asks); add a URL (and play it, if its flag asks);
  use a skin; load or save a playlist; play the playlist entry with an id.
- **Browsing** (`browse`): a folder's subfolders (shown with a trailing `/`) come first, then the files this dialog
  wants: audio and playlist files to add (F04's `AUDIO_EXTENSIONS` and `LIST_EXTENSIONS`, case-insensitive),
  `.wsz` or `.zip` skins, or playlists. Both groups are sorted, and names starting with `.` are hidden. The field
  shows the folder, except in the save dialog, which keeps the file name typed. A new dialog opens on the folder it
  is given; the save dialog starts with `<folder>/playlist.m3u` and the URL dialog with `http://`.
- **Jump** (`filter`): the entries whose display name contains every typed word, ignoring case. Each is shown
  as `n. name` (n its playlist position), and the first is selected.
- **`handle(event, entries, font)`**: Escape or the window's close closes it. Up, Down, PageUp and PageDown move through
  the list even while the field has the keyboard, and a click keeps the keyboard in the field. Enter in the field
  depends on the dialog. Jump plays the selected entry, and the URL dialog plays what was typed (nothing while the field
  is empty or only `http://`). The save dialog saves to the typed path. The others open a typed folder, take a typed
  existing file (a skin, a playlist to load, or files to add and play), or else act on the selected row. As the field
  shows the folder, Enter after moving to a row with the arrow keys reopens that folder (and clears the selection)
  unless the field was edited. A double click on a row opens a folder or takes the file. A folder holding a `main.bmp`
  (any case) is taken as a skin in the skin dialog. In the save dialog, a file only fills in the field. The buttons: Up
  goes to the parent folder. Add and Play add the selected file or folder, or the folder shown when nothing is selected,
  and Play also plays. Use skin takes the selected file or folder, or the folder shown. Load takes the selected
  playlist, Save the typed path, and Cancel closes.
- **`draw(style, field_style, font)`**: the face, the field, the list (or the URL dialog's hint) and the buttons,
  in the colors W08 passes (W03's `style`).

## Tests

Existing, inline in `src/app/dialog.rs` (`app::dialog::tests::`): `browsing_folders_and_adding`,
`typing_a_path_and_enter`, `jump_filters_as_you_type` and `url_and_save`. Three of them build folders under the
system's temporary directory; all use W02's event helpers. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- app::dialog::tests::`.

## Changes

none: imported

## Gate

- **W07-AC-1** — An add-files dialog on a folder holding `Albums/One/t.mp3`, `.hidden/`, `b.mp3`, `a.MP3`, `notes.txt`, `list.m3u` and `Cool.wsz` lists `Albums/`, `a.MP3`, `b.mp3`, `list.m3u` (folders first, hidden and unwanted files left out, the extension in any case, the files sorted) and its field shows the folder; a double click on `Albums/` opens it; Up returns to the folder; three Downs while the field has the keyboard, then Play, report adding `b.mp3` and playing it; Escape closes the dialog. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::dialog::tests::browsing_folders_and_adding` passes.
- **W07-AC-2** — A skin dialog on that folder lists `Albums/` and `Cool.wsz`; with the path of `Cool.wsz` typed, Enter reports that skin. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::dialog::tests::typing_a_path_and_enter` passes.
- **W07-AC-3** — A jump dialog over three entries lists all three; typing `alp so` leaves `1. Alpha Song` and `3. alphabet soup` (any case, numbered by playlist position); Down and Enter play the entry with id 12. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::dialog::tests::jump_filters_as_you_type` passes.
- **W07-AC-4** — A URL dialog reports nothing for Enter before anything is typed; after `radio.example/x` is typed, Enter reports adding and playing `http://radio.example/x`. A save dialog lists `Albums/` and `list.m3u`, and Enter at once saves to `<folder>/playlist.m3u`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::dialog::tests::url_and_save` passes.
- **W07-AC-5** — Subfolders are sorted; each dialog has its title; Load takes the selected playlist; Add does not play; in the skin dialog a folder holding `main.bmp`, in any case, is taken as a skin; in the save dialog a selected file fills the field; Enter on a typed folder opens it; Add with nothing selected adds the folder shown; the list scrolls to keep the keyboard's selection shown; a click keeps the keyboard in the field; the jump filter keeps only the entries holding every typed word; the window's close closes the dialog. Escape closes the dialog by both its routes (the dialog's own check and the field's Cancel), so either one alone is not caught. *Verify:* unpinned (scratch edits reversing the folder order, changing a title, a Load button that does nothing, Add that plays, ignoring `main.bmp` folders or matching `main.bmp` by case, the save dialog not filling the field, Enter not opening a typed folder, Add with no selection doing nothing, no scrolling, the list keeping the keyboard after a click, removing either Escape route, keeping entries that hold any typed word (each of the test's words is in the same two entries), and ignoring the window's close each passed every `app::` test).

## Risks

- The tests write to the system's temporary directory under names holding the process id and remove them at the
  end; a failing test leaves its folder behind.
- Browsing reads a whole folder at once and sorts it on the UI thread; a very large folder stalls the windows while
  it is read.
- What an `Outcome` does (adding, loading, saving, wearing a skin) is W08's; this module only says which.
- The tests use W02's `common::tests` event helpers. A test import is not a dep, and the code uses nothing of W02,
  so W02 is not among the deps.
