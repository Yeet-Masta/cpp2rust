extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn free_text_0(mut p: Ptr<Ptr<i8>>) {
    printf!(
        b"free %s\n",
        if !(p.read()).is_null() {
            (p.read())
        } else {
            Ptr::<i8>::from_string_literal(b"-")
        }
    );
    libcc2rs::c_free(((p.read()).to_any()));
}
pub fn left_1(mut p: Ptr<i32>) {
    printf!(b"left %d\n", (p.read()));
}
pub fn text_2(mut c: i8) -> Ptr<i8> {
    let mut p: Ptr<i8> = libcc2rs::c_malloc((2_usize)).reinterpret_cast::<i8>();
    {
        elem!(p, 0).write(c);
        elem!(p, 1).write(0_i8)
    };
    return p;
}
pub fn f_3(mut n: i32) -> i32 {
    let depth: Value<i32> = Rc::new(RefCell::new(0_i32));
    let mut _dtor_depth = None;
    let a: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut _dtor_a = None;
    goto_block!({
        '__entry: {
            *depth.borrow_mut() = n;
            _dtor_depth = Some({
                let __address = (depth.as_pointer());
                ScopeGuard::new(move || {
                    left_1(__address.clone());
                })
            });
            *a.borrow_mut() = ({ text_2((('a' as i32) as i8)) });
            _dtor_a = Some({
                let __address = (a.as_pointer());
                ScopeGuard::new(move || {
                    free_text_0(__address.clone());
                })
            });
            if (n == 1) {
                return ((*depth.borrow()) + 10);
            }
            {
                let mut i: i32 = 0;
                'loop_: while (i < 3) {
                    'for_body: {
                        let b: Value<Ptr<i8>> =
                            Rc::new(RefCell::new(({ text_2(((('b' as i32) + i) as i8)) })));
                        let _dtor_b = {
                            let __address = (b.as_pointer());
                            ScopeGuard::new(move || {
                                free_text_0(__address.clone());
                            })
                        };
                        if (i == 0) {
                            break 'for_body;
                        }
                        if (n == 2) {
                            break 'loop_;
                        }
                        if (n == 3) {
                            goto!('out);
                        }
                    }
                    i.prefix_inc();
                }
            }
            (*depth.borrow_mut()) += 100;
            {
                let c: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
                let _dtor_c = {
                    let __address = (c.as_pointer());
                    ScopeGuard::new(move || {
                        free_text_0(__address.clone());
                    })
                };
            }
        }
        'out: {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"out")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => 0,
                    false => -1,
                }
            };
            return (*depth.borrow());
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let mut n: i32 = 1;
        'loop_: while (n < 5) {
            'for_body: {
                printf!(b"%d\n", ({ f_3(n,) }));
            }
            n.prefix_inc();
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
