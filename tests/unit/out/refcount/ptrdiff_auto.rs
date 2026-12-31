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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
pub fn f_0(it: LvalueRef<Ptr<i32>>, mut n: isize, mut b: Ptr<i32>) -> isize {
    let it = it.as_pointer();
    let mut d: i64 = ((b).clone() - (it.read())) as i64;
    if if (d > 0_i64) {
        (n >= (d as isize))
    } else {
        (n <= (d as isize))
    } {
        return (((n as i64) - d) as isize);
    }
    return n;
}
pub fn g_1(mut a: Ptr<i32>, mut b: Ptr<i32>, mut n: i64, mut m: isize) -> i64 {
    let mut d: i64 = ((b).clone() - (a).clone()) as i64;
    let mut e: i64 = ((b).clone() - (a).clone()) as i64;
    let mut k: isize = (((b).clone() - (a).clone()) as i64 as isize);
    return ((((((((n >= d) as i32) + (((m >= (d as isize)) as i32) * 2))
        + (((m >= (e as isize)) as i32) * 4))
        + (((k <= (n as isize)) as i32) * 8))
        + ((((d as isize) == k) as i32) * 16))
        + (((d == e) as i32) * 32)) as i64);
}
pub fn test_df_2() {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new((0..5).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new(a.decay()));
    printf!(
        b"%d %d\n",
        (({
            f_0(
                LvalueRef::bind(p.as_pointer()),
                6_isize,
                a.decay().offset((5) as isize),
            )
        }) as i32),
        (({ g_1(a.decay(), a.decay().offset((3) as isize), 2_i64, 5_isize,) }) as i32)
    );
}
pub fn test_df2_3() {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new((0..5).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let mut p: Ptr<i32> = a.decay();
    let mut q: Ptr<i32> = a.decay().offset((3) as isize);
    let mut d: i64 = ((q).clone() - (p).clone()) as i64;
    let mut m: isize = 5_isize;
    let mut l: i64 = 5_i64;
    let mut b1: bool = (m >= (d as isize));
    let mut b2: bool = ((d as isize) >= m);
    let mut b3: bool = (d >= l);
    let mut b4: bool = (m >= (l as isize));
    let mut z: usize = ::std::mem::size_of::<i32>();
    let mut s: usize = 3_usize;
    let mut u: u64 = 4_u64;
    let mut b5: bool = (s < z);
    let mut b6: bool = (z < (u as usize));
    let mut b7: bool = (z < s);
    printf!(
        b"%d%d%d%d%d%d%d\n",
        (b1 as i32),
        (b2 as i32),
        (b3 as i32),
        (b4 as i32),
        (b5 as i32),
        (b6 as i32),
        (b7 as i32)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_df_2() });
    ({ test_df2_3() });
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
