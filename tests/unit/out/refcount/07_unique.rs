extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fn_0(__return: Ptr<UniquePtr<i32>>, u: ParameterObject<UniquePtr<i32>>) {
    let u = u.as_pointer();
    ({ (*u.upgrade().deref()).get() }).write(10);
    __return.write(u.with_mut(|__v: &mut UniquePtr<i32>| __v.take()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let f: Value<UniquePtr<i32>> = Rc::new(RefCell::new(UniquePtr::<i32>::make(8)));
    let _dtor_f = DestroyGuard::new(&f);
    ({ (*f.borrow()).get() }).write(9);
    let mut f_ptr1: Ptr<i32> = ({ (*f.borrow()).get() });
    f_ptr1.write(10);
    let mut f_ptr2: Ptr<i32> = ({ (*f.borrow()).get() });
    f_ptr2.write(11);
    {
        temporary!(__tmp_0: Value<UniquePtr<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = (temporary!(__tmp_0 = Rc::new(RefCell::new(UniquePtr::<i32>::make(9)))))
                .with_mut(|__v: &mut UniquePtr<i32>| __v.release());
            UniquePtr::reset((f.as_pointer()).bind_lvalue(), __p);
        }
    };
    {
        temporary!(__tmp_2: Value<UniquePtr<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<UniquePtr<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = (temporary!(
                __tmp_1,
                ({
                    temporary!(__tmp_2 = Rc::new(RefCell::new((*f.borrow_mut()).take())));
                    fn_0(
                        __tmp_1.as_pointer(),
                        ParameterObject::bind(__tmp_2.as_pointer()),
                    )
                })
            ))
            .with_mut(|__v: &mut UniquePtr<i32>| __v.release());
            UniquePtr::reset((f.as_pointer()).bind_lvalue(), __p);
        }
    };
    assert!(((({ (*f.borrow()).get() }).read()) == 10));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
