extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn f_0() -> AnyPtr {
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"f")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    return Ptr::<()>::null().to_any();
}
pub fn isnull_1(p: AnyPtr) -> bool {
    let p: Value<AnyPtr> = Rc::new(RefCell::new(p));
    return true;
}
pub fn isnull_2(mut p: Ptr<i32>) -> bool {
    return (p).is_null();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
    let x: Value<i32> = Rc::new(RefCell::new(0_i32));
    let mut q: Ptr<i32> = (x.as_pointer());
    {
        {
            match (
                match (
                    match (
                        match (
                            match (
                                match (
                                    {
                                        {
                                            {
                                                libcc2rs::cout()
                                                    .with_mut(|__v: &mut Stream| __v.put((true)));
                                            };
                                            {
                                                libcc2rs::cout()
                                                    .with_mut(|__v: &mut Stream| __v.put((true)));
                                            }
                                        };
                                        {
                                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                __v.put(
                                                    (Ptr::<()>::null().to_any()
                                                        != AnyPtr::default()),
                                                )
                                            });
                                            libcc2rs::cout()
                                        }
                                    },
                                    {
                                        ({
                                            let _: AnyPtr = ({ f_0() });
                                            true
                                        })
                                    },
                                ) {
                                    (__tmp_5, mut __tmp_6) => {
                                        __tmp_5.with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
                                        (__tmp_5).clone()
                                    }
                                },
                                { ({ isnull_1(Ptr::<()>::null().to_any()) }) },
                            ) {
                                (__tmp_4, mut __tmp_7) => {
                                    __tmp_4.with_mut(|__v: &mut Stream| __v.put((__tmp_7)));
                                    (__tmp_4).clone()
                                }
                            },
                            { ({ isnull_2((q).clone()) }) },
                        ) {
                            (__tmp_3, mut __tmp_8) => {
                                __tmp_3.with_mut(|__v: &mut Stream| __v.put((__tmp_8)));
                                (__tmp_3).clone()
                            }
                        },
                        { (({ f_0() }) == AnyPtr::default()) },
                    ) {
                        (__tmp_2, mut __tmp_9) => {
                            __tmp_2.with_mut(|__v: &mut Stream| __v.put((__tmp_9)));
                            (__tmp_2).clone()
                        }
                    },
                    { (({ f_0() }) != ({ f_0() })) },
                ) {
                    (__tmp_1, mut __tmp_10) => {
                        __tmp_1.with_mut(|__v: &mut Stream| __v.put((__tmp_10)));
                        (__tmp_1).clone()
                    }
                },
                {
                    !(!{
                        let _: AnyPtr = ({ f_0() });
                        true
                    })
                },
            ) {
                (__tmp_0, mut __tmp_11) => {
                    __tmp_0.with_mut(|__v: &mut Stream| __v.put((__tmp_11)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((if !true { 1 } else { 0 })));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub fn __cpp2rust_init_globals() {}
