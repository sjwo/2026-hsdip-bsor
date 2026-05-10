use std::collections::HashMap;
use std::hash::Hash;

use log::{debug, trace};

use crate::{
    algorithms::round_robin_rectangle::{
        node::Node,
        open::OpenStepper,
        rectangle::RectangleStepper,
        values::{Aspect, DValue, Depth, FValue, GValue, HValue, Weight},
    },
    base::{
        Algorithm, AlgorithmFactory, Domain, Successor, UpdateableMulti,
        parameter::{
            Configuration, Constraint, Parameterized, Positional, RangeLimit, Schema, SchemaKind,
            Type,
        },
        pool::{NodeId, NodePool},
        registry::{StateId, StateRegistry},
        result::Counters,
        step::{AlgorithmStatus, HaltReason, StepResult},
    },
    structures::binary_heap_multi::WhichHeap,
};

pub mod node;
pub mod open;
pub mod orderings;
pub mod rectangle;
pub mod values;

pub struct RoundRobinRectangle {
    weight: Weight,
    o: OpenStepper,
    r: RectangleStepper,
    turn: Turn,
    incumbent: Vec<Incumbent>,
    generated: HashMap<StateId, NodeId>,
    counters: Counters,
}

impl RoundRobinRectangle {
    fn new(weight: Weight, aspect: Aspect) -> Self {
        Self {
            weight,
            o: OpenStepper::new(),
            r: RectangleStepper::new(aspect),
            turn: Turn::Open,
            incumbent: Vec::new(),
            generated: HashMap::new(),
            counters: Counters::new(),
        }
    }

    fn success(&self, pool: &NodePool<Node>) -> bool {
        success(self.incumbent.last(), self.weight, self.o.f_min(pool))
    }
}

pub(super) fn success(
    incumbent: Option<&Incumbent>,
    weight: Weight,
    f_min: Option<FValue>,
) -> bool {
    matches!((incumbent, f_min), (Some(inc), Some(fmin)) if weight * fmin >= inc.g)
}

impl AlgorithmFactory for RoundRobinRectangle {
    fn new(conf: &Configuration) -> Self {
        let weight: Weight = conf.f64("weight").into();
        let aspect: Aspect = conf.f64("aspect").into();
        RoundRobinRectangle::new(weight, aspect)
    }
}

impl<Dom> Algorithm<Dom, Dom::TStateReg> for RoundRobinRectangle
where
    Dom: Domain,
{
    type PoolNode = Node;

    fn init(&mut self, start_node: NodeId, pool: &mut NodePool<Self::PoolNode>) {
        let sid = pool[start_node].sid;
        self.generated.insert(sid, start_node);
        self.o.init(start_node, pool);
        self.r.init(start_node, pool);
    }

    fn step(
        &mut self,
        dom: &Dom,
        reg: &mut Dom::TStateReg,
        pool: &mut NodePool<Self::PoolNode>,
    ) -> Result<StepResult, String> {
        debug!("\n\n\t=========== RRR STEP ===========\n");
        trace!(
            " DATA STRUCTURES:\n\nopen:\n{:#?}\n\nrect:\n{:#?}\n",
            self.o, self.r
        );
        self.counters.reset();
        if self.success(pool) {
            return Ok(StepResult {
                counts: self.counters.report(),
                status: AlgorithmStatus::Halt(HaltReason::Solved {
                    goal: self
                        .incumbent
                        .last()
                        .expect("must have already detected success with non-empty incumbent")
                        .nid,
                }),
            });
        }
        let StepperStatus(alg_stat) = {
            let mut ctx = Ctx {
                counters: &mut self.counters,
                generated: &mut self.generated,
                incumbent: &mut self.incumbent,
                weight: self.weight,
            };
            match self.turn {
                Turn::Open => {
                    self.turn = Turn::Rect;
                    self.o.step(&mut ctx, &mut self.r, dom, reg, pool)?
                }
                Turn::Rect => {
                    self.turn = Turn::Open;
                    self.r.step(&mut ctx, &mut self.o, dom, reg, pool)?
                }
            }
        };

        let alg_stat = match alg_stat {
            AlgorithmStatus::Halt(HaltReason::FrontierEmpty) => match self.incumbent.last() {
                Some(inc) => AlgorithmStatus::Halt(HaltReason::Solved { goal: inc.nid }),
                None => alg_stat,
            },
            _ => alg_stat,
        };
        Ok(StepResult::new(self.counters.report(), alg_stat))
    }
}

