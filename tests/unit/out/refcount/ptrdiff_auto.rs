extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn f_1(it: LvalueRef<Ptr<i32>>, mut n: isize, mut b: Ptr<i32>) -> isize {
    let it = it.as_pointer();
    let mut d: i64 = ((b).clone() - (it.read())) as i64;
    if if d > 0_i64 {
        n >= (d as isize)
    } else {
        n <= (d as isize)
    } {
        return ((n as i64) - d) as isize;
    }
    return n;
}
pub fn g_2(mut a: Ptr<i32>, mut b: Ptr<i32>, mut n: i64, mut m: isize) -> i64 {
    let mut d: i64 = ((b).clone() - (a).clone()) as i64;
    let mut e: i64 = ((b).clone() - (a).clone()) as i64;
    let mut k: isize = ((b).clone() - (a).clone()) as i64 as isize;
    return (((((((n >= d) as i32) + (((m >= (d as isize)) as i32) * 2))
        + (((m >= (e as isize)) as i32) * 4))
        + (((k <= (n as isize)) as i32) * 8))
        + ((((d as isize) == k) as i32) * 16))
        + (((d == e) as i32) * 32)) as i64;
}
pub fn test_df_3() {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new((0..5).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new(a.decay()));
    printf!(
        b"%d %d\n",
        ({
            f_1(
                LvalueRef::bind(p.as_pointer()),
                6_isize,
                a.decay().offset((5) as isize),
            )
        }) as i32,
        ({ g_2(a.decay(), a.decay().offset((3) as isize), 2_i64, 5_isize,) }) as i32
    );
}
pub fn test_df2_4() {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new((0..5).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let mut p: Ptr<i32> = a.decay();
    let mut q: Ptr<i32> = a.decay().offset((3) as isize);
    let mut d: i64 = ((q).clone() - (p).clone()) as i64;
    let mut m: isize = 5_isize;
    let mut l: i64 = 5_i64;
    let mut b1: bool = m >= (d as isize);
    let mut b2: bool = (d as isize) >= m;
    let mut b3: bool = d >= l;
    let mut b4: bool = m >= (l as isize);
    let mut z: usize = ::std::mem::size_of::<i32>();
    let mut s: usize = 3_usize;
    let mut u: u64 = 4_u64;
    let mut b5: bool = s < z;
    let mut b6: bool = z < (u as usize);
    let mut b7: bool = z < s;
    printf!(
        b"%d%d%d%d%d%d%d\n",
        b1 as i32,
        b2 as i32,
        b3 as i32,
        b4 as i32,
        b5 as i32,
        b6 as i32,
        b7 as i32
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_df_3()
    };
    {
        test_df2_4()
    };
    return 0;
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
