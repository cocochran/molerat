use std::collections::HashMap;
use std::{str, string};
use std::time::{SystemTime, UNIX_EPOCH};
use iroh::{Endpoint, EndpointAddr, endpoint::presets};
use irpc::{Client, WithChannels, channel::{mpsc, oneshot}, rpc_requests};

pub fn record_current_time() -> u128 {
    return SystemTime::now().duration_since(UNIX_EPOCH).expect("System time before UNIX epoch.").as_millis();
}


pub struct Node {
    pub name: String,
    pub peer_table: PeerTable,
    pub dram: u64,
    pub vram: u64,
    pub disk: u64,
}

pub fn get_device_name() -> String {
    todo!();
}

#[derive(Debug, Copy, Clone)]
pub struct PeerInfo {
    /// UTC time in ms logging time of initial connection to colony.
    pub connected_at_unix_ms: u128,
    /// Peer's last heartbeat.  'None' until a heartbeat arrives.
    pub last_heartbeat_unix_ms: Option<u128>
}

#[derive(Default)]
pub struct PeerTable {
    peers: HashMap<iroh::EndpointId, PeerInfo>,
}


impl PeerTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_connection(&mut self, id: iroh::EndpointId) -> PeerInfo {
        return self.record_connection_at(id, record_current_time());
    }

        pub fn record_connection_at(&mut self, id: iroh::EndpointId, time: u128) -> PeerInfo {
        let peer_info = 
            PeerInfo {
                connected_at_unix_ms: time,
                last_heartbeat_unix_ms: None,
            };
        self.peers.insert(id, peer_info);
        return peer_info;
    }

    pub fn record_heartbeat(&mut self, node_id: iroh::EndpointId) -> Option<u128> {
        let time = record_current_time();
        if self.peers.contains_key(&node_id) == false { 
            return None; 
        }

        let peer_info: &mut PeerInfo = self.peers.get_mut(&node_id).unwrap();
        peer_info.last_heartbeat_unix_ms = Some(time);

        return Some(time);
    }
}