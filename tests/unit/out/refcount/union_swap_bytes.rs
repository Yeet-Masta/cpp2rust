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
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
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
    pub anon_0: anon_0,
}
impl U {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_0).write({
            let __u: Value<anon_0> =
                Rc::new(RefCell::new(<anon_0 as ZeroInitialization>::zero_init()));
            anon_0::d(__u.as_pointer()).write(0_f64);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn swap(this: LvalueRef<Self>, j: LvalueRef<U>) {
        let this = this.as_pointer();
        let j = j.as_pointer();
        let t: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
        ({
            copy_n_1(
                (anon_0::d(field_ptr!(this, anon_0))).reinterpret_cast::<i8>(),
                (::std::mem::size_of::<[i8; 8]>() as u64),
                t.decay(),
            )
        });
        anon_0::d(field_ptr!(this, anon_0)).write((anon_0::d(field_ptr!(j, anon_0)).read()));
        ({
            copy_n_1(
                t.decay(),
                (::std::mem::size_of::<[i8; 8]>() as u64),
                (anon_0::d(field_ptr!(j, anon_0))).reinterpret_cast::<i8>(),
            )
        });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, U::constructor_1());
    object!(b, U::constructor_1());
    anon_0::s(field_ptr!(a.as_pointer(), anon_0)).write(Ptr::alloc({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hey")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    anon_0::d(field_ptr!(b.as_pointer(), anon_0)).write(2.5_f64);
    ({
        U::swap(
            LvalueRef::bind(a.as_pointer()),
            LvalueRef::bind(b.as_pointer()),
        )
    });
    {
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes(
                        (&(*(anon_0::s(field_ptr!(b.as_pointer(), anon_0)).read())
                            .upgrade()
                            .deref())),
                    ))
                });
            };
            {
                let mut __tmp_0 = { (anon_0::d(field_ptr!(a.as_pointer(), anon_0)).read()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_0)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        let __p = (anon_0::s(field_ptr!(b.as_pointer(), anon_0)).read());
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    0
}
pub fn copy_n_1(mut first: Ptr<i8>, mut n: u64, mut out: Ptr<i8>) -> Ptr<i8> {
    {
        let mut i: u64 = 0_u64;
        'loop_: while (i < n) {
            'for_body: {
                out.write((first.read()));
                out.prefix_inc();
                first.prefix_inc();
            }
            i.prefix_inc();
        }
    }
    return out;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
