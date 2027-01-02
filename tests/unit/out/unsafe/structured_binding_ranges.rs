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
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_identity {
    __empty: EmptyObject,
}
impl std_identity {
    pub unsafe fn operator_call_1_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_identity;
        let t_ = t_.as_ptr() as *mut i32;
        return LvalueRef::bind(t_);
    }
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let this = this.as_ptr() as *const std_identity;
        let t_ = t_.as_ptr() as *mut i32;
        return RvalueRef::bind(t_);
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
    pub unsafe fn operator_call_1_int_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<i32>,
        u_: LvalueRef<i32>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges_equal_to;
        let t_ = t_.as_ptr() as *mut i32;
        let u_ = u_.as_ptr() as *mut i32;
        return (*t_) == (*u_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_unreachable_sentinel_t {
    __empty: EmptyObject,
}
pub static mut enable_borrowed_range_1: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: EmptyObject,
}
impl std_ranges___access__Begin {
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        {
            {
                return std_ranges_iota_view_int__int_::begin(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
        {
            {
                return std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_int_>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_ranges_single_view_int_;
        {
            {
                return std_ranges_single_view_int_::begin_5(LvalueRef::bind(&raw mut (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__End {
    __empty: EmptyObject,
}
impl std_ranges___access__End {
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        {
            {
                return std_ranges_iota_view_int__int_::end_9(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
        {
            {
                return std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_int_>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_ranges_single_view_int_;
        {
            {
                return std_ranges_single_view_int_::end_7(LvalueRef::bind(&raw mut (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Size {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Empty {
    __empty: EmptyObject,
}
pub static mut begin_2: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_3: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_4: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_5: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_iota_view_int__int__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_single_view_int__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: EmptyObject,
}
pub static mut advance_6: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: EmptyObject,
}
pub static mut prev_7: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
pub unsafe fn __invoke_8(f: LvalueRef<std_identity>, args: RvalueRef<i32>) -> RvalueRef<i32> {
    let f = f.as_ptr() as *mut std_identity;
    let args = args.as_ptr() as *mut i32;
    {
        return RvalueRef::bind(
            &mut (*((std_identity::operator_call_1_int(
                LvalueRef::bind(&raw const (*f)),
                RvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_9(f: LvalueRef<std_identity>, args: LvalueRef<i32>) -> LvalueRef<i32> {
    let f = f.as_ptr() as *mut std_identity;
    let args = args.as_ptr() as *mut i32;
    {
        return LvalueRef::bind(
            &mut (*((std_identity::operator_call_1_int_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_10(
    f: LvalueRef<std_ranges_equal_to>,
    args_1: RvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> bool {
    let f = f.as_ptr() as *mut std_ranges_equal_to;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return std_ranges_equal_to::operator_call_1_int_int_ref(
            LvalueRef::bind(&raw const (*f)),
            RvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_2_1(this: *mut Self, mut i_: std_ranges_iota_view_int__int___Iterator , mut s_: std_ranges_iota_view_int__int___Iterator , ) { (&raw mut (*this)._M_begin).write(i_ ); (&raw mut (*this)._M_end).write(s_ ); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} }
static mut _S_store_size_11: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (((true) as std_ranges_subrange_kind) == (std_ranges_subrange_kind_sized)) && (!(true))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_
{
    __empty: EmptyObject,
}
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_ {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: u64) {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ > , _M_begin : std_ranges_iota_view_int__int___Iterator , _M_end : std_ranges_iota_view_int__int___Iterator , _M_size : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_ , }
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_begin).write(<std_ranges_iota_view_int__int___Iterator >::default() ); (&raw mut (*this)._M_end).write(<std_ranges_iota_view_int__int___Iterator >::default() ); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} pub unsafe fn begin_8 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_iota_view_int__int___Iterator { let this =  this.as_ptr() as *const std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ; return ( * this ) . _M_begin ;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , ) -> std_ranges_iota_view_int__int___Iterator { let this =  this.as_ptr() as *const std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ; return ( * this ) . _M_end ;
} }
pub unsafe fn get_12(
    r_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
) -> std_ranges_iota_view_int__int___Iterator {
    let r_ =  r_.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
    {
        return std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * r_ ) ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn get_13(
    r_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
) -> std_ranges_iota_view_int__int___Iterator {
    let r_ =  r_.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
    {
        return std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * r_ ) ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___search_fn {
    __empty: EmptyObject,
}
impl std_ranges___search_fn {
    pub unsafe fn operator_call_1_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator_int_ptr_int_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , mut first1_ : std_ranges_iota_view_int__int___Iterator , mut last1_ : std_ranges_iota_view_int__int___Iterator , mut first2_ : *mut i32 , mut last2_ : *mut i32 , mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.as_ptr() as *const std_ranges___search_fn;
        if ({
            let _x_: *const std_ranges_iota_view_int__int___Iterator = &first1_;
            operator_eq_14(LvalueRef::bind(_x_), LvalueRef::bind(&last1_))
        }) || ((first2_) == (last2_))
        {
            return {
                let mut __v: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, first1_ , first1_ ) ;
                __v
            };
        }
        'loop_: while true {
            'loop_: while true {
                if {
                    let _x_: *const std_ranges_iota_view_int__int___Iterator = &first1_;
                    operator_eq_14(LvalueRef::bind(_x_), LvalueRef::bind(&last1_))
                } {
                    return {
                        let mut __v: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, first1_ , first1_ ) ;
                        __v
                    };
                }
                if {
                    temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
                    __invoke_10(
                        LvalueRef::bind(&mut pred_),
                        RvalueRef::bind(
                            ({
                                temporary!(
                                    __tmp_0 =
                                        std_ranges_iota_view_int__int___Iterator::operator_deref(
                                            LvalueRef::bind(&raw const first1_),
                                        )
                                );
                                __invoke_8(
                                    LvalueRef::bind(&mut proj1_),
                                    RvalueRef::bind(&mut __tmp_0),
                                )
                            })
                            .as_ptr() as *mut i32,
                        ),
                        LvalueRef::bind(
                            (__invoke_9(
                                LvalueRef::bind(&mut proj2_),
                                LvalueRef::bind(&mut (*first2_)),
                            ))
                            .as_ptr() as *mut i32,
                        ),
                    )
                } {
                    break;
                }
                std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(
                    &raw mut first1_,
                ));
            }
            let mut cur1_: std_ranges_iota_view_int__int___Iterator = first1_;
            let mut cur2_: *mut i32 = first2_;
            'loop_: while true {
                if (*cur2_.prefix_inc()) == (last2_) {
                    return {
                        let mut __v: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, first1_ ,   * ((std_ranges_iota_view_int__int___Iterator :: operator_inc_5 ( LvalueRef::bind(&raw mut cur1_ ) , ) ).as_ptr() as *mut std_ranges_iota_view_int__int___Iterator )   ) ;
                        __v
                    };
                }
                if {
                    let _x_: *const std_ranges_iota_view_int__int___Iterator =
                        &(*((std_ranges_iota_view_int__int___Iterator::operator_inc_5(
                            LvalueRef::bind(&raw mut cur1_),
                        ))
                        .as_ptr()
                            as *mut std_ranges_iota_view_int__int___Iterator));
                    operator_eq_14(LvalueRef::bind(_x_), LvalueRef::bind(&last1_))
                } {
                    return {
                        let mut __v: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, cur1_ , cur1_ ) ;
                        __v
                    };
                }
                if {
                    temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
                    !(__invoke_10(
                        LvalueRef::bind(&mut pred_),
                        RvalueRef::bind(
                            ({
                                temporary!(
                                    __tmp_1 =
                                        std_ranges_iota_view_int__int___Iterator::operator_deref(
                                            LvalueRef::bind(&raw const cur1_),
                                        )
                                );
                                __invoke_8(
                                    LvalueRef::bind(&mut proj1_),
                                    RvalueRef::bind(&mut __tmp_1),
                                )
                            })
                            .as_ptr() as *mut i32,
                        ),
                        LvalueRef::bind(
                            (__invoke_9(
                                LvalueRef::bind(&mut proj2_),
                                LvalueRef::bind(&mut (*cur2_)),
                            ))
                            .as_ptr() as *mut i32,
                        ),
                    ) as bool)
                } {
                    std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(
                        &raw mut first1_,
                    ));
                    break;
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__class_std_ranges_single_view_int__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >, r2_: LvalueRef<std_ranges_single_view_int_ >, mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.as_ptr() as *const std_ranges___search_fn;
        let r1_ =  r1_.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
        let r2_ = r2_.as_ptr() as *mut std_ranges_single_view_int_;
        return {
            let __object = &raw const (*this);
            let _first1_: std_ranges_iota_view_int__int___Iterator  = std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_2)) ) , LvalueRef ::bind ( r1_ ) , ) ;
            let _last1_: std_ranges_iota_view_int__int___Iterator  = std_ranges___access__End :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_3)) ) , LvalueRef ::bind ( r1_ ) , ) ;
            let _first2_: *mut i32 =
                std_ranges___access__Begin::operator_call_2_class_std_ranges_single_view_int__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_2)),
                    ),
                    LvalueRef::bind(r2_),
                );
            let _last2_: *mut i32 =
                std_ranges___access__End::operator_call_2_class_std_ranges_single_view_int__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_3)),
                    ),
                    LvalueRef::bind(r2_),
                );
            let _proj1_: std_identity = proj1_;
            let _proj2_: std_identity = proj2_;
            std_ranges___search_fn :: operator_call_1_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator_int_ptr_int_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , _first1_ , _last1_ , _first2_ , _last2_ , pred_ , _proj1_ , _proj2_ , )
        };
    }
}
pub static mut search_15: std::cell::LazyCell<std_ranges___search_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___search_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box_int_ {
    _M_value: i32,
}
impl std_ranges___detail___box_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<i32>) {
        let t_ = t_.as_ptr() as *mut i32;
        (&raw mut (*this)._M_value).write(*t_);
    }
    pub unsafe fn operator_arrow_16(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_ranges___detail___box_int_;
        return &mut (*this)._M_value;
    }
}
impl Default for std_ranges___detail___box_int_ {
    fn default() -> Self {
        unsafe { std_ranges___detail___box_int_ { _M_value: 0_i32 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_single_view_int_ {
    pub __base: EmptyBase<std_ranges_view_interface_std_ranges_single_view_int__>,
    _M_value: std_ranges___detail___box_int_,
}
impl std_ranges_single_view_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<i32>) {
        let t_ = t_.as_ptr() as *mut i32;
        std_ranges___detail___box_int_::constructor_3(
            &raw mut (*this)._M_value,
            RvalueRef::bind(t_),
        );
    }
    pub unsafe fn begin_5(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_ranges_single_view_int_;
        return std_ranges_single_view_int_::data_10(LvalueRef::bind(this));
    }
    pub unsafe fn end_7(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_ranges_single_view_int_;
        return std_ranges_single_view_int_::data_10(LvalueRef::bind(this)).offset((1) as isize);
    }
    pub unsafe fn data_10(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_ranges_single_view_int_;
        return std_ranges___detail___box_int_::operator_arrow_16(LvalueRef::bind(
            &raw mut (*this)._M_value,
        ));
    }
}
impl Default for std_ranges_single_view_int_ {
    fn default() -> Self {
        unsafe {
            std_ranges_single_view_int_ {
                __base: EmptyBase::new(
                    <std_ranges_view_interface_std_ranges_single_view_int__>::default(),
                ),
                _M_value: <std_ranges___detail___box_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___iota_view_iter_cat_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_int__int___Sentinel {
    _M_bound: i32,
}
impl std_ranges_iota_view_int__int___Sentinel {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_int__int___Sentinel {
    fn default() -> Self {
        unsafe { std_ranges_iota_view_int__int___Sentinel { _M_bound: 0_i32 } }
    }
}
pub unsafe fn operator_eq_14(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> bool {
    let x_ = x_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    let y_ = y_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    return ((*x_)._M_value) == ((*y_)._M_value);
}
pub unsafe fn operator_cmp_16(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    let y_ = y_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &((*x_)._M_value),
        &((*y_)._M_value),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_int__int___Iterator {
    pub __base: EmptyBase<std_ranges___detail___iota_view_iter_cat_int_>,
    _M_value: i32,
}
impl std_ranges_iota_view_int__int___Iterator {
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value_: i32) {
        (&raw mut (*this)._M_value).write(value_);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
        return (*this)._M_value;
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_iota_view_int__int___Iterator> {
        let this = this.as_ptr() as *mut std_ranges_iota_view_int__int___Iterator;
        (*this)._M_value.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_ranges_iota_view_int__int___Iterator {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = ();
    type Reference = i32;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_ranges_iota_view_int__int___Iterator {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_int__int___Iterator {
                __base: EmptyBase::new(<std_ranges___detail___iota_view_iter_cat_int_>::default()),
                _M_value: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_int__int_ {
    pub __base: EmptyBase<std_ranges_view_interface_std_ranges_iota_view_int__int__>,
    _M_value: i32,
    _M_bound: i32,
}
impl std_ranges_iota_view_int__int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut value_: i32, mut bound_: i32) {
        (&raw mut (*this)._M_value).write(value_);
        (&raw mut (*this)._M_bound).write(bound_);
        {
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
        }
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges_iota_view_int__int_;
        return {
            let mut __v: std_ranges_iota_view_int__int___Iterator = ZeroInitialization::zero_init();
            std_ranges_iota_view_int__int___Iterator::constructor_2(&raw mut __v, (*this)._M_value);
            __v
        };
    }
    pub unsafe fn end_9(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges_iota_view_int__int_;
        return {
            let mut __v: std_ranges_iota_view_int__int___Iterator = ZeroInitialization::zero_init();
            std_ranges_iota_view_int__int___Iterator::constructor_2(&raw mut __v, (*this)._M_bound);
            __v
        };
    }
}
impl Default for std_ranges_iota_view_int__int_ {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_int__int_ {
                __base: EmptyBase::new(
                    <std_ranges_view_interface_std_ranges_iota_view_int__int__>::default(),
                ),
                _M_value: 0_i32,
                _M_bound: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Single {
    __empty: EmptyObject,
}
impl std_ranges_views__Single {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i32>,
    ) -> std_ranges_single_view_int_ {
        let this = this.as_ptr() as *const std_ranges_views__Single;
        let e_ = e_.as_ptr() as *mut i32;
        return {
            let mut __v: std_ranges_single_view_int_ = ZeroInitialization::zero_init();
            std_ranges_single_view_int_::constructor_3(&raw mut __v, RvalueRef::bind(e_));
            __v
        };
    }
}
pub static mut single_17: std::cell::LazyCell<std_ranges_views__Single> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Single>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Iota {
    __empty: EmptyObject,
}
impl std_ranges_views__Iota {
    pub unsafe fn operator_call_2_int_int(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i32>,
        f_: RvalueRef<i32>,
    ) -> std_ranges_iota_view_int__int_ {
        let this = this.as_ptr() as *const std_ranges_views__Iota;
        let e_ = e_.as_ptr() as *mut i32;
        let f_ = f_.as_ptr() as *mut i32;
        return {
            let mut __v: std_ranges_iota_view_int__int_ = ZeroInitialization::zero_init();
            std_ranges_iota_view_int__int_::constructor_3(&raw mut __v, *e_, *f_);
            __v
        };
    }
}
pub static mut iota_18: std::cell::LazyCell<std_ranges_views__Iota> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Iota>::default() });
pub static mut elements_19: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_20: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
pub unsafe fn find_next_21(
    base: LvalueRef<std_ranges_iota_view_int__int_>,
    pattern: LvalueRef<std_ranges_single_view_int_>,
    mut it: std_ranges_iota_view_int__int___Iterator,
) -> i32 {
    let base = base.as_ptr() as *mut std_ranges_iota_view_int__int_;
    let pattern = pattern.as_ptr() as *mut std_ranges_single_view_int_;
    let mut __decomp_22 : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ = { temporary!(__tmp_2: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ = ZeroInitialization::zero_init());  { let __object = &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut search_15)) ; temporary!(__tmp_2, std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __tmp_2, it , std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_3)) ) , LvalueRef ::bind ( base ) , ) ) ); std_ranges___search_fn :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__class_std_ranges_single_view_int__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_2 ) , LvalueRef ::bind ( pattern ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) }   } ;
    let mut b: std_ranges_iota_view_int__int___Iterator = get_12(RvalueRef::bind(&mut __decomp_22));
    let mut e: std_ranges_iota_view_int__int___Iterator = get_13(RvalueRef::bind(&mut __decomp_22));
    return std_ranges_iota_view_int__int___Iterator::operator_deref(LvalueRef::bind(&raw const b));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut r: std_ranges_iota_view_int__int_ = {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_3 = 0);
            temporary!(__tmp_4 = 5);
            std_ranges_views__Iota::operator_call_2_int_int(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iota_18)),
                ),
                RvalueRef::bind(&mut __tmp_3),
                RvalueRef::bind(&mut __tmp_4),
            )
        }
    };
    let mut p: std_ranges_single_view_int_ = {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_5 = 3);
            std_ranges_views__Single::operator_call_1_int(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut single_17)),
                ),
                RvalueRef::bind(&mut __tmp_5),
            )
        }
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
        let _base: *mut std_ranges_iota_view_int__int_ = &mut r;
        let _it: std_ranges_iota_view_int__int___Iterator =
            std_ranges___access__Begin::operator_call_2_class_std_ranges_iota_view_int__int__ref(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_2)),
                ),
                LvalueRef::bind(&mut r),
            );
        find_next_21(LvalueRef::bind(_base), LvalueRef::bind(&mut p), _it)
    });
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_1);
    std::cell::LazyCell::force(&*&raw const begin_2);
    std::cell::LazyCell::force(&*&raw const end_3);
    std::cell::LazyCell::force(&*&raw const size_4);
    std::cell::LazyCell::force(&*&raw const empty_5);
    std::cell::LazyCell::force(&*&raw const advance_6);
    std::cell::LazyCell::force(&*&raw const prev_7);
    std::cell::LazyCell::force(&*&raw const _S_store_size_11);
    std::cell::LazyCell::force(&*&raw const search_15);
    std::cell::LazyCell::force(&*&raw const single_17);
    std::cell::LazyCell::force(&*&raw const iota_18);
    std::cell::LazyCell::force(&*&raw const elements_19);
    std::cell::LazyCell::force(&*&raw const elements_20);
}
