extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
impl fn_int__int__ {
    pub fn constructor_2_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, tag).write({ ({ (*f.upgrade().deref()).clone() }).call(1) });
    }
}
impl fn_int__int__ {
    pub fn constructor_2_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, tag).write({ ({ (*f.upgrade().deref()).clone() }).call(1) });
    }
}
impl fn_int__int__ {
    pub fn constructor_2_3(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, tag).write({ ({ (*f.upgrade().deref()).clone() }).call(1) });
    }
}
impl fn_int__int__ {
    pub fn constructor_2_4(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, tag).write({ (f.read()).call(1) });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct fn_int__int__ {
    #[offset(0)]
    pub tag: i32,
}
impl fn_int__int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for fn_int__int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, tag).read() != 0 {
            printf!(b"~%d\n", field!(this, tag).read());
        }
    }
}
impl Default for fn_int__int__ {
    fn default() -> Self {
        { fn_int__int__ { tag: 0 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let k: Value<i32> = Rc::new(RefCell::new(0_i32));
    let f: Value<fn_int__int__> = <Value<fn_int__int__>>::default();
    let mut _dtor_f = None;
    let g: Value<fn_int__int__> = <Value<fn_int__int__>>::default();
    let mut _dtor_g = None;
    let h: Value<fn_int__int__> = <Value<fn_int__int__>>::default();
    let mut _dtor_h = None;
    let i: Value<fn_int__int__> = <Value<fn_int__int__>>::default();
    let mut _dtor_i = None;
    goto_block!({
        '__entry: {
            *k.borrow_mut() = 5;
            *f.borrow_mut() = {
                temporary!(__tmp_0: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<fn_int__int__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    fn_int__int__::constructor_2_1(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_0 = Rc::new(RefCell::new(lambda!(
                                {
                                    let k: Ptr<i32> = k.as_pointer();
                                },
                                |mut x: i32| -> i32 {
                                    return x + (k.read());
                                }
                            )))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            _dtor_f = Some(DestroyGuard::new(&f));
            *g.borrow_mut() = {
                temporary!(__tmp_1: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<fn_int__int__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    fn_int__int__::constructor_2_2(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_1 = Rc::new(RefCell::new(lambda!(
                                {
                                    let k: Ptr<i32> = k.as_pointer();
                                },
                                |mut x: i32| -> i32 {
                                    return x - (k.read());
                                }
                            )))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            _dtor_g = Some(DestroyGuard::new(&g));
            *h.borrow_mut() = {
                temporary!(__tmp_2: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<fn_int__int__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    fn_int__int__::constructor_2_3(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_2 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
                                |mut x: i32| -> i32 {
                                    {
                                        return x;
                                    }
                                }
                            )))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            _dtor_h = Some(DestroyGuard::new(&h));
            *i.borrow_mut() = {
                temporary!(__tmp_3: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<fn_int__int__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    fn_int__int__::constructor_2_4(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_3 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
                                |mut x: i32| -> i32 {
                                    {
                                        return x * 9;
                                    }
                                }
                            )))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            _dtor_i = Some(DestroyGuard::new(&i));
            printf!(
                b"%d %d %d\n",
                { (*f.borrow()).tag },
                { (*g.borrow()).tag },
                { (*h.borrow()).tag }
            );
            if (*n_0.with(Value::clone).borrow_mut()).postfix_inc() > 2 {
                return 0;
            }
            goto!('l);
        }
        'l: {
            printf!(b"l\n");
        }
    });
    0
}
thread_local!(
    static n_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn __cpp2rust_init_globals() {}
