extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct T {}
impl T {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<T>>) {
        let _a0 = _a0.const_cast();
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
    }
}
impl Default for T {
    fn default() -> Self {
        { T {} }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Dt {}
impl Destructible for Dt {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~Dt\n");
        match ::libcc2rs::catch::<()>(&["i"], || {
            ::libcc2rs::throw(Ptr::alloc(2), "int", [("i", |__p| Box::new(__p))]);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                    let mut i: i32 = __thrown.read();
                    printf!(b"in %d\n", i);
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Bad {}
impl Destructible for Bad {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ::libcc2rs::throw(Ptr::alloc(3), "int", [("i", |__p| Box::new(__p))]);
    }
}
pub fn go_0(mut t: Ptr<Ptr<AnyPtr>>, mut n: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["PKPKPKv", "..."], || {
        ::libcc2rs::throw(
            Ptr::alloc((t).clone()),
            "void ***",
            [
                ("PPPv", |__p| Box::new(__p)),
                ("PKPPv", |__p| Box::new(Ptr::alloc(__p.read()))),
                ("Pv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKPKPv", |__p| Box::new(Ptr::alloc(__p.read()))),
                ("PKPKPKv", |__p| Box::new(Ptr::alloc(__p.read()))),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<Ptr<AnyPtr>>>>("PKPKPKv") {
                printf!(b"%s ok\n", (n).clone());
            } else {
                printf!(b"%s no\n", (n).clone());
            }
        }
        _ => unreachable!(),
    };
}
pub fn go_1(mut t: Ptr<Ptr<AnyPtr>>, mut n: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["PPKPKv", "..."], || {
        ::libcc2rs::throw(
            Ptr::alloc((t).clone()),
            "void ***",
            [
                ("PPPv", |__p| Box::new(__p)),
                ("PKPPv", |__p| Box::new(Ptr::alloc(__p.read()))),
                ("Pv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKPKPv", |__p| Box::new(Ptr::alloc(__p.read()))),
                ("PKPKPKv", |__p| Box::new(Ptr::alloc(__p.read()))),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<Ptr<AnyPtr>>>>("PPKPKv") {
                printf!(b"%s ok\n", (n).clone());
            } else {
                printf!(b"%s no\n", (n).clone());
            }
        }
        _ => unreachable!(),
    };
}
pub fn go_2(mut t: Ptr<Ptr<i32>>, mut n: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["PKPKi", "..."], || {
        ::libcc2rs::throw(
            Ptr::alloc((t).clone()),
            "int **",
            [
                ("PPi", |__p| Box::new(__p)),
                ("PKPi", |__p| Box::new(Ptr::alloc(__p.read()))),
                ("Pv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKPKi", |__p| Box::new(Ptr::alloc(__p.read()))),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<Ptr<i32>>>>("PKPKi") {
                printf!(b"%s ok\n", (n).clone());
            } else {
                printf!(b"%s no\n", (n).clone());
            }
        }
        _ => unreachable!(),
    };
}
pub fn go_3(mut t: Ptr<Ptr<i32>>, mut n: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["PKPi", "..."], || {
        ::libcc2rs::throw(
            Ptr::alloc((t).clone()),
            "int **",
            [
                ("PPi", |__p| Box::new(__p)),
                ("PKPi", |__p| Box::new(Ptr::alloc(__p.read()))),
                ("Pv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKPKi", |__p| Box::new(Ptr::alloc(__p.read()))),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<Ptr<i32>>>>("PKPi") {
                printf!(b"%s ok\n", (n).clone());
            } else {
                printf!(b"%s no\n", (n).clone());
            }
        }
        _ => unreachable!(),
    };
}
pub fn go_4(mut t: Ptr<Ptr<i32>>, mut n: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["PPKi", "..."], || {
        ::libcc2rs::throw(
            Ptr::alloc((t).clone()),
            "int **",
            [
                ("PPi", |__p| Box::new(__p)),
                ("PKPi", |__p| Box::new(Ptr::alloc(__p.read()))),
                ("Pv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKPKi", |__p| Box::new(Ptr::alloc(__p.read()))),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<Ptr<i32>>>>("PPKi") {
                printf!(b"%s ok\n", (n).clone());
            } else {
                printf!(b"%s no\n", (n).clone());
            }
        }
        _ => unreachable!(),
    };
}
pub fn go_5(mut t: Ptr<i32>, mut n: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["PKv", "..."], || {
        ::libcc2rs::throw(
            Ptr::alloc((t).clone()),
            "int *",
            [
                ("Pi", |__p| Box::new(__p)),
                ("PKi", |__p| Box::new(Ptr::alloc(__p.read()))),
                ("Pv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<AnyPtr>>("PKv") {
                printf!(b"%s ok\n", (n).clone());
            } else {
                printf!(b"%s no\n", (n).clone());
            }
        }
        _ => unreachable!(),
    };
}
pub fn main() {
    let size: usize = ::std::env::args().map(|arg| arg.len() + 1).sum();
    let args: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0; size].into_boxed_slice()));
    let args_ptr: Ptr<i8> = args.decay();
    let mut off = 0;
    let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(
        ::std::env::args()
            .map(|arg| {
                let ptr = args_ptr.offset(off);
                ptr.write_c_bytes(arg.as_bytes());
                off += arg.len() + 1;
                ptr
            })
            .chain(::std::iter::once(Ptr::null()))
            .collect(),
    ));
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0(::std::env::args().len() as i32, argv.decay()));
}
fn main_0(c: i32, _a1: Ptr<Ptr<i8>>) -> i32 {
    match ::libcc2rs::catch::<()>(&["i"], || {
        let d: Value<Dt> = Rc::new(RefCell::new(<Dt>::default()));
        let _dtor_d = DestroyGuard::new(&d);
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"%d\n", i);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        go_0(
            Ptr::<Ptr<AnyPtr>>::null(),
            Ptr::<i8>::from_string_literal(b"a"),
        )
    };
    {
        go_1(
            Ptr::<Ptr<AnyPtr>>::null(),
            Ptr::<i8>::from_string_literal(b"b"),
        )
    };
    {
        go_2(
            Ptr::<Ptr<i32>>::null(),
            Ptr::<i8>::from_string_literal(b"c"),
        )
    };
    {
        go_3(
            Ptr::<Ptr<i32>>::null(),
            Ptr::<i8>::from_string_literal(b"d"),
        )
    };
    {
        go_4(
            Ptr::<Ptr<i32>>::null(),
            Ptr::<i8>::from_string_literal(b"e"),
        )
    };
    {
        go_5(Ptr::<i32>::null(), Ptr::<i8>::from_string_literal(b"f"))
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        let b: Value<Bad> = Rc::new(RefCell::new(<Bad>::default()));
        let _dtor_b = DestroyGuard::new(&b);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"bad %d\n", i);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    libcc2rs::set_terminate(FnPtr::<fn()>::new(|| {
        printf!(b"terminate\n");
        libcc2rs::c_fflush(libcc2rs::c_stdout());
        libcc2rs::cpp2rust_quick_exit(0);
    }));
    if c == 1 {
        match ::libcc2rs::catch::<()>(&["..."], || {
            let b: Value<Bad> = Rc::new(RefCell::new(<Bad>::default()));
            let _dtor_b = DestroyGuard::new(&b);
            ::libcc2rs::throw(Ptr::alloc(4), "int", [("i", |__p| Box::new(__p))]);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                printf!(b"no\n");
            }
            _ => unreachable!(),
        };
    }
    match ::libcc2rs::catch::<()>(&["1T"], || {
        ::libcc2rs::throw(
            Ptr::alloc(<T>::default()),
            "T",
            [("1T", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<T>>("1T") {
                let _noexcept = ::libcc2rs::NoExcept::copying();
                object!(t, T::constructor_2(LvalueRef::bind((__thrown).clone())));
                drop(_noexcept);
                printf!(b"no\n");
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
pub fn __cpp2rust_init_globals() {}
