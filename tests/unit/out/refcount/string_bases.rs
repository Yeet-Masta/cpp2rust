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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct A {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: Vec<i8>,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, s: ParameterObject<CxxInitializerList<i8>>) {
        let s = s.as_pointer();
        {
            temporary!(__tmp_0: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_0 = Rc::new(RefCell::new((*s.upgrade().deref()).clone())));
                temporary!(__tmp_1 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_2(
                    field_ptr!(this, __base),
                    ParameterObject::bind(__tmp_0.as_pointer()),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            }
        };
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base)
            .write(field!(_a0, __base).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct B {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: Vec<i8>,
}
impl B {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i8>, mut q: Ptr<i8>) {
        {
            temporary!(__tmp_2: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_2 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_3(
                    field_ptr!(this, __base),
                    (p).clone(),
                    (q).clone(),
                    LvalueRef::bind(__tmp_2.as_pointer()),
                )
            }
        };
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base)
            .write(field!(_a0, __base).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, A, |a| {
        temporary!(__tmp_4: Value<Box<[ i8 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_3: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        A::constructor_1(
            a.clone(),
            ParameterObject::bind(temporary!(
                __tmp_3 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(
                        __tmp_4 = Rc::new(RefCell::new(Box::<[_]>::from(['a' as i8, 'b' as i8,])))
                    )
                    .decay(),
                    2
                )))
            )),
        )
    });
    printf!(b"%s\n", field_ref!(a.as_pointer(), __base).decay());
    let mut s: Ptr<i8> = Ptr::<i8>::from_string_literal(b"abcd");
    object!(b, B::constructor_1((s).clone(), s.offset((3) as isize)));
    printf!(b"%s\n", field_ref!(b.as_pointer(), __base).decay());
    0
}
pub fn basic_string_construct_3(
    __return: Ptr<Vec<i8>>,
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            {
                let mut __tmp_5 = { first.read() };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_5);
                    (*__b0).push(0)
                })
            };
        }
        first.prefix_inc();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_construct_2(
    __return: Ptr<Vec<i8>>,
    list: ParameterObject<CxxInitializerList<i8>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let list = list.as_pointer();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_6 = { { (*list.upgrade().deref()).begin() } };
        let mut __tmp_7 = { (*list.upgrade().deref()).size() };
        let mut __v = Vec::with_capacity((__tmp_7) + 1);
        (__tmp_6).with_slice(__tmp_7, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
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
