extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn apply_0(mut f: FnPtr<fn(i32) -> i32>, mut x: i32) -> i32 {
    return ({ f.call(x) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d\n",
        ((::std::os::unix::process::parent_id() as i32 > 1) as i32)
    );
    printf!(
        b"%d %d\n",
        ({ getpgid_foreign(-5_i32,) }),
        (((libcc2rs::cpp2rust_errno().read()) == libc::ESRCH) as i32)
    );
    printf!(
        b"%d %d\n",
        libcc2rs::c_access((Ptr::<i8>::from_string_literal(b"/dev/null")), (0)),
        libcc2rs::c_chdir((Ptr::<i8>::from_string_literal(b"/nonexistent")))
    );
    printf!(
        b"%d\n",
        (((libcc2rs::cpp2rust_errno().read()) == libc::ENOENT) as i32)
    );
    printf!(
        b"%d\n",
        ((({ apply_0(FnPtr::<fn(i32) -> i32>::new(getsid_foreign), 0,) }) > 0) as i32)
    );
    printf!(b"%f\n", ({ drem_foreign(7.5_f64, 2_f64,) }));
    printf!(b"%d\n", ((({ nice_foreign(0,) }) >= -20_i32) as i32));
    libcc2rs::cpp2rust_errno().write(0);
    printf!(
        b"%ld\n",
        ({ a64l_foreign(Ptr::<i8>::from_string_literal(b"abc"),) })
    );
    printf!(
        b"%d\n",
        match (Ptr::<i8>::from_string_literal(b"/dev/null"))
            .with_c_os_str(|__path| ::std::fs::remove_dir(__path))
        {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                -1
            }
        }
    );
    printf!(
        b"%d\n",
        (((libcc2rs::cpp2rust_errno().read()) == libc::ENOTDIR) as i32)
    );
    printf!(b"%d %d\n", ({ ffsl_foreign(8_i64,) }), {
        ::std::thread::sleep(::std::time::Duration::from_micros((1_u32) as u64));
        0
    });
    libcc2rs::c_setenv(
        (Ptr::<i8>::from_string_literal(b"X_Y")),
        (Ptr::<i8>::from_string_literal(b"1")),
        (1),
    );
    printf!(b"%s\n", {
        use ::std::os::unix::ffi::OsStrExt;
        match (Ptr::<i8>::from_string_literal(b"X_Y"))
            .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
        {
            Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
            None => Ptr::null(),
        }
    });
    0
}
::libcc2rs::foreign_function!(getpgid_foreign = getpgid(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function!(getsid_foreign = getsid(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function!(drem_foreign = drem(a0: f64 , a1: f64 , ) -> f64 );
::libcc2rs::foreign_function!(nice_foreign = nice(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function!(a64l_foreign = a64l(a0: Ptr< i8 > [libcc2rs::ForeignExtent::String], ) -> i64 );
::libcc2rs::foreign_function!(ffsl_foreign = ffsl(a0: i64 , ) -> i32 );
pub fn __cpp2rust_init_globals() {}
