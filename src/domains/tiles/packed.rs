use std::collections::HashSet;

use log::trace;
use serde::Deserialize;

use crate::{
    base::registry::{StateId, StateRegistry},
    domains::tiles::{CELL_BITS, Direction, N_COLS, N_TILES, Tiles},
};

use super::CELL_MASK;

pub type State = u64;

pub struct TileIter {
    next_tile: u8,
}

impl TileIter {
    fn new() -> Self {
        Self { next_tile: 0 }
    }
}

impl Iterator for TileIter {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {

        if self.next_tile as isize > N_TILES {
            None
        } else {
            let ret = self.next_tile;
            self.next_tile += 1;
            Some(ret)
        }
    }
}

pub struct PositionIter<'a> {
    state: &'a State,
    iter: TileIter,
}

impl<'a> PositionIter<'a> {
    pub fn new(state: &'a State) -> Self {
        let iter = TileIter::new();
        Self { state, iter }
    }
}

impl<'a> Iterator for PositionIter<'a> {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(tile) = self.iter.next() {
            let pos = read_position_of_tile(self.state, tile);
            Some(pos)
        } else {
            None
        }
    }
}

fn read_position_of_tile(state: &State, tile: u8) -> u8 {
    let shift = tile as usize * CELL_BITS;
    ((*state as usize & (CELL_MASK << shift)) >> shift) as u8
}

#[derive(Deserialize)]
pub(crate) struct InstanceFile {
    pub(crate) domain: String,
    pub(crate) instance: String,
    pub(crate) n_rows: u8,
    pub(crate) n_cols: u8,

    pub(crate) init: Vec<u8>,
    pub(crate) goal: Vec<u8>,
}

impl InstanceFile {
    pub fn pack(input: &Vec<u8>) -> State {
        trace!("pack:      input: {:?}", input);

        let mut transposed: Vec<usize> = vec![0xFF; input.len()];

        for (board_position, tile) in input.iter().enumerate() {
            transposed[*tile as usize] = board_position;

        }

        let mut output = 0u64;

        for (tile, position) in transposed.iter().enumerate() {
            output |= (position << (CELL_BITS * tile)) as u64;

        }
        trace!("pack: output: {:016X}", output);
        output
    }
}

pub fn get_empty_pos(s: State) -> u8 {
    let out = (s as usize & CELL_MASK) as u8;
    trace!(
        "I think state {:016X}...\n{}\n...has empty position {out}",
        s,
        display(s)
    );
    out
}

pub fn valid(from: u8, dir: Direction) -> Option<u8> {
    let new_empty_pos: isize = from as isize + dir as isize;
    if !(0..=N_TILES).contains(&new_empty_pos) {
        None
    } else {
        match dir {

            Direction::Left => {
                if from as isize % N_COLS != 0 {
                    Some((from as i8 + Into::<i8>::into(dir)) as u8)
                } else {
                    None
                }
            }

            Direction::Right => {
                if from as isize % N_COLS != N_COLS - 1 {
                    Some((from as i8 + Into::<i8>::into(dir)) as u8)
                } else {
                    None
                }
            }

            _ => Some((from as i8 + Into::<i8>::into(dir)) as u8),
        }
    }
}

pub fn apply(s: State, action: Direction, dom: &Tiles) -> (State, f32) {
    let empty_pos: i8 = get_empty_pos(s)
        .try_into()
        .expect("board should only contain positions in [0, 15]");
    trace!(
        "will try to apply action '{:?}' ({}) to state '{:#018X}'...\n{}\n...with empty_pos {}",
        action,
        i8::from(action),
        s,
        display(s),
        empty_pos,
    );
    let new_empty_pos: i8 = empty_pos + i8::from(action);
    trace!("got new_empty_pos {new_empty_pos}");
    let tile: u64 = lsb_index_of_first_nibble_eq(
        s,
        new_empty_pos
            .try_into()
            .expect("board positions should be non-negative"),
    )
    .expect("state should contain every tile number") as u64
        / 4;
    trace!(
        "I think I'm moving non-zero tile {tile} from position {new_empty_pos} to position {empty_pos}"
    );
    let s = set_tile_position(s, tile, empty_pos.try_into().unwrap());
    let s = set_tile_position(
        s,
        0,
        new_empty_pos
            .try_into()
            .expect("board positions must be non-negative"),
    );
    trace!(
        "state after setting tile {tile} to position {empty_pos}: {:016X}\n{}",
        s,
        display(s)
    );
    let cost = dom.cost(tile as u8);
    (s, cost)
}

