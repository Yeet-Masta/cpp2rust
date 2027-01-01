extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(128)]
pub struct cpu_set_t {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(16)]
    pub __bits: Box<[u64]>,
}
pub fn v1_0() {
    let c: Value<cpu_set_t> = <Value<cpu_set_t>>::default();
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        {
            let mut __tmp_0 = { (c.as_pointer()).to_any() };
            (__tmp_0).memset(('\0' as i32) as u8, 128usize);
            (__tmp_0).clone()
        };
    }
    ({
        let mut __cpu: usize = (3) as usize;
        if (__cpu).wrapping_div(8_usize) < (128usize) {
            {
                elem!(
                    (array_field_ptr!(c.as_pointer(), __bits)).reinterpret_cast::<u64>(),
                    ((__cpu) as u64).wrapping_div(
                        ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64
                    )
                )
                .with_mut(|__v| {
                    *__v = *__v
                        | ((1 as u64)
                            << (((__cpu) as u64).wrapping_rem(
                                ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize))
                                    as u64,
                            )))
                })
            };
        } else {
        }
    });
    printf!(b"%d\n", {
        __sched_cpucount_foreign(128usize, c.as_pointer())
    });
}
pub fn v2_1() {
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    {
        if a != 0 {
            b |= 4;
        } else {
        }
    };
    {
        let mut z: i32 = 3;
        if a != 0 {
            b += z;
        } else {
        }
    };
    &({
        if a != 0 {
            b += 1;
        } else {
        }
    });
    printf!(b"%d\n", b);
}
pub fn v3_2() {
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let mut c: i32 = {
        if a != 0 {
            {
                b |= 4;
                b
            }
        } else {
            0
        }
    };
    let mut d: i64 = {
        let mut z: i32 = 1;
        if !(a != 0) {
            0
        } else {
            {
                b += z;
                b
            }
        }
    } as i64;
    {
        if a != 0 {
            b = 1;
        } else {
        }
    };
    'loop_: while b < 5 {
        'for_body: {
            c.postfix_inc();
        }
        {
            if a != 0 {
                b.prefix_inc();
            } else {
            }
        };
    }
    printf!(b"%d %ld %d\n", c, d, b);
}
pub fn v4_3() {
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    if a != 0 {
        b = 7;
    } else {
    };
    if a != 0 {
        {
            if a != 0 {
                b = 7;
            } else {
            }
        };
    } else {
        {
            0
        };
    }
    {
        a;
        {
            if a != 0 {
                b.postfix_inc();
            } else {
            }
        }
    };
    if a != 0 {
        {
            if a != 0 {
                b.postfix_inc();
            } else {
            }
        };
    } else {
    };
    printf!(b"%d\n", b);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        v1_0()
    };
    {
        v2_1()
    };
    {
        v3_2()
    };
    {
        v4_3()
    };
    0
}
libcc2rs::foreign_struct!(cpu_set_t);
::libcc2rs::foreign_function!(__sched_cpucount_foreign = __sched_cpucount(a0: usize , a1: Ptr< cpu_set_t > , ) -> i32 );
pub fn __cpp2rust_init_globals() {}
