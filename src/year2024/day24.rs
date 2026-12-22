//! Advent of Code 2024 Day 24
//!
//! Link: <https://adventofcode.com/2024/day/24>

use anyhow::{Context, Result, bail};
use itertools::Itertools;
use rustc_hash::FxHashMap;
use std::str::FromStr;

pub fn main(input: &str) -> Result<(u64, String)> {
    let circuit = parse_input(input)?;

    Ok((
        read_number(&simulate(&circuit), 'z'),
        swapped_wires(&circuit).join(","),
    ))
}

/// The logic a gate applies to its two inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    And,
    Or,
    Xor,
}

impl Op {
    /// Applies this operation to two input bits.
    fn apply(self, a: bool, b: bool) -> bool {
        match self {
            Op::And => a & b,
            Op::Or => a | b,
            Op::Xor => a ^ b,
        }
    }
}

impl FromStr for Op {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "AND" => Ok(Op::And),
            "OR" => Ok(Op::Or),
            "XOR" => Ok(Op::Xor),
            _ => bail!("Invalid gate operation {s:?}"),
        }
    }
}

/// A gate such as `x00 AND y00 -> z00`.
#[derive(Debug, PartialEq, Eq)]
struct Gate<'a> {
    a: &'a str,
    op: Op,
    b: &'a str,
    out: &'a str,
}

/// The system's starting wire values and its gates. Gates are listed in no
/// particular order: a gate can come before the gates that feed it.
struct Circuit<'a> {
    initial: FxHashMap<&'a str, bool>,
    gates: Vec<Gate<'a>>,
}

/// Parses the starting wire values (`x00: 1`), a blank line, then the gates
/// (`x00 AND y00 -> z00`).
fn parse_input(input: &str) -> Result<Circuit<'_>> {
    let (wires, gates) = input
        .split_once("\n\n")
        .context("Missing blank line between wires and gates")?;

    let initial = wires
        .lines()
        .map(|line| {
            let (wire, value) = line
                .split_once(": ")
                .with_context(|| format!("Invalid wire {line:?}"))?;
            let value = match value {
                "0" => false,
                "1" => true,
                _ => bail!("Invalid wire value {value:?}"),
            };
            Ok((wire, value))
        })
        .collect::<Result<_>>()?;

    let gates = gates
        .lines()
        .map(|line| {
            let (inputs, out) = line
                .split_once(" -> ")
                .with_context(|| format!("Invalid gate {line:?}"))?;
            let (a, op, b) = inputs
                .split(' ')
                .collect_tuple()
                .with_context(|| format!("Invalid gate {line:?}"))?;
            Ok(Gate {
                a,
                op: op.parse()?,
                b,
                out,
            })
        })
        .collect::<Result<_>>()?;

    Ok(Circuit { initial, gates })
}

/// Runs the circuit until every gate has produced its output, and returns the
/// value of every wire.
fn simulate<'a>(circuit: &Circuit<'a>) -> FxHashMap<&'a str, bool> {
    let gate_for: FxHashMap<_, _> = circuit.gates.iter().map(|gate| (gate.out, gate)).collect();

    let mut values = circuit.initial.clone();
    for gate in &circuit.gates {
        wire_value(gate.out, &gate_for, &mut values);
    }
    values
}

/// Returns a wire's value, working backwards through the gates that feed it.
/// Every value worked out is stored in `values`, so no gate runs twice.
fn wire_value<'a>(
    wire: &'a str,
    gate_for: &FxHashMap<&'a str, &Gate<'a>>,
    values: &mut FxHashMap<&'a str, bool>,
) -> bool {
    if let Some(&value) = values.get(wire) {
        return value;
    }

    let gate = gate_for
        .get(wire)
        .expect("wire should be a starting wire or a gate's output");
    let a = wire_value(gate.a, gate_for, values);
    let b = wire_value(gate.b, gate_for, values);
    let value = gate.op.apply(a, b);

    values.insert(wire, value);
    value
}

