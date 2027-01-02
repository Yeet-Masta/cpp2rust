#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn reduce_0(mut v: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>) -> i32 {
    let mut r: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                r += v.lanes[(i) as usize];
            }
            i.prefix_inc();
        }
    }
    return r;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Color {
    pub c: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
}
impl Color {
    pub unsafe fn operator_mul(this: LvalueRef<Const<Self>>, mut s: f32) -> Color {
        let this = this.as_ptr() as *const Color;
        return Color {
            c: (((*this).c) * (<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::splat(s))),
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
    let mut a: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::new([1, 2, 3, 4]);
    let mut b: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::new([4, 3, 2, 1]);
    let mut m: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        (((a).clone()).lanes_gt((b).clone())).select((a).clone(), (b).clone());
    {
        match ({
            {
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put(m.lanes[(0) as usize]);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(m.lanes[(1) as usize]);
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(m.lanes[(2) as usize]);
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(m.lanes[(3) as usize]);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_0,) => {
                (*__tmp_0).put(reduce_0(a));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut n: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ((a)
        - (<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(1)))
    .lanes_eq(Default::default());
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put(n.lanes[(0) as usize]);
            };
            {
                (*libcc2rs::cout_unsafe()).put(n.lanes[(1) as usize]);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut c: Color = Color {
        c: <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([1_f32, 2_f32, 3_f32, 4_f32]),
    };
    c = Color::operator_mul(LvalueRef::bind(&raw const c), 2_f32);
    {
        {
            (*libcc2rs::cout_unsafe()).put(c.c.lanes[(3) as usize]);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        list,
        (CxxVector<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>),
        |list| Constructor::construct(list, (3_usize, (&mut a).bind_lvalue_const()))
    );
    (*(list).element(1_usize)) += (b).clone();
    {
        {
            {
                match ({
                    let mut __tmp_2 = { (*(list).element(1_usize)).lanes[(0) as usize] };
                    {
                        (*libcc2rs::cout_unsafe()).put(__tmp_2);
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream,)
                {
                    (__tmp_1,) => {
                        (*__tmp_1).put((*(list).element(2_usize)).lanes[(0) as usize]);
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(
                    (::std::mem::size_of::<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>()
                        as u64),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let k: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = a;
    let mut f: FnPtr<fn(i32) -> i32> = lambda!(
        {
            let k: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = k;
        },
        |mut i: i32| -> i32 {
            return k.lanes[(i) as usize];
        }
    );
    {
        {
            let mut __tmp_3 = { f.call(2) };
            (*libcc2rs::cout_unsafe()).put(__tmp_3);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> {
    let self_ =
        (self_.as_ptr() as *mut CxxAllocator<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>);
    return <CxxAllocator<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_max_size_2(
    _a0: LvalueRef<Const<CxxAllocator<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>>>,
) -> usize {
    let _a0 =
        (_a0.as_ptr() as *const CxxAllocator<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>);
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        (::std::mem::size_of::<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>() as u64),
    ) as usize;
}
pub unsafe fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>>,
    mut object: *mut ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    args: LvalueRef<Const<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>>,
) {
    let _a0 =
        (_a0.as_ptr() as *mut CxxAllocator<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>);
    let args = (args.as_ptr() as *const ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>);
    {
        let __p: *mut ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
            (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>>,
    mut object: *mut ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    args: RvalueRef<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>,
) {
    let _a0 =
        (_a0.as_ptr() as *mut CxxAllocator<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>);
    let args = (args.as_ptr() as *mut ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>);
    {
        let __p: *mut ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
            (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_5(
    _a0: LvalueRef<CxxAllocator<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>>,
    mut object: *mut ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
) {
    let _a0 =
        (_a0.as_ptr() as *mut CxxAllocator<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>);
}
pub unsafe fn __cpp2rust_init_globals() {}
