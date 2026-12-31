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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct anon_1 {
    #[offset(0)]
    pub lo: i16,
    #[offset(2)]
    pub hi: i16,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
    pub fn s(this: Ptr<Self>) -> Ptr<anon_1> {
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
    pub anon_0: anon_0,
    #[offset(8)]
    #[byte_size(32)]
    pub name: Vec<i8>,
}
impl V {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<V>) {
        let _a0 = _a0.as_pointer();
        field!(this, k).write({ (*_a0.upgrade().deref()).k });
        field!(this, anon_0).write({ (*_a0.upgrade().deref()).anon_0.clone() });
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, k).write(0_i32);
        field!(this, anon_0).write(<anon_0>::default());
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
impl Upcast<V> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<V> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<D> for V {
    fn downcast(__p: Ptr<V>) -> Ptr<D> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base)))
    }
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
    anon_0::i(field_ptr!(v.decay().offset(1), anon_0)).write(65538);
    let mut p: DataMemberPointer =
        DataMemberPointer::from_offset(offset_of_field!(V, anon_0) as isize);
    let mut q: DataMemberPointer =
        DataMemberPointer::from_offset(offset_of_field!(V, anon_0) as isize);
    printf!(b"%d\n", ((v.decay().offset(1)).member::<i32>(p).read()));
    (v.decay().offset(1)).member::<f32>(q).write(1.5_f32);
    printf!(
        b"%g %d %s\n",
        ((anon_0::f(field_ptr!(v.decay().offset(1), anon_0)).read()) as f64),
        { (*v.borrow())[(1) as usize].k },
        (field_ref!(v.decay().offset(1), name).decay())
    );
    object!(d, D::constructor_1());
    anon_0::i(field_ptr!(field_ptr!(d.as_pointer(), __base), anon_0)).write(5);
    let mut r: DataMemberPointer = (p).convert(((offset_of_field!(D, __base)) as isize));
    printf!(b"%d\n", ((d.as_pointer()).member::<i32>(r).read()));
    let mut vp: Ptr<V> = v.decay().offset((1) as isize);
    (vp).member::<i32>(p).write(9);
    printf!(
        b"%d %s\n",
        (anon_0::i(field_ptr!(v.decay().offset(1), anon_0)).read()),
        (field_ref!(v.decay().offset(1), name).decay())
    );
    let mut n: DataMemberPointer =
        DataMemberPointer::from_offset(offset_of_field!(V, name) as isize);
    {
        let __s = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
        (vp).member::<Vec<i8>>(n)
            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    printf!(b"%s\n", (field_ref!(v.decay().offset(1), name).decay()));
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
