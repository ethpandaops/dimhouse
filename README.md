# Dimhouse

Patch-based overlay for integrating [Xatu Sidecar](https://github.com/ethpandaops/xatu-sidecar) observability into [Lighthouse](https://github.com/sigp/lighthouse).

## Original aggregate payload votes

Gloas/PQ aggregate events now include optional `original_data_index` in the
Rust-to-sidecar JSON, separately from the existing committee index. It is the
exact original `AttestationData.index`: zero is preserved, malformed values
remain observable, and Base/Electra events omit the field. Older JSON inputs
without the field still deserialize.

This requires an xatu-sidecar release containing
[the matching optional-input and protobuf change](https://github.com/ethpandaops/xatu-sidecar/pull/22). **The currently pinned v0.1.1 does not export this
field.** After that dependency is released, update `XATU_SIDECAR_VERSION` in
`overlay/xatu/build.rs`, remove any cached `libxatu.so`/`libxatu.dylib` from the
build input, and rebuild/redeploy the platform Dimhouse observer. Merely
updating the Xatu server or restarting the existing observer image is not
sufficient. Server/consumer schema and ClickHouse migration 031 must also be
present; historical rows remain NULL.

## Gloas (ePBS)

On top of the pre-Gloas gossip events, the router forwards the EIP-7732 gossip topics to xatu (requires xatu-sidecar v0.0.7 or later):

| gossip topic | xatu event |
|---|---|
| `execution_payload` | `LIBP2P_TRACE_GOSSIPSUB_EXECUTION_PAYLOAD_ENVELOPE` |
| `execution_payload_bid` | `LIBP2P_TRACE_GOSSIPSUB_EXECUTION_PAYLOAD_BID` |
| `payload_attestation_message` | `LIBP2P_TRACE_GOSSIPSUB_PAYLOAD_ATTESTATION_MESSAGE` |
| `proposer_preferences` | `LIBP2P_TRACE_GOSSIPSUB_PROPOSER_PREFERENCES` |
| `data_column_sidecar_*` (Gloas shape) | `LIBP2P_TRACE_GOSSIPSUB_DATA_COLUMN_SIDECAR` |

## Partial data columns

Lighthouse v8.3.0 disseminates PeerDAS columns cell by cell with the gossipsub partial messages extension (`--enable-partial-columns`, on by default). A column assembled from cells never arrives as a gossip message, so the `release-v8.3.0` and `unstable` patches export these instead:

| xatu event | Emitted when |
|---|---|
| `LIBP2P_TRACE_GOSSIPSUB_PARTIAL_DATA_COLUMN` | A partial part reaches Lighthouse (`RECV`, including metadata-only parts and parts that fail to decode) or Lighthouse hands its partials to gossipsub for publishing (`SEND`, no peer). Capture point is `APP`: gossipsub has already dropped redundant parts. |
| `LIBP2P_TRACE_DATA_COLUMN_COMPLETED` | A custody column becomes complete via full gossip, partial gossip, the EL (`getBlobs`) or reconstruction. Reported once per block root and column. |
| `LIBP2P_TRACE_GOSSIPSUB_PARTIAL_DATA_COLUMN_OUTCOME` | A received partial is decoded and verified (`ACCEPT`, `IGNORE` or `REJECT`, with the Lighthouse error variant as the reason). |

`cells_from_el` on completions is derived as the cells not received through accepted partials. These events need xatu-sidecar v0.0.8 or later. The overlay only compiles them against Lighthouse versions with the fork-aware partial types (`xatu_partial_columns` cfg in `overlay/xatu/build.rs`).

## Overview

Dimhouse uses a **patch + overlay** approach instead of maintaining a full fork. The repo stores only custom code and small patches; upstream Lighthouse is cloned fresh each build.

### Repository Structure

```
dimhouse/
├── overlay/                      # Custom code (copied into upstream clone)
│   └── xatu/                     # Xatu Sidecar crate for Lighthouse integration
├── patches/
│   └── sigp/lighthouse/
│       ├── unstable.patch              # Base patch: gossip hooks, xatu init, CLI flag
│       ├── unstable-8e0aeef.patch      # Same patch on unstable at 8e0aeef (bogota-devnet-2, before the Router removal)
│       ├── unstable-01-optimistic.patch # Extension: bypass EL validation for observation
│       ├── v8.2.2.patch                # Same patch rebased onto the v8.2.2 release tag
│       ├── v8.3.0-rc.0.patch           # Same patch rebased onto the v8.3.0-rc.0 tag
│       ├── release-v8.3.0.patch        # Same patch on the release-v8.3.0 branch (router merged into NetworkService)
│       └── v8.3.2.patch                # Same patch on the v8.3.2 tag (Gloas unscheduled on Hoodi again)
├── ci/
│   ├── Dockerfile.ethpandaops    # Custom Dockerfile (replaces upstream)
│   ├── Dockerfile.<ref>          # Per-ref Dockerfile, used instead when present
│   └── disable-upstream-workflows.sh
├── .github/workflows/
│   ├── check-patches.yml         # Daily: verify patches apply + build
│   ├── docker.yml                # On push/release: build + push Docker image
│   └── validate-patches.yml      # On PR: validate patch file structure
├── scripts/
│   ├── dimhouse-build.sh         # Full orchestrator: clone -> patch -> build
│   ├── apply-dimhouse-patch.sh   # Apply patches + overlay + deps
│   ├── save-patch.sh             # Regenerate patches from modified clone
│   ├── update-deps.sh            # Cargo.toml dep/feature injection via sed
│   └── validate-patch.sh         # Patch file structural validation
├── example-xatu-config.yaml      # Xatu configuration template
├── kurtosis-config.yaml          # Kurtosis testnet configuration
└── .gitignore                    # Ignore lighthouse/ working directory
```

## Quick Start

### Build

```bash
# Full build: clone upstream -> apply patches -> build binary
./scripts/dimhouse-build.sh -r sigp/lighthouse -b unstable

# The binary will be at lighthouse/target/release/lighthouse
```

### Docker

```bash
# Prepare patched source (skip Rust build, let Docker handle it)
./scripts/dimhouse-build.sh -r sigp/lighthouse -b unstable --skip-build

# Build Docker image from the patched source
cd lighthouse && docker build -t ethpandaops/dimhouse:latest .
```

### Run

```bash
lighthouse beacon_node --xatu-config /path/to/xatu-config.yaml [other options]
```

The configuration file should be based on [`example-xatu-config.yaml`](example-xatu-config.yaml).

## Scripts

| Script | Purpose |
|---|---|
| `dimhouse-build.sh` | Full orchestrator: clone upstream, apply patches + overlay, build |
| `apply-dimhouse-patch.sh` | Apply patches to an existing lighthouse clone + copy overlay + deps |
| `save-patch.sh` | Regenerate patches from a modified lighthouse clone |
| `update-deps.sh` | Inject Cargo.toml dependencies and features via sed |
| `validate-patch.sh` | Validate patch file structure (hunk counts, etc.) |
| `disable-upstream-workflows.sh` | Rename upstream CI workflows to `.disabled` |

### dimhouse-build.sh

```bash
./scripts/dimhouse-build.sh -r <org/repo> -b <branch> [-c <commit>] [--ci] [--skip-build]
```

**Options:**
- `-r, --repo`: Repository in format `org/repo`
- `-b, --branch`: Branch name, tag, or commit hash
- `-c, --commit`: Pin to specific upstream commit SHA
- `--ci`: CI mode (non-interactive, auto-clean, auto-update patches)
- `--skip-build`: Skip `cargo build`, exit after applying patches (for Docker CI)

## How It Works

### Custom Code as Overlay

`overlay/xatu/` is the Xatu Sidecar crate, **copied** into the upstream clone at build time. It is never part of the patch.

### Dependencies via Script

Instead of patching `Cargo.toml` files (which break on every upstream dependency change), `update-deps.sh` uses idempotent sed commands to inject:

- `xatu = { path = "../../xatu" }` into `beacon_node/network/Cargo.toml`
- `network = { workspace = true }` and `disable-backfill` feature into `beacon_node/Cargo.toml`
- `disable-backfill` feature into `lighthouse/Cargo.toml`

### CI Workflow Disabling

Instead of patching workflow renames, a simple script renames all non-dimhouse workflows to `.disabled`.

### Dockerfile as Overlay

Instead of patching the upstream Dockerfile, `ci/Dockerfile.ethpandaops` is copied over the upstream Dockerfile during apply.

A ref that needs a different image has its own `ci/Dockerfile.<ref>`, which is used instead. `ci/Dockerfile.pq-devnet-0` builds with the devnet's Rust toolchain and features and adds the `leanvm-sidecar` prover and the `lighthouse-pq-bn` wrapper, since PQ Lighthouse needs `--pq-prover-socket`. Run the beacon node there as `lighthouse-pq-bn <beacon_node flags>` (`LEANVM_THREADS` sets the prover's threads).

### Patches

The actual patch surface is minimal (Rust source only):
- **`unstable.patch`** (~490 lines): Adds gossip message size tracking, xatu chain initialization, gossip event forwarding, `--xatu-config` CLI flag, and rpath setup
- **`unstable-01-optimistic.patch`** (~130 lines): Bypasses EL validation for observation-only nodes

## Development

### Adding a new feature

#### New files (overlay)

Self-contained new code goes in `overlay/xatu/`. These files are copied verbatim into the upstream clone at build time.

```bash
vim overlay/xatu/new_feature.rs
git add overlay/
git commit -m "feat: add new feature"
```

#### Modifying upstream files (patch)

If your feature requires changing existing upstream Rust source:

```bash
# 1. Build to get the working upstream clone
./scripts/dimhouse-build.sh -r sigp/lighthouse -b unstable

# 2. Edit upstream files in the clone
vim lighthouse/beacon_node/network/src/router.rs

# 3. Regenerate the patch
./scripts/save-patch.sh -r sigp/lighthouse -b unstable lighthouse

# 4. Commit the updated patch
git add patches/
git commit -m "feat: add new-feature wiring to base patch"
```

Changes are folded into `unstable.patch`. If the change is logically separate, create a new extension patch named `unstable-02-your-feature.patch` and it will be picked up automatically in alphabetical order.

#### New dependency

Edit `scripts/update-deps.sh` and add the sed injection for the new Cargo.toml entry.

> **Tip:** Most features are overlay files + maybe a new dependency. Touching upstream files should be rare and minimal -- the less patch surface, the fewer sync conflicts.

### Fixing a patch conflict

When upstream changes the same lines our patches touch, `apply-dimhouse-patch.sh` will fail. To fix:

```bash
# 1. Run the build -- it will show exactly which hunks failed
./scripts/dimhouse-build.sh -r sigp/lighthouse -b unstable

# 2. Fix the conflicts in the upstream clone
vim lighthouse/beacon_node/network/src/router.rs

# 3. Regenerate the patch
./scripts/save-patch.sh -r sigp/lighthouse -b unstable lighthouse

# 4. Commit the updated patch
git add patches/
git commit -m "fix: update patches for upstream changes"
```

### Dropping a patch

Extension patches are independently droppable. If upstream incorporates a fix:

```bash
git rm patches/sigp/lighthouse/unstable-01-optimistic.patch
git commit -m "chore: drop optimistic patch, merged upstream"
```

## Testing with Kurtosis

Run a local multi-client Ethereum testnet to verify xatu sidecar integration end-to-end.

### Prerequisites

- [Kurtosis CLI](https://docs.kurtosis.com/install/) installed
- Docker running
- Dimhouse Docker image built locally (see [Docker](#docker) section above)

### Run

```bash
# Build the Docker image first (if not already built)
./scripts/dimhouse-build.sh -r sigp/lighthouse -b unstable --skip-build
cd lighthouse && docker build -f Dockerfile -t ethpandaops/dimhouse:latest . && cd ..

# Run the testnet (ethereum-package is fetched automatically by kurtosis)
kurtosis run github.com/ethpandaops/ethereum-package --args-file kurtosis-config.yaml --enclave dimhouse
```

### View xatu sidecar logs

```bash
# List services to find the dimhouse CL service name
kurtosis enclave inspect dimhouse

# View logs (service name is typically cl-1-lighthouse-nethermind)
kurtosis service logs dimhouse cl-1-lighthouse-nethermind

# Follow logs in real-time
kurtosis service logs dimhouse cl-1-lighthouse-nethermind --follow
```

Xatu events appear as `stdout sink event` log lines containing JSON with event types like `LIBP2P_TRACE_GOSSIPSUB_BEACON_BLOCK` and `LIBP2P_TRACE_GOSSIPSUB_AGGREGATE_AND_PROOF`.

To filter just the xatu events from Docker logs directly:
```bash
docker ps --filter "name=cl-1-lighthouse" --format '{{.ID}}' | xargs -I{} docker logs {} 2>&1 | grep "stdout sink event"
```

### View the chain

Dora explorer is included -- find its URL with:
```bash
kurtosis enclave inspect dimhouse
# Look for the dora service port mapping
```

### Cleanup

```bash
kurtosis enclave rm -f dimhouse
```

## CI

| Workflow | Trigger | What it does |
|---|---|---|
| `check-patches.yml` | Daily (cron) | Clones upstream, applies patches, builds. Auto-commits if patches needed updating |
| `docker.yml` | Push to master or a network branch / release / manual | Builds + pushes multi-arch Docker image to `ethpandaops/dimhouse:<tag>` |
| `devnet-branches.yml` | Hourly (cron) / manual / PR (dry run) | Creates a network branch for every devnet that lacks one |
| `validate-patches.yml` | PR | Validates patch file structure (hunk counts, etc.) |

### Devnet images

Every ethpandaops devnet that runs Lighthouse gets `ethpandaops/dimhouse:<network>`, built from branch `<network>` of this repo. A devnet's network name is `<class>-<dir>`, from the repo `ethpandaops/<class>-devnets` and a directory under its `kubernetes/`, such as `glamsterdam-devnet-8` for `glamsterdam-devnets/kubernetes/devnet-8`. A directory that already starts with `<class>-` is the name as is: `pk-devnets/kubernetes/pk-devnet-0` is `pk-devnet-0`.

A network branch has a `network.env` naming the Lighthouse source to build:

```bash
NETWORK=glamsterdam-devnet-8
LIGHTHOUSE_REPO=sigp/lighthouse
LIGHTHOUSE_REF=v8.3.1
LIGHTHOUSE_COMMIT=          # optional: a full SHA to pin within LIGHTHOUSE_REF
```

When `LIGHTHOUSE_COMMIT` is set and `patches/<org>/<repo>/<ref>-<sha7>.patch` exists for it, that patch is applied instead of `<ref>.patch`, so a devnet pinned to an older commit keeps building after `<ref>.patch` moves on (`apply-dimhouse-patch.sh` picks `<ref>-<sha7>.patch` whenever the checked-out commit matches).

Each push to the branch (or dispatch of `docker.yml` on it) publishes `<network>` and `<network>-<sha7>`. Network images have no `-backfill` variant.

`devnet-branches.yml` runs `scripts/devnet-branches.py` hourly. For each devnet without a branch it resolves the `lighthouse` image in `ansible/inventories/<dir>/group_vars/all/images.yaml` to a source repo and ref through [eth-client-docker-image-builder](https://github.com/ethpandaops/eth-client-docker-image-builder), applies the patch and overlay to it (trying `patches/<org>/<repo>/<ref>.patch` first, then the other patches), and if one applies, pushes branch `<network>` from master with that patch and `network.env`, then dispatches `docker.yml` on it. It never changes an existing branch. Devnets it can't resolve, or where no patch applies, are listed in the job summary; to add one, commit a rebased `patches/<org>/<repo>/<ref>.patch` to master and the next run creates the branch. To see what it would do:

```bash
GH_TOKEN=$(gh auth token) python3 scripts/devnet-branches.py --dry-run
```

### Building a pinned Lighthouse release

`docker.yml` builds lighthouse `unstable` by default. To build against a release tag that has a matching `patches/sigp/lighthouse/<ref>.patch`, dispatch it manually:

```bash
gh workflow run docker.yml -R ethpandaops/dimhouse --ref master -f lighthouse_ref=v8.2.2
```

Non-`unstable` builds are tagged `<ref>-<sha7>` and `<ref>-<sha7>-backfill` and never update `latest`/`latest-backfill`.

## Requirements

- Rust/Cargo 1.91+ (lighthouse MSRV from release-v8.3.0 onwards)
- Git
- Bash
- cmake (required for building native dependencies)
- GitHub CLI (`gh`) for release creation in CI

### macOS-Specific Requirements

Building on macOS requires additional setup since pre-built xatu-sidecar libraries are only available for Linux:

1. **Go 1.21+** - Required to build xatu-sidecar from source
2. **Xcode Command Line Tools** - For `install_name_tool`

## Local macOS Development

The xatu-sidecar releases only include Linux binaries. For local macOS development, you need to build the library from source:

### 1. Build xatu-sidecar library

```bash
cd /tmp
git clone https://github.com/ethpandaops/xatu-sidecar.git
cd xatu-sidecar
CGO_ENABLED=1 go build -buildmode=c-shared -o libxatu.dylib .

# Fix the install name for proper dynamic loading
install_name_tool -id "@rpath/libxatu.dylib" libxatu.dylib
```

### 2. Build lighthouse with dimhouse patches

```bash
./scripts/dimhouse-build.sh -r sigp/lighthouse -b unstable

# The build will fail trying to download darwin binary, so manually copy the library:
cp /tmp/xatu-sidecar/libxatu.dylib lighthouse/xatu/src/

# Build lighthouse
cd lighthouse
cargo build --release
```

### 3. Run the binary

The built binary will be at `lighthouse/target/release/lighthouse`. The `libxatu.dylib` must be in the same directory as the binary:

```bash
cp lighthouse/xatu/src/libxatu.dylib lighthouse/target/release/
./lighthouse/target/release/lighthouse --version
```

### Troubleshooting macOS Builds

**Library not loaded error**: Ensure `libxatu.dylib` is in the same directory as the lighthouse binary and has the correct install name (`@rpath/libxatu.dylib`). Check with:
```bash
otool -D libxatu.dylib  # Should show: @rpath/libxatu.dylib
otool -L lighthouse | grep xatu  # Should show: @rpath/libxatu.dylib
```

**Rust version too old**: Update with `rustup update stable` (needs 1.88+)

**cmake not found**: Install with `brew install cmake`
