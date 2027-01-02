extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn f_0() -> i32 {
    let j: Value<i32> = Rc::new(RefCell::new(0_i32));
    let k: Value<i32> = Rc::new(RefCell::new(0_i32));
    let i: Value<i32> = Rc::new(RefCell::new(0_i32));
    goto_block!({
        '__entry: {
            *j.borrow_mut() = 0;
            *k.borrow_mut() = 0;
            *i.borrow_mut() = 0;
        }
        'l: {
            if (*j.borrow()) != 0 {
                return ((*i.borrow()) * 10) + (*k.borrow());
            }
            {
                let mut __value = 0_i32;
                goto_block!({
                    '__entry: {
                        (*k.borrow_mut()) = 0;
                    }
                    'l: {
                        if (*(*k.borrow_mut()).prefix_inc()) <= 2 {
                            goto!('l);
                        }
                        __value = *(*i.borrow_mut()).prefix_inc();
                    }
                });
                __value
            };
            if (*i.borrow()) > 3 {
                return -1_i32;
            }
            (*j.borrow_mut()) = 1;
            goto!('l);
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn g_1(mut n: i32) -> i32 {
    let s: Value<i32> = Rc::new(RefCell::new(0_i32));
    goto_block!({
        '__entry: {
            *s.borrow_mut() = 0;
            {
                let mut q: i32 = 0;
                'loop_: while q < n {
                    'for_body: {
                        let __rhs = {
                            let mut __value = 0_i32;
                            let r: Value<i32> = Rc::new(RefCell::new(0_i32));
                            goto_block!({
                                '__entry: {
                                    *r.borrow_mut() = 0;
                                    {
                                        let mut i: i32 = 0;
                                        'loop_: while i < 5 {
                                            'for_body: {
                                                {
                                                    let mut j: i32 = 0;
                                                    'loop_: while j < 5 {
                                                        'for_body: {
                                                            if (i * j) == q {
                                                                (*r.borrow_mut()) = i + j;
                                                                goto!('out_509);
                                                            }
                                                        }
                                                        j.prefix_inc();
                                                    }
                                                }
                                            }
                                            i.prefix_inc();
                                        }
                                    }
                                }
                                'out_509: {
                                    __value = *r.borrow();
                                }
                            });
                            __value
                        };
                        (*s.borrow_mut()) += __rhs;
                    }
                    q.prefix_inc();
                }
            }
        }
        'out: {
            if (*s.borrow()) < 20 {
                (*s.borrow_mut()) += 7;
                goto!('out);
            }
            return *s.borrow();
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%d %d %d\n", { f_0() }, { g_1(3,) }, { g_1(9,) });
    0
}
pub fn __cpp2rust_init_globals() {}
