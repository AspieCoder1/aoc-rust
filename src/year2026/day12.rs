//! Advent of Code 2026 Day 12
//! Link: <https://adventofcode.com/2026/day/12>
//!

use crate::utils::grid::Grid;
use crate::utils::point::Point;
use anyhow::{Result, anyhow};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// A room's definitions: a grid of other room names to deploy recursively,
/// and a grid of walls/floor to deploy mundanely.
struct Room {
    recursive: Grid<char>,
    mundane: Grid<char>,
}

type Input = HashMap<char, Room>;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let input = parse_input(input)?;

    Ok((part1(&input), part2(&input)))
}

fn parse_input(input: &str) -> Result<Input> {
    let mut rooms = HashMap::new();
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
    // Two equal-sized grids back to back: the recursive layout, then the
    // mundane one - room size varies (5x5 in the example, 19x19 in the
    // real input), so split dynamically rather than assuming 5x5.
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

/// (side, raw position along that side) for a boundary point.
type Points = Vec<(Side, usize)>;

/// Sentinel distance meaning "no path between these two points".
const UNREACHABLE: usize = usize::MAX;

/// Dense n x n pairwise distances between boundary points, indexed by
/// local id (index into a `Points` list). n stays small in practice (this
/// puzzle's rooms only ever stay connected through a handful of points),
/// so a dense matrix is both simpler and faster than hashing pairs.
type Dists = Vec<Vec<usize>>;

/// Representation of a room's boundary, pruned to only the points that
/// actually reach something else - a point that's isolated (never
/// connecting to anything beyond itself) is dropped rather than carried
/// forward, since it contributes nothing to any future use of this room
/// and its count would otherwise grow by a factor of 5 every level.
struct Boundary {
    /// How many points sit along each side of the boundary at this depth,
    /// nᵈ where n is the mundane room's size - note this is the full raw
    /// width, not `points.len()`, since most raw positions are pruned.
    width: usize,
    /// The surviving points - the index into this Vec is this Boundary's
    /// own local id, used as the key space for `dists`.
    points: Points,
    /// Self-pairs are always `UNREACHABLE` (trivially 0, not worth
    /// keeping).
    dists: Dists,
}

/// Given candidate boundary points and the dense (self-pair-free)
/// distances between them, drops any candidate that never reaches
/// another one and reindexes the survivors to a dense 0..len() local id
/// space.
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

/// Compresses a mundane room into a boundary representation.
fn compress_mundane(room: &Grid<char>) -> Result<Boundary> {
    let width = room.width as i32;
    let height = room.height as i32;

    let top = (0..width)
        .find(|&x| room[Point::new(x, 0)] == '.')
        .map(|x| Point::new(x, 0));
    let bottom = (0..width)
        .find(|&x| room[Point::new(x, height - 1)] == '.')
        .map(|x| Point::new(x, height - 1));
    let left = (0..height)
        .find(|&y| room[Point::new(0, y)] == '.')
        .map(|y| Point::new(0, y));
    let right = (0..height)
        .find(|&y| room[Point::new(width - 1, y)] == '.')
        .map(|y| Point::new(width - 1, y));

    let candidates = [
        (Side::Top, top),
        (Side::Bottom, bottom),
        (Side::Left, left),
        (Side::Right, right),
    ];

    let mut raw = vec![vec![UNREACHABLE; candidates.len()]; candidates.len()];
    for (i, &(_, p)) in candidates.iter().enumerate() {
        let p = p.ok_or_else(|| anyhow!("missing opening on side {i}"))?;
        let d = room.bfs(p, |_, &c| c == '.');

        for (j, &(_, q)) in candidates.iter().enumerate() {
            if i == j {
                continue;
            }
            let q = q.ok_or_else(|| anyhow!("missing opening on side {j}"))?;
            // Not every pair of openings is necessarily connected within
            // this one room - leave the sentinel rather than panic.
            if let Some(&dist) = d.get(&q) {
                raw[i][j] = dist;
            }
        }
    }

    let candidate_sides: Vec<(Side, usize)> =
        candidates.iter().map(|&(side, _)| (side, 0)).collect();
    let (points, dists) = prune(&candidate_sides, &raw);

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

    /// Add an edge to the graph.
    fn add_edge(&mut self, u: usize, v: usize, w: usize) {
        self.adj[u].push((v, w));
        self.adj[v].push((u, w));
    }

    /// Runs Dijkstra's algorithm from `src`, filling `dist` (sized to this
    /// graph's node count) with each node's distance, or `UNREACHABLE` if
    /// it's never reached. `dist` and `queue` are caller-owned so they can
    /// be reused across many calls instead of allocating fresh storage
    /// every time - this runs once per exterior point per room per depth,
    /// so reusing scratch buffers avoids a lot of allocator churn.
    fn dijkstra(&self, src: usize, dist: &mut [usize], queue: &mut BinaryHeap<Reverse<(usize, usize)>>) {
        dist.fill(UNREACHABLE);
        dist[src] = 0;

        queue.clear();
        queue.push(Reverse((0, src)));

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

/// Compresses a room deployed one level deeper, given its already-compressed
/// recursive grid of children, into a boundary representation.
///
/// Each child only contributes its own already-pruned live points - most
/// of a child's raw `width` worth of positions are dead ends, so neither
/// the graph nor the number of Dijkstra runs grows with depth, only with
/// however many points each room type genuinely stays connected through.
fn compress_recursive(room: &Grid<char>, prev_table: &HashMap<char, Boundary>) -> Boundary {
    let rows = room.height;
    let cols = room.width;

    // Resolve every cell's child Boundary once up front, rather than
    // repeating the HashMap/Grid lookup on every later access.
    let mut children = Vec::with_capacity(rows * cols);
    for r in 0..rows {
        for c in 0..cols {
            children.push(&prev_table[&room[Point::new(c as i32, r as i32)]]);
        }
    }
    let child = |r: usize, c: usize| children[r * cols + c];
    let child_width = child(0, 0).width;

    // Graph-node-id offset for each child, based on how many live points
    // it actually has left, not its full theoretical width.
    let mut offset = vec![0usize; rows * cols];
    let mut total = 0usize;
    for r in 0..rows {
        for c in 0..cols {
            offset[r * cols + c] = total;
            total += child(r, c).points.len();
        }
    }
    let node_id = |r: usize, c: usize, local: usize| offset[r * cols + c] + local;

    // A child's local id for a given (side, raw position), if that point
    // survived pruning in its own Boundary.
    let find =
        |b: &Boundary, side: Side, pos: usize| b.points.iter().position(|&(s, p)| s == side && p == pos);

    let mut graph = Graph::new(total);

    for r in 0..rows {
        for c in 0..cols {
            let b = child(r, c);

            // Internal edges: this child's own already-pruned distances.
            for a in 0..b.points.len() {
                for bb in (a + 1)..b.points.len() {
                    if b.dists[a][bb] != UNREACHABLE {
                        graph.add_edge(node_id(r, c, a), node_id(r, c, bb), b.dists[a][bb]);
                    }
                }
            }

            // Adjacency edges: weight 1, matched by raw position along the
            // shared wall - only where both sides still have a live point.
            if c + 1 < cols {
                let left = child(r, c + 1);
                for (i, &(side, pos)) in b.points.iter().enumerate() {
                    if side == Side::Right
                        && let Some(j) = find(left, Side::Left, pos)
                    {
                        graph.add_edge(node_id(r, c, i), node_id(r, c + 1, j), 1);
                    }
                }
            }
            if r + 1 < rows {
                let top = child(r + 1, c);
                for (i, &(side, pos)) in b.points.iter().enumerate() {
                    if side == Side::Bottom
                        && let Some(j) = find(top, Side::Top, pos)
                    {
                        graph.add_edge(node_id(r, c, i), node_id(r + 1, c, j), 1);
                    }
                }
            }
        }
    }

    // This composite's own exterior candidates, drawn only from children's
    // already-pruned live points, expressed in parent raw-position terms.
    let mut candidates = Vec::new();
    let mut candidate_nodes = Vec::new();
    let mut add_candidates = |r: usize, c: usize, band: usize, side: Side| {
        for (i, &(s, pos)) in child(r, c).points.iter().enumerate() {
            if s == side {
                candidates.push((side, band * child_width + pos));
                candidate_nodes.push(node_id(r, c, i));
            }
        }
    };
    for c in 0..cols {
        add_candidates(0, c, c, Side::Top);
    }
    for c in 0..cols {
        add_candidates(rows - 1, c, c, Side::Bottom);
    }
    for r in 0..rows {
        add_candidates(r, 0, r, Side::Left);
    }
    for r in 0..rows {
        add_candidates(r, cols - 1, r, Side::Right);
    }

    // Scratch buffers, reused for every exterior point's Dijkstra run,
    // rather than allocating fresh storage on each of the (up to a few
    // hundred) calls.
    let mut dist = vec![UNREACHABLE; total];
    let mut queue = BinaryHeap::new();
    let mut raw = vec![vec![UNREACHABLE; candidates.len()]; candidates.len()];
    for (a, &src) in candidate_nodes.iter().enumerate() {
        graph.dijkstra(src, &mut dist, &mut queue);
        for (b, &dst) in candidate_nodes.iter().enumerate() {
            if a != b {
                raw[a][b] = dist[dst];
            }
        }
    }

    let (points, dists) = prune(&candidates, &raw);

    Boundary {
        width: cols * child_width,
        points,
        dists,
    }
}

/// Minimum left-to-right distance in a Boundary.
fn min_left_right(boundary: &Boundary) -> Option<usize> {
    let local = |side: Side| {
        boundary
            .points
            .iter()
            .enumerate()
            .filter(move |&(_, &(s, _))| s == side)
            .map(|(i, _)| i)
    };

    local(Side::Left)
        .flat_map(|i| local(Side::Right).map(move |j| boundary.dists[i][j]))
        .filter(|&d| d != UNREACHABLE)
        .min()
}

/// The workshop is room 'T' deployed recursively, then deployed 8 further
/// times (so 9 levels of recursion in total) before going mundane.
const EXPANSIONS: usize = 9;

fn part1(input: &Input) -> usize {
    let mut table: HashMap<char, Boundary> = input
        .iter()
        .map(|(&name, room)| {
            (
                name,
                compress_mundane(&room.mundane).expect("every room has an opening on each side"),
            )
        })
        .collect();

    for _ in 0..EXPANSIONS {
        table = input
            .iter()
            .map(|(&name, room)| (name, compress_recursive(&room.recursive, &table)))
            .collect();
    }

    min_left_right(&table[&'T']).expect("workshop has a path from left to right")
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

        let mut table = HashMap::new();
        for (&name, room) in &input {
            table.insert(name, compress_mundane(&room.mundane).unwrap());
        }

        let boundary = compress_recursive(&input[&'T'].recursive, &table);

        assert_eq!(min_left_right(&boundary), Some(40));
    }

    #[test]
    fn test_compress_recursive_depth2() {
        let input = parse_input(EXAMPLE).unwrap();

        // brute-force: materialize the literal 125x125 grid and BFS it.
        let expected = shortest_path(&materialize(&input, 'T', 2).unwrap()).unwrap();

        // compressed: build depth-0, then depth-1, then compress 'T' one
        // more level to depth 2, and compare.
        let mut depth0 = HashMap::new();
        for (&name, room) in &input {
            depth0.insert(name, compress_mundane(&room.mundane).unwrap());
        }

        let mut depth1 = HashMap::new();
        for (&name, room) in &input {
            depth1.insert(name, compress_recursive(&room.recursive, &depth0));
        }

        let boundary = compress_recursive(&input[&'T'].recursive, &depth1);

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
                ends.iter().filter_map(|e| dist.get(e)).min().copied()
            })
            .min()
            .ok_or_else(|| anyhow!("no path between leftmost and rightmost columns"))
    }

    fn shortest_depth1(rooms: &Input, name: char) -> Result<usize> {
        shortest_path(&materialize(rooms, name, 1)?)
    }
}
