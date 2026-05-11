use log::debug;

use crate::{
    algorithms::rectangle_allowance::{node::Node, orderings::f::FNodeId, values::FValue},
    base::{
        UpdateKeyMulti,
        pool::{NodeId, NodePool},
    },
    structures::binary_heap_multi::{BinaryHeapMulti, WhichHeap},
};

#[derive(Debug)]
pub struct OpenList {
    open: BinaryHeapMulti<FNodeId, Node>,
}

impl OpenList {
    pub fn new() -> Self {
        Self {
            open: BinaryHeapMulti::new(WhichHeap::Alpha),
        }
    }

    pub fn init(&mut self, start_node: NodeId, pool: &mut NodePool<Node>) {
        self.open.insert(start_node.into(), pool);
    }

    pub fn f_min(&self, pool: &NodePool<Node>) -> Option<FValue> {
        if let Some(front) = self.open.peek() {
            let n: &Node = &pool[Into::<NodeId>::into(front)];
            Some(n.g + n.h)
        } else {
            None
        }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.open.is_empty()
    }
    pub(super) fn insert(&mut self, nid: FNodeId, pool: &mut NodePool<Node>) {
        debug!("inserting {nid} into open");
        self.open.insert(nid, pool);
    }
    pub(super) fn fix_order(
        &mut self,
        nid: FNodeId,
        pool: &mut NodePool<Node>,
    ) -> Result<(), String> {
        self.open.fix_order_for_node(nid, pool)
    }
    pub fn remove(&mut self, nid: FNodeId, pool: &mut NodePool<Node>) -> Result<(), String> {
        debug!("OPEN: WILL ATTEMPT TO REMOVE NID {nid}");
        self.open.remove(nid, pool)
    }
}
