#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn last_0(s: LvalueRef<Vec<libc::c_char>>) -> libc::c_char {
    let s = s.as_ptr() as *mut Vec<libc::c_char>;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (1_usize) {
            'for_body: {
                (&mut (*s))[(((3_u64 as u64).wrapping_sub(1_u64) as u64).wrapping_sub(i as u64))
                    as usize] = 'x' as libc::c_char;
            }
            i.prefix_inc();
        }
    }
    return (&mut (*s))[((3_u64 as u64).wrapping_sub(1_u64)) as usize];
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"abc".as_ptr(),
        (0..)
            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2,]) as *const i32, 2)))
                .bind_parameter_object(),
        )
    ));
    let mut i: u64 = 1_u64;
    let mut j: u64 = 0_u64;
    (*(v).element(i as usize)) = 5;
    (*(v).element(((j).wrapping_add(1_u64)) as usize)) += 1;
    s[((i).wrapping_add(1_u64)) as usize] = 'd' as libc::c_char;
    return (((*(v).element(i as usize)) - (6))
        + (((last_0(LvalueRef::bind(&mut s)) as i32) != (('x' as libc::c_char) as i32)) as i32))
        + (((s[((2_u64 as u64).wrapping_sub(i)) as usize] as i32) != (('b' as libc::c_char) as i32))
            as i32);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct A {
    pub v: CxxVector<i32>,
    pub s: Vec<libc::c_char>,
}
impl A {
    pub unsafe fn f(this: LvalueRef<Self>, mut i: u64) -> i32 {
        let this = this.as_ptr() as *mut A;
        CxxVector::resize(
            (&mut (*this).v).bind_lvalue(),
            (i).wrapping_add(2_u64) as usize,
        );
        return ((((((*((*this).v).element(i as usize)) + (*((*this).v).at(i as usize)))
            + ((&mut (*this)).s[(i) as usize] as i32))
            + ((i).count_ones() as i32))
            + ((8_u32).trailing_zeros() as i32))
            + ({
                let __x: i32 = 0;
                if __x == 0 {
                    0
                } else {
                    __x.trailing_zeros() as i32 + 1
                }
            }))
            + (((7_u32).count_ones() % 2) as i32);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_ptr() as *mut A;
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
        (&raw mut (*this).s).write(std::mem::replace(&mut (*_a0).s, vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(
            &raw mut (*this).v,
            (
                (&mut (CxxInitializerList::new(&mut ([3, 4]) as *const i32, 2)))
                    .bind_parameter_object(),
            ),
        );
        (&raw mut (*this).s).write(
            std::slice::from_raw_parts(
                c"xy".as_ptr(),
                (0..).take_while(|&i| *(c"xy".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
}
pub static mut a_2: std::cell::LazyCell<A> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: A = {
            let mut __v: A = ZeroInitialization::zero_init();
            A::constructor_1(&raw mut __v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut a_2),
            ))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct P {
    __empty: EmptyObject,
}
impl P {
    pub unsafe fn constructor_1(this: *mut Self) {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            A::f(
                LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_2))),
                1_u64,
            ),
        );
    }
}
pub static mut p_3: std::cell::LazyCell<P> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: P = ZeroInitialization::zero_init();
        P::constructor_1(&raw mut __v);
        __v
    }
});
pub unsafe fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_5(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_6(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_7(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_9(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_operator_EqualEqual_10(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const a_2);
    std::cell::LazyCell::force(&*&raw const p_3);
}
