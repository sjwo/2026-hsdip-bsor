use std::hash::Hash;
use std::ops::{Index, IndexMut};

use log::{debug, trace};

use crate::algorithms::round_robin_rectangle::{process_node, prune_node_f_gte_incumbent_g};
use crate::{
    algorithms::round_robin_rectangle::{
        Ctx, StepperStatus,
        node::Node,
        open::OpenStepper,
        orderings::d::DNodeId,
        values::{Aspect, Depth},
    },
    base::{
        Domain, UpdateKeyMulti,
        pool::{NodeId, NodePool},
        registry::StateRegistry,
        step::{AlgorithmStatus, HaltReason},
        util::OneCounter,
    },
    structures::binary_heap_multi::{BinaryHeapMulti, WhichHeap},
};

#[derive(Debug)]
pub struct RectangleStepper {
    aspect: Aspect,
    layers: Vec<Layer>,
    iter: OneCounter,

    depth: Depth,
}

impl RectangleStepper {
    pub fn new(aspect: Aspect) -> Self {
        Self {
            aspect,
            layers: Vec::new(),
            iter: OneCounter::new(),
            depth: Default::default(),
        }
    }

    pub fn init(&mut self, start_node: NodeId, pool: &mut NodePool<Node>) {
        let depth = self.dig();
        assert_eq!(depth, Depth::zero());
        self.insert_at_depth(start_node.into(), depth, pool)
            .expect("failed to insert start node into rectangle: {e}");

        self.iter.incr();
    }

    pub(super) fn step<
        Dom: Domain<TStateReg = StateReg>,
        State: Eq + Hash,
        StateReg: StateRegistry<State>,
    >(
        &mut self,
        ctx: &mut Ctx,
        open: &mut OpenStepper,
        dom: &Dom,
        reg: &mut StateReg,
        pool: &mut NodePool<Node>,
    ) -> Result<StepperStatus, String> {
        debug!(
            "STEP RECT in iter {} at depth {} with allowance {} and remaining balance {}",
            self.iter.get(),
            self.depth,
            self.allowance(),
            self.allowance()
                - self.layers[Into::<usize>::into(self.depth)]
                    .expansions
                    .get(),
        );
        log::logger().flush();
        let nid = loop {
            debug!("looping to select");
            log::logger().flush();
            if !self.advance(ctx, open, pool) {
                trace!("...CANNOT ADVANCE, DOING NOTHING.");
                log::logger().flush();
                debug_assert!(open.is_empty());
                return Ok(AlgorithmStatus::Halt(HaltReason::FrontierEmpty).into());
            }
            trace!(
                "rect: will attempt to select from depth {}, which has {} nodes right now",
                self.depth,
                self.layers[Into::<usize>::into(self.depth)].len()
            );
            log::logger().flush();
            let Some(nid): Option<NodeId> = self.layers[Into::<usize>::into(self.depth)]
                .extract(pool)
                .map(Into::<NodeId>::into)
            else {
                unreachable!("self.advance() must detect completely empty rectangle")
            };
            open.remove(nid.into(), pool)?;
            if !prune_node_f_gte_incumbent_g(nid, ctx, pool) {
                break nid;
            }
        };
        debug!("rect selected node to expand");
        log::logger().flush();
        self.layers[Into::<usize>::into(self.depth)]
            .expansions
            .incr();
        process_node(nid, ctx, open, self, dom, reg, pool)
    }

    fn advance(&mut self, _ctx: &mut Ctx, _open: &OpenStepper, _pool: &NodePool<Node>) -> bool {
        trace!("advance()");
        log::logger().flush();
        loop {
            trace!("(start advance() loop)");
            log::logger().flush();
            if !self.should_short_circuit() {
                log::logger().flush();
                if self.should_expand_at_current_depth() {
                    log::logger().flush();
                    return true;
                } else if self.should_advance_depth() {
                    log::logger().flush();
                    self.advance_depth();
                    continue;
                }
            }
            if self.should_advance_iter() {
                trace!("...ADVANCING ITER");
                log::logger().flush();
                self.advance_iter();
                continue;
            } else {
                trace!("...should NOT advance iter");
                log::logger().flush();
                return false;
            }
        }
    }

    fn allowance(&self) -> usize {
        log::logger().flush();
        let ret = {
            if self.depth < self.iter.get() * self.aspect {
                log::logger().flush();
                self.iter.get()
            } else {
                log::logger().flush();
                0
            }
        };
        trace!(
            "allowance() is {} when depth {} < iter {} * aspect {}?...",
            ret,
            self.depth,
            self.iter.get(),
            self.aspect,
        );
        ret
    }

    fn should_short_circuit(&self) -> bool {
        self.allowance() == 0
    }

    fn should_expand_at_current_depth(&self) -> bool {
        trace!(
            "should_expand_at_current_depth() at depth = {} with allowance {}, completed expansions {}, and {} nodes on heap?...",
            self.depth,
            self.allowance(),
            self.layers[Into::<usize>::into(self.depth)]
                .expansions
                .get(),
            self.layers[Into::<usize>::into(self.depth)].len(),
        );
        log::logger().flush();
        let lyr = &self.layers[Into::<usize>::into(self.depth)];
        let ret = !lyr.is_empty() && self.allowance() - lyr.expansions.get() > 0;
        trace!("...:{}", ret);
        log::logger().flush();
        ret
    }

