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
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_1 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_1 {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn d(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
    pub fn s(this: Ptr<Self>) -> Ptr<Ptr<i8>> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct A {
    #[offset(0)]
    pub k: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub anon_1: anon_1,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, k).write(0);
        field!(this, anon_1).write({
            let __u: Value<anon_1> =
                Rc::new(RefCell::new(<anon_1 as ZeroInitialization>::zero_init()));
            anon_1::i(__u.as_pointer()).write(v);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut v: f64) {
        field!(this, k).write(1);
        field!(this, anon_1).write({
            let __u: Value<anon_1> =
                Rc::new(RefCell::new(<anon_1 as ZeroInitialization>::zero_init()));
            anon_1::d(__u.as_pointer()).write(v);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_3(this: Ptr<Self>, mut v: Ptr<i8>) {
        field!(this, k).write(2);
        field!(this, anon_1).write({
            let __u: Value<anon_1> =
                Rc::new(RefCell::new(<anon_1 as ZeroInitialization>::zero_init()));
            anon_1::s(__u.as_pointer()).write((v).clone());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_3 {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_2 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_2 {
    pub fn anon_3(this: Ptr<Self>) -> Ptr<anon_3> {
        this.reinterpret_cast()
    }
    pub fn both(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct anon_4 {
    #[offset(0)]
    pub p: i32,
    #[offset(4)]
    pub q: i32,
}
impl anon_4 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for anon_4 {
    fn default() -> Self {
        { anon_4 { p: 0_i32, q: 9 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_2: anon_2,
    #[offset(8)]
    #[byte_size(8)]
    pub anon_4: anon_4,
}
impl B {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_2).write({
            let __u: Value<anon_2> =
                Rc::new(RefCell::new(<anon_2 as ZeroInitialization>::zero_init()));
            anon_2::anon_3(__u.as_pointer()).write(anon_3 { x: 1, y: 2 });
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, anon_4).write(anon_4 { p: 3, q: 9 });
    }
    pub fn constructor_2(this: Ptr<Self>, mut b: i64) {
        field!(this, anon_2).write({
            let __u: Value<anon_2> =
                Rc::new(RefCell::new(<anon_2 as ZeroInitialization>::zero_init()));
            anon_2::both(__u.as_pointer()).write(b);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, anon_4).write(anon_4 { p: 1, q: 4 });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_5 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_5 {
    pub fn a(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
}
impl Default for anon_5 {
    fn default() -> Self {
        {
            {
                let __u: Value<anon_5> =
                    Rc::new(RefCell::new(<anon_5 as ZeroInitialization>::zero_init()));
                anon_5::a(__u.as_pointer()).write(5);
                Rc::try_unwrap(__u).ok().unwrap().into_inner()
            }
        }
    }
}
impl anon_5 {
    pub fn construct_1(this: Ptr<Self>) {
        this.write({
            let __u: Value<anon_5> =
                Rc::new(RefCell::new(<anon_5 as ZeroInitialization>::zero_init()));
            anon_5::a(__u.as_pointer()).write(5);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct C {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_5: anon_5,
    #[offset(4)]
    pub z: i32,
}
impl C {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_5).write({
            let __u: Value<anon_5> =
                Rc::new(RefCell::new(<anon_5 as ZeroInitialization>::zero_init()));
            anon_5::a(__u.as_pointer()).write(5);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, z).write(0_i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_6 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_6 {
    pub fn a(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
}
impl Default for anon_6 {
    fn default() -> Self {
        {
            {
                let __u: Value<anon_6> =
                    Rc::new(RefCell::new(<anon_6 as ZeroInitialization>::zero_init()));
                anon_6::a(__u.as_pointer()).write(6);
                Rc::try_unwrap(__u).ok().unwrap().into_inner()
            }
        }
    }
}
impl anon_6 {
    pub fn construct_1(this: Ptr<Self>) {
        this.write({
            let __u: Value<anon_6> =
                Rc::new(RefCell::new(<anon_6 as ZeroInitialization>::zero_init()));
            anon_6::a(__u.as_pointer()).write(6);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct D {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_6: anon_6,
}
impl D {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_6).write({
            let __u: Value<anon_6> =
                Rc::new(RefCell::new(<anon_6 as ZeroInitialization>::zero_init()));
            anon_6::a(__u.as_pointer()).write(6);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut f: f32) {
        field!(this, anon_6).write({
            let __u: Value<anon_6> =
                Rc::new(RefCell::new(<anon_6 as ZeroInitialization>::zero_init()));
            anon_6::f(__u.as_pointer()).write(f);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
pub type anon_9 = u32;
pub const anon_9_I: anon_9 = 0;
pub const anon_9_T: anon_9 = 1;
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_7 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub t: Vec<i8>,
}
impl anon_7 {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn t(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, t)
    }
}
impl Default for anon_7 {
    fn default() -> Self {
        <anon_7 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct S {
    #[offset(0)]
    pub k: anon_9,
    #[offset(8)]
    #[byte_size(32)]
    pub anon_7: anon_7,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, k).write(anon_9_I);
        field!(this, anon_7).write({
            let __u: Value<anon_7> =
                Rc::new(RefCell::new(<anon_7 as ZeroInitialization>::zero_init()));
            anon_7::i(__u.as_pointer()).write(v);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_2(this: Ptr<Self>, v: ParameterObject<Vec<i8>>) {
        let v = v.as_pointer();
        field!(this, k).write(anon_9_T);
        field!(this, anon_7).write({
            let __u: Value<anon_7> =
                Rc::new(RefCell::new(<anon_7 as ZeroInitialization>::zero_init()));
            anon_7::t(__u.as_pointer()).write(v.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<S>>) {
        let o = o.const_cast();
        field!(this, k).write(field!(o, k).read());
        field!(this, anon_7).write(<anon_7>::default());
        if (field!(this, k).read() as i32) == (anon_9_T as i32) {
            {
                let __p =
                    ((anon_7::t(field_ptr!(this, anon_7))).to_any()).reinterpret_cast::<Vec<i8>>();
                (__p.clone())
                    .write({ (*anon_7::t(field_ptr!(o, anon_7)).upgrade().deref()).clone() });
                __p
            };
        } else {
            anon_7::i(field_ptr!(this, anon_7)).write(anon_7::i(field_ptr!(o, anon_7)).read());
        }
    }
}
impl Destructible for S {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (field!(this, k).read() as i32) == (anon_9_T as i32) {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_7::t(field_ptr!(this, anon_7))).clone(),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_7)));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, A::constructor_1(3));
    object!(b, A::constructor_2(2.5_f64));
    object!(c, A::constructor_3(Ptr::<i8>::from_string_literal(b"str")));
    {
        {
            {
                {
                    let mut __tmp_0 = { anon_1::i(field_ptr!(a.as_pointer(), anon_1)).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_0));
                };
                {
                    let mut __tmp_1 = { anon_1::d(field_ptr!(b.as_pointer(), anon_1)).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_1));
                }
            };
            {
                let mut __tmp_2 = { anon_1::s(field_ptr!(c.as_pointer(), anon_1)).read() };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_2)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(d, B::constructor_1());
    {
        {
            {
                {
                    {
                        let mut __tmp_3 = {
                            field!(anon_2::anon_3(field_ptr!(d.as_pointer(), anon_2)), x).read()
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
                    };
                    {
                        let mut __tmp_4 = {
                            field!(anon_2::anon_3(field_ptr!(d.as_pointer(), anon_2)), y).read()
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                    }
                };
                {
                    let mut __tmp_5 = { { (*d.borrow()).anon_4.p } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                }
            };
            {
                let mut __tmp_6 = { { (*d.borrow()).anon_4.q } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_6));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(e, B::constructor_2(7_i64));
    {
        {
            {
                {
                    let mut __tmp_7 = { anon_2::both(field_ptr!(e.as_pointer(), anon_2)).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_7));
                };
                {
                    let mut __tmp_8 = { { (*e.borrow()).anon_4.p } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_8));
                }
            };
            {
                let mut __tmp_9 = { { (*e.borrow()).anon_4.q } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_9));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let f: Value<C> = Rc::new(RefCell::new(C {
        anon_5: <anon_5>::default(),
        z: 0_i32,
    }));
    object!(g, D::constructor_1());
    object!(h, D::constructor_2(1.5_f32));
    {
        {
            {
                {
                    let mut __tmp_10 = { anon_5::a(field_ptr!(f.as_pointer(), anon_5)).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_10));
                };
                {
                    let mut __tmp_11 = { anon_6::a(field_ptr!(g.as_pointer(), anon_6)).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_11));
                }
            };
            {
                let mut __tmp_12 = { anon_6::f(field_ptr!(h.as_pointer(), anon_6)).read() };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_12));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(s, S::constructor_1(4));
    object!(t, S, |t| {
        temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        S::constructor_2(
            t.clone(),
            ParameterObject::bind(temporary!(
                __tmp_13 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"text")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
        )
    });
    object!(u, S::constructor_3(LvalueRef::bind(t.as_pointer())));
    {
        {
            {
                {
                    let mut __tmp_14 = { anon_7::i(field_ptr!(s.as_pointer(), anon_7)).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_14));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(
                            &(*anon_7::t(field_ptr!(t.as_pointer(), anon_7))
                                .upgrade()
                                .deref()),
                        ))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes(
                        &(*anon_7::t(field_ptr!(u.as_pointer(), anon_7))
                            .upgrade()
                            .deref()),
                    ))
                });
            }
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
