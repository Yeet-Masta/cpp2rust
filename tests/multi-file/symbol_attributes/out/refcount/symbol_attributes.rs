extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %d %s\n",
        ({ hook_2(1,) }),
        level_0.with(|rc| *rc.borrow()),
        ({ name_3() })
    );
    printf!(
        b"%d %d\n",
        ({ new_impl_4(4,) }),
        (*(*counter_1.with(Value::clone).borrow_mut()).prefix_inc())
    );
    if !(FnPtr::<fn(i32) -> i32>::new(plugin_5)).is_null() {
        printf!(b"plugin %d\n", ({ plugin_5(1,) }));
    }
    {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"no plugin2")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => 0,
                false => -1,
            }
        };
    }
    printf!(b"%d\n", ((({ fast_6(3,) }) > 0) as i32));
    if !(FnPtr::<fn(i32) -> i32>::new(in_b_7)).is_null() {
        printf!(b"late %d\n", ({ in_b_7(1,) }));
    }
    0
}
pub fn hook_2(mut x: i32) -> i32 {
    return (x * 10);
}
thread_local!(
    pub static level_0: Value<i32> = Rc::new(RefCell::new(7));
);
pub fn name_3() -> Ptr<i8> {
    return Ptr::<i8>::from_string_literal(b"strong");
}
pub fn new_impl_4(mut x: i32) -> i32 {
    return (x + 1000);
}
pub fn in_b_7(mut x: i32) -> i32 {
    return (x + 5);
}
thread_local!(
    pub static counter_1: Value<i32> = Rc::new(RefCell::new(41));
);
pub fn plugin_5(mut x: i32) -> i32 {
    return (x - 1);
}
pub fn fast_6(mut x: i32) -> i32 {
    if ((::std::arch::is_x86_feature_detected!("avx2")) as bool) {
        return ({ fast_avx2_8(x) });
    }
    {
        return x;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn fast_avx2_8(mut x: i32) -> i32 {
    return (x + counter_1.with(|rc| *rc.borrow()));
}
pub fn __cpp2rust_init_globals() {
    let _ = level_0.with(|_| ());
    let _ = counter_1.with(|_| ());
}
