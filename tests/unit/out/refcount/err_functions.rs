extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn print_0(mut f: FnPtr<fn(Ptr<i8>, Box<[VaArg]>)>) {
    ({
        f.call(
            Ptr::<i8>::from_string_literal(b"%s %d"),
            Box::new([
                (Ptr::<i8>::from_string_literal(b"message")).into(),
                (3).into(),
            ]),
        )
    });
}
pub fn to_list_1(format: Ptr<i8>, __args: Box<[VaArg]>) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let format: Value<Ptr<i8>> = Rc::new(RefCell::new(format));
    let list: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*list.borrow_mut()) = __args.decay();
    libcc2rs::c_warnx(
        ({ (*format.borrow()).clone() }),
        ({ (*list.borrow()).clone() }),
    );
}
pub fn show_2(mut fd: i32) {
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..256).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut size: isize = {
        let mut __tmp_0 = { (text.decay()).to_any() };
        match FdRegistry::with_fd((fd), |__fd| {
            (__tmp_0).reinterpret_cast::<u8>().with_slice_mut(
                ((::std::mem::size_of::<[i8; 256]>() as usize).wrapping_sub(1_usize)),
                |__buf| nix::unistd::read(__fd, __buf),
            )
        }) {
            Ok(__n) => __n as isize,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    (*text.borrow_mut())[(size) as usize] = (('\0' as i32) as i8);
    printf!(b"%s", {
        let mut __tmp_1 = { text.decay() };
        let __t = (':' as i32) as i8;
        match (__tmp_1).to_c_string_iterator().position(|__c| __c == __t) {
            Some(__i) => (__tmp_1).offset(__i),
            None => {
                if __t == 0 {
                    (__tmp_1).offset((__tmp_1).to_c_string_iterator().count())
                } else {
                    Ptr::null()
                }
            }
        }
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let fds: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    if (({
        let mut __tmp_2 = { fds.decay() };
        match nix::unistd::pipe() {
            Ok((__r, __w)) => {
                (__tmp_2).write(FdRegistry::register(__r));
                elem!((__tmp_2), 1).write(FdRegistry::register(__w));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0)
        || (libcc2rs::c_dup2(({ (*fds.borrow())[(1) as usize] }), (2)) < 0))
    {
        return 1;
    }
    ({ print_0(FnPtr::<fn(Ptr<i8>, Box<[VaArg]>)>::new(warnx_pointer_3)) });
    libcc2rs::c_fflush((libcc2rs::c_stderr()));
    ({ show_2({ (*fds.borrow())[(0) as usize] }) });
    libcc2rs::cpp2rust_errno().write(libc::ENOENT);
    ({ print_0(FnPtr::<fn(Ptr<i8>, Box<[VaArg]>)>::new(warn_pointer_4)) });
    ({ show_2({ (*fds.borrow())[(0) as usize] }) });
    libcc2rs::cpp2rust_errno().write(libc::EACCES);
    libcc2rs::c_warn((Ptr::<i8>::null()), Box::<[VaArg]>::from([]).iter());
    ({ show_2({ (*fds.borrow())[(0) as usize] }) });
    ({ print_0(FnPtr::<fn(Ptr<i8>, Box<[VaArg]>)>::new(to_list_1)) });
    ({ show_2({ (*fds.borrow())[(0) as usize] }) });
    {
        libcc2rs::c_warnx(
            (Ptr::<i8>::from_string_literal(b"exit %c")),
            Box::<[VaArg]>::from([('x' as i32).into()]).iter(),
        );
        libcc2rs::cpp2rust_exit((0));
    };
    0
}
pub fn warnx_pointer_3(arg0: Ptr<i8>, __args: Box<[VaArg]>) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let arg0: Value<Ptr<i8>> = Rc::new(RefCell::new(arg0));
    let list: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*list.borrow_mut()) = __args.decay();
    libcc2rs::c_warnx(
        ({ (*arg0.borrow()).clone() }),
        ({ (*list.borrow()).clone() }),
    );
    return;
}
pub fn warn_pointer_4(arg0: Ptr<i8>, __args: Box<[VaArg]>) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let arg0: Value<Ptr<i8>> = Rc::new(RefCell::new(arg0));
    let list: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*list.borrow_mut()) = __args.decay();
    libcc2rs::c_warn(
        ({ (*arg0.borrow()).clone() }),
        ({ (*list.borrow()).clone() }),
    );
    return;
}
pub fn __cpp2rust_init_globals() {}
