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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
        Constructor::construct((v), ())
    });
    CxxVector::reserve((&mut v).bind_lvalue(), (8_usize));
    {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_0 = std::slice::from_raw_parts(
                    (c"a".as_ptr()),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            ))
            .bind_rvalue(),
        )
    };
    let r: *mut Vec<libc::c_char> = &mut (*(v).element((0_usize)));
    {
        (*libcc2rs::cout_unsafe()).put((1));
    };
    CxxVector::push_back((&mut v).bind_lvalue(), (r).bind_lvalue_const());
    {
        (*libcc2rs::cout_unsafe()).put((2));
    };
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (<LvalueRef<Vec<libc::c_char>>>::bind(r),),
    );
    {
        (*libcc2rs::cout_unsafe()).put((3));
    };
    let c: *const Vec<libc::c_char> = r;
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (<LvalueRef<Const<Vec<libc::c_char>>>>::bind(c),),
    );
    {
        (*libcc2rs::cout_unsafe()).put((4));
    };
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (<RvalueRef<Vec<libc::c_char>>>::bind(r),),
    );
    {
        (*libcc2rs::cout_unsafe()).put((5));
    };
    {
        temporary!(__tmp_1: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_1,
                Constructor::construct(
                    (&raw mut __tmp_1),
                    ((&mut ((v).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut *(v).element((1_usize))).bind_lvalue_const(),
        )
    };
    {
        match (({
            (*libcc2rs::cout_unsafe()).put((6));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_2,) => {
                (*__tmp_2).put((((v).size()) as u64));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (LvalueRef<Vec<libc::c_char>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (LvalueRef<Vec<libc::c_char>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write((*args).clone());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (LvalueRef<Const<Vec<libc::c_char>>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (LvalueRef<Const<Vec<libc::c_char>>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        let args = (args.as_ptr() as *const Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write((*args).clone());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (RvalueRef<Vec<libc::c_char>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (RvalueRef<Vec<libc::c_char>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(std::mem::replace((&mut (*args)), vec![0]));
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
