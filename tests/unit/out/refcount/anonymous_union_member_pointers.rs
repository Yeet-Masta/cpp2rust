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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct anon_2 {
    #[offset(0)]
    pub lo: i16,
    #[offset(2)]
    pub hi: i16,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_1 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_1 {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
    pub fn s(this: Ptr<Self>) -> Ptr<anon_2> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct V {
    #[offset(0)]
    pub k: i32,
    #[offset(4)]
    #[byte_size(4)]
    pub anon_1: anon_1,
    #[offset(8)]
    #[byte_size(32)]
    pub name: Vec<i8>,
}
impl V {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<V>) {
        let _a0 = _a0.as_pointer();
        field!(this, k).write({ (*_a0.upgrade().deref()).k });
        field!(this, anon_1).write({ (*_a0.upgrade().deref()).anon_1.clone() });
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, k).write(0_i32);
        field!(this, anon_1).write(<anon_1>::default());
        field!(this, name).write(vec![0]);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct D {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: V,
    #[offset(40)]
    pub z: i32,
}
impl D {
    pub fn constructor_1(this: Ptr<Self>) {
        V::constructor_1(field_ptr!(this, __base));
        field!(this, z).write(0_i32);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        V::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, z).write({ (*_a0.upgrade().deref()).z });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<Box<[V]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    for __tmp_0 in 0..2 {
        V::constructor_1(v.as_pointer().decay().offset(__tmp_0));
    }
    let _dtor_v = DestroyGuard::new(&v);
    (*v.borrow_mut())[(1) as usize].k = 7;
    {
        let __s = (Ptr::<i8>::from_string_literal(b"nm")).to_c_bytes();
        ((*v.borrow_mut())[(1) as usize].name).replace_chars(0, usize::MAX, &__s);
    };
    anon_1::i(field_ptr!(v.decay().offset(1), anon_1)).write(65538);
    let mut p: DataMemberPointer =
        DataMemberPointer::from_offset(offset_of_field!(V, anon_1) as isize);
    let mut q: DataMemberPointer =
        DataMemberPointer::from_offset(offset_of_field!(V, anon_1) as isize);
    printf!(b"%d\n", (v.decay().offset(1)).member::<i32>(p).read());
    (v.decay().offset(1)).member::<f32>(q).write(1.5_f32);
    printf!(
        b"%g %d %s\n",
        (anon_1::f(field_ptr!(v.decay().offset(1), anon_1)).read()) as f64,
        { (*v.borrow())[(1) as usize].k },
        field_ref!(v.decay().offset(1), name).decay()
    );
    object!(d, D::constructor_1());
    anon_1::i(field_ptr!(field_ptr!(d.as_pointer(), __base), anon_1)).write(5);
    let mut r: DataMemberPointer = (p).convert((offset_of_field!(D, __base)) as isize);
    printf!(b"%d\n", (d.as_pointer()).member::<i32>(r).read());
    let mut vp: Ptr<V> = v.decay().offset((1) as isize);
    (vp).member::<i32>(p).write(9);
    printf!(
        b"%d %s\n",
        anon_1::i(field_ptr!(v.decay().offset(1), anon_1)).read(),
        field_ref!(v.decay().offset(1), name).decay()
    );
    let mut n: DataMemberPointer =
        DataMemberPointer::from_offset(offset_of_field!(V, name) as isize);
    {
        let __s = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
        (vp).member::<Vec<i8>>(n)
            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    printf!(b"%s\n", field_ref!(v.decay().offset(1), name).decay());
    return 0;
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
