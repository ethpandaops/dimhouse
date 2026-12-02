use serde::{Deserialize, Serialize};

/// Existing reported length plus optional exact payload-size provenance.
#[derive(Clone, Copy, Debug)]
pub struct MessageSize {
    pub legacy: usize,
    pub provenance: Option<MessageSizeProvenance>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct MessageSizeProvenance {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compressed_bytes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uncompressed_bytes: Option<u32>,
    pub source: MessageSizeSource,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MessageSizeSource {
    SnappyCache,
    DecompressedFallback,
}

impl MessageSize {
    /// Uses lengths already exposed at the inbound Snappy/SSZ boundary.
    pub fn from_snappy_cache(compressed: Option<usize>, uncompressed: usize) -> Self {
        Self {
            legacy: compressed.unwrap_or(uncompressed),
            provenance: Some(MessageSizeProvenance {
                compressed_bytes: compressed.and_then(|n| u32::try_from(n).ok()),
                uncompressed_bytes: u32::try_from(uncompressed).ok(),
                source: if compressed.is_some() {
                    MessageSizeSource::SnappyCache
                } else {
                    MessageSizeSource::DecompressedFallback
                },
            }),
        }
    }
}

impl From<usize> for MessageSize {
    fn from(legacy: usize) -> Self {
        Self {
            legacy,
            provenance: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_hit_miss_zero_and_legacy() {
        let hit = MessageSize::from_snappy_cache(Some(20), 100);
        assert_eq!(hit.legacy, 20);
        let p = hit.provenance.expect("provenance");
        assert_eq!(p.compressed_bytes, Some(20));
        assert_eq!(p.uncompressed_bytes, Some(100));
        assert_eq!(p.source, MessageSizeSource::SnappyCache);
        let miss = MessageSize::from_snappy_cache(None, 100);
        assert_eq!(miss.legacy, 100);
        let json = serde_json::to_value(miss.provenance).expect("json");
        assert!(json.get("compressed_bytes").is_none());
        assert_eq!(json["uncompressed_bytes"], 100);
        assert_eq!(json["source"], "decompressed_fallback");
        let zero = MessageSize::from_snappy_cache(Some(0), 0);
        assert_eq!(
            zero.provenance.expect("provenance").compressed_bytes,
            Some(0)
        );
        assert!(MessageSize::from(100).provenance.is_none());
    }
}
