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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub v: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(3);
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"A\n")))
            });
        };
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.const_cast();
        field!(this, v).write(3);
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"copy\n")))
            });
        };
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"~A\n")))
            });
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(4)]
pub struct C {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: A,
}
impl C {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.const_cast();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_pointer();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        A::constructor_1(field_ptr!(this, __base));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, A::constructor_1());
    let r: Ptr<A> = a.as_pointer();
    let mut p: Ptr<A> = a.as_pointer();
    (*p.upgrade().deref()).v;
    let b: Value<Box<[A]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    for __tmp_0 in 0..2 {
        A::constructor_1(b.as_pointer().decay().offset(__tmp_0));
    }
    let _dtor_b = DestroyGuard::new(&b);
    {
        object!(c, A::constructor_1());
    };
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put((field_ptr!(field_ptr!(Ptr::<C>::null(), __base), v)).to_int() as u64)
            });
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put((field_ptr!(field_ptr!(Ptr::<C>::null(), __base), v)).to_int() as u64)
            });
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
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
