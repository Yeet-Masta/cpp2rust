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
    pub fn d(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
    pub fn s(this: Ptr<Self>) -> Ptr<Ptr<Vec<i8>>> {
        this.reinterpret_cast()
    }
    pub fn p(this: Ptr<Self>) -> Ptr<Ptr<i32>> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct U {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_1: anon_1,
}
impl U {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_1).write({
            let __u: Value<anon_1> =
                Rc::new(RefCell::new(<anon_1 as ZeroInitialization>::zero_init()));
            anon_1::d(__u.as_pointer()).write(0_f64);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn swap(this: LvalueRef<Self>, j: LvalueRef<U>) {
        let this = this.as_pointer();
        let j = j.as_pointer();
        let t: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
        {
            copy_n_2(
                (anon_1::d(field_ptr!(this, anon_1))).reinterpret_cast::<i8>(),
                ::std::mem::size_of::<[i8; 8]>() as u64,
                t.decay(),
            )
        };
        anon_1::d(field_ptr!(this, anon_1)).write(anon_1::d(field_ptr!(j, anon_1)).read());
        {
            copy_n_2(
                t.decay(),
                ::std::mem::size_of::<[i8; 8]>() as u64,
                (anon_1::d(field_ptr!(j, anon_1))).reinterpret_cast::<i8>(),
            )
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, U::constructor_1());
    object!(b, U::constructor_1());
    anon_1::s(field_ptr!(a.as_pointer(), anon_1)).write(Ptr::alloc({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hey")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    anon_1::d(field_ptr!(b.as_pointer(), anon_1)).write(2.5_f64);
    {
        U::swap(
            LvalueRef::bind(a.as_pointer()),
            LvalueRef::bind(b.as_pointer()),
        )
    };
    {
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes(
                        &(*(anon_1::s(field_ptr!(b.as_pointer(), anon_1)).read())
                            .upgrade()
                            .deref()),
                    ))
                });
            };
            {
                let mut __tmp_0 = { anon_1::d(field_ptr!(a.as_pointer(), anon_1)).read() };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_0));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        let __p = anon_1::s(field_ptr!(b.as_pointer(), anon_1)).read();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    0
}
thread_local!(
    pub static value_3: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_is_streambuf_iterator_char_ptr_ {}
pub fn copy_n_2(mut first: Ptr<i8>, mut n: u64, mut out: Ptr<i8>) -> Ptr<i8> {
    let mut count: i64 = n as i64;
    if count <= 0_i64 {
        return out;
    }
    'loop_: while true {
        out.write(first.read());
        out.prefix_inc();
        if (*count.prefix_dec()) == 0_i64 {
            {}
            return out;
        }
        first.prefix_inc();
    }
    panic!("ub: non-void function does not return a value")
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
    let _ = value_3.with(|_| ());
}
