# Decoded gossip object sizes (PQ patch)

The `pq-devnet-1` and `pq-devnet-2` patches keep the optional compressed length from the existing
Snappy size cache and the already available decompressed SSZ length. They export
both for decoded blocks, aggregates and envelopes. Existing `message_size` stays
compressed on cache hit and decompressed on miss for backward compatibility.

New JSON `message_size_provenance` contains optional `compressed_bytes`, optional
`uncompressed_bytes`, and `source` (`snappy_cache` or `decompressed_fallback`).
Missing compressed length is omitted, never guessed or recompressed. A measured
zero is preserved; values exceeding UInt32 are omitted rather than wrapped.
The lengths exclude RPC/protobuf and transport framing. Because the existing
cache keys by topic and decompressed content, its compressed size describes a
matching cached encoding, not necessarily one exact received copy. This is object
size provenance, not complete RX/TX traffic measurement.

Other patch variants still pass a legacy integer through the compatible adapter
and do not claim provenance. No changes to timestamp capture/correction are needed.

Companion changes: [Xatu #1007](https://github.com/ethpandaops/xatu/pull/1007) and [xatu-sidecar #24](https://github.com/ethpandaops/xatu-sidecar/pull/24).

## Release dependency — do not deploy this draft unchanged

The producer fields require the corresponding xatu-sidecar conversion and Xatu
schema/storage/query changes. This draft deliberately retains the real current
`v0.1.2` sidecar pin instead of inventing a future release. That old library ignores
the new JSON fields. Before making this PR ready:

1. Merge/deploy the Xatu size-provenance schema/writer changes.
2. Merge the sidecar conversion, replace its temporary Xatu fork pin with the
   canonical commit, and publish an actual sidecar release.
3. Update `XATU_SIDECAR_VERSION` in `overlay/xatu/build.rs` to that release and
   rebuild. Verify all three decoded event types carry the optional fields.
4. Deploy the matching collector image and check non-NULL size/source coverage.

If raw timestamp work changes the same sidecar pin first, choose a release that
contains both changes. The size feature itself does not require timestamps.

Validation: apply patch to `sigp/lighthouse` PQ source; `cargo check -p xatu -p
network`; `cargo test -p xatu message_size::tests`. Test the sidecar conversion
separately against the same new protobuf dependency.
