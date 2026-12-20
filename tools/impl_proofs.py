#!/usr/bin/env python3
# Copyright 2026 The num-traits-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
"""Writes num_traits/proofs/Impls.antt: the laws that each integer type's impls owe their traits.

Each law has the same statement for each type, with the type's width put in, and each holds by computing. Run it from
the repository's root: python3 tools/impl_proofs.py
"""

UNSIGNED = ["u8", "u16", "u32", "u64", "u128", "usize"]
SIGNED = ["i8", "i16", "i32", "i64", "i128", "isize"]

HEAD = """-- Copyright 2026 The num-traits-rattle Authors
-- SPDX-License-Identifier: GPL-3.0-only

-- The laws that each impl owes its trait. `tools/impl_proofs.py` writes this file: a law has the same statement
-- for each type, with the type's width put in, and holds by computing.
from RattleGenerated.Prelude use ThisTarget
mod impl_proofs {𝓁} ⦃this_target : ThisTarget⦄ where

from Prim.Native.Nat use ℕ
from Rattle.num_traits.specs use greatest, least
from Rattle.num_traits.specs.Bounds use
    max_i8, max_i16, max_i32, max_i64, max_i128, max_u8, max_u16, max_u32, max_u64, max_u128, min_i8, min_i16,
    min_i32, min_i64, min_i128
from RattleIntegers.Integer use pos, ℤ
from RattleIntegers.Proofs.Integer use integers
from std.Bool use false, true
from std.Path use ap, refl, ◌≡◌
"""


def law(name, statement, proof, binders=""):
    return f"pub {name} : {statement}\n{name}{binders} = {proof}\n\n"


def laws(t):
    unsigned = t[0] == "u"
    bits = 64 if "size" in t else int(t[1:])
    kind = "ℕ" if unsigned else "ℤ"
    zero, one = ("0", "1") if unsigned else ("pos 0", "pos 1")
    same = lambda n: f"◌≡◌ {{A = {kind}}} {n} {n}" if unsigned else f"{n} ≡ {n}"
    out = f"\n-- ---- `{t}`\n\n"
    out += law(f"identities-impl-Zero-for-{t}-zero_is_zero", same(zero), "refl")
    out += law(f"identities-impl-ConstZero-for-{t}-const_is_zero", same(zero), "refl")
    out += law(f"identities-impl-ConstOne-for-{t}-const_is_one", same(one), "refl")
    integral = f"integral-impl-Integral-for-{t}-"
    if unsigned:
        out += law(integral + "exact", "(x y : ℕ) → pos x ≡ pos y → x ≡ y", "grind integers", " x y same")
        out += law(integral + "only_zero_is_zero", "(x : ℕ) → x ≡ 0 → pos x ≡ pos 0", "ap pos is_zero", " x is_zero")
        out += law(integral + "zero_is", "pos 0 ≡ pos 0", "refl")
        out += law(integral + "one_is", "pos 1 ≡ pos 1", "refl")
        out += law(integral + "min_is", f"pos 0 ≡ least false {bits}", "refl")
        out += law(integral + "max_is", f"pos max_u{bits} ≡ greatest false {bits}", "refl")
    else:
        out += law(integral + "exact", "(x y : ℤ) → x ≡ y → x ≡ y", "same", " x y same")
        out += law(integral + "only_zero_is_zero", "(x : ℤ) → x ≡ pos 0 → x ≡ pos 0", "is_zero", " x is_zero")
        out += law(integral + "zero_is", "pos 0 ≡ pos 0", "refl")
        out += law(integral + "one_is", "pos 1 ≡ pos 1", "refl")
        out += law(integral + "min_is", f"min_i{bits} ≡ least true {bits}", "refl")
        out += law(integral + "max_is", f"max_i{bits} ≡ greatest true {bits}", "refl")
    return out


