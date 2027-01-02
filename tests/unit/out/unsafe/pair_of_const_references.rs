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
    pub k: CxxVector<i32>,
    pub v: CxxVector<Vec<libc::c_char>>,
}
impl S {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_ptr() as *mut S;
        Constructor::construct(&raw mut (*this).k, ((&mut (*_a0).k).bind_rvalue(),));
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(
            &raw mut (*this).k,
            (
                (&mut (CxxInitializerList::new(&mut ([1, 2]) as *const i32, 2)))
                    .bind_parameter_object(),
            ),
        );
        {
            temporary!(__tmp_0: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
            Constructor::construct(
                &raw mut (*this).v,
                ((&mut (CxxInitializerList::new(
                    temporary!(
                        __tmp_0 = [
                            std::slice::from_raw_parts(
                                c"a".as_ptr(),
                                (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                            std::slice::from_raw_parts(
                                c"b".as_ptr(),
                                (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                        ]
                    ) as *const Vec<libc::c_char>,
                    2,
                )))
                    .bind_parameter_object(),),
            )
        };
    }
}
pub unsafe fn at_0(
    __return: *mut (LvalueRef<Const<i32>>, LvalueRef<Const<Vec<libc::c_char>>>),
    s: LvalueRef<Const<S>>,
    mut i: i32,
) {
    let s = s.as_ptr() as *const S;
    __return.write((
        (&*((*s).k).element(i as usize)).bind_lvalue_const(),
        (&*((*s).v).element(i as usize)).bind_lvalue_const(),
    ));
    return;
}
pub unsafe fn mut_1(
    __return: *mut (LvalueRef<Const<i32>>, LvalueRef<Vec<libc::c_char>>),
    s: LvalueRef<S>,
    mut i: i32,
) {
    let s = s.as_ptr() as *mut S;
    __return.write((
        (&mut *((*s).k).element(i as usize)).bind_lvalue_const(),
        (&mut *((*s).v).element(i as usize)).bind_lvalue(),
    ));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, S::constructor_1());
    object!(
        __decomp_2,
        (LvalueRef<Const<i32>>, LvalueRef<Const<Vec<libc::c_char>>>),
        |__decomp_2| at_0(__decomp_2, LvalueRef::bind(&s), 0,)
    );
    let a: *const i32 = (*(&mut *(__decomp_2).get_mut::<0>())).as_ptr() as *const i32;
    let b: *const Vec<libc::c_char> =
        (*(&mut *(__decomp_2).get_mut::<1>())).as_ptr() as *const Vec<libc::c_char>;
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put(*a);
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*b)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        object!(
            __decomp_3,
            (LvalueRef<Const<i32>>, LvalueRef<Const<Vec<libc::c_char>>>),
            |__decomp_3| at_0(__decomp_3, LvalueRef::bind(&s), 1,)
        );
        let k: *const i32 = (*(&*(__decomp_3).get::<0>())).as_ptr() as *const i32;
        let v: *const Vec<libc::c_char> =
            (*(&*(__decomp_3).get::<1>())).as_ptr() as *const Vec<libc::c_char>;
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put(*k);
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*v)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        };
    }
    object!(
        __decomp_4,
        (LvalueRef<Const<i32>>, LvalueRef<Vec<libc::c_char>>),
        |__decomp_4| mut_1(__decomp_4, LvalueRef::bind(&mut s), 1,)
    );
    let k: *const i32 = (*(&mut *(__decomp_4).get_mut::<0>())).as_ptr() as *const i32;
    let v: *mut Vec<libc::c_char> =
        (*(&mut *(__decomp_4).get_mut::<1>())).as_ptr() as *mut Vec<libc::c_char>;
    {
        let __s = ::std::slice::from_raw_parts(c"x".as_ptr(), libc::strlen(c"x".as_ptr())).to_vec();
        (*v).append_chars(&__s);
    };
    {
        match ({
            (*libcc2rs::cout_unsafe()).put(*k);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_1,) => {
                (*__tmp_1).put_str(&string_bytes(&(*(s.v).element(1_usize))));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        p,
        (LvalueRef<Const<i32>>, LvalueRef<Vec<libc::c_char>>),
        |p| mut_1(p, LvalueRef::bind(&mut s), 0,)
    );
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"q".as_ptr(), libc::strlen(c"q".as_ptr())).to_vec();
        __s.push(0);
        (*((p).1.as_ptr() as *mut Vec<libc::c_char>)) = __s;
    };
    {
        match ({
            {
                (*libcc2rs::cout_unsafe()).put(*((p).0.as_ptr() as *const i32));
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    &(*((p).1.as_ptr() as *mut Vec<libc::c_char>)),
                ));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_2,) => {
                (*__tmp_2).put_str(&string_bytes(&(*(s.v).element(0_usize))));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        c,
        (LvalueRef<Const<i32>>, LvalueRef<Const<Vec<libc::c_char>>>),
        |c| Constructor::construct(c, ((&mut p).bind_lvalue_const(),))
    );
    {
        match ({
            (*libcc2rs::cout_unsafe()).put(*((c).0.as_ptr() as *const i32));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_3,) => {
                (*__tmp_3).put(((*((c).1.as_ptr() as *const Vec<libc::c_char>)).len() - 1) as u64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(copy, (i32, Vec<libc::c_char>), |copy| {
        Constructor::construct(copy, ((&mut c).bind_lvalue_const(),))
    });
    {
        let __s = ::std::slice::from_raw_parts(c"z".as_ptr(), libc::strlen(c"z".as_ptr())).to_vec();
        ((copy).1).append_chars(&__s);
    };
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(copy).1));
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    &(*((c).1.as_ptr() as *const Vec<libc::c_char>)),
                ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn allocator_allocate_5(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_7(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_8(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_9(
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
pub unsafe fn allocator_construct_10(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_11(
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
pub unsafe fn allocator_construct_12(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_destroy_13(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_14(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_operator_EqualEqual_15(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_16(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
pub unsafe fn __cpp2rust_init_globals() {}
