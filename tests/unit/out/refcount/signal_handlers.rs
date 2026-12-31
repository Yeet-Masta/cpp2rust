extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static flag_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static count_1: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn on_alarm_2(mut s: i32) {
    {
        let __rhs = ::std::hint::black_box(s);
        let __access = ::libcc2rs::VolatileAccess::new();
        flag_0.with(|rc| *rc.borrow_mut() = __rhs)
    };
}
pub fn on_user_3(mut s: i32) {
    {
        let __rhs = ::std::hint::black_box(if (s == 10) { 1 } else { 10 });
        let __access = ::libcc2rs::VolatileAccess::new();
        count_1.with(|rc| *rc.borrow_mut() += __rhs)
    };
}
pub fn twice_4(mut x: i32) -> i32 {
    return (2 * x);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d\n",
        (((libcc2rs::set_signal_handler((14), (FnPtr::<fn(i32)>::new(on_alarm_2)))).is_null())
            as i32)
    );
    libcc2rs::alarm((1_u32));
    'loop_: while !(::libcc2rs::VolatileAccess::new().get({ flag_0.with(|rc| *rc.borrow()) }) != 0)
    {
    }
    printf!(
        b"%d\n",
        ((::libcc2rs::VolatileAccess::new().get({ flag_0.with(|rc| *rc.borrow()) }) == 14) as i32)
    );
    printf!(
        b"%d\n",
        (((libcc2rs::set_signal_handler((10), (FnPtr::<fn(i32)>::new(on_user_3)))).is_null())
            as i32)
    );
    printf!(
        b"%d\n",
        (((libcc2rs::set_signal_handler((12), (<FnPtr<fn(i32)>>::from_int((1) as usize))))
            .is_null()) as i32)
    );
    printf!(
        b"%d %d\n",
        libcc2rs::raise_signal((10)),
        libcc2rs::raise_signal((12))
    );
    printf!(
        b"%d\n",
        ::libcc2rs::VolatileAccess::new().get({ count_1.with(|rc| *rc.borrow()) })
    );
    printf!(
        b"%d\n",
        ((libcc2rs::set_signal_handler((12), (FnPtr::<fn(i32)>::new(on_user_3)))
            == (<FnPtr<fn(i32)>>::from_int((1) as usize))) as i32)
    );
    libcc2rs::send_signal((::std::process::id() as i32), (12));
    printf!(
        b"%d\n",
        ::libcc2rs::VolatileAccess::new().get({ count_1.with(|rc| *rc.borrow()) })
    );
    printf!(
        b"%d\n",
        ((libcc2rs::set_signal_handler((10), (FnPtr::<fn(i32)>::new(on_alarm_2)))
            == FnPtr::<fn(i32)>::new(on_user_3)) as i32)
    );
    libcc2rs::raise_signal((10));
    printf!(
        b"%d %d\n",
        ::libcc2rs::VolatileAccess::new().get({ count_1.with(|rc| *rc.borrow()) }),
        ((::libcc2rs::VolatileAccess::new().get({ flag_0.with(|rc| *rc.borrow()) }) == 10) as i32)
    );
    printf!(
        b"%d\n",
        ((libcc2rs::set_signal_handler((10), (<FnPtr<fn(i32)>>::from_int((1) as usize)))
            == FnPtr::<fn(i32)>::new(on_alarm_2)) as i32)
    );
    libcc2rs::raise_signal((10));
    printf!(
        b"%d\n",
        ((libcc2rs::set_signal_handler((10), (FnPtr::<fn(i32)>::null()))
            == (<FnPtr<fn(i32)>>::from_int((1) as usize))) as i32)
    );
    printf!(
        b"%d\n",
        ((libcc2rs::set_signal_handler((1000), (FnPtr::<fn(i32)>::new(on_user_3)))
            == (<FnPtr<fn(i32)>>::from_int((-1_i32) as usize))) as i32)
    );
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        flag_0.with(|rc| *rc.borrow_mut() = 0)
    };
    libcc2rs::alarm((1_u32));
    let mut left: u32 = libcc2rs::without_turn(|| libcc2rs::sleep((5_u32)));
    printf!(
        b"%d %d\n",
        ((left >= 3_u32) as i32),
        ((::libcc2rs::VolatileAccess::new().get({ flag_0.with(|rc| *rc.borrow()) }) != 0) as i32)
    );
    libcc2rs::alarm((1_u32));
    printf!(b"%d\n", libcc2rs::wait_until_signal(None));
    let mut address: usize = FnPtr::<fn(i32)>::new(on_user_3).to_int();
    let mut f: FnPtr<fn(i32)> = <FnPtr<fn(i32)>>::from_int(address);
    printf!(
        b"%d %d\n",
        (({ (f).clone() } == { FnPtr::<fn(i32)>::new(on_user_3) }) as i32),
        ((address != 0_usize) as i32)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = flag_0.with(|_| ());
    let _ = count_1.with(|_| ());
}