/// Reads the wires starting with `prefix` as a binary number: `<prefix>00` is
/// the least significant bit, `<prefix>01` the next, and so on.
fn read_number(wires: &FxHashMap<&str, bool>, prefix: char) -> u64 {
    wires
        .iter()
        .filter_map(|(name, &value)| {
            let bit: u32 = name.strip_prefix(prefix)?.parse().ok()?;
            Some(u64::from(value) << bit)
        })
        .sum()
}

/// Maps each wire to the operations of the gates it's an input to.
fn ops_fed<'a>(gates: &[Gate<'a>]) -> FxHashMap<&'a str, Vec<Op>> {
    let mut ops: FxHashMap<&str, Vec<Op>> = FxHashMap::default();
    for &Gate { op, a, b, .. } in gates {
        ops.entry(a).or_default().push(op);
        ops.entry(b).or_default().push(op);
    }
    ops
}

/// Returns whether `wire` is one of the adder's inputs: an `x` or `y` wire.
fn is_input(wire: &str) -> bool {
    wire.starts_with(['x', 'y'])
}

/// Returns whether `gate`'s output breaks the pattern of a ripple-carry
/// adder, where `last_z` is the highest output bit. For each bit `i` after
/// bit 0, the adder has:
///
/// - `xi XOR yi -> sum`, `xi AND yi -> both`
/// - `sum XOR carry_in -> zi`, `sum AND carry_in -> pass`
/// - `both OR pass -> carry_out`
///
/// Bit 0 is only `x00 XOR y00 -> z00` and `x00 AND y00 -> carry`, and
/// `last_z` is the final carry. So a gate's output is misplaced if:
///
/// 1. it's a `z` wire but the gate isn't XOR, unless it's `last_z`, which
///    must come from an OR;
/// 2. the gate is an XOR without `x`/`y` inputs, but the output isn't a `z`;
/// 3. the gate is `xi XOR yi` (not bit 0), but the output feeds no XOR;
/// 4. the gate is an AND (not bit 0), but the output feeds no OR.
fn is_misplaced(gate: &Gate, ops_fed: &FxHashMap<&str, Vec<Op>>, last_z: &str) -> bool {
    let writes_z = gate.out.starts_with('z');
    let from_inputs = is_input(gate.a) && is_input(gate.b);
    let is_bit_0 = from_inputs && gate.a.ends_with("00");
    let feeds = |op| ops_fed.get(gate.out).is_some_and(|ops| ops.contains(&op));
    let is_last_z = gate.out == last_z;

    match gate.op {
        // Rule 1: the final carry must come from an OR.
        _ if is_last_z => gate.op != Op::Or,
        // Rule 3: an `xi XOR yi` sum must feed the XOR that makes `zi`.
        Op::Xor if from_inputs => !is_bit_0 && !feeds(Op::Xor),
        // Rule 2: any other XOR makes a `z` bit.
        Op::Xor => !writes_z,
        // Rules 1 and 4: an AND must never write a `z` bit, and must feed an OR.
        Op::And => writes_z || (!is_bit_0 && !feeds(Op::Or)),
        // Rule 1: an OR may only write the final carry, checked above.
        Op::Or => writes_z,
    }
}

/// Returns the outputs of the gates that break the adder's pattern, sorted.
///
/// This relies on the circuit being a ripple-carry adder with exactly four
/// pairs of outputs swapped, as the puzzle promises. It finds which wires are
/// wrong, not which pairs they form, which is all the answer needs.
fn swapped_wires<'a>(circuit: &Circuit<'a>) -> Vec<&'a str> {
    let last_z = circuit
        .gates
        .iter()
        .map(|gate| gate.out)
        .filter(|out| out.starts_with('z'))
        .max()
        .expect("circuit should have z outputs");
    let ops = ops_fed(&circuit.gates);
    let mut misplaced: Vec<_> = circuit
        .gates
        .iter()
        .filter(|gate| is_misplaced(gate, &ops, last_z))
        .map(|gate| gate.out)
        .collect();
    misplaced.sort_unstable();
    misplaced
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL_EXAMPLE: &str = "\
x00: 1
x01: 1
x02: 1
y00: 0
y01: 1
y02: 0

