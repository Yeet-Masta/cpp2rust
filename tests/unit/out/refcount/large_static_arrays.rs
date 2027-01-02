extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static heap_0: Value<Box<[i8]>> = Rc::new(RefCell::new(
        (0..25165824).map(|_| 0_i8).collect::<Box<[i8]>>(),
    ));
);
thread_local!(
    pub static grid_1: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(
        (0..2048)
            .map(|_| (0..1024).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
    ));
);
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8388616)]
pub struct anon_2 {
    #[offset(0)]
    pub n: i32,
    #[offset(8)]
    #[byte_size(8388608)]
    #[array_len(1048576)]
    pub d: Box<[f64]>,
}
thread_local!(
    pub static rec_3: Value<anon_2> = <Value<anon_2>>::default();
);
pub fn sieve_4(mut n: i32) -> i32 {
    let mut c: i32 = 0;
    {
        let mut i: i32 = 2;
        'loop_: while i <= n {
            'for_body: {
                if {
                    let __idx0 = (i) as usize;
                    comp_5.with(|rc| rc.borrow()[__idx0])
                } {
                    break 'for_body;
                }
                c.postfix_inc();
                {
                    let mut j: i64 = (i as i64) * (i as i64);
                    'loop_: while j <= (n as i64) {
                        'for_body: {
                            (*comp_5.with(Value::clone).borrow_mut())[(j) as usize] = true;
                        }
                        j += i as i64;
                    }
                }
            }
            i.postfix_inc();
        }
    }
    return c;
}
thread_local!(
    static comp_5: Value<Box<[bool]>> = Rc::new(RefCell::new(
        (0..10000001).map(|_| false).collect::<Box<[bool]>>(),
    ));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    index_first!(
        *heap_0.with(Value::clone).borrow_mut(),
        (::std::mem::size_of::<[i8; 25165824]>() as usize).wrapping_sub(1_usize)
    ) = 3_i8;
    (*grid_1.with(Value::clone).borrow_mut())[(2047) as usize][(1023) as usize] = 9;
    array_elem!(rec_3.with(|v| v.as_pointer()), d, (1 << 20) - 1).write(1.5_f64);
    (*rec_3.with(Value::clone).borrow_mut()).n = 2;
    {
        ((heap_0.with(|v| v.decay())).to_any()).memset((7) as u8, 100_usize);
        (heap_0.with(|v| v.decay())).to_any()
    };
    printf!(
        b"%d %d %d %g\n",
        ({
            let __idx0 =
                ((::std::mem::size_of::<[i8; 25165824]>() as usize).wrapping_sub(1_usize)) as usize;
            heap_0.with(|rc| rc.borrow()[__idx0])
        }) as i32,
        ({
            let __idx0 = (99) as usize;
            heap_0.with(|rc| rc.borrow()[__idx0])
        }) as i32,
        {
            let __idx0 = (2047) as usize;
            let __idx1 = (1023) as usize;
            grid_1.with(|rc| rc.borrow()[__idx0][__idx1])
        },
        array_elem!(rec_3.with(|v| v.as_pointer()), d, (1 << 20) - 1).read()
    );
    printf!(b"%d\n", { sieve_4(100000,) });
    let local: Value<Box<[i32]>> = Rc::new(RefCell::new(
        (0..300000).map(|_| 0_i32).collect::<Box<[i32]>>(),
    ));
    {
        let mut __tmp_0 = { (local.decay()).to_any() };
        (__tmp_0).memset((0) as u8, ::std::mem::size_of::<[i32; 300000]>());
        (__tmp_0).clone()
    };
    (*local.borrow_mut())[(299999) as usize] = 5;
    printf!(b"%d\n", (*local.borrow())[(299999) as usize]);
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = heap_0.with(|_| ());
    let _ = grid_1.with(|_| ());
    let _ = rec_3.with(|_| ());
}
