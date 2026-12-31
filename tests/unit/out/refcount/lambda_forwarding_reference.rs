extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn g_0(f: RvalueRef<FnPtr<fn(i32) -> i32>>) -> i32 {
    let f = f.as_pointer();
    return ({ ({ (*f.upgrade().deref()).clone() }).call(2) });
}
pub fn g_1(f: RvalueRef<FnPtr<fn(i32) -> i32>>) -> i32 {
    let f = f.as_pointer();
    return ({ ({ (*f.upgrade().deref()).clone() }).call(2) });
}
impl W {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, v).write(({ ({ (*f.upgrade().deref()).clone() }).call(3) }));
    }
}
impl W {
    pub fn constructor_1_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, v).write(({ ({ (*f.upgrade().deref()).clone() }).call(3) }));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct W {
    #[offset(0)]
    pub v: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct H__lambda_at_lambda_forwarding_reference_cpp_25_20__ {
    #[offset(0)]
    #[byte_size(4)]
    pub f: FnPtr<fn(i32) -> i32>,
}
impl H__lambda_at_lambda_forwarding_reference_cpp_25_20__ {
    pub fn constructor_1(this: Ptr<Self>, x: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let x = x.as_pointer();
        field!(this, f).write((*x.upgrade().deref()).move_from());
    }
}
pub fn h_2(f: RvalueRef<FnPtr<fn(i32) -> i32>>) -> i32 {
    let f = f.as_pointer();
    let mut p: Ptr<H__lambda_at_lambda_forwarding_reference_cpp_25_20__> = {
        let __p = Ptr::alloc(
            <H__lambda_at_lambda_forwarding_reference_cpp_25_20__ as ZeroInitialization>::zero_init(
            ),
        );
        H__lambda_at_lambda_forwarding_reference_cpp_25_20__::constructor_1(
            __p.clone(),
            RvalueRef::bind((f).clone()),
        );
        __p
    };
    let mut r: i32 = ({ ({ ((*p.upgrade().deref()).f).clone() }).call(5) });
    p.delete();
    return r;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let k: Value<i32> = Rc::new(RefCell::new(1));
    {
        temporary!(__tmp_0: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
                        |mut x: i32| -> i32 {
                            {
                                return -x;
                            }
                        }
                    )))
                );
                g_0(RvalueRef::bind(__tmp_0.as_pointer()))
            })
        )
    };
    {
        temporary!(__tmp_1: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new(lambda!(
                        {
                            let k: Ptr<i32> = k.as_pointer();
                        },
                        |mut x: i32| -> i32 {
                            return ((k.read()) + x);
                        }
                    )))
                );
                g_1(RvalueRef::bind(__tmp_1.as_pointer()))
            })
        )
    };
    object!(w, (W), |w| {
        temporary!(__tmp_2: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        W::constructor_1_1(
            w.clone(),
            RvalueRef::bind(temporary!(
                __tmp_2 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
                    |mut x: i32| -> i32 {
                        {
                            return x;
                        }
                    }
                )))
            )),
        )
    });
    object!(z, (W), |z| {
        temporary!(__tmp_3: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        W::constructor_1_2(
            z.clone(),
            RvalueRef::bind(temporary!(
                __tmp_3 = Rc::new(RefCell::new(lambda!(
                    {
                        let k: Ptr<i32> = k.as_pointer();
                    },
                    |mut x: i32| -> i32 {
                        return (x + (k.read()));
                    }
                )))
            )),
        )
    });
    printf!(b"%d %d\n", { (*w.borrow()).v }, { (*z.borrow()).v });
    {
        temporary!(__tmp_4: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new(lambda!(
                        {
                            let k: Value<i32> = Rc::new(RefCell::new((*k.borrow())));
                        },
                        |mut x: i32| -> i32 {
                            return (x * (*k.borrow()));
                        }
                    )))
                );
                h_2(RvalueRef::bind(__tmp_4.as_pointer()))
            })
        )
    };
    return 0;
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
