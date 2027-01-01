extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn present_2(mut x: i32) -> i32 {
    return x + 1;
}
thread_local!(
    pub static present_var_3: Value<i32> = Rc::new(RefCell::new(4));
);
pub fn call_4(mut f: FnPtr<fn(i32) -> i32>, mut x: i32) -> i32 {
    return if !(f).is_null() {
        { f.call(x) }
    } else {
        -1_i32
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        printf!(b"no missing\n");
    }
    {}
    {
        printf!(b"no missing2\n");
    }
    {
        printf!(b"no var\n");
    }
    {
        printf!(b"no arr\n");
    }
    if FnPtr::<fn(i32) -> i32>::new(present_2) != FnPtr::<fn(i32) -> i32>::null() {
        printf!(b"%d\n", { present_2(1,) });
    }
    if !((present_var_3.with(|v| v.as_pointer())).is_null()) {
        printf!(b"%d\n", present_var_3.with(|rc| *rc.borrow()));
    }
    {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"puts")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    {
        printf!(b"no pragma\n");
    }
    let mut f: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::null();
    printf!(
        b"%d %d %d\n",
        ((f).is_null()) as i32,
        { call_4(FnPtr::<fn(i32) -> i32>::null(), 3,) },
        { call_4(FnPtr::<fn(i32) -> i32>::new(present_2), 3,) }
    );
    f = if !(FnPtr::<fn(i32) -> i32>::null()).is_null() {
        FnPtr::<fn(i32) -> i32>::null()
    } else {
        FnPtr::<fn(i32) -> i32>::new(present_2)
    };
    printf!(b"%d\n", { f.call(5,) });
    return if (FnPtr::<fn(Ptr<i8>) -> AnyPtr>::null() == FnPtr::<fn(Ptr<i8>) -> AnyPtr>::null())
        && (!((f).is_null()))
    {
        0
    } else {
        1
    };
}
pub fn puts_pointer_5(mut arg0: Ptr<i8>) -> i32 {
    return {
        let mut __bytes = (arg0).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn __cpp2rust_init_globals() {
    let _ = present_var_3.with(|_| ());
}
