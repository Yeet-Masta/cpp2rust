extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn atoi_0(mut s: Ptr<i8>) -> i32 {
    return libcc2rs::c_strtol((s).clone(), Ptr::null(), 10) as i32 + 1;
}
pub fn strlen_1(mut s: Ptr<i8>) -> i32 {
    return (((s).to_c_string_iterator().count()).wrapping_mul(2_usize)) as i32;
}
pub fn size_of_2() -> i32 {
    return ::std::mem::size_of::<i8>() as i32;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Friendly_int_ {}
impl Friendly_int_ {
    pub fn size(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return { size_of_2() };
    }
}
pub fn one_3(mut x: i32) -> i32 {
    return x + 1;
}
pub fn two_4(mut x: i32) -> i32 {
    return x + 2;
}
thread_local!(
    pub static table_5: Value<Box<[FnPtr<fn(i32) -> i32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            FnPtr::<fn(i32) -> i32>::new(one_3),
            FnPtr::<fn(i32) -> i32>::new(two_4),
        ])));
);
pub fn get_6(mut i: i32) -> LvalueRef<Const<FnPtr<fn(i32) -> i32>>> {
    return LvalueRef::bind(table_5.with(|v| v.decay()).offset(i));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Callable {
    #[offset(0)]
    #[byte_size(8)]
    pub function: FnPtr<fn(i32) -> i32>,
}
impl Callable {
    pub fn constructor_1(this: Ptr<Self>, mut function: FnPtr<fn(i32) -> i32>) {
        field!(this, function).write((function).clone());
    }
    pub fn to_pconstOptionunsafefni32_i32(
        this: LvalueRef<Self>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> i32>>> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, function));
    }
}
pub trait Shape {
    fn area(&mut self) -> i32;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct Square {
    #[offset(8)]
    pub side: i32,
}
impl Square {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, side).write(3);
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct Counted {}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Counted>>) {
        let _a0 = _a0.const_cast();
        (*copies_7.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Counted>) {
        let _a0 = _a0.as_pointer();
    }
}
impl Default for Counted {
    fn default() -> Self {
        { Counted {} }
    }
}
thread_local!(
    pub static copies_7: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Empty {}
impl Empty {
    pub fn constructor_1(this: Ptr<Self>, _a0: ParameterObject<Counted>) {
        let _a0 = _a0.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Inheriting {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Empty,
}
impl Inheriting {
    pub fn constructor_4(this: Ptr<Self>, __a0: ParameterObject<Counted>) {
        let __a0 = __a0.as_pointer();
        Empty::constructor_1(field_ptr!(this, __base), ParameterObject::bind(__a0));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %d\n",
        { atoi_0(Ptr::<i8>::from_string_literal(b"41"),) },
        { strlen_1(Ptr::<i8>::from_string_literal(b"abc"),) }
    );
    let friendly: Value<Friendly_int_> = Rc::new(RefCell::new(<Friendly_int_>::default()));
    printf!(b"%d\n", {
        Friendly_int_::size(LvalueRef::bind(friendly.as_pointer()))
    });
    object!(
        callable,
        Callable::constructor_1(FnPtr::<fn(i32) -> i32>::new(two_4))
    );
    printf!(
        b"%d %d %d\n",
        { (({ get_6(0,) }).const_cast().read()).call(1,) },
        { (({ get_6(1,) }).const_cast().read()).call(1,) },
        {
            (({ Callable::to_pconstOptionunsafefni32_i32(LvalueRef::bind(callable.as_pointer())) })
                .const_cast()
                .read())
            .call(5)
        }
    );
    let mut square: Ptr<Square> = {
        let __p = Ptr::alloc(<Square as ZeroInitialization>::zero_init());
        Square::constructor_1(__p.clone());
        __p
    };
    printf!(b"%d\n", {
        (*square.to_dyn::<dyn Shape>(|w| w).upgrade().deref_mut()).area()
    });
    square.delete();
    object!(inheriting, Inheriting, |inheriting| {
        temporary!(__tmp_0: Value<Counted > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Inheriting::constructor_4(
            inheriting.clone(),
            ParameterObject::bind(temporary!(
                __tmp_0 = Rc::new(RefCell::new(<Counted>::default()))
            )),
        )
    });
    let counted: Value<Counted> = Rc::new(RefCell::new(<Counted>::default()));
    object!(copying, Inheriting, |copying| {
        temporary!(__tmp_1: Value<Counted > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Inheriting::constructor_4(
            copying.clone(),
            ParameterObject::bind(temporary!(
                __tmp_1,
                Counted::constructor_2(__tmp_1.as_pointer(), LvalueRef::bind(counted.as_pointer()))
            )),
        )
    });
    printf!(b"%d\n", copies_7.with(|rc| *rc.borrow()));
    0
}
impl Shape for Square {
    fn area(&mut self) -> i32 {
        return { self.side } * { self.side };
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = table_5.with(|_| ());
    let _ = copies_7.with(|_| ());
}
