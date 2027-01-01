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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __sigset_t_struct {
    pub __val: [u64; 16],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct stack_t {
    pub ss_sp: *mut ::libc::c_void,
    pub ss_flags: i32,
    pub ss_size: usize,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct _libc_fpxreg {
    pub significand: [u16; 4],
    pub exponent: u16,
    pub __glibc_reserved1: [u16; 3],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct _libc_xmmreg {
    pub element: [u32; 4],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct _libc_fpstate {
    pub cwd: u16,
    pub swd: u16,
    pub ftw: u16,
    pub fop: u16,
    pub rip: u64,
    pub rdp: u64,
    pub mxcsr: u32,
    pub mxcr_mask: u32,
    pub _st: [_libc_fpxreg; 8],
    pub _xmm: [_libc_xmmreg; 16],
    pub __glibc_reserved1: [u32; 24],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct mcontext_t_struct {
    pub gregs: [i64; 23],
    pub fpregs: *mut _libc_fpstate,
    pub __reserved1: [u64; 8],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ucontext_t {
    pub uc_flags: u64,
    pub uc_link: *mut ucontext_t,
    pub uc_stack: stack_t,
    pub uc_mcontext: mcontext_t_struct,
    pub uc_sigmask: __sigset_t_struct,
    pub __fpregs_mem: _libc_fpstate,
    pub __ssp: [u64; 4],
    pub __place: u64,
}
pub unsafe fn sigemptyset_0(mut set: *mut __sigset_t_struct) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i as usize)
            < ((::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div(::std::mem::size_of::<u64>() as usize))
        {
            'for_body: {
                (*set).__val[(i) as usize] = 0_u64;
            }
            i.prefix_inc();
        }
    }
    return 0;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __cpp2rust_context_start {
    pub __function: Option<unsafe fn()>,
    pub __count: i32,
    pub __args: [i32; 8],
    pub __link: *mut ucontext_t,
}
pub unsafe fn __cpp2rust_run_context_1(mut arg: *mut ::libc::c_void) -> u64 {
    let mut start: __cpp2rust_context_start = *(arg as *mut __cpp2rust_context_start);
    c_free(arg);
    let mut a: *mut i32 = start.__args.as_mut_ptr();
    switch!(match start.__count {
        __v if __v == 0 => {
            (start.__function).unwrap()();
            break;
        }
        __v if __v == 1 => {
            (std::mem::transmute::<Option<unsafe fn()>, Option<unsafe fn(i32)>>(start.__function))
                .unwrap()(*a.offset((0) as isize));
            break;
        }
        __v if __v == 2 => {
            {
                let _arg0: i32 = *a.offset((0) as isize);
                let _arg1: i32 = *a.offset((1) as isize);
                (std::mem::transmute::<Option<unsafe fn()>, Option<unsafe fn(i32, i32)>>(
                    start.__function,
                ))
                .unwrap()(_arg0, _arg1)
            };
            break;
        }
        __v if __v == 3 => {
            {
                let _arg0: i32 = *a.offset((0) as isize);
                let _arg1: i32 = *a.offset((1) as isize);
                let _arg2: i32 = *a.offset((2) as isize);
                (std::mem::transmute::<Option<unsafe fn()>, Option<unsafe fn(i32, i32, i32)>>(
                    start.__function,
                ))
                .unwrap()(_arg0, _arg1, _arg2)
            };
            break;
        }
        __v if __v == 4 => {
            {
                let _arg0: i32 = *a.offset((0) as isize);
                let _arg1: i32 = *a.offset((1) as isize);
                let _arg2: i32 = *a.offset((2) as isize);
                let _arg3: i32 = *a.offset((3) as isize);
                (std::mem::transmute::<Option<unsafe fn()>, Option<unsafe fn(i32, i32, i32, i32)>>(
                    start.__function,
                ))
                .unwrap()(_arg0, _arg1, _arg2, _arg3)
            };
            break;
        }
        __v if __v == 5 => {
            {
                let _arg0: i32 = *a.offset((0) as isize);
                let _arg1: i32 = *a.offset((1) as isize);
                let _arg2: i32 = *a.offset((2) as isize);
                let _arg3: i32 = *a.offset((3) as isize);
                let _arg4: i32 = *a.offset((4) as isize);
                (std::mem::transmute::<
                    Option<unsafe fn()>,
                    Option<unsafe fn(i32, i32, i32, i32, i32)>,
                >(start.__function))
                .unwrap()(_arg0, _arg1, _arg2, _arg3, _arg4)
            };
            break;
        }
        __v if __v == 6 => {
            {
                let _arg0: i32 = *a.offset((0) as isize);
                let _arg1: i32 = *a.offset((1) as isize);
                let _arg2: i32 = *a.offset((2) as isize);
                let _arg3: i32 = *a.offset((3) as isize);
                let _arg4: i32 = *a.offset((4) as isize);
                let _arg5: i32 = *a.offset((5) as isize);
                (std::mem::transmute::<
                    Option<unsafe fn()>,
                    Option<unsafe fn(i32, i32, i32, i32, i32, i32)>,
                >(start.__function))
                .unwrap()(_arg0, _arg1, _arg2, _arg3, _arg4, _arg5)
            };
            break;
        }
        __v if __v == 7 => {
            {
                let _arg0: i32 = *a.offset((0) as isize);
                let _arg1: i32 = *a.offset((1) as isize);
                let _arg2: i32 = *a.offset((2) as isize);
                let _arg3: i32 = *a.offset((3) as isize);
                let _arg4: i32 = *a.offset((4) as isize);
                let _arg5: i32 = *a.offset((5) as isize);
                let _arg6: i32 = *a.offset((6) as isize);
                (std::mem::transmute::<
                    Option<unsafe fn()>,
                    Option<unsafe fn(i32, i32, i32, i32, i32, i32, i32)>,
                >(start.__function))
                .unwrap()(_arg0, _arg1, _arg2, _arg3, _arg4, _arg5, _arg6)
            };
            break;
        }
        _ => {
            {
                let _arg0: i32 = *a.offset((0) as isize);
                let _arg1: i32 = *a.offset((1) as isize);
                let _arg2: i32 = *a.offset((2) as isize);
                let _arg3: i32 = *a.offset((3) as isize);
                let _arg4: i32 = *a.offset((4) as isize);
                let _arg5: i32 = *a.offset((5) as isize);
                let _arg6: i32 = *a.offset((6) as isize);
                let _arg7: i32 = *a.offset((7) as isize);
                (std::mem::transmute::<
                    Option<unsafe fn()>,
                    Option<unsafe fn(i32, i32, i32, i32, i32, i32, i32, i32)>,
                >(start.__function))
                .unwrap()(_arg0, _arg1, _arg2, _arg3, _arg4, _arg5, _arg6, _arg7)
            };
        }
    });
    if !(!(start.__link).is_null()) {
        libcc2rs::cpp2rust_exit(0);
    }
    return (*start.__link).__place;
}
pub unsafe fn getcontext_2(mut context: *mut ucontext_t) -> i32 {
    (*context).__place = libcc2rs::unsafe_context::save(context as *mut ::libc::c_void);
    return 0;
}
pub unsafe fn setcontext_3(mut context: *const ucontext_t) -> i32 {
    return libcc2rs::unsafe_context::switch(
        0 as *mut ::libc::c_void,
        context as *const ::libc::c_void,
        std::ptr::null_mut(),
        (*context).__place,
    );
}
pub unsafe fn swapcontext_4(mut old: *mut ucontext_t, mut context: *const ucontext_t) -> i32 {
    return libcc2rs::unsafe_context::switch(
        old as *mut ::libc::c_void,
        context as *const ::libc::c_void,
        &mut (*old).__place as *mut u64,
        (*context).__place,
    );
}
pub unsafe fn makecontext_5(
    mut context: *mut ucontext_t,
    mut function: Option<unsafe fn()>,
    mut count: i32,
    __args: Box<[VaArg]>,
) {
    let mut start: *mut __cpp2rust_context_start = (c_malloc(::std::mem::size_of::<
        __cpp2rust_context_start,
    >())) as *mut __cpp2rust_context_start;
    ((*start).__function) = function;
    (*start).__count = count;
    (*start).__link = (*context).uc_link;
    let mut args: *const VaArg = ::std::ptr::null();
    args = __args.as_ptr();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) && ((i) < (8)) {
            'for_body: {
                (*start).__args[(i) as usize] = args.arg::<i32>();
            }
            i.prefix_inc();
        }
    };
    (*context).__place = libcc2rs::unsafe_context::make(
        context as *mut ::libc::c_void,
        Some(__cpp2rust_run_context_1 as unsafe fn(*mut ::libc::c_void) -> u64),
        start as *mut ::libc::c_void,
    );
}
pub static mut main_context_6: libcc2rs::LazyStatic<ucontext_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <ucontext_t>::default() });
pub static mut a_7: libcc2rs::LazyStatic<ucontext_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <ucontext_t>::default() });
pub static mut b_8: libcc2rs::LazyStatic<ucontext_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <ucontext_t>::default() });
pub static mut loop_9: libcc2rs::LazyStatic<ucontext_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <ucontext_t>::default() });
pub static mut local_10: libcc2rs::LazyThreadLocal<i32> =
    libcc2rs::LazyThreadLocal::new(|| unsafe { 5 });
