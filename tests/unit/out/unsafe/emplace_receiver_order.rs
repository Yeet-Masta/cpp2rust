#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn select_rows_0(
    mut rows: *mut CxxVector<CxxVector<i32>>,
    mut calls: *mut i32,
) -> *mut CxxVector<CxxVector<i32>> {
    (*calls).prefix_inc();
    (*(*(*rows).element(0_usize)).element(2_usize)) = 9;
    return rows;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut bound: i32 = 0;
        'loop_: while (bound) < (2) {
            'for_body: {
                object!(rows, CxxVector<CxxVector<i32>>, |rows| {
                    temporary!(__tmp_0: [ CxxVector<i32> ; 1] = ZeroInitialization::zero_init());
                    Constructor::construct(
                        rows,
                        ((&mut (CxxInitializerList::new(
                            temporary!(__tmp_0, {
                                Constructor::construct(
                                    &raw mut (*&raw mut __tmp_0)[0],
                                    ((&mut (CxxInitializerList::new(
                                        &mut ([1, 2, 3]) as *const i32,
                                        3,
                                    )))
                                        .bind_parameter_object(),),
                                );
                            }) as *const CxxVector<i32>,
                            1,
                        )))
                            .bind_parameter_object(),),
                    )
                });
                CxxVector::reserve((&mut rows).bind_lvalue(), 2_usize);
                let mut calls: i32 = 0;
                if bound != 0 {
                    let mut receiver: *mut CxxVector<CxxVector<i32>> = select_rows_0(
                        &mut rows as *mut CxxVector<CxxVector<i32>>,
                        &mut calls as *mut i32,
                    );
                    {
                        temporary!(__tmp_1: *mut i32 = ZeroInitialization::zero_init());
                        temporary!(__tmp_2: *mut i32 = ZeroInitialization::zero_init());
                        CxxVector::emplace_back(
                            (receiver).bind_lvalue(),
                            (
                                <RvalueRef<*mut i32>>::bind(temporary!(
                                    __tmp_1 = (*(rows).element(0_usize)).data()
                                )),
                                <RvalueRef<*mut i32>>::bind(temporary!(
                                    __tmp_2 =
                                        (*(rows).element(0_usize)).data().offset((3) as isize)
                                )),
                            ),
                        );
                    };
                } else {
                    {
                        temporary!(__tmp_3: *mut i32 = ZeroInitialization::zero_init());
                        temporary!(__tmp_4: *mut i32 = ZeroInitialization::zero_init());
                        CxxVector::emplace_back(
                            (select_rows_0(
                                &mut rows as *mut CxxVector<CxxVector<i32>>,
                                &mut calls as *mut i32,
                            ))
                            .bind_lvalue(),
                            (
                                <RvalueRef<*mut i32>>::bind(temporary!(
                                    __tmp_3 = (*(rows).element(0_usize)).data()
                                )),
                                <RvalueRef<*mut i32>>::bind(temporary!(
                                    __tmp_4 =
                                        (*(rows).element(0_usize)).data().offset((3) as isize)
                                )),
                            ),
                        );
                    };
                }
                libc::printf(
                    c"source=%d inserted=%d calls=%d\n".as_ptr() as *const libc::c_char,
                    *(*(rows).element(0_usize)).element(2_usize),
                    *(*(rows).element(1_usize)).element(2_usize),
                    calls,
                );
            }
            bound.prefix_inc();
        }
    }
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
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut CxxVector<i32> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    return <CxxAllocator<CxxVector<i32>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_4(_a0: LvalueRef<Const<CxxAllocator<CxxVector<i32>>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<CxxVector<i32>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<CxxVector<i32>>() as u64) as usize;
}
pub unsafe fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
    args: LvalueRef<Const<CxxVector<i32>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    let args = args.as_ptr() as *const CxxVector<i32>;
    {
        let __p: *mut CxxVector<i32> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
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
pub unsafe fn allocator_construct_7(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
    args: RvalueRef<CxxVector<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    let args = args.as_ptr() as *mut CxxVector<i32>;
    {
        let __p: *mut CxxVector<i32> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_9(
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
pub unsafe fn allocator_destroy_10(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_11(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<i32>>,
        (RvalueRef<*mut i32>, RvalueRef<*mut i32>),
        OrphanRuleMarker,
    > for CxxVector<i32>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<i32>>>,
        p: *mut CxxVector<i32>,
        __args: (RvalueRef<*mut i32>, RvalueRef<*mut i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
        let args_2 = args_2.as_ptr() as *mut *mut i32;
        let args_3 = args_3.as_ptr() as *mut *mut i32;
        {
            temporary!(__tmp_5: *mut i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_6: *mut i32 = ZeroInitialization::zero_init());
            &({
                let __p: *mut CxxVector<i32> = (p as *mut ::libc::c_void).cast();
                {
                    Constructor::construct(__p, ());
                    let mut __pos = (*(__p)).end();
                    CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                        (__p).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(__tmp_5 = *args_2)).bind_parameter_object(),
                        (temporary!(__tmp_6 = *args_3)).bind_parameter_object(),
                    );
                };
                __p
            })
        };
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