# The impls for `Wrapping<T>` are generic, so each law is proved once, from the law of the number inside.
WRAPPING = """
-- ---- Wrapping<T>

use Rattle.core.crate.declarations {𝓁} as core
use Rattle.core.types {𝓁} as core_types
use Rattle.num_traits.crate.declarations {𝓁} as declared

mod _ (T : Type 0) (T-Add : core.ops-add-Add-Members T T T) (T-Zero : declared.identities-Zero-Members T T-Add)
    (Wrapping-Add : core.ops-add-Add-Members (core_types.num-wrappers-Wrapping T) (core_types.num-wrappers-Wrapping T)
      (core_types.num-wrappers-Wrapping T)) where
  pub wrappers-impl-Zero-for-Wrapping-T-zero_is_zero : T-Zero.IsZero T-Zero.zero
  wrappers-impl-Zero-for-Wrapping-T-zero_is_zero = T-Zero.zero_is_zero

mod _ (T : Type 0) (T-Add : core.ops-add-Add-Members T T T) (T-Zero : declared.identities-Zero-Members T T-Add)
    (T-Mul : core.ops-mul-Mul-Members T T T) (T-One : declared.identities-One-Members T T-Mul)
    (T-Bounded : declared.bounds-Bounded-Members T)
    (T-Integral : declared.integral-Integral-Members T T-Add T-Zero T-Mul T-One T-Bounded)
    (Wrapping-Add : core.ops-add-Add-Members (core_types.num-wrappers-Wrapping T) (core_types.num-wrappers-Wrapping T)
      (core_types.num-wrappers-Wrapping T))
    (Wrapping-Mul : core.ops-mul-Mul-Members (core_types.num-wrappers-Wrapping T) (core_types.num-wrappers-Wrapping T)
      (core_types.num-wrappers-Wrapping T)) where
  pub wrappers-impl-Integral-for-Wrapping-T-exact : (x y : core_types.num-wrappers-Wrapping T)
      → T-Integral.int x.field-0 ≡ T-Integral.int y.field-0 → x ≡ y
  wrappers-impl-Integral-for-Wrapping-T-exact x y same =
      ap (λ (inside : T). record { field-0 = inside }) (T-Integral.exact x.field-0 y.field-0 same)

  pub wrappers-impl-Integral-for-Wrapping-T-zero_is : T-Integral.int T-Zero.zero ≡ pos 0
  wrappers-impl-Integral-for-Wrapping-T-zero_is = T-Integral.zero_is

  pub wrappers-impl-Integral-for-Wrapping-T-only_zero_is_zero : (x : core_types.num-wrappers-Wrapping T)
      → T-Zero.IsZero x.field-0 → T-Integral.int x.field-0 ≡ pos 0
  wrappers-impl-Integral-for-Wrapping-T-only_zero_is_zero x = T-Integral.only_zero_is_zero x.field-0

  pub wrappers-impl-Integral-for-Wrapping-T-one_is : T-Integral.int T-One.one ≡ pos 1
  wrappers-impl-Integral-for-Wrapping-T-one_is = T-Integral.one_is

  pub wrappers-impl-Integral-for-Wrapping-T-min_is :
      T-Integral.int T-Bounded.min_value ≡ least T-Integral.signed T-Integral.bits
  wrappers-impl-Integral-for-Wrapping-T-min_is = T-Integral.min_is

  pub wrappers-impl-Integral-for-Wrapping-T-max_is :
      T-Integral.int T-Bounded.max_value ≡ greatest T-Integral.signed T-Integral.bits
  wrappers-impl-Integral-for-Wrapping-T-max_is = T-Integral.max_is
"""


def main():
    text = HEAD + "".join(laws(t) for t in UNSIGNED + SIGNED).rstrip() + "\n" + WRAPPING
    with open("num_traits/proofs/Impls.antt", "w") as out:
        out.write(text.rstrip() + "\n")


if __name__ == "__main__":
    main()
