extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
        field!(this, v).write((o.with(|__s| __s.v) + 1));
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
        O::constructor_1(__return.clone(), (this.with(|__s| __s.p.clone()).read()));
        return;
    }
}
impl Destructible for R {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.p.clone())
            .with_mut(|__v| __v.postfix_inc());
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
        return (array_elem!(this, p, 0).read());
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
pub fn f_0(__return: Ptr<O>, x: i32) {
    let x: Value<i32> = Rc::new(RefCell::new(x));
    object!(r, R::constructor_1(LvalueRef::bind(x.as_pointer())));
    ({ R::to_O(LvalueRef::bind(r.as_pointer()), __return.clone()) });
    return;
}
pub fn g_1(mut x: i32) -> i32 {
    object!(r, S::constructor_1(x));
    return ({ S::to_i32(LvalueRef::bind(r.as_pointer())) });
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
            temporary!(__tmp_0, ({ f_0(__tmp_0.as_pointer(), 4,) })).with(|__s| __s.v),
            ({ g_1(5,) })
        )
    };
    object!(s, S::constructor_1(7));
    let mut a: i32 = ({ S::get(RvalueRef::bind(s.as_pointer())) });
    a += ({ S::get(RvalueRef::bind(s.as_pointer())) });
    {
        ({ S::ref_(LvalueRef::bind(s.as_pointer())) })
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 10)
    };
    printf!(b"%d %d\n", a, (array_elem!(s.as_pointer(), p, 0).read()));
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
