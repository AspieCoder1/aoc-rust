//! Advent of Code 2024 Day 24
//!
//! Link: <https://adventofcode.com/2024/day/24>

use anyhow::{Context, Result, bail};
use itertools::Itertools;
use rustc_hash::FxHashMap;
use std::str::FromStr;

pub fn main(input: &str) -> Result<(u64, usize)> {
    let circuit = parse_input(input)?;

    // TODO: part 2 once it's unlocked.
    Ok((read_number(&simulate(&circuit), 'z'), 0))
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
    fn parses_small_example() {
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
    fn rejects_invalid_input() {
        assert!(parse_input("x00: 1\n\nx00 NAND y00 -> z00").is_err());
        assert!(parse_input("x00: 2\n\nx00 AND y00 -> z00").is_err());
        assert!(parse_input("x00: 1\n\nx00 AND -> z00").is_err());
        assert!(parse_input("x00: 1").is_err());
    }

    #[test]
    fn applies_each_op() {
        for (a, b) in [(false, false), (false, true), (true, false), (true, true)] {
            assert_eq!(Op::And.apply(a, b), a && b);
            assert_eq!(Op::Or.apply(a, b), a || b);
            assert_eq!(Op::Xor.apply(a, b), a != b);
        }
    }

    #[test]
    fn simulates_small_example() {
        let wires = simulate(&parse_input(SMALL_EXAMPLE).unwrap());
        assert!(!wires["z00"]);
        assert!(!wires["z01"]);
        assert!(wires["z02"]);
        // Starting wires are kept too.
        assert!(wires["x00"]);
    }

    #[test]
    fn simulates_gates_in_any_order() {
        // `z05` is listed third, but its inputs come from gates further down.
        let wires = simulate(&parse_input(LARGE_EXAMPLE).unwrap());
        assert!(wires["z05"]);
        assert!(!wires["z12"]);
    }

    #[test]
    fn part1_small_example() {
        let wires = simulate(&parse_input(SMALL_EXAMPLE).unwrap());
        assert_eq!(read_number(&wires, 'z'), 4);
    }

    #[test]
    fn part1_large_example() {
        let wires = simulate(&parse_input(LARGE_EXAMPLE).unwrap());
        assert_eq!(read_number(&wires, 'z'), 2024);
    }

    #[test]
    fn reads_x_and_y_too() {
        let wires = parse_input(SMALL_EXAMPLE).unwrap().initial;
        assert_eq!(read_number(&wires, 'x'), 0b111);
        assert_eq!(read_number(&wires, 'y'), 0b010);
    }
}
