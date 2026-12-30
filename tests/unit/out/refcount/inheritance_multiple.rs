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
pub struct B {
    #[offset(0)]
    x: i32,
}
impl B {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, x).write(v);
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.x);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct D {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: B,
    #[offset(4)]
    y: i32,
}
impl Upcast<B> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<D> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<D> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base)))
    }
}
impl D {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32, mut b: i32) {
        B::constructor_1(field_ptr!(this, __base), a);
        field!(this, y).write(b);
        {
            field!(field!(this, __base), x).with_mut(|__v| *__v = *__v + 1)
        };
    }
    pub fn get2(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ((({ B::get(LvalueRef::bind(field_ptr!(this, __base))) }) * 10)
            + this.with(|__s| __s.y));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(d, D::constructor_1(3, 4));
    let e: Value<D> = Rc::new(RefCell::new((*d.borrow())));
    let __rhs = {
        let __v: Value<D> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        D::constructor_1(__v.as_pointer(), 5, 6);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    (*e.borrow_mut()) = __rhs;
    printf!(
        b"%d %d %d\n",
        ({ D::get2(LvalueRef::bind(d.as_pointer()),) }),
        ({ D::get2(LvalueRef::bind(e.as_pointer()),) }),
        ({ B::get(LvalueRef::bind(field_ptr!(d.as_pointer(), __base)),) })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
