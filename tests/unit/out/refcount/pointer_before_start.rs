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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn check_0(mut begin: Ptr<i8>, mut limit: Ptr<i8>) {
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
pub fn check_1(mut begin: Ptr<i32>, mut limit: Ptr<i32>) {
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
pub fn check_2(mut begin: Ptr<f64>, mut limit: Ptr<f64>) {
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
pub fn check_3(mut begin: Ptr<P>, mut limit: Ptr<P>) {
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
pub fn check_4(mut begin: Ptr<u8>, mut limit: Ptr<u8>) {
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
pub fn check_5(mut begin: Ptr<u16>, mut limit: Ptr<u16>) {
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
        check_0((text).clone(), text.offset((6) as isize))
    };
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    {
        check_1(a.decay(), a.decay().offset((3) as isize))
    };
    object!(mut v, CxxVector<f64>, |v| CxxVector::construct(
        v,
        (5_usize,)
    ));
    {
        check_2((v).data(), (v).data().offset((5) as isize))
    };
    let q: Value<Box<[P]>> = Rc::new(RefCell::new(
        (0..2).map(|_| <P>::default()).collect::<Box<[P]>>(),
    ));
    {
        check_3(q.decay(), q.decay().offset((2) as isize))
    };
    {
        check_1(
            field_ptr!(q.decay().offset(0), x),
            (field_ptr!(q.decay().offset(0), x)).offset((1) as isize),
        )
    };
    let mut h: Ptr<u8> = Ptr::alloc_array((0..4_usize).map(|_| 0_u8).collect::<Box<[u8]>>());
    {
        check_4((h).clone(), h.offset((4) as isize))
    };
    {
        check_5(
            h.reinterpret_cast::<u16>(),
            h.offset((4) as isize).reinterpret_cast::<u16>(),
        )
    };
    h.delete();
    let mut l: AnyPtr = (text.offset(-((2) as isize))).to_any();
    printf!(b"%d\n", ({ (l).clone() } < { (text).to_any() }) as i32);
    0
}
pub fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<f64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub fn allocator_construct_8(_a0: LvalueRef<CxxAllocator<f64>>, mut object: Ptr<f64>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(0_f64);
        __p
    };
}
pub fn allocator_destroy_9(_a0: LvalueRef<CxxAllocator<f64>>, mut object: Ptr<f64>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
