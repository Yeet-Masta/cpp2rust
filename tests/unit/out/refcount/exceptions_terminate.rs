extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Object {}
impl Destructible for Object {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"destroyed\n");
    }
}
pub fn ends_0() {
    let _noexcept = ::libcc2rs::NoExcept::new();
    ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    libcc2rs::set_terminate(
        (FnPtr::<fn()>::new(|| {
            printf!(b"terminate\n");
            libcc2rs::c_fflush((libcc2rs::c_stdout()));
            libcc2rs::cpp2rust_quick_exit((0));
        })),
    );
    match ::libcc2rs::catch::<()>(&["i"], || {
        let object: Value<Object> = Rc::new(RefCell::new(<Object>::default()));
        let _dtor_object = DestroyGuard::new(&object);
        ({ ends_0() });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                printf!(b"caught\n");
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
pub fn __cpp2rust_init_globals() {}
