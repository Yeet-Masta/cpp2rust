#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __invoke_0(f: LvalueRef<F>) -> i32 {
    let f = f.as_ptr() as *mut F;
    {
        return F::operator_call_1(LvalueRef::bind(&raw mut (*f)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_1(f: LvalueRef<Const<F>>) -> i32 {
    let f = f.as_ptr() as *const F;
    {
        return F::operator_call_2(LvalueRef::bind(&raw const (*f)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_2(f: RvalueRef<F>) -> i32 {
    let f = f.as_ptr() as *mut F;
    {
        return F::operator_call_3(RvalueRef::bind(&raw mut (*f)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_3(f: RvalueRef<Const<F>>) -> i32 {
    let f = f.as_ptr() as *const F;
    {
        return F::operator_call_4(RvalueRef::bind(&raw const (*f)));
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_void_ {
    __empty: EmptyObject,
}
impl std_equal_to_void_ {
    pub unsafe fn operator_call_1_int_ptr_void_ptrref(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<*mut i32>,
        b: LvalueRef<*mut ::libc::c_void>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_void_;
        let a = a.as_ptr() as *mut *mut i32;
        let b = b.as_ptr() as *mut *mut ::libc::c_void;
        return ((*a) as *mut ::libc::c_void) == (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_void_ {
    __empty: EmptyObject,
}
impl std_less_void_ {
    pub unsafe fn operator_call_1_void_ptrref_int_ptr(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<*mut ::libc::c_void>,
        b: RvalueRef<*mut i32>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *mut *mut ::libc::c_void;
        let b = b.as_ptr() as *mut *mut i32;
        return (*a) < ((*b) as *mut ::libc::c_void);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_const_void_ptr_ {
    __empty: EmptyObject,
}
impl std_less_const_void_ptr_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<*const ::libc::c_void>>,
        b: LvalueRef<Const<*const ::libc::c_void>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_const_void_ptr_;
        let a = a.as_ptr() as *const *const ::libc::c_void;
        let b = b.as_ptr() as *const *const ::libc::c_void;
        return (*a) < (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_equal_to {
    __empty: EmptyObject,
}
impl std_ranges_equal_to {
    pub unsafe fn operator_call_1_int_ptr_void_ptrref(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<*mut i32>,
        u_: LvalueRef<*mut ::libc::c_void>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges_equal_to;
        let t_ = t_.as_ptr() as *mut *mut i32;
        let u_ = u_.as_ptr() as *mut *mut ::libc::c_void;
        return ((*t_) as *mut ::libc::c_void) == (*u_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_less {
    __empty: EmptyObject,
}
impl std_ranges_less {
    pub unsafe fn operator_call_1_int__ref_arr3arr_void_ptrref(
        this: LvalueRef<Const<Self>>,
        t_: *mut [i32; 3],
        u_: LvalueRef<*mut ::libc::c_void>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges_less;
        let u_ = u_.as_ptr() as *mut *mut ::libc::c_void;
        {
            {}
            let mut x_: u64 = ((*t_).as_mut_ptr() as *const ::libc::c_void) as u64;
            let mut y_: u64 = (*u_).cast_const() as u64;
            return (x_) < (y_);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_int_ptr_void_ptr(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<*mut i32>,
        u_: RvalueRef<*mut ::libc::c_void>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges_less;
        let t_ = t_.as_ptr() as *mut *mut i32;
        let u_ = u_.as_ptr() as *mut *mut ::libc::c_void;
        {
            {}
            let mut x_: u64 = ((*t_) as *const ::libc::c_void) as u64;
            let mut y_: u64 = (*u_).cast_const() as u64;
            return (x_) < (y_);
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_greater_equal {
    __empty: EmptyObject,
}
impl std_ranges_greater_equal {
    pub unsafe fn operator_call_1_int_ptr_void_ptr(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<*mut i32>,
        u_: RvalueRef<*mut ::libc::c_void>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges_greater_equal;
        let t_ = t_.as_ptr() as *mut *mut i32;
        let u_ = u_.as_ptr() as *mut *mut ::libc::c_void;
        return {
            temporary!(__tmp_0: std_ranges_less = ZeroInitialization::zero_init());
            !(std_ranges_less::operator_call_1_int_ptr_void_ptr(
                LvalueRef::bind(&(*(temporary!(__tmp_0 = <std_ranges_less>::default())))),
                RvalueRef::bind(t_),
                RvalueRef::bind(u_),
            ))
        };
    }
}
pub static mut in_place_index_4: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_integer_sequence_unsigned_long_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple__ {
    __empty: EmptyObject,
}
impl std_tuple__ {
    pub unsafe fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_ptr() as *mut std_tuple__;
        let _a0 = _a0.as_ptr() as *mut std_tuple__;
    }
}
impl std___cpp2rust_partial_true__F_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<F>,
    ) {
        let f = f.as_ptr() as *mut F;
        (&raw mut (*this).__f).write(*f);
        (&raw mut (*this).__bound).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_partial_true__F____invocable_std___cpp2rust_partial_true__F__ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_partial_true__F____invocable_const_std___cpp2rust_partial_true__F__ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_partial_true__F____invocable_std___cpp2rust_partial_true__F__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_partial_true__F____invocable_const_std___cpp2rust_partial_true__F__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_partial_true__F_ {
    __f: F,
    __bound: std_tuple__,
}
impl std___cpp2rust_partial_true__F_ {
    unsafe fn __call_1_class_std___cpp2rust_partial_true__struct_F__ref(
        self_: LvalueRef<std___cpp2rust_partial_true__F_>,
        mut _a1: std_integer_sequence_unsigned_long_,
    ) -> i32 {
        let self_ = self_.as_ptr() as *mut std___cpp2rust_partial_true__F_;
        {
            return invoke_5(LvalueRef::bind(&mut (*self_).__f));
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __call_1_const_class_std___cpp2rust_partial_true__struct_F__ref(
        self_: LvalueRef<Const<std___cpp2rust_partial_true__F_>>,
        mut _a1: std_integer_sequence_unsigned_long_,
    ) -> i32 {
        let self_ = self_.as_ptr() as *const std___cpp2rust_partial_true__F_;
        {
            return invoke_6(LvalueRef::bind(&(*self_).__f));
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __call_1_class_std___cpp2rust_partial_true__struct_F_(
        self_: RvalueRef<std___cpp2rust_partial_true__F_>,
        mut _a1: std_integer_sequence_unsigned_long_,
    ) -> i32 {
        let self_ = self_.as_ptr() as *mut std___cpp2rust_partial_true__F_;
        {
            return invoke_7(RvalueRef::bind(&mut (*self_).__f));
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __call_1_const_class_std___cpp2rust_partial_true__struct_F_(
        self_: RvalueRef<Const<std___cpp2rust_partial_true__F_>>,
        mut _a1: std_integer_sequence_unsigned_long_,
    ) -> i32 {
        let self_ = self_.as_ptr() as *const std___cpp2rust_partial_true__F_;
        {
            return invoke_8(RvalueRef::bind(&(*self_).__f));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_3(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_partial_true__F_;
        return std___cpp2rust_partial_true__F_::__call_1_class_std___cpp2rust_partial_true__struct_F__ref ( LvalueRef ::bind ( & mut ( * this ) ) , <std_integer_sequence_unsigned_long_ >::default() , ) ;
    }
    pub unsafe fn operator_call_5(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std___cpp2rust_partial_true__F_;
        return std___cpp2rust_partial_true__F_::__call_1_const_class_std___cpp2rust_partial_true__struct_F__ref ( LvalueRef ::bind ( & ( * this ) ) , <std_integer_sequence_unsigned_long_ >::default() , ) ;
    }
    pub unsafe fn operator_call_7(this: RvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_partial_true__F_;
        return std___cpp2rust_partial_true__F_::__call_1_class_std___cpp2rust_partial_true__struct_F_ ( RvalueRef ::bind ( & mut ( * this ) ) , <std_integer_sequence_unsigned_long_ >::default() , ) ;
    }
    pub unsafe fn operator_call_9(this: RvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std___cpp2rust_partial_true__F_;
        return std___cpp2rust_partial_true__F_::__call_1_const_class_std___cpp2rust_partial_true__struct_F_ ( RvalueRef ::bind ( & ( * this ) ) , <std_integer_sequence_unsigned_long_ >::default() , ) ;
    }
}
pub unsafe fn bind_front_9(f: RvalueRef<F>) -> std___cpp2rust_partial_true__F_ {
    let f = f.as_ptr() as *mut F;
    return {
        let mut __v: std___cpp2rust_partial_true__F_ = ZeroInitialization::zero_init();
        std___cpp2rust_partial_true__F_::constructor_1_1(
            &raw mut __v,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(f),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct F {
    __empty: EmptyObject,
}
impl F {
    pub unsafe fn operator_call_1(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut F;
        return 1;
    }
    pub unsafe fn operator_call_2(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const F;
        return 2;
    }
    pub unsafe fn operator_call_3(this: RvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut F;
        return 3;
    }
    pub unsafe fn operator_call_4(this: RvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const F;
        return 4;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Node {
    pub v: i32,
    pub next: *mut Node,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: [i32; 3] = [1, 2, 3];
    let mut v: *mut ::libc::c_void = a.as_mut_ptr().offset((1) as isize) as *mut ::libc::c_void;
    {
        temporary!(__tmp_6: std_ranges_equal_to = ZeroInitialization::zero_init());
        temporary!(__tmp_7: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: std_equal_to_void_ = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_10: std_ranges_less = ZeroInitialization::zero_init());
        temporary!(__tmp_11: std_less_void_ = ZeroInitialization::zero_init());
        temporary!(__tmp_12: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_13: std_ranges_greater_equal = ZeroInitialization::zero_init());
        temporary!(__tmp_14: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_15: *mut ::libc::c_void = ZeroInitialization::zero_init());
        {
            match (match (match (match (match ({
                {
                    (*libcc2rs::cout_unsafe())
                        .put((v) == (a.as_mut_ptr().offset((1) as isize) as *mut ::libc::c_void));
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put(((&mut a[(1) as usize] as *mut i32) as *mut ::libc::c_void) == (v));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_5,) => {
                    (*__tmp_5).put({
                        temporary!(
                            __tmp_7 = (&mut a[(0) as usize] as *mut i32).offset((1) as isize)
                        );
                        std_ranges_equal_to::operator_call_1_int_ptr_void_ptrref(
                            LvalueRef::bind(
                                &(*(temporary!(__tmp_6 = <std_ranges_equal_to>::default()))),
                            ),
                            RvalueRef::bind(&mut __tmp_7),
                            LvalueRef::bind(&mut v),
                        )
                    });
                    &raw mut (*__tmp_5)
                }
            } as *mut Stream,)
            {
                (__tmp_4,) => {
                    (*__tmp_4).put({
                        temporary!(__tmp_9 = a.as_mut_ptr().offset((2) as isize));
                        std_equal_to_void_::operator_call_1_int_ptr_void_ptrref(
                            LvalueRef::bind(
                                &(*(temporary!(__tmp_8 = <std_equal_to_void_>::default()))),
                            ),
                            RvalueRef::bind(&mut __tmp_9),
                            LvalueRef::bind(&mut v),
                        )
                    });
                    &raw mut (*__tmp_4)
                }
            } as *mut Stream,)
            {
                (__tmp_3,) => {
                    (*__tmp_3).put(
                        std_ranges_less::operator_call_1_int__ref_arr3arr_void_ptrref(
                            LvalueRef::bind(
                                &(*(temporary!(__tmp_10 = <std_ranges_less>::default()))),
                            ),
                            &mut a,
                            LvalueRef::bind(&mut v),
                        ),
                    );
                    &raw mut (*__tmp_3)
                }
            } as *mut Stream,)
            {
                (__tmp_2,) => {
                    (*__tmp_2).put({
                        temporary!(__tmp_12 = a.as_mut_ptr().offset((2) as isize));
                        std_less_void_::operator_call_1_void_ptrref_int_ptr(
                            LvalueRef::bind(
                                &(*(temporary!(__tmp_11 = <std_less_void_>::default()))),
                            ),
                            LvalueRef::bind(&mut v),
                            RvalueRef::bind(&mut __tmp_12),
                        )
                    });
                    &raw mut (*__tmp_2)
                }
            } as *mut Stream,)
            {
                (__tmp_1,) => {
                    (*__tmp_1).put({
                        temporary!(__tmp_14 = a.as_mut_ptr().offset((1) as isize));
                        temporary!(
                            __tmp_15 = (a.as_mut_ptr().offset((1) as isize)) as *mut ::libc::c_void
                        );
                        std_ranges_greater_equal::operator_call_1_int_ptr_void_ptr(
                            LvalueRef::bind(
                                &(*(temporary!(__tmp_13 = <std_ranges_greater_equal>::default()))),
                            ),
                            RvalueRef::bind(&mut __tmp_14),
                            RvalueRef::bind(&mut __tmp_15),
                        )
                    });
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut cv: *const ::libc::c_void = (&mut a[(2) as usize] as *mut i32) as *const ::libc::c_void;
    {
        temporary!(__tmp_17: std_less_const_void_ptr_ = ZeroInitialization::zero_init());
        {
            match ({
                {
                    (*libcc2rs::cout_unsafe()).put((cv) == ((v).cast_const()));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((cv) > ((v).cast_const()));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_16,) => {
                    (*__tmp_16).put(std_less_const_void_ptr_::operator_call(
                        LvalueRef::bind(
                            &(*(temporary!(__tmp_17 = <std_less_const_void_ptr_>::default()))),
                        ),
                        LvalueRef::bind(&(v).cast_const()),
                        LvalueRef::bind(&cv),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut p: (i32, Vec<libc::c_char>) = (
        1,
        std::slice::from_raw_parts(
            c"a".as_ptr(),
            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec(),
    );
    let _dtor_p = DestroyGuard::new(&raw mut p);
    {
        {
            let mut __tmp_18 = { (&mut (p).0 as *mut i32) == (&mut *(p).get_mut::<0>()) };
            (*libcc2rs::cout_unsafe()).put(__tmp_18);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut g: std___cpp2rust_partial_true__F_ = {
        temporary!(__tmp_19: F = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_19 = <F>::default());
            bind_front_9(RvalueRef::bind(&mut __tmp_19))
        }
    };
    let cg: std___cpp2rust_partial_true__F_ = g;
    {
        match (match (match ({
            let mut __tmp_23 =
                { std___cpp2rust_partial_true__F_::operator_call_3(LvalueRef::bind(&raw mut g)) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_23);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_22,) => {
                (*__tmp_22).put(std___cpp2rust_partial_true__F_::operator_call_5(
                    LvalueRef::bind(&raw const cg),
                ));
                &raw mut (*__tmp_22)
            }
        } as *mut Stream,)
        {
            (__tmp_21,) => {
                (*__tmp_21).put(std___cpp2rust_partial_true__F_::operator_call_7(
                    RvalueRef::bind(&raw mut g),
                ));
                &raw mut (*__tmp_21)
            }
        } as *mut Stream,)
        {
            (__tmp_20,) => {
                (*__tmp_20).put(std___cpp2rust_partial_true__F_::operator_call_9(
                    RvalueRef::bind(&raw const cg),
                ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(items, CxxVector<(*mut Node, i32)>, |items| {
        Constructor::construct(items, ())
    });
    let mut n1: Node = Node {
        v: 1,
        next: std::ptr::null_mut(),
    };
    let mut n2: Node = Node {
        v: 2,
        next: (&mut n1 as *mut Node),
    };
    &mut *CxxVector::emplace_back(
        (&mut items).bind_lvalue(),
        (
            <RvalueRef<*mut Node>>::bind(&mut (&mut n1 as *mut Node)),
            <RvalueRef<i32>>::bind(&mut (1)),
        ),
    );
    &mut *CxxVector::emplace_back(
        (&mut items).bind_lvalue(),
        (
            <RvalueRef<*mut Node>>::bind(&mut (&mut n2 as *mut Node)),
            <RvalueRef<i32>>::bind(&mut (2)),
        ),
    );
    {
        let mut __begin1: RandomAccessIterator<(*mut Node, i32)> = (items).begin();
        let mut __end1: RandomAccessIterator<(*mut Node, i32)> = (items).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let __decomp_10: *mut (*mut Node, i32) =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (*mut Node, i32)));
            let node: *mut *mut Node = &mut *(*__decomp_10).get_mut::<0>();
            let k: *mut i32 = &mut *(*__decomp_10).get_mut::<1>();
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((*(*node)).v);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(*k);
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*(*node)).next).is_null());
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
    0
}
pub unsafe fn invoke_5(f: LvalueRef<F>) -> i32 {
    let f = f.as_ptr() as *mut F;
    return __invoke_0(LvalueRef::bind(f));
}
pub unsafe fn invoke_6(f: LvalueRef<Const<F>>) -> i32 {
    let f = f.as_ptr() as *const F;
    return __invoke_1(LvalueRef::bind(f));
}
pub unsafe fn invoke_7(f: RvalueRef<F>) -> i32 {
    let f = f.as_ptr() as *mut F;
    return __invoke_2(RvalueRef::bind(f));
}
pub unsafe fn invoke_8(f: RvalueRef<Const<F>>) -> i32 {
    let f = f.as_ptr() as *const F;
    return __invoke_3(RvalueRef::bind(f));
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(*mut Node, i32)>,
        (RvalueRef<*mut Node>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (*mut Node, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(*mut Node, i32)>>,
        p: *mut (*mut Node, i32),
        __args: (RvalueRef<*mut Node>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<(*mut Node, i32)>;
        let args_2 = args_2.as_ptr() as *mut *mut Node;
        let args_3 = args_3.as_ptr() as *mut i32;
        &({
            let __p: *mut (*mut Node, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write((*args_2, *args_3));
            __p
        });
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_4);
}
