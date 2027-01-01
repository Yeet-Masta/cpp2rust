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
#[byte_size(4)]
pub struct B {
    #[offset(0)]
    pub x: i32,
}
impl B {
    pub fn getx(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, x).read();
    }
    pub fn setx(this: LvalueRef<Self>, mut v: i32) {
        let this = this.as_pointer();
        field!(this, x).write(v);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct D {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: B,
    #[offset(4)]
    pub y: i32,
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
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (field!(field!(this, __base), x).read() + field!(this, y).read());
    }
}
pub fn use_0(b: LvalueRef<Const<B>>) -> i32 {
    let b = b.const_cast();
    return field!(b, x).read();
}
pub fn inc_1(mut b: Ptr<B>) {
    field!(b, x).with_mut(|__v| __v.postfix_inc());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let d: Value<D> = Rc::new(RefCell::new(<D>::default()));
    (*d.borrow_mut()).__base.x = 1;
    (*d.borrow_mut()).y = 2;
    ({ B::setx(LvalueRef::bind(field_ptr!(d.as_pointer(), __base)), 5) });
    ({ inc_1((field_ptr!(d.as_pointer(), __base))) });
    let mut b: Ptr<B> = (field_ptr!(d.as_pointer(), __base));
    ({
        B::setx(
            LvalueRef::bind((b).clone()),
            (({ B::getx(LvalueRef::bind((b).clone())) }) + 1),
        )
    });
    let mut c: B = { (*d.borrow()).__base };
    printf!(
        b"%d %d %d %d\n",
        ({ D::sum(LvalueRef::bind(d.as_pointer()),) }),
        ({ use_0(LvalueRef::bind(field_ptr!(d.as_pointer(), __base)),) }),
        c.x,
        field!(
            (b).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base))),
            y
        )
        .read()
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
