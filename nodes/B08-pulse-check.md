# B08 — pulse-check

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | A05, B01 | none | S |

**Owns:** `tools/check-pulse.sh`

## Purpose

Imported from the code. `tools/check-pulse.sh` checks phonolite's own PulseAudio client (A05) against real
servers, by hand, after a change to `src/pulse.rs` (SPEC.md's principle 7; AGENTS.md asks a node's PR to record its
result). A05's tests encode only our reading of the protocol; this is the check against the servers themselves.

It builds A05's `pulse-tone` example on the host (one second of a 440 Hz tone, peak 8000, stereo s16 at 44100 Hz)
and, for each of two servers, in a throwaway Debian trixie container (podman) as an unprivileged user: starts the
server with a null sink `out` (PulseAudio itself; or PipeWire's Pulse layer with WirePlumber and a session bus, its
cookie removed), records `out.monitor` with `parec` while the example plays, and reads the recording on the host. The
left channel must hold the tone: of 300 to 590 Hz in 10 Hz steps, the strongest in a 0.1 s window starting 0.1 s
after the first loud sample is 440 Hz, and the peak is between 7900 and 8100. It prints
`<server>: the tone arrived (440 Hz, peak <n>)`, or fails on silence or a wrong tone.

## Tests

None. The script needs podman and the network. A05's `pulse::tests::` check the client's encoding and a pretend
server scripted from our reading of the protocol.

## Changes

none: imported

## Gate

- **B08-AC-1** — For PulseAudio and for PipeWire's Pulse layer (without a cookie), the script plays `pulse-tone` into a null sink and fails unless the recorded left channel has 440 Hz as its strongest frequency among 300 to 590 Hz and a peak of 7900 to 8100; on success it prints `<server>: the tone arrived (440 Hz, peak <n>)` for each. *Verify:* unpinned (needs podman and the network; not run here).

## Risks

- It depends on `examples/pulse-tone.rs` (A05) playing exactly that tone at that level; a change to the example
  must keep the script's expectations.
- The servers are started with fixed sleeps, and the packages are whatever Debian trixie ships at the time.
- Only the left channel and one window of the recording are analysed.
