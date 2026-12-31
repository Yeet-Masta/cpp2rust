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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct T {
    #[offset(0)]
    #[byte_size(8)]
    pub n: Ptr<i8>,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut n: Ptr<i8>) {
        field!(this, n).write((n).clone());
        printf!(b"+%s ", (n).clone());
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"-%s ", this.with(|__s| __s.n.clone()));
    }
}
pub fn side_0(mut v: i32) -> i32 {
    printf!(b"side%d ", v);
    return v;
}
pub fn use_1() -> LvalueRef<T> {
    t_2_guard.init(|| {
        let __static: Value<T> = {
            let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            T::constructor_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"used"));
            __v
        };
        libcc2rs::put_static_value(__static);
        let _ = t_2.with(|_| ());
    });
    printf!(b"body ");
    return LvalueRef::bind(t_2.with(|v| v.as_pointer()));
}
libcc2rs::shared_static!(
    static t_2: Value<T> = {
        let __static: Value<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                t_2.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static t_2_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn unused_3() {
    t_4_guard.init(|| {
        let __static: Value<T> = {
            let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            T::constructor_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"unused"));
            __v
        };
        libcc2rs::put_static_value(__static);
        let _ = t_4.with(|_| ());
    });
    x_5_guard.init(|| {
        let __static: Value<i32> = Rc::new(RefCell::new(({ side_0(3) })));
        libcc2rs::put_static_value(__static);
        let _ = x_5.with(|_| ());
    });
    printf!(b"in ");
}
libcc2rs::shared_static!(
    static t_4: Value<T> = {
        let __static: Value<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                t_4.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static t_4_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
libcc2rs::shared_static!(
    static x_5: Value<i32> = libcc2rs::take_static_value();
);
static x_5_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn order_6(mut b: bool) {
    if b {
        a_7_guard.init(|| {
            let __static: Value<T> = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"a"));
                __v
            };
            libcc2rs::put_static_value(__static);
            let _ = a_7.with(|_| ());
        });
        c_8_guard.init(|| {
            let __static: Value<T> = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"c"));
                __v
            };
            libcc2rs::put_static_value(__static);
            let _ = c_8.with(|_| ());
        });
        printf!(
            b"%s%s ",
            { (*c_8.with(Value::clone).borrow()).n.clone() },
            { (*a_7.with(Value::clone).borrow()).n.clone() }
        );
    }
    printf!(b"end ");
}
libcc2rs::shared_static!(
    static a_7: Value<T> = {
        let __static: Value<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                a_7.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static a_7_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
libcc2rs::shared_static!(
    static c_8: Value<T> = {
        let __static: Value<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                c_8.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static c_8_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<Node>,
    #[offset(8)]
    pub v: i32,
}
impl Node {
    pub fn constructor_1(this: Ptr<Self>, mut s: Ptr<Node>, mut v: i32) {
        field!(this, self_).write((s).clone());
        field!(this, v).write(v);
        printf!(b"node ");
    }
}
pub fn chain_9(mut start: i32) -> i32 {
    n_10_guard.init(|| {
        Node::constructor_1(
            n_10.with(Value::clone).as_pointer(),
            (n_10.with(|v| v.as_pointer())),
            ({ side_0(start) }),
        );
    });
    return ({ { (*n_10.with(Value::clone).borrow()).self_.clone() }.with(|__s| __s.v) } + {
        (({ { (*n_10.with(Value::clone).borrow()).self_.clone() } } == {
            (n_10.with(|v| v.as_pointer()))
        }) as i32)
    });
}
libcc2rs::shared_static!(
    static n_10: Value<Node> = <Value<Node> as ZeroInitialization>::zero_init();
);
static n_10_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn selfp_11(mut s: i32) -> i32 {
    q_13_guard.init(|| {
        {
            (field_ptr!((q_13.with(Value::clone).as_pointer()), p))
                .write((q_13.with(|v| v.as_pointer())).to_any());
            (field_ptr!((q_13.with(Value::clone).as_pointer()), k)).write(({ side_0(s) }));
        };
    });
    return ({ { (*q_13.with(Value::clone).borrow()).k } } + {
        (({ { (*q_13.with(Value::clone).borrow()).p.clone() } } == {
            (q_13.with(|v| v.as_pointer())).to_any()
        }) as i32)
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct anon_12 {
    #[offset(0)]
    #[byte_size(8)]
    pub p: AnyPtr,
    #[offset(8)]
    pub k: i32,
}
libcc2rs::shared_static!(
    static q_13: Value<anon_12> = <Value<anon_12> as ZeroInitialization>::zero_init();
);
static q_13_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn thr_14() {
    t_16_guard.init(|| {
        let __static: Value<T> = {
            let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                ({
                    (FnPtr::<fn(Ptr<T>)>::new(|__return: Ptr<T>| {
                        if ((*n_15.with(Value::clone).borrow_mut()).postfix_inc() == 0) {
                            ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
                        }
                        T::constructor_1(
                            __return.clone(),
                            Ptr::<i8>::from_string_literal(b"retry"),
                        );
                        return;
                    }))
                    .clone()
                })
                .call(__v.as_pointer())
            });
            __v
        };
        libcc2rs::put_static_value(__static);
        let _ = t_16.with(|_| ());
    });
    printf!(b"%s ", { (*t_16.with(Value::clone).borrow()).n.clone() });
}
libcc2rs::shared_static!(
    static n_15: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    static t_16: Value<T> = {
        let __static: Value<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                t_16.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static t_16_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn loop_17() -> i32 {
    let mut r: i32 = 0;
    {
        let mut i: i32 = 5;
        'loop_: while (i < 8) {
            'for_body: {
                first_18_guard.init(|| {
                    let __static: Value<i32> = Rc::new(RefCell::new(({ side_0(i) })));
                    libcc2rs::put_static_value(__static);
                    let _ = first_18.with(|_| ());
                });
                r += first_18.with(|rc| *rc.borrow());
            }
            i.prefix_inc();
        }
    }
    return r;
}
libcc2rs::shared_static!(
    static first_18: Value<i32> = libcc2rs::take_static_value();
);
static first_18_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ use_1() });
    ({ use_1() });
    ({ unused_3() });
    ({ unused_3() });
    ({ order_6(false) });
    ({ order_6(true) });
    ({ order_6(true) });
    printf!(b"%d %d ", ({ chain_9(4,) }), ({ chain_9(5,) }));
    printf!(b"%d %d ", ({ selfp_11(7,) }), ({ selfp_11(8,) }));
    match ::libcc2rs::catch::<()>(&["i"], || {
        ({ thr_14() });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                printf!(b"caught ");
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    ({ thr_14() });
    printf!(b"%d\n", ({ loop_17() }));
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
