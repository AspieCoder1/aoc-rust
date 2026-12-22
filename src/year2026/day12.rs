//! Advent of Code 2026 Day 12
//!
//! Link: <https://adventofcode.com/2026/day/12>

use crate::utils::grid::Grid;
use crate::utils::point::Point;
use anyhow::{Result, anyhow};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// A room's definitions: a grid of other room names to deploy recursively,
/// and a grid of walls/floor to deploy mundanely.
struct Room {
    recursive: Grid<char>,
    mundane: Grid<char>,
}

type Input = FxHashMap<char, Room>;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let input = parse_input(input)?;

    Ok((part1(&input), part2(&input)))
}

fn parse_input(input: &str) -> Result<Input> {
    let mut rooms = FxHashMap::default();
    let mut current: Option<(char, Vec<&str>)> = None;

    for line in input.lines() {
        if let Some(rest) = line.strip_prefix("Room \"") {
            if let Some((name, lines)) = current.take() {
                rooms.insert(name, parse_room(&lines)?);
            }

            let name = rest
                .chars()
                .next()
                .ok_or_else(|| anyhow!("malformed room header: {line}"))?;
            current = Some((name, Vec::new()));
        } else if let Some((_, lines)) = current.as_mut()
            && !line.trim().is_empty()
        {
            lines.push(line);
        }
    }

    if let Some((name, lines)) = current.take() {
        rooms.insert(name, parse_room(&lines)?);
    }

    Ok(rooms)
}

fn parse_room(lines: &[&str]) -> Result<Room> {
    if !lines.len().is_multiple_of(2) {
        return Err(anyhow!(
            "expected an even number of grid lines, found {}",
            lines.len()
        ));
    }

    let half = lines.len() / 2;

    Ok(Room {
        recursive: lines[..half].join("\n").parse()?,
        mundane: lines[half..].join("\n").parse()?,
    })
}

/// A side of a room's boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

const SIDES: [Side; 4] = [Side::Top, Side::Bottom, Side::Left, Side::Right];

/// A boundary point: a side, plus its raw position along that side.
type Points = Vec<(Side, usize)>;

/// Sentinel distance meaning "no path between these two points".
const UNREACHABLE: usize = usize::MAX;

/// Dense n x n pairwise distances between boundary points, indexed by
/// local id (index into a `Points` list).
type Dists = Vec<Vec<usize>>;

/// A room's boundary, pruned down to only the points that reach somewhere
/// else - an isolated point is dropped rather than carried forward, since
/// it contributes nothing to any future use of this room.
struct Boundary {
    /// The full raw width each side would have at this depth - note this
    /// is not `points.len()`, since most raw positions get pruned away.
    width: usize,
    points: Points,
    dists: Dists,
}

impl Boundary {
    /// The local id of a surviving point at (side, pos), if it has one.
    fn local_id(&self, side: Side, pos: usize) -> Option<usize> {
        self.points.iter().position(|&(s, p)| s == side && p == pos)
    }
}

/// Drops candidates that never reach another one, reindexing survivors to
/// a dense 0..len() local id space.
fn prune(candidates: &[(Side, usize)], raw: &Dists) -> (Points, Dists) {
    let n = candidates.len();
    let live: Vec<usize> = (0..n)
        .filter(|&i| (0..n).any(|j| raw[i][j] != UNREACHABLE))
        .collect();

    let points = live.iter().map(|&i| candidates[i]).collect();
    let dists = live
        .iter()
        .map(|&i| live.iter().map(|&j| raw[i][j]).collect())
        .collect();

    (points, dists)
}

/// The single opening on a mundane room's side, if it has one.
fn opening(room: &Grid<char>, side: Side) -> Option<Point> {
    let (width, height) = (room.width as i32, room.height as i32);

    match side {
        Side::Top => (0..width).map(|x| Point::new(x, 0)).find(|&p| room[p] == '.'),
        Side::Bottom => (0..width)
            .map(|x| Point::new(x, height - 1))
            .find(|&p| room[p] == '.'),
        Side::Left => (0..height).map(|y| Point::new(0, y)).find(|&p| room[p] == '.'),
        Side::Right => (0..height)
            .map(|y| Point::new(width - 1, y))
            .find(|&p| room[p] == '.'),
    }
}

