extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct trait_struct {
    #[offset(0)]
    pub fn_: i32,
    #[offset(4)]
    pub impl_: i32,
    #[offset(8)]
    pub match_: i32,
}
thread_local!(
    pub static cut_0: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"abcdef")));
);
thread_local!(
    pub static calls_1: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn count_2() -> i32 {
    return *(*calls_1.with(Value::clone).borrow_mut()).prefix_inc();
}
pub fn find_3(mut values: Ptr<i32>, mut n: i32, mut wanted: i32) -> i32 {
    return {
        let mut __value = 0_i32;
        let i: Value<i32> = Rc::new(RefCell::new(0_i32));
        let found: Value<i32> = Rc::new(RefCell::new(0_i32));
        goto_block!({
            '__entry: {
                *i.borrow_mut() = 0;
                *found.borrow_mut() = -1_i32;
            }
            'again: {
                if (*i.borrow()) < n {
                    if { elem!(values, { *i.borrow() }).read() } == { wanted } {
                        (*found.borrow_mut()) = *i.borrow();
                        goto!('done);
                    }
                    (*i.borrow_mut()).postfix_inc();
                    goto!('again);
                }
            }
            'done: {
                __value = *found.borrow();
            }
        });
        __value
    };
}
pub fn multiply_4(
    mut a: ::libcc2rs::Complex<i32>,
    mut b: ::libcc2rs::Complex<i32>,
) -> ::libcc2rs::Complex<i32> {
    return a * b;
}
pub fn old_5(mut a: i32, mut b: i8) -> i32 {
    return a + (b as i32);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut self_: trait_struct = trait_struct {
        fn_: 1,
        impl_: 2,
        match_: 3,
    };
    let mut type_: i32 = self_.fn_ + self_.impl_;
    let mut mod_: i32 = self_.match_;
    printf!(b"%d %d %d\n", type_, mod_, ((type_) * 10) + (mod_));
    printf!(b"%.3s\n", cut_0.with(|v| v.decay()));
    let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([4, 8, 15, 16])));
    printf!(b"%d %d\n", { find_3(values.decay(), 4, 15,) }, {
        find_3(values.decay(), 4, 5)
    });
    let mut z: ::libcc2rs::Complex<i32> = {
        multiply_4(
            <::libcc2rs::Complex<i32> as ::libcc2rs::CastFrom<i32>>::cast_from(1)
                + ::libcc2rs::Complex::new(0 as i32, 2),
            <::libcc2rs::Complex<i32> as ::libcc2rs::CastFrom<i32>>::cast_from(3)
                - ::libcc2rs::Complex::new(0 as i32, 1),
        )
    };
    printf!(b"%d %d\n", (z).re, (z).im);
    if (({ count_2() }) != 0) || (true) {
        {
            count_2()
        };
    }
    if {
        {
            count_2()
        };
        0_i32
    } != 0
    {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"never")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    printf!(b"%d\n", calls_1.with(|rc| *rc.borrow()));
    let unused: Value<i32> = Rc::new(RefCell::new(3));
    ::libcc2rs::atomic_fence();
    ::libcc2rs::atomic_fence();
    printf!(b"%d %d\n", { *unused.borrow() }, {
        old_5(1, ('a' as i32) as i8)
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = cut_0.with(|_| ());
    let _ = calls_1.with(|_| ());
}
