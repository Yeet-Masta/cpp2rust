extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn find_end_0(mut s: Ptr<i8>, mut end: Ptr<i8>) -> Ptr<i8> {
    if !(!(end).is_null()) {
        end = <Ptr<i8>>::from_int((-1_i32) as usize);
    }
    'loop_: while (({ (s).clone() } < { (end).clone() })
        && (((s.read()) as i32) != 0)
        && ((((elem!(s, 0).read()) as i32) != ('#' as i32))
            || (((elem!(s, 1).read()) as i32) != ('#' as i32))))
    {
        s.postfix_inc();
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_0 = { buf.decay() };
        let mut __s = (Ptr::<i8>::from_string_literal(b"local##id")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_0).write_c_bytes(&__s);
        ((__tmp_0).clone())
    };
    printf!(
        b"%td %td %td\n",
        if ((({
            find_end_0(
                Ptr::<i8>::from_string_literal(b"name##id"),
                Ptr::<i8>::null(),
            )
        }) - (AnyPtr::default()).reinterpret_cast::<i8>()) as i64
            > 0_i64)
        {
            1_isize
        } else {
            (0 as isize)
        },
        (({ find_end_0(buf.decay(), Ptr::<i8>::null(),) }) - buf.decay()) as i64,
        (({ find_end_0(buf.decay(), buf.decay().offset((3) as isize),) }) - buf.decay()) as i64
    );
    printf!(
        b"%d %d\n",
        ((<Ptr<i8>>::from_int((1) as usize) < buf.decay()) as i32),
        ((buf.decay() < <Ptr<i8>>::from_int((-1_i32) as usize)) as i32)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
