//! Neighbouring buildings as vertical prisms, searched through a bounding
//! volume hierarchy over their walls.
//!
//! Coordinates are metres east and north of any local origin; heights are above
//! the same ground level as the observer's `z`.

use crate::Horizon;
use libm::{atan2, cos, sin};

/// One vertical wall, from the ground to `top_m`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub top_m: f64,
}

/// The walls of a footprint of one height (the ring closes itself).
pub fn prism(footprint: &[[f64; 2]], top_m: f64) -> impl Iterator<Item = Wall> {
    (0..footprint.len()).map(move |i| Wall {
        from: footprint[i],
        to: footprint[(i + 1) % footprint.len()],
        top_m,
    })
}

#[derive(Clone, Debug)]
struct Node {
    min: [f64; 2],
    max: [f64; 2],
    top: f64,
    /// Leaf: range of `walls`. Inner node: `count` is 0 and `first` is the left child.
    first: usize,
    count: usize,
    right: usize,
}

#[derive(Clone, Debug)]
pub struct Buildings {
    walls: Vec<Wall>,
    nodes: Vec<Node>,
}

const LEAF: usize = 4;

impl Buildings {
    pub fn new(walls: impl IntoIterator<Item = Wall>) -> Self {
        let mut tree = Buildings {
            walls: walls.into_iter().collect(),
            nodes: Vec::new(),
        };
        if !tree.walls.is_empty() {
            tree.build(0, tree.walls.len());
        }
        tree
    }

    fn build(&mut self, first: usize, end: usize) -> usize {
        let slice = &self.walls[first..end];
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        let mut top = f64::NEG_INFINITY;
        for w in slice {
            for p in [w.from, w.to] {
                for axis in 0..2 {
                    min[axis] = min[axis].min(p[axis]);
                    max[axis] = max[axis].max(p[axis]);
                }
            }
            top = top.max(w.top_m);
        }
        let index = self.nodes.len();
        self.nodes.push(Node {
            min,
            max,
            top,
            first,
            count: end - first,
            right: 0,
        });
        if end - first > LEAF {
            let axis = usize::from(max[1] - min[1] > max[0] - min[0]);
            let middle = first + (end - first) / 2;
            self.walls[first..end].select_nth_unstable_by(middle - first, |a, b| {
                (a.from[axis] + a.to[axis]).total_cmp(&(b.from[axis] + b.to[axis]))
            });
            let left = self.build(first, middle);
            let right = self.build(middle, end);
            let node = &mut self.nodes[index];
            (node.first, node.count, node.right) = (left, 0, right);
        }
        index
    }

    /// Steepest slope (rise over distance) of any wall along the ray from
    /// `eye` = (east, north, height) towards `azimuth`. Zero with nothing above.
    pub fn slope(&self, eye: [f64; 3], azimuth: f64) -> f64 {
        let dir = [sin(azimuth), cos(azimuth)];
        let mut best = 0.0;
        if !self.nodes.is_empty() {
            self.visit(0, eye, dir, &mut best);
        }
        best
    }

    fn visit(&self, index: usize, eye: [f64; 3], dir: [f64; 2], best: &mut f64) {
        let node = &self.nodes[index];
        // Skip a box the ray misses, or that cannot beat what was found even
        // if its tallest wall stood where the ray enters it.
        let Some(enter) = entry(node, eye, dir) else {
            return;
        };
        if node.top - eye[2] <= *best * enter {
            return;
        }
        if node.count == 0 {
            self.visit(node.first, eye, dir, best);
            self.visit(node.right, eye, dir, best);
            return;
        }
        for wall in &self.walls[node.first..node.first + node.count] {
            if let Some(d) = hit(wall, eye, dir) {
                *best = f64::max(*best, (wall.top_m - eye[2]) / d);
            }
        }
    }

    pub fn horizon(&self, eye: [f64; 3], directions: usize) -> Horizon {
        Horizon::sample(directions, |a| atan2(self.slope(eye, a), 1.0))
    }
}

/// Distance along the ray to the box, or `None` when it misses.
fn entry(node: &Node, eye: [f64; 3], dir: [f64; 2]) -> Option<f64> {
    let (mut near, mut far) = (0.0f64, f64::INFINITY);
    for axis in 0..2 {
        if dir[axis].abs() < 1e-15 {
            if eye[axis] < node.min[axis] || eye[axis] > node.max[axis] {
                return None;
            }
        } else {
            let a = (node.min[axis] - eye[axis]) / dir[axis];
            let b = (node.max[axis] - eye[axis]) / dir[axis];
            near = near.max(a.min(b));
            far = far.min(a.max(b));
        }
    }
    // A little slack so that walls lying on a box face are not lost to rounding.
    (near <= far + 1e-9).then_some(near)
}

/// Distance along the ray to the wall's footprint.
fn hit(wall: &Wall, eye: [f64; 3], dir: [f64; 2]) -> Option<f64> {
    let edge = [wall.to[0] - wall.from[0], wall.to[1] - wall.from[1]];
    let denominator = dir[0] * edge[1] - dir[1] * edge[0];
    if denominator.abs() < 1e-12 {
        return None;
    }
    let rel = [wall.from[0] - eye[0], wall.from[1] - eye[1]];
    let distance = (rel[0] * edge[1] - rel[1] * edge[0]) / denominator;
    let along = (rel[0] * dir[1] - rel[1] * dir[0]) / denominator;
    (distance > 1e-6 && (-1e-9..=1.0 + 1e-9).contains(&along)).then_some(distance)
}
