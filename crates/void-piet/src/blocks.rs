//! Colour blocks: each coloured codel's block, its size, and the codel the pointer leaves it by for each DP and CC.

pub use crate::constants::blocks::{CC_LEFT, DIRECTIONS, DOWN, LEFT, RIGHT, UP};
use crate::image::{Codel, Grid};

pub struct Block {
    pub size: usize,
    pub hue: u8,
    pub light: u8,
    /// The codel leaving the block, by DP then CC (the specification's table).
    pub exit: [[(usize, usize); 2]; DIRECTIONS],
}

pub struct Blocks {
    /// Each codel's block, for coloured codels.
    pub of: Vec<Option<usize>>,
    pub list: Vec<Block>,
}

impl Blocks {
    pub fn find(grid: &Grid) -> Self {
        let mut of = vec![None; grid.codels.len()];
        let mut list = Vec::new();
        for start in 0..grid.codels.len() {
            let Codel::Colour { hue, light } = grid.codels[start] else {
                continue;
            };
            if of[start].is_some() {
                continue;
            }
            let id = list.len();
            let codels = fill(grid, start, &mut of, id);
            list.push(Block {
                size: codels.len(),
                hue,
                light,
                exit: exits(&codels),
            });
        }
        Self { of, list }
    }
}

/// The codels of the block holding `start`, marked as block `id` (an explicit stack: no recursion depth).
fn fill(grid: &Grid, start: usize, of: &mut [Option<usize>], id: usize) -> Vec<(usize, usize)> {
    let colour = grid.codels[start];
    let mut todo = vec![start];
    of[start] = Some(id);
    let mut codels = Vec::new();
    while let Some(i) = todo.pop() {
        let (x, y) = (i % grid.width, i / grid.width);
        codels.push((x, y));
        let near = [
            (x + 1 < grid.width).then(|| i + 1),
            (x > 0).then(|| i - 1),
            (y + 1 < grid.height).then(|| i + grid.width),
            (y > 0).then(|| i - grid.width),
        ];
        for j in near.into_iter().flatten() {
            if of[j].is_none() && grid.codels[j] == colour {
                of[j] = Some(id);
                todo.push(j);
            }
        }
    }
    codels
}

/// For each DP, the furthest edge; on it, the codel furthest to the CC's side of the direction of travel.
fn exits(codels: &[(usize, usize)]) -> [[(usize, usize); 2]; DIRECTIONS] {
    let mut exit = [[(0, 0); 2]; DIRECTIONS];
    for dp in [RIGHT, DOWN, LEFT, UP] {
        // Sort keys: the edge first (furthest in the DP), then along the edge towards CC left.
        let key = |&(x, y): &(usize, usize)| -> (isize, isize) {
            let (x, y) = (x.cast_signed(), y.cast_signed());
            match dp {
                RIGHT => (x, -y),
                DOWN => (y, x),
                LEFT => (-x, y),
                _ => (-y, -x),
            }
        };
        let towards_left = codels.iter().max_by_key(|c| key(c));
        let towards_right = codels.iter().max_by_key(|c| {
            let (edge, side) = key(c);
            (edge, -side)
        });
        exit[dp] = [
            towards_left.copied().unwrap_or_default(),
            towards_right.copied().unwrap_or_default(),
        ];
    }
    exit
}