pub unsafe fn first_11() {
    libc::puts((c"a1".as_ptr().cast_mut()).cast_const());
    (*libcc2rs::LazyThreadLocal::get(&raw mut local_10)) = 6;
    swapcontext_4(
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut a_7)) as *mut ucontext_t,
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut b_8)) as *mut ucontext_t).cast_const(),
    );
    libc::printf(
        (c"a2 %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        *libcc2rs::LazyThreadLocal::get(&raw mut local_10),
    );
    swapcontext_4(
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut a_7)) as *mut ucontext_t,
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut b_8)) as *mut ucontext_t).cast_const(),
    );
    libc::puts((c"a3".as_ptr().cast_mut()).cast_const());
}
pub unsafe fn second_12(mut x: i32, mut y: i32) {
    libc::printf(
        (c"b1 %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        x,
        y,
        *libcc2rs::LazyThreadLocal::get(&raw mut local_10),
    );
    (*libcc2rs::LazyThreadLocal::get(&raw mut local_10)) = 7;
    swapcontext_4(
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut b_8)) as *mut ucontext_t,
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut a_7)) as *mut ucontext_t).cast_const(),
    );
    libc::puts((c"b2".as_ptr().cast_mut()).cast_const());
    setcontext_3(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut a_7)) as *mut ucontext_t).cast_const(),
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct gen_ {
    pub self_: ucontext_t,
    pub caller: ucontext_t,
    pub value: i32,
    pub done: i32,
}
pub unsafe fn produce_13(mut lo: u32, mut hi: u32) {
    let mut g: *mut gen_ = ((lo as usize) | ((hi as usize) << (32))) as *mut gen_;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                (*g).value = (i) * (i);
                {
                    let _old: *mut ucontext_t = &mut (*g).self_ as *mut ucontext_t;
                    let _context: *const ucontext_t =
                        (&raw mut (*g).caller as *mut ucontext_t).cast_const();
                    swapcontext_4(_old, _context)
                };
            }
            i.prefix_inc();
        }
    }
    (*g).done = 1;
}
pub unsafe fn make_14() -> *mut gen_ {
    let mut g: *mut gen_ = c_calloc(1_usize, ::std::mem::size_of::<gen_>()) as *mut gen_;
    getcontext_2(&mut (*g).self_ as *mut ucontext_t);
    (*g).self_.uc_stack.ss_sp = c_malloc(65536_usize);
    (*g).self_.uc_stack.ss_size = 65536_usize;
    (*g).self_.uc_link = &mut (*g).caller as *mut ucontext_t;
    let mut p: usize = g as usize;
    makecontext_5(
        &mut (*g).self_ as *mut ucontext_t,
        std::mem::transmute::<Option<unsafe fn(u32, u32)>, Option<unsafe fn()>>(Some(
            produce_13 as unsafe fn(u32, u32),
        )),
        2,
        Box::new([(p as u32).into(), (((p) >> (32)) as u32).into()]),
    );
    return g;
}
pub unsafe fn next_15(mut g: *mut gen_) -> i32 {
    {
        let _old: *mut ucontext_t = &mut (*g).caller as *mut ucontext_t;
        let _context: *const ucontext_t = (&raw mut (*g).self_ as *mut ucontext_t).cast_const();
        swapcontext_4(_old, _context)
    };
    return !((*g).done != 0) as i32;
}
pub unsafe fn last_16() {
    libc::puts((c"last".as_ptr().cast_mut()).cast_const());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    getcontext_2(&raw mut (*libcc2rs::LazyStatic::get(&raw mut a_7)) as *mut ucontext_t);
    (*libcc2rs::LazyStatic::get(&raw mut a_7)).uc_stack.ss_sp =
        (*libcc2rs::LazyStatic::get(&raw mut s1_17)).as_mut_ptr() as *mut ::libc::c_void;
    (*libcc2rs::LazyStatic::get(&raw mut a_7)).uc_stack.ss_size =
        ::std::mem::size_of::<[libc::c_char; 65536]>();
    (*libcc2rs::LazyStatic::get(&raw mut a_7)).uc_link =
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut main_context_6)) as *mut ucontext_t;
    sigemptyset_0(
        &mut (*libcc2rs::LazyStatic::get(&raw mut a_7)).uc_sigmask as *mut __sigset_t_struct,
    );
    makecontext_5(
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut a_7)) as *mut ucontext_t,
        Some(first_11 as unsafe fn()),
        0,
        Box::new([]),
    );
    getcontext_2(&raw mut (*libcc2rs::LazyStatic::get(&raw mut b_8)) as *mut ucontext_t);
    (*libcc2rs::LazyStatic::get(&raw mut b_8)).uc_stack.ss_sp =
        (*libcc2rs::LazyStatic::get(&raw mut s2_18)).as_mut_ptr() as *mut ::libc::c_void;
    (*libcc2rs::LazyStatic::get(&raw mut b_8)).uc_stack.ss_size =
        ::std::mem::size_of::<[libc::c_char; 65536]>();
    (*libcc2rs::LazyStatic::get(&raw mut b_8)).uc_link = std::ptr::null_mut();
    makecontext_5(
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut b_8)) as *mut ucontext_t,
        std::mem::transmute::<Option<unsafe fn(i32, i32)>, Option<unsafe fn()>>(Some(
            second_12 as unsafe fn(i32, i32),
        )),
        2,
        Box::new([(3).into(), (-4_i32).into()]),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        swapcontext_4(
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut main_context_6)) as *mut ucontext_t,
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut a_7)) as *mut ucontext_t).cast_const(),
        ),
        *libcc2rs::LazyThreadLocal::get(&raw mut local_10),
    );
    let mut g: *mut gen_ = make_14();
    let mut h: *mut gen_ = make_14();
    next_15(h);
    'loop_: while next_15(g) != 0 {
        libc::printf(
            (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (*g).value,
        );
        if next_15(h) != 0 {
            libc::printf(
                (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (*h).value,
            );
        }
        libc::puts((c"".as_ptr().cast_mut()).cast_const());
    }
    c_free((*g).self_.uc_stack.ss_sp);
    c_free(g as *mut ::libc::c_void);
    getcontext_2(&raw mut (*libcc2rs::LazyStatic::get(&raw mut a_7)) as *mut ucontext_t);
    (*libcc2rs::LazyStatic::get(&raw mut a_7)).uc_link = std::ptr::null_mut();
    (*libcc2rs::LazyStatic::get(&raw mut a_7)).uc_stack.ss_sp =
        (*libcc2rs::LazyStatic::get(&raw mut s1_17)).as_mut_ptr() as *mut ::libc::c_void;
    (*libcc2rs::LazyStatic::get(&raw mut a_7)).uc_stack.ss_size =
        ::std::mem::size_of::<[libc::c_char; 65536]>();
    makecontext_5(
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut a_7)) as *mut ucontext_t,
        Some(last_16 as unsafe fn()),
        0,
        Box::new([]),
    );
    libc::fflush(c_stdout());
    setcontext_3(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut a_7)) as *mut ucontext_t).cast_const(),
    );
    0
}
static mut s1_17: libcc2rs::LazyStatic<[libc::c_char; 65536]> =
    libcc2rs::LazyStatic::new(|| unsafe { [0 as libc::c_char; 65536] });
static mut s2_18: libcc2rs::LazyStatic<[libc::c_char; 65536]> =
    libcc2rs::LazyStatic::new(|| unsafe { [0 as libc::c_char; 65536] });
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut main_context_6);
    libcc2rs::LazyStatic::get(&raw mut a_7);
    libcc2rs::LazyStatic::get(&raw mut b_8);
    libcc2rs::LazyStatic::get(&raw mut loop_9);
}