#[derive(Copy, Clone)]
enum Turn {
    Open,
    Rect,
}

pub(super) struct Ctx<'a> {
    pub counters: &'a mut Counters,
    pub generated: &'a mut HashMap<StateId, NodeId>,
    pub incumbent: &'a mut Vec<Incumbent>,
    pub weight: Weight,
}

pub(super) fn process_node<
    Dom: Domain<TStateReg = StateReg>,
    State: Eq + Hash,
    StateReg: StateRegistry<State>,
>(
    nid: NodeId,
    ctx: &mut Ctx,
    open: &mut OpenStepper,
    rect: &mut RectangleStepper,
    dom: &Dom,
    reg: &mut StateReg,
    pool: &mut NodePool<Node>,
) -> Result<StepperStatus, String> {
    let sid = pool[nid].sid;
    debug!("processing nid {nid:?} with sid {sid:?}");
    if let Some(goal_nid) = update_incumbent_check_success(ctx, open, rect, dom, pool, nid, sid) {
        return Ok(solved(goal_nid));
    };
    let (ndepth, ng, nd, nh): (Depth, GValue, DValue, HValue) = {
        let n = &pool[nid];
        (n.depth, n.g, n.d, n.h)
    };
    ctx.counters.exps.incr();
    for a in dom.actions(sid) {
        if let Some(child) = dom.generate(sid, a, Some(nd.into()), Some(nh.into()), reg) {
            debug!("generating state {:?}", child.sid);

            if prune_child_f_gte_incumbent_g(ng, &child, ctx) {
                continue;
            }
            match ctx.generated.get(&child.sid).copied() {

                None => {
                    generate_insert(nid, child, open, rect, pool, ctx.counters, ctx.generated);
                }

                Some(extant_nid) if (ng + child.edge_cost) < pool[extant_nid].g => {
                    let child_depth = ndepth + 1;
                    let child_g = ng + child.edge_cost;
                    let extant_depth = pool[extant_nid].depth;
                    let (in_open, in_rect) = {
                        let n = &pool[extant_nid];
                        (n.is_in(&WhichHeap::Alpha), n.is_in(&WhichHeap::Bravo))
                    };
                    match (in_open, in_rect) {
                        (true, true) => {
                            {
                                let n = &mut pool[extant_nid];
                                n.g = child_g;
                                n.depth = child_depth;
                                n.parent = Some(nid);
                            }
                            open.fix_order(extant_nid.into(), pool)?;
                            if extant_depth != child_depth {
                                rect.remove_at_depth(extant_nid.into(), extant_depth, pool)?;
                                rect.insert_at_depth(extant_nid.into(), child_depth, pool)?;
                            } else {
                                rect.fix_order_at_depth(extant_nid.into(), extant_depth, pool)?;
                            }
                        }
                        (false, false) => {
                            {
                                let n = &mut pool[extant_nid];
                                n.g = child_g;
                                n.depth = child_depth;
                                n.parent = Some(nid);
                            }
                            open.insert(extant_nid.into(), pool);
                            rect.insert_at_depth(extant_nid.into(), child_depth, pool)?;
                        }
                        (ref ino, ref inr) => unreachable!(
                            "extant_nid {extant_nid:?} (for state {:?}, for which we just generated dup state {:?}) must be in both open and rect or in neither, but it is in_open={ino:?} and in_rect={inr:?}",
                            pool[extant_nid].sid, child.sid,
                        ),
                    }
                }
                _ => {  }
            }
        }
    }
    Ok(AlgorithmStatus::Continue.into())
}

