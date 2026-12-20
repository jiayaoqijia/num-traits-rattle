<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">num-traits-rattle</h1>

<p align="center">
  <strong>Numeric traits with proved contracts, for generic code</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-num/num-traits"><code>num-traits</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a> for the primitive integers
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20num--traits%200.2.19-575%2C816%20cases-blue" alt="tested against num-traits 0.2.19: 575,816 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-num/num-traits"><img src="https://img.shields.io/badge/port%20of-num--traits-dea584?logo=rust&amp;logoColor=white" alt="port of: num-traits" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#what-is-missing">What is missing</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#faq">FAQ</a>
</p>

> [!WARNING]
> This is a research project, and nobody has audited it. Rattle is a research preview. Don't use it in production.

> [!IMPORTANT]
> This port covers the twelve primitive integer types, and `Wrapping<T>` of them. `Float`, `FloatCore`, `FloatConst`,
> `Real`, `Inv` and the impls for `f32` and `f64` [are missing](#what-is-missing). Three things that the code
> does are tested and not proved: which kind of error `from_str_radix` gives, that `checked_pow` gives `None` only
> when the power doesn't fit, and that the free generic functions and the impls for `Wrapping<T>` never panic for a
> primitive integer where they shouldn't (they are proved not to panic if the methods of their bounds don't).

`num-traits` lets Rust code be generic over number types: `T: Zero + CheckedAdd` instead of `u32`. This port gives each
trait a contract over the integers, and proves it for `u8` to `u128`, `usize`, `i8` to `i128`, `isize` and
`Wrapping<T>`. The
contracts are on the traits, so a generic function can prove things about its own result without knowing its type:

```rust
use num_traits::{CheckedAdd, Zero};

/// The sum of the numbers, or `None` if a sum on the way is out of range.
#[total]
pub fn checked_sum<T: Zero + CheckedAdd + Copy>(items: &[T]) -> Option<T>
    ensures { (total : T) → result ≡ Some total → T-Integral.int total ≡ specs.sum T-Integral.int items.now }
{
    let mut acc = T::zero();
    for x in items {
        acc = acc.checked_add(x)?;
    }
    Some(acc)
}
```

`T-Integral.int` is the integer that a value of `T` stands for. The build proves that a sum that comes out is the sum
of those integers, for every `T` at once. That is the whole of [`example`](example), with a loop invariant of one line
and no other proof.

| Claim | Basis |
|:--|:--|
| Each method of each integer type gives exactly what its definition over the integers says, and panics only where its contract says | **Proved**, for every input |
| The free generic functions and the impls for `Wrapping<T>` give what their contracts say, for every type that keeps the traits' contracts | **Proved**, if the methods of their bounds end and don't panic |
| It gives the same results as a release build of the Rust crate, in 575,816 cases | **Tested** |
| A call takes from 0.6 to 2.6 times as long as in Rust | **Measured**, on one machine |

**Related work.** A search of GitHub on 2026-12-21 for `num-traits` or `num_traits` with Rattle, and for the traits'
names in Rattle sources, found no other port of this crate. Two things are near:

- Rattle's own library has most of these methods on each integer type, with contracts: `u32::checked_add`,
  `i64::rem_euclid`, `u8::from_str_radix` and so on. Most methods here call them, and are proved from their contracts.
  What this port adds is the layer of traits, with contracts that generic code can use, one vocabulary over the
  integers for all twelve types, and the methods that the library doesn't have (`Pow` with a `usize`, `checked_pow`,
  `signed_shr` on an unsigned type, the conversions of `ToPrimitive` and `NumCast`).