x00 AND y00 -> z00
x01 XOR y01 -> z01
x02 OR y02 -> z02";

    const LARGE_EXAMPLE: &str = "\
x00: 1
x01: 0
x02: 1
x03: 1
x04: 0
y00: 1
y01: 1
y02: 1
y03: 1
y04: 1

ntg XOR fgs -> mjb
y02 OR x01 -> tnw
kwq OR kpj -> z05
x00 OR x03 -> fst
tgd XOR rvg -> z01
vdt OR tnw -> bfw
bfw AND frj -> z10
ffh OR nrd -> bqk
y00 AND y03 -> djm
y03 OR y00 -> psh
bqk OR frj -> z08
tnw OR fst -> frj
gnj AND tgd -> z11
bfw XOR mjb -> z00
x03 OR x00 -> vdt
gnj AND wpb -> z02
x04 AND y00 -> kjc
djm OR pbm -> qhw
nrd AND vdt -> hwm
kjc AND fst -> rvg
y04 OR y02 -> fgs
y01 AND x02 -> pbm
ntg OR kjc -> kwq
psh XOR fgs -> tgd
qhw XOR tgd -> z09
pbm OR djm -> kpj
x03 XOR y03 -> ffh
x00 XOR y04 -> ntg
bfw OR bqk -> z06
nrd XOR fgs -> wpb
frj XOR qhw -> z04
bqk OR frj -> z07
y03 OR x01 -> nrd
hwm AND bqk -> z03
tgd XOR rvg -> z12
tnw OR pbm -> gnj";

    #[test]
    fn test_parses_small_example() {
        let circuit = parse_input(SMALL_EXAMPLE).unwrap();
        assert_eq!(circuit.initial.len(), 6);
        assert!(circuit.initial["x01"]);
        assert!(!circuit.initial["y00"]);
        assert_eq!(
            circuit.gates[1],
            Gate {
                a: "x01",
                op: Op::Xor,
                b: "y01",
                out: "z01",
            }
        );
    }

    #[test]
    fn test_rejects_invalid_input() {
        assert!(parse_input("x00: 1\n\nx00 NAND y00 -> z00").is_err());
        assert!(parse_input("x00: 2\n\nx00 AND y00 -> z00").is_err());
        assert!(parse_input("x00: 1\n\nx00 AND -> z00").is_err());
        assert!(parse_input("x00: 1").is_err());
    }

    #[test]
    fn test_applies_each_op() {
        for (a, b) in [(false, false), (false, true), (true, false), (true, true)] {
            assert_eq!(Op::And.apply(a, b), a && b);
            assert_eq!(Op::Or.apply(a, b), a || b);
            assert_eq!(Op::Xor.apply(a, b), a != b);
        }
    }

    #[test]
    fn test_simulates_small_example() {
        let wires = simulate(&parse_input(SMALL_EXAMPLE).unwrap());
        assert!(!wires["z00"]);
        assert!(!wires["z01"]);
        assert!(wires["z02"]);
        // Starting wires are kept too.
        assert!(wires["x00"]);
    }

    #[test]
    fn test_simulates_gates_in_any_order() {
        // `z05` is listed third, but its inputs come from gates further down.
        let wires = simulate(&parse_input(LARGE_EXAMPLE).unwrap());
        assert!(wires["z05"]);
        assert!(!wires["z12"]);
    }

    #[test]
    fn test_part1_small_example() {
        let wires = simulate(&parse_input(SMALL_EXAMPLE).unwrap());
        assert_eq!(read_number(&wires, 'z'), 4);
    }

    #[test]
    fn test_part1_large_example() {
        let wires = simulate(&parse_input(LARGE_EXAMPLE).unwrap());
        assert_eq!(read_number(&wires, 'z'), 2024);
    }

    #[test]
    fn test_reads_x_and_y_too() {
        let wires = parse_input(SMALL_EXAMPLE).unwrap().initial;
        assert_eq!(read_number(&wires, 'x'), 0b111);
        assert_eq!(read_number(&wires, 'y'), 0b010);
    }

    /// A correct 3-bit ripple-carry adder, set up to add 3 and 6. Its wires
    /// are named after their roles: `s` sum, `b` both, `p` pass, `c` carry.
    const ADDER: &str = "\
x00: 1
x01: 1
x02: 0
y00: 0
y01: 1
y02: 1

