#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Agg_ {
    __empty: u8,
}
impl std_default_delete_Agg_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Agg) {
        let this = (this.as_ptr() as *const std_default_delete_Agg_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Agg>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_ {
    pub pointer_: *mut Agg,
}
impl std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Agg) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Agg) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_);
        let mut deleter: std_default_delete_Agg_ = <std_default_delete_Agg_>::default();
        std_default_delete_Agg_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Agg__std_default_delete_Agg__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Agg) {
        std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_Agg__std_default_delete_Agg__ {
    data_: std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_,
}
impl std_unique_ptr_Agg__std_default_delete_Agg__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Agg {
        let this = (this.as_ptr() as *const std_unique_ptr_Agg__std_default_delete_Agg__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Agg__std_default_delete_Agg__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Agg__std_default_delete_Agg__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Agg = (*this).data_.pointer_;
                std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_Agg__std_default_delete_Agg__,
    args: LvalueRef<Agg>,
) {
    let args = (args.as_ptr() as *mut Agg);
    std_unique_ptr_Agg__std_default_delete_Agg__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args).clone())) as *mut Agg),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Item {
    pub name: Vec<libc::c_char>,
    __bits0: [u8; 8],
    pub note: Vec<libc::c_char>,
}
impl Item {
    pub unsafe fn constructor_1(
        this: *mut Self,
        n: ParameterObject<Vec<libc::c_char>>,
        mut p: i32,
    ) {
        let n = (n.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).name).write(std::mem::replace((&mut (*n)), vec![0]));
        (&raw mut (*this).__bits0).write([0; 8]);
        (*this).__bits0.set_bits::<u32>(0, 10, 700_u32);
        (*this).__bits0.set_bits::<bool>(10, 1, true);
        (*this).__bits0.set_bits::<i32>(11, 4, p);
        (&raw mut (*this).note).write(
            std::slice::from_raw_parts(
                (c"n".as_ptr()),
                (0..).take_while(|&i| *(c"n".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this).name).write(vec![0]);
        (&raw mut (*this).__bits0).write([0; 8]);
        (*this).__bits0.set_bits::<u32>(0, 10, 700_u32);
        (*this).__bits0.set_bits::<bool>(10, 1, true);
        (*this).__bits0.set_bits::<i32>(11, 4, -1_i32);
        (&raw mut (*this).note).write(vec![0]);
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<Item>) {
        let _a0 = (_a0.as_ptr() as *mut Item);
        (&raw mut (*this).name).write(std::mem::replace((&mut (*_a0).name), vec![0]));
        (&raw mut (*this).__bits0).write([0; 8]);
        (*this)
            .__bits0
            .set_bits::<u32>(0, 10, (*_a0).__bits0.bits::<u32>(0, 10));
        (*this)
            .__bits0
            .set_bits::<bool>(10, 1, (*_a0).__bits0.bits::<bool>(10, 1));
        (*this)
            .__bits0
            .set_bits::<i32>(11, 4, (*_a0).__bits0.bits::<i32>(11, 4));
        (&raw mut (*this).note).write(std::mem::replace((&mut (*_a0).note), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Agg {
    pub s: Vec<libc::c_char>,
    __bits0: [u8; 8],
    pub t: Vec<libc::c_char>,
}
impl Agg {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Agg>) {
        let _a0 = (_a0.as_ptr() as *mut Agg);
        (&raw mut (*this).s).write(std::mem::replace((&mut (*_a0).s), vec![0]));
        (&raw mut (*this).__bits0).write([0; 8]);
        (*this)
            .__bits0
            .set_bits::<u32>(0, 3, (*_a0).__bits0.bits::<u32>(0, 3));
        (*this)
            .__bits0
            .set_bits::<u32>(3, 13, (*_a0).__bits0.bits::<u32>(3, 13));
        (&raw mut (*this).t).write(std::mem::replace((&mut (*_a0).t), vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(vec![0]);
        (&raw mut (*this).__bits0).write([0; 8]);
        (*this).__bits0.set_bits::<u32>(0, 3, 0_u32);
        (*this).__bits0.set_bits::<u32>(3, 13, 0_u32);
        (&raw mut (*this).t).write(vec![0]);
    }
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer_In {
    __bits0: [u8; 2],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer {
    pub k: i32,
    pub in_: [Outer_In; 2],
    pub next: *mut Outer_In,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Only {
    pub x: i32,
    __bits0: [u8; 1],
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Lead {
    __bits0: [u8; 1],
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Wide {
    __bits0: [u8; 17],
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct T_5_ {
    __bits0: [u8; 4],
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Cmp {
    __bits0: [u8; 1],
}
impl Cmp {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Cmp>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const Cmp);
        let _a0 = (_a0.as_ptr() as *const Cmp);
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                    &((*this).__bits0.bits::<u32>(0, 2) as i32),
                    &((*_a0).__bits0.bits::<u32>(0, 2) as i32),
                ));
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                    &((*this).__bits0.bits::<i32>(2, 6)),
                    &((*_a0).__bits0.bits::<i32>(2, 6)),
                ));
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Cmp>>) -> bool {
        let this = (this.as_ptr() as *const Cmp);
        let _a0 = (_a0.as_ptr() as *const Cmp);
        return (((*this).__bits0.bits::<u32>(0, 2) as i32)
            == ((*_a0).__bits0.bits::<u32>(0, 2) as i32))
            && (((*this).__bits0.bits::<i32>(2, 6)) == ((*_a0).__bits0.bits::<i32>(2, 6)));
    }
}
pub static mut side_1: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0 });
pub unsafe fn pick_2(i: LvalueRef<Item>) -> LvalueRef<Item> {
    let i = (i.as_ptr() as *mut Item);
    (*libcc2rs::LazyStatic::get(&raw mut side_1)).prefix_inc();
    return LvalueRef::bind(i);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(i, (Item), |i| {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Item::constructor_1(
            i,
            ParameterObject::bind(temporary!(
                __tmp_0 = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            )),
            -3_i32,
        )
    });
    object!(j, Item::constructor_2());
    libc::printf(
        c"%s %u %d %d %s %d\n".as_ptr() as *const libc::c_char,
        ((i.name).as_ptr()),
        (i.__bits0.bits::<u32>(0, 10) as i32),
        (i.__bits0.bits::<bool>(10, 1) as i32),
        (i.__bits0.bits::<i32>(11, 4)),
        ((i.note).as_ptr()),
        (j.__bits0.bits::<i32>(11, 4)),
    );
    match (
        { 400 },
        &mut ((*((pick_2(LvalueRef::bind(&mut i))).as_ptr() as *mut Item)).__bits0),
    ) {
        (__tmp_1, __tmp_2) => {
            (*__tmp_2).set_bits::<u32>(
                0,
                10,
                (((*__tmp_2).bits::<u32>(0, 10) as i32) + __tmp_1) as u32,
            );
        }
    };
    match (
        {
            ((((*((pick_2(LvalueRef::bind(&mut i))).as_ptr() as *mut Item))
                .__bits0
                .bits::<u32>(0, 10) as i32)
                + (1)) as u32)
        },
        &mut ((*((pick_2(LvalueRef::bind(&mut i))).as_ptr() as *mut Item)).__bits0),
    ) {
        (__tmp_3, __tmp_4) => {
            (*__tmp_4).set_bits::<u32>(0, 10, __tmp_3);
        }
    };
    match (
        { ((*libcc2rs::LazyStatic::get(&raw mut side_1)) > (5)) },
        &mut ((*((pick_2(LvalueRef::bind(&mut i))).as_ptr() as *mut Item)).__bits0),
    ) {
        (__tmp_5, __tmp_6) => {
            (*__tmp_6).set_bits::<bool>(10, 1, __tmp_5);
        }
    };
    libc::printf(
        c"%u %d %d\n".as_ptr() as *const libc::c_char,
        (i.__bits0.bits::<u32>(0, 10) as i32),
        (i.__bits0.bits::<bool>(10, 1) as i32),
        (*libcc2rs::LazyStatic::get(&raw mut side_1)),
    );
    let mut a: Agg = Agg {
        s: std::slice::from_raw_parts(
            (c"s".as_ptr()),
            (0..).take_while(|&i| *(c"s".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec(),
        __bits0: [0u8; 8]
            .with_bits::<u32>(0, 3, (((9) & (7)) as u32))
            .with_bits::<u32>(3, 13, 5000_u32),
        t: std::slice::from_raw_parts(
            (c"t".as_ptr()),
            (0..).take_while(|&i| *(c"t".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec(),
    };
    let _dtor_a = DestroyGuard::new(&raw mut a);
    let mut c: Agg = a.clone();
    let _dtor_c = DestroyGuard::new(&raw mut c);
    match ({}, &mut (c.__bits0)) {
        (_, __tmp_7) => {
            (*__tmp_7).set_bits::<u32>(3, 13, (*__tmp_7).bits::<u32>(3, 13).wrapping_add(1));
        }
    };
    object!(p, (std_unique_ptr_Agg__std_default_delete_Agg__), |p| {
        make_unique_0(p, LvalueRef::bind(&mut c))
    });
    match (
        { 7 },
        &mut ((*std_unique_ptr_Agg__std_default_delete_Agg__::operator_arrow(LvalueRef::bind(
            &raw const p,
        )))
        .__bits0),
    ) {
        (__tmp_8, __tmp_9) => {
            (*__tmp_9).set_bits::<u32>(
                0,
                3,
                (((*__tmp_9).bits::<u32>(0, 3) as i32) ^ __tmp_8) as u32,
            );
        }
    };
    libc::printf(
        c"%u %u %s %u %u\n".as_ptr() as *const libc::c_char,
        (a.__bits0.bits::<u32>(0, 3) as i32),
        (a.__bits0.bits::<u32>(3, 13) as i32),
        (((*std_unique_ptr_Agg__std_default_delete_Agg__::operator_arrow(LvalueRef::bind(
            &raw const p,
        )))
        .t)
            .as_ptr()),
        ((*std_unique_ptr_Agg__std_default_delete_Agg__::operator_arrow(LvalueRef::bind(
            &raw const p,
        )))
        .__bits0
        .bits::<u32>(0, 3) as i32),
        ((*std_unique_ptr_Agg__std_default_delete_Agg__::operator_arrow(LvalueRef::bind(
            &raw const p,
        )))
        .__bits0
        .bits::<u32>(3, 13) as i32),
    );
    let mut o: Outer = Outer {
        k: 1,
        in_: [
            Outer_In {
                __bits0: [0u8; 2]
                    .with_bits::<u32>(0, 4, 2_u32)
                    .with_bits::<u32>(4, 12, 3_u32),
            },
            Outer_In {
                __bits0: [0u8; 2]
                    .with_bits::<u32>(0, 4, 4_u32)
                    .with_bits::<u32>(4, 12, 5_u32),
            },
        ],
        next: std::ptr::null_mut(),
    };
    o.next = (&mut o.in_[(1) as usize] as *mut Outer_In);
    match ({ 700 }, &mut ((*o.next).__bits0)) {
        (__tmp_10, __tmp_11) => {
            (*__tmp_11).set_bits::<u32>(
                4,
                12,
                (((*__tmp_11).bits::<u32>(4, 12) as i32) * __tmp_10) as u32,
            );
        }
    };
    match (
        {
            (match ({}, &mut ((*o.next).__bits0)) {
                (_, __tmp_12) => {
                    let __old = (*__tmp_12).bits::<u32>(0, 4);
                    (*__tmp_12).set_bits::<u32>(
                        0,
                        4,
                        (*__tmp_12).bits::<u32>(0, 4).wrapping_sub(1),
                    );
                    __old
                }
            })
            .wrapping_add(20_u32)
        },
        &mut (o.in_[(0) as usize].__bits0),
    ) {
        (__tmp_13, __tmp_14) => {
            (*__tmp_14).set_bits::<u32>(0, 4, __tmp_13);
        }
    };
    libc::printf(
        c"%d %d %d %zu\n".as_ptr() as *const libc::c_char,
        (o.in_[(0) as usize].__bits0.bits::<u32>(0, 4) as i32),
        (o.in_[(1) as usize].__bits0.bits::<u32>(4, 12) as i32),
        (o.in_[(1) as usize].__bits0.bits::<u32>(0, 4) as i32),
        (::std::mem::size_of::<Outer>()),
    );
    libc::printf(
        c"%zu %zu %zu %zu\n".as_ptr() as *const libc::c_char,
        (::std::mem::size_of::<Only>()),
        (::std::mem::size_of::<Lead>()),
        (::std::mem::size_of::<Wide>()),
        (::std::mem::size_of::<T_5_>()),
    );
    let mut w: Wide = Wide {
        __bits0: [0u8; 17]
            .with_bits::<u64>(0, 64, !0_u64)
            .with_bits::<u64>(64, 33, ((1_u64) << (32)))
            .with_bits::<u64>(97, 31, 77_u64)
            .with_bits::<bool>(128, 1, true),
    };
    match ({ 1 }, &mut (w.__bits0)) {
        (__tmp_15, __tmp_16) => {
            (*__tmp_16).set_bits::<u64>(0, 64, (*__tmp_16).bits::<u64>(0, 64) >> (__tmp_15 as u64));
        }
    };
    match ({ 5_u64 }, &mut (w.__bits0)) {
        (__tmp_17, __tmp_18) => {
            (*__tmp_18).set_bits::<u64>(64, 33, (*__tmp_18).bits::<u64>(64, 33) | __tmp_17);
        }
    };
    match ({ 78 }, &mut (w.__bits0)) {
        (__tmp_19, __tmp_20) => {
            (*__tmp_20).set_bits::<u64>(
                97,
                31,
                (((*__tmp_20).bits::<u64>(97, 31) as i32) - __tmp_19) as u64,
            );
        }
    };
    libc::printf(
        c"%llx %llx %llx %d\n".as_ptr() as *const libc::c_char,
        (w.__bits0.bits::<u64>(0, 64)),
        (w.__bits0.bits::<u64>(64, 33)),
        (w.__bits0.bits::<u64>(97, 31)),
        (w.__bits0.bits::<bool>(128, 1) as i32),
    );
    let mut t: T_5_ = <T_5_>::default();
    match ({ 33_u32 }, &mut (t.__bits0)) {
        (__tmp_21, __tmp_22) => {
            (*__tmp_22).set_bits::<u32>(0, 5, __tmp_21);
        }
    };
    match ({ !0_u32 }, &mut (t.__bits0)) {
        (__tmp_23, __tmp_24) => {
            (*__tmp_24).set_bits::<u32>(5, 27, __tmp_23);
        }
    };
    libc::printf(
        c"%u %u\n".as_ptr() as *const libc::c_char,
        (t.__bits0.bits::<u32>(0, 5) as i32),
        (t.__bits0.bits::<u32>(5, 27) as i32),
    );
    let mut x: Cmp = Cmp {
        __bits0: [0u8; 1]
            .with_bits::<u32>(0, 2, 1_u32)
            .with_bits::<i32>(2, 6, -4_i32),
    };
    let mut y: Cmp = Cmp {
        __bits0: [0u8; 1]
            .with_bits::<u32>(0, 2, 1_u32)
            .with_bits::<i32>(2, 6, 3),
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (libcc2rs::is_lt((Cmp::operator_cmp(LvalueRef::bind(&raw const x), LvalueRef::bind(&y))))
            as i32),
        (Cmp::operator_eq(LvalueRef::bind(&raw const x), LvalueRef::bind(&y)) as i32),
    );
    object!(v, (CxxVector<Item>), |v| Constructor::construct((v), ()));
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (
            (c"a".as_ptr().cast::<[libc::c_char; 2]>() as *const [libc::c_char; 2]),
            <RvalueRef<i32>>::bind(&mut (1)),
        ),
    );
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut j).bind_lvalue_const());
    {
        let mut __begin1: RandomAccessIterator<Item> = (v).begin();
        let mut __end1: RandomAccessIterator<Item> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut Item =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Item));
            match ({ 2 }, &mut ((*e).__bits0)) {
                (__tmp_25, __tmp_26) => {
                    (*__tmp_26).set_bits::<u32>(
                        0,
                        10,
                        (((*__tmp_26).bits::<u32>(0, 10) as i32) / __tmp_25) as u32,
                    );
                }
            };
        }
    }
    libc::printf(
        c"%u %d\n".as_ptr() as *const libc::c_char,
        ((*(v).element((1_usize))).__bits0.bits::<u32>(0, 10) as i32),
        ((*(v).element((0_usize))).__bits0.bits::<i32>(11, 4)),
    );
    let mut f: FnPtr<fn() -> u32> = lambda!(
        {
            let t: T_5_ = t;
        },
        || -> u32 {
            match ({}, &mut (t.__bits0)) {
                (_, __tmp_27) => {
                    (*__tmp_27).set_bits::<u32>(
                        0,
                        5,
                        (*__tmp_27).bits::<u32>(0, 5).wrapping_add(1),
                    );
                }
            };
            return t.__bits0.bits::<u32>(0, 5);
        }
    );
    f.call();
    libc::printf(c"%u\n".as_ptr() as *const libc::c_char, (f.call()));
    let mut n: i32 = (if w.__bits0.bits::<bool>(128, 1) {
        t.__bits0.bits::<u32>(0, 5)
    } else {
        t.__bits0.bits::<u32>(5, 27)
    } as i32);
    let mut b: bool = (!(w.__bits0.bits::<bool>(128, 1))) || (t.__bits0.bits::<u32>(0, 5) != 0);
    &({
        match ({ 7_u32 }, &mut (t.__bits0)) {
            (__tmp_28, __tmp_29) => {
                (*__tmp_29).set_bits::<u32>(0, 5, __tmp_28);
            }
        };
        match ({ 1_u32 }, &mut (t.__bits0)) {
            (__tmp_30, __tmp_31) => {
                (*__tmp_31).set_bits::<u32>(5, 27, __tmp_30);
            }
        }
    });
    libc::printf(
        c"%d %d %u\n".as_ptr() as *const libc::c_char,
        (n),
        (b as i32),
        ((t.__bits0.bits::<u32>(0, 5) as i32) + (t.__bits0.bits::<u32>(5, 27) as i32)),
    );
    let __decomp_3: *mut Agg = &mut a;
    match ({ 2_u32 }, &mut ((*__decomp_3).__bits0)) {
        (__tmp_32, __tmp_33) => {
            (*__tmp_33).set_bits::<u32>(0, 3, __tmp_32);
        }
    };
    match ({ 1 }, &mut ((*__decomp_3).__bits0)) {
        (__tmp_34, __tmp_35) => {
            (*__tmp_35).set_bits::<u32>(
                3,
                13,
                (((*__tmp_35).bits::<u32>(3, 13) as i32) + __tmp_34) as u32,
            );
        }
    };
    libc::printf(
        c"%u %u\n".as_ptr() as *const libc::c_char,
        (a.__bits0.bits::<u32>(0, 3) as i32),
        (a.__bits0.bits::<u32>(3, 13) as i32),
    );
    libcc2rs::LazyStatic::get(&raw mut sw_4);
    match (
        {
            ((*libcc2rs::LazyStatic::get(&raw mut k_5))
                .__bits0
                .bits::<i32>(2, 6) as u64)
        },
        &mut ((*libcc2rs::LazyStatic::get(&raw mut sw_4)).__bits0),
    ) {
        (__tmp_36, __tmp_37) => {
            (*__tmp_37).set_bits::<u64>(64, 33, __tmp_36);
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*libcc2rs::LazyStatic::get(&raw mut sw_4))
            .__bits0
            .bits::<u64>(64, 33) as i32),
    );
    0
}
static mut sw_4: libcc2rs::LazyStatic<Wide> =
    libcc2rs::LazyStatic::new(|| unsafe { <Wide>::default() });
static mut k_5: libcc2rs::LazyStatic<Cmp> = libcc2rs::LazyStatic::new(|| unsafe {
    Cmp {
        __bits0: [0u8; 1]
            .with_bits::<u32>(0, 2, 3_u32)
            .with_bits::<i32>(2, 6, 4),
    }
});
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (*const [libc::c_char; 2], RvalueRef<i32>),
        OrphanRuleMarker,
    > for Item
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (*const [libc::c_char; 2], RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            {
                temporary!(__tmp_38: Vec<libc::c_char> = ZeroInitialization::zero_init());
                Item::constructor_1(
                    __p,
                    ParameterObject::bind(temporary!(
                        __tmp_38 = {
                            let mut __tmp_39 = { (*args_2).as_ptr() };
                            std::slice::from_raw_parts(
                                (__tmp_39),
                                (0..).take_while(|&i| *(__tmp_39).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    )),
                    (*args_3),
                )
            };
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Item::constructor_5(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl MoveAssignable for std_unique_ptr_Agg__std_default_delete_Agg__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Agg__std_default_delete_Agg__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut side_1);
}
