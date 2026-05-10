

use log::trace;
use std::io::Read;
use std::ops::Neg;
use std::str::FromStr;
use strum::VariantNames;

mod cost;
mod heuristic;
mod packed;

use crate::base::parameter::{Constraint, SchemaKind};
use crate::base::{
    Domain, DomainFactory, Successor,
    parameter::{Configuration, Parameterized, Positional, Schema, Type},
    registry::{StateId, StateRegistry},
};
use crate::domains::tiles::heuristic::manhattan_distance_incremental_d_h;

const CELL_BITS: usize = 4;
const CELL_MASK: usize = 0xF;
const N_TILES: isize = 15;
const _N_SPACES: usize = 16;
const N_COLS: isize = 4;
const N_ROWS: isize = 4;

pub struct Tiles {
    _n_tiles: u8,
    instance: String,
    init: StateId,
    goal: StateId,
    cost_model: cost::Model,
}

impl Tiles {
    fn cost(&self, tile: u8) -> f32 {
        self.cost_model.cost(tile, N_TILES as usize)
    }
}

impl Domain for Tiles {
    type TState = StateId;
    type TAction = Action;
    type TActionIter<'a> = TilesActionIter;
    type TStateReg = packed::TilesStateRegistry;

    fn init(&self) -> Self::TState {
        self.init
    }
    fn goal(&self, sid: StateId) -> bool {
        sid == self.goal
    }
    fn instance(&self) -> &str {
        &self.instance
    }
    fn actions<'a>(&self, sid: StateId) -> Self::TActionIter<'a> {
        TilesActionIter::new(sid.into())
    }

    fn generate(
        &self,
        sid: StateId,
        action: Self::TAction,
        parent_d: Option<f32>,
        parent_h: Option<f32>,
        reg: &mut Self::TStateReg,
    ) -> Option<Successor> {
        let (child_s, cost) = packed::apply(sid.into(), action.in_dir, self);
        let (d, h) = manhattan_distance_incremental_d_h(parent_d, parent_h, &action, self);
        #[cfg(debug_assertions)]
        {
            if let (Some(d), Some(h)) = (d, h) {
                let (ab_d, ab_h) = heuristic::manhattan_distance_ab_initio_d_h(&child_s, self);

                assert!(
                    (d - ab_d).abs() < 1e-4 && (h - ab_h).abs() < 1e-4,
                    "incremental d/h ({d}, {h}) disagrees with ab-initio ({ab_d}, {ab_h}) for child {:016X} via action tile={} from={} in_dir={:?}",
                    child_s,
                    action.tile,
                    action.from,
                    action.in_dir,
                );
            }
        }
        Some(Successor::new(
            reg.insert_if_novel(child_s.into()),
            cost,
            d,
            h,
        ))
    }
    fn d_h_ab_initio(&self, state: &StateId, _reg: &Self::TStateReg) -> (f32, f32) {
        heuristic::manhattan_distance_ab_initio_d_h(&(*state).into(), self)
    }

    fn validate_edge(
        &self,
        parent: StateId,
        child: StateId,
        _reg: &Self::TStateReg,
    ) -> Result<f64, String> {

        fn unpack(sid: StateId) -> [u8; 16] {
            let bits: u64 = sid.into();
            let mut board = [0xFFu8; 16];
            for tile in 0..16u8 {
                let pos = ((bits >> (tile * 4)) & 0xF) as usize;
                board[pos] = tile;
            }
            board
        }
        let p = unpack(parent);
        let c = unpack(child);

        let p_blank = p
            .iter()
            .position(|&t| t == 0)
            .ok_or_else(|| format!("parent state {parent:?} has no blank"))?;
        let c_blank = c
            .iter()
            .position(|&t| t == 0)
            .ok_or_else(|| format!("child state {child:?} has no blank"))?;

        let pr = (p_blank / 4) as i32;
        let pc = (p_blank % 4) as i32;
        let cr = (c_blank / 4) as i32;
        let cc = (c_blank % 4) as i32;
        let manhattan = (pr - cr).abs() + (pc - cc).abs();
        if manhattan == 1 {
        } else if manhattan > 1 {
            return Err(format!(
                "blanks not 4-adjacent: parent_blank={p_blank} child_blank={c_blank}"
            ));
        } else if manhattan == 0 {
            return Err(format!(
                "blanks in same position: parent_blank={p_blank} child_blank={c_blank}"
            ));
        } else {
            unreachable!("manhattan distance must be a non-negative integer")
        }

        let moved_tile = p[c_blank];
        if moved_tile == 0 {
            return Err("moved tile is the blank itself".to_string());
        }
        if c[p_blank] != moved_tile {
            return Err(format!(
                "tile {moved_tile} expected at position {p_blank} in child, found {}",
                c[p_blank]
            ));
        }

        for pos in 0..16 {
            if pos == p_blank || pos == c_blank {
                continue;
            }
            if p[pos] != c[pos] {
                return Err(format!(
                    "tile at position {pos} changed without being part of the swap: {} -> {}",
                    p[pos], c[pos]
                ));
            }
        }

        Ok(self.cost(moved_tile) as f64)
    }
}

pub struct TilesActionIter {
    state: packed::State,
    empty_pos: u8,
    iter: TilesDirectionIter,
}

impl TilesActionIter {
    fn new(state: packed::State) -> Self {
        let empty_pos = packed::get_empty_pos(state);
        trace!(
            "new ActionIter for state '{:016X}' with empty_pos {}",
            state, empty_pos
        );
        let iter = TilesDirectionIter::new();
        Self {
            state,
            empty_pos,
            iter,
        }
    }
}