x00 XOR y00 -> z00
x00 AND y00 -> c00
x01 XOR y01 -> s01
x01 AND y01 -> b01
s01 XOR c00 -> z01
s01 AND c00 -> p01
b01 OR p01 -> c01
x02 XOR y02 -> s02
x02 AND y02 -> b02
s02 XOR c01 -> z02
s02 AND c01 -> p02
b02 OR p02 -> z03";

    /// Swaps two output wires in `ADDER`.
    fn adder_with_swap(a: &str, b: &str) -> String {
        ADDER
            .replace(&format!("-> {a}"), "-> TEMP")
            .replace(&format!("-> {b}"), &format!("-> {a}"))
            .replace("-> TEMP", &format!("-> {b}"))
    }

    #[test]
    fn test_adder_example_adds() {
        let wires = simulate(&parse_input(ADDER).unwrap());
        assert_eq!(read_number(&wires, 'x'), 3);
        assert_eq!(read_number(&wires, 'y'), 6);
        assert_eq!(read_number(&wires, 'z'), 9);
    }

    #[test]
    fn test_lists_ops_each_wire_feeds() {
        let circuit = parse_input(ADDER).unwrap();
        let ops = ops_fed(&circuit.gates);
        let mut s01 = ops["s01"].clone();
        s01.sort_unstable_by_key(|&op| op as u8);
        assert_eq!(s01, [Op::And, Op::Xor]);
        assert_eq!(ops["b01"], [Op::Or]);
        // `z` wires aren't inputs to anything.
        assert!(!ops.contains_key("z01"));
    }

    #[test]
    fn test_correct_adder_has_no_swaps() {
        let circuit = parse_input(ADDER).unwrap();
        assert!(swapped_wires(&circuit).is_empty());
    }

    #[test]
    fn test_finds_swapped_sum_and_pass() {
        // Rules 1 and 2: an AND writes `z01`, and an XOR writes `p01`. With
        // these inputs it still adds 3 + 6 correctly, which is why checking
        // the pattern beats trying a sum.
        let circuit_text = adder_with_swap("z01", "p01");
        let circuit = parse_input(&circuit_text).unwrap();
        assert_eq!(read_number(&simulate(&circuit), 'z'), 9);
        assert_eq!(swapped_wires(&circuit), ["p01", "z01"]);
    }

    #[test]
    fn test_finds_swapped_sum_and_both() {
        // Rules 3 and 4: `x02 XOR y02` now feeds an OR, and `x02 AND y02`
        // feeds no OR.
        let circuit_text = adder_with_swap("s02", "b02");
        let circuit = parse_input(&circuit_text).unwrap();
        assert_eq!(swapped_wires(&circuit), ["b02", "s02"]);
    }

    #[test]
    fn test_sorts_swapped_wires() {
        // With the gates listed in reverse, the gate writing `z01` comes
        // before the one writing `p01`, so the result must be sorted.
        let circuit_text = adder_with_swap("z01", "p01");
        let (wires, gates) = circuit_text.split_once("\n\n").unwrap();
        let reversed_gates: Vec<_> = gates.lines().rev().collect();
        let reversed = format!("{wires}\n\n{}", reversed_gates.join("\n"));
        let circuit = parse_input(&reversed).unwrap();
        assert_eq!(swapped_wires(&circuit), ["p01", "z01"]);
    }
}
