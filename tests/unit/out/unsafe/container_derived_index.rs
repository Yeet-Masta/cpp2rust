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
pub struct S {
    pub __base: Vec<libc::c_char>,
    pub extra: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__base).write(vec![0]);
        (&raw mut (*this).extra).write(3);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_ptr() as *mut S;
        (&raw mut (*this).__base).write(std::mem::replace(&mut (*_a0).__base, vec![0]));
        (&raw mut (*this).extra).write((*_a0).extra);
    }
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut __a0: *const libc::c_char,
        __a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    ) {
        let __a1 = __a1.as_ptr() as *const CxxAllocator<libc::c_char>;
        (&raw mut (*this).__base).write({
            let mut __tmp_0 = { __a0 };
            std::slice::from_raw_parts(
                __tmp_0,
                (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        (&raw mut (*this).extra).write(3);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct V {
    pub __base: CxxVector<i32>,
}
impl V {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(
            &raw mut (*this).__base,
            (
                (&mut (CxxInitializerList::new(&mut ([1, 2, 3]) as *const i32, 3)))
                    .bind_parameter_object(),
            ),
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<V>) {
        let _a0 = _a0.as_ptr() as *mut V;
        Constructor::construct(
            &raw mut (*this).__base,
            ((&mut (*_a0).__base).bind_rvalue(),),
        );
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, S, |s| {
        temporary!(__tmp_1: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        S::constructor_12_1(
            s,
            c"hello".as_ptr(),
            LvalueRef::bind(temporary!(__tmp_1 = CxxAllocator::zero_init())),
        )
    });
    s.__base[0_usize] = 'J' as libc::c_char;
    let c: *const S = &s;
    {
        {
            match (match ({
                (*libcc2rs::cout_unsafe()).put(s.__base[0_usize]);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_3,) => {
                    (*__tmp_3).put((&(*c)).__base[1_usize]);
                    &raw mut (*__tmp_3)
                }
            } as *mut Stream,)
            {
                (__tmp_2,) => {
                    (*__tmp_2).put(((s.__base).len() - 1) as u64);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&s.__base));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(v, V::constructor_1());
    (*(v.__base).element(1_usize)) = 7;
    {
        match (match ({
            let mut __tmp_6 = { *(v.__base).element(1_usize) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_6);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_5,) => {
                (*__tmp_5).put(*(v.__base).back());
                &raw mut (*__tmp_5)
            }
        } as *mut Stream,)
        {
            (__tmp_4,) => {
                (*__tmp_4).put(((v.__base).size()) as u64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        let mut __begin1: RandomAccessIterator<i32> = (v.__base).begin();
        let mut __end1: RandomAccessIterator<i32> = (v.__base).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32);
            {
                (*libcc2rs::cout_unsafe()).put(x);
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
    let mut t: S = s.clone();
    let _dtor_t = DestroyGuard::new(&raw mut t);
    {
        let __s = ::std::slice::from_raw_parts(c"!".as_ptr(), libc::strlen(c"!".as_ptr())).to_vec();
        (t.__base).append_chars(&__s);
    };
    {
        temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                match ({
                    let mut __tmp_8 = { (&t.__base) == (&s.__base) };
                    {
                        (*libcc2rs::cout_unsafe()).put(__tmp_8);
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream,)
                {
                    (__tmp_7,) => {
                        (*__tmp_7).put_str(&string_bytes(
                            &(*temporary!(
                                __tmp_9 = {
                                    let __range = (1_usize)
                                        ..::std::cmp::min(
                                            (1_usize).saturating_add(usize::MAX),
                                            (t.__base).len() - 1,
                                        );
                                    let mut __tmp1 = (t.__base)[__range].to_vec();
                                    __tmp1.push(0);
                                    __tmp1
                                }
                            )),
                        ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(t.extra);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut p: *mut V = &mut v as *mut V;
    (*((*p).__base).element(0_usize)) = 9;
    {
        {
            let mut __tmp_10 = { *((*p).__base).element(0_usize) };
            (*libcc2rs::cout_unsafe()).put(__tmp_10);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_3(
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
pub unsafe fn allocator_construct_4(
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
pub unsafe fn allocator_destroy_5(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_operator_EqualEqual_6(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn __cpp2rust_init_globals() {}
