extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static table_0: Value<Box<[FnPtr<fn() -> i32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            FnPtr::<fn() -> i32>::new(getppid_pointer_1),
            FnPtr::<fn() -> i32>::new(getpid_pointer_2),
            FnPtr::<fn() -> i32>::new(getppid_pointer_1),
        ])));
);
pub fn choose_3(mut parent: i32) -> FnPtr<fn() -> i32> {
    return if (parent != 0) {
        FnPtr::<fn() -> i32>::new(getppid_pointer_1)
    } else {
        FnPtr::<fn() -> i32>::new(getpid_pointer_2)
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %d %d\n",
        ((({
            let __idx0 = (0) as usize;
            table_0.with(|rc| rc.borrow()[__idx0].clone())
        }) == ({
            let __idx0 = (2) as usize;
            table_0.with(|rc| rc.borrow()[__idx0].clone())
        })) as i32),
        ((({
            let __idx0 = (0) as usize;
            table_0.with(|rc| rc.borrow()[__idx0].clone())
        }) == ({
            let __idx0 = (1) as usize;
            table_0.with(|rc| rc.borrow()[__idx0].clone())
        })) as i32),
        ((({ choose_3(1,) })
            == ({
                let __idx0 = (0) as usize;
                table_0.with(|rc| rc.borrow()[__idx0].clone())
            })) as i32)
    );
    printf!(
        b"%d\n",
        ((({ ({ choose_3(0,) }).call() }) == ::std::process::id() as i32) as i32)
    );
    let mut bits: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(ffs_foreign);
    printf!(
        b"%d %d\n",
        ({ bits.call(8,) }),
        (({ (bits).clone() } == { FnPtr::<fn(i32) -> i32>::new(ffs_foreign) }) as i32)
    );
    let mut load: FnPtr<fn(Ptr<f64>, i32) -> i32> =
        FnPtr::<fn(Ptr<f64>, i32) -> i32>::new(getloadavg_foreign);
    let x: Value<Box<[f64]>> = Rc::new(RefCell::new((0..3).map(|_| 0_f64).collect::<Box<[f64]>>()));
    printf!(
        b"%d %d\n",
        ({ load.call(x.decay(), 3,) }),
        (({ (load).clone() } == { FnPtr::<fn(Ptr<f64>, i32) -> i32>::new(getloadavg_foreign) })
            as i32)
    );
    return 0;
}
pub fn getppid_pointer_1() -> i32 {
    return ::std::os::unix::process::parent_id() as i32;
}
pub fn getpid_pointer_2() -> i32 {
    return ::std::process::id() as i32;
}
::libcc2rs::foreign_function!(ffs_foreign = ffs(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function!(getloadavg_foreign = getloadavg(a0: Ptr< f64 > , a1: i32 , ) -> i32 );
pub fn __cpp2rust_init_globals() {
    let _ = table_0.with(|_| ());
}
