#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __invoke_0(f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *const FnPtr<fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    let mut n: i32 = 5;
    let mut f: FnPtr<fn(i32) -> LvalueRef<i32>> = lambda!(
        {
            let v: *mut CxxVector<i32> = &mut v;
        },
        |mut i: i32| -> LvalueRef<i32> {
            return LvalueRef::bind(&mut (*(*v).element((i as usize))));
        }
    );
    let mut g: FnPtr<fn() -> LvalueRef<Const<CxxVector<i32>>>> = lambda!(
        {
            let v: *mut CxxVector<i32> = &mut v;
        },
        || -> LvalueRef<Const<CxxVector<i32>>> {
            return LvalueRef::bind(v);
        }
    );
    let a: *mut i32 = &mut (*((f.call(1)).as_ptr() as *mut i32));
    (*a) = 7;
    let b: *mut i32 = &mut (*((f.call(0)).as_ptr() as *mut i32));
    (*b) = 9;
    let c: *mut i32 = &mut (*((lambda!(
        {
            let n: *mut i32 = &mut n;
        },
        || -> LvalueRef<i32> {
            return LvalueRef::bind(n);
        }
    )
    .call())
    .as_ptr() as *mut i32));
    (*c).postfix_inc();
    (*((f.call(1)).as_ptr() as *mut i32)).postfix_inc();
    let mut d: i32 = (*((f.call(1)).as_ptr() as *mut i32));
    libc::printf(
        c"%d %d %d %d %zu\n".as_ptr() as *const libc::c_char,
        (*(v).element((0_usize))),
        (*(v).element((1_usize))),
        (n),
        (d),
        ((*((g.call()).as_ptr() as *const CxxVector<i32>)).size()),
    );
    let w: *const CxxVector<i32> = &(*((g.call()).as_ptr() as *const CxxVector<i32>));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(*w).element((0_usize))),
    );
    let mut p: *mut i32 = (&mut (*((f.call(0)).as_ptr() as *mut i32)) as *mut i32);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*p));
    (*((f.call(0)).as_ptr() as *mut i32)) = 3;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(*w).element((0_usize))),
    );
    {
        let __range1: *const CxxVector<i32> = &(*((g.call()).as_ptr() as *const CxxVector<i32>));
        let mut __begin1: RandomAccessIterator<i32> = (*__range1).begin();
        let mut __end1: RandomAccessIterator<i32> = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *const i32));
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
        }
    }
    let h: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
        unsafe {
            return ((x) + (1));
        }
    });
    let mut r: *mut FnPtr<fn(i32) -> i32> = cref_1(LvalueRef::bind(&h));
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_0 = 3);
                reference_wrapper_operator_Call_2(
                    LvalueRef::bind(&r),
                    RvalueRef::bind(&mut __tmp_0),
                )
            }),
        )
    };
    let mut k: *mut i32 = cref_3(LvalueRef::bind(&n));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*(k)));
    0
}
pub unsafe fn cref_1(
    object: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>,
) -> *mut FnPtr<fn(i32) -> i32> {
    let object = (object.as_ptr() as *const FnPtr<fn(i32) -> i32>);
    return (object).bind_lvalue_const().as_ptr() as *mut FnPtr<fn(i32) -> i32>;
}
pub unsafe fn cref_3(object: LvalueRef<Const<i32>>) -> *mut i32 {
    let object = (object.as_ptr() as *const i32);
    return (object).bind_lvalue_const().as_ptr() as *mut i32;
}
pub unsafe fn reference_wrapper_operator_Call_2(
    wrapper: LvalueRef<Const<*mut FnPtr<fn(i32) -> i32>>>,
    args: RvalueRef<i32>,
) -> i32 {
    let wrapper = (wrapper.as_ptr() as *const *mut FnPtr<fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_0(LvalueRef::bind((*wrapper)), RvalueRef::bind(args));
}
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
pub unsafe fn __cpp2rust_init_globals() {}
