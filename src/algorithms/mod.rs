use strum::{EnumString, VariantNames};

use crate::base::Domain;
use crate::base::pool::{NodeId, NodePool};
use crate::base::registry::StateId;

pub mod best_first;
pub mod rectangle_allowance;
pub mod round_robin_rectangle;

pub trait Traceable {
    fn state_id(&self) -> StateId;
    fn parent(&self) -> Option<NodeId>;
}

pub fn validate_solution<Dom, Node>(
    leaf: NodeId,
    dom: &Dom,
    reg: &Dom::TStateReg,
    pool: &NodePool<Node>,
) -> Result<(usize, f64), String>
where
    Dom: Domain,
    Node: Traceable,
{
    let mut length = 0usize;
    let mut cost = 0.0f64;
    let mut current = leaf;
    while let Some(parent_nid) = pool[current].parent() {
        let parent_sid = pool[parent_nid].state_id();
        let child_sid = pool[current].state_id();
        cost += dom.validate_edge(parent_sid, child_sid, reg)?;
        length += 1;
        current = parent_nid;
    }
    Ok((length, cost))
}

#[derive(Copy, Clone, VariantNames, EnumString)]
#[strum(serialize_all = "kebab-case", ascii_case_insensitive)]
pub enum DuplicateHandlingPolicy {

    Drop,

    Reopen,

    Update,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::{Successor, registry::StateRegistry};
    use std::collections::HashMap;

    struct StubReg;
    impl StateRegistry<StateId> for StubReg {
        fn new() -> Self {
            StubReg
        }
        fn _contains(&self, _: &StateId) -> bool {
            false
        }
        fn _get_id(&self, _: &StateId) -> Option<StateId> {
            None
        }
        fn insert_if_novel(&mut self, s: StateId) -> StateId {
            s
        }
    }

    struct StubDomain {
        edges: HashMap<(StateId, StateId), f64>,
    }

    impl Domain for StubDomain {
        type TState = StateId;
        type TAction = u8;
        type TActionIter<'a>
            = std::iter::Empty<u8>
        where
            Self: 'a;
        type TStateReg = StubReg;

        fn init(&self) -> StateId {
            0u64.into()
        }
        fn goal(&self, _: StateId) -> bool {
            false
        }
        fn instance(&self) -> &str {
            "stub"
        }
        fn actions<'a: 'a>(&'a self, _: StateId) -> Self::TActionIter<'a> {
            std::iter::empty()
        }
        fn generate(
            &self,
            _: StateId,
            _: u8,
            _: Option<f32>,
            _: Option<f32>,
            _: &mut StubReg,
        ) -> Option<Successor> {
            None
        }
        fn d_h_ab_initio(&self, _: &StateId, _: &StubReg) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn validate_edge(
            &self,
            parent: StateId,
            child: StateId,
            _: &StubReg,
        ) -> Result<f64, String> {
            self.edges
                .get(&(parent, child))
                .copied()
                .ok_or_else(|| format!("no edge {parent:?} -> {child:?}"))
        }
    }

    #[derive(Debug)]
    struct StubNode {
        sid: StateId,
        parent: Option<NodeId>,
    }
    impl Traceable for StubNode {
        fn state_id(&self) -> StateId {
            self.sid
        }
        fn parent(&self) -> Option<NodeId> {
            self.parent
        }
    }

    fn build_chain(sids: &[u64]) -> (NodePool<StubNode>, NodeId) {
        assert!(!sids.is_empty());
        let mut pool = NodePool::new();
        let mut prev: Option<NodeId> = None;
        for &s in sids {
            let nid = pool.insert(StubNode {
                sid: s.into(),
                parent: prev,
            });
            prev = Some(nid);
        }
        (
            pool,
            prev.expect("method must panic immediately if passed empty `sids` slice"),
        )
    }

    #[test]
    fn validate_solution_happy_path() {
        let mut edges = HashMap::new();
        edges.insert((StateId::from(0u64), StateId::from(1u64)), 1.5);
        edges.insert((StateId::from(1u64), StateId::from(2u64)), 2.5);
        let dom = StubDomain { edges };
        let (pool, leaf) = build_chain(&[0, 1, 2]);

        let (len, cost) = validate_solution(leaf, &dom, &StubReg, &pool).unwrap();
        assert_eq!(len, 2);
        assert!((cost - 4.0).abs() < 1e-9);
    }

    #[test]
    fn validate_solution_root_only_cost_zero() {
        let dom = StubDomain {
            edges: HashMap::new(),
        };
        let (pool, leaf) = build_chain(&[42]);
        let (len, cost) = validate_solution(leaf, &dom, &StubReg, &pool).unwrap();
        assert_eq!(len, 0);
        assert_eq!(cost, 0.0);
    }

    #[test]
    fn validate_solution_propagates_edge_error() {
        let mut edges = HashMap::new();
        edges.insert((StateId::from(0u64), StateId::from(1u64)), 1.0);

        let dom = StubDomain { edges };
        let (pool, leaf) = build_chain(&[0, 1, 99]);

        let err = validate_solution(leaf, &dom, &StubReg, &pool).unwrap_err();
        assert!(err.contains("no edge"), "got: {err}");
    }
}
