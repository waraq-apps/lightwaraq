use crate::Metadata;
use crate::convert::from_shared;

pub fn parse_iptc(bytes: &[u8]) -> Metadata {
    from_shared(craft_metadata::parse_iptc(bytes))
}