- [num-bigint-rattle](https://github.com/jiayaoqijia/num-bigint-rattle) has big numbers with methods named like these
  (`zero`, `is_zero`, `to_u64`, `checked_sub`, `pow`), but as methods of its own types and without the traits. Its
  types don't implement the traits here, and nothing here depends on it.

[RustSec](https://rustsec.org/) lists no advisory for `num-traits` (looked up on 2026-12-21).

## Features

- **Contracts on the traits**, over ghost members that each type fills in, so generic code can reason.
- **One definition for all twelve types**: a type is its sign, its width and the integer of each value.
- **Every panic is named**: only Euclidean division and `from_str_radix` can panic, and their contracts say when.
- **The edges are proved**: the least number of a signed type, shifts by the width or more, radix 36, a cast at the
  end of the range.
- **A release build of the Rust crate is the model**, and 575,816 cases compare the two.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/num-traits-rattle.git
cd num-traits-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/num_traits.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/num_traits.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take two minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "num_traits_rattle")
local_path_override(module_name = "num_traits_rattle", path = "../num-traits-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@num_traits_rattle//num_traits",
    ],
)
```

Call a method through its trait, as `CheckedAdd::checked_add(&a, &b)`. An integer has a method of the same name of its
own, and `a.checked_add(&b)` finds that one first.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A type is known to the
contracts by three things, which the ghost trait `Integral` holds: whether it is `signed`, how many `bits` it has, and
the integer `int x` that a value stands for. These are some of the definitions that the contracts rest on, from
[`num_traits/specs/Lib.antt`](num_traits/specs/Lib.antt):

```
least signed bits    = cond signed (-2 ^ (bits - 1)) 0
greatest signed bits = cond signed (2 ^ (bits - 1) - 1) (2 ^ bits - 1)

Fits signed bits n = least signed bits ≤ n × n ≤ greatest signed bits

wrap signed bits n  = …        -- the number of the range that is n modulo 2 ^ bits
clamp signed bits n = …        -- the number of the range that is nearest to n

Checked signed bits int result n =
    elim result [ Some it ↦ Fits signed bits n × (int it ≡ n) | None ↦ ¬ Fits signed bits n ]

euclid_quotient a b  = floor_div a |b| * signum b
euclid_remainder a b = a modulo |b|

