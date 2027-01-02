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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub id: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
        (*live_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<T>>) {
        let o = o.const_cast();
        field!(this, id).write(field!(o, id).read() + 10);
        if field!(o, id).read() == 3 {
            ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
        }
        (*live_0.with(Value::clone).borrow_mut()).prefix_inc();
        printf!(b"c%d ", field!(this, id).read());
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        (*live_0.with(Value::clone).borrow_mut()).prefix_dec();
        printf!(b"d%d ", field!(this, id).read());
    }
}
thread_local!(
    pub static live_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct H {
    #[offset(0)]
    #[byte_size(4)]
    pub a: T,
    #[offset(4)]
    #[byte_size(4)]
    pub b: T,
}
impl H {
    pub fn constructor_1(this: Ptr<Self>, x: LvalueRef<Const<T>>, y: LvalueRef<Const<T>>) {
        let x = x.const_cast();
        let y = y.const_cast();
        T::constructor_2(field_ptr!(this, a), LvalueRef::bind((x).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        T::constructor_2(field_ptr!(this, b), LvalueRef::bind((y).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<H>>) {
        let _a0 = _a0.const_cast();
        T::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        T::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<H>) {
        let _a0 = _a0.as_pointer();
        T::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        T::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(12)]
pub struct Ag {
    #[offset(0)]
    #[byte_size(4)]
    pub a: T,
    #[offset(4)]
    #[byte_size(4)]
    pub b: T,
    #[offset(8)]
    #[byte_size(4)]
    pub c: T,
}
impl Ag {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Ag>>) {
        let _a0 = _a0.const_cast();
        T::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        T::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
        T::constructor_2(field_ptr!(this, c), LvalueRef::bind(field_ptr!(_a0, c)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Ag>) {
        let _a0 = _a0.as_pointer();
        T::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        T::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
        T::constructor_2(field_ptr!(this, c), LvalueRef::bind(field_ptr!(_a0, c)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
            }
        });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(x, T::constructor_1(1));
    object!(y, T::constructor_1(2));
    object!(z, T::constructor_1(3));
    match ::libcc2rs::catch::<()>(&["i"], || {
        let l: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
            {
                #[guarded]
                #[copy_constructor(T::constructor_2)]
                let x: Value<T> = Rc::new(RefCell::new({
                    let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    T::constructor_2(__v.as_pointer(), LvalueRef::bind(x.as_pointer()));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
                #[guarded]
                #[copy_constructor(T::constructor_2)]
                let y: Value<T> = Rc::new(RefCell::new({
                    let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    T::constructor_2(__v.as_pointer(), LvalueRef::bind(y.as_pointer()));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
                #[copy_constructor(T::constructor_2)]
                let z: Value<T> = Rc::new(RefCell::new({
                    let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    T::constructor_2(__v.as_pointer(), LvalueRef::bind(z.as_pointer()));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
            },
            || -> i32 {
                return ({ (*x.borrow()).id } + { (*y.borrow()).id }) + { (*z.borrow()).id };
            }
        )));
        let _dtor_l = DestroyGuard::new(&l);
        {
            (*l.borrow()).call()
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                printf!(b"| %d\n", live_0.with(|rc| *rc.borrow()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        let l: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
            {
                #[guarded]
                #[copy_constructor(T::constructor_2)]
                let x: Value<T> = Rc::new(RefCell::new({
                    let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    T::constructor_2(__v.as_pointer(), LvalueRef::bind(x.as_pointer()));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
                #[guarded]
                let p: Value<Vec<i8>> = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"s")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }));
                #[copy_constructor(T::constructor_2)]
                let y: Value<T> = Rc::new(RefCell::new({
                    let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    T::constructor_2(__v.as_pointer(), LvalueRef::bind(y.as_pointer()));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
            },
            || -> i32 {
                return { (*x.borrow()).id } + { (*y.borrow()).id };
            }
        )));
        let _dtor_l = DestroyGuard::new(&l);
        printf!(b"%d ", { (*l.borrow()).call() });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    printf!(b"| %d\n", live_0.with(|rc| *rc.borrow()));
    match ::libcc2rs::catch::<()>(&["i"], || {
        object!(
            h,
            H::constructor_1(
                LvalueRef::bind(x.as_pointer()),
                LvalueRef::bind(z.as_pointer())
            )
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                printf!(b"| %d\n", live_0.with(|rc| *rc.borrow()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        object!(g, Ag, |g| {
            T::constructor_2(field_ptr!(g.clone(), a), LvalueRef::bind(x.as_pointer()));
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = field_ptr!(g.clone(), a);
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                }
            });
            T::constructor_2(field_ptr!(g.clone(), b), LvalueRef::bind(y.as_pointer()));
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = field_ptr!(g.clone(), b);
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                }
            });
            T::constructor_2(field_ptr!(g.clone(), c), LvalueRef::bind(z.as_pointer()));
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = field_ptr!(g.clone(), c);
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                }
            });
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                printf!(b"| %d\n", live_0.with(|rc| *rc.borrow()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        let arr: Value<Box<[T]>> = Rc::new(RefCell::new(
            (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        {
            let mut _elements = ::libcc2rs::ElementsGuard::new({
                let __first = arr.as_pointer().decay().offset(0);
                move |__i| {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i)));
                }
            });
            T::constructor_2(
                arr.as_pointer().decay().offset(0),
                LvalueRef::bind(x.as_pointer()),
            );
            _elements.constructed();
            T::constructor_2(
                arr.as_pointer().decay().offset(1),
                LvalueRef::bind(y.as_pointer()),
            );
            _elements.constructed();
            T::constructor_2(
                arr.as_pointer().decay().offset(2),
                LvalueRef::bind(z.as_pointer()),
            );
            _elements.constructed();
        };
        let _dtor_arr = DestroyGuard::new(&arr);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                printf!(b"| %d\n", live_0.with(|rc| *rc.borrow()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            temporary!(__tmp_0: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                ({
                    (*temporary!(
                        __tmp_0 = Rc::new(RefCell::new(lambda!(
                            {
                                #[guarded]
                                #[copy_constructor(T::constructor_2)]
                                let x: Value<T> = Rc::new(RefCell::new({
                                    let __v: Value<T> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    T::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind(x.as_pointer()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }));
                                #[copy_constructor(T::constructor_2)]
                                let z: Value<T> = Rc::new(RefCell::new({
                                    let __v: Value<T> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    T::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind(z.as_pointer()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }));
                            },
                            || {
                                printf!(b"%d", { (*x.borrow()).id } + { (*z.borrow()).id });
                            }
                        )))
                    )
                    .upgrade()
                    .deref())
                    .clone()
                })
                .call()
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                printf!(b"| %d\n", live_0.with(|rc| *rc.borrow()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = live_0.with(|_| ());
}
