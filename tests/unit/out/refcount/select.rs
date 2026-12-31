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
    let fds: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    assert!(
        ({
            let mut __tmp_0 = { fds.decay() };
            match nix::unistd::pipe() {
                Ok((__r, __w)) => {
                    (__tmp_0).write(FdRegistry::register(__r));
                    elem!((__tmp_0), 1).write(FdRegistry::register(__w));
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 0)
    );
    let rset: Value<CFdSet> = Rc::new(RefCell::new(Default::default()));
    (rset.as_pointer()).with_mut(|__s| __s.zero());
    {
        let mut __tmp_1 = { (*fds.borrow())[(0) as usize] };
        (rset.as_pointer()).with_mut(|__s| __s.set((__tmp_1)));
    };
    let tv: Value<libcc2rs::Timeval> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_2 = { (tv.as_pointer()).to_any() };
        (__tmp_2).memset((0) as u8, (16usize));
        ((__tmp_2).clone())
    };
    (*tv.borrow_mut()).tv_sec = (0 as ::libc::time_t);
    assert!(
        (libcc2rs::c_select(
            ({ ((*fds.borrow())[(0) as usize] + 1) }),
            [
                (rset.as_pointer()),
                (Ptr::<CFdSet>::null()),
                (Ptr::<CFdSet>::null())
            ],
            (tv.as_pointer())
        ) == 0)
    );
    assert!(
        ({
            !({
                let mut __tmp_3 = { (*fds.borrow())[(0) as usize] };
                if (rset.as_pointer()).with(|__s| __s.isset((__tmp_3))) {
                    1
                } else {
                    0
                }
            } != 0)
        })
    );
    assert!(
        (libcc2rs::c_write(
            ({ (*fds.borrow())[(1) as usize] }),
            ((Ptr::<i8>::from_string_literal(b"x")).to_any()),
            (1_usize)
        ) == 1_isize)
    );
    (rset.as_pointer()).with_mut(|__s| __s.zero());
    {
        let mut __tmp_4 = { (*fds.borrow())[(0) as usize] };
        (rset.as_pointer()).with_mut(|__s| __s.set((__tmp_4)));
    };
    (*tv.borrow_mut()).tv_sec = (1 as ::libc::time_t);
    assert!(
        (libcc2rs::c_select(
            ({ ((*fds.borrow())[(0) as usize] + 1) }),
            [
                (rset.as_pointer()),
                (Ptr::<CFdSet>::null()),
                (Ptr::<CFdSet>::null())
            ],
            (tv.as_pointer())
        ) == 1)
    );
    assert!(
        ({
            ({
                let mut __tmp_5 = { (*fds.borrow())[(0) as usize] };
                if (rset.as_pointer()).with(|__s| __s.isset((__tmp_5))) {
                    1
                } else {
                    0
                }
            } != 0)
        })
    );
    assert!((FdRegistry::close(({ (*fds.borrow())[(0) as usize] })) == 0));
    assert!((FdRegistry::close(({ (*fds.borrow())[(1) as usize] })) == 0));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
