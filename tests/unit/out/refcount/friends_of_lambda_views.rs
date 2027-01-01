extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn operator_eq_0(
    x: LvalueRef<Const<View__lambda_at_friends_of_lambda_views_cpp_17_13___It>>,
    y: LvalueRef<Const<View__lambda_at_friends_of_lambda_views_cpp_17_13___It>>,
) -> bool {
    let x = x.const_cast();
    let y = y.const_cast();
    return ({ field!(x, cur).read() } == { field!(y, cur).read() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct View__lambda_at_friends_of_lambda_views_cpp_17_13___It {
    #[offset(0)]
    pub cur: i32,
}
impl View__lambda_at_friends_of_lambda_views_cpp_17_13___It {
    pub fn constructor_1(this: Ptr<Self>, mut c: i32) {
        field!(this, cur).write(c);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct View__lambda_at_friends_of_lambda_views_cpp_17_13__ {
    #[offset(0)]
    #[byte_size(1)]
    pub p: FnPtr<fn(i32) -> i32>,
}
impl View__lambda_at_friends_of_lambda_views_cpp_17_13__ {
    pub fn begin(this: LvalueRef<Self>) -> View__lambda_at_friends_of_lambda_views_cpp_17_13___It {
        let this = this.as_pointer();
        return {
            let __v: Value<View__lambda_at_friends_of_lambda_views_cpp_17_13___It> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            View__lambda_at_friends_of_lambda_views_cpp_17_13___It::constructor_1(
                __v.as_pointer(),
                1,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end(this: LvalueRef<Self>) -> View__lambda_at_friends_of_lambda_views_cpp_17_13___It {
        let this = this.as_pointer();
        return {
            let __v: Value<View__lambda_at_friends_of_lambda_views_cpp_17_13___It> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            View__lambda_at_friends_of_lambda_views_cpp_17_13___It::constructor_1(
                __v.as_pointer(),
                1,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
pub fn operator_eq_1(
    x: LvalueRef<Const<View__lambda_at_friends_of_lambda_views_cpp_18_13___It>>,
    y: LvalueRef<Const<View__lambda_at_friends_of_lambda_views_cpp_18_13___It>>,
) -> bool {
    let x = x.const_cast();
    let y = y.const_cast();
    return ({ field!(x, cur).read() } == { field!(y, cur).read() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct View__lambda_at_friends_of_lambda_views_cpp_18_13___It {
    #[offset(0)]
    pub cur: i32,
}
impl View__lambda_at_friends_of_lambda_views_cpp_18_13___It {
    pub fn constructor_1(this: Ptr<Self>, mut c: i32) {
        field!(this, cur).write(c);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct View__lambda_at_friends_of_lambda_views_cpp_18_13__ {
    #[offset(0)]
    #[byte_size(1)]
    pub p: FnPtr<fn(i32) -> i32>,
}
impl View__lambda_at_friends_of_lambda_views_cpp_18_13__ {
    pub fn begin(this: LvalueRef<Self>) -> View__lambda_at_friends_of_lambda_views_cpp_18_13___It {
        let this = this.as_pointer();
        return {
            let __v: Value<View__lambda_at_friends_of_lambda_views_cpp_18_13___It> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            View__lambda_at_friends_of_lambda_views_cpp_18_13___It::constructor_1(
                __v.as_pointer(),
                1,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end(this: LvalueRef<Self>) -> View__lambda_at_friends_of_lambda_views_cpp_18_13___It {
        let this = this.as_pointer();
        return {
            let __v: Value<View__lambda_at_friends_of_lambda_views_cpp_18_13___It> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            View__lambda_at_friends_of_lambda_views_cpp_18_13___It::constructor_1(
                __v.as_pointer(),
                1,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let l1: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
        |mut x: i32| -> i32 {
            {
                return (x % 2);
            }
        },
    )));
    let l2: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
        |mut x: i32| -> i32 {
            {
                return (x % 2);
            }
        },
    )));
    let a: Value<View__lambda_at_friends_of_lambda_views_cpp_17_13__> = Rc::new(RefCell::new(
        View__lambda_at_friends_of_lambda_views_cpp_17_13__ {
            p: (*l1.borrow()).copy_from(),
        },
    ));
    let b: Value<View__lambda_at_friends_of_lambda_views_cpp_18_13__> = Rc::new(RefCell::new(
        View__lambda_at_friends_of_lambda_views_cpp_18_13__ {
            p: (*l2.borrow()).copy_from(),
        },
    ));
    {
        temporary!(__tmp_0: Value<View__lambda_at_friends_of_lambda_views_cpp_17_13___It > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<View__lambda_at_friends_of_lambda_views_cpp_17_13___It > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<View__lambda_at_friends_of_lambda_views_cpp_18_13___It > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<View__lambda_at_friends_of_lambda_views_cpp_18_13___It > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            (({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(
                        ({
                            View__lambda_at_friends_of_lambda_views_cpp_17_13__::begin(
                                LvalueRef::bind(a.as_pointer()),
                            )
                        })
                    ))
                );
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new(
                        ({
                            View__lambda_at_friends_of_lambda_views_cpp_17_13__::end(
                                LvalueRef::bind(a.as_pointer()),
                            )
                        })
                    ))
                );
                operator_eq_0(
                    LvalueRef::bind(__tmp_0.as_pointer()),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            }) as i32),
            (({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new(
                        ({
                            View__lambda_at_friends_of_lambda_views_cpp_18_13__::begin(
                                LvalueRef::bind(b.as_pointer()),
                            )
                        })
                    ))
                );
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new(
                        ({
                            View__lambda_at_friends_of_lambda_views_cpp_18_13__::end(
                                LvalueRef::bind(b.as_pointer()),
                            )
                        })
                    ))
                );
                operator_eq_1(
                    LvalueRef::bind(__tmp_2.as_pointer()),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            }) as i32)
        )
    };
    0
}
pub fn __cpp2rust_init_globals() {}
