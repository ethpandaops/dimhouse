use serde::{Deserialize, Serialize};
use std::ffi::CString;
use std::os::raw::{c_char, c_int};
use std::sync::Mutex;
use tracing::debug;

// Global mutex to ensure thread-safe FFI calls
static FFI_MUTEX: Mutex<()> = Mutex::new(());

#[link(name = "xatu")]
extern "C" {
    fn Init(config_json: *const c_char) -> c_int;
    fn SendEventBatch(events_json: *const c_char) -> c_int;
    fn Shutdown();
}

// Removed thread ID tracking - not needed

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "event_type")]
pub enum EventData {
    #[serde(rename = "BEACON_BLOCK")]
    BeaconBlock {
        peer_id: String,
        message_id: String,
        topic: String,
        message_size: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        message_size_compressed: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        message_size_uncompressed: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        message_size_source: Option<crate::message_size::MessageSizeSource>,
        timestamp_ms: i64,
        slot: u64,
        epoch: u64,
        block_root: String,
        proposer_index: u64,
    },
    #[serde(rename = "ATTESTATION")]
    Attestation {
        peer_id: String,
        slot: u64,
        epoch: u64,
        attestation_data_root: String,
        subnet_id: u64,
        timestamp_ms: i64,
        message_id: String,
        should_process: bool,
        topic: String,
        message_size: u32,
        // Additional attestation data fields
        source_epoch: u64,
        source_root: String,
        target_epoch: u64,
        target_root: String,
        committee_index: u64,
        // Aggregation and signature fields
        aggregation_bits: String,
        signature: String,
        // Validator specific fields
        attester_index: u64,
    },
    #[serde(rename = "AGGREGATE_AND_PROOF")]
    AggregateAndProof {
        peer_id: String,
        slot: u64,
        epoch: u64,
        attestation_data_root: String,
        aggregator_index: u64,
        timestamp_ms: i64,
        message_id: String,
        topic: String,
        message_size: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        message_size_compressed: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        message_size_uncompressed: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        message_size_source: Option<crate::message_size::MessageSizeSource>,
        // Additional attestation data fields
        source_epoch: u64,
        source_root: String,
        target_epoch: u64,
        target_root: String,
        committee_index: u64,
        // Exact Gloas/PQ data.index, distinct from the committee-bit projection.
        // Omit for pre-Gloas or unavailable input; Some(0) is a known vote.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        original_data_index: Option<u64>,
        // Aggregation and signature fields
        aggregation_bits: String, // Hex-encoded aggregation bits
        signature: String,        // Hex-encoded signature
    },
    #[serde(rename = "BLOB_SIDECAR")]
    BlobSidecar {
        peer_id: String,
        slot: u64,
        epoch: u64,
        block_root: String,
        parent_root: String,
        state_root: String,
        proposer_index: u64,
        blob_index: u64,
        timestamp_ms: i64,
        message_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        client: Option<String>,
        topic: String,
        message_size: u32,
    },
    #[serde(rename = "DATA_COLUMN_SIDECAR")]
    DataColumnSidecar {
        peer_id: String,
        slot: u64,
        epoch: u64,
        block_root: String,
        parent_root: String,
        state_root: String,
        proposer_index: u64,
        column_index: u64,
        kzg_commitments_count: u32,
        timestamp_ms: i64,
        message_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        client: Option<String>,
        topic: String,
        message_size: u32,
    },
    #[serde(rename = "DATA_COLUMN_SIDECAR_GLOAS")]
    DataColumnSidecarGloas {
        peer_id: String,
        slot: u64,
        epoch: u64,
        block_root: String,
        column_index: u64,
        timestamp_ms: i64,
        message_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        client: Option<String>,
        topic: String,
        message_size: u32,
    },
    #[serde(rename = "EXECUTION_PAYLOAD_ENVELOPE")]
    ExecutionPayloadEnvelope {
        peer_id: String,
        slot: u64,
        epoch: u64,
        builder_index: u64,
        beacon_block_root: String,
        block_hash: String,
        state_root: String,
        timestamp_ms: i64,
        message_id: String,
        topic: String,
        message_size: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        message_size_compressed: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        message_size_uncompressed: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        message_size_source: Option<crate::message_size::MessageSizeSource>,
    },
    #[serde(rename = "EXECUTION_PAYLOAD_BID")]
    ExecutionPayloadBid {
        peer_id: String,
        slot: u64,
        epoch: u64,
        builder_index: u64,
        block_hash: String,
        parent_block_hash: String,
        value: u64,
        execution_payment: u64,
        fee_recipient: String,
        gas_limit: u64,
        blob_kzg_commitment_count: u32,
        timestamp_ms: i64,
        message_id: String,
        topic: String,
        message_size: u32,
    },
    #[serde(rename = "PAYLOAD_ATTESTATION_MESSAGE")]
    PayloadAttestationMessage {
        peer_id: String,
        slot: u64,
        epoch: u64,
        validator_index: u64,
        beacon_block_root: String,
        payload_present: bool,
        blob_data_available: bool,
        timestamp_ms: i64,
        message_id: String,
        topic: String,
        message_size: u32,
    },
    #[serde(rename = "PROPOSER_PREFERENCES")]
    ProposerPreferences {
        peer_id: String,
        slot: u64,
        epoch: u64,
        validator_index: u64,
        fee_recipient: String,
        target_gas_limit: u64,
        timestamp_ms: i64,
        message_id: String,
        topic: String,
        message_size: u32,
    },
    #[serde(rename = "PARTIAL_DATA_COLUMN")]
    PartialDataColumn(PartialDataColumnPart),
    #[serde(rename = "DATA_COLUMN_COMPLETED")]
    DataColumnCompleted(DataColumnCompletion),
    #[serde(rename = "PARTIAL_DATA_COLUMN_OUTCOME")]
    PartialDataColumnOutcome(PartialDataColumnVerdict),
}

