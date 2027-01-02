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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn check_1(mut begin: Ptr<i8>, mut limit: Ptr<i8>) {
    let mut limit8: Ptr<i8> = limit.offset(-((7) as isize));
    let mut fast: i32 = 0;
    let mut slow: i32 = 0;
    let mut p: Ptr<i8> = (begin).clone();
    'loop_: while { (p).clone() } < { (limit8).clone() } {
        p += 8;
        fast.prefix_inc();
    }
    'loop_: while { (p).clone() } < { (limit).clone() } {
        p.prefix_inc();
        slow.prefix_inc();
    }
    printf!(
        b"%d %d %d%d%d%d %td\n",
        fast,
        slow,
        ({ (begin).clone() } >= { (limit8).clone() }) as i32,
        ({ (limit8).clone() } <= { (begin).clone() }) as i32,
        ({ (limit8).clone() } > { (begin).clone() }) as i32,
        ({ (limit8).clone() } == { (begin).clone() }) as i32,
        ((limit8).clone() - (begin).clone()) as i64
    );
}
pub fn check_2(mut begin: Ptr<i32>, mut limit: Ptr<i32>) {
    let mut limit8: Ptr<i32> = limit.offset(-((7) as isize));
    let mut fast: i32 = 0;
    let mut slow: i32 = 0;
    let mut p: Ptr<i32> = (begin).clone();
    'loop_: while { (p).clone() } < { (limit8).clone() } {
        p += 8;
        fast.prefix_inc();
    }
    'loop_: while { (p).clone() } < { (limit).clone() } {
        p.prefix_inc();
        slow.prefix_inc();
    }
    printf!(
        b"%d %d %d%d%d%d %td\n",
        fast,
        slow,
        ({ (begin).clone() } >= { (limit8).clone() }) as i32,
        ({ (limit8).clone() } <= { (begin).clone() }) as i32,
        ({ (limit8).clone() } > { (begin).clone() }) as i32,
        ({ (limit8).clone() } == { (begin).clone() }) as i32,
        ((limit8).clone() - (begin).clone()) as i64
    );
}
pub fn check_3(mut begin: Ptr<f64>, mut limit: Ptr<f64>) {
    let mut limit8: Ptr<f64> = limit.offset(-((7) as isize));
    let mut fast: i32 = 0;
    let mut slow: i32 = 0;
    let mut p: Ptr<f64> = (begin).clone();
    'loop_: while { (p).clone() } < { (limit8).clone() } {
        p += 8;
        fast.prefix_inc();
    }
    'loop_: while { (p).clone() } < { (limit).clone() } {
        p.prefix_inc();
        slow.prefix_inc();
    }
    printf!(
        b"%d %d %d%d%d%d %td\n",
        fast,
        slow,
        ({ (begin).clone() } >= { (limit8).clone() }) as i32,
        ({ (limit8).clone() } <= { (begin).clone() }) as i32,
        ({ (limit8).clone() } > { (begin).clone() }) as i32,
        ({ (limit8).clone() } == { (begin).clone() }) as i32,
        ((limit8).clone() - (begin).clone()) as i64
    );
}
pub fn check_4(mut begin: Ptr<P>, mut limit: Ptr<P>) {
    let mut limit8: Ptr<P> = limit.offset(-((7) as isize));
    let mut fast: i32 = 0;
    let mut slow: i32 = 0;
    let mut p: Ptr<P> = (begin).clone();
    'loop_: while { (p).clone() } < { (limit8).clone() } {
        p += 8;
        fast.prefix_inc();
    }
    'loop_: while { (p).clone() } < { (limit).clone() } {
        p.prefix_inc();
        slow.prefix_inc();
    }
    printf!(
        b"%d %d %d%d%d%d %td\n",
        fast,
        slow,
        ({ (begin).clone() } >= { (limit8).clone() }) as i32,
        ({ (limit8).clone() } <= { (begin).clone() }) as i32,
        ({ (limit8).clone() } > { (begin).clone() }) as i32,
        ({ (limit8).clone() } == { (begin).clone() }) as i32,
        ((limit8).clone() - (begin).clone()) as i64
    );
}
pub fn check_5(mut begin: Ptr<u8>, mut limit: Ptr<u8>) {
    let mut limit8: Ptr<u8> = limit.offset(-((7) as isize));
    let mut fast: i32 = 0;
    let mut slow: i32 = 0;
    let mut p: Ptr<u8> = (begin).clone();
    'loop_: while { (p).clone() } < { (limit8).clone() } {
        p += 8;
        fast.prefix_inc();
    }
    'loop_: while { (p).clone() } < { (limit).clone() } {
        p.prefix_inc();
        slow.prefix_inc();
    }
    printf!(
        b"%d %d %d%d%d%d %td\n",
        fast,
        slow,
        ({ (begin).clone() } >= { (limit8).clone() }) as i32,
        ({ (limit8).clone() } <= { (begin).clone() }) as i32,
        ({ (limit8).clone() } > { (begin).clone() }) as i32,
        ({ (limit8).clone() } == { (begin).clone() }) as i32,
        ((limit8).clone() - (begin).clone()) as i64
    );
}
pub fn check_6(mut begin: Ptr<u16>, mut limit: Ptr<u16>) {
    let mut limit8: Ptr<u16> = limit.offset(-((7) as isize));
    let mut fast: i32 = 0;
    let mut slow: i32 = 0;
    let mut p: Ptr<u16> = (begin).clone();
    'loop_: while { (p).clone() } < { (limit8).clone() } {
        p += 8;
        fast.prefix_inc();
    }
    'loop_: while { (p).clone() } < { (limit).clone() } {
        p.prefix_inc();
        slow.prefix_inc();
    }
    printf!(
        b"%d %d %d%d%d%d %td\n",
        fast,
        slow,
        ({ (begin).clone() } >= { (limit8).clone() }) as i32,
        ({ (limit8).clone() } <= { (begin).clone() }) as i32,
        ({ (limit8).clone() } > { (begin).clone() }) as i32,
        ({ (limit8).clone() } == { (begin).clone() }) as i32,
        ((limit8).clone() - (begin).clone()) as i64
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut text: Ptr<i8> = Ptr::<i8>::from_string_literal(b"abcdef");
    {
        check_1((text).clone(), text.offset((6) as isize))
    };
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    {
        check_2(a.decay(), a.decay().offset((3) as isize))
    };
    object!(mut v, CxxVector<f64>, |v| CxxVector::construct(
        v,
        (5_usize,)
    ));
    {
        check_3((v).data(), (v).data().offset((5) as isize))
    };
    let q: Value<Box<[P]>> = Rc::new(RefCell::new(
        (0..2).map(|_| <P>::default()).collect::<Box<[P]>>(),
    ));
    {
        check_4(q.decay(), q.decay().offset((2) as isize))
    };
    {
        check_2(
            field_ptr!(q.decay().offset(0), x),
            (field_ptr!(q.decay().offset(0), x)).offset((1) as isize),
        )
    };
    let mut h: Ptr<u8> = Ptr::alloc_array((0..4_usize).map(|_| 0_u8).collect::<Box<[u8]>>());
    {
        check_5((h).clone(), h.offset((4) as isize))
    };
    {
        check_6(
            h.reinterpret_cast::<u16>(),
            h.offset((4) as isize).reinterpret_cast::<u16>(),
        )
    };
    h.delete();
    let mut l: AnyPtr = (text.offset(-((2) as isize))).to_any();
    printf!(b"%d\n", ({ (l).clone() } < { (text).to_any() }) as i32);
    0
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