/// Compresses a mundane room into a boundary representation.
fn compress_mundane(room: &Grid<char>) -> Result<Boundary> {
    let openings = SIDES
        .iter()
        .map(|&side| opening(room, side).ok_or_else(|| anyhow!("missing opening on side {side:?}")))
        .collect::<Result<Vec<_>>>()?;

    let mut raw = vec![vec![UNREACHABLE; openings.len()]; openings.len()];
    for (i, &from) in openings.iter().enumerate() {
        let dist = room.bfs(from, |_, &c| c == '.');

        for (j, &to) in openings.iter().enumerate() {
            if i != j
                && let Some(d) = dist[to]
            {
                raw[i][j] = d;
            }
        }
    }

    let candidates: Points = SIDES.iter().map(|&side| (side, 0)).collect();
    let (points, dists) = prune(&candidates, &raw);

    Ok(Boundary {
        width: 1,
        points,
        dists,
    })
}

struct Graph {
    adj: Vec<Vec<(usize, usize)>>,
}

impl Graph {
    fn new(size: usize) -> Self {
        Self {
            adj: vec![Vec::new(); size],
        }
    }

    fn add_edge(&mut self, u: usize, v: usize, w: usize) {
        self.adj[u].push((v, w));
        self.adj[v].push((u, w));
    }

    /// Runs Dijkstra's algorithm from every node in `sources` at once,
    /// filling `dist` (sized to this graph's node count) with each node's
    /// distance to its nearest source, or `UNREACHABLE` if unreached. `dist`
    /// and `queue` are caller-owned scratch space, reused across calls to
    /// avoid repeated allocation.
    fn dijkstra(&self, sources: &[usize], dist: &mut [usize], queue: &mut BinaryHeap<Reverse<(usize, usize)>>) {
        dist.fill(UNREACHABLE);
        queue.clear();
        for &src in sources {
            dist[src] = 0;
            queue.push(Reverse((0, src)));
        }

        while let Some(Reverse((d, v))) = queue.pop() {
            if d > dist[v] {
                continue;
            }
            for &(w, weight) in &self.adj[v] {
                let nd = d + weight;
                if nd < dist[w] {
                    dist[w] = nd;
                    queue.push(Reverse((nd, w)));
                }
            }
        }
    }
}

/// Resolves every cell of a room's recursive grid to its already-compressed
/// child Boundary, in row-major order.
fn resolve_children<'a>(room: &Grid<char>, table: &'a FxHashMap<char, Boundary>) -> Vec<&'a Boundary> {
    let mut children = Vec::with_capacity(room.width * room.height);
    for r in 0..room.height {
        for c in 0..room.width {
            children.push(&table[&room[Point::new(c as i32, r as i32)]]);
        }
    }
    children
}

/// Each cell's starting node id in the shared graph, plus the total node
/// count - a cell contributes one node per surviving point it has.
fn node_offsets(children: &[&Boundary]) -> (Vec<usize>, usize) {
    let mut offset = Vec::with_capacity(children.len());
    let mut total = 0;
    for child in children {
        offset.push(total);
        total += child.points.len();
    }
    (offset, total)
}

/// Builds the graph for one level up: nodes are every cell's surviving
/// points, edges are each cell's own internal distances plus weight-1
/// steps across shared walls between matching raw positions.
fn build_graph(rows: usize, cols: usize, children: &[&Boundary], offset: &[usize], total: usize) -> Graph {
    let node_id = |r: usize, c: usize, local: usize| offset[r * cols + c] + local;
    let mut graph = Graph::new(total);

    for r in 0..rows {
        for c in 0..cols {
            let cell = children[r * cols + c];

            for (a, row) in cell.dists.iter().enumerate() {
                for (b, &dist) in row.iter().enumerate().skip(a + 1) {
                    if dist != UNREACHABLE {
                        graph.add_edge(node_id(r, c, a), node_id(r, c, b), dist);
                    }
                }
            }

            if c + 1 < cols {
                let right_neighbour = children[r * cols + c + 1];
                for (i, &(side, pos)) in cell.points.iter().enumerate() {
                    if side == Side::Right
                        && let Some(j) = right_neighbour.local_id(Side::Left, pos)
                    {
                        graph.add_edge(node_id(r, c, i), node_id(r, c + 1, j), 1);
                    }
                }
            }
            if r + 1 < rows {
                let below_neighbour = children[(r + 1) * cols + c];
                for (i, &(side, pos)) in cell.points.iter().enumerate() {
                    if side == Side::Bottom
                        && let Some(j) = below_neighbour.local_id(Side::Top, pos)
                    {
                        graph.add_edge(node_id(r, c, i), node_id(r + 1, c, j), 1);
                    }
                }
            }
        }
    }

    graph
}

