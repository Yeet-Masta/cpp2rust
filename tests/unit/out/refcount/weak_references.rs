extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn real_target_1(mut x: i32) -> i32 {
    return x + 100;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn impl2_3(mut a: i32, mut b: f64) -> i32 {
    return a + (b as i32);
}
pub fn add_4(mut a: i32, mut b: i32) -> i32 {
    return a + b;
}
pub fn pick_5() -> FnPtr<fn(i32, i32) -> i32> {
    return FnPtr::<fn(i32, i32) -> i32>::new(add_4);
}
pub fn doit_6(mut a: i32, mut b: i32) -> i32 {
    return { ({ pick_5() }).call(a, b) };
}
pub fn ver_7(s: LvalueRef<Const<Vec<i8>>>, mut n: i32) -> i32 {
    let s = s.const_cast();
    if ((::std::arch::is_x86_feature_detected!("sse4.2")) as bool)
        && ((::std::arch::is_x86_feature_detected!("popcnt")) as bool)
    {
        return { ver_sse4_2_popcnt_8(LvalueRef::bind((s).clone()), n) };
    }
    {
        return (((*s.upgrade().deref()).len() - 1).wrapping_mul(n as usize)) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn ver_sse4_2_popcnt_8(s: LvalueRef<Const<Vec<i8>>>, mut n: i32) -> i32 {
    let s = s.const_cast();
    return ((((7_u32).count_ones() as i32 - 3) as usize)
        .wrapping_add(((*s.upgrade().deref()).len() - 1).wrapping_mul(n as usize)))
        as i32;
}
thread_local!(
    pub static table_9: Value<Box<[FnPtr<fn(i32, i32) -> i32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            FnPtr::<fn(i32, i32) -> i32>::new(doit_6),
            FnPtr::<fn(i32, i32) -> i32>::new(add_4),
            FnPtr::<fn(i32, i32) -> i32>::null(),
        ])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"no wr")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    {
        printf!(
            b"%zu\n",
            (Ptr::<i8>::from_string_literal(b"four"))
                .to_c_string_iterator()
                .count()
        );
    }
    printf!(b"%d\n", { real_target_1(1,) });
    printf!(
        b"%d\n",
        if false {
            field!(Ptr::<P>::null(), a).read()
        } else {
            -1_i32
        }
    );
    printf!(
        b"%d %d %d\n",
        { impl2_3(1, 2.5_f64,) },
        { doit_6(3, 4,) },
        {
            ({
                let __idx0 = (0) as usize;
                table_9.with(|rc| rc.borrow()[__idx0].clone())
            })
            .call(5, 6)
        }
    );
    {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            ver_7(LvalueRef::bind(__tmp_0.as_pointer()), 4)
        })
    };
    let mut q: FnPtr<fn(LvalueRef<Const<Vec<i8>>>, i32) -> i32> =
        FnPtr::<fn(LvalueRef<Const<Vec<i8>>>, i32) -> i32>::new(ver_7);
    {
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            q.call(LvalueRef::bind(__tmp_1.as_pointer()), 2)
        })
    };
    printf!(
        b"%d\n",
        ((((::std::arch::is_x86_feature_detected!("sse2")) as bool) as i32) != 0) as i32
    );
    0
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = table_9.with(|_| ());
}
