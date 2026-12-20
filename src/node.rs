use std::collections::HashMap;
use iroh::{Endpoint, EndpointAddr, endpoint::presets};
use irpc::{Client, WithChannels, channel::{mpsc, oneshot}, rpc_requests};

pub struct PeerInfo {
    /// UTC time in ms logging time of initial connection to colony.
    pub connected_at_unix_ms: u64,
    /// Peer's last heartbeat.  'None' until a heartbeat arrives.
    pub last_heartbeat_unix_ms: Option<u64>
}

pub struct PeerTable {
    peers: HashMap<iroh::EndpointId, PeerInfo>,
    next_connection_id: u64,
}

impl PeerTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_connection
}