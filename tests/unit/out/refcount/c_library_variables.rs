extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};

pub fn main() {
    let size: usize = ::std::env::args().map(|arg| arg.len() + 1).sum();
    let args: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0; size].into_boxed_slice()));
    let args_ptr: Ptr<i8> = args.decay();
    let mut off = 0;
    let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(
        ::std::env::args()
            .map(|arg| {
                let ptr = args_ptr.offset(off);
                ptr.write_c_bytes(arg.as_bytes());
                off += arg.len() + 1;
                ptr
            })
            .chain(::std::iter::once(Ptr::null()))
            .collect(),
    ));
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0(::std::env::args().len() as i32, argv.decay()));
}
fn main_0(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    printf!(
        b"%d %d\n",
        {
            let mut __it1 = (libcc2rs::c_program_name(false).read()).to_c_string_iterator();
            let mut __it2 = (elem!(argv, 0).read()).to_c_string_iterator();
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        },
        (({
            let mut __tmp_0 = { libcc2rs::c_program_name(true).read() };
            let __t = ('/' as i32) as i8;
            match (__tmp_0).to_c_string_iterator().position(|__c| __c == __t) {
                Some(__i) => (__tmp_0).offset(__i),
                None => {
                    if __t == 0 {
                        (__tmp_0).offset((__tmp_0).to_c_string_iterator().count())
                    } else {
                        Ptr::null()
                    }
                }
            }
        })
        .is_null()) as i32
    );
    libcc2rs::c_setenv(
        Ptr::<i8>::from_string_literal(b"TZ"),
        Ptr::<i8>::from_string_literal(b"EST5EDT"),
        1,
    );
    {
        tzset_foreign()
    };
    printf!(
        b"%s %s %ld %d\n",
        ((libcc2rs::c_tzname().read())[(0) as usize]).clone(),
        ((libcc2rs::c_tzname().read())[(1) as usize]).clone(),
        libcc2rs::c_timezone().read(),
        libcc2rs::c_daylight().read()
    );
    printf!(
        b"%s %ld %d\n",
        ((libcc2rs::c_tzname().read())[(0) as usize]).clone(),
        libcc2rs::c_timezone().read(),
        libcc2rs::c_daylight().read()
    );
    libcc2rs::math::lgamma(-0.5_f64);
    printf!(b"%d\n", libcc2rs::c_signgam().read());
    printf!(
        b"%d %d\n",
        {
            let mut __a: Ptr<libcc2rs::In6Addr> =
                (libcc2rs::c_in6addr(true)).reinterpret_cast::<libcc2rs::In6Addr>();
            (((elem!((__a).reinterpret_cast::<u32>(), 0).read()) == 0_u32)
                && ((elem!((__a).reinterpret_cast::<u32>(), 1).read()) == 0_u32)
                && ((elem!((__a).reinterpret_cast::<u32>(), 2).read()) == 0_u32)
                && ({ elem!((__a).reinterpret_cast::<u32>(), 3).read() } == {
                    { htonl_foreign(1_u32) }
                })) as i32
        },
        {
            let mut __a: Ptr<libcc2rs::In6Addr> =
                (libcc2rs::c_in6addr(false)).reinterpret_cast::<libcc2rs::In6Addr>();
            (((elem!((__a).reinterpret_cast::<u32>(), 0).read()) == 0_u32)
                && ((elem!((__a).reinterpret_cast::<u32>(), 1).read()) == 0_u32)
                && ((elem!((__a).reinterpret_cast::<u32>(), 2).read()) == 0_u32)
                && ((elem!((__a).reinterpret_cast::<u32>(), 3).read()) == 0_u32)) as i32
        }
    );
    printf!(
        b"%d %d\n",
        ((libcc2rs::c_environ().read()) == (libcc2rs::c_environ().read())) as i32,
        (!((elem!(libcc2rs::c_environ().read(), 0).read()).is_null())) as i32
    );
    printf!(b"%d\n", (libcc2rs::c_single_threaded().read()) as i32);
    0
}
::libcc2rs::foreign_function!(tzset_foreign = tzset() -> ());
::libcc2rs::foreign_function!(htonl_foreign = htonl(a0: u32 , ) -> u32 );
pub fn __cpp2rust_init_globals() {}
