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
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct T {
    pub id: i32,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c"+".as_ptr()) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).id);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
            }
        };
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut T;
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c"-".as_ptr()) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).id);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
            }
        };
        (*this).id = -1_i32;
    }
}
pub unsafe fn f_0(mut n: i32) -> i32 {
    let mut i: i32 = 0_i32;
    let mut a: T = unsafe { <T>::zero_init() };
    let mut _dtor_a = None;
    let mut v: CxxVector<i32> = ZeroInitialization::zero_init();
    let mut _dtor_v = None;
    let mut b: T = unsafe { <T>::zero_init() };
    let mut _dtor_b = None;
    goto_block!({
        '__entry: {
            i = 0;
            a = {
                let mut __v: T = ZeroInitialization::zero_init();
                T::constructor_1(&raw mut __v, 1);
                __v
            };
            _dtor_a = Some(DestroyGuard::new(&raw mut a));
            v = {
                let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
                Constructor::construct(
                    &raw mut __v,
                    (
                        (&mut (CxxInitializerList::new(&mut ([1, 2]) as *const i32, 2)))
                            .bind_parameter_object(),
                    ),
                );
                __v
            };
            _dtor_v = Some(DestroyGuard::new(&raw mut v));
        }
        'again: {
            b = {
                let mut __v: T = ZeroInitialization::zero_init();
                T::constructor_1(&raw mut __v, 2);
                __v
            };
            _dtor_b = Some(DestroyGuard::new(&raw mut b));
            CxxVector::push_back((&mut v).bind_lvalue(), i);
            {
                match ({
                    {
                        (*libcc2rs::cout_unsafe()).put(a.id);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(b.id);
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream,)
                {
                    (__tmp_0,) => {
                        (*__tmp_0).put(((v).size()) as u64);
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
            if (*i.prefix_inc()) < (n) {
                {
                    _dtor_b = None;
                    goto!('again);
                };
            }
            {
                object!(c, T::constructor_1(3));
                if (i) < ((n) + (1)) {
                    i.postfix_inc();
                    goto!('end);
                }
            }
        }
        'end: {
            {
                {
                    (*libcc2rs::cout_unsafe()).put(a.id);
                };
                {
                    (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                }
            };
            return ((v).size()) as i32;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        {
            let mut __tmp_1 = { f_0(3) };
            (*libcc2rs::cout_unsafe()).put(__tmp_1);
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
pub unsafe fn __cpp2rust_init_globals() {}
