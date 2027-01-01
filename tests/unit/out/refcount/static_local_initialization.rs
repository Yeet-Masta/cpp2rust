extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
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
        printf!(b"-%s ", field!(this, n).cloned());
    }
}
pub fn side_1(mut v: i32) -> i32 {
    printf!(b"side%d ", v);
    return v;
}
pub fn use_2() -> LvalueRef<T> {
    t_3_guard.init(|| {
        let __static: Value<T> = {
            let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            T::constructor_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"used"));
            __v
        };
        libcc2rs::put_static_value(__static);
        let _ = t_3.with(|_| ());
    });
    printf!(b"body ");
    return LvalueRef::bind(t_3.with(|v| v.as_pointer()));
}
thread_local!(
    static t_3: Value<T> = {
        let __static: Value<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                t_3.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static t_3_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn unused_4() {
    t_5_guard.init(|| {
        let __static: Value<T> = {
            let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            T::constructor_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"unused"));
            __v
        };
        libcc2rs::put_static_value(__static);
        let _ = t_5.with(|_| ());
    });
    x_6_guard.init(|| {
        let __static: Value<i32> = Rc::new(RefCell::new({ side_1(3) }));
        libcc2rs::put_static_value(__static);
        let _ = x_6.with(|_| ());
    });
    printf!(b"in ");
}
thread_local!(
    static t_5: Value<T> = {
        let __static: Value<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                t_5.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static t_5_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
thread_local!(
    static x_6: Value<i32> = libcc2rs::take_static_value();
);
static x_6_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn order_7(mut b: bool) {
    if b {
        a_8_guard.init(|| {
            let __static: Value<T> = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"a"));
                __v
            };
            libcc2rs::put_static_value(__static);
            let _ = a_8.with(|_| ());
        });
        c_9_guard.init(|| {
            let __static: Value<T> = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"c"));
                __v
            };
            libcc2rs::put_static_value(__static);
            let _ = c_9.with(|_| ());
        });
        printf!(
            b"%s%s ",
            { (*c_9.with(Value::clone).borrow()).n.clone() },
            { (*a_8.with(Value::clone).borrow()).n.clone() }
        );
    }
    printf!(b"end ");
}
thread_local!(
    static a_8: Value<T> = {
        let __static: Value<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                a_8.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static a_8_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
thread_local!(
    static c_9: Value<T> = {
        let __static: Value<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                c_9.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static c_9_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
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
pub fn chain_10(mut start: i32) -> i32 {
    n_11_guard.init(|| {
        Node::constructor_1(
            n_11.with(Value::clone).as_pointer(),
            n_11.with(|v| v.as_pointer()),
            { side_1(start) },
        );
    });
    return { field!({ (*n_11.with(Value::clone).borrow()).self_.clone() }, v).read() } + {
        ({ { (*n_11.with(Value::clone).borrow()).self_.clone() } } == {
            n_11.with(|v| v.as_pointer())
        }) as i32
    };
}
thread_local!(
    static n_11: Value<Node> = <Value<Node> as ZeroInitialization>::zero_init();
);
static n_11_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn selfp_12(mut s: i32) -> i32 {
    q_14_guard.init(|| {
        {
            (field_ptr!(q_14.with(Value::clone).as_pointer(), p))
                .write((q_14.with(|v| v.as_pointer())).to_any());
            (field_ptr!(q_14.with(Value::clone).as_pointer(), k)).write({ side_1(s) });
        };
    });
    return { { (*q_14.with(Value::clone).borrow()).k } } + {
        ({ { (*q_14.with(Value::clone).borrow()).p.clone() } } == {
            (q_14.with(|v| v.as_pointer())).to_any()
        }) as i32
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct anon_13 {
    #[offset(0)]
    #[byte_size(8)]
    pub p: AnyPtr,
    #[offset(8)]
    pub k: i32,
}
thread_local!(
    static q_14: Value<anon_13> = <Value<anon_13> as ZeroInitialization>::zero_init();
);
static q_14_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn thr_15() {
    t_17_guard.init(|| {
        let __static: Value<T> = {
            let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                ({
                    (FnPtr::<fn(Ptr<T>)>::new(|__return: Ptr<T>| {
                        if (*n_16.with(Value::clone).borrow_mut()).postfix_inc() == 0 {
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
            };
            __v
        };
        libcc2rs::put_static_value(__static);
        let _ = t_17.with(|_| ());
    });
    printf!(b"%s ", { (*t_17.with(Value::clone).borrow()).n.clone() });
}
thread_local!(
    static n_16: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    static t_17: Value<T> = {
        let __static: Value<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                t_17.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static t_17_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn loop_18() -> i32 {
    let mut r: i32 = 0;
    {
        let mut i: i32 = 5;
        'loop_: while i < 8 {
            'for_body: {
                first_19_guard.init(|| {
                    let __static: Value<i32> = Rc::new(RefCell::new({ side_1(i) }));
                    libcc2rs::put_static_value(__static);
                    let _ = first_19.with(|_| ());
                });
                r += first_19.with(|rc| *rc.borrow());
            }
            i.prefix_inc();
        }
    }
    return r;
}
thread_local!(
    static first_19: Value<i32> = libcc2rs::take_static_value();
);
static first_19_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        use_2()
    };
    {
        use_2()
    };
    {
        unused_4()
    };
    {
        unused_4()
    };
    {
        order_7(false)
    };
    {
        order_7(true)
    };
    {
        order_7(true)
    };
    printf!(b"%d %d ", { chain_10(4,) }, { chain_10(5,) });
    printf!(b"%d %d ", { selfp_12(7,) }, { selfp_12(8,) });
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            thr_15()
        };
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
    {
        thr_15()
    };
    printf!(b"%d\n", { loop_18() });
    0
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
