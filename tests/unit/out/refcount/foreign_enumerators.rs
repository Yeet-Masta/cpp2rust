extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub key: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, key).write(i);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let obj: Value<std_numeric_limits_A_> =
        Rc::new(RefCell::new(<std_numeric_limits_A_>::default()));
    printf!(
        b"%d %d %d\n",
        is_specialized_0.with(|rc| *rc.borrow()) as i32,
        has_denorm_1.with(|rc| *rc.borrow()),
        round_style_2.with(|rc| *rc.borrow())
    );
    let mut q: Ptr<i32> = has_denorm_1.with(|v| v.as_pointer());
    printf!(b"%d %d\n", q.read(), {
        ({ std_numeric_limits_A_::max() }).key
    });
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_numeric_limits_A_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___numeric_limits_base,
}
impl std_numeric_limits_A_ {
    pub fn max() -> A {
        return {
            let __v: Value<A> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            A::constructor_1(__v.as_pointer(), 0);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
libcc2rs::foreign_struct!(std_numeric_limits_A_);
thread_local!(
    pub static is_specialized_0: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static digits_3: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static digits10_4: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static max_digits10_5: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static is_signed_6: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static is_integer_7: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static is_exact_8: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static radix_9: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static min_exponent_10: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static min_exponent10_11: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static max_exponent_12: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static max_exponent10_13: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static has_infinity_14: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static has_quiet_NaN_15: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static has_signaling_NaN_16: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static has_denorm_1: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static has_denorm_loss_17: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static is_iec559_18: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static is_bounded_19: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static is_modulo_20: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static traps_21: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static tinyness_before_22: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static round_style_2: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___numeric_limits_base {}
libcc2rs::foreign_struct!(std___numeric_limits_base);
pub fn __cpp2rust_init_globals() {
    let _ = is_specialized_0.with(|_| ());
    let _ = digits_3.with(|_| ());
    let _ = digits10_4.with(|_| ());
    let _ = max_digits10_5.with(|_| ());
    let _ = is_signed_6.with(|_| ());
    let _ = is_integer_7.with(|_| ());
    let _ = is_exact_8.with(|_| ());
    let _ = radix_9.with(|_| ());
    let _ = min_exponent_10.with(|_| ());
    let _ = min_exponent10_11.with(|_| ());
    let _ = max_exponent_12.with(|_| ());
    let _ = max_exponent10_13.with(|_| ());
    let _ = has_infinity_14.with(|_| ());
    let _ = has_quiet_NaN_15.with(|_| ());
    let _ = has_signaling_NaN_16.with(|_| ());
    let _ = has_denorm_1.with(|_| ());
    let _ = has_denorm_loss_17.with(|_| ());
    let _ = is_iec559_18.with(|_| ());
    let _ = is_bounded_19.with(|_| ());
    let _ = is_modulo_20.with(|_| ());
    let _ = traps_21.with(|_| ());
    let _ = tinyness_before_22.with(|_| ());
    let _ = round_style_2.with(|_| ());
}
