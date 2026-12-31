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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    pub e: ExceptionPtr,
    #[offset(8)]
    pub x: i32,
}
impl B {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        field!(this, e).write(field!(_a0, e).with_mut(|__b0| ::std::mem::take(__b0)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, e)));
            }
        });
        field!(this, x).write({ (*_a0.upgrade().deref()).x });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, e).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, e)));
            }
        });
        field!(this, x).write(1);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(b, B::constructor_1());
    match ::libcc2rs::catch::<()>(&["..."], || {
        ::libcc2rs::throw(Ptr::alloc(3), "int", [("i", |__p| Box::new(__p))]);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            (*b.borrow_mut()).e = libcc2rs::current_exception();
        }
        _ => unreachable!(),
    };
    let c: Value<B> = Rc::new(RefCell::new((*b.borrow()).clone()));
    let _dtor_c = DestroyGuard::new(&c);
    object!(d, B::constructor_3(RvalueRef::bind(c.as_pointer())));
    assign!(b = d);
    match ::libcc2rs::catch::<()>(&["i"], || {
        libcc2rs::rethrow_exception(({ (*b.borrow()).e.clone() }));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = (__thrown.read());
                {
                    temporary!(__tmp_0: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    printf!(
                        b"%d %d %d\n",
                        i,
                        {
                            ((((*c.borrow()).e)
                                == (*temporary!(
                                    __tmp_0 = Rc::new(RefCell::new(ExceptionPtr::default()))
                                )
                                .upgrade()
                                .deref())) as i32)
                        },
                        ((((*d.borrow()).e) == ((*b.borrow()).e)) as i32)
                    )
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
