extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct S {
    #[offset(0)]
    #[byte_size(4)]
    pub refs: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<S>,
    #[offset(16)]
    #[byte_size(1)]
    pub on: bool,
}
thread_local!(
    pub static small_0: Value<u8> = Rc::new(RefCell::new(250_u8));
);
thread_local!(
    pub static arr_1: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])));
);
thread_local!(
    pub static d_2: Value<f64> = Rc::new(RefCell::new(1.5_f64));
);
thread_local!(
    pub static total_3: Value<i64> = Rc::new(RefCell::new(3_i64));
);
pub fn get_4(mut p: Ptr<i32>) -> i32 {
    return (::libcc2rs::atomic_load((p).clone()) + ::libcc2rs::atomic_load((p).clone()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let __p = small_0.with(|v| v.as_pointer());
        let __a = 10;
        ::libcc2rs::atomic_update(__p, |__v: u8| ((__v as i32) + __a) as u8);
    };
    printf!(
        b"%d\n",
        (::libcc2rs::atomic_load(small_0.with(|v| v.as_pointer())) as i32)
    );
    {
        let __p = small_0.with(|v| v.as_pointer());
        let __a = 1 as u8;
        ::libcc2rs::atomic_update(__p, |__v: u8| __v.wrapping_sub(__a));
    };
    {
        let __p = small_0.with(|v| v.as_pointer());
        let __a = 1 as u8;
        ::libcc2rs::atomic_update(__p, |__v: u8| __v.wrapping_sub(__a));
    };
    printf!(
        b"%d ",
        (::libcc2rs::atomic_load(small_0.with(|v| v.as_pointer())) as i32)
    );
    printf!(
        b"%d\n",
        ({
            let __p = small_0.with(|v| v.as_pointer());
            let __a = 1 as u8;
            ::libcc2rs::atomic_update(__p, |__v: u8| __v.wrapping_add(__a)).0
        } as i32)
    );
    {
        let __p = d_2.with(|v| v.as_pointer());
        let __a = 3_f64;
        ::libcc2rs::atomic_update(__p, |__v: f64| __v * __a);
    };
    {
        let __p = d_2.with(|v| v.as_pointer());
        let __a = 0.5_f64;
        ::libcc2rs::atomic_update(__p, |__v: f64| __v - __a);
    };
    printf!(
        b"%g\n",
        ::libcc2rs::atomic_load(d_2.with(|v| v.as_pointer()))
    );
    let s: Value<S> = Rc::new(RefCell::new(S {
        refs: 1_i32,
        next: Ptr::<S>::null(),
        on: false,
    }));
    let t: Value<S> = <Value<S>>::default();
    (field_ptr!(t.as_pointer(), refs)).write(5);
    (field_ptr!(t.as_pointer(), next)).write((s.as_pointer()));
    ::libcc2rs::atomic_store(field_ptr!(t.as_pointer(), on), true);
    ::libcc2rs::atomic_store(field_ptr!(s.as_pointer(), next), (t.as_pointer()));
    printf!(
        b"%d %d %d\n",
        ::libcc2rs::atomic_load(field_ptr!(
            ::libcc2rs::atomic_load(field_ptr!(s.as_pointer(), next)),
            refs
        )),
        {
            let __p = (field_ptr!(t.as_pointer(), refs));
            let __a = 1;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_sub(__a)).0
        },
        ((((::libcc2rs::atomic_load(field_ptr!(t.as_pointer(), on)) as i32) != 0)
            && (!(::libcc2rs::atomic_load(field_ptr!(s.as_pointer(), on))))) as i32)
    );
    let mut k: i32 = ({
        let __a = 9_i32;
        ::libcc2rs::atomic_store(field_ptr!(s.as_pointer(), refs), __a.clone());
        __a
    });
    {
        let __p = field_ptr!(s.as_pointer(), refs);
        let __a = 2;
        ::libcc2rs::atomic_update(__p, |__v: i32| __v << __a);
    };
    {
        let __p = field_ptr!(s.as_pointer(), refs);
        let __a = 3;
        ::libcc2rs::atomic_update(__p, |__v: i32| __v | __a);
    };
    {
        let __p = field_ptr!(s.as_pointer(), refs);
        let __a = 10;
        ::libcc2rs::atomic_update(__p, |__v: i32| __v % __a);
    };
    printf!(
        b"%d %d %d\n",
        k,
        ::libcc2rs::atomic_load(field_ptr!(s.as_pointer(), refs)),
        ({ get_4((field_ptr!(t.as_pointer(), refs)),) })
    );
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new(arr_1.with(|v| v.decay())));
    {
        let __p = p.as_pointer();
        let __a = 1_isize;
        ::libcc2rs::atomic_update(__p, |__v: Ptr<i32>| __v.offset((__a as isize) / 1));
    };
    {
        let __p = p.as_pointer();
        let __a = 1_isize;
        ::libcc2rs::atomic_update(__p, |__v: Ptr<i32>| __v.offset((__a as isize) / 1));
    };
    {
        let __p = p.as_pointer();
        let __a = 1_isize;
        ::libcc2rs::atomic_update(__p, |__v: Ptr<i32>| __v.offset((__a as isize) / 1));
    };
    printf!(b"%d ", (::libcc2rs::atomic_load(p.as_pointer()).read()));
    {
        let __p = p.as_pointer();
        let __a = 1_isize;
        ::libcc2rs::atomic_update(__p, |__v: Ptr<i32>| __v.offset(-(__a as isize) / 1));
    };
    printf!(
        b"%d %d\n",
        (::libcc2rs::atomic_load(p.as_pointer()).read()),
        ({
            let __p = (p.as_pointer());
            let __a = 1_i64;
            ::libcc2rs::atomic_update(__p, |__v: Ptr<i32>| __v.offset((__a as isize) / 1)).0
        }
        .read())
    );
    {
        let __p = total_3.with(|v| v.as_pointer());
        let __a = 2_i64;
        ::libcc2rs::atomic_update(__p, |__v: i64| __v / __a);
    };
    ::libcc2rs::atomic_store(
        total_3.with(|v| v.as_pointer()),
        (::libcc2rs::atomic_load(total_3.with(|v| v.as_pointer()))
            + (::libcc2rs::atomic_load(small_0.with(|v| v.as_pointer())) as i64)),
    );
    printf!(
        b"%ld\n",
        ::libcc2rs::atomic_load(total_3.with(|v| v.as_pointer()))
    );
    let f: Value<bool> = Rc::new(RefCell::new(false));
    'loop_: while ::libcc2rs::atomic_exchange((f.as_pointer()), true) {}
    ::libcc2rs::atomic_store((f.as_pointer()), false);
    if !(::libcc2rs::atomic_exchange((f.as_pointer()), true)) {
        printf!(b"ok\n");
    }
    let e: Value<i32> = Rc::new(RefCell::new(1));
    'loop_: while !(::libcc2rs::atomic_compare_exchange(
        (field_ptr!(s.as_pointer(), refs)),
        (e.as_pointer()),
        { ((*e.borrow()) + 1) },
        |__a, __b| __a == __b,
    )) {}
    printf!(
        b"%d\n",
        ::libcc2rs::atomic_load(field_ptr!(s.as_pointer(), refs))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = small_0.with(|_| ());
    let _ = arr_1.with(|_| ());
    let _ = d_2.with(|_| ());
    let _ = total_3.with(|_| ());
}