/// One gossipsub partial messages extension part on a data column topic. `slot` is 0 when unknown
/// and bitmaps are 0x-prefixed hex SSZ bitlists.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct PartialDataColumnPart {
    pub timestamp_ms: i64,
    pub direction: String,
    pub capture_point: String,
    pub peer_id: String,
    pub topic: String,
    pub group_id: String,
    pub group_version: u32,
    pub block_root: String,
    pub slot: u64,
    pub column_index: u64,
    pub has_message: bool,
    pub message_size: u32,
    pub cells_count: u32,
    pub cells_bitmap: String,
    pub bitmap_length: u32,
    pub has_header: bool,
    pub kzg_commitments_count: u32,
    pub proposer_index: u64,
    pub has_metadata: bool,
    pub metadata_size: u32,
    pub metadata_available_count: u32,
    pub metadata_requests_count: u32,
    pub metadata_available: String,
    pub metadata_requests: String,
}

/// A custody data column becoming fully available. `peer_id` is empty when no peer completed it.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct DataColumnCompletion {
    pub timestamp_ms: i64,
    pub peer_id: String,
    pub topic: String,
    pub block_root: String,
    pub slot: u64,
    pub column_index: u64,
    pub completed_via: String,
    pub cells_total: u32,
    pub cells_from_gossip: u32,
    pub cells_from_el: u32,
    pub contributing_peers: u32,
    pub kzg_commitments_count: u32,
}

/// The validation verdict for one received partial data column message. `slot` is 0 when unknown.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct PartialDataColumnVerdict {
    pub timestamp_ms: i64,
    pub peer_id: String,
    pub topic: String,
    pub group_id: String,
    pub block_root: String,
    pub slot: u64,
    pub column_index: u64,
    pub stage: String,
    pub outcome: String,
    pub reason: String,
    pub cells_count: u32,
    pub new_cells_count: u32,
}

pub struct XatuFFI;

impl XatuFFI {
    pub fn init_with_runtime(config: &crate::config::FullConfigWithRuntime) -> Result<(), String> {
        let config_yaml = serde_yaml::to_string(config)
            .map_err(|e| format!("Failed to serialize config: {}", e))?;

        // Lock mutex to ensure thread-safe FFI call
        let _guard = FFI_MUTEX
            .lock()
            .map_err(|e| format!("Failed to lock mutex: {}", e))?;

        let c_config =
            CString::new(config_yaml).map_err(|e| format!("Failed to create CString: {}", e))?;

        unsafe {
            let result = Init(c_config.as_ptr());
            match result {
                0 => Ok(()),
                -1 => Err("Failed to parse configuration".to_string()),
                -2 => Err("Failed to create sink".to_string()),
                -3 => Err("Failed to start sink".to_string()),
                -4 => Err("Network info not provided".to_string()),
                _ => Err(format!("Failed to initialize: error code {}", result)),
            }
        }
    }

