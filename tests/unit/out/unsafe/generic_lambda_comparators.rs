#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn mk_0(c: LvalueRef<FnPtr<fn(i32, i32) -> bool>>) -> FnPtr<Generic> {
    let c = c.as_ptr() as *mut FnPtr<fn(i32, i32) -> bool>;
    return lambda!(
        Generic,
        {
            let c: *mut FnPtr<fn(i32, i32) -> bool> = c;
        },
        |a: LvalueRef<i32>, b: LvalueRef<i32>| -> bool {
            let a = a.as_ptr() as *mut i32;
            let b = b.as_ptr() as *mut i32;
            return (*c).call(*a, *b);
        },
        |a: LvalueRef<i32>, b: LvalueRef<Const<i32>>| -> bool {
            let a = a.as_ptr() as *mut i32;
            let b = b.as_ptr() as *const i32;
            return (*c).call(*a, *b);
        },
        |a: LvalueRef<Const<i32>>, b: LvalueRef<i32>| -> bool {
            let a = a.as_ptr() as *const i32;
            let b = b.as_ptr() as *mut i32;
            return (*c).call(*a, *b);
        },
        |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
            let a = a.as_ptr() as *const i32;
            let b = b.as_ptr() as *const i32;
            return (*c).call(*a, *b);
        }
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([5, 3, 1, 4,]) as *const i32, 4)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_0 = (v).begin());
            temporary!(__tmp_1 = (v).end());
            sort_1(
                ParameterObject::bind(&mut __tmp_0),
                ParameterObject::bind(&mut __tmp_1),
                lambda!(Generic, {}, |mut a: i32, mut b: i32| -> bool {
                    return (a) > (b);
                }),
            )
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *(v).element(0_usize),
    );
    {
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_2 = (v).begin());
            temporary!(__tmp_3 = (v).end());
            sort_2(
                ParameterObject::bind(&mut __tmp_2),
                ParameterObject::bind(&mut __tmp_3),
                lambda!(
                    Generic,
                    {},
                    |a: LvalueRef<i32>, b: LvalueRef<i32>| -> bool {
                        let a = a.as_ptr() as *mut i32;
                        let b = b.as_ptr() as *mut i32;
                        return (*a) < (*b);
                    },
                    |a: LvalueRef<i32>, b: LvalueRef<Const<i32>>| -> bool {
                        let a = a.as_ptr() as *mut i32;
                        let b = b.as_ptr() as *const i32;
                        return (*a) < (*b);
                    },
                    |a: LvalueRef<Const<i32>>, b: LvalueRef<i32>| -> bool {
                        let a = a.as_ptr() as *const i32;
                        let b = b.as_ptr() as *mut i32;
                        return (*a) < (*b);
                    },
                    |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                        let a = a.as_ptr() as *const i32;
                        let b = b.as_ptr() as *const i32;
                        return (*a) < (*b);
                    }
                ),
            )
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *(v).element(0_usize),
    );
    let mut less: FnPtr<fn(i32, i32) -> bool> =
        FnPtr::<fn(i32, i32) -> bool>::new(|mut a: i32, mut b: i32| -> bool {
            unsafe {
                return (a) > (b);
            }
        });
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_4 = (v).begin());
            temporary!(__tmp_5 = (v).end());
            sort_3(
                ParameterObject::bind(&mut __tmp_4),
                ParameterObject::bind(&mut __tmp_5),
                mk_0(LvalueRef::bind(&mut less)),
            )
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *(v).element(0_usize),
    );
    0
}
pub unsafe fn sort_1(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_6,
                Constructor::construct(&raw mut __tmp_6, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_7,
                Constructor::construct(&raw mut __tmp_7, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_4(
                ParameterObject::bind(&mut __tmp_6),
                ParameterObject::bind(&mut __tmp_7),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn sort_2(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_8,
                Constructor::construct(&raw mut __tmp_8, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_9,
                Constructor::construct(&raw mut __tmp_9, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_5(
                ParameterObject::bind(&mut __tmp_8),
                ParameterObject::bind(&mut __tmp_9),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn sort_3(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_10,
                Constructor::construct(&raw mut __tmp_10, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_11,
                Constructor::construct(&raw mut __tmp_11, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_6(
                ParameterObject::bind(&mut __tmp_10),
                ParameterObject::bind(&mut __tmp_11),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn stable_sort_generic_4(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_12,
                Constructor::construct(&raw mut __tmp_12, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_13,
                Constructor::construct(&raw mut __tmp_13, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                    let a = a.as_ptr() as *const i32;
                    let b = b.as_ptr() as *const i32;
                    return (*comp).spec::<fn(i32, i32) -> bool>(0).call(*a, *b);
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_5(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_14,
                Constructor::construct(&raw mut __tmp_14, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_15,
                Constructor::construct(&raw mut __tmp_15, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                    let a = a.as_ptr() as *const i32;
                    let b = b.as_ptr() as *const i32;
                    return (*comp)
                        .spec::<fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool>(3)
                        .call(LvalueRef::bind(a), LvalueRef::bind(b));
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_6(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_16,
                Constructor::construct(&raw mut __tmp_16, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_17,
                Constructor::construct(&raw mut __tmp_17, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                    let a = a.as_ptr() as *const i32;
                    let b = b.as_ptr() as *const i32;
                    return (*comp)
                        .spec::<fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool>(3)
                        .call(LvalueRef::bind(a), LvalueRef::bind(b));
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn allocator_allocate_7(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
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
pub unsafe fn allocator_destroy_11(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn __cpp2rust_init_globals() {}
