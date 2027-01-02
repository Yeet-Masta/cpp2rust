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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    pub n: i32,
}
impl Counter {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn add_1_struct_Counter(mut self_: Counter, mut k: i32) -> Counter {
        self_.n += k;
        printf!(b"add %d\n", k);
        return self_;
    }
}
impl Default for Counter {
    fn default() -> Self {
        { Counter { n: 0 } }
    }
}
impl Any {
    pub fn constructor_1_1(this: Ptr<Self>, _a0: FnPtr<fn(Any) -> i32>) {
        let _a0: Value<FnPtr<fn(Any) -> i32>> = Rc::new(RefCell::new(_a0));
        field!(this, v).write(42);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Any {
    #[offset(0)]
    pub v: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%d\n", {
        ({
            Counter::add_1_struct_Counter(
                {
                    Counter::add_1_struct_Counter(
                        { Counter::add_1_struct_Counter(<Counter>::default(), 1) },
                        2,
                    )
                },
                3,
            )
        })
        .n
    });
    let l: Value<FnPtr<Generic>> =
        Rc::new(RefCell::new(lambda!(
            Generic,
            {},
            |self_: FnPtr<Generic>, mut k: i32| -> FnPtr<Generic> {
                let self_: Value<FnPtr<Generic>> = Rc::new(RefCell::new(self_));
                printf!(b"l %d\n", k);
                return (*self_.borrow()).move_from();
            }
        )));
    {
        temporary!(__tmp_3: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __tmp_0 = temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    let __tmp_2 = temporary!(
                        __tmp_3 = Rc::new(RefCell::new({
                            ({ ((*l.borrow()).copy_from()).clone() })
                                .spec::<fn(FnPtr<Generic>, i32) -> FnPtr<Generic>>(0)
                                .call({ (*l.borrow()).copy_from() }, 1)
                        }))
                    );
                    {
                        ({ ((*__tmp_2.upgrade().deref()).copy_from()).clone() })
                            .spec::<fn(FnPtr<Generic>, i32) -> FnPtr<Generic>>(0)
                            .call({ (*__tmp_2.upgrade().deref()).copy_from() }, 42)
                    }
                }))
            );
            {
                ({ ((*__tmp_0.upgrade().deref()).copy_from()).clone() })
                    .spec::<fn(FnPtr<Generic>, i32) -> FnPtr<Generic>>(0)
                    .call({ (*__tmp_0.upgrade().deref()).copy_from() }, 100)
            }
        }
    };
    let g: Value<FnPtr<fn(Any) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(Any) -> i32>::new(
        |mut self_: Any| -> i32 {
            {
                return self_.v;
            }
        },
    )));
    printf!(b"%d\n", {
        ({ ((*g.borrow()).copy_from()).clone() }).call({
            let __v: Value<Any> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Any::constructor_1_1(__v.as_pointer(), { (*g.borrow()).copy_from() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    let fact: Value<FnPtr<Generic>> =
        Rc::new(RefCell::new(lambda!(Generic, {}, |self_: LvalueRef<
            FnPtr<Generic>,
        >,
                                                   mut n: i32|
         -> i32 {
            let self_ = self_.as_pointer();
            return if n < 2 {
                1
            } else {
                ({ n } * {
                    {
                        ({ (*self_.upgrade().deref()).clone() })
                            .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                            .call(LvalueRef::bind((self_).clone()), n - 1)
                    }
                })
            };
        })));
    printf!(b"%d\n", {
        (*fact.borrow())
            .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
            .call(LvalueRef::bind(fact.as_pointer()), 5)
    });
    0
}
pub fn __cpp2rust_init_globals() {}