/// This composite's own boundary candidates: each one is a (side, raw
/// position) in the parent's coordinate space, paired with the graph node
/// it maps to.
fn exterior_candidates(
    rows: usize,
    cols: usize,
    children: &[&Boundary],
    offset: &[usize],
    child_width: usize,
) -> (Points, Vec<usize>) {
    let node_id = |r: usize, c: usize, local: usize| offset[r * cols + c] + local;

    let mut points = Vec::new();
    let mut nodes = Vec::new();
    let mut collect = |r: usize, c: usize, band: usize, side: Side| {
        for (i, &(s, pos)) in children[r * cols + c].points.iter().enumerate() {
            if s == side {
                points.push((side, band * child_width + pos));
                nodes.push(node_id(r, c, i));
            }
        }
    };

    for c in 0..cols {
        collect(0, c, c, Side::Top);
        collect(rows - 1, c, c, Side::Bottom);
    }
    for r in 0..rows {
        collect(r, 0, r, Side::Left);
        collect(r, cols - 1, r, Side::Right);
    }

    (points, nodes)
}

/// Pairwise distances between `nodes` in `graph`, self-pairs excluded.
fn pairwise_distances(graph: &Graph, nodes: &[usize], node_count: usize) -> Dists {
    let mut dist = vec![UNREACHABLE; node_count];
    let mut queue = BinaryHeap::new();
    let mut raw = vec![vec![UNREACHABLE; nodes.len()]; nodes.len()];

    for (a, &src) in nodes.iter().enumerate() {
        graph.dijkstra(&[src], &mut dist, &mut queue);
        for (b, &dst) in nodes.iter().enumerate() {
            if a != b {
                raw[a][b] = dist[dst];
            }
        }
    }

    raw
}

/// Compresses a room deployed one level deeper, given its already-compressed
/// recursive grid of children, into a boundary representation.
fn compress_recursive(room: &Grid<char>, prev_table: &FxHashMap<char, Boundary>) -> Boundary {
    let composite = Composite::new(room, prev_table);
    let raw = pairwise_distances(&composite.graph, &composite.nodes, composite.node_count);
    let (points, dists) = prune(&composite.candidates, &raw);

    Boundary {
        width: composite.width,
        points,
        dists,
    }
}

/// A room deployed one level deeper, as a graph over its children's
/// boundary points, plus which of those points lie on its own exterior.
struct Composite {
    graph: Graph,
    node_count: usize,
    /// Exterior points as (side, raw position) in this room's coordinates.
    candidates: Points,
    /// The graph node each of `candidates` maps to.
    nodes: Vec<usize>,
    width: usize,
}

impl Composite {
    fn new(room: &Grid<char>, prev_table: &FxHashMap<char, Boundary>) -> Self {
        let (rows, cols) = (room.height, room.width);
        let children = resolve_children(room, prev_table);
        let child_width = children[0].width;

        let (offset, node_count) = node_offsets(&children);
        let graph = build_graph(rows, cols, &children, &offset, node_count);
        let (candidates, nodes) = exterior_candidates(rows, cols, &children, &offset, child_width);

        Self {
            graph,
            node_count,
            candidates,
            nodes,
            width: cols * child_width,
        }
    }

    /// The graph nodes of this room's exterior points on `side`.
    fn nodes_on(&self, side: Side) -> impl Iterator<Item = usize> {
        self.candidates
            .iter()
            .zip(&self.nodes)
            .filter(move |&(&(s, _), _)| s == side)
            .map(|(_, &node)| node)
    }
}

/// Shortest left-to-right path across `room` deployed one level deeper.
///
/// Gives the same answer as `min_left_right(&compress_recursive(..))`, but
/// needs only one Dijkstra seeded from every left point, instead of one per
/// exterior point.
fn shortest_left_right(room: &Grid<char>, prev_table: &FxHashMap<char, Boundary>) -> Option<usize> {
    let composite = Composite::new(room, prev_table);
    let sources: Vec<usize> = composite.nodes_on(Side::Left).collect();

    let mut dist = vec![UNREACHABLE; composite.node_count];
    composite.graph.dijkstra(&sources, &mut dist, &mut BinaryHeap::new());

    composite
        .nodes_on(Side::Right)
        .map(|node| dist[node])
        .filter(|&d| d != UNREACHABLE)
        .min()
}

