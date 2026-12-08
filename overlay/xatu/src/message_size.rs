use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MessageSizeSource {
    SnappyCache,
    DecompressedFallback,
    WaggleReassembled,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MessageSize {
    pub legacy: usize,
    pub compressed: Option<u32>,
    pub uncompressed: Option<u32>,
    pub source: Option<MessageSizeSource>,
}

impl MessageSize {
    pub fn from_snappy_cache(compressed: Option<usize>, uncompressed: usize) -> Self {
        Self {
            legacy: compressed.unwrap_or(uncompressed),
            compressed: compressed.and_then(|n| u32::try_from(n).ok()),
            uncompressed: u32::try_from(uncompressed).ok(),
            source: Some(if compressed.is_some() {
                MessageSizeSource::SnappyCache
            } else {
                MessageSizeSource::DecompressedFallback
            }),
        }
    }

    pub fn waggle_reassembled(uncompressed: usize) -> Self {
        Self {
            legacy: uncompressed,
            compressed: None,
            uncompressed: u32::try_from(uncompressed).ok(),
            source: Some(MessageSizeSource::WaggleReassembled),
        }
    }
}

impl From<usize> for MessageSize {
    fn from(legacy: usize) -> Self {
        Self {
            legacy,
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snappy_cache_hit() {
        let size = MessageSize::from_snappy_cache(Some(20), 100);
        assert_eq!(size.legacy, 20);
        assert_eq!(size.compressed, Some(20));
        assert_eq!(size.uncompressed, Some(100));
        assert_eq!(size.source, Some(MessageSizeSource::SnappyCache));
    }

    #[test]
    fn snappy_cache_miss() {
        let size = MessageSize::from_snappy_cache(None, 100);
        assert_eq!(size.legacy, 100);
        assert_eq!(size.compressed, None);
        assert_eq!(size.uncompressed, Some(100));
        assert_eq!(size.source, Some(MessageSizeSource::DecompressedFallback));
    }

    #[test]
    fn waggle_reassembled_size() {
        let size = MessageSize::waggle_reassembled(100);
        assert_eq!(size.legacy, 100);
        assert_eq!(size.compressed, None);
        assert_eq!(size.uncompressed, Some(100));
        assert_eq!(size.source, Some(MessageSizeSource::WaggleReassembled));
        assert_eq!(
            serde_json::to_string(&size.source).unwrap(),
            r#""waggle_reassembled""#
        );
    }

    #[test]
    fn plain_size_has_no_breakdown() {
        let size = MessageSize::from(100);
        assert_eq!(size.legacy, 100);
        assert_eq!(size.compressed, None);
        assert_eq!(size.uncompressed, None);
        assert_eq!(size.source, None);
    }
}
