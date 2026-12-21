use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use iroh::{Endpoint, EndpointAddr, endpoint::presets};
use irpc::{Client, WithChannels, channel::{mpsc, oneshot}, rpc_requests};

#[derive(Debug, Copy, Clone)]
pub struct PeerInfo {
    /// UTC time in ms logging time of initial connection to colony.
    pub connected_at_unix_ms: u128,
    /// Peer's last heartbeat.  'None' until a heartbeat arrives.
    pub last_heartbeat_unix_ms: Option<u64>
}

#[derive(Default)]
pub struct PeerTable {
    peers: HashMap<iroh::EndpointId, PeerInfo>,
    next_connection_id: u64,
}


impl PeerTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_connection(&mut self, id: iroh::EndpointId) -> PeerInfo {
        let peer = 
            PeerInfo {
                connected_at_unix_ms: SystemTime::now().duration_since(UNIX_EPOCH).expect("System time before UNIX epoch.").as_millis(),
                last_heartbeat_unix_ms: None,
            };
        self.peers.insert(id, peer);
        return peer;
    }
}