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
    pub a: i32,
}
impl A {
    pub fn fa(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.a);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for A {
    fn default() -> Self {
        { A { a: 1 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct B {
    #[offset(0)]
    pub b: i32,
}
impl B {
    pub fn fb(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.b);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for B {
    fn default() -> Self {
        { B { b: 2 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct C {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: A,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: B,
    #[offset(8)]
    pub c: i32,
}
impl Upcast<A> for C {
    fn upcast(__p: Ptr<C>) -> Ptr<A> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<C> for A {
    fn downcast(__p: Ptr<A>) -> Ptr<C> {
        (__p).map_non_null(|__p| __p.derived_ptr::<C>(offset_of_field!(C, __base)))
    }
}
impl Upcast<B> for C {
    fn upcast(__p: Ptr<C>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<C> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<C> {
        (__p).map_non_null(|__p| __p.derived_ptr::<C>(offset_of_field!(C, __base_1)))
    }
}
impl C {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for C {
    fn default() -> Self {
        {
            C {
                __base: <A>::default(),
                __base_1: <B>::default(),
                c: 3,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let c: Value<C> = Rc::new(RefCell::new(<C>::default()));
    let mut b: Ptr<B> = (field_ptr!(c.as_pointer(), __base_1));
    field!(b, b).write(9);
    let a: Ptr<A> = field_ptr!(c.as_pointer(), __base);
    field!(a, a).write(4);
    printf!(
        b"%d %d %d %d\n",
        { { (*c.borrow()).__base }.a },
        { { (*c.borrow()).__base_1 }.b },
        ({ A::fa(LvalueRef::bind(field_ptr!(c.as_pointer(), __base)),) }),
        ({ B::fb(LvalueRef::bind((b).clone()),) })
    );
    let mut d: Ptr<C> = (b).map_non_null(|__p| __p.derived_ptr::<C>(offset_of_field!(C, __base_1)));
    printf!(
        b"%d %d\n",
        d.with(|__s| __s.c),
        (({ (b).to_any() } == { (c.as_pointer()).to_any() }) as i32)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