pattern bits n = n modulo 2 ^ bits      -- a number's bits, as a natural number
```

And this is how a trait uses them:

```rust
pub trait CheckedAdd: Add<Self, Output = Self> + Integral {
    fn checked_add(&self, v: &Self) -> Option<Self>
        ensures {
            specs.Checked Self-Integral.signed Self-Integral.bits
              Self-Integral.int result (Self-Integral.int self.now +ℤ Self-Integral.int v.now)
        };
}
```

```mermaid
flowchart LR
    src["<b>num_traits/src</b><br/>traits with contracts,<br/>impls for twelve types"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>num_traits/specs</b><br/>what a result is,<br/>over the integers"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>num_traits/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

Here `a` and `b` are the integers that the numbers stand for, and "fits" means "is in the type's range".

| Traits | Promise |
|:--|:--|
| `Zero`, `One`, `ConstZero`, `ConstOne` | `zero()` stands for 0 and `one()` for 1. `is_zero` and `is_one` say exactly whether a value is that one, and `set_zero` and `set_one` leave it |
| `Bounded`, `LowerBounded`, `UpperBounded` | `min_value()` and `max_value()` stand for -2 ^ (bits - 1) or 0, and for 2 ^ (bits - 1) - 1 or 2 ^ bits - 1 |
| `CheckedAdd`, `CheckedSub`, `CheckedMul`, `CheckedNeg` | `Some` of the result exactly when it fits, and `None` otherwise |
| `CheckedDiv`, `CheckedRem` | `Some` of the quotient rounded toward zero, or of its remainder, exactly when `b` isn't 0 and the quotient fits. So the least number divided by -1 gives `None` for both |
| `CheckedShl`, `CheckedShr` | `Some` exactly when the shift is less than the width. Then it is `a * 2 ^ n` wrapped, or `a / 2 ^ n` rounded down |
| `WrappingAdd`, `WrappingSub`, `WrappingMul`, `WrappingNeg` | The result modulo 2 ^ bits, read as signed where the type is |
| `WrappingShl`, `WrappingShr` | The same shifts, by `n` modulo the width |
| `SaturatingAdd`, `SaturatingSub`, `SaturatingMul`, `Saturating` | The number of the range that is nearest to the result |
| `OverflowingAdd`, `OverflowingSub`, `OverflowingMul` | The wrapped result, and `true` exactly when the result doesn't fit |
| `Euclid` | `div_euclid` and `rem_euclid` give the `q` and `r` with `a = b * q + r` and `0 ≤ r < |b|`. They panic exactly when `b` is 0 or `q` doesn't fit |
| `CheckedEuclid` | `Some` of those exactly when `b` isn't 0 and `q` fits |
| `MulAdd`, `MulAddAssign` | `a * b + c` modulo 2 ^ bits |
| `Num` | `from_str_radix` gives `Ok` of a number exactly when the text is an optional sign (`+`, and `-` for a signed type) and one or more digits of that radix, and the number fits. A digit is `0` to `9` or a letter in either case. It panics exactly when the radix isn't from 2 to 36 |
| `Signed` | `abs` is `|a|` wrapped, so the least number gives itself. `abs_sub` is 0 if `a ≤ b`, and `a - b` wrapped otherwise. `signum` is -1, 0 or 1. `is_positive` and `is_negative` are `0 < a` and `a < 0` |
| `clamp`, `clamp_min`, `clamp_max` | The value that the comparisons of `PartialOrd` pick, as in the crate's code |
| `Pow` | `a ^ n` modulo 2 ^ bits, for an exponent that is a `u8`, `u16`, `u32` or `usize` |
| `pow`, `checked_pow` | `pow` gives `a ^ n` modulo 2 ^ bits, for every type that keeps the contract of `WrappingMul`. If `checked_pow` gives `Some`, it holds `a ^ n` |
| `ToPrimitive`, `FromPrimitive`, `NumCast`, `cast` | To an integer type: `Some` of the same integer exactly when it fits. `to_f32` and `to_f64` of an integer: `Some` of the nearest float, with ties to even |
| `AsPrimitive` | Between integers: `a` modulo 2 ^ bits of the target. To a float: the nearest one. From a float: rounded toward zero, the nearest end of the range if that doesn't fit, and 0 for a NaN. Between floats: the nearest one, and a NaN for a NaN |
| `PrimInt` | On the bits of `a`: how many ones and zeros, how many at each end, the bits rotated, the bytes or the bits in the other order, the shifts with and without the sign, and `a ^ n` wrapped |
| `ToBytes`, `FromBytes` | The bytes of the number's bits, the highest or the lowest first, and the number whose bits those bytes are |
| The impls for `Wrapping<T>` | Each method gives what `T`'s gives for the number inside, so every promise above that `T` keeps holds for `Wrapping<T>` too. These impls are generic, so they are proved if `T`'s methods end and don't panic |

All of these always end, and those of the twelve integer types panic only where this table says.
[`num_traits/specs/Lemmas.antt`](num_traits/specs/Lemmas.antt) has a law for callers: `euclid_is` proves that the two
definitions above are the Euclidean quotient and remainder.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the clauses in [`num_traits/src`](num_traits/src), and
  [`num_traits/specs/Lib.antt`](num_traits/specs/Lib.antt). The rows that give each type its sign and width are in
  [`integral.rt`](num_traits/src/integral.rt) and [`bounds.rt`](num_traits/src/bounds.rt). No code reads them, so a
  wrong row breaks a proof and can't change the code with it.
- **The contracts of Rattle's library.** Most methods here call the library's method of the same name, and are proved
  from its contract. Rattle proves the library's own code against those.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, and the model of the
  processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

Three things are tested and not proved:

- **The kind of error of `from_str_radix`.** The contract says when the result is an error, and not which one.
- **When `checked_pow` gives `None`.** In general that can't be said by the range alone: for a type of your own with
  an odd width, squaring on the way can leave the range though the power fits. For the twelve types here the tests
  compare it with the Rust crate.
- **That the generic code doesn't panic.** Rattle doesn't let a trait's method promise that it never panics, only an
  impl's. So `pow`, `checked_pow`, `abs`, `abs_sub`, `signum`, `cast`, `NumCast::from`, `clamp`, `clamp_min`,
  `clamp_max`, the default bodies and the impls for `Wrapping<T>` are proved to end without a panic if the methods of
  their bounds do. Those bounds include `+` and `*`, which panic on overflow in Rattle, though this code never calls
  them. The methods of the twelve integer types that aren't generic themselves, as in `Pow::pow(a, n)` or
  `Signed::abs(&a)`, are proved without that condition.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,540 | 632 | 1,033 |

Most goals need no answer: the method calls the library's, and the default tactic sees that the two contracts say the
same. The proofs that had to be written are about powers (that squaring and multiplying gives `a ^ n`, also modulo
2 ^ bits, and that an exponent of 2 ^ 32 or more can be split), about `usize` (whose width is a fact about the target)
and about the bits of the unsigned types. Two scripts in [`tools`](tools) write the proofs that are the same for each
type.

## Design

**A ghost trait under every integer trait.** `Integral` has no code that does anything. It holds a type's sign, its
width and the integer of each value, with laws that tie `Zero`, `One` and `Bounded` to them. Every integer trait has it
above, and states its contract on those integers. The Rust crate has no such trait. Without it, each trait would need
ghost members of its own, and a function with two bounds couldn't prove that they speak of the same integers.

```mermaid
flowchart TB
    rows["<b>rows</b><br/>u8 false 8 · i8 true 8 · …<br/>the contract's side only"] --> integral
    integral["<b>Integral</b> (ghost)<br/>signed · bits · int<br/>laws: exact, zero_is, one_is, min_is, max_is"]
    integral --> ops["<b>Checked… Wrapping… Saturating…<br/>Overflowing… Euclid MulAdd</b><br/>contracts over int"]
    integral --> prim["<b>PrimInt Pow Signed Num</b><br/>contracts over int and its bits"]
    ops --> generic["<b>your generic function</b><br/>T: Zero + CheckedAdd<br/>proves facts about T-Integral.int"]
    prim --> generic
    core["<b>Rattle's library</b><br/>u32::checked_add, …<br/>with contracts"] -. "impls call it" .-> ops
    core -. "impls call it" .-> prim
    classDef ghost fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class integral,rows ghost
    class generic done
```

**The contract's side apart from the code's.** A macro writes the impls for the twelve types. Its rows for the code
name only the type, and call the type's own methods. What a type is in a contract (its sign, its width, its bounds)
comes from the rows of `Integral` and `Bounded` alone, which no code reads. A wrong row there leaves the code as it was
and breaks its proof.

**Conversions go through ghost members too.** `ToPrimitive` has `whole`, the integer of a value if it is one, and each
method's contract is the cast of that. `NumCast::from` takes any `T: ToPrimitive`, so its contract speaks of `T`'s
`whole`. A generic function can prove that `cast` keeps the integer.

**A `usize` exponent.** Rattle's library takes a `u32` exponent. `Pow<usize>` splits a larger one into `high * 2 ^ 32
+ low` and computes `((a ^ 65536) ^ 65536) ^ high * a ^ low`, wrapping throughout, and is proved to give `a ^ n` modulo
2 ^ bits.

## API

The names and signatures are those of `num-traits` 0.2.19. All are implemented for `u8`, `u16`, `u32`, `u64`, `u128`,
`usize`, `i8`, `i16`, `i32`, `i64`, `i128` and `isize`, with `Signed` for the signed and `Unsigned` for the unsigned
ones. `Wrapping<T>` has the impls that the crate gives it: `Zero`, `One`, `Bounded`, `Num`, `Signed`, `Unsigned`, the
six `Wrapping…` traits, `ToPrimitive`, `FromPrimitive` and `NumCast`.

| Part | Available |
|:--|:--|
| Identities and bounds | `Zero`, `One`, `ConstZero`, `ConstOne`, `zero`, `one`, `Bounded`, `bounds::LowerBounded`, `bounds::UpperBounded` |
| Checked | `CheckedAdd`, `CheckedSub`, `CheckedMul`, `CheckedDiv`, `CheckedRem`, `CheckedNeg`, `CheckedShl`, `CheckedShr` |
| Wrapping | `WrappingAdd`, `WrappingSub`, `WrappingMul`, `WrappingNeg`, `WrappingShl`, `WrappingShr` |
| Saturating | `SaturatingAdd`, `SaturatingSub`, `SaturatingMul`, `Saturating` |
| Overflowing | `ops::overflowing::{OverflowingAdd, OverflowingSub, OverflowingMul}` |
| Euclidean | `Euclid`, `CheckedEuclid`, with `div_rem_euclid` and `checked_div_rem_euclid` |
| Fused | `MulAdd`, `MulAddAssign` |
| Numbers | `Num` with `from_str_radix`, `NumOps`, `NumRef`, `RefNum`, `NumAssignOps`, `NumAssign`, `NumAssignRef` |
| Signs | `Signed`, `Unsigned`, `abs`, `abs_sub`, `signum` |
| Order | `clamp`, `clamp_min`, `clamp_max` |
| Powers | `Pow` with a `u8`, `u16`, `u32` or `usize`, `pow`, `checked_pow` |
| Conversions | `ToPrimitive`, `FromPrimitive`, `NumCast`, `cast`, `AsPrimitive` between the twelve types, and to and from `f32` and `f64` |
| Bits | `PrimInt` with `count_ones`, `count_zeros`, `leading_ones`, `leading_zeros`, `trailing_ones`, `trailing_zeros`, `rotate_left`, `rotate_right`, `signed_shl`, `signed_shr`, `unsigned_shl`, `unsigned_shr`, `swap_bytes`, `reverse_bits`, `from_be`, `from_le`, `to_be`, `to_le`, `pow` |
| Bytes | `ToBytes`, `FromBytes`, in big-endian, little-endian and native order |
| Added | `Integral`, the ghost trait |

### Differences from the Rust crate

Where a debug build and a release build of the crate differ, this port does what the release build does, since
Rattle's own `+` and `*` panic on overflow and so can't stand for either:

- `Signed::abs` of the least number gives the least number, and `abs_sub` wraps.
- `MulAdd`, `Pow`, `PrimInt::pow` and the free `pow` wrap around.
- `signed_shl`, `signed_shr`, `unsigned_shl` and `unsigned_shr` take the shift modulo the width.
- `clamp`, `clamp_min` and `clamp_max` don't check their bounds.

The traits differ in these ways, and a program that only calls them doesn't see most of it:

- Every integer trait has `Integral` above it, so a type of your own has to implement that first, with its laws.
- `Wrapping<T>` has `Integral` too, with the sign, the width and the integer of the number inside.
- `Zero::set_zero`, `One::set_one` and `One::is_one` have no default body, and neither have the methods of `PrimInt`
  that have one in the crate (`leading_ones`, `trailing_ones`, the four shifts, `reverse_bits`).
- `PrimInt` doesn't ask for `Shl<usize>` and `Shr<usize>`, and `ToBytes` doesn't ask for the crate's `NumBytes`.
- The free `pow` asks for `Copy + One + WrappingMul` where the crate asks for `Clone + One + Mul`, since Rattle's `*`
  panics where the crate's wraps. For a type without `WrappingMul` there is no `pow`.
- `checked_pow`, `abs`, `abs_sub`, `signum`, `cast` and `NumCast::from` ask for `Copy` too, and `clamp`, `clamp_min`
  and `clamp_max` for `Drop`: Rattle wants to know that a value can go out of scope.
- A `usize` has 64 bits, and the byte order is that of x86-64.

No difference was found between the crate's code and its documentation in the parts that are ported. The
documentation of `clamp` says that it panics in debug builds if `min > max`, and the code agrees: a release build
doesn't look, and gives `min` or `max` as its comparisons fall. So does this port.

### What is missing

- **`Float`, `FloatCore`, `FloatConst` and `Real`**, and every impl for `f32` and `f64` but `AsPrimitive`: `Zero`,
  `One`, `Bounded`, `Num`, `Signed`, `Euclid`, `MulAdd`, `Pow`, `ToPrimitive`, `FromPrimitive`, `NumCast`, `ToBytes`.
  Rattle's model of floats can say exactly what `as` gives, and that is all that is used here. The methods that go to
  libm (`sin`, `exp`, `powf`, `ln` and the like) have no exact definition to prove against. Classification, `min`,
  `max`, `abs`, `signum`, `integer_decode` and rounding may be provable, but weren't tried: the integer traits came
  first, and this part wasn't begun.
- **`from_f32` and `from_f64`** of `FromPrimitive`, and so the crate's rule for a float that is being cast to an
  integer with a check. `ToPrimitive` isn't implemented for floats, so `NumCast::from(1.5f64)` doesn't compile.
- **`Inv`**, which the crate has for floats only.
- **`ConstZero` and `ConstOne` for `Wrapping<T>`.** Rattle refuses a constant that is built from a generic
  parameter's constant.
- **`Bounded` for tuples.** The crate has no impls for `Saturating<T>`, and neither has this port.
- **`Pow` for references** (`&u8` with `&u32` and so on), and for `i8` to `i32` exponents that the crate has for
  floats.
- **Laws for callers** beyond `euclid_is`, such as that `wrapping_add` is associative.
- The crate's `real`, `float` and `libm` features, and a `no_std` build.

## Use it with an AI model

[`skills/num-traits-rattle`](skills/num-traits-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each trait
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/num-traits-rattle
/plugin install num-traits-rattle@num-traits-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/num-traits-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a generic average of a slice for any `T: PrimInt`, and prove that it never overflows.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`num_traits/src`](num_traits/src) | The traits with their contracts, and the impls |
| [`num_traits/specs`](num_traits/specs) | The definitions over the integers, and a law for callers |
| [`num_traits/proofs`](num_traits/proofs) | The proofs |
| [`tools`](tools) | The scripts that write the proofs that are the same for each type |
| [`example`](example) | A generic function with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 575,816 cases, and compares each with what a release build of the Rust crate 0.2.19 gave,
panics included. For each of the twelve types, every method is called with all pairs of the edge values (0, 1, -1, the
least and the greatest number, and their neighbours) and with random values. Shifts and rotations run through every
amount up to twice the width and beyond, `from_str_radix` through every radix from 0 to 37 with signs, empty texts,
letters in both cases and numbers at both ends of the range, and each conversion through the ends of both types. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Fifty planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `zero()` gives 1
- `is_zero` says yes for 1
- `set_one` sets 0
- `min_value` is one above the minimum
- the row of `u32` has the wrong maximum, on the contract's side
- `checked_add` wraps around
- `checked_neg` wraps at the minimum
- `checked_shl` takes a shift by the width
- `wrapping_shr` shifts up
- `wrapping_neg` gives the number back
- `saturating_sub` wraps around
- `overflowing_mul` adds
- `div_euclid` rounds toward zero
- `rem_euclid` has the sign of the dividend
- `checked_div_euclid` rounds toward zero
- `mul_add` adds first
- `from_str_radix` reads radix 36 as 35
- `abs` stops at the maximum for the minimum
- `abs_sub` subtracts the other way
- `signum` of 0 is -1
- `is_negative` says yes for 0
- `clamp` gives the maximum below the minimum
- an exponent of 2^32 or more is cut wrongly
- `pow` with a `u32` squares
- a cast out of range gives the maximum
- `as_` flips the bits
- the default `to_i128` gives `None`
- `to_f64` of an integer goes through `f32`
- `count_zeros` counts the ones
- `leading_zeros` counts from the bottom
- `rotate_left` turns right
- `to_be` keeps the order
- the row of `i8` shifts with the sign in `unsigned_shr`
- the row of `u64` shifts without the sign in `signed_shr`
- `PrimInt::pow` stops at the ends
- `to_be_bytes` has the lowest byte first
- `from_le_bytes` reads the highest byte first
- the example adds what is gathered to itself
- the Euclidean law claims a remainder below |b| - 1
- `Wrapping<T>`: `is_zero` says the opposite
- `Wrapping<T>`: `min_value` is the greatest number
- `Wrapping<T>`: `wrapping_sub` subtracts the other way
- `Wrapping<T>`: `wrapping_shl` doesn't shift
- `Wrapping<T>`: `abs_sub` subtracts the other way
- `Wrapping<T>`: `is_negative` asks `is_positive`
- `Wrapping<T>`: the contract's `whole` is always none
- `pow` gives the squared base back
- `checked_pow` gives the squared base back
- `from_u8` and its siblings give `None` for the greatest number
- `NumCast::from` always gives `None`

For each of these the log shows an open goal of a contract, or a proof that fails at a value. Four more were refused
for another reason, so they don't count: a wrong width in a row of `Integral` (the log names two types that differ), a
wrong step in the loop of `pow` and one in that of `checked_pow` (the proofs name the steps of the code, and no longer
fit), and a row that sends `from_u64` through the wrong method (which doesn't compile). The last three were planted
again in another form, and those are in the list.

One bug was planted that the contracts allow: `checked_pow` gives `None` for every exponent above 64. The build
accepts it, as the top of this page says it would, and the test against the Rust crate fails in 387 cases.

</details>

## Benchmarks

One call through the trait, and the lower the better. `Rust` is `num-traits` 0.2.19, compiled by rustc 1.97 with LTO.
Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Call | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `CheckedAdd::checked_add`, `u64` | 2.02 ns | 1.37 ns | 1.70 ns |
| `CheckedMul::checked_mul`, `u64` | 2.46 ns | 1.85 ns | 1.38 ns |
| `WrappingMul::wrapping_mul`, `u64` | 2.15 ns | 0.82 ns | 0.82 ns |
| `SaturatingSub::saturating_sub`, `i32` | 2.86 ns | 1.47 ns | 1.37 ns |
| `Euclid::div_euclid`, `i64` | 11.84 ns | 11.73 ns | 12.31 ns |
| `Euclid::rem_euclid`, `i64` | 11.85 ns | 11.69 ns | 11.82 ns |
| `Signed::abs`, `i32` | 2.51 ns | 1.25 ns | 1.32 ns |
| `ToPrimitive::to_u8`, `i64` | 2.98 ns | 1.34 ns | 1.47 ns |
| `PrimInt::count_ones`, `u64` | **1.45 ns** | 2.25 ns | 2.25 ns |
| `PrimInt::swap_bytes`, `u32` | 1.81 ns | 1.00 ns | 1.07 ns |
| `PrimInt::unsigned_shr`, `i16` | 1.64 ns | 1.37 ns | 1.35 ns |
| `Pow::pow`, `u64` to a `u32` below 64 | **6.85 ns** | 12.07 ns | 10.56 ns |
| `Pow::pow`, `u64` to a `usize` below 64 | 7.00 ns | 6.76 ns | 6.75 ns |
| `checked_pow`, a `u64` below 256 to a `usize` below 16 | 15.48 ns | 6.54 ns | 7.07 ns |
| `Num::from_str_radix`, `u64`, radix 10 | 46.29 ns | 44.75 ns | 44.15 ns |

These are the best of 27 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
Each time includes the loop around the call, reading two numbers and adding up the results, which is most of the time
for a call of one or two instructions. This port takes from 0.6 to 2.6 times as long as Rust. Where it is slower, the
compilers differ in what they make of the loop or of the generic function, and nothing was tuned. `bazel run //bench`
and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Why would I want traits for numbers?

To write a function once for every integer type, and here also to prove it once. The contract of `checked_sum` above
holds for `u8` and for `i128`, and for a type of your own that implements the traits with their laws.

### Does it work for `f32` and `f64`?

Only `AsPrimitive`, and `to_f32` and `to_f64` of an integer. The rest [is missing](#what-is-missing).

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `num-traits` there.

### Why does `abs` of the least number not panic?

The Rust crate panics there in a debug build and gives the least number in a release build. A contract needs one
answer, and this port takes the release build's, which the tests compare with.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //num_traits:num_traits.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/num-traits-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

num-traits-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`num-traits`](https://github.com/rust-num/num-traits), copyright (c) 2014 The Rust Project
Developers, which is under the MIT or Apache-2.0 license, as you choose. Its authors have no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
