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
pub struct std_unreachable_sentinel_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    base_: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator,
}
impl std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this =  this.as_ptr() as *const std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ;
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> u64 {
        let this =  this.as_ptr() as *const std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ;
        let mut position: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator =
            (*this).base_;
        std_ranges_iota_view_unsigned_long__unsigned_long___Iterator::operator_dec_8(
            LvalueRef::bind(&raw mut position),
        );
        return std_ranges_iota_view_unsigned_long__unsigned_long___Iterator::operator_deref(
            LvalueRef::bind(&raw const position),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_>
    {
        let this =  this.as_ptr() as *mut std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ;
        std_ranges_iota_view_unsigned_long__unsigned_long___Iterator::operator_dec_8(
            LvalueRef::bind(&raw mut (*this).base_),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add(
        this: LvalueRef<Const<Self>>,
        mut n: i128,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this =  this.as_ptr() as *const std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ;
        return {
            let mut __v: std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  = ZeroInitialization::zero_init();
            std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::constructor_2(&raw mut __v,   { let _i_: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator  = ( * this ) . base_ ; operator_sub_0 ( _i_ , n , ) }   ) ;
            __v
        };
    }
}
impl IteratorTraits
    for std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_
{
    type DifferenceType = i128;
    type ValueType = u64;
    type Pointer = ();
    type Reference = u64;
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn operator_eq_1(
    a: LvalueRef<
        Const<std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ;
    let b =  b.as_ptr() as *const std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ;
    return {
        temporary!(__tmp_0: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_0 = std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::base ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_1 = std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::base ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_2(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
        }
    };
}
pub unsafe fn make_reverse_iterator_3(
    mut it: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator,
) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    return {
        let mut __v: std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  = ZeroInitialization::zero_init();
        std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::constructor_2(&raw mut __v, it ) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_index_4: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut disable_sized_range_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_6: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: EmptyObject,
}
impl std_ranges___access__Begin {
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long_>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_ranges_iota_view_unsigned_long__unsigned_long_;
        {
            {
                return std_ranges_iota_view_unsigned_long__unsigned_long_::begin(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long_>>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *const std_ranges_iota_view_unsigned_long__unsigned_long_;
        {
            {
                return std_ranges_iota_view_unsigned_long__unsigned_long_::begin(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr()
            as *mut std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        {
            {
                return std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::begin_6 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            Const<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
        >,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr()
            as *const std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        {
            {
                return std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::begin_7 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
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
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long_>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_ranges_iota_view_unsigned_long__unsigned_long_;
        {
            {
                return std_ranges_iota_view_unsigned_long__unsigned_long_::end_9(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long_>>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *const std_ranges_iota_view_unsigned_long__unsigned_long_;
        {
            {
                return std_ranges_iota_view_unsigned_long__unsigned_long_::end_9(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr()
            as *mut std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        {
            {
                return std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::end_8 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            Const<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
        >,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr()
            as *const std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        {
            {
                return std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::end_9 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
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
impl std_ranges___access__Size {
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long_>,
    ) -> u64 {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *mut std_ranges_iota_view_unsigned_long__unsigned_long_;
        {
            {
                return std_ranges_iota_view_unsigned_long__unsigned_long_::size(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long_>>,
    ) -> u64 {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *const std_ranges_iota_view_unsigned_long__unsigned_long_;
        {
            {
                return std_ranges_iota_view_unsigned_long__unsigned_long_::size(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
    ) -> u64 {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr()
            as *mut std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        {
            {
                return std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::size_10 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            Const<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
        >,
    ) -> u64 {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr()
            as *const std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        {
            {
                return std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::size_11 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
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
pub struct std_ranges___access__Empty {
    __empty: EmptyObject,
}
pub static mut begin_7: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_8: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_9: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_10: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_iota_view_unsigned_long__unsigned_long__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long____
{
    __empty: EmptyObject,
}
pub static mut enable_view_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: EmptyObject,
}
pub static mut advance_13: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___distance_fn {
    __empty: EmptyObject,
}
pub static mut distance_14: std::cell::LazyCell<std_ranges___distance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___distance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: EmptyObject,
}
pub static mut prev_15: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_storage_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_
{
    pub value: *mut std_ranges_iota_view_unsigned_long__unsigned_long___Iterator,
}
impl std___cpp2rust_optional_storage_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_optional_storage_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { fn default() -> Self { unsafe { std___cpp2rust_optional_storage_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_payload_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { pub _M_payload : std___cpp2rust_optional_storage_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ , pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_optional_payload_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { fn default() -> Self { unsafe { std___cpp2rust_optional_payload_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >::default() , _M_engaged : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { pub _M_payload : std___cpp2rust_optional_payload_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ , }
impl std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_reset(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ;
        {
            let __p = (*this)._M_payload._M_payload.value;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this)._M_payload._M_payload.value = std::ptr::null_mut();
        (*this)._M_payload._M_engaged = false;
    }
}
impl Destructible
    for std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ;
        {
            let __p = (*this)._M_payload._M_payload.value;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    fn default() -> Self {
        unsafe {
            std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >::default() , }
        }
    }
}
pub static mut __is_span_16: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___iota_view_iter_cat_unsigned_long_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_unsigned_long__unsigned_long___Sentinel {
    _M_bound: u64,
}
impl std_ranges_iota_view_unsigned_long__unsigned_long___Sentinel {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_unsigned_long__unsigned_long___Sentinel {
    fn default() -> Self {
        unsafe { std_ranges_iota_view_unsigned_long__unsigned_long___Sentinel { _M_bound: 0_u64 } }
    }
}
pub unsafe fn operator_eq_2(
    x_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator>>,
) -> bool {
    let x_ = x_.as_ptr() as *const std_ranges_iota_view_unsigned_long__unsigned_long___Iterator;
    let y_ = y_.as_ptr() as *const std_ranges_iota_view_unsigned_long__unsigned_long___Iterator;
    return ((*x_)._M_value) == ((*y_)._M_value);
}
pub unsafe fn operator_cmp_17(
    x_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.as_ptr() as *const std_ranges_iota_view_unsigned_long__unsigned_long___Iterator;
    let y_ = y_.as_ptr() as *const std_ranges_iota_view_unsigned_long__unsigned_long___Iterator;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &((*x_)._M_value),
        &((*y_)._M_value),
    ));
}
pub unsafe fn operator_sub_0(
    mut i_: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator,
    mut n_: i128,
) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
    std_ranges_iota_view_unsigned_long__unsigned_long___Iterator::operator_sub_assign(
        LvalueRef::bind(&raw mut i_),
        n_,
    );
    return i_;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
    pub __base: EmptyBase<std_ranges___detail___iota_view_iter_cat_unsigned_long_>,
    _M_value: u64,
}
impl std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value_: u64) {
        (&raw mut (*this)._M_value).write(value_);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> u64 {
        let this =
            this.as_ptr() as *const std_ranges_iota_view_unsigned_long__unsigned_long___Iterator;
        return (*this)._M_value;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator> {
        let this =
            this.as_ptr() as *mut std_ranges_iota_view_unsigned_long__unsigned_long___Iterator;
        (*this)._M_value.prefix_dec();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        mut n_: i128,
    ) -> LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator> {
        let this =
            this.as_ptr() as *mut std_ranges_iota_view_unsigned_long__unsigned_long___Iterator;
        {
            if (n_) >= (0_i128) {
                (*this)._M_value = ((*this)._M_value).wrapping_sub(n_ as u64);
            } else {
                (*this)._M_value = ((*this)._M_value).wrapping_add(-n_ as u64);
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
    type DifferenceType = i128;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
impl Default for std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
                __base: EmptyBase::new(
                    <std_ranges___detail___iota_view_iter_cat_unsigned_long_>::default(),
                ),
                _M_value: 0_u64,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_unsigned_long__unsigned_long_ {
    pub __base:
        EmptyBase<std_ranges_view_interface_std_ranges_iota_view_unsigned_long__unsigned_long__>,
    _M_value: u64,
    _M_bound: u64,
}
impl std_ranges_iota_view_unsigned_long__unsigned_long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut value_: u64, mut bound_: u64) {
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
    pub unsafe fn begin(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.as_ptr() as *const std_ranges_iota_view_unsigned_long__unsigned_long_;
        return {
            let mut __v: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator =
                ZeroInitialization::zero_init();
            std_ranges_iota_view_unsigned_long__unsigned_long___Iterator::constructor_2(
                &raw mut __v,
                (*this)._M_value,
            );
            __v
        };
    }
    pub unsafe fn end_9(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.as_ptr() as *const std_ranges_iota_view_unsigned_long__unsigned_long_;
        return {
            let mut __v: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator =
                ZeroInitialization::zero_init();
            std_ranges_iota_view_unsigned_long__unsigned_long___Iterator::constructor_2(
                &raw mut __v,
                (*this)._M_bound,
            );
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr() as *const std_ranges_iota_view_unsigned_long__unsigned_long_;
        {
            return ((*this)._M_bound).wrapping_sub((*this)._M_value);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std_ranges_iota_view_unsigned_long__unsigned_long_ {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_unsigned_long__unsigned_long_ { __base : EmptyBase::new ( <std_ranges_view_interface_std_ranges_iota_view_unsigned_long__unsigned_long__ >::default() ) , _M_value : 0_u64 , _M_bound : 0_u64 , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Iota {
    __empty: EmptyObject,
}
impl std_ranges_views__Iota {
    pub unsafe fn operator_call_2_unsigned_long_unsigned_long(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<u64>,
        f_: RvalueRef<u64>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long_ {
        let this = this.as_ptr() as *const std_ranges_views__Iota;
        let e_ = e_.as_ptr() as *mut u64;
        let f_ = f_.as_ptr() as *mut u64;
        return {
            let mut __v: std_ranges_iota_view_unsigned_long__unsigned_long_ =
                ZeroInitialization::zero_init();
            std_ranges_iota_view_unsigned_long__unsigned_long_::constructor_3(
                &raw mut __v,
                *e_,
                *f_,
            );
            __v
        };
    }
}
pub static mut iota_18: std::cell::LazyCell<std_ranges_views__Iota> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Iota>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long____0_
{
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_ptr() as *mut i32;
        (&raw mut (*this)._M_arg).write(*arg_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ > , pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub unsafe fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long___ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ >, ) -> std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___{
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_;
        let r_ = r_.as_ptr()
            as *mut std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        return {
            temporary!(__tmp_2: std_ranges_views__Take = ZeroInitialization::zero_init());
            std_ranges_views__Take :: operator_call_1_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long______int128 ( LvalueRef::bind(& ( * (temporary!(__tmp_2 = <std_ranges_views__Take >::default() ) ) ) ) , RvalueRef ::bind ( r_ ) ,   ( * this ) . _M_arg as i128   , )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__
{
    __empty: EmptyObject,
}
pub unsafe fn operator_bitor_20(
    r_: LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long_>,
    self__: LvalueRef<Const<std_ranges_views__Reverse>>,
) -> std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ {
    let r_ = r_.as_ptr() as *mut std_ranges_iota_view_unsigned_long__unsigned_long_;
    let self__ = self__.as_ptr() as *const std_ranges_views__Reverse;
    return std_ranges_views__Reverse :: operator_call_1_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
}
pub unsafe fn operator_bitor_21(
    r_: RvalueRef<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_>,
) -> std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___
{
    let r_ = r_.as_ptr()
        as *mut std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
    let self__ =
        self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_;
    return std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ :: operator_call_2_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long___ ( LvalueRef::bind(&raw const ( * self__ ) ) , RvalueRef ::bind ( r_ ) , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_;
        let args_ = args_.as_ptr() as *mut i32;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_
{
    pub __base: std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_,
}
impl std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ; (&raw mut (*this).__base).write(<std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >::default() ); } pub unsafe fn constructor_3(this: *mut Self, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >, ) { let other_ =  other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ; (&raw mut (*this).__base).write(<std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >::default() ); std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ; let other_ =  other_.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ; if   (  other_   ) != ( ( this ) .cast_const() )   { std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { unsafe fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ; let other_ =  other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  ; std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { fn default() -> Self { unsafe { std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { __base : <std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__ { pub __base : std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ , }
impl std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__ >>,
    ) {
        let _a0 =  _a0.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__  ;
        std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<
            std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__  ;
        std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::constructor_3(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default
    for std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__
{
    fn default() -> Self {
        unsafe {
            std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__ { __base : <std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long____ > , _M_base : std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ , _M_count : i128 , }
impl std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ , mut count_: i128 , ) { (&raw mut (*this)._M_base).write(base_ ); (&raw mut (*this)._M_count).write(count_ ); } pub unsafe fn begin_6 ( this: LvalueRef<Const<Self>> , ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { let this =  this.as_ptr() as *const std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___  ; { { return std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_7)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn end_8 ( this: LvalueRef<Const<Self>> , ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { let this =  this.as_ptr() as *const std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___  ; { { return { temporary!(__tmp_3: std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ = ZeroInitialization::zero_init());  { let __object = & ( * (temporary!(__tmp_3 = std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_7)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ) ) ) ; let _n: i128  =   std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___::size_10 ( LvalueRef::bind(this ) , ) as i128   ; std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ :: operator_add ( LvalueRef::bind(__object) , _n , ) }   } ;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn size_10 ( this: LvalueRef<Const<Self>> , ) -> u64 { let this =  this.as_ptr() as *const std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___  ; let mut n_ : u64 = std_ranges___access__Size :: operator_call_2_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_9)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ;
;
;
return { temporary!(__tmp_4: u64 = ZeroInitialization::zero_init());{ temporary!(__tmp_4 =   ( * this ) . _M_count as u64   );   * {let __a: *const _ =  & mut n_  ; let __b: *const _ =  & mut __tmp_4 ; if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }}    } } ;
} }
impl Default for std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ { fn default() -> Self { unsafe { std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ { __base : EmptyBase::new ( <std_ranges_view_interface_std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long____ >::default() ) , _M_base : <std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ >::default() , _M_count : 0_i128 , } } } }
pub static mut __is_empty_view_22: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_basic_string_view_23: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_iota_view_24: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_repeat_view_25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _S_arity_26: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_27: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Take {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Take {
    pub unsafe fn operator_call_1_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long______int128 ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ >, mut n_ : i128 , ) -> std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___{
        let this = this.as_ptr() as *const std_ranges_views__Take;
        let r_ = r_.as_ptr()
            as *mut std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        {
            {
                {
                    return {
                        let mut __v: std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___  = ZeroInitialization::zero_init();
                        std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___::constructor_2(&raw mut __v,   * r_   , n_ ) ;
                        __v
                    };
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut take_28: std::cell::LazyCell<std_ranges_views__Take> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Take>::default() });
static mut _S_needs_cached_begin_29: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (!(true)) && (!((true) && (true))) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ > , _M_base : std_ranges_iota_view_unsigned_long__unsigned_long_ , _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long____0_ , }
impl std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut r_: std_ranges_iota_view_unsigned_long__unsigned_long_,
    ) {
        (&raw mut (*this)._M_base).write(r_);
        (&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long____0_ >::default() );
    }
    pub unsafe fn begin_6(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.as_ptr()
            as *mut std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        return make_reverse_iterator_3 ( std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_8)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) , ) ;
    }
    pub unsafe fn begin_7(
        this: LvalueRef<Const<Self>>,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.as_ptr()
            as *const std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        return make_reverse_iterator_3 ( std_ranges___access__End :: operator_call_2_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_8)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) , ) ;
    }
    pub unsafe fn end_8(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.as_ptr()
            as *mut std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        return make_reverse_iterator_3 ( std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_7)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) , ) ;
    }
    pub unsafe fn end_9(
        this: LvalueRef<Const<Self>>,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.as_ptr()
            as *const std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        return make_reverse_iterator_3 ( std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_7)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) , ) ;
    }
    pub unsafe fn size_10(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr()
            as *mut std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        return std_ranges___access__Size :: operator_call_2_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_9)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ;
    }
    pub unsafe fn size_11(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr()
            as *const std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__;
        return std_ranges___access__Size :: operator_call_2_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_9)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ;
    }
}
impl Default for std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ {
    fn default() -> Self {
        unsafe {
            std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ { __base : EmptyBase::new ( <std_ranges_view_interface_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ >::default() ) , _M_base : <std_ranges_iota_view_unsigned_long__unsigned_long_ >::default() , _M_cached_begin : <std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long____0_ >::default() , }
        }
    }
}
pub static mut __is_reversible_subrange_30: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_reverse_view_31: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _S_has_simple_call_op_32: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Reverse {
    pub __base:
        EmptyBase<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Reverse {
    pub unsafe fn operator_call_1_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long_>,
    ) -> std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ {
        let this = this.as_ptr() as *const std_ranges_views__Reverse;
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_unsigned_long__unsigned_long_;
        {
            {
                return {
                    let mut __v: std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__  = ZeroInitialization::zero_init();
                    std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::constructor_2(&raw mut __v,   * r_   ) ;
                    __v
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut reverse_33: std::cell::LazyCell<std_ranges_views__Reverse> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Reverse>::default() });
pub static mut elements_34: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_35: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: std_ranges_iota_view_unsigned_long__unsigned_long_ = {
        temporary!(__tmp_5: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_6: u64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_5 = 0_usize as u64);
            temporary!(__tmp_6 = 5_usize as u64);
            std_ranges_views__Iota::operator_call_2_unsigned_long_unsigned_long(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iota_18)),
                ),
                RvalueRef::bind(&mut __tmp_5),
                RvalueRef::bind(&mut __tmp_6),
            )
        }
    };
    const _: () = assert!(true, "std::weakly_incrementable<I>");;
    const _: () = assert!(true, "std::input_iterator<I>");;
    const _: () = assert!(true, "std::sentinel_for<I, I>");;
    const _: () = assert!(true, "std::ranges::view<R>");;
    const _: () = assert!(true, "std::ranges::range<R>");;
    {
        temporary!(__tmp_7: std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ = { temporary!(__tmp_8: std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ = ZeroInitialization::zero_init());temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());temporary!(__tmp_9: std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ = ZeroInitialization::zero_init());temporary!(__tmp_7 =   { temporary!(__tmp_8 =   { let _r_: *mut std_ranges_iota_view_unsigned_long__unsigned_long_  = & mut v ; operator_bitor_20 ( LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut reverse_33)) ) , ) }   ); temporary!(__tmp_9 =   { temporary!(__tmp_10 = 2 ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut take_28)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ >()) ) , RvalueRef ::bind ( & mut __tmp_10 ) , ) }   ); operator_bitor_21 ( RvalueRef ::bind ( & mut __tmp_8 ) , RvalueRef ::bind ( & mut __tmp_9 ) , ) }   ) } ;
        let mut __begin1 : std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ = std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___::begin_6 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        let mut __end1 : std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ = std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___::end_8 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _a: *const std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_  = & __begin1 ;
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut i : usize =   std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) as usize   ;
                libc::printf(c"%zu ".as_ptr() as *const libc::c_char, i);
            }
            std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ :: operator_inc_8 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    libc::puts(c"".as_ptr());
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_4);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_5);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_6);
    std::cell::LazyCell::force(&*&raw const begin_7);
    std::cell::LazyCell::force(&*&raw const end_8);
    std::cell::LazyCell::force(&*&raw const size_9);
    std::cell::LazyCell::force(&*&raw const empty_10);
    std::cell::LazyCell::force(&*&raw const enable_view_11);
    std::cell::LazyCell::force(&*&raw const enable_view_12);
    std::cell::LazyCell::force(&*&raw const advance_13);
    std::cell::LazyCell::force(&*&raw const distance_14);
    std::cell::LazyCell::force(&*&raw const prev_15);
    std::cell::LazyCell::force(&*&raw const __is_span_16);
    std::cell::LazyCell::force(&*&raw const iota_18);
    std::cell::LazyCell::force(&*&raw const __is_empty_view_22);
    std::cell::LazyCell::force(&*&raw const __is_basic_string_view_23);
    std::cell::LazyCell::force(&*&raw const __is_iota_view_24);
    std::cell::LazyCell::force(&*&raw const __is_repeat_view_25);
    std::cell::LazyCell::force(&*&raw const _S_arity_26);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_27);
    std::cell::LazyCell::force(&*&raw const take_28);
    std::cell::LazyCell::force(&*&raw const _S_needs_cached_begin_29);
    std::cell::LazyCell::force(&*&raw const __is_reversible_subrange_30);
    std::cell::LazyCell::force(&*&raw const __is_reverse_view_31);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_call_op_32);
    std::cell::LazyCell::force(&*&raw const reverse_33);
    std::cell::LazyCell::force(&*&raw const elements_34);
    std::cell::LazyCell::force(&*&raw const elements_35);
}
