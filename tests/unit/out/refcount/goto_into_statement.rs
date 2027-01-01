extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn into_loop_0(mut n: i32) -> i32 {
    let i: Value<i32> = Rc::new(RefCell::new(0_i32));
    let s: Value<i32> = Rc::new(RefCell::new(0_i32));
    goto_block!({
        '__entry: {
            *i.borrow_mut() = 0;
            *s.borrow_mut() = 0;
            if (n > 5) {
                goto!('mid);
            }
            (*i.borrow_mut()) = 0;
        }
        '__l0: {
            if !((*i.borrow()) < n) {
                goto!('__l2);
            }
            (*s.borrow_mut()) += 1;
        }
        'mid: {
            (*s.borrow_mut()) += 10;
            if ((*s.borrow()) > 100) {
                goto!('__l2);
            }
            if ((*i.borrow()) == 2) {
                goto!('__l1);
            }
            (*s.borrow_mut()) += 1000;
        }
        '__l1: {
            (*i.borrow_mut()).postfix_inc();
            goto!('__l0);
        }
        '__l2: {
            return (*s.borrow());
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn into_if_1(mut a: i32) -> i32 {
    let r: Value<i32> = Rc::new(RefCell::new(0_i32));
    goto_block! ( { '__entry: { * r .borrow_mut() = 0 ;
;
;
if ( ( a == 1 ) ) { goto!('in) ;
} if ! ( ( ( a == 2 ) ) ) { goto!('__l3); } (*r.borrow_mut()) = 5 ;
} 'in: { (*r.borrow_mut()) += 7 ;
goto!('__l4); } '__l3: { { (*r.borrow_mut()) = 100 ;
goto!('in2) ;
} } '__l4: { (*r.borrow_mut()) . postfix_inc () ;
if ! ( ( ( (*r.borrow()) < 0 ) ) ) { goto!('__l5); } } 'in2: { (*r.borrow_mut()) += 2 ;
} '__l5: { return (*r.borrow()) ;
} } );
    panic!("ub: non-void function does not return a value")
}
pub fn into_while_2(mut n: i32) -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(0_i32));
    goto_block!({
        '__entry: {
            *x.borrow_mut() = n;
            goto!('test);
        }
        '__l6: {
            if !((*x.borrow()) > 0) {
                goto!('__l7);
            }
            printf!(b"w%d ", (*x.borrow()));
            (*x.borrow_mut()) -= 2;
        }
        'test: {
            if ((*x.borrow()) == 5) {
                (*x.borrow_mut()).postfix_dec();
                goto!('test);
            }
            printf!(b"t%d ", (*x.borrow()));
            goto!('__l6);
        }
        '__l7: {
            return (*x.borrow());
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn range_3(mut c: i32) -> i32 {
    'switch: {
        match { c } {
            __v if __v >= ('a' as i32) && __v <= ('f' as i32) => {
                return ((c - ('a' as i32)) + 10);
            }
            __v if __v >= ('0' as i32) && __v <= ('9' as i32) => {
                return (c - ('0' as i32));
            }
            _ => {
                return -1_i32;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub fn shadow_4(mut x: i32) -> i32 {
    let t_8: Value<i32> = Rc::new(RefCell::new(0_i32));
    let t_9: Value<i32> = Rc::new(RefCell::new(0_i32));
    goto_block!({
        '__entry: {
            *t_8.borrow_mut() = 1;
            if (x != 0) {
                goto!('l);
            }
            *t_9.borrow_mut() = 50;
        }
        'l: {
            (*t_9.borrow_mut()) = 7;
            x += (*t_9.borrow());
            {
                let mut t: i32 = 3;
                x += t;
            }
            return ((x * 100) + (*t_8.borrow()));
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn before_5(mut v: i32) -> i32 {
    let mut y: i32 = 0_i32;
    let z: Value<i32> = Rc::new(RefCell::new(0_i32));
    goto_block!({
        '__entry: {
            match { v } {
                __v if __v == 0 => {
                    goto!('__l11);
                }
                __v if __v == 1 => {
                    goto!('__l12);
                }
                _ => {
                    goto!('__l10);
                }
            }
            y = 3;
        }
        '__l11: {
            (*z.borrow_mut()) = 4;
            y = 1;
            goto!('__l10);
        }
        '__l12: {
            y = 2;
            (*z.borrow_mut()) = y;
            y += (*z.borrow());
        }
        '__l10: {}
    });
    return if (v < 2) { y } else { 0 };
}
pub fn nosw_6(mut v: i32) -> i32 {
    goto_block!({
        '__entry: {
            match { v } {
                __v if __v == 3 => {
                    goto!('__l14);
                }
                _ => {
                    goto!('__l13);
                }
            }
        }
        '__l14: {
            return 1;
        }
        '__l13: {}
    });
    return 0;
}
pub fn sendn_7(mut to: Ptr<i8>, mut from: Ptr<i8>, mut count: i32) {
    let mut n: i32 = ((count + 7) / 8);
    goto_block!({
        '__entry: {
            match { (count % 8) } {
                __v if __v == 0 => {
                    goto!('__l16);
                }
                __v if __v == 7 => {
                    goto!('__l17);
                }
                __v if __v == 6 => {
                    goto!('__l18);
                }
                __v if __v == 5 => {
                    goto!('__l19);
                }
                __v if __v == 4 => {
                    goto!('__l20);
                }
                __v if __v == 3 => {
                    goto!('__l21);
                }
                __v if __v == 2 => {
                    goto!('__l22);
                }
                __v if __v == 1 => {
                    goto!('__l23);
                }
                _ => {
                    goto!('__l15);
                }
            }
        }
        '__l16: {}
        '__l24: {
            to.postfix_inc().write((from.postfix_inc().read()));
        }
        '__l17: {
            to.postfix_inc().write((from.postfix_inc().read()));
        }
        '__l18: {
            to.postfix_inc().write((from.postfix_inc().read()));
        }
        '__l19: {
            to.postfix_inc().write((from.postfix_inc().read()));
        }
        '__l20: {
            to.postfix_inc().write((from.postfix_inc().read()));
        }
        '__l21: {
            to.postfix_inc().write((from.postfix_inc().read()));
        }
        '__l22: {
            to.postfix_inc().write((from.postfix_inc().read()));
        }
        '__l23: {
            to.postfix_inc().write((from.postfix_inc().read()));
        }
        '__l25: {
            if !((*n.prefix_dec()) > 0) {
                goto!('__l26);
            };
            goto!('__l24);
        }
        '__l26: {}
        '__l15: {}
    });
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct co {
    #[offset(0)]
    pub state: i32,
    #[offset(4)]
    pub i: i32,
}
pub fn gen_8(mut c: Ptr<co>) -> i32 {
    goto_block!({
        '__entry: {
            match { field!(c, state).read() } {
                __v if __v == 0 => {
                    goto!('__l28);
                }
                __v if __v == 1 => {
                    goto!('__l29);
                }
                __v if __v == 2 => {
                    goto!('__l30);
                }
                _ => {
                    goto!('__l27);
                }
            }
        }
        '__l28: {
            field!(c, i).write(0);
        }
        '__l31: {
            if !(field!(c, i).read() < 3) {
                goto!('__l33);
            }
            field!(c, state).write(1);
            return field!(c, i).read();
        }
        '__l29: {}
        '__l32: {
            field!(c, i).with_mut(|__v| __v.postfix_inc());
            goto!('__l31);
        }
        '__l33: {
            field!(c, state).write(2);
        }
        '__l30: {}
        '__l27: {}
    });
    return -1_i32;
}
pub fn inner_9(mut k: i32) -> i32 {
    let mut r: i32 = 0;
    {
        let mut j: i32 = 0;
        'loop_: while (j < 4) {
            'for_body: {
                goto_block!({
                    '__entry: {
                        match { k } {
                            __v if __v == 1 => {
                                goto!('__l35);
                            }
                            __v if __v == 2 => {
                                goto!('__l36);
                            }
                            __v if __v == 3 => {
                                goto!('__l37);
                            }
                            _ => {
                                goto!('__l38);
                            }
                        }
                    }
                    '__l35: {}
                    '__l39: {
                        if !(r < 100) {
                            goto!('__l40);
                        }
                        r += 9;
                        if ((r % 2) != 0) {
                            goto!('__l39);
                        }
                        if (r > 40) {
                            goto!('__l40);
                        }
                    }
                    '__l36: {
                        r += 4;
                        goto!('__l39);
                    }
                    '__l40: {
                        goto!('__l34);
                    }
                    '__l37: {
                        if (j == 2) {
                            break 'for_body;
                        }
                    }
                    '__l38: {
                        r += j;
                    }
                    '__l34: {}
                });
            }
            j.postfix_inc();
        }
    }
    return r;
}
pub fn in_switch_10(mut v: i32) -> i32 {
    let n: Value<i32> = Rc::new(RefCell::new(0_i32));
    goto_block!({
        '__entry: {
            *n.borrow_mut() = 0;
        }
        'again: {
            match { v } {
                __v if __v == 1 => {
                    goto!('__l42);
                }
                __v if __v == 2 => {
                    goto!('__l43);
                }
                __v if __v == 3 => {
                    goto!('__l44);
                }
                __v if __v == 4 => {
                    goto!('__l45);
                }
                _ => {
                    goto!('__l41);
                }
            }
        }
        '__l42: {
            (*n.borrow_mut()) += 1;
            v = 2;
            goto!('again);
        }
        '__l43: {
            (*n.borrow_mut()) += 10;
            goto!('deep);
        }
        '__l44: {
            (*n.borrow_mut()) += 100;
        }
        'deep: {
            (*n.borrow_mut()) += 1000;
            goto!('__l41);
        }
        '__l45: {
            goto!('done);
        }
        '__l41: {
            (*n.borrow_mut()) += 5;
        }
        'done: {
            return (*n.borrow());
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn unused_11(mut x: i32) -> i32 {
    if (x != 0) {
        x.postfix_inc();
    };
    return x;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while (i < 9) {
            'for_body: {
                printf!(
                    b"%d %d %d %d %d %d | ",
                    ({ into_loop_0(i,) }),
                    ({ into_if_1(i,) }),
                    ({ shadow_4(i,) }),
                    ({ before_5(i,) }),
                    ({ nosw_6(i,) }),
                    ({ into_while_2(i,) })
                );
            }
            i.postfix_inc();
        }
    }
    printf!(
        b"\n%d %d %d\n",
        ({ range_3(('c' as i32),) }),
        ({ range_3(('7' as i32),) }),
        ({ range_3(('z' as i32),) })
    );
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 32])));
    ({
        sendn_7(
            b.decay(),
            Ptr::<i8>::from_string_literal(b"hello duff device!"),
            19,
        )
    });
    printf!(b"%s\n", b.decay());
    let c: Value<co> = Rc::new(RefCell::new(co { state: 0, i: 0 }));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5) {
            'for_body: {
                printf!(b"%d ", ({ gen_8((c.as_pointer()),) }));
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5) {
            'for_body: {
                printf!(b"%d %d ", ({ inner_9(i,) }), ({ in_switch_10(i,) }));
            }
            i.postfix_inc();
        }
    }
    printf!(b"%d\n", ({ unused_11(2,) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
