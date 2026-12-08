//! Events for the objects received over waggle, which bypass the gossipsub hooks.

use crate::emitter;
use crate::message_size::MessageSize;
use crate::observer_trait::XatuObserverTrait;
use crate::ObserverResult;
use lighthouse_network::types::{WaggleKind, WaggleTopic};
use lighthouse_network::{MessageId, PeerId};
use ssz::Encode;
use std::sync::Arc;
use std::time::Duration;
use tracing::debug;
use types::{AggregateId, EthSpec, SignedAggregateAndProof, SignedAggregateAndProofPq};

/// Records an aggregate reassembled from its header and proof chunks received over waggle as an
/// aggregate and proof event, before the beacon processor verifies it, as gossipsub aggregates
/// are. `peer_id` sent the chunk that completed it, `fork_digest` is that of its waggle topic, and
/// `seen` is the slot clock time at reassembly.
///
/// The message ID is the SSZ encoding of `id`, and the message size is the SSZ length of the
/// aggregate with `message_size_source` "waggle_reassembled".
pub fn on_waggle_aggregate_and_proof<E: EthSpec>(
    id: AggregateId,
    peer_id: PeerId,
    aggregate: &SignedAggregateAndProofPq<E>,
    fork_digest: [u8; 4],
    seen: Duration,
) {
    let Some(observer) = emitter::active_observer() else {
        return;
    };

    let aggregate = Arc::new(SignedAggregateAndProof::Pq(aggregate.clone()));
    let message_size = MessageSize::waggle_reassembled(aggregate.ssz_bytes_len());
    if let ObserverResult::Error(e) = XatuObserverTrait::on_gossip_aggregate_and_proof::<E>(
        observer,
        MessageId::new(&id.as_ssz_bytes()),
        peer_id,
        aggregate,
        seen.as_millis() as u64,
        WaggleTopic::new(WaggleKind::BeaconAggregateAndProof, fork_digest).to_string(),
        message_size,
    ) {
        debug!("Xatu error processing waggle aggregate: {}", e);
    }
}
