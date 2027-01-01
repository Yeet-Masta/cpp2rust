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
    #[bits(0, 3)]
    pub a: u32,
    #[offset(0)]
    #[bits(3, 5)]
    pub b: i32,
    #[offset(1)]
    #[bits(8, 1)]
    pub c: bool,
    #[offset(1)]
    #[bits(9, 40)]
    pub d: u64,
    #[offset(6)]
    #[bits(49, 4)]
    pub e: u8,
    #[offset(6)]
    #[bits(53, 3)]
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
    #[bits(0, 3)]
    pub a: u32,
    #[offset(0)]
    #[bits(3, 4)]
    pub b: i32,
}
impl Init {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        match ({ ((x as u32) & 0x7) }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.a = __value),
        };
        match ({ (((9) << 28) >> 28) }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.b = __value),
        };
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
        match ({ (nine as u32) }, { b.as_pointer() }) {
            (__tmp_0, __tmp_1) => __tmp_1.with_mut(|__tmp_1| {
                (*__tmp_1).a = ((__tmp_0) & 0x7);
            }),
        }
    };
    {
        match ({ -3_i32 }, { b.as_pointer() }) {
            (__tmp_2, __tmp_3) => __tmp_3.with_mut(|__tmp_3| {
                (*__tmp_3).b = (((__tmp_2) << 27) >> 27);
            }),
        }
    };
    {
        match ({ true }, { b.as_pointer() }) {
            (__tmp_4, __tmp_5) => __tmp_5.with_mut(|__tmp_5| {
                (*__tmp_5).c = __tmp_4;
            }),
        }
    };
    printf!(
        b"%d %d %d\n",
        ({ (*b.borrow()).a } as i32),
        { (*b.borrow()).b },
        ({ (*b.borrow()).c } as i32)
    );
    let mut r: i32 = (({
        match ({ 15_u32 }, { b.as_pointer() }) {
            (__tmp_6, __tmp_7) => __tmp_7.with_mut(|__tmp_7| {
                (*__tmp_7).a = ((__tmp_6) & 0x7);
                (*__tmp_7).a
            }),
        }
    }) as i32);
    {
        match ({ 17 }, { b.as_pointer() }) {
            (__tmp_8, __tmp_9) => __tmp_9.with_mut(|__tmp_9| {
                (*__tmp_9).b = (((__tmp_8) << 27) >> 27);
            }),
        }
    };
    printf!(b"%d %d %d\n", r, ({ (*b.borrow()).a } as i32), {
        (*b.borrow()).b
    });
    {
        match ({}, { b.as_pointer() }) {
            (_, __tmp_10) => __tmp_10.with_mut(|__tmp_10| {
                (*__tmp_10).a = (((*__tmp_10).a.wrapping_add(1)) & 0x7);
            }),
        }
    };
    printf!(b"%d ", ({ (*b.borrow()).a } as i32));
    {
        match ({}, { b.as_pointer() }) {
            (_, __tmp_11) => __tmp_11.with_mut(|__tmp_11| {
                (*__tmp_11).a = (((*__tmp_11).a.wrapping_sub(1)) & 0x7);
            }),
        }
    };
    printf!(b"%d ", ({ (*b.borrow()).a } as i32));
    printf!(
        b"%d %d ",
        {
            match ({}, { b.as_pointer() }) {
                (_, __tmp_12) => __tmp_12.with_mut(|__tmp_12| {
                    let __old = (*__tmp_12).a;
                    (*__tmp_12).a = (((*__tmp_12).a.wrapping_add(1)) & 0x7);
                    __old
                }),
            }
        },
        { (*b.borrow()).b }
    );
    printf!(
        b"%d\n",
        ({
            match ({}, { b.as_pointer() }) {
                (_, __tmp_13) => __tmp_13.with_mut(|__tmp_13| {
                    (*__tmp_13).a = (((*__tmp_13).a.wrapping_add(1)) & 0x7);
                    (*__tmp_13).a
                }),
            }
        } as i32)
    );
    {
        match ({ 13 }, { b.as_pointer() }) {
            (__tmp_14, __tmp_15) => __tmp_15.with_mut(|__tmp_15| {
                (*__tmp_15).a = (((((*__tmp_15).a as i32) + __tmp_14) as u32) & 0x7);
            }),
        }
    };
    {
        match ({ 3 }, { b.as_pointer() }) {
            (__tmp_16, __tmp_17) => __tmp_17.with_mut(|__tmp_17| {
                (*__tmp_17).b = ((((*__tmp_17).b * __tmp_16) << 27) >> 27);
            }),
        }
    };
    {
        match ({ !0_u64 }, { b.as_pointer() }) {
            (__tmp_18, __tmp_19) => __tmp_19.with_mut(|__tmp_19| {
                (*__tmp_19).d = ((__tmp_18) & 0xffffffffff);
            }),
        }
    };
    {
        match ({ 2_u64 }, { b.as_pointer() }) {
            (__tmp_20, __tmp_21) => __tmp_21.with_mut(|__tmp_21| {
                (*__tmp_21).d = (((*__tmp_21).d.wrapping_add(__tmp_20)) & 0xffffffffff);
            }),
        }
    };
    {
        match ({ 255_u8 }, { b.as_pointer() }) {
            (__tmp_22, __tmp_23) => __tmp_23.with_mut(|__tmp_23| {
                (*__tmp_23).e = ((__tmp_22) & 0xf);
            }),
        }
    };
    {
        match ({ 1 }, { b.as_pointer() }) {
            (__tmp_24, __tmp_25) => __tmp_25.with_mut(|__tmp_25| {
                (*__tmp_25).e = (((((*__tmp_25).e as i32) << __tmp_24) as u8) & 0xf);
            }),
        }
    };
    {
        match ({ 3_i8 }, { b.as_pointer() }) {
            (__tmp_26, __tmp_27) => __tmp_27.with_mut(|__tmp_27| {
                (*__tmp_27).f = (((__tmp_26) << 5) >> 5);
            }),
        }
    };
    {
        match ({}, { b.as_pointer() }) {
            (_, __tmp_28) => __tmp_28.with_mut(|__tmp_28| {
                (*__tmp_28).f = ((((*__tmp_28).f.wrapping_add(1)) << 5) >> 5);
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
                    match ({ 12 }, &(p)) {
                        (__tmp_29, __tmp_30) => __tmp_30.with_mut(|__tmp_30| {
                            (*__tmp_30).b = (((__tmp_29) << 27) >> 27);
                            (*__tmp_30).b
                        }),
                    }
                } as u32)
            },
            &(p),
        ) {
            (__tmp_31, __tmp_32) => __tmp_32.with_mut(|__tmp_32| {
                (*__tmp_32).a = ((__tmp_31) & 0x7);
            }),
        }
    };
    {
        match ({ 5 }, &(p)) {
            (__tmp_33, __tmp_34) => __tmp_34.with_mut(|__tmp_34| {
                (*__tmp_34).a = (((((*__tmp_34).a as i32) ^ __tmp_33) as u32) & 0x7);
            }),
        }
    };
    {
        match ({}, &(p)) {
            (_, __tmp_35) => __tmp_35.with_mut(|__tmp_35| {
                (*__tmp_35).b = ((((*__tmp_35).b.wrapping_sub(1)) << 27) >> 27);
            }),
        }
    };
    {
        match ({}, &(p)) {
            (_, __tmp_36) => __tmp_36.with_mut(|__tmp_36| {
                (*__tmp_36).b = ((((*__tmp_36).b.wrapping_sub(1)) << 27) >> 27);
            }),
        }
    };
    printf!(
        b"%d %d\n",
        (field!(p, a).read() as i32),
        field!(p, b).read()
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
            (__tmp_37, __tmp_38) => {
                (*__tmp_38) = (((((*__tmp_38) as i32) - __tmp_37) as u32) & 0x7);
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
            ({ side_1(LvalueRef::bind(n.as_pointer())) }).as_pointer()
        }) {
            (__tmp_39, __tmp_40) => __tmp_40.with_mut(|__tmp_40| {
                (*__tmp_40).a = ((__tmp_39) & 0x7);
            }),
        }
    };
    {
        match ({}, {
            ({ side_1(LvalueRef::bind(n.as_pointer())) }).as_pointer()
        }) {
            (_, __tmp_41) => __tmp_41.with_mut(|__tmp_41| {
                (*__tmp_41).a = (((*__tmp_41).a.wrapping_add(1)) & 0x7);
            }),
        }
    };
    {
        match ({ 8 }, {
            ({ side_1(LvalueRef::bind(n.as_pointer())) }).as_pointer()
        }) {
            (__tmp_42, __tmp_43) => __tmp_43.with_mut(|__tmp_43| {
                (*__tmp_43).a = (((((*__tmp_43).a as i32) | __tmp_42) as u32) & 0x7);
            }),
        }
    };
    printf!(
        b"%d %d\n",
        (*n.borrow()),
        ({ glob_0.with(|rc| *rc.borrow()).a } as i32)
    );
    {
        match ({ 6_u32 }, { b.as_pointer() }) {
            (__tmp_44, __tmp_45) => __tmp_45.with_mut(|__tmp_45| {
                (*__tmp_45).a = ((__tmp_44) & 0x7);
            }),
        }
    };
    'loop_: while ({ (*b.borrow()).a } != 0) {
        'for_body: {
            printf!(b"%d", ({ (*b.borrow()).a } as i32));
        }
        {
            match ({}, { b.as_pointer() }) {
                (_, __tmp_46) => __tmp_46.with_mut(|__tmp_46| {
                    (*__tmp_46).a = (((*__tmp_46).a.wrapping_add(1)) & 0x7);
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