/// Minimum left-to-right distance in a Boundary.
#[cfg(test)]
fn min_left_right(boundary: &Boundary) -> Option<usize> {
    let local_ids_on = |side: Side| {
        boundary
            .points
            .iter()
            .enumerate()
            .filter(move |&(_, &(s, _))| s == side)
            .map(|(i, _)| i)
    };

    local_ids_on(Side::Left)
        .flat_map(|i| local_ids_on(Side::Right).map(move |j| boundary.dists[i][j]))
        .filter(|&d| d != UNREACHABLE)
        .min()
}

/// The workshop is room 'T' deployed recursively, then deployed 8 further
/// times (so 9 levels of recursion in total) before going mundane.
const EXPANSIONS: usize = 9;

fn part1(input: &Input) -> usize {
    // Every room at a level depends only on the level below, so each level's
    // rooms are compressed in parallel.
    let mut table: FxHashMap<char, Boundary> = input
        .par_iter()
        .map(|(&name, room)| {
            (
                name,
                compress_mundane(&room.mundane).expect("every room has an opening on each side"),
            )
        })
        .collect();

    // Any room can appear inside any other, so every level but the last needs
    // all of them. The last level only needs the workshop's shortest path.
    for _ in 1..EXPANSIONS {
        table = input
            .par_iter()
            .map(|(&name, room)| (name, compress_recursive(&room.recursive, &table)))
            .collect();
    }

    let workshop = &input.get(&'T').expect("input has a workshop room 'T'").recursive;
    shortest_left_right(workshop, &table).expect("workshop has a path from left to right")
}

