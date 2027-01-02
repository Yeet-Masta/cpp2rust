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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct A {
    pub t: [Vec<libc::c_char>; 2],
}
impl A {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_ptr() as *mut A;
        (&raw mut (*this).t).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            std::mem::replace(&mut (*_a0).t[__i], vec![0])
        }));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).t).write(std::array::from_fn::<_, 2, _>(|_| vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    pub t: [Vec<libc::c_char>; 2],
    pub x: i32,
    pub v: [[CxxVector<i32>; 3]; 2],
}
impl B {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_ptr() as *mut B;
        (&raw mut (*this).t).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            std::mem::replace(&mut (*_a0).t[__i], vec![0])
        }));
        (&raw mut (*this).x).write((*_a0).x);
        for __tmp_0 in 0..2 {
            for __tmp_1 in 0..3 {
                Constructor::construct(
                    &raw mut (*&raw mut (*&raw mut (*this).v)[__tmp_0])[__tmp_1],
                    ((&mut (*_a0).v[__tmp_0][__tmp_1]).bind_rvalue(),),
                );
            }
        }
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).t).write(std::array::from_fn::<_, 2, _>(|_| vec![0]));
        (&raw mut (*this).x).write(1);
        (&raw mut (*this).v).write(std::array::from_fn::<_, 2, _>(|_| {
            std::array::from_fn::<_, 3, _>(|_| ZeroInitialization::zero_init())
        }));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct C {
    pub t: [Vec<libc::c_char>; 2],
}
impl C {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).t).write(std::array::from_fn::<_, 2, _>(|_| vec![0]));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_ptr() as *mut C;
        (&raw mut (*this).t).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            std::mem::replace(&mut (*_a0).t[__i], vec![0])
        }));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct D {
    pub t: [Vec<libc::c_char>; 2],
    pub u: [Vec<libc::c_char>; 2],
}
impl D {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_ptr() as *mut D;
        (&raw mut (*this).t).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            std::mem::replace(&mut (*_a0).t[__i], vec![0])
        }));
        (&raw mut (*this).u).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            std::mem::replace(&mut (*_a0).u[__i], vec![0])
        }));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).t).write([
            std::slice::from_raw_parts(
                c"a".as_ptr(),
                (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
            std::slice::from_raw_parts(
                c"b".as_ptr(),
                (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        ]);
        (&raw mut (*this).u).write([
            std::slice::from_raw_parts(
                c"c".as_ptr(),
                (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
            vec![0],
        ]);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, A::constructor_1());
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"q".as_ptr(), libc::strlen(c"q".as_ptr())).to_vec();
        __s.push(0);
        (a.t[(0) as usize]) = __s;
    };
    object!(b, B::constructor_1());
    CxxVector::push_back((&mut b.v[(1) as usize][(2) as usize]).bind_lvalue(), 3);
    object!(c, C::constructor_1());
    object!(d, D::constructor_1());
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"w".as_ptr(), libc::strlen(c"w".as_ptr())).to_vec();
        __s.push(0);
        (c.t[(1) as usize]) = __s;
    };
    let mut loc: [Vec<libc::c_char>; 2] = std::array::from_fn::<_, 2, _>(|_| vec![0]);
    let _dtor_loc = DestroyGuard::new(&raw mut loc);
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"e".as_ptr(), libc::strlen(c"e".as_ptr())).to_vec();
        __s.push(0);
        (loc[(1) as usize]) = __s;
    };
    std::cell::LazyCell::force(&*&raw const st_1);
    let mut p: *mut B = libcc2rs::leak_array({
        let __n = (2_usize) as usize;
        let __p: &mut [B] = Box::leak((0..__n).map(|_| <B>::zero_init()).collect::<Box<[B]>>());
        for __i in 0..__n {
            B::constructor_1(&raw mut __p[__i]);
        }
        __p
    });
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"z".as_ptr(), libc::strlen(c"z".as_ptr())).to_vec();
        __s.push(0);
        ((*p.offset((1) as isize)).t[(1) as usize]) = __s;
    };
    let mut e: B = b.clone();
    let _dtor_e = DestroyGuard::new(&raw mut e);
    CxxVector::push_back((&mut e.v[(1) as usize][(2) as usize]).bind_lvalue(), 5);
    {
        match ({
            {
                {
                    {
                        {
                            {
                                {
                                    match ({
                                        {
                                            (*libcc2rs::cout_unsafe())
                                                .put_str(&string_bytes(&a.t[(0) as usize]));
                                        };
                                        {
                                            (*libcc2rs::cout_unsafe())
                                                .put_str(&string_bytes(&b.t[(1) as usize]));
                                            &raw mut (*libcc2rs::cout_unsafe())
                                        }
                                    } as *mut Stream,)
                                    {
                                        (__tmp_3,) => {
                                            (*__tmp_3).put(
                                                ((b.v[(1) as usize][(2) as usize]).size()) as u64,
                                            );
                                        }
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_str(&string_bytes(&c.t[(1) as usize]));
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_str(&string_bytes(&d.t[(1) as usize]));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe())
                                    .put_str(&string_bytes(&d.u[(0) as usize]));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&d.u[(1) as usize]));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&loc[(1) as usize]));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut st_1))[(0) as usize],
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe())
                    .put_str(&string_bytes(&(*p.offset((1) as isize)).t[(1) as usize]));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_2,) => {
                (*__tmp_2).put(*(e.v[(1) as usize][(2) as usize]).element(1_usize));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        let __p = p;
        if !__p.is_null() {
            let __n = libcc2rs::take_array_length(__p);
            for __i in (0..__n).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
            }
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
        }
    };
    0
}
static mut st_1: std::cell::LazyCell<[Vec<libc::c_char>; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: [Vec<libc::c_char>; 2] = std::array::from_fn::<_, 2, _>(|_| vec![0]);
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut st_1),
                ))
            });
            __static
        }
    });
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_4(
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
pub unsafe fn allocator_construct_5(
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
pub unsafe fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_operator_EqualEqual_7(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn __cpp2rust_init_globals() {}
