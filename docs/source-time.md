# Original timestamp and clock ownership

The embedding now adds `processor.sourceClock` to the existing Init JSON:
`basis=system_wall`, `sameProcess=true`, `capture=dimhouse.event_timestamp_ms`.
The Rust producer and embedded Go library share a process and the host wall
clock. The library's UUID identifies that producer instance/process lifetime.
An optional top-level `sourceHostId` in the Dimhouse Xatu config maps the originating
host to clock telemetry; omission remains unknown. It is not a container hostname
or an assertion that the collector runs on a monitored ordinary devnet VM.

Existing source hooks and FFI values are unchanged:

- Standard gossip observer events receive a duration from Lighthouse's system
  slot clock at the existing message-observation hook and convert it with
  `as_millis()`. This is a receipt/observation timestamp, not proof of publication
  or causal transport delay. The PQ patch also has a separate `received_wall` value, but passes
  `seen_timestamp` from the slot clock into this observer. Do not confuse those
  hooks.
- Partial data-column observations/outcomes and completion events use the
  existing `SystemTime`-based millisecond helper at their respective hooks. Their
  causality differs from the original gossip receipt; the event type identifies
  the stage. The generic capture label does not collapse those meanings.

Existing clock-failure fallbacks can emit zero; this preservation change retains
that value and does not certify it as a valid observation. Analysis must reject
out-of-window values and unsynchronized/stepped-clock intervals.

The Go sidecar preserves these integer millisecond inputs, the declared basis and
identity, and its exact existing corrected timestamp. **Millisecond source
precision stays millisecond** even if an NTP correction creates finer digits.
No correction policy, clock discipline, FFI function signature, event queue limit,
channel policy, or network-duty wait changes here. Old Go libraries ignore the
additive config; old Rust builds plus a new library remain external/unknown until
the source declaration is available.

## Release dependency and reproducible validation

**Merge/release gate:** the default download remains the actual released v0.1.3,
which does not emit source-time metadata. This PR is not ready to merge as a
feature-enabled default build until a real sidecar release containing timestamp
preservation is published, `XATU_SIDECAR_VERSION` is updated to that release, and
any stale bundled/cached library is replaced. No future release version is
invented and no release/image is published by this PR.

The complete path is reviewable now using the explicit library override and
published [sidecar source commit
`719919e149b6`](https://github.com/ethDreamer/xatu-sidecar/commit/719919e149b644c6723c3e5f3ad12147ce21d42d).
That source pins a publicly available Xatu timestamp contract with verified
module checksums. Build it independently of a local workspace:

```sh
git clone https://github.com/ethDreamer/xatu-sidecar.git
git -C xatu-sidecar checkout 719919e149b644c6723c3e5f3ad12147ce21d42d
(cd xatu-sidecar && GOWORK=off go build -buildmode=c-shared -o libxatu.so .)
XATU_SIDECAR_LIB_DIR=/absolute/path/to/xatu-sidecar cargo check -p xatu
```

Use `libxatu.dylib` on macOS. The override requires the selected file to exist and
never silently downloads the default release as a fallback. No binary is committed. Old Go
libraries ignore the additive config, so an old library must not be mistaken for
a working timestamp-preservation deployment.

Validation against Lighthouse PQ `bc35acd80794ac95866d884f695ec390ab475fba`
passed `cargo check -p xatu -p network` and all 14 overlay Rust tests, including
source-clock config, payload-vote and flat message-size omission/zero behavior.
Both PQ patch files were regenerated with `scripts/save-patch.sh` and apply
cleanly to that source; their contents are identical.

An actual C Init/batch export/Shutdown smoke with the combined sidecar preserved
original millisecond time, declared host/process identity and precision together
with compressed size zero, uncompressed size 100 and `snappy_cache` provenance.
Explicit missing-library selection failed rather than falling back; valid
selection passed. These are isolated integration checks, not verification of a
running Dimhouse/TYSM image or platform host/Chrony coverage.
