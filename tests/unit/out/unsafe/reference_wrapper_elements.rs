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
pub struct Rec {
    pub w: i32,
}
pub unsafe fn twice_0(r: LvalueRef<Rec>) {
    let r = r.as_ptr() as *mut Rec;
    (*r).w *= 2;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Rec = Rec { w: 1 };
    let mut b: Rec = Rec { w: 2 };
    object!(by, CxxVector<*mut Rec>, |by| Constructor::construct(
        by,
        ((&mut (CxxInitializerList::new(
            &mut ([
                (&mut a).bind_lvalue().as_ptr(),
                (&mut b).bind_lvalue().as_ptr(),
            ]) as *const *mut Rec,
            2
        )))
            .bind_parameter_object(),)
    ));
    {
        let mut __begin1: RandomAccessIterator<*mut Rec> = (by).begin();
        let mut __end1: RandomAccessIterator<*mut Rec> = (by).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut r: *mut Rec = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut *mut Rec);
            (*(r)).w.postfix_inc();
        }
    }
    {
        let mut __begin1: RandomAccessIterator<*mut Rec> = (by).begin();
        let mut __end1: RandomAccessIterator<*mut Rec> = (by).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let r: *mut *mut Rec =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut *mut Rec));
            (*(*r)).w.postfix_inc();
        }
    }
    {
        let mut it: RandomAccessIterator<*mut Rec> = (by).begin();
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (&mut ((by).end())).bind_lvalue_const(),
        ) {
            'for_body: {
                (*(*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                    as *mut *mut Rec)))
                    .w
                    .postfix_inc();
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    {
        let mut it: RandomAccessIterator<*mut Rec> = (by).begin();
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (&mut ((by).end())).bind_lvalue_const(),
        ) {
            'for_body: {
                (*(*(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr())
                    .cast_const()))
                .w
                .postfix_inc();
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    let x: *mut Rec = *(by).element(0_usize);
    (*x).w += 10;
    let y: *mut Rec = {
        temporary!(__tmp_0: RandomAccessIterator<*mut Rec> = ZeroInitialization::zero_init());
        *((Indirection::indirection((temporary!(__tmp_0 = (by).begin())).bind_lvalue_const()))
            .as_ptr() as *mut *mut Rec)
    };
    (*y).w += 10;
    twice_0(LvalueRef::bind(*(by).element(1_usize)));
    {
        temporary!(__tmp_1: RandomAccessIterator<*mut Rec> = ZeroInitialization::zero_init());
        twice_0(LvalueRef::bind(
            *((Indirection::indirection((temporary!(__tmp_1 = (by).begin())).bind_lvalue_const()))
                .as_ptr() as *mut *mut Rec),
        ))
    };
    let z: *const Rec = *(by).front();
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        a.w,
        b.w,
        (*z).w,
    );
    0
}
pub unsafe fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<*mut Rec>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut *mut Rec {
    let self_ = self_.as_ptr() as *mut CxxAllocator<*mut Rec>;
    return <CxxAllocator<*mut Rec> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<*mut Rec>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<*mut Rec>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<*mut Rec>() as u64) as usize;
}
pub unsafe fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<*mut Rec>>,
    mut object: *mut *mut Rec,
    args: LvalueRef<Const<*mut Rec>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Rec>;
    let args = args.as_ptr() as *const *mut Rec;
    {
        let __p: *mut *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<*mut Rec>>,
    mut object: *mut *mut Rec,
    args: RvalueRef<*mut Rec>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Rec>;
    let args = args.as_ptr() as *mut *mut Rec;
    {
        let __p: *mut *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_5(
    _a0: LvalueRef<CxxAllocator<*mut Rec>>,
    mut object: *mut *mut Rec,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Rec>;
}
pub unsafe fn __cpp2rust_init_globals() {}