fn generate_insert(

    nid: NodeId,

    child: Successor,

    open: &mut OpenStepper,
    rect: &mut RectangleStepper,
    pool: &mut NodePool<Node>,
    counters: &mut Counters,
    generated: &mut HashMap<StateId, NodeId>,
) {
    trace!(
        "GENERATE AND INSERT...INITIAL DATA STRUCTURES:\n\nopen:\n{:#?}\n\nrect:\n{:#?}\n",
        open, rect,
    );

    let (ng, ndepth) = {
        let n = &pool[nid];
        (n.g, n.depth)
    };
    let child_depth = ndepth + 1;
    let child_n = Node::new_child(
        child.sid,
        child_depth,
        ng + child.edge_cost,
        child
            .d
            .expect("must generate successor with non-None d")
            .into(),
        child
            .h
            .expect("must generate successor with non-None h")
            .into(),
        nid,
    );

    let child_nid = pool.insert(child_n);
    counters.gens.incr();
    generated.insert(child.sid, child_nid);

    open.insert(child_nid.into(), pool);
    rect.insert_at_depth(child_nid.into(), child_depth, pool)
        .map_err(|e| panic!("couldn't insert into rect: {e}"));
    trace!(
        "...GENERATE AND INSERT FINAL DATA STRUCTURES:\n\nopen:\n{:#?}\n\nrect:\n{:#?}\n",
        open, rect,
    );
}

fn update_incumbent_check_success<Dom: Domain>(
    ctx: &mut Ctx,
    open: &mut OpenStepper,
    _rect: &mut RectangleStepper,
    dom: &Dom,
    pool: &mut NodePool<Node>,
    nid: NodeId,
    sid: StateId,
) -> Option<NodeId> {
    let ng = pool[nid].g;

    if dom.goal(sid) &&  ctx.incumbent.last().is_none_or(|inc| pool[nid].g < inc.g)
    {

        ctx.incumbent.push(Incumbent {
            nid,
            g: ng,
            _expansions: ctx.counters.exps.get(),
        });
        if success(ctx.incumbent.last(), ctx.weight, open.f_min(pool)) {
            return Some(nid);
        }
    }
    None
}

pub(super) fn solved(goal: NodeId) -> StepperStatus {
    AlgorithmStatus::Halt(HaltReason::Solved { goal }).into()
}

pub(super) fn prune_node_f_gte_incumbent_g(nid: NodeId, ctx: &Ctx, pool: &NodePool<Node>) -> bool {
    let (ng, nh) = {
        let n = &pool[nid];
        (n.g, n.h)
    };
    if prune_f_gte_incumbent_g(ng + nh, ctx) {

        true
    } else {
        false
    }
}

pub(super) fn prune_child_f_gte_incumbent_g(
    parent_g: GValue,
    child: &Successor,
    ctx: &Ctx,
) -> bool {
    prune_f_gte_incumbent_g(
        (parent_g + child.edge_cost)
            + Into::<HValue>::into(child.h.expect("successor must have non-None h value")),
        ctx,
    )
}

fn prune_f_gte_incumbent_g(f: FValue, ctx: &Ctx) -> bool {
    ctx.incumbent.last().is_some_and(|inc| inc.g <= f)
}

pub struct StepperStatus(AlgorithmStatus);

impl From<AlgorithmStatus> for StepperStatus {
    fn from(value: AlgorithmStatus) -> Self {
        Self(value)
    }
}

pub struct Incumbent {
    nid: NodeId,
    g: GValue,

    _expansions: usize,
}

const WEIGHT_CONSTRAINTS: &[Constraint] = &[Constraint::new_range_f64_inclusive(Some(1.0), None)];
const ASPECT_CONSTRAINTS: &[Constraint] = &[Constraint::new_range_f64(
    Some(RangeLimit::new(0.0, true)),
    None,
)];

impl Parameterized for RoundRobinRectangle {
    fn schema() -> Schema {
        Schema {
            name: "round-robin-rectangle",
            kind: SchemaKind::Algorithm,
            description: "bounded suboptimal round-robin algorithm that alternates expansions between astar and rectangle",
            positionals: &[
                Positional {
                    name: "weight",
                    description: "scalar weight applied to heuristic, corresponding to suboptimality bound (constant factor of optimal)",
                    value_type: Type::F64,
                    constraints: WEIGHT_CONSTRAINTS,
                },
                Positional {
                    name: "aspect",
                    description: "rectangle aspect ratio",
                    value_type: Type::F64,
                    constraints: ASPECT_CONSTRAINTS,
                },
            ],
            flags: &[],
        }
    }
}
