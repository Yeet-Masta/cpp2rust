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
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(
        b"path/to/a file.txt\0",
    )));
    let mut c: Ptr<i8> = s.decay();
    libcc2rs::c_strchr((s.decay()), ((' ' as i8) as i32)).write(('_' as i8));
    libcc2rs::c_strchr((s.decay()), (('.' as i8) as i32)).write((':' as i8));
    printf!(b"%s %s\n", s.decay(), {
        let __t = (('/' as i8) as i32) as i8;
        match (c).to_c_string_iterator().position(|__c| __c == __t) {
            Some(__i) => (c).offset(__i),
            None => {
                if __t == 0 {
                    (c).offset((c).to_c_string_iterator().count())
                } else {
                    Ptr::null()
                }
            }
        }
    });
    libcc2rs::c_memchr(
        ((s.decay()).to_any()),
        (('f' as i8) as i32),
        (::std::mem::size_of::<[i8; 19]>()),
    )
    .reinterpret_cast::<i8>()
    .write(('F' as i8));
    printf!(
        b"%s %s\n",
        s.decay(),
        {
            let mut __p = ((c).to_any()).reinterpret_cast::<u8>();
            let mut __i: usize = 0;
            loop {
                if __i == (10_usize) {
                    break Ptr::<u8>::null().to_any();
                }
                if __p.read() == (('t' as i8) as i32) as u8 {
                    break __p.to_any();
                }
                __p += 1;
                __i += 1;
            }
        }
        .reinterpret_cast::<i8>()
    );
    libcc2rs::c_memchr(((s.decay()).to_any()), (('F' as i8) as i32), usize::MAX)
        .reinterpret_cast::<i8>()
        .write(('G' as i8));
    printf!(
        b"%s %s\n",
        s.decay(),
        libcc2rs::c_memchr(((c).to_any()), (('o' as i8) as i32), usize::MAX)
            .reinterpret_cast::<i8>()
    );
    libcc2rs::c_strchr((s.decay()), (('/' as i8) as i32)).write(('|' as i8));
    libcc2rs::c_strrchr((s.decay()), (('/' as i8) as i32)).write(('!' as i8));
    printf!(
        b"%s %s %s\n",
        s.decay(),
        libcc2rs::c_strchr(((c).clone()), (('a' as i8) as i32)),
        libcc2rs::c_strrchr(((c).clone()), (('t' as i8) as i32))
    );
    {
        let mut __tmp_0 = { s.decay() };
        let __t = (('t' as i8) as i32) as i8;
        match (__tmp_0)
            .to_c_string_iterator()
            .enumerate()
            .filter(|__e| __e.1 == __t)
            .last()
        {
            Some((__i, _)) => (__tmp_0).offset(__i),
            None => {
                if __t == 0 {
                    (__tmp_0).offset((__tmp_0).to_c_string_iterator().count())
                } else {
                    Ptr::null()
                }
            }
        }
    }
    .write(('T' as i8));
    {
        let mut __p = (s.decay());
        loop {
            let mut __h = __p.to_c_string_iterator();
            if (Ptr::<i8>::from_string_literal(b"to"))
                .to_c_string_iterator()
                .all(|__c| __h.next() == Some(__c))
            {
                break __p;
            }
            if __p.read() == 0 {
                break Ptr::null();
            }
            __p += 1;
        }
    }
    .write(('T' as i8));
    {
        let mut __tmp_1 = { s.decay() };
        match (__tmp_1).to_c_string_iterator().position(|__c| {
            (Ptr::<i8>::from_string_literal(b"!|"))
                .to_c_string_iterator()
                .any(|__r| __r == __c)
        }) {
            Some(__i) => (__tmp_1).offset(__i),
            None => Ptr::null(),
        }
    }
    .write(('-' as i8));
    libcc2rs::c_strcasestr((s.decay()), (Ptr::<i8>::from_string_literal(b"GILE")))
        .write(('g' as i8));
    printf!(
        b"%s %d\n",
        s.decay(),
        (((libcc2rs::c_strchr((s.decay()), (('?' as i8) as i32))).is_null()) as i32)
    );
    {
        let mut __p = ((s.decay()).to_any())
            .reinterpret_cast::<u8>()
            .offset((::std::mem::size_of::<[i8; 19]>()));
        let mut __i: usize = (::std::mem::size_of::<[i8; 19]>());
        loop {
            if __i == 0 {
                break Ptr::<u8>::null().to_any();
            }
            __p -= 1;
            __i -= 1;
            if __p.read() == (('T' as i8) as i32) as u8 {
                break __p.to_any();
            }
        }
    }
    .reinterpret_cast::<i8>()
    .write(('+' as i8));
    libcc2rs::c_strchrnul((s.decay()), (('-' as i8) as i32)).write((' ' as i8));
    printf!(
        b"%s %s\n",
        s.decay(),
        libcc2rs::c_gnu_basename(((c).clone()))
    );
    let w: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::from([
        119 as i32, 105 as i32, 100 as i32, 101 as i32, 32 as i32, 116 as i32, 101 as i32,
        120 as i32, 116 as i32, 0 as i32,
    ])));
    libcc2rs::c_wcschr((w.decay()), (32 as i32)).write((95 as i32));
    libcc2rs::c_wmemchr((w.decay()), (120 as i32), (9_usize)).write((88 as i32));
    printf!(
        b"%ls %d\n",
        w.decay(),
        ((libcc2rs::c_strchr((s.decay()), (0))
            == s.decay()
                .offset(((s.decay()).to_c_string_iterator().count()) as isize)) as i32)
    );
    0
}
pub fn __cpp2rust_init_globals() {}
