use std::collections::HashMap;

use log::{debug, trace};
use strum::VariantNames;

use crate::algorithms::{DuplicateHandlingPolicy, Traceable};
use crate::base::parameter::{Constraint, Flag, Type, Value};
use crate::base::pool::{NodeId, NodePool};
use crate::base::registry::StateId;
use crate::base::result::Counters;
use crate::base::step::{AlgorithmStatus, HaltReason, StepResult};
use crate::base::util::OneCounter;
use crate::base::{Algorithm, Domain, NodeFactory, Open, Successor, UpdateKey, Updateable};
use std::cell::Cell;

pub mod astar;
pub mod wastar;

pub struct BestFirstBase<OpenT> {
    open: OpenT,
    closed: HashMap<StateId, NodeId>,
    next_gen_id: OneCounter,
    counters: Counters,
    dup: DuplicateHandlingPolicy,
}

impl<TOpen> BestFirstBase<TOpen>
where
    TOpen: Open<TOpenNode = BestFirstNode>
        + UpdateKey<TNode = BestFirstNode, TNodeId = <TOpen as Open>::TOpenNodeId>,
{
    pub fn new(open: TOpen, dup: DuplicateHandlingPolicy) -> Self {
        Self {
            open,
            closed: HashMap::new(),
            next_gen_id: OneCounter::new(),
            counters: Counters::new(),
            dup,
        }
    }
}

impl<Dom, TOpen> Algorithm<Dom, Dom::TStateReg> for BestFirstBase<TOpen>
where
    Dom: Domain,
    TOpen: Open<TOpenNode = BestFirstNode>
        + UpdateKey<TNode = BestFirstNode, TNodeId = <TOpen as Open>::TOpenNodeId>,
{
    type PoolNode = BestFirstNode;

    fn init(&mut self, start_node: NodeId, pool: &mut NodePool<Self::PoolNode>) {
        let sid = pool[start_node].state_id;
        self.closed.insert(sid, start_node);
        self.open.insert(start_node.into(), pool);
        self.next_gen_id.incr();
    }

    fn step(
        &mut self,
        dom: &Dom,
        reg: &mut Dom::TStateReg,
        pool: &mut NodePool<Self::PoolNode>,
    ) -> Result<StepResult, String> {
        debug!("top of step");
        self.counters.reset();
        let nid: NodeId = {
            match self.open.extract(pool) {
                None => {
                    trace!("will halt, open empty");
                    return Ok(StepResult {
                        counts: self.counters.report(),
                        status: AlgorithmStatus::Halt(HaltReason::FrontierEmpty),
                    });
                }
                Some(nid) => nid.into(),
            }
        };
        let sid: StateId = pool[nid].state_id;
        if dom.goal(sid) {
            return Ok(StepResult {
                counts: self.counters.report(),
                status: AlgorithmStatus::Halt(HaltReason::Solved { goal: nid }),
            });
        }
        let ng = pool[nid].g;
        let nd = pool[nid].d;
        let nh = pool[nid].h;
        for a in dom.actions(sid) {
            trace!("action: {a}");
            if let Some(Successor {
                sid: child_sid,
                edge_cost,
                d,
                h,
            }) = dom.generate(sid, a, nd.into(), nh.into(), reg)
            {
                trace!("generated successor");
                let new_g = ng + edge_cost;
                let d = d.expect("best-first currently always uses d");
                let h = h.expect("best-first currently always uses h");
                let insert = match (self.closed.get(&child_sid).copied(), self.dup) {
                    (None, _) => true,
                    (Some(_), DuplicateHandlingPolicy::Drop) => false,
                    (Some(extant_nid), DuplicateHandlingPolicy::Reopen) => {
                        new_g < pool[extant_nid].g
                    }
                    (Some(extant_nid), DuplicateHandlingPolicy::Update) => {
                        if new_g < pool[extant_nid].g {
                            pool[extant_nid].g = new_g;
                            pool[extant_nid].parent = Some(nid);
                            if self.open.contains(extant_nid.into(), pool) {
                                self.open
                                    .update_key(extant_nid.into(), new_g, pool)
                                    .expect("update_key on open node must succeed");
                            } else {
                                self.open.insert(extant_nid.into(), pool);
                            }
                        }
                        false
                    }
                };
                if !insert {
                    continue;
                }

                let child_n = BestFirstNode::new_child(child_sid, new_g, d, h, nid);
                let child_nid = pool.insert(child_n);
                self.closed.insert(sid, nid);
                self.open.insert(child_nid.into(), pool);
                self.counters.gens.incr();
            }
        }
        self.counters.exps.incr();
        trace!("will continue");
        Ok(StepResult {
            counts: self.counters.report(),
            status: AlgorithmStatus::Continue,
        })
    }
}

#[derive(Debug)]
pub struct BestFirstNode {
    pub state_id: StateId,
    pub g: f32,
    pub d: f32,
    pub h: f32,
    pub parent: Option<NodeId>,

    pub hix: Cell<Option<u32>>,
}

impl BestFirstNode {
    fn new_child(state_id: StateId, g: f32, d: f32, h: f32, parent: NodeId) -> Self {
        Self {
            state_id,
            g,
            d,
            h,
            parent: Some(parent),
            hix: Cell::new(None),
        }
    }
}

impl Traceable for BestFirstNode {
    fn state_id(&self) -> StateId {
        self.state_id
    }
    fn parent(&self) -> Option<NodeId> {
        self.parent
    }
}

impl Updateable for BestFirstNode {
    fn set_hix(&self, hix: u32) {
        self.hix.set(Some(hix));
    }
    fn clear_hix(&self) {
        self.hix.set(None);
    }
    fn get_hix(&self) -> Option<u32> {
        self.hix.get()
    }
}

impl NodeFactory for BestFirstNode {

    fn new_start(state_id: StateId, d: f32, h: f32) -> Self {

        BestFirstNode {
            state_id,
            g: 0.0,
            d,
            h,
            parent: None,
            hix: Cell::new(None),
        }
    }
}

const DUP_CONSTRAINTS: &[Constraint] = &[Constraint::new_enum(DuplicateHandlingPolicy::VARIANTS)];

const COMMON_FLAGS: &[Flag] = &[Flag::Value {
    name: "dup",
    short: None,
    description: "how to handle duplicate states with lower-g",
    value_type: Type::Enum,
    default: Value::Str("reopen"),
    constraints: DUP_CONSTRAINTS,
}];
