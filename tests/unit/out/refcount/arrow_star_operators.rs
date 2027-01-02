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
    pub v: i32,
}
impl A {
    pub fn get(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.const_cast();
        return field!(this, v).read() + x;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for A {
    fn default() -> Self {
        { A { v: 42 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Handle_ {
    #[offset(0)]
    #[byte_size(4)]
    pub a: A,
}
impl Handle_ {
    pub fn operator_arrow(this: LvalueRef<Self>) -> Ptr<A> {
        let this = this.as_pointer();
        return field_ptr!(this, a);
    }
    pub fn operator_arrow_star(this: LvalueRef<Self>, mut p: DataMemberPointer) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind((field_ptr!(this, a)).member::<i32>(p));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Handle_ {
    fn default() -> Self {
        { Handle_ { a: <A>::default() } }
    }
}
pub fn operator_arrow_star_0(f: LvalueRef<Const<Flag>>, mut n: i32) -> i32 {
    let f = f.const_cast();
    return { field!(f, bits).read() } << { n };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Flag {
    #[offset(0)]
    pub bits: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let h: Value<Handle_> = Rc::new(RefCell::new(<Handle_>::default()));
    let mut p: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(A, v) as isize);
    ({ Handle_::operator_arrow_star(LvalueRef::bind(h.as_pointer()), p) })
        .as_pointer()
        .write(7);
    printf!(
        b"%d %d\n",
        ({ Handle_::operator_arrow_star(LvalueRef::bind(h.as_pointer()), p,) })
            .as_pointer()
            .read(),
        {
            A::get(
                LvalueRef::bind({ Handle_::operator_arrow(LvalueRef::bind(h.as_pointer())) }),
                1,
            )
        }
    );
    let f: Value<Flag> = Rc::new(RefCell::new(Flag { bits: 3 }));
    printf!(b"%d\n", {
        operator_arrow_star_0(LvalueRef::bind(f.as_pointer()), 2)
    });
    printf!(b"%d\n", { (*f.borrow()).bits });
    0
}
pub fn __cpp2rust_init_globals() {}
