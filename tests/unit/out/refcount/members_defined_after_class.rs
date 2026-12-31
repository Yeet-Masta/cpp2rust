extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
impl Handle_ {
    pub fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<Handle_>>, mut next: Ptr<One>) {
        let other = other.const_cast();
        field!(this, p).write(
            other
                .with(|__s| __s.p.clone())
                .offset((next.with(|__s| __s.value)) as isize),
        );
        next.delete();
    }
}
impl Handle_ {
    pub fn constructor_3_2(this: Ptr<Self>, other: LvalueRef<Const<Handle_>>, mut next: Ptr<Two>) {
        let other = other.const_cast();
        field!(this, p).write(
            other
                .with(|__s| __s.p.clone())
                .offset((next.with(|__s| __s.value)) as isize),
        );
        next.delete();
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct Handle_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl Handle_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<Handle_>>) {
        let other = other.const_cast();
        field!(this, p).write(other.with(|__s| __s.p.clone()));
    }
    pub fn get_7_struct_One(this: LvalueRef<Const<Self>>, mut next: Ptr<One>) -> i32 {
        let this = this.const_cast();
        return ({
            (((this.with(|__s| __s.p.clone()) - cells_0.with(|v| v.decay())) as i64) as i32)
        } + { next.with(|__s| __s.value) });
    }
    pub fn get_7_struct_Two(this: LvalueRef<Const<Self>>, mut next: Ptr<Two>) -> i32 {
        let this = this.const_cast();
        return ({
            (((this.with(|__s| __s.p.clone()) - cells_0.with(|v| v.decay())) as i64) as i32)
        } + { next.with(|__s| __s.value) });
    }
}
impl CopyAssignable for Handle_ {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        Handle_::copy_assign(this.clone(), LvalueRef::bind(src.const_cast()));
        this
    }
}
impl MoveAssignable for Handle_ {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        Handle_::copy_assign(this.clone(), LvalueRef::bind(src.as_pointer()));
        this
    }
}
impl Default for Handle_ {
    fn default() -> Self {
        {
            Handle_ {
                p: cells_0.with(|v| v.decay()),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct One {
    #[offset(0)]
    pub value: i32,
}
impl One {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for One {
    fn default() -> Self {
        { One { value: 1 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Two {
    #[offset(0)]
    pub value: i32,
}
impl Two {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Two {
    fn default() -> Self {
        { Two { value: 2 } }
    }
}
thread_local!(
    pub static cells_0: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..8).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
impl Handle_ {}
impl Handle_ {}
impl Handle_ {
    pub fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<Handle_>>,
    ) -> LvalueRef<Const<Handle_>> {
        let this = this.as_pointer();
        let other = other.const_cast();
        field!(this, p).write(other.with(|__s| __s.p.clone()));
        return LvalueRef::bind((this).clone());
    }
}
impl Handle_ {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<Handle_>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ this.with(|__s| __s.p.clone()) } == { other.with(|__s| __s.p.clone()) });
    }
}
impl Handle_ {
    pub fn operator_lt(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<Handle_>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ this.with(|__s| __s.p.clone()) } < { other.with(|__s| __s.p.clone()) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Handle_> = Rc::new(RefCell::new(<Handle_>::default()));
    object!(
        b,
        Handle_::constructor_3_1(
            LvalueRef::bind(a.as_pointer()),
            Ptr::alloc(<One>::default())
        )
    );
    object!(
        c,
        Handle_::constructor_3_2(
            LvalueRef::bind(b.as_pointer()),
            Ptr::alloc(<Two>::default())
        )
    );
    let one: Value<One> = Rc::new(RefCell::new(<One>::default()));
    let two: Value<Two> = Rc::new(RefCell::new(<Two>::default()));
    assert!(
        (({ Handle_::get_7_struct_One(LvalueRef::bind(c.as_pointer()), (one.as_pointer()),) })
            == 4)
    );
    assert!(
        (({ Handle_::get_7_struct_Two(LvalueRef::bind(c.as_pointer()), (two.as_pointer()),) })
            == 5)
    );
    assert!(
        (({
            Handle_::operator_lt(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) && (!({
            Handle_::operator_lt(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })) && (!({
            Handle_::operator_eq(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })))
    );
    let assigned: Ptr<Handle_> = (({
        Handle_::copy_assign(
            LvalueRef::bind(a.as_pointer()),
            LvalueRef::bind(c.as_pointer()),
        )
    })
    .const_cast());
    assert!(
        (({
            Handle_::operator_eq(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        }) && ({ (assigned).clone() } == { (a.as_pointer()) }))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = cells_0.with(|_| ());
}
