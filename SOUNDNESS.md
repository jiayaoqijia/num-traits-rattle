# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each method of each integer type gives exactly what its definition gives.** The definitions are over the integers
and the natural numbers, in [`num_traits/specs/Lib.antt`](num_traits/specs/Lib.antt), and know nothing of the code. A
type is known there by three things: whether it is signed, how many bits it has, and the integer `int x` that each
value stands for. The contracts are on the traits, in [`num_traits/src`](num_traits/src), so they hold for every type
that implements them, and generic code can use them.

- A checked method gives `Some` of the result exactly when the result is in the type's range.
- A wrapping method gives the result modulo 2 ^ bits, read as signed where the type is.
- A saturating method gives the number of the range that is nearest to the result.
- An overflowing method gives the wrapped result, and `true` exactly when the result was out of range.
- `div_euclid` and `rem_euclid` give the `q` and `r` with `a = b * q + r` and `0 ≤ r < |b|`, which
  [`num_traits/specs/Lemmas.antt`](num_traits/specs/Lemmas.antt) proves of the definition.
- `from_str_radix` gives `Ok` of a number exactly for a text of the grammar that spells a number of the range.
- A conversion gives `Some` exactly when the number is in the target's range, and `as_` wraps around. To a float it
  gives the nearest one, with ties to even. From a float, `as_` rounds toward zero and stops at the ends of the range.
- The methods of `PrimInt` are stated on the bits: the natural number below 2 ^ bits that the integer is modulo
  2 ^ bits.

**`Wrapping<T>` gives what `T` gives.** Each of its methods hands on to the number inside, and its contract is that
number's. Its impls are generic, and are proved once for every `T`.

**The laws of each impl hold.** `Integral` has laws that tie a type's zero, one, least and greatest value to its
`int`, and [`num_traits/proofs/Impls.antt`](num_traits/proofs/Impls.antt) proves them for each type.

**A method of an integer type panics only where its contract says**, and always ends. Only `div_euclid`,
`rem_euclid`, `div_rem_euclid` and `from_str_radix` can panic.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is no `unsafe` here. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds
  an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Which error does `from_str_radix` give? | The contract says when it gives an error. The tests compare the error's kind with the Rust crate's |
| When does `checked_pow` give `None`? | It is proved that a `Some` holds the power. That `None` comes only when the power doesn't fit is tested |
| Can a generic function here panic? | `pow`, `checked_pow`, `abs`, `abs_sub`, `signum`, `cast`, `clamp`, `clamp_min`, `clamp_max`, the default bodies and the impls for `Wrapping<T>` are proved to end and not to panic if the methods of their bounds end and don't panic. That is Rattle's rule for generic code. Those bounds include `+` and `*`, which panic on overflow for a primitive integer, though these functions never call them |
| Does it behave as the Rust crate does? | 575,816 cases give the same results as a release build of the crate. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time depend on the data? | For some methods, yes. Nothing is proved about time |
| What about `f32` and `f64`? | Only `as_` to and from them, and `to_f32` and `to_f64` of an integer. The [README](README.md#what-is-missing) lists what is missing |

## What the proofs rest on

- **The definitions**, about 300 lines in `num_traits/specs`. Some name definitions of Rattle's library, such as how
  many ones a number has and the grammar of a number's text.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **The contracts of Rattle's library.** Most methods here call the library's method of the same name, and are proved
  from its contract. Rattle proves the library's code against those.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them. A `usize` has 64 bits.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