fn set_tile_position(state: State, tile: u64, position: u8) -> State {

    let state = state & !((CELL_MASK << (tile * 4)) as u64);

    state | ((position as u64) << (tile * 4))
}

pub fn get_tile_at_position(state: State, pos: u8) -> u8 {
    let lsb = lsb_index_of_first_nibble_eq(state, pos).expect("`pos` must be a valid position in [0, 15] and every tile in `state` must be in a unique position");
    let tile = lsb / 4;
    trace!(
        "got tile {tile} from lsb {lsb} of matching nibble for pos {pos} in state {:#018X}",
        state
    );
    tile
}

#[inline]
fn lsb_index_of_first_nibble_eq(word: u64, nibble: u8) -> Option<u8> {
    trace!("word: {:#018X}, {:#066b}, nibble: {:X}", word, word, nibble);
    let p = (nibble as u64 & 0xF) * 0x1111_1111_1111_1111;
    trace!("tried to replicate nibble to all slots: {:#018X}", p);
    let x = word ^ p;
    trace!(
        "  tried to set matching nibble to 0: {:#018X}, {:#066b}",
        x, x
    );

    let nonzero_lsb = (x | (x >> 1) | (x >> 2) | (x >> 3)) & 0x1111_1111_1111_1111;
    trace!(
        "set each matching nibble's lsb to 1: {:#018X}, {:#066b}",
        nonzero_lsb, nonzero_lsb
    );

    let match_lsb = (!nonzero_lsb) & 0x1111_1111_1111_1111;
    trace!("match_lsb: {}, {:#016X}", match_lsb, match_lsb);
    if match_lsb == 0 {
        trace!("no match");
        None
    } else {
        trace!("match!");

        let ret = u8::try_from(match_lsb.trailing_zeros())
            .expect("number of trailing zeros in u64 should be well within range of a u8")
            + 1;
        trace!("lsb of matching nibble: {ret}");
        Some(ret)
    }
}

#[inline]
fn _lsb_index_of_first_nibble_eq_rev(word: u64, nibble: u8) -> Option<u32> {
    let p = (nibble as u64 & 0xF) * 0x1111_1111_1111_1111;
    let x = word ^ p;

    let match_msb = (x.wrapping_sub(0x1111_1111_1111_1111)) & !x & 0x8888_8888_8888_8888;

    if match_msb == 0 {
        None
    } else {

        Some(match_msb.trailing_zeros() & !3)
    }
}

#[test]
fn test_lsb_index_of_first_nibble_eq() {
    assert_eq!(lsb_index_of_first_nibble_eq(4, 4), Some(1));
    assert_eq!(lsb_index_of_first_nibble_eq(64, 4), Some(5));
    assert_eq!(lsb_index_of_first_nibble_eq(69, 4), Some(5));
}

pub fn display(s: State) -> String {
    let mut grid = [[0u8; 4]; 4];

    for tile in 0..=N_TILES {

        let position: u8 = ((s & (CELL_MASK as u64) << (tile * CELL_BITS as isize))
            >> (tile * CELL_BITS as isize)) as u8;
        let row: usize = position as usize / 4;
        let col: usize = position as usize % 4;

        grid[row][col] = tile.try_into().unwrap();

    }
    let mut out = String::new();
    for row in grid {
        for tile in row {
            out.push_str(&format!(" {:>5}", tile));
        }
        out.push('\n');
    }
    out
}

pub struct TilesStateRegistry(HashSet<StateId>);

impl StateRegistry<StateId> for TilesStateRegistry {
    fn new() -> Self {
        Self(HashSet::new())
    }

    fn _contains(&self, state: &StateId) -> bool {
        self.0.contains(state)
    }

    fn _get_id(&self, state: &StateId) -> Option<StateId> {
        self.0.get(state).copied()
    }

    fn insert_if_novel(&mut self, state: StateId) -> StateId {
        self.0.insert(state);
        state
    }
}
