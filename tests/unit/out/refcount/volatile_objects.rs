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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct D {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
    #[offset(8)]
    #[bits(64, 5)]
    pub bits: i32,
}
impl D {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ::libcc2rs::VolatileAccess::new().get({ field!(this, b).read() });
    }
    pub fn set(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        {
            let __rhs = ::std::hint::black_box(x);
            let __access = ::libcc2rs::VolatileAccess::new();
            field!(this, b).write(__rhs)
        };
    }
}
pub fn load_0(x: LvalueRef<Const<Volatile<i32>>>) -> i32 {
    let x = x.const_cast();
    return ::libcc2rs::VolatileAccess::new().get({ (x.read()) });
}
pub fn store_1(x: LvalueRef<Volatile<f64>>, mut v: f64) {
    let x = x.as_pointer();
    {
        let __rhs = ::std::hint::black_box(v);
        let __access = ::libcc2rs::VolatileAccess::new();
        x.write(__rhs)
    };
}
pub type E = i32;
pub const E_A: E = 0;
pub const E_B: E = 1;
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<i32> = Rc::new(RefCell::new(1));
    let w: Value<i32> = Rc::new(RefCell::new(0_i32));
    let mut a: i32 = (::libcc2rs::VolatileAccess::new().get({
        ({
            let __access = ::libcc2rs::VolatileAccess::new();
            (*v.borrow_mut()) = 4;
            (*v.borrow())
        })
    }) + 1);
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        (match ({ 5 }, w.as_pointer()) {
            (__tmp_1, __tmp_0) => {
                __tmp_0.write(__tmp_1);
                __tmp_0
            }
        })
        .write(6)
    };
    ::libcc2rs::VolatileAccess::new().get({
        (match ({ 2 }, v.as_pointer()) {
            (__tmp_3, __tmp_2) => {
                __tmp_2.with_mut(|__v| *__v = (*__v) + __tmp_3);
                __tmp_2
            }
        })
        .with_mut(|__v| {
            __v.prefix_inc();
        });
    });
    let mut b: i32 = ::libcc2rs::VolatileAccess::new().get({
        {
            let __rhs =
                ::std::hint::black_box(::libcc2rs::VolatileAccess::new().get({ (*v.borrow()) }));
            let __access = ::libcc2rs::VolatileAccess::new();
            (*w.borrow_mut()) = __rhs;
            (*w.borrow())
        }
    });
    let r: Ptr<i32> = v.as_pointer();
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        { r.with_mut(|__v| *__v = *__v * 3) }
    };
    printf!(
        b"%d %d %d %d\n",
        a,
        b,
        ::libcc2rs::VolatileAccess::new().get({ (*v.borrow()) }),
        ::libcc2rs::VolatileAccess::new().get({ (*w.borrow()) })
    );
    let d: Value<D> = Rc::new(RefCell::new(D {
        a: 1,
        b: 2,
        bits: 3,
    }));
    let q: Ptr<D> = d.as_pointer();
    ({ D::set(LvalueRef::bind((q).clone()), 9) });
    ::libcc2rs::VolatileAccess::new().get({
        field!(q, a).with_mut(|__v| __v.postfix_inc());
    });
    {
        match ({ 7 }, &(q)) {
            (__tmp_4, __tmp_5) => __tmp_5.with_mut(|__tmp_5| {
                (*__tmp_5).bits = (((__tmp_4) << 27) >> 27);
            }),
        }
    };
    {
        match ({ 2 }, &(q)) {
            (__tmp_6, __tmp_7) => __tmp_7.with_mut(|__tmp_7| {
                (*__tmp_7).bits = ((((*__tmp_7).bits + __tmp_6) << 27) >> 27);
            }),
        }
    };
    printf!(
        b"%d %d %d %d\n",
        ({ D::get(LvalueRef::bind((q).clone()),) }),
        ::libcc2rs::VolatileAccess::new().get({ field!(q, a).read() }),
        { (*d.borrow()).bits },
        ({ load_0(LvalueRef::bind(field_ptr!(d.as_pointer(), a)),) })
    );
    let x: Value<f64> = Rc::new(RefCell::new(0_f64));
    ({ store_1(LvalueRef::bind(x.as_pointer()), 2.5_f64) });
    {
        let __rhs = ::std::hint::black_box(
            (::libcc2rs::VolatileAccess::new().get({ (*x.borrow()) }) + 1_f64),
        );
        let __access = ::libcc2rs::VolatileAccess::new();
        (*x.borrow_mut()) = __rhs
    };
    let mut e: E = E_A;
    e = E_B;
    let mut k: i64 = 5_i64;
    let mut arr: [i8; 3] = [('a' as i8), ('b' as i8), 0_i8];
    arr[(1) as usize].postfix_inc();
    {
        let mut i: i32 = 0;
        'loop_: while (::std::hint::black_box(i) < 3) {
            'for_body: {
                printf!(
                    b"%d",
                    (::std::hint::black_box(arr[(::std::hint::black_box(i)) as usize]) as i32)
                );
            }
            i = ::std::hint::black_box((::std::hint::black_box(i) + 1));
        }
    }
    let n: Value<i32> = Rc::new(RefCell::new(3));
    let mut p: Ptr<i32> = ::std::hint::black_box((n.as_pointer()));
    {
        let __rhs = ::std::hint::black_box(
            (::libcc2rs::VolatileAccess::new()
                .get({ (::std::hint::black_box((p).clone()).read()) })
                + 1),
        );
        let __access = ::libcc2rs::VolatileAccess::new();
        ::std::hint::black_box((p).clone()).write(__rhs)
    };
    p = ::std::hint::black_box((v.as_pointer()));
    let mut same: bool = ({ ::std::hint::black_box((p).clone()) } == { (v.as_pointer()) });
    printf!(
        b" %g %d %ld %d %d %d\n",
        ::libcc2rs::VolatileAccess::new().get({ (*x.borrow()) }),
        ((::std::hint::black_box(e) == E_B) as i32),
        ::std::hint::black_box(k),
        (*n.borrow()),
        ::libcc2rs::VolatileAccess::new().get({ (::std::hint::black_box((p).clone()).read()) }),
        (same as i32)
    );
    let mut t: bool = false;
    if !(::std::hint::black_box(t)) {
        t = true;
    }
    'loop_: while ::std::hint::black_box(t) {
        t = false;
    }
    let l: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let v: Ptr<i32> = v.as_pointer();
        },
        || -> i32 {
            return ::libcc2rs::VolatileAccess::new().get({ (v.read()) });
        }
    )));
    let mut c: i32 = ::libcc2rs::VolatileAccess::new().get({
        if (({ (*l.borrow()).call() }) != 0) {
            (*v.borrow())
        } else {
            (*w.borrow())
        }
    });
    printf!(b"%d %d\n", if ::std::hint::black_box(t) { 1 } else { 0 }, c);
    0
}
pub fn __cpp2rust_init_globals() {}
