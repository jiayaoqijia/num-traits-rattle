---
name: num-traits-rattle
description: "Use num-traits-rattle, the numeric traits of Rust's num-traits for Rattle with proved contracts. Use when Rattle code (.rt files) is generic over number types (Zero, One, Bounded, CheckedAdd, WrappingMul, SaturatingSub, Euclid, Num, Signed, Pow, ToPrimitive, NumCast, AsPrimitive, PrimInt, ToBytes), when porting Rust code that uses the `num-traits` crate, or when a proof needs what such a method gives as an integer."
license: GPL-3.0-only
---

# num-traits-rattle

The traits of the Rust crate `num-traits` for the twelve primitive integer types and `Wrapping<T>`, with contracts
over the integers.
The contracts are on the traits and proved for each type, so a generic function of yours can prove things about its
own result.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `num-traits-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/num-traits-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "num_traits_rattle")
   local_path_override(module_name = "num_traits_rattle", path = "../num-traits-rattle")
   ```

3. Add `"@num_traits_rattle//num_traits"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a generic function, its contract and its proof. Copy from it, since
every build of the library checks it.

## Call it

```rattle
use num_traits::{CheckedAdd, Euclid, Num, NumCast, Pow, PrimInt, Signed, ToPrimitive, WrappingMul, Zero};

let sum = CheckedAdd::checked_add(&250u8, &10);       // None
let product = WrappingMul::wrapping_mul(&i32::MIN, &-1);   // i32::MIN
let quotient = Euclid::div_euclid(&-7i32, &2);        // -4, and rem_euclid gives 1
let size = Signed::abs(&i8::MIN);                     // i8::MIN, as the crate gives in a release build
let power = Pow::pow(3u8, 6usize);                    // 217, which is 729 modulo 256
let number = <u32 as Num>::from_str_radix("zz", 36);  // Ok(1295)
let small = 300i32.to_u8();                           // None
let other: Option<u16> = NumCast::from(-1i8);         // None
let ones = PrimInt::count_ones(0xf0u8);               // 4
```

- **Call a method through its trait**, as `CheckedAdd::checked_add(&a, &b)`. An integer has a method of the same name
  of its own, which takes its numbers by value, and `a.checked_add(&b)` finds that one first.
- **A release build of the Rust crate is the model.** `Signed::abs`, `abs_sub`, `MulAdd`, `Pow`, `PrimInt::pow` and
  the free `pow` wrap around, and `signed_shl` and its three siblings take the shift modulo the width. A debug build
  of the crate panics there.
- **Only four methods can panic**: `div_euclid`, `rem_euclid` and `div_rem_euclid` for a divisor of 0 or for the
  minimum divided by -1, and `from_str_radix` for a radix that isn't from 2 to 36.
- **The free generic functions** (`pow`, `checked_pow`, `abs`, `abs_sub`, `signum`, `cast`, `clamp`, `clamp_min`,
  `clamp_max`), `NumCast::from` and the impls for `Wrapping<T>` are proved not to panic if the methods of their bounds
  don't. In code that has to prove that it never panics, call a trait's method on a primitive integer instead:
  `Pow::pow`, `Signed::abs`, `n.to_u8()`.
- **Bounds differ from the crate's** in a few places: `pow` asks for `WrappingMul` and `Copy`, `checked_pow`, `abs`,
  `abs_sub`, `signum`, `cast` and `NumCast::from` ask for `Copy`, and `clamp` and its siblings for `Drop`.
- **`OverflowingAdd` and its siblings** are in `num_traits::ops::overflowing`, and `LowerBounded` and `UpperBounded`
  in `num_traits::bounds`, as in the crate.
- **There is nothing for `f32` and `f64`** but `AsPrimitive` to and from them, and `to_f32` and `to_f64` of an integer.
  `Float`, `FloatCore`, `FloatConst`, `Real` and `Inv` are missing.
- **`Wrapping<T>` has the crate's impls** but `ConstZero` and `ConstOne`. Its `int` is that of the number inside:
  `T-Integral.int w.field-0` in a clause.

## Prove with it

Every integer trait has `Integral` above it, which has no code. In a clause, write `T-Integral.NAME`, and in a proof
`generics.T-Integral.NAME`:

| Member | Meaning |
|:--|:--|
| `signed`, `bits` | Whether the type is signed, and how many bits it has |
| `int x` | The integer that `x` stands for |
| `exact x y same` | A law: `x ≡ y`, from `int x ≡ int y` |
| `zero_is`, `one_is`, `min_is`, `max_is` | Laws: the `int` of the type's zero, one, least and greatest value |
| `only_zero_is_zero` | A law: a value whose `int` is 0 is the zero |
| `x.in_range()` | A method that does nothing, and ensures `specs.Fits signed bits (int x)` |

`Rattle.num_traits.specs` has the words of the contracts:

| Word | Meaning |
|:--|:--|
| `Fits signed bits n` | `n` is in the range |
| `Checked signed bits int result n` | `result` is `Some` of the value that stands for `n` if `n` fits, and `None` if not |
| `wrap signed bits n` | The number of the range that is `n` modulo 2 ^ bits |
| `clamp signed bits n` | The number of the range that is nearest to `n` |
| `Overflowing signed bits int value flag n` | `value` stands for `wrap .. n`, and `flag` is `true` exactly if `n` doesn't fit |
| `euclid_quotient a b`, `euclid_remainder a b` | Euclidean division. `Lemmas.euclid_is` proves `a = b * q + r` and `0 ≤ r < |b|` |
| `CanDivide signed bits a b` | `b` isn't 0, and the quotient fits |
| `pattern bits n` | A number's bits: `n` modulo 2 ^ bits, as a natural number |
| `power a n` | `a` to the `n` |
| `cast_signed bits whole`, `cast_unsigned bits whole` | What a conversion gives for the integer `whole`, or for none |
| `FromStrRadix signed bits int text radix result` | `result` is `Ok value` exactly if the text spells `int value` in that radix and it fits |

After a call, the fact is the trait's clause with your values in it. Its name is that of the step, as in
`known.checked_add.ensures.value`, and `bazel run //PACKAGE:NAME.dev` prints the names beside each open goal:

| After | The fact says |
|:--|:--|
| `let sum = a.checked_add(&b)` on a `T: CheckedAdd` | `Checked signed bits int result (int a +ℤ int b)`, with `T`'s members |
| `let product = a.wrapping_mul(&b)` | `int result ≡ wrap signed bits (int a *ℤ int b)` |
| `let q = Euclid::div_euclid(&a, &b)` on an `i32` | `DivEuclid true 32 of_signed a b result`, so `result ≡ euclid_quotient a b` |
| `let small = n.to_u8()` | `result ≡ cast_unsigned 8 (whole n)`, where `whole n` is `Some n` for an integer |

For a generic `T`, the default tactic unfolds `Checked` and uses the laws, so many goals need no answer. The example's
`checked_sum` has one invariant and no answer at all. Where a goal stays open:

- `checked_value` and `round` in [`num_traits/proofs/Squaring.antt`](../../num_traits/proofs/Squaring.antt) show how
  to take the integer out of a `Some`, and how the loop of `checked_pow` is proved.
- An integer is an `ℤ` in a clause. `omega` reads only natural numbers, so use `grind integers`, with `integers` from
  `RattleIntegers.Proofs.Integer`.
- A fact about `usize` is at `2 ^ usize_bits`. `same_exponent` in
  [`num_traits/proofs/Lib.antt`](../../num_traits/proofs/Lib.antt) turns that into 64.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
