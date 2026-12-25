use std::collections::HashMap;
use iroh::EndpointId;
use std::time::{SystemTime, UNIX_EPOCH};
use sysinfo::{Disks, Gpus};
use whoami::{devicename};

pub fn record_current_time() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).expect("System time before UNIX epoch.").as_millis()
}
#[derive(Default)]
pub struct Node {
    pub name: String,
    pub node_id: u32,
    pub peer_table: PeerTable,
    pub dram: u64,
    pub vram: u64,
    pub disk: u64,
    pub is_coordinator: bool
}

impl Node {
    pub fn new(id:u32, is_coordinator: bool) -> Option<Self> {
        let mut node: Node = Self::default();
        let name: Result<String, whoami::Error> = devicename();
        if name.is_err() {
            return None
        }

        node.name = name.unwrap();
        node.node_id = id;
        if let Ok(sys) = sysinfo::System::new_all(){
            node.dram = sys.total_memory();
        }

        if let Ok(gpus) = Gpus::new_with_refreshed_list(){
            let mut total_memory: u64 = 0;
            for gpu in &*gpus {
                if gpu.total_memory().is_some() {
                    total_memory += gpu.total_memory().unwrap();
                }
            } 
            node.vram = total_memory;
        }

        if let Ok(disks) = Disks::new_with_refreshed_list() {
            let mut total_disk: u64 = 0;
            for disk in &*disks {
                total_disk += disk.available_space();
            }
            node.disk = total_disk;
        }
        
        node.is_coordinator = is_coordinator;
        
        Some(node)
    }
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

    pub fn record_connection(&mut self, connection_id: iroh::EndpointId) -> PeerInfo {
        self.record_connection_at(connection_id, record_current_time())
    }

        pub fn record_connection_at(&mut self, connection_id: iroh::EndpointId, time: u128) -> PeerInfo {
        let peer_info = 
            PeerInfo {
                connected_at_unix_ms: time,
                last_heartbeat_unix_ms: None,
            };
        self.peers.insert(connection_id, peer_info);
        peer_info
    }

    pub fn record_heartbeat(&mut self, connection_id: iroh::EndpointId) -> Option<u128> {
        let time = record_current_time();
        if self.peers.contains_key(&connection_id) == false { 
            return None; 
        }

        let peer_info: &mut PeerInfo = self.peers.get_mut(&connection_id).unwrap();
        peer_info.last_heartbeat_unix_ms = Some(time);

        Some(time)
    }

    pub fn remove_connection(&mut self, connection_id: iroh::EndpointId) -> Option<PeerInfo> {
        if self.peers.contains_key(&connection_id) {
            return None;
        }
        self.peers.remove(&connection_id)
    }

    pub fn get(&mut self, connection_id: iroh::EndpointId) -> Option<&PeerInfo> {
        self.peers.get(&connection_id)
    }

}