impl Iterator for TilesActionIter {
    type Item = Action;
    fn next(&mut self) -> Option<Self::Item> {
        for maybe_next_empty_move in self.iter.by_ref() {
            trace!("maybe_next_empty_move: {:?}", maybe_next_empty_move);
            if let Some(new_empty_pos) = packed::valid(self.empty_pos, maybe_next_empty_move) {
                trace!(
                    "I think move is valid, and results in new_empty_pos {new_empty_pos}, via an empty movement of {:?}",
                    maybe_next_empty_move,
                );
                return Some(Action {
                    tile: packed::get_tile_at_position(self.state, new_empty_pos),
                    from: new_empty_pos,
                    in_dir: maybe_next_empty_move,
                });
            }
        }

        None
    }
}

pub struct TilesDirectionIter {
    next_move: Option<Direction>,
}

impl TilesDirectionIter {
    fn new() -> Self {
        Self {
            next_move: Some(Direction::Up),
        }
    }
}

impl Iterator for TilesDirectionIter {
    type Item = Direction;
    fn next(&mut self) -> Option<Self::Item> {
        let ret = self.next_move?;
        self.next_move = match ret {
            Direction::Up => Some(Direction::Right),
            Direction::Right => Some(Direction::Down),
            Direction::Down => Some(Direction::Left),
            Direction::Left => None,
        };
        Some(ret)
    }
}

#[derive(Copy, Clone, Debug)]
pub enum Direction {
    Up = -N_COLS,
    Down = N_COLS,
    Left = -1,
    Right = 1,
}

impl Neg for Direction {
    type Output = Self;

    fn neg(self) -> Self {
        match self {

            Self::Up => Self::Down,
            Self::Down => Self::Up,

            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

impl From<Direction> for i8 {
    fn from(dir: Direction) -> i8 {
        dir as i8
    }
}

pub struct Action {
    tile: u8,
    from: u8,
    in_dir: Direction,
}

impl std::fmt::Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} goes {:?} from {}",
            self.tile, -self.in_dir, self.from
        )
    }
}

impl DomainFactory for Tiles {
    fn new(conf: &Configuration, infile: impl Read) -> Result<Self, String> {
        let inst_file: packed::InstanceFile =
            serde_json::from_reader(infile).map_err(|e| e.to_string())?;
        let schema_name = <Self as Parameterized>::schema().name;
        if inst_file.domain != schema_name {
            return Err(format!(
                "instance file declares domain {:?}, but configured domain is {:?}",
                inst_file.domain, schema_name
            ));
        }

        assert_eq!(
            (inst_file.n_rows, inst_file.n_cols),
            (N_COLS.try_into().unwrap(), N_ROWS.try_into().unwrap())
        );
        let n_spaces = inst_file.n_rows * inst_file.n_cols;
        let cost_model = match conf.arguments.get("cost") {
            Some(crate::base::parameter::Value::String(s)) => cost::Model::from_str(s).unwrap(),
            _ => unreachable!("configuration should already validate cost as a string enum"),
        };
        trace!("instance: {:?}", inst_file.init);
        let init = packed::InstanceFile::pack(&inst_file.init);
        trace!("init packed {:016X}:\n{}", init, packed::display(init));
        Ok(Self {
            _n_tiles: n_spaces - 1,
            instance: inst_file.instance,
            init: init.into(),
            goal: packed::InstanceFile::pack(&inst_file.goal).into(),
            cost_model,
        })
    }
}

impl Parameterized for Tiles {
    fn schema() -> Schema {
        const COST_CONSTRAINTS: &[Constraint] = &[Constraint::new_enum(cost::Model::VARIANTS)];
        const POSITIONALS: &[Positional] = &[Positional {
            name: "cost",
            description: "cost model",
            value_type: Type::Enum,
            constraints: COST_CONSTRAINTS,
        }];
        Schema {
            name: "tiles",
            kind: SchemaKind::Domain,
            description: "15-puzzle tile-sliding domain",
            positionals: POSITIONALS,
            flags: &[],
        }
    }
}

#[cfg(test)]
mod validate_edge_tests {
    use super::cost::Model;
    use super::*;

    fn pack(board: Vec<u8>) -> StateId {
        packed::InstanceFile::pack(&board).into()
    }

    fn tiles() -> Tiles {
        let goal = pack((0u8..16).collect());
        Tiles {
            _n_tiles: 15,
            instance: "test".to_string(),
            init: goal,
            goal,
            cost_model: Model::Unit,
        }
    }

    fn reg() -> packed::TilesStateRegistry {
        <packed::TilesStateRegistry as StateRegistry<StateId>>::new()
    }

    #[test]
    fn legal_move_returns_unit_cost() {

        let parent = pack(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
        let child = pack(vec![1, 0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
        let cost = tiles().validate_edge(parent, child, &reg()).unwrap();
        assert!((cost - 1.0).abs() < 1e-9);
    }

    #[test]
    fn rejects_non_adjacent_blanks() {

        let parent = pack(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
        let child = pack(vec![5, 1, 2, 3, 4, 0, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
        let err = tiles().validate_edge(parent, child, &reg()).unwrap_err();
        assert!(err.contains("not 4-adjacent"), "got: {err}");
    }

    #[test]
    fn rejects_no_change() {

        let s = pack(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
        let err = tiles().validate_edge(s, s, &reg()).unwrap_err();
        assert!(err.contains("blanks in same position"), "got: {err}");
    }

    #[test]
    fn rejects_extra_tile_change() {

        let parent = pack(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
        let child = pack(vec![1, 0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 14]);
        let err = tiles().validate_edge(parent, child, &reg()).unwrap_err();
        assert!(
            err.contains("changed without being part of the swap"),
            "got: {err}"
        );
    }
}