    fn should_advance_depth(&self) -> bool {
        trace!(
            "should_advance_depth() from depth = {} with {} nodes on heap?",
            self.depth,
            self.layers[Into::<usize>::into(self.depth)].len()
        );
        log::logger().flush();

        let ret = self.depth < self.layers.len() - 1;
        trace!("...:{}", ret);
        log::logger().flush();
        ret
    }

    fn should_advance_iter(&self) -> bool {
        trace!("should_advance_iter() from iter {}?", self.iter.get());
        log::logger().flush();

        let ret = !self.is_empty();
        trace!("...:{}", ret);
        log::logger().flush();
        ret
    }

    pub(super) fn is_empty(&self) -> bool {
        self.layers.iter().all(|lyr| lyr.is_empty())
    }
    fn advance_iter(&mut self) {
        self.depth = 0usize.into();
        self.iter.incr();
    }

    fn advance_depth(&mut self) {
        trace!(
            "advance_depth() from depth {} with {} nodes on the heap...",
            self.depth,
            self.layers[Into::<usize>::into(self.depth)].len()
        );
        log::logger().flush();
        self.depth.incr();
        trace!(
            "...to depth {} with {} nodes on the heap",
            self.depth,
            self.layers[Into::<usize>::into(self.depth)].len()
        );
        log::logger().flush();
    }

    fn len(&self) -> usize {
        self.layers.len()
    }

    fn dig(&mut self) -> Depth {
        let depth: Depth = self.layers.len().into();
        debug!("digging to depth {depth}");
        self.layers.push(Layer::new());
        depth
    }

    fn _pop_at_depth(&mut self, depth: Depth, pool: &mut NodePool<Node>) -> DNodeId {

        if depth == self.len() - 1 {
            self.dig();
        }
        let lvl = &mut self[depth];
        lvl.extract(pool)
            .expect("pop_at_depth must only be called on non-empty depth")
    }

    pub fn insert_at_depth(
        &mut self,
        nid: DNodeId,
        depth: Depth,
        pool: &mut NodePool<Node>,
    ) -> Result<(), String> {
        if depth > self.len() {
            return Err(format!(
                "attempted to insert at depth {depth} that is more than one greater than the current max depth of {} ({} depth levels)",
                self.len() - 1,
                self.len(),
            ));
        } else if depth == self.len() {
            self.dig();
        }
        debug!("inserting {nid} at depth {depth}");
        self[depth].insert(nid, pool);
        Ok(())
    }
    pub fn fix_order_at_depth(
        &mut self,
        nid: DNodeId,
        depth: Depth,
        pool: &mut NodePool<Node>,
    ) -> Result<(), String> {
        if depth >= self.len() {
            return Err(format!(
                "attempted to fix order at depth {depth} but max depth is currently {} ({} depth levels)",
                self.len() - 1,
                self.len(),
            ));
        }
        self[depth].fix_order(nid, pool)
    }
    pub fn remove_at_depth(
        &mut self,
        nid: DNodeId,
        depth: Depth,
        pool: &mut NodePool<Node>,
    ) -> Result<(), String> {
        debug!("RECT: WILL ATTEMPT TO REMOVE NID {nid} AT DEPTH {depth}");
        if depth >= self.len() {
            return Err(format!(
                "attempted to remove {nid} at depth {depth} but max depth is currently {} ({} depth levels)",
                self.len() - 1,
                self.len(),
            ));
        }
        self[depth].remove(nid, pool)
    }
}

impl Index<Depth> for RectangleStepper {
    type Output = Layer;

    fn index(&self, index: Depth) -> &Self::Output {
        &self.layers[Into::<usize>::into(index)]
    }
}

impl IndexMut<Depth> for RectangleStepper {
    fn index_mut(&mut self, index: Depth) -> &mut Self::Output {
        &mut self.layers[Into::<usize>::into(index)]
    }
}

#[derive(Debug)]
pub struct Layer {
    expansions: OneCounter,
    heap: BinaryHeapMulti<DNodeId, Node>,
}

impl Layer {
    fn new() -> Self {
        Self {
            expansions: OneCounter::new(),
            heap: BinaryHeapMulti::new(WhichHeap::Bravo),
        }
    }
    fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }
    pub fn insert(&mut self, nid: DNodeId, pool: &mut NodePool<Node>) {
        self.heap.insert(nid, pool)
    }
    pub fn extract(&mut self, pool: &mut NodePool<Node>) -> Option<DNodeId> {
        self.heap.extract(pool)
    }
    pub fn fix_order(&mut self, nid: DNodeId, pool: &mut NodePool<Node>) -> Result<(), String> {
        self.heap.fix_order_for_node(nid, pool)
    }
    pub fn remove(&mut self, nid: DNodeId, pool: &mut NodePool<Node>) -> Result<(), String> {
        self.heap.remove(nid, pool)
    }
    pub fn len(&self) -> usize {
        self.heap.len()
    }
}