fn part2(_input: &Input) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use std::collections::HashSet;

    const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##";

    #[test]
    fn test_parse_input() {
        let input = parse_input(EXAMPLE).unwrap();

        assert_eq!(input.len(), 4);
        assert_eq!(input[&'T'].recursive.width, 5);
        assert_eq!(input[&'T'].recursive.height, 5);
        assert_eq!(input[&'T'].mundane.width, 5);
        assert_eq!(input[&'T'].mundane.height, 5);
    }

    #[test]
    fn test_shortest_depth1() {
        let input = parse_input(EXAMPLE).unwrap();

        assert_eq!(shortest_depth1(&input, 'T').unwrap(), 40);
    }

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();

        assert_eq!(part1(&input), 19472200);
    }

    #[test]
    fn test_compress_recursive_depth1() {
        let input = parse_input(EXAMPLE).unwrap();

        let mut table = FxHashMap::default();
        for (&name, room) in &input {
            table.insert(name, compress_mundane(&room.mundane).unwrap());
        }

        let boundary = compress_recursive(&input[&'T'].recursive, &table);
        assert_eq!(shortest_left_right(&input[&'T'].recursive, &table), Some(40));

        assert_eq!(min_left_right(&boundary), Some(40));
    }

    #[test]
    fn test_compress_recursive_depth2() {
        let input = parse_input(EXAMPLE).unwrap();

        // brute-force: materialize the literal 125x125 grid and BFS it.
        let expected = shortest_path(&materialize(&input, 'T', 2).unwrap()).unwrap();

        // compressed: build depth-0, then depth-1, then compress 'T' one
        // more level to depth 2, and compare.
        let mut depth0 = FxHashMap::default();
        for (&name, room) in &input {
            depth0.insert(name, compress_mundane(&room.mundane).unwrap());
        }

        let mut depth1 = FxHashMap::default();
        for (&name, room) in &input {
            depth1.insert(name, compress_recursive(&room.recursive, &depth0));
        }

        let boundary = compress_recursive(&input[&'T'].recursive, &depth1);
        assert_eq!(
            shortest_left_right(&input[&'T'].recursive, &depth1),
            Some(expected)
        );

        assert_eq!(min_left_right(&boundary), Some(expected));
    }

    #[test]
    fn test_compress_mundane_fully_connected() {
        let input = parse_input(EXAMPLE).unwrap();
        let boundary = compress_mundane(&input[&'T'].mundane).unwrap();

        // room T's floor plan connects all 4 openings to each other, so
        // none are pruned - local ids match the original [top, bottom,
        // left, right] order.
        assert_eq!(boundary.width, 1);
        assert_eq!(boundary.points.len(), 4);
        assert_eq!(boundary.dists[0][1], 6); // top-bottom
        assert_eq!(boundary.dists[0][2], 8); // top-left
        assert_eq!(boundary.dists[0][3], 4); // top-right
        assert_eq!(boundary.dists[1][2], 4); // bottom-left
        assert_eq!(boundary.dists[1][3], 4); // bottom-right
        assert_eq!(boundary.dists[2][3], 6); // left-right
    }

    #[test]
    fn test_compress_mundane_partially_disconnected() {
        let input = parse_input(EXAMPLE).unwrap();
        let boundary = compress_mundane(&input[&'t'].mundane).unwrap();

        // room t's floor plan is two separate dead-end pairs: top only
        // reaches right, and left only reaches bottom - there's no path
        // between the two pairs at all, but all 4 openings still reach
        // *something*, so none are pruned.
        assert_eq!(boundary.width, 1);
        assert_eq!(boundary.points.len(), 4);
        assert_eq!(boundary.dists[0][3], 4); // top-right
        assert_eq!(boundary.dists[1][2], 4); // bottom-left
        assert_eq!(boundary.dists[0][1], UNREACHABLE); // top-bottom
        assert_eq!(boundary.dists[0][2], UNREACHABLE); // top-left
        assert_eq!(boundary.dists[1][3], UNREACHABLE); // bottom-right
        assert_eq!(boundary.dists[2][3], UNREACHABLE); // left-right
    }

    #[test]
    fn test_compress_mundane_fully_disconnected() {
        let input = parse_input(EXAMPLE).unwrap();
        let boundary = compress_mundane(&input[&'9'].mundane).unwrap();

        // none of room 9's 4 openings connect to any other, so all 4 are
        // pruned - this room contributes nothing at any depth.
        assert_eq!(boundary.width, 1);
        assert!(boundary.points.is_empty());
        assert!(boundary.dists.is_empty());
    }

    /// Materialises a room deployed recursively `depth` levels deep, with
    /// mundane rooms at the bottom. Only usable for small depths (0 or 1,
    /// giving a 5x5 or 25x25 grid) - exists purely to validate the
    /// compressed `compress_mundane`/`compress_recursive` approach against
    /// a known-correct brute-force answer before trusting deeper depths
    /// where this would be far too large to build directly.
    fn materialize(rooms: &Input, name: char, depth: usize) -> Result<Grid<char>> {
        let room = rooms
            .get(&name)
            .ok_or_else(|| anyhow!("unknown room: {name}"))?;

        if depth == 0 {
            return Ok(room.mundane.clone());
        }

        let room_w = room.recursive.width as i32;
        let room_h = room.recursive.height as i32;

        let tiles: Vec<Vec<Grid<char>>> = (0..room_h)
            .map(|ry| {
                (0..room_w)
                    .map(|rx| materialize(rooms, room.recursive[Point::new(rx, ry)], depth - 1))
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()?;

        let tile_w = tiles[0][0].width as i32;
        let tile_h = tiles[0][0].height as i32;

        let mut grid = Grid::new('#', (room_w * tile_w) as usize, (room_h * tile_h) as usize);

        for ry in 0..room_h {
            for rx in 0..room_w {
                let tile = &tiles[ry as usize][rx as usize];
                for ty in 0..tile_h {
                    for tx in 0..tile_w {
                        let dest = Point::new(rx * tile_w + tx, ry * tile_h + ty);
                        grid[dest] = tile[Point::new(tx, ty)];
                    }
                }
            }
        }

        Ok(grid)
    }

    /// Fewest steps from any empty cell in the leftmost column to any empty
    /// cell in the rightmost column of a materialised room.
    fn shortest_path(grid: &Grid<char>) -> Result<usize> {
        let starts: Vec<Point> = (0..grid.height as i32)
            .map(|y| Point::new(0, y))
            .filter(|&p| grid[p] == '.')
            .collect();

        let ends: HashSet<Point> = (0..grid.height as i32)
            .map(|y| Point::new(grid.width as i32 - 1, y))
            .filter(|&p| grid[p] == '.')
            .collect();

        starts
            .into_iter()
            .filter_map(|start| {
                let dist = grid.bfs(start, |_, &c| c == '.');
                ends.iter().filter_map(|&e| dist[e]).min()
            })
            .min()
            .ok_or_else(|| anyhow!("no path between leftmost and rightmost columns"))
    }

    fn shortest_depth1(rooms: &Input, name: char) -> Result<usize> {
        shortest_path(&materialize(rooms, name, 1)?)
    }
}
