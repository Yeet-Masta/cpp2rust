# Inline Assembly

The unsafe model translates the inline assembly of GNU C for x86-64 to the
[`asm!`](https://doc.rust-lang.org/reference/inline-assembly.html) macro, with
the option `att_syntax`, so the instructions stay as they are:

```c
uint64_t mulhi(uint64_t a, uint64_t b, uint64_t *lo) {
  uint64_t hi;
  __asm__("mulq %3" : "=a"(*lo), "=d"(hi) : "%0"(a), "r"(b) : "cc");
  return hi;
}
```

```rust
let __place0 = &raw mut *(lo);
let __place1 = &raw mut *(&mut hi);
let __out0_value = (a) as u64;
let __out0: u64;
let __out1: u64;
let __in3_value = (b) as u64;
::core::arch::asm!("mulq {__in3:r}", __in3 = in(reg) __in3_value,
    inlateout("rax") __out0_value => __out0, lateout("rdx") __out1,
    options(att_syntax));
*__place0 = __out0 as u64;
*__place1 = __out1 as u64;
```

`cpp2rust/converter/inline_asm.cpp` maps the operands:

| Constraint                                              | Operand of `asm!`                          |
| ------------------------------------------------------- | ------------------------------------------ |
| `r`, `q`, `Q`, `g`                                      | `reg`, or `reg_abcd` for `Q`               |
| `a`, `b`, `c`, `d`, `S`, `D`                            | the register                               |
| `register long x __asm__("r10")`                        | the register                               |
| `x`, `v`                                                | `xmm_reg`, for `float` and `double`        |
| `m`, `o`                                                | `in(reg)`, with the address                |
| `i`, `n`, `I` to `O`, if it is one                      | none, the value is in the text             |
| `=@cc` and a condition                                  | `out(reg)`, which `set` stores the flag in |
| a number, or an input in the same register as an output | `inout`                                    |

- General registers are passed as integers of 32 or 64 bits, and the modifiers
  of the template select a part of the register, by default the one with the
  size of the operand.
- Rust doesn't let programs name `rbx`. An operand in it is passed in another
  register, which is exchanged with `rbx` before the instructions and after
  them, and all the operands get explicit registers, so that none is in `rbx`.
- An output is `lateout`, unless it has the constraint `&`.

Assembly outside functions becomes `global_asm!`. For a function that is
declared, but only defined by the assembly, there is a function in Rust with its
name, which calls it as an `extern "C"` function.

An `asm` statement without instructions, which only stops the compiler from
moving accesses to memory, is a fence in both models. The refcount model doesn't
translate the others, as the objects have no addresses that instructions could
use. Neither model translates `asm goto`, the registers of the x87, vectors of
more than 8 bytes, unique labels (`%=`), or the assembly of other architectures:
these are errors.
