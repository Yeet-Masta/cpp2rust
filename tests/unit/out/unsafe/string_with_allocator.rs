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
    let mut a: CxxAllocator<libc::c_char> = CxxAllocator::zero_init();
    let _dtor_a = DestroyGuard::new(&raw mut a);
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"abc".as_ptr()),
        (0..)
            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut t: Vec<libc::c_char> = vec![('x' as libc::c_char); (3_usize) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let _dtor_t = DestroyGuard::new(&raw mut t);
    let mut u: Vec<libc::c_char> = (s).clone();
    let _dtor_u = DestroyGuard::new(&raw mut u);
    object!(v, (Vec<libc::c_char>), |v| basic_string_construct_0(
        v,
        LvalueRef::bind(&s),
        1_usize,
        LvalueRef::bind(&a),
    ));
    let mut w: Vec<libc::c_char> = vec![0];
    let _dtor_w = DestroyGuard::new(&raw mut w);
    object!(x, (Vec<libc::c_char>), |x| {
        temporary!(__tmp_0: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0 = RandomAccessIterator::Vec((s).as_mut_ptr()));
            temporary!(__tmp_1 = RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1)));
            basic_string_construct_1(
                x,
                ParameterObject::bind(&mut __tmp_0),
                ParameterObject::bind(&mut __tmp_1),
                LvalueRef::bind(&a),
            )
        })
    });
    object!(y, (Vec<libc::c_char>), |y| {
        temporary!(__tmp_3: [ libc::c_char ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_2: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_2 = CxxInitializerList::new(
                    (temporary!(__tmp_3 = [('a' as libc::c_char), ('b' as libc::c_char),])
                        as *const libc::c_char),
                    2
                )
            );
            basic_string_construct_2(y, ParameterObject::bind(&mut __tmp_2), LvalueRef::bind(&a))
        })
    });
    let mut z: Vec<libc::c_char> = std::slice::from_raw_parts((c"hello".as_ptr()), (2_usize))
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let _dtor_z = DestroyGuard::new(&raw mut z);
    let mut q: Vec<libc::c_char> = std::mem::replace((&mut u), vec![0]);
    let _dtor_q = DestroyGuard::new(&raw mut q);
    {
        {
            {
                {
                    {
                        {
                            {
                                {
                                    {
                                        {
                                            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&s)));
                                        };
                                        {
                                            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&t)));
                                        }
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&u)));
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&v)));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&w)));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&x)));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&y)));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&z)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&q)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn basic_string_construct_0(
    __return: *mut Vec<libc::c_char>,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let other = (other.as_ptr() as *const Vec<libc::c_char>);
    let _a2 = (_a2.as_ptr() as *const CxxAllocator<libc::c_char>);
    if ((pos) > ((*other).len() - 1)) {
        std::process::abort();
    }
    __return.write(
        std::slice::from_raw_parts(
            ((*other).as_ptr().offset((pos) as isize)),
            ((((*other).len() - 1) as u64).wrapping_sub((pos as u64)) as usize),
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_construct_1(
    __return: *mut Vec<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let _a2 = (_a2.as_ptr() as *const CxxAllocator<libc::c_char>);
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __tmp_4 = {
                    (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut libc::c_char))
                };
                (string).pop();
                (string).push((__tmp_4));
                (string).push(0)
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace((&mut string), vec![0]));
    return;
}
pub unsafe fn basic_string_construct_2(
    __return: *mut Vec<libc::c_char>,
    list: ParameterObject<CxxInitializerList<libc::c_char>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let list = (list.as_ptr() as *mut CxxInitializerList<libc::c_char>);
    let _a1 = (_a1.as_ptr() as *const CxxAllocator<libc::c_char>);
    __return.write(
        std::slice::from_raw_parts(((*list).begin()), ((*list).size()))
            .to_vec()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn __cpp2rust_init_globals() {}
