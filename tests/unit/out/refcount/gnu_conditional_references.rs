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
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct S {
    #[offset(0)]
    pub s: bool,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(false);
        (*c_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, mut x: bool) {
        field!(this, s).write(x);
        (*c_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for S {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*c_0.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
thread_local!(
    pub static c_0: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn f_1(mut i: i32) {
    temporary!(__tmp_3: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let a: Ptr<bool> = {
        temporary!(__tmp_2: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __tmp_0 = match temporary!(__tmp_2, S::constructor_2(__tmp_2.as_pointer(), i == 1))
            {
                __tmp_1 => field_ptr!(__tmp_1, s),
            };
            if __tmp_0.read() {
                (__tmp_0).clone()
            } else {
                field_ptr!(
                    temporary!(__tmp_3, S::constructor_2(__tmp_3.as_pointer(), true)),
                    s
                )
            }
        }
    };
    printf!(b"%d %d\n", (a.read()) as i32, c_0.with(|rc| *rc.borrow()));
}
pub fn h_2(mut i: i32) {
    temporary!(__tmp_5: Value<Box<[ S ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
    temporary!(__tmp_6: Value<Box<[ S ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
    let a: Ptr<bool> = if {
        temporary!(__tmp_4: Value<Box<[ S ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        field!(
            elem!(
                temporary!(__tmp_4, {
                    S::constructor_2(__tmp_4.as_pointer().decay().offset(0), false);
                    S::constructor_2(__tmp_4.as_pointer().decay().offset(1), true);
                    S::constructor_2(__tmp_4.as_pointer().decay().offset(2), false);
                })
                .decay(),
                i
            ),
            s
        )
        .read()
    } {
        field_ptr!(
            temporary!(__tmp_5, {
                S::constructor_2(__tmp_5.as_pointer().decay().offset(0), true);
                S::constructor_2(__tmp_5.as_pointer().decay().offset(1), false);
            })
            .decay()
            .offset((i) as isize),
            s
        )
    } else {
        field_ptr!(
            temporary!(__tmp_6, {
                S::constructor_2(__tmp_6.as_pointer().decay().offset(0), true);
                S::constructor_2(__tmp_6.as_pointer().decay().offset(1), false);
                S::constructor_2(__tmp_6.as_pointer().decay().offset(2), true);
                S::constructor_2(__tmp_6.as_pointer().decay().offset(3), false);
            })
            .decay()
            .offset((i) as isize),
            s
        )
    };
    printf!(b"%d %d\n", (a.read()) as i32, c_0.with(|rc| *rc.borrow()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        f_1(0)
    };
    printf!(b"%d\n", c_0.with(|rc| *rc.borrow()));
    {
        h_2(0)
    };
    {
        h_2(1)
    };
    printf!(b"%d\n", c_0.with(|rc| *rc.borrow()));
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = c_0.with(|_| ());
}