    pub fn send_event_batch(events: Vec<EventData>) -> Result<(), String> {
        if events.is_empty() {
            return Ok(());
        }

        // Thread verification removed - not needed for this issue

        let event_count = events.len();
        // Serialize outside of unsafe block
        let json_data = serde_json::to_string(&events)
            .map_err(|e| format!("Failed to serialize events: {}", e))?;

        // Lock mutex to ensure thread-safe FFI call
        let _guard = FFI_MUTEX
            .lock()
            .map_err(|e| format!("Failed to lock mutex: {}", e))?;

        // Create CString and keep it alive for the FFI call
        let c_json =
            CString::new(json_data).map_err(|e| format!("Failed to create CString: {}", e))?;

        unsafe {
            let result = SendEventBatch(c_json.as_ptr());
            match result {
                0 => {
                    debug!("Successfully sent batch of {} events", event_count);
                    Ok(())
                }
                -1 => Err("Forwarder not initialized".to_string()),
                -2 => Err("Failed to parse event data".to_string()),
                -3 => Err("Failed to send event".to_string()),
                -4 => Err("Server returned error".to_string()),
                _ => Err(format!("Unknown error code: {}", result)),
            }
        }
    }

    pub fn close() {
        unsafe {
            Shutdown();
        }
    }
}

impl Drop for XatuFFI {
    fn drop(&mut self) {
        Self::close();
    }
}

#[cfg(test)]
mod payload_vote_tests {
    use super::EventData;

    #[test]
    fn aggregate_json_distinguishes_missing_from_zero() {
        let fixture = serde_json::json!({
            "event_type": "AGGREGATE_AND_PROOF", "peer_id": "peer", "slot": 32,
            "epoch": 1, "attestation_data_root": "0x01", "aggregator_index": 88,
            "timestamp_ms": 1, "message_id": "message", "topic": "topic", "message_size": 1,
            "source_epoch": 0, "source_root": "0x02", "target_epoch": 1, "target_root": "0x03",
            "committee_index": 11, "aggregation_bits": "0x07", "signature": "0x"
        });
        for vote in [None, Some(0), Some(1), Some(2), Some(u64::MAX)] {
            let mut input = fixture.clone();
            if let Some(value) = vote {
                input["original_data_index"] = value.into();
            }
            let event: EventData = serde_json::from_value(input).unwrap();
            let output = serde_json::to_value(event).unwrap();
            assert_eq!(output["committee_index"], 11);
            assert_eq!(
                output.get("original_data_index").and_then(|v| v.as_u64()),
                vote
            );
            assert_eq!(output.get("original_data_index").is_some(), vote.is_some());
        }
        let mut input = fixture;
        input["original_data_index"] = serde_json::Value::Null;
        let event: EventData = serde_json::from_value(input).unwrap();
        assert!(serde_json::to_value(event)
            .unwrap()
            .get("original_data_index")
            .is_none());
    }
}

#[cfg(test)]
mod message_size_tests {
    use super::EventData;
    use crate::MessageSize;

    fn envelope(size: MessageSize) -> serde_json::Value {
        serde_json::to_value(EventData::ExecutionPayloadEnvelope {
            peer_id: "peer".into(),
            slot: 1,
            epoch: 0,
            builder_index: 2,
            beacon_block_root: "0x01".into(),
            block_hash: "0x02".into(),
            state_root: "0x03".into(),
            timestamp_ms: 1,
            message_id: "message".into(),
            topic: "topic".into(),
            message_size: size.legacy as u32,
            message_size_compressed: size.compressed,
            message_size_uncompressed: size.uncompressed,
            message_size_source: size.source,
        })
        .unwrap()
    }

    #[test]
    fn sizes_serialize_flat_and_omit_unknowns() {
        let hit = envelope(MessageSize::from_snappy_cache(Some(0), 100));
        assert_eq!(hit["message_size"], 0);
        assert_eq!(hit["message_size_compressed"], 0);
        assert_eq!(hit["message_size_uncompressed"], 100);
        assert_eq!(hit["message_size_source"], "snappy_cache");

        let miss = envelope(MessageSize::from_snappy_cache(None, 100));
        assert!(miss.get("message_size_compressed").is_none());
        assert_eq!(miss["message_size_uncompressed"], 100);
        assert_eq!(miss["message_size_source"], "decompressed_fallback");

        let plain = envelope(MessageSize::from(100));
        assert_eq!(plain["message_size"], 100);
        assert!(plain.get("message_size_compressed").is_none());
        assert!(plain.get("message_size_uncompressed").is_none());
        assert!(plain.get("message_size_source").is_none());
    }
}
