extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
libcc2rs::shared_static!(
    pub static m_0: Value<PthreadMutex> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static n_1: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn work_2(mut p: AnyPtr) -> AnyPtr {
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                libcc2rs::c_pthread_mutex_lock((m_0.with(|v| v.as_pointer())));
                n_1.with(|rc| *rc.borrow_mut() += (p.reinterpret_cast::<i32>().read()));
                libcc2rs::c_pthread_mutex_unlock((m_0.with(|v| v.as_pointer())));
            }
            i.postfix_inc();
        }
    }
    return p;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<Box<[u64]>> = Rc::new(RefCell::new((0..2).map(|_| 0_u64).collect::<Box<[u64]>>()));
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                libcc2rs::c_pthread_create(
                    (t.decay().offset(i)),
                    (Ptr::<PthreadAttr>::null()),
                    (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(work_2)),
                    ((a.decay().offset(i)).to_any()),
                );
            }
            i.postfix_inc();
        }
    }
    let r: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                libcc2rs::c_pthread_join(({ (*t.borrow())[(i) as usize] }), (r.as_pointer()));
            }
            i.postfix_inc();
        }
    }
    printf!(
        b"%d %d\n",
        n_1.with(|rc| *rc.borrow()),
        ((*r.borrow()).reinterpret_cast::<i32>().read())
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = m_0.with(|_| ());
    let _ = n_1.with(|_| ());
}
