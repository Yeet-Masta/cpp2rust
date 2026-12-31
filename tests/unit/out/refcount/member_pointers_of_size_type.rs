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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct S {}
impl S {
    pub fn n(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return 3_usize;
    }
    pub fn p(this: LvalueRef<Self>) -> Ptr<usize> {
        let this = this.as_pointer();
        return Ptr::<usize>::null();
    }
}
pub fn f_0(mut a: usize) -> usize {
    return a;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct W_unsigned_long__unsigned_long_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: FnPtr<fn(u64) -> u64>,
}
impl W_unsigned_long__unsigned_long_ {
    pub fn go(this: LvalueRef<Self>, mut a: u64) -> u64 {
        let this = this.as_pointer();
        return ({ this.with(|__s| __s.p.clone()).call(a) });
    }
}
pub fn w_1(mut p: FnPtr<fn(u64) -> u64>) -> W_unsigned_long__unsigned_long_ {
    return W_unsigned_long__unsigned_long_ { p: (p).clone() };
}
pub fn call_2(
    mut m: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<S>>) -> u64>>,
    c: LvalueRef<S>,
) -> u64 {
    let c = c.as_pointer();
    return ({ m.call(LvalueRef::bind((c).clone())) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<W_unsigned_long__unsigned_long_> = Rc::new(RefCell::new(
        ({ w_1((FnPtr::<fn(usize) -> usize>::new(f_0)).cast::<fn(u64) -> u64>()) }),
    ));
    printf!(
        b"%zu\n",
        ({ W_unsigned_long__unsigned_long_::go(LvalueRef::bind(x.as_pointer()), 4_u64,) })
    );
    let mut q: FnPtr<fn(u64) -> u64> =
        (FnPtr::<fn(usize) -> usize>::new(f_0)).cast::<fn(u64) -> u64>();
    printf!(b"%lu\n", ({ q.call(5_u64,) }));
    let s: Value<S> = Rc::new(RefCell::new(<S>::default()));
    printf!(
        b"%zu\n",
        ({
            call_2(
                (MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Const<S>>) -> usize>::new(S::n)))
                    .cast::<fn(LvalueRef<Const<S>>) -> u64>(),
                LvalueRef::bind(s.as_pointer()),
            )
        })
    );
    let mut m: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<S>>) -> u64>> =
        (MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Const<S>>) -> usize>::new(S::n)))
            .cast::<fn(LvalueRef<Const<S>>) -> u64>();
    printf!(b"%lu\n", ({ m.call(LvalueRef::bind(s.as_pointer()),) }));
    0
}
pub fn __cpp2rust_init_globals() {}
