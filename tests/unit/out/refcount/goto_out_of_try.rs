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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub v: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        printf!(b"+%d ", v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<T>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        printf!(b"c%d ", this.with(|__s| __s.v));
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"-%d ", this.with(|__s| __s.v));
    }
}
pub fn f_0(mut x: i32) -> i32 {
    goto_block!({
        '__entry: {
            {
                let mut i: i32 = 0;
                'loop_: while (i < 3) {
                    'for_body: {
                        goto_block!({
                            '__entry: {
                                match ::libcc2rs::catch::<()>(&["i"], || {
                                    object!(t, T::constructor_1(i));
                                    if (i == x) {
                                        return ::libcc2rs::Flow::Goto(0);
                                    }
                                    if (x == 7) {
                                        return ::libcc2rs::Flow::Goto(1);
                                    }
                                    if (x == 8) {
                                        ::libcc2rs::throw(
                                            Ptr::alloc(1),
                                            "int",
                                            [("i", |__p| Box::new(__p))],
                                        );
                                    };
                                    ::libcc2rs::Flow::Next
                                }) {
                                    Ok(::libcc2rs::Flow::Next) => {}
                                    Ok(::libcc2rs::Flow::Goto(0)) => {
                                        goto!('out);
                                    }
                                    Ok(::libcc2rs::Flow::Goto(1)) => {
                                        goto!('next);
                                    }
                                    Err(__caught) => {
                                        if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                                            if (i != 0) {
                                                goto!('out);
                                            }
                                        } else {
                                            unreachable!()
                                        }
                                    }
                                    _ => unreachable!(),
                                };
                                printf!(b"s ");
                            }
                            'next: {
                                printf!(b"n ");
                            }
                        });
                    }
                    i.postfix_inc();
                }
            }
            return 1;
        }
        'out: {
            return 3;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn g_1(mut n: i32) -> i32 {
    let k: Value<i32> = Rc::new(RefCell::new(0_i32));
    goto_block!({
        '__entry: {
            *k.borrow_mut() = 0;
        }
        'again: {
            {
                object!(a, T::constructor_1({ (*k.borrow()) }));
                let s: Value<Vec<i8>> = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }));
                let _dtor_s = DestroyGuard::new(&s);
                {
                    let __s = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                    (*s.borrow_mut()).append_chars(&__s);
                };
                if ((*(*k.borrow_mut()).prefix_inc()) < n) {
                    goto!('again);
                }
                printf!(b"%s ", (s.decay()));
            }
            return (*k.borrow());
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn h_2(mut n: i32) -> i32 {
    let k: Value<i32> = Rc::new(RefCell::new(0_i32));
    let a: Value<T> = <Value<T> as ZeroInitialization>::zero_init();
    let mut _dtor_a = None;
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let mut _dtor_s = None;
    goto_block!({
        '__entry: {
            *k.borrow_mut() = 0;
        }
        'again: {
            *a.borrow_mut() = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), { (*k.borrow()) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            _dtor_a = Some(DestroyGuard::new(&a));
            *s.borrow_mut() = {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                __bytes.push(0);
                __bytes
            };
            _dtor_s = Some(DestroyGuard::new(&s));
            {
                let __s = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                (*s.borrow_mut()).append_chars(&__s);
            };
            if ((*(*k.borrow_mut()).prefix_inc()) < n) {
                {
                    _dtor_s = None;
                    _dtor_a = None;
                    goto!('again);
                };
            }
            printf!(b"%s ", (s.decay()));
            return (*k.borrow());
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn two_3(mut n: i32) -> i32 {
    goto_block!({
        '__entry: {
            match ::libcc2rs::catch::<()>(&["..."], || {
                goto_block!({
                    '__entry: {
                        match ::libcc2rs::catch::<()>(&["i"], || {
                            if (n == 1) {
                                return ::libcc2rs::Flow::Goto(0);
                            }
                            if (n == 2) {
                                return ::libcc2rs::Flow::Goto(1);
                            };
                            ::libcc2rs::Flow::Next
                        }) {
                            Ok(::libcc2rs::Flow::Next) => {}
                            Ok(::libcc2rs::Flow::Goto(0)) => {
                                goto!('a);
                            }
                            Ok(::libcc2rs::Flow::Goto(1)) => {
                                return ::libcc2rs::Flow::Goto(0);
                            }
                            Err(__caught) => {
                                if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                                } else {
                                    unreachable!()
                                }
                            }
                            _ => unreachable!(),
                        };
                        printf!(b"in ");
                    }
                    'a: {
                        printf!(b"a ");
                    }
                });
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Ok(::libcc2rs::Flow::Goto(0)) => {
                    goto!('b);
                }
                Err(__caught) => {}
                _ => unreachable!(),
            };
            return 0;
        }
        'b: {
            return 2;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%d %d %d\n", ({ f_0(1,) }), ({ f_0(7,) }), ({ f_0(8,) }));
    printf!(b"%d\n", ({ g_1(3,) }));
    printf!(b"%d\n", ({ h_2(3,) }));
    printf!(
        b"%d %d %d\n",
        ({ two_3(0,) }),
        ({ two_3(1,) }),
        ({ two_3(2,) })
    );
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
