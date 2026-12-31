extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<::libc::time_t> = Rc::new(RefCell::new((1000000000 as ::libc::time_t)));
    let mut g: Ptr<libcc2rs::Tm> = libcc2rs::c_gmtime((t.as_pointer()));
    printf!(
        b"%d-%d-%d %d:%d:%d %d %d\n",
        (g.with(|__s| __s.tm_year) + 1900),
        (g.with(|__s| __s.tm_mon) + 1),
        g.with(|__s| __s.tm_mday),
        g.with(|__s| __s.tm_hour),
        g.with(|__s| __s.tm_min),
        g.with(|__s| __s.tm_sec),
        g.with(|__s| __s.tm_wday),
        g.with(|__s| __s.tm_yday)
    );
    printf!(b"%s", libcc2rs::c_asctime(((g).clone())));
    let a: Value<libcc2rs::Tm> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::Tm = Default::default();
            __record.tm_mday = 40;
            __record.tm_mon = 13;
            __record.tm_year = 100;
            __record
        }),
    ));
    let mut m: ::libc::time_t = libcc2rs::c_timegm((a.as_pointer()));
    printf!(
        b"%ld %d %d %d\n",
        (m as i64),
        { (*a.borrow()).tm_year },
        { (*a.borrow()).tm_mon },
        { (*a.borrow()).tm_mday }
    );
    let b: Value<libcc2rs::Tm> = Rc::new(RefCell::new(Default::default()));
    let mut end: Ptr<i8> = libcc2rs::c_strptime(
        (Ptr::<i8>::from_string_literal(b"2024-02-29 rest")),
        (Ptr::<i8>::from_string_literal(b"%Y-%m-%d")),
        (b.as_pointer()),
    );
    printf!(
        b"%d %d %d [%s]\n",
        { (*b.borrow()).tm_year },
        { (*b.borrow()).tm_mon },
        { (*b.borrow()).tm_mday },
        (end).clone()
    );
    (*b.borrow_mut()).tm_isdst = -1_i32;
    let loc: Value<::libc::time_t> = Rc::new(RefCell::new(libcc2rs::c_mktime((b.as_pointer()))));
    let mut back: Ptr<libcc2rs::Tm> = libcc2rs::c_localtime((loc.as_pointer()));
    printf!(
        b"%d %g %d\n",
        back.with(|__s| __s.tm_mday),
        ({ ((*loc.borrow()) + (5 as ::libc::time_t)) }) as f64 - ({ (*loc.borrow()) }) as f64,
        ((libcc2rs::c_api::clock() >= 0_i64) as i32)
    );
    printf!(b"%s", libcc2rs::c_ctime((t.as_pointer())));
    let w: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..32).map(|_| 0_i32).collect::<Box<[i32]>>()));
    libcc2rs::c_wcscpy(
        (w.decay()),
        (Ptr::<i32>::from_string_literal(&[
            104 as i32, 101 as i32, 108 as i32, 108 as i32, 111 as i32, 0 as i32,
        ])),
    );
    libcc2rs::c_wcscat(
        (w.decay()),
        (Ptr::<i32>::from_string_literal(&[
            32 as i32, 119 as i32, 111 as i32, 114 as i32, 108 as i32, 100 as i32, 0 as i32,
        ])),
    );
    printf!(
        b"%d %d %d\n",
        ((libcc2rs::wide(&(w.decay())).len()) as i32),
        ((libcc2rs::c_wcscmp(
            (w.decay()),
            (Ptr::<i32>::from_string_literal(&[
                104 as i32, 101 as i32, 108 as i32, 108 as i32, 111 as i32, 0 as i32,
            ]))
        ) > 0) as i32),
        libcc2rs::c_wcsncmp(
            (w.decay()),
            (Ptr::<i32>::from_string_literal(&[
                104 as i32, 101 as i32, 108 as i32, 112 as i32, 0 as i32,
            ])),
            (3_usize)
        )
    );
    printf!(
        b"%d %d %d\n",
        (((libcc2rs::c_wcschr((w.decay()), (111 as i32)) - w.decay()) as i64) as i32),
        (((libcc2rs::c_wcsrchr((w.decay()), (111 as i32)) - w.decay()) as i64) as i32),
        (((libcc2rs::c_wcsstr(
            (w.decay()),
            (Ptr::<i32>::from_string_literal(&[119 as i32, 111 as i32, 114 as i32, 0 as i32,]))
        ) - w.decay()) as i64) as i32)
    );
    libcc2rs::c_wcsncpy(
        (w.decay()),
        (Ptr::<i32>::from_string_literal(&[97 as i32, 98 as i32, 0 as i32])),
        (4_usize),
    );
    printf!(
        b"%d %d\n",
        (*w.borrow())[(3) as usize],
        (*w.borrow())[(4) as usize]
    );
    libcc2rs::c_wmemset((w.decay()), (120 as i32), (3_usize));
    libcc2rs::c_wmemcpy(
        (w.decay().offset((1) as isize)),
        (Ptr::<i32>::from_string_literal(&[121 as i32, 122 as i32, 0 as i32])),
        (2_usize),
    );
    printf!(
        b"%lc%lc%lc %d %d\n",
        (*w.borrow())[(0) as usize],
        (*w.borrow())[(1) as usize],
        (*w.borrow())[(2) as usize],
        libcc2rs::c_wmemcmp(
            (w.decay()),
            (Ptr::<i32>::from_string_literal(&[120 as i32, 121 as i32, 0 as i32,])),
            (2_usize)
        ),
        ((libcc2rs::c_wmemchr((w.decay()), (122 as i32), (4_usize))
            == w.decay().offset((2) as isize)) as i32)
    );
    let e: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
    let mut n: i64 = libcc2rs::c_wcstol(
        (Ptr::<i32>::from_string_literal(&[
            32 as i32, 32 as i32, 45 as i32, 52 as i32, 50 as i32, 32 as i32, 116 as i32,
            97 as i32, 105 as i32, 108 as i32, 0 as i32,
        ])),
        (e.as_pointer()),
        (10),
    );
    printf!(
        b"%ld %d %g\n",
        n,
        { ((libcc2rs::wide(&(*e.borrow())).len()) as i32) },
        libcc2rs::c_wcstod(
            (Ptr::<i32>::from_string_literal(&[49 as i32, 46 as i32, 53 as i32, 0 as i32,])),
            (Ptr::<Ptr<i32>>::null())
        )
    );
    printf!(
        b"%d %d %d\n",
        (!(!(libcc2rs::ctype::iswalpha(((97 as i32) as u32)) != 0)) as i32),
        (!(!(libcc2rs::ctype::iswspace(((97 as i32) as u32)) != 0)) as i32),
        libcc2rs::ctype::towupper(((98 as i32) as u32))
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
