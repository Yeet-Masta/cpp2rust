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
#[byte_size(16)]
pub struct Bits {
    #[offset(0)]
    pub a: u32,
    #[offset(0)]
    pub b: i32,
    #[offset(1)]
    pub c: bool,
    #[offset(1)]
    pub d: u64,
    #[offset(6)]
    pub e: u8,
    #[offset(6)]
    pub f: i8,
    #[offset(8)]
    pub g: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Init {
    #[offset(0)]
    pub a: u32,
    #[offset(0)]
    pub b: i32,
}
impl Init {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, a).write(((x as u32) & 0x7));
        field!(this, b).write((((9) << 28) >> 28));
    }
}
thread_local!(
    pub static glob_0: Value<Bits> = Rc::new(RefCell::new(<Bits>::default()));
);
pub fn side_1(n: LvalueRef<i32>) -> LvalueRef<Bits> {
    let n = n.as_pointer();
    n.with_mut(|__v| __v.postfix_inc());
    return LvalueRef::bind(glob_0.with(|v| v.as_pointer()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut nine: i32 = 9;
    let b: Value<Bits> = Rc::new(RefCell::new(<Bits>::default()));
    {
        match ({ (nine as u32) }, { field_ptr!(b.as_pointer(), a) }) {
            (__tmp_0, __tmp_1) => __tmp_1.with_mut(|__tmp_1| {
                (*__tmp_1) = ((__tmp_0) & 0x7);
            }),
        }
    };
    (*b.borrow_mut()).b = -3_i32;
    (*b.borrow_mut()).c = true;
    printf!(
        b"%d %d %d\n",
        ({ (*b.borrow()).a } as i32),
        { (*b.borrow()).b },
        ({ (*b.borrow()).c } as i32)
    );
    let mut r: i32 = (({
        match ({ 15_u32 }, { field_ptr!(b.as_pointer(), a) }) {
            (__tmp_2, __tmp_3) => __tmp_3.with_mut(|__tmp_3| {
                (*__tmp_3) = ((__tmp_2) & 0x7);
                (*__tmp_3)
            }),
        }
    }) as i32);
    {
        match ({ 17 }, { field_ptr!(b.as_pointer(), b) }) {
            (__tmp_4, __tmp_5) => __tmp_5.with_mut(|__tmp_5| {
                (*__tmp_5) = (((__tmp_4) << 27) >> 27);
            }),
        }
    };
    printf!(b"%d %d %d\n", r, ({ (*b.borrow()).a } as i32), {
        (*b.borrow()).b
    });
    {
        match ({}, { field_ptr!(b.as_pointer(), a) }) {
            (_, __tmp_6) => __tmp_6.with_mut(|__tmp_6| {
                (*__tmp_6) = (((*__tmp_6).wrapping_add(1)) & 0x7);
            }),
        }
    };
    printf!(b"%d ", ({ (*b.borrow()).a } as i32));
    {
        match ({}, { field_ptr!(b.as_pointer(), a) }) {
            (_, __tmp_7) => __tmp_7.with_mut(|__tmp_7| {
                (*__tmp_7) = (((*__tmp_7).wrapping_sub(1)) & 0x7);
            }),
        }
    };
    printf!(b"%d ", ({ (*b.borrow()).a } as i32));
    printf!(
        b"%d %d ",
        {
            match ({}, { field_ptr!(b.as_pointer(), a) }) {
                (_, __tmp_8) => __tmp_8.with_mut(|__tmp_8| {
                    let __old = (*__tmp_8);
                    (*__tmp_8) = (((*__tmp_8).wrapping_add(1)) & 0x7);
                    __old
                }),
            }
        },
        { (*b.borrow()).b }
    );
    printf!(
        b"%d\n",
        ({
            match ({}, { field_ptr!(b.as_pointer(), a) }) {
                (_, __tmp_9) => __tmp_9.with_mut(|__tmp_9| {
                    (*__tmp_9) = (((*__tmp_9).wrapping_add(1)) & 0x7);
                    (*__tmp_9)
                }),
            }
        } as i32)
    );
    {
        match ({ 13 }, { field_ptr!(b.as_pointer(), a) }) {
            (__tmp_10, __tmp_11) => __tmp_11.with_mut(|__tmp_11| {
                (*__tmp_11) = (((((*__tmp_11) as i32) + __tmp_10) as u32) & 0x7);
            }),
        }
    };
    {
        match ({ 3 }, { field_ptr!(b.as_pointer(), b) }) {
            (__tmp_12, __tmp_13) => __tmp_13.with_mut(|__tmp_13| {
                (*__tmp_13) = ((((*__tmp_13) * __tmp_12) << 27) >> 27);
            }),
        }
    };
    {
        match ({ !0_u64 }, { field_ptr!(b.as_pointer(), d) }) {
            (__tmp_14, __tmp_15) => __tmp_15.with_mut(|__tmp_15| {
                (*__tmp_15) = ((__tmp_14) & 0xffffffffff);
            }),
        }
    };
    {
        match ({ 2_u64 }, { field_ptr!(b.as_pointer(), d) }) {
            (__tmp_16, __tmp_17) => __tmp_17.with_mut(|__tmp_17| {
                (*__tmp_17) = (((*__tmp_17).wrapping_add(__tmp_16)) & 0xffffffffff);
            }),
        }
    };
    {
        match ({ 255_u8 }, { field_ptr!(b.as_pointer(), e) }) {
            (__tmp_18, __tmp_19) => __tmp_19.with_mut(|__tmp_19| {
                (*__tmp_19) = ((__tmp_18) & 0xf);
            }),
        }
    };
    {
        match ({ 1 }, { field_ptr!(b.as_pointer(), e) }) {
            (__tmp_20, __tmp_21) => __tmp_21.with_mut(|__tmp_21| {
                (*__tmp_21) = (((((*__tmp_21) as i32) << __tmp_20) as u8) & 0xf);
            }),
        }
    };
    (*b.borrow_mut()).f = 3_i8;
    {
        match ({}, { field_ptr!(b.as_pointer(), f) }) {
            (_, __tmp_22) => __tmp_22.with_mut(|__tmp_22| {
                (*__tmp_22) = ((((*__tmp_22).wrapping_add(1)) << 5) >> 5);
            }),
        }
    };
    printf!(
        b"%d %d %llu %d %d\n",
        ({ (*b.borrow()).a } as i32),
        { (*b.borrow()).b },
        { (*b.borrow()).d },
        ({ (*b.borrow()).e } as i32),
        ({ (*b.borrow()).f } as i32)
    );
    let mut p: Ptr<Bits> = (b.as_pointer());
    {
        match (
            {
                ({
                    field!(p, b).write(12);
                    p.with(|__s| __s.b)
                } as u32)
            },
            { field_ptr!(p, a) },
        ) {
            (__tmp_23, __tmp_24) => __tmp_24.with_mut(|__tmp_24| {
                (*__tmp_24) = ((__tmp_23) & 0x7);
            }),
        }
    };
    {
        match ({ 5 }, { field_ptr!(p, a) }) {
            (__tmp_25, __tmp_26) => __tmp_26.with_mut(|__tmp_26| {
                (*__tmp_26) = (((((*__tmp_26) as i32) ^ __tmp_25) as u32) & 0x7);
            }),
        }
    };
    {
        match ({}, { field_ptr!(p, b) }) {
            (_, __tmp_27) => __tmp_27.with_mut(|__tmp_27| {
                (*__tmp_27) = ((((*__tmp_27).wrapping_sub(1)) << 27) >> 27);
            }),
        }
    };
    {
        match ({}, { field_ptr!(p, b) }) {
            (_, __tmp_28) => __tmp_28.with_mut(|__tmp_28| {
                (*__tmp_28) = ((((*__tmp_28).wrapping_sub(1)) << 27) >> 27);
            }),
        }
    };
    printf!(
        b"%d %d\n",
        (p.with(|__s| __s.a) as i32),
        p.with(|__s| __s.b)
    );
    let mut i: Bits = Bits {
        a: (10_u32 & 7_u32),
        b: 3,
        c: false,
        d: 5_u64,
        e: 6_u8,
        f: 1_i8,
        g: 4,
    };
    {
        match ({ 6 }, &mut (i.a)) {
            (__tmp_29, __tmp_30) => {
                (*__tmp_30) = (((((*__tmp_30) as i32) - __tmp_29) as u32) & 0x7);
            }
        }
    };
    printf!(b"%d %d\n", (i.a as i32), i.g);
    object!(x, Init::constructor_1(nine));
    printf!(b"%d %d\n", ({ (*x.borrow()).a } as i32), {
        (*x.borrow()).b
    });
    let mut l: Bits = Bits {
        a: ((nine as u32) & 0x7),
        b: 0_i32,
        c: false,
        d: 0_u64,
        e: 0_u8,
        f: 0_i8,
        g: 0_i32,
    };
    printf!(b"%d\n", (l.a as i32));
    let n: Value<i32> = Rc::new(RefCell::new(0));
    {
        match ({ 12_u32 }, {
            field_ptr!(
                ({ side_1(LvalueRef::bind(n.as_pointer()),) }).as_pointer(),
                a
            )
        }) {
            (__tmp_31, __tmp_32) => __tmp_32.with_mut(|__tmp_32| {
                (*__tmp_32) = ((__tmp_31) & 0x7);
            }),
        }
    };
    {
        match ({}, {
            field_ptr!(
                ({ side_1(LvalueRef::bind(n.as_pointer()),) }).as_pointer(),
                a
            )
        }) {
            (_, __tmp_33) => __tmp_33.with_mut(|__tmp_33| {
                (*__tmp_33) = (((*__tmp_33).wrapping_add(1)) & 0x7);
            }),
        }
    };
    {
        match ({ 8 }, {
            field_ptr!(
                ({ side_1(LvalueRef::bind(n.as_pointer()),) }).as_pointer(),
                a
            )
        }) {
            (__tmp_34, __tmp_35) => __tmp_35.with_mut(|__tmp_35| {
                (*__tmp_35) = (((((*__tmp_35) as i32) | __tmp_34) as u32) & 0x7);
            }),
        }
    };
    printf!(
        b"%d %d\n",
        (*n.borrow()),
        ({ glob_0.with(|rc| *rc.borrow()).a } as i32)
    );
    (*b.borrow_mut()).a = 6_u32;
    'loop_: while ({ (*b.borrow()).a } != 0) {
        'for_body: {
            printf!(b"%d", ({ (*b.borrow()).a } as i32));
        }
        {
            match ({}, { field_ptr!(b.as_pointer(), a) }) {
                (_, __tmp_36) => __tmp_36.with_mut(|__tmp_36| {
                    (*__tmp_36) = (((*__tmp_36).wrapping_add(1)) & 0x7);
                }),
            }
        };
    }
    printf!(b"\n");
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = glob_0.with(|_| ());
}
