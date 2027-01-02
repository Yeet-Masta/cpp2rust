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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    pub tag: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl S {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        field!(this, tag).write({ (*_a0.upgrade().deref()).tag });
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, tag).write(0_i32);
        CxxVector::construct(field_ptr!(this, v), ());
    }
}
pub fn add_1(mut v: Ptr<CxxVector<i32>>, mut k: i32) {
    CxxVector::push_back(((v).clone()).bind_lvalue(), k);
}
pub fn run_2(mut h: Ptr<S>) {
    {
        add_1(field_ptr!(h, v), field!(h, tag).read())
    };
    let mut pv: Ptr<CxxVector<i32>> = field_ptr!(h, v);
    CxxVector::push_back(((pv).clone()).bind_lvalue(), {
        ((*pv.upgrade().deref()).size()) as i32
    });
    assert!({
        (((*h.upgrade().deref()).v).size() == 2_usize)
            && ((({ ((*h.upgrade().deref()).v).element(0_usize) }).read()) == 7)
            && ((({ ((*h.upgrade().deref()).v).element(1_usize) }).read()) == 1)
    });
    assert!(field!(h, tag).read() == 7);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(local, S::constructor_1());
    (*local.borrow_mut()).tag = 7;
    {
        run_2(local.as_pointer())
    };
    let mut heap: Ptr<S> = {
        let __p = Ptr::alloc(<S as ZeroInitialization>::zero_init());
        S::constructor_1(__p.clone());
        __p
    };
    field!(heap, tag).write(7);
    {
        run_2((heap).clone())
    };
    {
        let __p = (heap).clone();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    return 0;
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
}
