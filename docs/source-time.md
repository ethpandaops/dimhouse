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

## Building the unpublished change locally

The default released library remains v0.1.1 for backward compatibility. That old
library does not emit source-time metadata. The new local override explicitly
selects an unreleased library without silently downloading a fallback:

```sh
XATU_SIDECAR_LIB_DIR=/absolute/path/to/local/library cargo check -p xatu
```

The directory must contain `libxatu.dylib` on macOS or `libxatu.so` on Linux, built
from the companion xatu-sidecar source-time branch and its Xatu shared-contract
dependency. Missing explicit libraries fail the build. No binary is committed.
A future rollout must either provide the new library through this override or
pin a real new sidecar release and replace any stale bundled library; no new
release or deployed image is claimed by this branch.

Local tests check old config compatibility, explicit host forwarding and exact
serialized sourceClock keys. The overlay was compiled and tested against the
isolated Lighthouse PQ `b0a90e94271720a1ff88117d102d748c0f59cc36` checkout, and the
new Go library was built and linked. Source-level coverage is not a verification
of a running Dimhouse/TYSM image or platform host Chrony coverage.
