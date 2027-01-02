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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct O {
    #[offset(0)]
    pub v: i32,
}
impl O {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<O>>) {
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read() + 1);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct R {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl R {
    pub fn constructor_1(this: Ptr<Self>, p: LvalueRef<i32>) {
        let p = p.as_pointer();
        field!(this, p).write((p).clone());
    }
    pub fn to_O(this: LvalueRef<Self>, __return: Ptr<O>) {
        let this = this.as_pointer();
        O::constructor_1(__return.clone(), field!(this, p).cloned().read());
        return;
    }
}
impl Destructible for R {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, p).cloned().with_mut(|__v| __v.postfix_inc());
    }
}
#[derive(
    TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable,
)]
#[memberwise(copy_assign)]
#[byte_size(12)]
pub struct S {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(3)]
    pub p: Box<[i32]>,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, p).write(Box::<[_]>::from([x, 0_i32, 0_i32]));
    }
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return array_elem!(this, p, 0).read();
    }
    pub fn get(this: RvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return array_elem!(this, p, 0).with_mut(|__v| __v.postfix_inc());
    }
    pub fn ref_(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, p).offset((0) as isize));
    }
}
pub fn f_1(__return: Ptr<O>, x: i32) {
    let x: Value<i32> = Rc::new(RefCell::new(x));
    object!(r, R::constructor_1(LvalueRef::bind(x.as_pointer())));
    {
        R::to_O(LvalueRef::bind(r.as_pointer()), __return.clone())
    };
    return;
}
pub fn g_2(mut x: i32) -> i32 {
    object!(r, S::constructor_1(x));
    return { S::to_i32(LvalueRef::bind(r.as_pointer())) };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_0: Value<O > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            field!(temporary!(__tmp_0, { f_1(__tmp_0.as_pointer(), 4,) }), v).read(),
            { g_2(5,) }
        )
    };
    object!(s, S::constructor_1(7));
    let mut a: i32 = { S::get(RvalueRef::bind(s.as_pointer())) };
    a += { S::get(RvalueRef::bind(s.as_pointer())) };
    {
        ({ S::ref_(LvalueRef::bind(s.as_pointer())) })
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 10)
    };
    printf!(b"%d %d\n", a, array_elem!(s.as_pointer(), p, 0).read());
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
}
