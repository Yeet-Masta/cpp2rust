extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type anon_0 = u32;
pub const anon_0_PUSH: anon_0 = 0;
pub const anon_0_ADD: anon_0 = 1;
pub const anon_0_MUL: anon_0 = 2;
pub const anon_0_DUP: anon_0 = 3;
pub const anon_0_JNZ: anon_0 = 4;
pub const anon_0_DEC: anon_0 = 5;
pub const anon_0_PRINT: anon_0 = 6;
pub const anon_0_HALT: anon_0 = 7;
pub fn run_1(mut code: Ptr<i32>) -> i32 {
    let stack: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let sp: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
    let pc: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
    goto_block!({
        '__entry: {
            *sp.borrow_mut() = stack.decay();
            *pc.borrow_mut() = (code).clone();
            'switch: {
                match {
                    (({
                        let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                        table_2.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .to_int() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'push: {
            let __rhs = ((*pc.borrow_mut()).postfix_inc().read());
            (*sp.borrow_mut()).postfix_inc().write(__rhs);
            'switch: {
                match {
                    (({
                        let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                        table_2.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .to_int() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'add: {
            (*sp.borrow_mut()).prefix_dec();
            {
                let __rhs = { ((*sp.borrow()).read()) };
                elem!((*sp.borrow()), -1_i32).with_mut(|__v| *__v = *__v + __rhs)
            };
            'switch: {
                match {
                    (({
                        let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                        table_2.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .to_int() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'mul: {
            (*sp.borrow_mut()).prefix_dec();
            {
                let __rhs = { ((*sp.borrow()).read()) };
                elem!((*sp.borrow()), -1_i32).with_mut(|__v| *__v = *__v * __rhs)
            };
            'switch: {
                match {
                    (({
                        let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                        table_2.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .to_int() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'dup: {
            elem!((*sp.borrow()), 0).write({ (elem!((*sp.borrow()), -1_i32).read()) });
            (*sp.borrow_mut()).prefix_inc();
            'switch: {
                match {
                    (({
                        let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                        table_2.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .to_int() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'jnz: {
            if ((elem!((*sp.borrow()), -1_i32).read()) != 0) {
                (*pc.borrow_mut()) = { code.offset(((*pc.borrow()).read()) as isize) };
                'switch: {
                    match {
                        (({
                            let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                            table_2.with(|rc| rc.borrow()[__idx0].clone())
                        })
                        .to_int() as u64)
                    } {
                        __v if __v == 1_u64 => {
                            goto!('push);
                        }
                        __v if __v == 2_u64 => {
                            goto!('add);
                        }
                        __v if __v == 3_u64 => {
                            goto!('mul);
                        }
                        __v if __v == 4_u64 => {
                            goto!('dup);
                        }
                        __v if __v == 5_u64 => {
                            goto!('jnz);
                        }
                        __v if __v == 6_u64 => {
                            goto!('dec);
                        }
                        __v if __v == 7_u64 => {
                            goto!('print);
                        }
                        __v if __v == 8_u64 => {
                            goto!('halt);
                        }
                        _ => {}
                    }
                };
            }
            (*pc.borrow_mut()).prefix_inc();
            'switch: {
                match {
                    (({
                        let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                        table_2.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .to_int() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'dec: {
            elem!((*sp.borrow()), -1_i32).with_mut(|__v| {
                __v.prefix_dec();
            });
            'switch: {
                match {
                    (({
                        let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                        table_2.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .to_int() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'print: {
            printf!(b"%d\n", (elem!((*sp.borrow()), -1_i32).read()));
            'switch: {
                match {
                    (({
                        let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                        table_2.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .to_int() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'halt: {
            return ((((*sp.borrow()).clone() - stack.decay()) as i64) as i32);
        }
    });
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    static table_2: Value<Box<[AnyPtr]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        <AnyPtr>::from_int((1_u64) as usize),
        <AnyPtr>::from_int((2_u64) as usize),
        <AnyPtr>::from_int((3_u64) as usize),
        <AnyPtr>::from_int((4_u64) as usize),
        <AnyPtr>::from_int((5_u64) as usize),
        <AnyPtr>::from_int((6_u64) as usize),
        <AnyPtr>::from_int((7_u64) as usize),
        <AnyPtr>::from_int((8_u64) as usize),
    ])));
);
pub fn offsets_3(mut n: i32) -> i32 {
    let mut total: i32 = 0;
    'loop_: while true {
        let next: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
        goto_block!({
            '__entry: {
                if (n < 0) {
                    return total;
                }
                *next.borrow_mut() = <AnyPtr>::from_int((1_u64) as usize).offset(
                    ({
                        let __idx0 = (n.postfix_dec() % 3) as usize;
                        table_4.with(|rc| rc.borrow()[__idx0])
                    }) as isize,
                );
                'switch: {
                    match { ((*next.borrow()).to_int() as u64) } {
                        __v if __v == 1_u64 => {
                            goto!('zero);
                        }
                        __v if __v == 2_u64 => {
                            goto!('one);
                        }
                        __v if __v == 3_u64 => {
                            goto!('two);
                        }
                        _ => {}
                    }
                };
            }
            'zero: {
                total += 1;
                continue 'loop_;
            }
            'one: {
                total += 10;
                continue 'loop_;
            }
            'two: {
                total += 100;
            }
        });
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    static table_4: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        (((<AnyPtr>::from_int((1_u64) as usize) - <AnyPtr>::from_int((1_u64) as usize)) as i64)
            as i32),
        (((<AnyPtr>::from_int((2_u64) as usize) - <AnyPtr>::from_int((1_u64) as usize)) as i64)
            as i32),
        (((<AnyPtr>::from_int((3_u64) as usize) - <AnyPtr>::from_int((1_u64) as usize)) as i64)
            as i32),
    ])));
);
pub fn state_5(mut s: Ptr<i8>) -> Ptr<i8> {
    let next: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
    goto_block!({
        '__entry: {
            *next.borrow_mut() = <AnyPtr>::from_int((1_u64) as usize);
            'loop_: while ((s.read()) != 0) {
                'for_body: {
                    goto_block!({
                        '__entry: {
                            'switch: {
                                match { ((*next.borrow()).to_int() as u64) } {
                                    __v if __v == 1_u64 => {
                                        goto!('start);
                                    }
                                    __v if __v == 2_u64 => {
                                        goto!('seen);
                                    }
                                    _ => {}
                                }
                            };
                        }
                        'start: {
                            (*next.borrow_mut()) = if (((s.read()) as i32) == ('a' as i32)) {
                                <AnyPtr>::from_int((2_u64) as usize)
                            } else {
                                <AnyPtr>::from_int((1_u64) as usize)
                            };
                            break 'for_body;
                        }
                        'seen: {
                            if (((s.read()) as i32) == ('b' as i32)) {
                                goto!('found);
                            }
                            (*next.borrow_mut()) = <AnyPtr>::from_int((1_u64) as usize);
                        }
                    });
                }
                s.prefix_inc();
            }
            return Ptr::<i8>::from_string_literal(b"no");
        }
        'found: {
            return s;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let code: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        (anon_0_PUSH as i32),
        3,
        (anon_0_PRINT as i32),
        (anon_0_DEC as i32),
        (anon_0_JNZ as i32),
        2,
        (anon_0_PUSH as i32),
        5,
        (anon_0_ADD as i32),
        (anon_0_DUP as i32),
        (anon_0_MUL as i32),
        (anon_0_PRINT as i32),
        (anon_0_HALT as i32),
    ])));
    printf!(b"%d\n", ({ run_1(code.decay(),) }));
    printf!(b"%d\n", ({ offsets_3(7,) }));
    printf!(
        b"%s %s\n",
        ({ state_5(Ptr::<i8>::from_string_literal(b"xxabyy"),) }),
        ({ state_5(Ptr::<i8>::from_string_literal(b"ba"),) })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
