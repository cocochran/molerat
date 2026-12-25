use crate::node::{Node, PeerTable, PeerInfo};
use std::collections::HashSet;
use iroh::EndpointId;

#[derive(default)]
pub struct Network {
    pub nodes: HashSet<Node>,
    pub coordinator: iroh::EndpointId,
}

impl Network {
    pub fn new() -> Self {
        let mut node: Node = Self::default();
    }

    pub fn add(&mut self, node: Node) -> () {
        self.nodes.insert(node);
    }

    pub fn set_coordinator(&mut self, node_id: u32) {
        if self.nodes.contains(node){
            for mut node in self.nodes {
                if (node.node_id == node_id){
                    node.is_coordinator = true;
                } else{
                    node.is_coordinator = false;
                }
            }
            
        }
    }
}