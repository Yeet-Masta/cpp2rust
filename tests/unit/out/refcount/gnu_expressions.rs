extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct flex {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    #[byte_size(0)]
    #[array_len(0)]
    pub data: Box<[i32]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct zero {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    #[byte_size(0)]
    #[array_len(0)]
    pub data: Box<[i32]>,
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct num {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl num {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
}
thread_local!(
    pub static counter_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn before_1() {
    counter_0.with(|rc| *rc.borrow_mut() = 100);
}
pub fn classify_2(mut c: i32) -> i32 {
    'switch: {
        match { c } {
            __v if __v >= ('a' as i32) && __v <= ('z' as i32) => {
                return 1;
            }
            __v if __v >= ('A' as i32) && __v <= ('Z' as i32) => {
                return 2;
            }
            __v if __v >= ('0' as i32) && __v <= ('9' as i32) => {
                return 3;
            }
            _ => {
                return 0;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub fn kr_3(mut a: i32, mut b: i8) -> i32 {
    return (a + (b as i32));
}
pub fn sum_4(mut n: i32, mut m: i32, mut a: Ptr<f64>) -> f64 {
    let mut s: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < m) {
                        'for_body: {
                            s += (elem!((a.offset(((i as i64) * (m as i64)) as isize)), j).read());
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn next_5() -> i32 {
    return (*(*counter_0.with(Value::clone).borrow_mut()).prefix_inc());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let __frame = ::libcc2rs::Frame::default();
    printf!(b"%d %d\n", counter_0.with(|rc| *rc.borrow()), {
        let mut _a: i32 = (3);
        let mut _b: i32 = ({ next_5() });
        if (_a > _b) { _a } else { _b }
    });
    let table: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([7, 7, 7, 7, 0_i32, 1])));
    printf!(
        b"%zu %d %d\n",
        (((::std::mem::size_of::<[i32; 6]>() as usize)
            .wrapping_div((::std::mem::size_of::<i32>() as usize)) as usize)
            .wrapping_add(
                ((0_usize).wrapping_mul((::std::mem::size_of::<[i8; 1]>() as usize)) as usize)
            )),
        (*table.borrow())[(2) as usize],
        (*table.borrow())[(4) as usize]
    );
    printf!(
        b"%s %s %s %s\n",
        Ptr::<i8>::from_string_literal(b"int"),
        Ptr::<i8>::from_string_literal(b"double"),
        Ptr::<i8>::from_string_literal(b"char *"),
        Ptr::<i8>::from_string_literal(b"other")
    );
    printf!(
        b"%d%d%d%d\n",
        ({ classify_2(('q' as i32),) }),
        ({ classify_2(('Q' as i32),) }),
        ({ classify_2(('5' as i32),) }),
        ({ classify_2(('-' as i32),) })
    );
    printf!(b"%d\n", ({ kr_3(1, (('A' as i32) as i8),) }));
    let mut n: i32 = 2;
    let mut m: i32 = 3;
    let vla: Value<Box<[f64]>> = Rc::new(RefCell::new(
        (0..((n as i64) * (m as i64)))
            .map(|_| 0_f64)
            .collect::<Box<[f64]>>(),
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < m) {
                        'for_body: {
                            elem!((vla.decay().offset(((i as i64) * (m as i64)) as isize)), j)
                                .write((((i * m) + j) as f64));
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    printf!(
        b"%g %zu %zu\n",
        ({ sum_4(n, m, vla.decay(),) }),
        ((((n as i64) * (m as i64)) as usize)
            .wrapping_mul((::std::mem::size_of::<f64>() as usize))),
        (((m as i64) as usize).wrapping_mul((::std::mem::size_of::<f64>() as usize)))
    );
    let mut pv: Ptr<f64> = vla.decay();
    printf!(
        b"%g\n",
        (elem!((pv.offset((1_i64 * (m as i64)) as isize)), 2).read())
    );
    let mut s: Ptr<i8> = __frame.alloca(8_usize).reinterpret_cast::<i8>();
    {
        let mut __s = (Ptr::<i8>::from_string_literal(b"alloca")).to_c_u8_bytes();
        __s.push(0);
        (s).write_c_bytes(&__s);
        ((s).clone())
    };
    {
        let mut __bytes = (s).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    let mut k: i32 = {
        let __tmp_0 = ({ next_5() });
        if (__tmp_0 != 0) { __tmp_0 } else { 5 }
    };
    let mut l: i32 = if (0 != 0) { 0 } else { 6 };
    printf!(b"%d %d\n", k, l);
    let u: Value<num> = Rc::new(RefCell::new({
        let __u: Value<num> = Rc::new(RefCell::new(<num as ZeroInitialization>::zero_init()));
        num::f(__u.as_pointer()).write(1_f32);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
    printf!(b"%#x\n", (num::i(u.as_pointer()).read()));
    let mut fl: Ptr<flex> = libcc2rs::c_malloc(
        ((4usize as usize).wrapping_add(
            ((3_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as usize),
        )),
    )
    .reinterpret_cast::<flex>();
    field!(fl, n).write(3);
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                array_elem!(fl, data, i).write(i);
            }
            i.prefix_inc();
        }
    }
    printf!(b"%d %zu\n", (array_elem!(fl, data, 2).read()), 4usize);
    libcc2rs::c_free(((fl).to_any()));
    let mut big: i128 = ((1 as i128) << 100);
    printf!(
        b"%llx %d\n",
        ((big >> 64) as u64),
        (1_u64).leading_zeros() as i32
    );
    {
        goto_block!({
            '__entry: {
                {
                    let mut i: i32 = 0;
                    'loop_: while true {
                        'for_body: {
                            if (i == 3) {
                                goto!('out);
                            }
                        }
                        i.prefix_inc();
                    }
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
            }
        });
    }
    let mut x: i32 = 5;
    let __rhs = ({
        x.postfix_inc();
        x
    } + {
        let mut y: i32 = x;
        (y * 2)
    });
    x = __rhs;
    printf!(b"%d\n", x);
    printf!(b"%s\n", Ptr::<i8>::from_string_literal(b"main"));
    printf!(
        b"%d %d\n",
        (255_u32).count_ones() as i32,
        (((x > 1) as i32) as i64)
    );
    let over: Value<i32> = Rc::new(RefCell::new(0_i32));
    printf!(
        b"%d",
        (::libcc2rs::add_overflow(2147483647, 1, (over.as_pointer())) as i32)
    );
    printf!(b" %d\n", (*over.borrow()));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    before_1();
    let _ = counter_0.with(|_| ());
}
