#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Buf_std_basic_string_char___8_ {
    chars: [libc::c_char; 256],
}
impl Buf_std_basic_string_char___8_ {
    pub unsafe fn data(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *mut Buf_std_basic_string_char___8_;
        return (*this).chars.as_mut_ptr() as *mut Vec<libc::c_char>;
    }
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Buf_unsigned_int__4_ {
    chars: [libc::c_char; 16],
}
impl Buf_unsigned_int__4_ {
    pub unsafe fn data(this: LvalueRef<Self>) -> *mut u32 {
        let this = this.as_ptr() as *mut Buf_unsigned_int__4_;
        return (*this).chars.as_mut_ptr() as *mut u32;
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Buf_std_pair_std_basic_string_char___int___2_ {
    chars: [libc::c_char; 80],
}
impl Buf_std_pair_std_basic_string_char___int___2_ {
    pub unsafe fn data(this: LvalueRef<Self>) -> *mut (Vec<libc::c_char>, i32) {
        let this = this.as_ptr() as *mut Buf_std_pair_std_basic_string_char___int___2_;
        return (*this).chars.as_mut_ptr() as *mut (Vec<libc::c_char>, i32);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct SV_std_basic_string_char___8_ {
    ptr: *mut Vec<libc::c_char>,
    size: usize,
    cap: usize,
    st: Buf_std_basic_string_char___8_,
}
impl SV_std_basic_string_char___8_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).ptr).write(std::ptr::null_mut());
        (&raw mut (*this).size).write(0_usize);
        (&raw mut (*this).cap).write(0_usize);
        (&raw mut (*this).st).write(<Buf_std_basic_string_char___8_>::default());
        (*this).ptr = Buf_std_basic_string_char___8_::data(LvalueRef::bind(&raw mut (*this).st));
        (*this).cap = 8_u64 as usize;
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<SV_std_basic_string_char___8_>) {
        let o = o.as_ptr() as *mut SV_std_basic_string_char___8_;
        SV_std_basic_string_char___8_::constructor_1(this);
        assign!((*this) = RvalueRef(*o));
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut SV_std_basic_string_char___8_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size) {
                'for_body: {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                        (*this).ptr.offset((i) as isize),
                    ));
                }
                i.postfix_inc();
            }
        }
        (*this).size = 0_usize;
    }
    pub unsafe fn reserve(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut SV_std_basic_string_char___8_;
        if (n) > ((*this).cap) {
            let mut t: usize = if (*this).cap != 0 {
                (*this).cap
            } else {
                1_usize
            };
            if (t) < (8_u64 as usize) {
                t = 8_u64 as usize;
            }
            'loop_: while (t) < (n) {
                t <<= 1;
            }
            let mut nb: *mut Vec<libc::c_char> = if (t) > (8_u64 as usize) {
                (c_malloc(
                    (t as u64).wrapping_mul(::std::mem::size_of::<Vec<libc::c_char>>() as u64)
                        as usize,
                )) as *mut Vec<libc::c_char>
            } else {
                Buf_std_basic_string_char___8_::data(LvalueRef::bind(&raw mut (*this).st))
            };
            if (nb) != ((*this).ptr) {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while (i) < ((*this).size) {
                        'for_body: {
                            {
                                let __p: *mut Vec<libc::c_char> = ((&mut (*nb.offset((i) as isize))
                                    as *mut Vec<libc::c_char>)
                                    as *mut ::libc::c_void)
                                    .cast();
                                (__p).write(std::mem::replace(
                                    &mut (*(*this).ptr.offset((i) as isize)),
                                    vec![0],
                                ));
                                __p
                            };
                            Destructible::destroy(ReferenceBinding::bind_lvalue(
                                (*this).ptr.offset((i) as isize),
                            ));
                        }
                        i.postfix_inc();
                    }
                }
            }
            if ((*this).ptr)
                != (Buf_std_basic_string_char___8_::data(LvalueRef::bind(&raw mut (*this).st)))
            {
                c_free((*this).ptr as *mut ::libc::c_void);
            }
            (*this).ptr = nb;
            (*this).cap = t;
        }
    }
    pub unsafe fn push_back_8(this: LvalueRef<Self>, t: RvalueRef<Vec<libc::c_char>>) {
        let this = this.as_ptr() as *mut SV_std_basic_string_char___8_;
        let t = t.as_ptr() as *mut Vec<libc::c_char>;
        {
            let _n: usize = ((*this).size).wrapping_add(1_usize);
            SV_std_basic_string_char___8_::reserve(LvalueRef::bind(this), _n)
        };
        {
            let __p: *mut Vec<libc::c_char> = ((&mut (*(*this).ptr.offset(((*this).size) as isize))
                as *mut Vec<libc::c_char>)
                as *mut ::libc::c_void)
                .cast();
            (__p).write(std::mem::replace(&mut (*t), vec![0]));
            __p
        };
        (*this).size.postfix_inc();
    }
    pub unsafe fn begin(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *mut SV_std_basic_string_char___8_;
        return (*this).ptr;
    }
    pub unsafe fn end(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *mut SV_std_basic_string_char___8_;
        return (*this).ptr.offset(((*this).size) as isize);
    }
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const SV_std_basic_string_char___8_;
        return (*this).size;
    }
}
impl MoveAssignable for SV_std_basic_string_char___8_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<SV_std_basic_string_char___8_>,
    ) -> LvalueRef<SV_std_basic_string_char___8_> {
        let this = this.as_ptr() as *mut SV_std_basic_string_char___8_;
        let o = o.as_ptr() as *mut SV_std_basic_string_char___8_;
        SV_std_basic_string_char___8_::clear(LvalueRef::bind(this));
        if ((*o).ptr) != (Buf_std_basic_string_char___8_::data(LvalueRef::bind(&raw mut (*o).st))) {
            if ((*this).ptr)
                != (Buf_std_basic_string_char___8_::data(LvalueRef::bind(&raw mut (*this).st)))
            {
                c_free((*this).ptr as *mut ::libc::c_void);
            }
            (*this).ptr = (*o).ptr;
            (*this).size = (*o).size;
            (*this).cap = (*o).cap;
            (*o).ptr = std::ptr::null_mut();
            (*o).size = {
                (*o).cap = 0_usize;
                (*o).cap
            };
        } else {
            SV_std_basic_string_char___8_::reserve(LvalueRef::bind(this), (*o).size);
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) < ((*o).size) {
                    'for_body: {
                        {
                            let __p: *mut Vec<libc::c_char> =
                                ((&mut (*(*this).ptr.offset((i) as isize))
                                    as *mut Vec<libc::c_char>)
                                    as *mut ::libc::c_void)
                                    .cast();
                            (__p).write(std::mem::replace(
                                &mut (*(*o).ptr.offset((i) as isize)),
                                vec![0],
                            ));
                            __p
                        };
                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                            (*o).ptr.offset((i) as isize),
                        ));
                    }
                    i.postfix_inc();
                }
            }
            (*this).size = (*o).size;
            (*o).size = 0_usize;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for SV_std_basic_string_char___8_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut SV_std_basic_string_char___8_;
        SV_std_basic_string_char___8_::clear(LvalueRef::bind(this));
        if ((*this).ptr)
            != (Buf_std_basic_string_char___8_::data(LvalueRef::bind(&raw mut (*this).st)))
        {
            c_free((*this).ptr as *mut ::libc::c_void);
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct SV_unsigned_int__4_ {
    ptr: *mut u32,
    size: usize,
    cap: usize,
    st: Buf_unsigned_int__4_,
}
impl SV_unsigned_int__4_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).ptr).write(std::ptr::null_mut());
        (&raw mut (*this).size).write(0_usize);
        (&raw mut (*this).cap).write(0_usize);
        (&raw mut (*this).st).write(<Buf_unsigned_int__4_>::default());
        (*this).ptr = Buf_unsigned_int__4_::data(LvalueRef::bind(&raw mut (*this).st));
        (*this).cap = 4_u64 as usize;
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<SV_unsigned_int__4_>) {
        let o = o.as_ptr() as *mut SV_unsigned_int__4_;
        SV_unsigned_int__4_::constructor_1(this);
        assign!((*this) = RvalueRef(*o));
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut SV_unsigned_int__4_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size) {
                'for_body: {}
                i.postfix_inc();
            }
        }
        (*this).size = 0_usize;
    }
    pub unsafe fn reserve(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut SV_unsigned_int__4_;
        if (n) > ((*this).cap) {
            let mut t: usize = if (*this).cap != 0 {
                (*this).cap
            } else {
                1_usize
            };
            if (t) < (4_u64 as usize) {
                t = 4_u64 as usize;
            }
            'loop_: while (t) < (n) {
                t <<= 1;
            }
            let mut nb: *mut u32 = if (t) > (4_u64 as usize) {
                (c_malloc((t as u64).wrapping_mul(::std::mem::size_of::<u32>() as u64) as usize))
                    as *mut u32
            } else {
                Buf_unsigned_int__4_::data(LvalueRef::bind(&raw mut (*this).st))
            };
            if (nb) != ((*this).ptr) {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while (i) < ((*this).size) {
                        'for_body: {
                            {
                                let __p: *mut u32 = ((&mut (*nb.offset((i) as isize)) as *mut u32)
                                    as *mut ::libc::c_void)
                                    .cast();
                                (__p).write(*(*this).ptr.offset((i) as isize));
                                __p
                            };
                        }
                        i.postfix_inc();
                    }
                }
            }
            if ((*this).ptr) != (Buf_unsigned_int__4_::data(LvalueRef::bind(&raw mut (*this).st))) {
                c_free((*this).ptr as *mut ::libc::c_void);
            }
            (*this).ptr = nb;
            (*this).cap = t;
        }
    }
    pub unsafe fn push_back_8(this: LvalueRef<Self>, t: RvalueRef<u32>) {
        let this = this.as_ptr() as *mut SV_unsigned_int__4_;
        let t = t.as_ptr() as *mut u32;
        {
            let _n: usize = ((*this).size).wrapping_add(1_usize);
            SV_unsigned_int__4_::reserve(LvalueRef::bind(this), _n)
        };
        {
            let __p: *mut u32 = ((&mut (*(*this).ptr.offset(((*this).size) as isize)) as *mut u32)
                as *mut ::libc::c_void)
                .cast();
            (__p).write(*t);
            __p
        };
        (*this).size.postfix_inc();
    }
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const SV_unsigned_int__4_;
        return (*this).size;
    }
}
impl MoveAssignable for SV_unsigned_int__4_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<SV_unsigned_int__4_>,
    ) -> LvalueRef<SV_unsigned_int__4_> {
        let this = this.as_ptr() as *mut SV_unsigned_int__4_;
        let o = o.as_ptr() as *mut SV_unsigned_int__4_;
        SV_unsigned_int__4_::clear(LvalueRef::bind(this));
        if ((*o).ptr) != (Buf_unsigned_int__4_::data(LvalueRef::bind(&raw mut (*o).st))) {
            if ((*this).ptr) != (Buf_unsigned_int__4_::data(LvalueRef::bind(&raw mut (*this).st))) {
                c_free((*this).ptr as *mut ::libc::c_void);
            }
            (*this).ptr = (*o).ptr;
            (*this).size = (*o).size;
            (*this).cap = (*o).cap;
            (*o).ptr = std::ptr::null_mut();
            (*o).size = {
                (*o).cap = 0_usize;
                (*o).cap
            };
        } else {
            SV_unsigned_int__4_::reserve(LvalueRef::bind(this), (*o).size);
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) < ((*o).size) {
                    'for_body: {
                        {
                            let __p: *mut u32 = ((&mut (*(*this).ptr.offset((i) as isize))
                                as *mut u32)
                                as *mut ::libc::c_void)
                                .cast();
                            (__p).write(*(*o).ptr.offset((i) as isize));
                            __p
                        };
                    }
                    i.postfix_inc();
                }
            }
            (*this).size = (*o).size;
            (*o).size = 0_usize;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for SV_unsigned_int__4_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut SV_unsigned_int__4_;
        SV_unsigned_int__4_::clear(LvalueRef::bind(this));
        if ((*this).ptr) != (Buf_unsigned_int__4_::data(LvalueRef::bind(&raw mut (*this).st))) {
            c_free((*this).ptr as *mut ::libc::c_void);
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct SV_std_pair_std_basic_string_char___int___2_ {
    ptr: *mut (Vec<libc::c_char>, i32),
    size: usize,
    cap: usize,
    st: Buf_std_pair_std_basic_string_char___int___2_,
}
impl SV_std_pair_std_basic_string_char___int___2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).ptr).write(std::ptr::null_mut());
        (&raw mut (*this).size).write(0_usize);
        (&raw mut (*this).cap).write(0_usize);
        (&raw mut (*this).st).write(<Buf_std_pair_std_basic_string_char___int___2_>::default());
        (*this).ptr = Buf_std_pair_std_basic_string_char___int___2_::data(LvalueRef::bind(
            &raw mut (*this).st,
        ));
        (*this).cap = 2_u64 as usize;
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        o: RvalueRef<SV_std_pair_std_basic_string_char___int___2_>,
    ) {
        let o = o.as_ptr() as *mut SV_std_pair_std_basic_string_char___int___2_;
        SV_std_pair_std_basic_string_char___int___2_::constructor_1(this);
        assign!((*this) = RvalueRef(*o));
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut SV_std_pair_std_basic_string_char___int___2_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size) {
                'for_body: {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                        (*this).ptr.offset((i) as isize),
                    ));
                }
                i.postfix_inc();
            }
        }
        (*this).size = 0_usize;
    }
    pub unsafe fn reserve(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut SV_std_pair_std_basic_string_char___int___2_;
        if (n) > ((*this).cap) {
            let mut t: usize = if (*this).cap != 0 {
                (*this).cap
            } else {
                1_usize
            };
            if (t) < (2_u64 as usize) {
                t = 2_u64 as usize;
            }
            'loop_: while (t) < (n) {
                t <<= 1;
            }
            let mut nb: *mut (Vec<libc::c_char>, i32) = if (t) > (2_u64 as usize) {
                (c_malloc(
                    (t as u64)
                        .wrapping_mul(::std::mem::size_of::<(Vec<libc::c_char>, i32)>() as u64)
                        as usize,
                )) as *mut (Vec<libc::c_char>, i32)
            } else {
                Buf_std_pair_std_basic_string_char___int___2_::data(LvalueRef::bind(
                    &raw mut (*this).st,
                ))
            };
            if (nb) != ((*this).ptr) {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while (i) < ((*this).size) {
                        'for_body: {
                            {
                                let __p: *mut (Vec<libc::c_char>, i32) = ((&mut (*nb
                                    .offset((i) as isize))
                                    as *mut (Vec<libc::c_char>, i32))
                                    as *mut ::libc::c_void)
                                    .cast();
                                Constructor::construct(
                                    __p,
                                    (((*this).ptr.offset((i) as isize)).bind_rvalue(),),
                                );
                                __p
                            };
                            Destructible::destroy(ReferenceBinding::bind_lvalue(
                                (*this).ptr.offset((i) as isize),
                            ));
                        }
                        i.postfix_inc();
                    }
                }
            }
            if ((*this).ptr)
                != (Buf_std_pair_std_basic_string_char___int___2_::data(LvalueRef::bind(
                    &raw mut (*this).st,
                )))
            {
                c_free((*this).ptr as *mut ::libc::c_void);
            }
            (*this).ptr = nb;
            (*this).cap = t;
        }
    }
    pub unsafe fn push_back_8(this: LvalueRef<Self>, t: RvalueRef<(Vec<libc::c_char>, i32)>) {
        let this = this.as_ptr() as *mut SV_std_pair_std_basic_string_char___int___2_;
        let t = t.as_ptr() as *mut (Vec<libc::c_char>, i32);
        {
            let _n: usize = ((*this).size).wrapping_add(1_usize);
            SV_std_pair_std_basic_string_char___int___2_::reserve(LvalueRef::bind(this), _n)
        };
        {
            let __p: *mut (Vec<libc::c_char>, i32) =
                ((&mut (*(*this).ptr.offset(((*this).size) as isize))
                    as *mut (Vec<libc::c_char>, i32)) as *mut ::libc::c_void)
                    .cast();
            Constructor::construct(__p, ((t).bind_rvalue(),));
            __p
        };
        (*this).size.postfix_inc();
    }
    pub unsafe fn begin(this: LvalueRef<Self>) -> *mut (Vec<libc::c_char>, i32) {
        let this = this.as_ptr() as *mut SV_std_pair_std_basic_string_char___int___2_;
        return (*this).ptr;
    }
    pub unsafe fn end(this: LvalueRef<Self>) -> *mut (Vec<libc::c_char>, i32) {
        let this = this.as_ptr() as *mut SV_std_pair_std_basic_string_char___int___2_;
        return (*this).ptr.offset(((*this).size) as isize);
    }
}
impl MoveAssignable for SV_std_pair_std_basic_string_char___int___2_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<SV_std_pair_std_basic_string_char___int___2_>,
    ) -> LvalueRef<SV_std_pair_std_basic_string_char___int___2_> {
        let this = this.as_ptr() as *mut SV_std_pair_std_basic_string_char___int___2_;
        let o = o.as_ptr() as *mut SV_std_pair_std_basic_string_char___int___2_;
        SV_std_pair_std_basic_string_char___int___2_::clear(LvalueRef::bind(this));
        if ((*o).ptr)
            != (Buf_std_pair_std_basic_string_char___int___2_::data(LvalueRef::bind(
                &raw mut (*o).st,
            )))
        {
            if ((*this).ptr)
                != (Buf_std_pair_std_basic_string_char___int___2_::data(LvalueRef::bind(
                    &raw mut (*this).st,
                )))
            {
                c_free((*this).ptr as *mut ::libc::c_void);
            }
            (*this).ptr = (*o).ptr;
            (*this).size = (*o).size;
            (*this).cap = (*o).cap;
            (*o).ptr = std::ptr::null_mut();
            (*o).size = {
                (*o).cap = 0_usize;
                (*o).cap
            };
        } else {
            SV_std_pair_std_basic_string_char___int___2_::reserve(LvalueRef::bind(this), (*o).size);
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) < ((*o).size) {
                    'for_body: {
                        {
                            let __p: *mut (Vec<libc::c_char>, i32) =
                                ((&mut (*(*this).ptr.offset((i) as isize))
                                    as *mut (Vec<libc::c_char>, i32))
                                    as *mut ::libc::c_void)
                                    .cast();
                            Constructor::construct(
                                __p,
                                (((*o).ptr.offset((i) as isize)).bind_rvalue(),),
                            );
                            __p
                        };
                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                            (*o).ptr.offset((i) as isize),
                        ));
                    }
                    i.postfix_inc();
                }
            }
            (*this).size = (*o).size;
            (*o).size = 0_usize;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for SV_std_pair_std_basic_string_char___int___2_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut SV_std_pair_std_basic_string_char___int___2_;
        SV_std_pair_std_basic_string_char___int___2_::clear(LvalueRef::bind(this));
        if ((*this).ptr)
            != (Buf_std_pair_std_basic_string_char___int___2_::data(LvalueRef::bind(
                &raw mut (*this).st,
            )))
        {
            c_free((*this).ptr as *mut ::libc::c_void);
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct IR {
    pub a: i32,
    pub ext: SV_std_basic_string_char___8_,
    pub nums: SV_unsigned_int__4_,
    pub pairs: SV_std_pair_std_basic_string_char___int___2_,
}
impl IR {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<IR>) {
        let _a0 = _a0.as_ptr() as *mut IR;
        (&raw mut (*this).a).write((*_a0).a);
        SV_std_basic_string_char___8_::constructor_2(
            &raw mut (*this).ext,
            RvalueRef::bind(&mut (*_a0).ext),
        );
        SV_unsigned_int__4_::constructor_2(
            &raw mut (*this).nums,
            RvalueRef::bind(&mut (*_a0).nums),
        );
        SV_std_pair_std_basic_string_char___int___2_::constructor_2(
            &raw mut (*this).pairs,
            RvalueRef::bind(&mut (*_a0).pairs),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(1);
        SV_std_basic_string_char___8_::constructor_1(&raw mut (*this).ext);
        SV_unsigned_int__4_::constructor_1(&raw mut (*this).nums);
        SV_std_pair_std_basic_string_char___int___2_::constructor_1(&raw mut (*this).pairs);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Parser {
    ir: IR,
}
impl Parser {
    pub unsafe fn parse(this: LvalueRef<Self>, mut s: *const libc::c_char) {
        let this = this.as_ptr() as *mut Parser;
        let mut e: Vec<libc::c_char> =
            std::slice::from_raw_parts(s, (0..).take_while(|&i| *(s).add(i) != 0).count() + 1)
                .to_vec();
        let _dtor_e = DestroyGuard::new(&raw mut e);
        {
            temporary!(__tmp_0: u32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_0 = 3_u32);
                SV_unsigned_int__4_::push_back_8(
                    LvalueRef::bind(&raw mut (*this).ir.nums),
                    RvalueRef::bind(&mut __tmp_0),
                )
            }
        };
        SV_std_basic_string_char___8_::push_back_8(
            LvalueRef::bind(&raw mut (*this).ir.ext),
            RvalueRef::bind(&mut e),
        );
        {
            temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_1 = std::slice::from_raw_parts(
                        c"lit".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"lit".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                );
                SV_std_basic_string_char___8_::push_back_8(
                    LvalueRef::bind(&raw mut (*this).ir.ext),
                    RvalueRef::bind(&mut __tmp_1),
                )
            }
        };
        {
            temporary!(__tmp_2: (Vec<libc::c_char>, i32) = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_2 = (
                        std::slice::from_raw_parts(
                            s,
                            (0..).take_while(|&i| *(s).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        4
                    )
                );
                SV_std_pair_std_basic_string_char___int___2_::push_back_8(
                    LvalueRef::bind(&raw mut (*this).ir.pairs),
                    RvalueRef::bind(&mut __tmp_2),
                )
            }
        };
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<IR> {
        let this = this.as_ptr() as *mut Parser;
        return LvalueRef::bind(&mut (*this).ir);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        IR::constructor_1(&raw mut (*this).ir);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Parser>) {
        let _a0 = _a0.as_ptr() as *mut Parser;
        IR::constructor_3(&raw mut (*this).ir, RvalueRef::bind(&mut (*_a0).ir));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct Compiler {
    pub __vptr: VPtr<Compiler_VTable>,
    pub ir: IR,
}
pub struct Compiler_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Compiler, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Compiler),
    pub __destroy: unsafe fn(*mut Compiler),
}
impl Compiler {
    const __VTABLE_0: Compiler_VTable = Compiler_VTable {
        __type: TypeInfo::of::<Compiler>(c"8Compiler"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Compiler {
    unsafe fn delete_virtual(__p: *mut Compiler) {
        let __p = __p as *mut Compiler;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Compiler {
    unsafe fn destroy_virtual(this: LvalueRef<Compiler>) {
        let __p = this.as_ptr() as *mut Compiler;
        let __p = __p as *mut Compiler;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Compiler {
    pub unsafe fn constructor_1(this: *mut Self, i: RvalueRef<IR>) {
        let i = i.as_ptr() as *mut IR;
        (&raw mut (*this).__vptr).write(VPtr::new(&Compiler::__VTABLE_0));
        IR::constructor_3(&raw mut (*this).ir, RvalueRef::bind(i));
    }
}
impl Destructible for Compiler {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Compiler;
        (&raw mut (*this).__vptr).write(VPtr::new(&Compiler::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).ir));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct GL {
    pub __base: Compiler,
    pub more: SV_std_basic_string_char___8_,
}
impl GL {
    const __VTABLE_0: Compiler_VTable = Compiler_VTable {
        __type: TypeInfo::of::<GL>(c"2GL"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, GL, __base) as *mut GL;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<GL>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, GL, __base) as *mut GL;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, GL, __base) as *mut GL;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl GL {
    unsafe fn delete_virtual(__p: *mut GL) {
        let __p = base_ptr!(__p, __base) as *mut Compiler;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl GL {
    unsafe fn destroy_virtual(this: LvalueRef<GL>) {
        let __p = this.as_ptr() as *mut GL;
        let __p = base_ptr!(__p, __base) as *mut Compiler;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl GL {
    pub unsafe fn constructor_1(this: *mut Self, i: RvalueRef<IR>) {
        let i = i.as_ptr() as *mut IR;
        Compiler::constructor_1(&raw mut (*this).__base, RvalueRef::bind(i));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&GL::__VTABLE_0));
        SV_std_basic_string_char___8_::constructor_1(&raw mut (*this).more);
        {
            temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_3 = std::slice::from_raw_parts(
                        c"m".as_ptr(),
                        (0..).take_while(|&i| *(c"m".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                SV_std_basic_string_char___8_::push_back_8(
                    LvalueRef::bind(&raw mut (*this).more),
                    RvalueRef::bind(&mut __tmp_3),
                )
            }
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(p, Parser::constructor_1());
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (5) {
            'for_body: {
                Parser::parse(LvalueRef::bind(&raw mut p), c"first".as_ptr());
            }
            i.prefix_inc();
        }
    }
    {
        let __range1: *mut SV_std_basic_string_char___8_ =
            &mut (*((Parser::get(LvalueRef::bind(&raw mut p))).as_ptr() as *mut IR)).ext;
        let mut __begin1: *mut Vec<libc::c_char> =
            SV_std_basic_string_char___8_::begin(LvalueRef::bind(&raw mut (*__range1)));
        let mut __end1: *mut Vec<libc::c_char> =
            SV_std_basic_string_char___8_::end(LvalueRef::bind(&raw mut (*__range1)));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut Vec<libc::c_char> = &mut (*__begin1);
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, (*e).as_ptr());
        }
    }
    libc::puts(c"".as_ptr());
    let mut g: *mut GL = {
        let __p: *mut GL = Box::leak(Box::new(<GL>::zero_init()));
        GL::constructor_1(
            __p,
            RvalueRef::bind((Parser::get(LvalueRef::bind(&raw mut p))).as_ptr() as *mut IR),
        );
        __p
    };
    {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_4 = std::slice::from_raw_parts(
                    c"x".as_ptr(),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            SV_std_basic_string_char___8_::push_back_8(
                LvalueRef::bind(&raw mut (*g).__base.ir.ext),
                RvalueRef::bind(&mut __tmp_4),
            )
        }
    };
    {
        let mut __begin1: *mut Vec<libc::c_char> =
            SV_std_basic_string_char___8_::begin(LvalueRef::bind(&raw mut (*g).__base.ir.ext));
        let mut __end1: *mut Vec<libc::c_char> =
            SV_std_basic_string_char___8_::end(LvalueRef::bind(&raw mut (*g).__base.ir.ext));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut Vec<libc::c_char> = &mut (*__begin1);
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, (*e).as_ptr());
        }
    }
    {
        let mut __begin1: *mut (Vec<libc::c_char>, i32) =
            SV_std_pair_std_basic_string_char___int___2_::begin(LvalueRef::bind(
                &raw mut (*g).__base.ir.pairs,
            ));
        let mut __end1: *mut (Vec<libc::c_char>, i32) =
            SV_std_pair_std_basic_string_char___int___2_::end(LvalueRef::bind(
                &raw mut (*g).__base.ir.pairs,
            ));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut (Vec<libc::c_char>, i32) = &mut (*__begin1);
            libc::printf(
                c"%s%d ".as_ptr() as *const libc::c_char,
                ((*e).0).as_ptr(),
                (*e).1,
            );
        }
    }
    libc::printf(
        c"%zu %zu %s\n".as_ptr() as *const libc::c_char,
        SV_std_basic_string_char___8_::count(LvalueRef::bind(
            &raw const (*((Parser::get(LvalueRef::bind(&raw mut p))).as_ptr() as *mut IR)).ext,
        )),
        SV_unsigned_int__4_::count(LvalueRef::bind(&raw const (*g).__base.ir.nums)),
        (*(SV_std_basic_string_char___8_::begin(LvalueRef::bind(&raw mut (*g).more))).cast_const())
            .as_ptr(),
    );
    {
        let __p = g;
        if !__p.is_null() {
            let __p = base_ptr!(__p, __base) as *mut Compiler;
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    object!(q, Parser::constructor_1());
    Parser::parse(LvalueRef::bind(&raw mut q), c"only".as_ptr());
    object!(
        c,
        Compiler::constructor_1(RvalueRef::bind(
            (Parser::get(LvalueRef::bind(&raw mut q),)).as_ptr() as *mut IR
        ))
    );
    {
        let mut __begin1: *mut Vec<libc::c_char> =
            SV_std_basic_string_char___8_::begin(LvalueRef::bind(&raw mut c.ir.ext));
        let mut __end1: *mut Vec<libc::c_char> =
            SV_std_basic_string_char___8_::end(LvalueRef::bind(&raw mut c.ir.ext));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut Vec<libc::c_char> = &mut (*__begin1);
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, (*e).as_ptr());
        }
    }
    libc::puts(c"".as_ptr());
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
