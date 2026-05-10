use super::{Action, N_COLS, N_ROWS, Tiles, packed};

pub fn manhattan_distance_incremental_d_h(
    parent_d: Option<f32>,
    parent_h: Option<f32>,
    action: &Action,
    dom: &Tiles,
) -> (Option<f32>, Option<f32>) {
    if parent_d.is_none() && parent_h.is_none() {
        return (None, None);
    }
    let old_md = manhattan_distance(action.from.into(), action.tile.into()) as f32;

    let tile_dest = (i8::try_from(action.from).unwrap() - Into::<i8>::into(action.in_dir)) as u8;
    let new_md = manhattan_distance(tile_dest.into(), action.tile.into()) as f32;
    let delta = new_md - old_md;

    (
        parent_d.map(|x| x + delta),
        parent_h.map(|x| x + (delta * dom.cost(action.tile))),
    )
}

pub fn manhattan_distance_ab_initio_d_h(state: &packed::State, dom: &Tiles) -> (f32, f32) {
    let mut d: f32 = 0.0;
    let mut h: f32 = 0.0;
    for (tile, pos) in (0u8..).zip(packed::PositionIter::new(state)) {

        if tile == 0 {
            continue;
        }
        let md = manhattan_distance(pos.into(), tile.into()) as f32;
        d += md;
        h += md * dom.cost(tile);
    }
    (d, h)
}

fn manhattan_distance(from: isize, to: isize) -> u32 {
    let (to_row, to_col) = pos_to_row_col(to);
    let (from_row, from_col) = pos_to_row_col(from);
    let horiz = (to_col - from_col).abs();
    let vert = (to_row - from_row).abs();
    (horiz + vert) as u32
}

fn pos_to_row_col(pos: isize) -> (isize, isize) {
    (pos.rem_euclid(N_COLS), pos / N_ROWS)
}
