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
pub struct X___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    pub v: CxxVector<i32>,
    pub n: i64,
}
impl X___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        a: ParameterObject<RandomAccessIterator<libc::c_char>>,
        b: ParameterObject<RandomAccessIterator<libc::c_char>>,
    ) {
        let a = a.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let b = b.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        Constructor::construct(&raw mut (*this).v, (3_usize,));
        {
            temporary!(__tmp_0: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_1: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            (&raw mut (*this).n).write(
                ({
                    temporary!(
                        __tmp_0,
                        Constructor::construct(&raw mut __tmp_0, ((a).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_1,
                        Constructor::construct(&raw mut __tmp_1, ((b).bind_lvalue_const(),))
                    );
                    distance_0(
                        ParameterObject::bind(&mut __tmp_0),
                        ParameterObject::bind(&mut __tmp_1),
                    )
                }) as i64,
            );
        }
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<X___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut X___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___;
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
        (&raw mut (*this).n).write((*_a0).n);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct X_const_char_ptr_ {
    pub v: CxxVector<i32>,
    pub n: i64,
}
impl X_const_char_ptr_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut a: *const libc::c_char,
        mut b: *const libc::c_char,
    ) {
        Constructor::construct(&raw mut (*this).v, (3_usize,));
        (&raw mut (*this).n).write(distance_1(a, b) as i64);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<X_const_char_ptr_>) {
        let _a0 = _a0.as_ptr() as *mut X_const_char_ptr_;
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
        (&raw mut (*this).n).write((*_a0).n);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"abc".as_ptr(),
        (0..)
            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(
        x,
        X___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        |x| {
            temporary!(__tmp_2: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_3: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            X___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1(
                x,
                ParameterObject::bind(temporary!(
                    __tmp_2,
                    Constructor::construct(
                        &raw mut __tmp_2,
                        (
                            (&mut (RandomAccessIterator::Vec((s).as_mut_ptr())))
                                .bind_lvalue_const(),
                        )
                    )
                )),
                ParameterObject::bind(temporary!(
                    __tmp_3,
                    Constructor::construct(
                        &raw mut __tmp_3,
                        (
                            (&mut (RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1))))
                                .bind_lvalue_const(),
                        )
                    )
                )),
            )
        }
    );
    libc::printf(c"%ld\n".as_ptr() as *const libc::c_char, x.n);
    object!(
        y,
        X_const_char_ptr_::constructor_1(
            ((s).as_mut_ptr()).cast_const(),
            ((s).as_mut_ptr().offset((2) as isize)).cast_const()
        )
    );
    libc::printf(c"%ld\n".as_ptr() as *const libc::c_char, y.n);
    0
}
pub unsafe fn distance_between_2(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
}
pub unsafe fn distance_between_3(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    return ((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64 as isize;
}
pub unsafe fn distance_0(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    {
        temporary!(__tmp_4: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_4,
                Constructor::construct(&raw mut __tmp_4, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_5,
                Constructor::construct(&raw mut __tmp_5, ((last).bind_lvalue_const(),))
            );
            distance_between_2(
                ParameterObject::bind(&mut __tmp_4),
                ParameterObject::bind(&mut __tmp_5),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_1(mut first: *const libc::c_char, mut last: *const libc::c_char) -> isize {
    return distance_between_3(first, last, RandomAccessIteratorTag);
}
pub unsafe fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_5(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_construct_7(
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
pub unsafe fn allocator_construct_8(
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
pub unsafe fn allocator_destroy_9(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_operator_EqualEqual_10(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn __cpp2rust_init_globals() {}
