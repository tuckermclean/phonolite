# B06 — decoder-bench

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | B01, B02, D01 | none | S |

**Owns:** `tools/bench-86box.sh`, `tools/86box/`

## Purpose

Imported from the code. How fast the built-in decoder runs on period hardware, measured by hand when the question
comes up (about two minutes per CPU, too slow for every commit).

- **`tools/bench-86box.sh [CPU]...`**, with `MONOLITH_ISO` naming a Monolith ISO (it stops with a message if unset):
  it downloads 86Box 6.0 and its ROM set into `~/.cache/86box` once; builds D01's `bench` example for B02's target
  in the monolith-builder image (the same flags as `tools/build-i486.sh`, repeated inline); makes a 32 MB disk in a
  Debian container (syslinux, the ISO's kernel, its initramfs with an overlay holding `bench`, `bench-init` and five
  fixtures of `tests/data/mpeg/`, and a raw second partition for the results); and boots it in 86Box on Xvfb on an
  ASUS PCI/I-486SP3G board with 32 MB, once per CPU: `486dx2-66` (the default), `486dx4-100`, `5x86-133`,
  `p24t-83` (Pentium OverDrive) or `all` of them. It reads the results from the second partition (giving up after
  15 minutes) and prints, per CPU, the model and each file's speed as a multiple of real time and the share of the
  CPU it takes. Times are the guest's own clock, so host load does not skew them.
- **`tools/86box/bench-init`**, PID 1 of the guest: mounts `/proc`, `/sys` and `/dev`, decodes each file in
  `/bench-data` `bench_reps` times (20 by default, from the kernel command line), writes the log to `/dev/sda2` and
  sleeps.
- **`tools/86box/486sp3g.nvr`**, the board's CMOS settings (drive C detected, defaults saved), made once in its
  SETUP; the disk image must keep its geometry (65 cylinders, 16 heads, 63 sectors).

## Tests

None. The bench needs podman, Xvfb, a Monolith ISO and the network.

## Changes

none: imported

## Gate

- **B06-AC-1** — `tools/bench-86box.sh` refuses to run without `MONOLITH_ISO`, takes the CPUs `486dx2-66` (default), `486dx4-100`, `5x86-133`, `p24t-83` or `all`, exits 2 on another, and for each prints `== <cpu>`, the guest's CPU model and, per fixture, its decode speed as a multiple of real time and the share of the CPU; it exits 1 if a guest gives no results in 15 minutes. *Verify:* unpinned (needs podman, Xvfb, 86Box and a Monolith ISO; not run here).
- **B06-AC-2** — The guest's `bench-init` decodes every file in `/bench-data` `bench_reps` times (20 unless the kernel command line says otherwise) and writes the log, ending `== END`, to the raw partition `/dev/sda2`. *Verify:* unpinned (runs only inside the guest).

## Risks

- The script repeats B02's build flags and the builder image's digest instead of calling `tools/build-i486.sh`; the
  two can drift apart.
- It downloads 86Box and its ROMs from the network on first use, by release tag, with no checksum.
- On exit it kills every process named `qt_thread` on the host, not only its own 86Box.
- `486sp3g.nvr` is a binary blob tied to the disk geometry the script makes; a change to the disk's size needs a
  new one, made by hand in the board's SETUP.
