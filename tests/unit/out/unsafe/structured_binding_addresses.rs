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
pub struct std_ranges___imove__IterMove___result_wchar_t_ptrref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_wchar_t_ptrconst_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_wchar_t_ptrref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_wchar_t_ptrconst_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_char16_t_ptrref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_char16_t_ptrconst_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_char16_t_ptrref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_char16_t_ptrconst_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_char32_t_ptrref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_char32_t_ptrconst_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_char32_t_ptrref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_char32_t_ptrconst_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_char8_t_ptrref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_char8_t_ptrconst_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_char8_t_ptrref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_char8_t_ptrconst_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_char_ptrref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_char_ptrconst_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_char_ptrref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_char_ptrconst_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_std_ranges_iota_view_int__int___Iterator_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_std_ranges_iota_view_int__int___Iterator_ref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_int_ptrref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_int_ptrconst_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_std___detail___projected_std_ranges_iota_view_int__int___Iterator__std_identity____type_ref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_std___detail___projected_std_ranges_iota_view_int__int___Iterator__std_identity____type_ref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_std___detail___projected_int_ptr__std_identity____type_ref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_std___detail___projected_int_ptr__std_identity____type_ref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptrref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptrconst_ref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_int_ptrref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_int_ptrconst_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptrref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptrconst_ref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false__ref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false__ref_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_std__Bit_iterator_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_std__Bit_iterator_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_std__Bit_const_iterator_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_std__Bit_const_iterator_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove {
    __empty: EmptyObject,
}
impl std_ranges___imove__IterMove {
    unsafe fn _S_noexcept_1_const_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator_ref()
    -> bool {
        {
            return false;
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_const_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator_ref ( this: LvalueRef<Const<Self>> , e_: LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >>, ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.as_ptr() as *const std_ranges___imove__IterMove;
        let e_ =  e_.as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ;
        {
            {
                return std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator :: operator_deref ( LvalueRef::bind(&raw const ( * e_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut iter_move_0: std::cell::LazyCell<std_ranges___imove__IterMove> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___imove__IterMove>::default() });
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn __invoke_2(f: LvalueRef<std_identity>, args: RvalueRef<i32>) -> RvalueRef<i32> {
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
pub unsafe fn __invoke_3(f: LvalueRef<std_identity>, args: LvalueRef<i32>) -> LvalueRef<i32> {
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
pub unsafe fn __invoke_4(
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
pub static mut disable_sized_range_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_6: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut enable_borrowed_range_7: std::cell::LazyCell<bool> =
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
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref()
    -> bool {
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
    unsafe fn _S_noexcept_1_const_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref()
    -> bool {
        {
            {
                return false;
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
    pub unsafe fn operator_call_2_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >,
    ) -> *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__
    {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ;
        {
            {
                return std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::begin_5 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        >,
    ) -> std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
    {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__  ;
        {
            {
                return std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::begin ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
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
    pub unsafe fn operator_call_2_const_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_int_>>,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *const std_ranges_single_view_int_;
        {
            {
                return std_ranges_single_view_int_::begin_6(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >>,
    ) -> *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__
    {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *const std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ;
        {
            {
                return std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::begin_6 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >, ) -> std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_{
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____  ;
        {
            {
                return std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____::begin_5 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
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
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref()
    -> bool {
        {
            {
                return true;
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
    unsafe fn _S_noexcept_1_const_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref()
    -> bool {
        {
            {
                return false;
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
    pub unsafe fn operator_call_2_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >,
    ) -> *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__
    {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ;
        {
            {
                return std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::end_7 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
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
    pub unsafe fn operator_call_2_const_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_int_>>,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *const std_ranges_single_view_int_;
        {
            {
                return std_ranges_single_view_int_::end_8(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        >,
    ) -> std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
    {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__  ;
        {
            {
                return std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::end ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >>,
    ) -> *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__
    {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *const std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ;
        {
            {
                return std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::end_8 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >, ) -> std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_{
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____  ;
        {
            {
                return std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____::end_7 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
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
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_int_>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *mut std_ranges_single_view_int_;
        {
            {
                return std_ranges_single_view_int_::size();
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_int_>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *const std_ranges_single_view_int_;
        {
            {
                return std_ranges_single_view_int_::size();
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
impl std_ranges___access__Empty {
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_int_>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges___access__Empty;
        let t_ = t_.as_ptr() as *mut std_ranges_single_view_int_;
        {
            return std_ranges_view_interface_std_ranges_single_view_int__::empty_7(
                LvalueRef::bind(
                    &raw mut (*(&raw const (*t_).__base)
                        .cast_mut()
                        .cast::<std_ranges_view_interface_std_ranges_single_view_int__>()),
                ),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut begin_8: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_9: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_10: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_11: std::cell::LazyCell<std_ranges___access__Empty> =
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
impl std_ranges_view_interface_std_ranges_single_view_int__ {
    unsafe fn _M_derived_1(this: LvalueRef<Self>) -> LvalueRef<std_ranges_single_view_int_> {
        let this = this.as_ptr() as *mut std_ranges_view_interface_std_ranges_single_view_int__;
        const _: () = assert!(true, "derived_from<_Derived, view_interface<_Derived>>");;
        const _: () = assert!(true, "view<_Derived>");;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(this, std_ranges_single_view_int_, __base)
                as *mut std_ranges_single_view_int_)),
        );
    }
    pub unsafe fn empty_7(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std_ranges_view_interface_std_ranges_single_view_int__;
        return (std_ranges___access__Size::operator_call_2_class_std_ranges_single_view_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_10))),
            LvalueRef::bind(
                (std_ranges_view_interface_std_ranges_single_view_int__::_M_derived_1(
                    LvalueRef::bind(this),
                ))
                .as_ptr() as *mut std_ranges_single_view_int_,
            ),
        )) == (0_usize);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___
{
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
pub struct std_ranges_view_interface_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____
{
    __empty: EmptyObject,
}
impl std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____ { unsafe fn _M_derived_1 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ > { let this =  this.as_ptr() as *mut std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____  ; const _: () = assert!(true , "derived_from<_Derived, view_interface<_Derived>>"); ;
;
const _: () = assert!(true , "view<_Derived>"); ;
;
return LvalueRef ::bind ( & mut ( * (derived_ptr!(this , std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____, __base) as *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ ) ) ) ;
} pub unsafe fn empty_6 ( this: LvalueRef<Self> , ) -> bool { let this =  this.as_ptr() as *mut std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____  ; return std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____::_S_empty_4_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_______ ( LvalueRef ::bind (  (std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____::_M_derived_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____   ) , ) ;
} pub unsafe fn front_16 ( this: LvalueRef<Self> , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { let this =  this.as_ptr() as *mut std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____  ; let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return { temporary!(__tmp_0: std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ = ZeroInitialization::zero_init());std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = std_ranges___access__Begin :: operator_call_2_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_8)) ) , LvalueRef ::bind (  (std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____::_M_derived_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____   ) , ) ) ) ) ) , ) } ;
} unsafe fn _S_empty_4_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_______ ( t_: LvalueRef<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >, ) -> bool { let t_ =  t_.as_ptr() as *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____  ; return { temporary!(__tmp_1: std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ = ZeroInitialization::zero_init());temporary!(__tmp_2: std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ = ZeroInitialization::zero_init());  { temporary!(__tmp_1 = std_ranges___access__Begin :: operator_call_2_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_8)) ) , LvalueRef ::bind ( t_ ) , ) ); temporary!(__tmp_2 = std_ranges___access__End :: operator_call_2_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_9)) ) , LvalueRef ::bind ( t_ ) , ) ); operator_eq_12 ( LvalueRef ::bind ( & mut __tmp_1 ) , LvalueRef ::bind ( & mut __tmp_2 ) , ) }   } ;
} }
pub static mut enable_view_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_14: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_15: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_16: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: EmptyObject,
}
pub static mut advance_17: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: EmptyObject,
}
pub static mut prev_18: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
pub unsafe fn __cpp2rust_construct_19(
    object: LvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >,
    args: RvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >,
) {
    let object =  object.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ;
    let args =  args.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ;
    construct_at_20(object, RvalueRef::bind(args));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_nullopt_t {
    __empty: EmptyObject,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {}
}
static mut trivial__22: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ { pub __base : std_cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator__true_ , }
impl std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ { pub unsafe fn constructor_1(this: *mut Self, ) { std_cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator__true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_  ; if ( * this ) . __base . has_value_ { ( * this ) . __base . has_value_ = false ;
;
} } pub unsafe fn operator_deref_24 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >> { let this =  this.as_ptr() as *const std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_  ; return LvalueRef ::bind ( & ( * this ) . __base . anon_21 . value_ ) ;
} pub unsafe fn has_value ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_  ; return ( * this ) . __base . has_value_ ;
} pub unsafe fn operator_assign_15_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator_0 ( this: LvalueRef<Self> , value: RvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >, ) -> LvalueRef<std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ > { let this =  this.as_ptr() as *mut std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_  ; let value =  value.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ; if ( * this ) . __base . has_value_ { MoveAssignable::move_assign((& mut ( * this ) . __base . anon_21 . value_ ).bind_lvalue(), (value ).bind_rvalue()).as_ptr() ;
} else { std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::construct_36_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} unsafe fn construct_36_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator ( this: LvalueRef<Self> , args: RvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >, ) { let this =  this.as_ptr() as *mut std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_  ; let args =  args.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ; __cpp2rust_construct_19 ( LvalueRef ::bind ( & mut ( * this ) . __base . anon_21 . value_ ) , RvalueRef ::bind ( args ) , ) ;
( * this ) . __base . has_value_ = true ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_true_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_true_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_false_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_false_ {}
pub static mut cpp2rust_is_trivial_optional_23: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union anon_21 { pub none_ : libc::c_char , pub value_ : std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator , }
impl Default for anon_21 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator__true_
{
    pub anon_21: anon_21,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator__true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).anon_21).write(anon_21 { none_ : (0 as libc::c_char) } ); (&raw mut (*this).has_value_).write(false ); } }
pub unsafe fn operator_eq_29(
    a: LvalueRef<Const<std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ >>,
    b: LvalueRef<Const<std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_  ;
    let b =  b.as_ptr() as *const std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_  ;
    return (   (   std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) as i32   ) == (   std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::has_value ( LvalueRef::bind(&raw const ( * b ) ) , ) as i32   )   ) && (   ( ! ( std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ) || (   { let _x_: *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  = & ( * ((std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ :: operator_deref_24 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator ) ) ; let _y_: *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  = & ( * ((std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ :: operator_deref_24 ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator ) ) ; operator_eq_30 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( _y_ ) , ) }   )   ) ;
}
pub unsafe fn operator_ne_31(
    a: LvalueRef<Const<std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ >>,
    b: LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >>,
) -> bool {
    let a =  a.as_ptr() as *const std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_  ;
    let b =  b.as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ;
    return ( ! ( std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ) || ( ! (   { let _x_: *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  = & ( * ((std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ :: operator_deref_24 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator ) ) ; operator_eq_30 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( b ) , ) }   ) ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_storage_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { pub value : *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ , }
impl std___cpp2rust_optional_storage_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { fn default() -> Self { unsafe { std___cpp2rust_optional_storage_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { pub value : *mut *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ , }
impl std___cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { fn default() -> Self { unsafe { std___cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { pub _M_payload : std___cpp2rust_optional_storage_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ , pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_construct_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator_ ( this: LvalueRef<Self> , args: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; let args =  args.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ; ( * this ) . _M_payload . value =  Box::leak(Box::new(  * args   )) as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_   ;
( * this ) . _M_engaged = true ;
} }
impl Default for std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { fn default() -> Self { unsafe { std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() , _M_engaged : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_payload_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { pub _M_payload : std___cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ , pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_payload_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { fn default() -> Self { unsafe { std___cpp2rust_optional_payload_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ >::default() , _M_engaged : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { pub _M_payload : std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ , }
impl std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_is_engaged ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; return ( * this ) . _M_payload . _M_engaged ;
} pub unsafe fn _M_get ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > { let this =  this.as_ptr() as *const std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; return LvalueRef ::bind ( & mut ( * ( * this ) . _M_payload . _M_payload . value ) ) ;
} pub unsafe fn _M_reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . _M_payload . _M_payload . value = std::ptr::null_mut() ;
( * this ) . _M_payload . _M_engaged = false ;
} }
impl Destructible for std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { fn default() -> Self { unsafe { std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { pub _M_payload : std___cpp2rust_optional_payload_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ , }
impl std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Destructible for std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_  ; { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { fn default() -> Self { unsafe { std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ >::default() , } } } }
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_2_1(this: *mut Self, mut i_: std_ranges_iota_view_int__int___Iterator , mut s_: std_ranges_iota_view_int__int___Iterator , ) { (&raw mut (*this)._M_begin).write(i_ ); (&raw mut (*this)._M_end).write(s_ ); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} }
static mut _S_store_size_32: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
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
pub unsafe fn get_33(
    r_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
) -> std_ranges_iota_view_int__int___Iterator {
    let r_ =  r_.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
    {
        return std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * r_ ) ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn get_34(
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
            operator_eq_35(LvalueRef::bind(_x_), LvalueRef::bind(&last1_))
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
                    operator_eq_35(LvalueRef::bind(_x_), LvalueRef::bind(&last1_))
                } {
                    return {
                        let mut __v: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, first1_ , first1_ ) ;
                        __v
                    };
                }
                if {
                    temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
                    __invoke_4(
                        LvalueRef::bind(&mut pred_),
                        RvalueRef::bind(
                            ({
                                temporary!(
                                    __tmp_3 =
                                        std_ranges_iota_view_int__int___Iterator::operator_deref(
                                            LvalueRef::bind(&raw const first1_),
                                        )
                                );
                                __invoke_2(
                                    LvalueRef::bind(&mut proj1_),
                                    RvalueRef::bind(&mut __tmp_3),
                                )
                            })
                            .as_ptr() as *mut i32,
                        ),
                        LvalueRef::bind(
                            (__invoke_3(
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
                    operator_eq_35(LvalueRef::bind(_x_), LvalueRef::bind(&last1_))
                } {
                    return {
                        let mut __v: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, cur1_ , cur1_ ) ;
                        __v
                    };
                }
                if {
                    temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
                    !(__invoke_4(
                        LvalueRef::bind(&mut pred_),
                        RvalueRef::bind(
                            ({
                                temporary!(
                                    __tmp_4 =
                                        std_ranges_iota_view_int__int___Iterator::operator_deref(
                                            LvalueRef::bind(&raw const cur1_),
                                        )
                                );
                                __invoke_2(
                                    LvalueRef::bind(&mut proj1_),
                                    RvalueRef::bind(&mut __tmp_4),
                                )
                            })
                            .as_ptr() as *mut i32,
                        ),
                        LvalueRef::bind(
                            (__invoke_3(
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
            let _first1_: std_ranges_iota_view_int__int___Iterator  = std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_8)) ) , LvalueRef ::bind ( r1_ ) , ) ;
            let _last1_: std_ranges_iota_view_int__int___Iterator  = std_ranges___access__End :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_9)) ) , LvalueRef ::bind ( r1_ ) , ) ;
            let _first2_: *mut i32 =
                std_ranges___access__Begin::operator_call_2_class_std_ranges_single_view_int__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_8)),
                    ),
                    LvalueRef::bind(r2_),
                );
            let _last2_: *mut i32 =
                std_ranges___access__End::operator_call_2_class_std_ranges_single_view_int__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_9)),
                    ),
                    LvalueRef::bind(r2_),
                );
            let _proj1_: std_identity = proj1_;
            let _proj2_: std_identity = proj2_;
            std_ranges___search_fn :: operator_call_1_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator_int_ptr_int_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , _first1_ , _last1_ , _first2_ , _last2_ , pred_ , _proj1_ , _proj2_ , )
        };
    }
}
pub static mut search_36: std::cell::LazyCell<std_ranges___search_fn> =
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
    pub unsafe fn operator_arrow_17(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges___detail___box_int_;
        return &(*this)._M_value;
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___
{
    _M_value: std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
}
impl std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, t_: LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ >>, ) { let t_ =  t_.as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__  ; std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::constructor_5(&raw mut (*this)._M_value, LvalueRef::bind(t_ )) ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::constructor_5(&raw mut (*this)._M_value, LvalueRef::bind(& ( * _a0 ) . _M_value )) ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::constructor_6(&raw mut (*this)._M_value, RvalueRef::bind(& mut ( * _a0 ) . _M_value )) ;
} pub unsafe fn operator_arrow_16 ( this: LvalueRef<Self> , ) -> *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ { let this =  this.as_ptr() as *mut std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; return  & mut ( * this ) . _M_value   ;
} pub unsafe fn operator_arrow_17 ( this: LvalueRef<Const<Self>> , ) -> *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ { let this =  this.as_ptr() as *const std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; return  & ( * this ) . _M_value   ;
} }
impl Default for std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { fn default() -> Self { unsafe { std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { _M_value : <std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ >::default() , } } } }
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
    pub unsafe fn begin_6(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges_single_view_int_;
        return std_ranges_single_view_int_::data_11(LvalueRef::bind(this));
    }
    pub unsafe fn end_7(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_ranges_single_view_int_;
        return std_ranges_single_view_int_::data_10(LvalueRef::bind(this)).offset((1) as isize);
    }
    pub unsafe fn end_8(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges_single_view_int_;
        return std_ranges_single_view_int_::data_11(LvalueRef::bind(this)).offset((1) as isize);
    }
    pub unsafe fn size() -> usize {
        return 1_usize;
    }
    pub unsafe fn data_10(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_ranges_single_view_int_;
        return std_ranges___detail___box_int_::operator_arrow_16(LvalueRef::bind(
            &raw mut (*this)._M_value,
        ));
    }
    pub unsafe fn data_11(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges_single_view_int_;
        return std_ranges___detail___box_int_::operator_arrow_17(LvalueRef::bind(
            &raw const (*this)._M_value,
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ > , _M_value : std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ , }
impl std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, t_: LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ >>, ) { let t_ =  t_.as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__  ; std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_2(&raw mut (*this)._M_value, LvalueRef::bind(t_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ { let this =  this.as_ptr() as *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; return std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::data_10 ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn begin_6 ( this: LvalueRef<Const<Self>> , ) -> *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ { let this =  this.as_ptr() as *const std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; return std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::data_11 ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn end_7 ( this: LvalueRef<Self> , ) -> *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ { let this =  this.as_ptr() as *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; return std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::data_10 ( LvalueRef::bind(this ) , ) . offset ( ( 1 ) as isize ) ;
} pub unsafe fn end_8 ( this: LvalueRef<Const<Self>> , ) -> *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ { let this =  this.as_ptr() as *const std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; return std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::data_11 ( LvalueRef::bind(this ) , ) . offset ( ( 1 ) as isize ) ;
} pub unsafe fn data_10 ( this: LvalueRef<Self> , ) -> *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ { let this =  this.as_ptr() as *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; return std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::operator_arrow_16 ( LvalueRef::bind(&raw mut ( * this ) . _M_value ) , ) ;
} pub unsafe fn data_11 ( this: LvalueRef<Const<Self>> , ) -> *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ { let this =  this.as_ptr() as *const std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; return std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::operator_arrow_17 ( LvalueRef::bind(&raw const ( * this ) . _M_value ) , ) ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: LvalueRef<Const<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_5(&raw mut (*this)._M_value, LvalueRef::bind(& ( * _a0 ) . _M_value )) ;
} pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_6(&raw mut (*this)._M_value, RvalueRef::bind(& mut ( * _a0 ) . _M_value )) ;
} }
impl Default for std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { fn default() -> Self { unsafe { std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { __base : EmptyBase::new ( <std_ranges_view_interface_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >::default() ) , _M_value : <std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >::default() , } } } }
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
pub unsafe fn operator_eq_35(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> bool {
    let x_ = x_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    let y_ = y_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    return ((*x_)._M_value) == ((*y_)._M_value);
}
pub unsafe fn operator_cmp_37(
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
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *mut std_ranges_iota_view_int__int___Iterator;
        let mut tmp_: std_ranges_iota_view_int__int___Iterator = *this;
        std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(&raw mut (*this)));
        return tmp_;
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
    pub unsafe fn operator_call_1_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___,
        e_: LvalueRef<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        >,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__Single;
        let e_ =  e_.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__  ;
        std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_2(__return, LvalueRef::bind(e_ )) ;
        return;
    }
}
pub static mut single_38: std::cell::LazyCell<std_ranges_views__Single> =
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
pub static mut iota_39: std::cell::LazyCell<std_ranges_views__Iota> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Iota>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr___0_
{
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ {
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
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Split__int__ > , pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ {
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_int__int_(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_;
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        {
            temporary!(__tmp_5: std_ranges_views__Split = ZeroInitialization::zero_init());
            std_ranges_views__Split :: operator_call_1_class_std_ranges_iota_view_int__int__const_int_ref ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = <std_ranges_views__Split >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , )
        };
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Join_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Split__int__
{
    __empty: EmptyObject,
}
pub unsafe fn operator_bitor_41(
    __return: *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
    r_: RvalueRef<std_ranges_iota_view_int__int_>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_>,
) {
    let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
    let self__ =
        self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_;
    std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ :: operator_call_2_class_std_ranges_iota_view_int__int_ ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , RvalueRef ::bind ( r_ ) , ) ;
    return;
}
pub unsafe fn operator_bitor_42(
    __return: *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____,
    r_: LvalueRef<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >,
    self__: LvalueRef<Const<std_ranges_views__Join>>,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ;
    let self__ = self__.as_ptr() as *const std_ranges_views__Join;
    std_ranges_views__Join :: operator_call_1_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , LvalueRef ::bind ( r_ ) , ) ;
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__LazySplit_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ {
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_;
        let args_ = args_.as_ptr() as *mut i32;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ {}
pub static mut _S_has_simple_call_op_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__All {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_>,
    __empty: EmptyObject,
}
impl std_ranges_views__All {
    pub unsafe fn _S_noexcept_1_class_std_ranges_iota_view_int__int_() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_int__int_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int_ {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        {
            return *r_;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___,
        r_: LvalueRef<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ =  r_.as_ptr() as *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ;
        {
            std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_6(__return, LvalueRef::bind(r_ )) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut all_44: std::cell::LazyCell<std_ranges_views__All> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__All>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { pub __base : std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; (&raw mut (*this).__base).write(<std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() ); } pub unsafe fn constructor_3(this: *mut Self, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >, ) { let other_ =  other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; (&raw mut (*this).__base).write(<std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() ); std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
} pub unsafe fn operator_assign_6 ( this: LvalueRef<Self> , mut val_ : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ , ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_construct_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator_ ( LvalueRef::bind(&raw mut ( * this ) . __base . _M_payload ) , RvalueRef ::bind ( & mut val_ ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; return std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_is_engaged ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ;
} pub unsafe fn operator_deref_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; return LvalueRef ::bind (  (std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_get ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ).as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_   ) ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { unsafe fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; let other_ =  other_.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; if   (  other_   ) != ( ( this ) .cast_const() )   { std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { unsafe fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; let other_ =  other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__  ; std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { fn default() -> Self { unsafe { std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { __base : <std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { pub __base : std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { fn default() -> Self { unsafe { std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { __base : <std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ref_
{
    __empty: EmptyObject,
}
static mut _S_ref_is_glvalue_45: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
static mut _S_ref_is_glvalue_47: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_______iter_cat_false_
{
    __empty: EmptyObject,
}
impl std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_______iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
;
;
;
;
{ { return InputIteratorTag ;
} } panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_______iter_cat_true_
{
    __empty: EmptyObject,
}
static mut _S_ref_is_glvalue_49: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub unsafe fn operator_eq_12(
    x_: LvalueRef<Const<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_  ;
    return (((*x_)._M_outer) == ((*y_)._M_outer))
        && ({
            let _a: *const std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_  = & ( * x_ ) . _M_inner ;
            let _b: *const std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_  = & ( * y_ ) . _M_inner ;
            operator_eq_29(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
}pub unsafe fn iter_move_50 ( i_: LvalueRef<Const<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ >>, ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
    let i_ =  i_.as_ptr() as *const std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_  ;
    return std_ranges___imove__IterMove :: operator_call_2_const_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator_ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iter_move_0)) ) , LvalueRef ::bind ( & ( * ((std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ :: operator_deref_24 ( LvalueRef::bind(&raw const ( * i_ ) . _M_inner ) , ) ).as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator ) ) ) , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ { pub __base : EmptyBase< std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_______iter_cat_false_ > , _M_outer : *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ , _M_inner : std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ , _M_parent : *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ , }
impl std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ { unsafe fn _M_satisfy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_  ; let mut update_inner_ : FnPtr<fn(LvalueRef<Const<*mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ >>,) -> LvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ >> = lambda! ( { let this_ : *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ = this ;
} , | x_: LvalueRef<Const<*mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ >>, | -> LvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > { let x_ =  x_.as_ptr() as *const *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__  ; { return LvalueRef ::bind ( & mut ( * ( * x_ ) ) ) ;
} panic!("ub: non-void function does not return a value") } ) ;
;
;
let outer_ : *mut *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ =  (std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_::_M_get_outer_3 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__   ;
;
;
'loop_: while   (   * outer_   ) != ( std_ranges___access__End :: operator_call_2_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_9)) ) , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) )   { 'for_body: { let inner_ : *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ = & mut ( * ((update_inner_ .call ( LvalueRef ::bind ( outer_ ) , ) ).as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ ) ) ;
;
;
{ temporary!(__tmp_6: std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator = ZeroInitialization::zero_init());  { temporary!(__tmp_6 = std_ranges___access__Begin :: operator_call_2_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_8)) ) , LvalueRef ::bind ( inner_ ) , ) ); std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ :: operator_assign_15_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator_0 ( LvalueRef::bind(&raw mut ( * this ) . _M_inner ) , RvalueRef ::bind ( & mut __tmp_6 ) , ) }   } ;
if { temporary!(__tmp_7: std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator = ZeroInitialization::zero_init());  { let _a: *const std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_  = & ( * this ) . _M_inner ; temporary!(__tmp_7 = std_ranges___access__End :: operator_call_2_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_9)) ) , LvalueRef ::bind ( inner_ ) , ) ); operator_ne_31 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_7 ) , ) }   } { ;
return ;
;
} } ( * outer_ ) .prefix_inc() ;
} { std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::reset ( LvalueRef::bind(&raw mut ( * this ) . _M_inner ) , ) ;
} } unsafe fn _S_iter_concept ( ) -> ForwardIteratorTag { { { return ForwardIteratorTag ;
} } panic!("ub: non-void function does not return a value") } unsafe fn _M_get_outer_3 ( this: LvalueRef<Self> , ) -> LvalueRef<*mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > { let this =  this.as_ptr() as *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_  ; { return LvalueRef ::bind ( & mut ( * this ) . _M_outer ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn constructor_1(this: *mut Self, mut parent_: *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ , mut outer_: *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ , ) { (&raw mut (*this)._M_outer).write(outer_ ); std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::constructor_1(&raw mut (*this)._M_inner) ;
(&raw mut (*this)._M_parent).write(parent_ ); std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_::_M_satisfy ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_3(this: *mut Self, ) { (&raw mut (*this)._M_outer).write(std::ptr::null_mut() ); std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::constructor_1(&raw mut (*this)._M_inner) ;
(&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { let this =  this.as_ptr() as *const std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_  ; return std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ :: operator_deref_24 ( LvalueRef::bind(&raw const ( * this ) . _M_inner ) , ) ).as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator ) ) ) , ) ;
} }
impl IteratorTraits for std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ { type DifferenceType = i64 ; type ValueType = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ; type Pointer = () ; type Reference = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____ > , _M_base : std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ , _M_outer : std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr___0_ , _M_inner : std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ref_ , }
impl std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, base_: ParameterObject<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >, ) { let base_ =  base_.as_ptr() as *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ; std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_7(&raw mut (*this)._M_base, RvalueRef::bind(base_ )) ;
(&raw mut (*this)._M_outer).write(<std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr___0_ >::default() ); (&raw mut (*this)._M_inner).write(<std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ref_ >::default() ); } pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____  ; { let use_const_ : bool =   ( false ) && ( true )   ;
;
;
return { let mut __v: std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_::constructor_1(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_8)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn end_7 ( this: LvalueRef<Self> , ) -> std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____  ; { return { let mut __v: std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_::constructor_1(&raw mut __v, this , std_ranges___access__End :: operator_call_2_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_9)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____  ; std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_6(&raw mut (*this)._M_base, LvalueRef::bind(& ( * _a0 ) . _M_base )) ;
(&raw mut (*this)._M_outer).write(( * _a0 ) . _M_outer ); (&raw mut (*this)._M_inner).write(( * _a0 ) . _M_inner ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____  ; std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_7(&raw mut (*this)._M_base, RvalueRef::bind(& mut ( * _a0 ) . _M_base )) ;
(&raw mut (*this)._M_outer).write(( * _a0 ) . _M_outer ); (&raw mut (*this)._M_inner).write(( * _a0 ) . _M_inner ); } }
impl Default for std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ { fn default() -> Self { unsafe { std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ { __base : EmptyBase::new ( <std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____ >::default() ) , _M_base : <std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >::default() , _M_outer : <std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr___0_ >::default() , _M_inner : <std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ref_ >::default() , } } } }
pub static mut _S_has_simple_call_op_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Join {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Join_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Join {
    pub unsafe fn operator_call_1_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____,
        r_: LvalueRef<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__Join;
        let r_ =  r_.as_ptr() as *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  ;
        {
            temporary!(__tmp_8: std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ = ZeroInitialization::zero_init());
            std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____::constructor_2(__return, ParameterObject::bind(temporary!(__tmp_8, std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_6(&raw mut __tmp_8, LvalueRef::bind(r_ )) )) )
        };
        return;
    }
}
pub static mut join_52: std::cell::LazyCell<std_ranges_views__Join> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Join>::default() });
pub static mut _S_arity_53: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_54: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) || ((false) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__LazySplit {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__LazySplit_>,
    __empty: EmptyObject,
}
impl std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
        mut e_: i32,
    ) {
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        (&raw mut (*this)._M_base).write(
            std_ranges_views__All::operator_call_2_class_std_ranges_iota_view_int__int_(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut all_44)),
                ),
                RvalueRef::bind(r_),
            ),
        );
        (&raw mut (*this)._M_pattern).write(std_ranges_views__Single::operator_call_1_int(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut single_38))),
            RvalueRef::bind(&mut e_),
        ));
        (&raw mut (*this)._M_cached_begin).write(<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() );
    }
}
pub unsafe fn operator_eq_30(
    x_: LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >>,
    y_: LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ;
    let y_ =  y_.as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ;
    return ({
        let _x_: *const std_ranges_iota_view_int__int___Iterator = &(*x_)._M_cur;
        let _y_: *const std_ranges_iota_view_int__int___Iterator = &(*y_)._M_cur;
        operator_eq_35(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    }) && (((*x_)._M_trailing_empty as i32) == ((*y_)._M_trailing_empty as i32));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator { _M_parent : *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ , _M_cur : std_ranges_iota_view_int__int___Iterator , _M_next : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ , _M_trailing_empty : bool , }
impl std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_parent).write(std::ptr::null_mut());
        (&raw mut (*this)._M_cur).write(<std_ranges_iota_view_int__int___Iterator>::default());
        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_1(&raw mut (*this)._M_next) ;
        (&raw mut (*this)._M_trailing_empty).write(false);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut parent_: *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        mut current_: std_ranges_iota_view_int__int___Iterator,
        mut next_: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_,
    ) {
        (&raw mut (*this)._M_parent).write(parent_);
        (&raw mut (*this)._M_cur).write(current_);
        (&raw mut (*this)._M_next).write(next_);
        (&raw mut (*this)._M_trailing_empty).write(false);
    }    pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this =  this.as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ;
        return {
            let mut __v: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
            std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ( * this ) . _M_cur , std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * this ) . _M_next ) , ) ) ;
            __v
        };
    }    pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >{
        let this =  this.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ;
        MoveAssignable::move_assign((& mut ( * this ) . _M_cur ).bind_lvalue(), (& mut (std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * this ) . _M_next ) , ) )).bind_rvalue()).as_ptr() ;
        if {
            temporary!(__tmp_9: std_ranges_iota_view_int__int___Iterator = ZeroInitialization::zero_init());
            !({
                let _x_: *const std_ranges_iota_view_int__int___Iterator = &(*this)._M_cur;
                temporary!(__tmp_9 = std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_9)) ) , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) );
                operator_eq_35(LvalueRef::bind(_x_), LvalueRef::bind(&mut __tmp_9))
            })
        } {
            MoveAssignable::move_assign((& mut ( * this ) . _M_cur ).bind_lvalue(), (& mut (std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * this ) . _M_next ) , ) )).bind_rvalue()).as_ptr() ;
            if {
                temporary!(__tmp_10: std_ranges_iota_view_int__int___Iterator = ZeroInitialization::zero_init());
                {
                    let _x_: *const std_ranges_iota_view_int__int___Iterator = &(*this)._M_cur;
                    temporary!(__tmp_10 = std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_9)) ) , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) );
                    operator_eq_35(LvalueRef::bind(_x_), LvalueRef::bind(&mut __tmp_10))
                }
            } {
                (*this)._M_trailing_empty = true;
                (*this)._M_next = {
                    let mut __v: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                    std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ( * this ) . _M_cur , ( * this ) . _M_cur ) ;
                    __v
                };
            } else {
                (*this)._M_next = {
                    let _it_: std_ranges_iota_view_int__int___Iterator = (*this)._M_cur;
                    std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::_M_find_next ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) ) , _it_ , )
                };
            }
        } else {
            (*this)._M_trailing_empty = false;
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
    {
        let this =  this.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ;
        let mut tmp_ : std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator =   * this   ;
        std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator :: operator_inc_5 ( LvalueRef::bind(&raw mut ( * this ) ) , ) ;
        return tmp_;
    }
}
impl IteratorTraits
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    type DifferenceType = i64;
    type ValueType = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ;
    type Pointer = ();
    type Reference = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ;
    type IteratorCategory = InputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Sentinel
{
    _M_end: std_ranges_iota_view_int__int___Iterator,
}
impl std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Sentinel {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Sentinel
{
    fn default() -> Self {
        unsafe {
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Sentinel { _M_end : <std_ranges_iota_view_int__int___Iterator >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ > , _M_base : std_ranges_iota_view_int__int_ , _M_pattern : std_ranges_single_view_int_ , _M_cached_begin : std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ , }
impl std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn begin(
        this: LvalueRef<Self>,
    ) -> std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
    {
        let this =  this.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__  ;
        if ! ( std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::to_bool ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , ) ) {   { let _val_: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  =   { let __object = this ; let _it_: std_ranges_iota_view_int__int___Iterator  = std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_8)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ; std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::_M_find_next ( LvalueRef::bind(__object) , _it_ , ) }   ; std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ :: operator_assign_6 ( LvalueRef::bind(&raw mut ( * this ) . _M_cached_begin ) , _val_ , ) }   ;
}
        return {
            let mut __v: std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  = ZeroInitialization::zero_init();
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator::constructor_2(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_8)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ,   * ((std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ :: operator_deref_8 ( LvalueRef::bind(&raw mut ( * this ) . _M_cached_begin ) , ) ).as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ )   ) ;
            __v
        };
    }
    pub unsafe fn end(
        this: LvalueRef<Self>,
    ) -> std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
    {
        let this =  this.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__  ;
        {
            return {
                let mut __v: std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  = ZeroInitialization::zero_init();
                std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator::constructor_2(&raw mut __v, this , std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_9)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) , { let mut __v: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init(); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_1(&raw mut __v) ;
__v } ) ;
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn _M_find_next ( this: LvalueRef<Self> , mut it_ : std_ranges_iota_view_int__int___Iterator , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this =  this.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__  ;
        let mut __decomp_56 : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ = { temporary!(__tmp_11: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ = ZeroInitialization::zero_init());  { let __object = &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut search_36)) ; temporary!(__tmp_11, std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __tmp_11, it_ , std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_9)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ); let _r2_: *mut std_ranges_single_view_int_  = & mut ( * this ) . _M_pattern ; std_ranges___search_fn :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__class_std_ranges_single_view_int__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_11 ) , LvalueRef ::bind ( _r2_ ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) }   } ;
        let mut __b: std_ranges_iota_view_int__int___Iterator =
            get_33(RvalueRef::bind(&mut __decomp_56));
        let mut __e: std_ranges_iota_view_int__int___Iterator =
            get_34(RvalueRef::bind(&mut __decomp_56));
        if {
            temporary!(__tmp_12: std_ranges_iota_view_int__int___Iterator = ZeroInitialization::zero_init());
            ( ! (   { let _x_: *const std_ranges_iota_view_int__int___Iterator  = & __b ; temporary!(__tmp_12 = std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_9)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); operator_eq_35 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( & mut __tmp_12 ) , ) }   ) ) && ( std_ranges___access__Empty :: operator_call_2_class_std_ranges_single_view_int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut empty_11)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_pattern ) , ) )
        } {
            std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(&raw mut __b));
            std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(&raw mut __e));
        }
        return {
            let mut __v: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
            std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, __b , __e ) ;
            __v
        };
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
            >,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__  ;
        (&raw mut (*this)._M_base).write((*_a0)._M_base);
        (&raw mut (*this)._M_pattern).write((*_a0)._M_pattern);
        std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::constructor_2(&raw mut (*this)._M_cached_begin, LvalueRef::bind(& ( * _a0 ) . _M_cached_begin )) ;
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__  ;
        (&raw mut (*this)._M_base).write((*_a0)._M_base);
        (&raw mut (*this)._M_pattern).write((*_a0)._M_pattern);
        std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::constructor_3(&raw mut (*this)._M_cached_begin, RvalueRef::bind(& mut ( * _a0 ) . _M_cached_begin )) ;
    }
}
impl Default
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__
{
    fn default() -> Self {
        unsafe {
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ { __base : EmptyBase::new ( <std_ranges_view_interface_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >::default() ) , _M_base : <std_ranges_iota_view_int__int_ >::default() , _M_pattern : <std_ranges_single_view_int_ >::default() , _M_cached_begin : <std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() , }
        }
    }
}
pub static mut _S_arity_57: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_58: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Split {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Split {
    pub unsafe fn operator_call_1_class_std_ranges_iota_view_int__int__const_int_ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
        f_: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__Split;
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        let f_ = f_.as_ptr() as *const i32;
        std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::constructor_3_1(__return, RvalueRef::bind(r_ ),   * f_   ) ;
        return;
    }
}
pub static mut split_59: std::cell::LazyCell<std_ranges_views__Split> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Split>::default() });
pub static mut elements_60: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_61: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        r,
        std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        |r| {
            temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_13: std_ranges_iota_view_int__int_ = ZeroInitialization::zero_init());
            temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_16: std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_13 = {
                        temporary!(__tmp_14 = 0);
                        temporary!(__tmp_15 = 5);
                        std_ranges_views__Iota::operator_call_2_int_int(
                            LvalueRef::bind(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut iota_39,
                                )),
                            ),
                            RvalueRef::bind(&mut __tmp_14),
                            RvalueRef::bind(&mut __tmp_15),
                        )
                    }
                );
                temporary!(
                    __tmp_16 = {
                        temporary!(__tmp_17 = 1);
                        std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut split_59)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ >()) ) , RvalueRef ::bind ( & mut __tmp_17 ) , )
                    }
                );
                operator_bitor_41(
                    r,
                    RvalueRef::bind(&mut __tmp_13),
                    RvalueRef::bind(&mut __tmp_16),
                )
            }
        }
    );
    object!(s,  std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  , |s| std_ranges_views__Single :: operator_call_1_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut single_38)) ) , s , LvalueRef ::bind ( & mut r ) , ) );
    object!(j,  std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____  , |j| ( { let _r_: *mut std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  = & mut s ; operator_bitor_42 ( j , LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut join_52)) ) , ) } ) );
    let mut f : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ = std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____::front_16 ( LvalueRef::bind(&raw mut (*(&raw const j . __base ).cast_mut().cast::<std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____ >()) ) , ) ;
    {
        temporary!(__tmp_18: std_ranges_iota_view_int__int___Iterator = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,   std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_18 = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const f ) , ) ) ) ) ) , )   , )
    };
    {
        temporary!(__tmp_19: std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ = { temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());temporary!(__tmp_20: std_ranges_iota_view_int__int_ = ZeroInitialization::zero_init());temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());temporary!(__tmp_23: std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ = ZeroInitialization::zero_init());temporary!(__tmp_19,   { temporary!(__tmp_20 =   { temporary!(__tmp_21 = 0 ); temporary!(__tmp_22 = 9 ); std_ranges_views__Iota :: operator_call_2_int_int ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iota_39)) ) , RvalueRef ::bind ( & mut __tmp_21 ) , RvalueRef ::bind ( & mut __tmp_22 ) , ) }   ); temporary!(__tmp_23 =   { temporary!(__tmp_24 = 4 ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut split_59)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ >()) ) , RvalueRef ::bind ( & mut __tmp_24 ) , ) }   ); operator_bitor_41 ( &raw mut __tmp_19 , RvalueRef ::bind ( & mut __tmp_20 ) , RvalueRef ::bind ( & mut __tmp_23 ) , ) }   ) } ;
        let mut __begin1 : std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator = std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::begin ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator = std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::end ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  = & __begin1 ;
            operator_eq_30(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut part : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ = std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                {
                    let mut __begin2 : std_ranges_iota_view_int__int___Iterator = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const part ) , ) ;
                    let mut __end2 : std_ranges_iota_view_int__int___Iterator = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const part ) , ) ;
                    'loop_: while !({
                        let _x_: *const std_ranges_iota_view_int__int___Iterator = &__begin2;
                        operator_eq_35(LvalueRef::bind(_x_), LvalueRef::bind(&__end2))
                    }) {
                        'for_body: {
                            let mut i: i32 =
                                std_ranges_iota_view_int__int___Iterator::operator_deref(
                                    LvalueRef::bind(&raw const __begin2),
                                );
                            libc::printf(c"%d ".as_ptr() as *const libc::c_char, i);
                        }
                        std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(
                            &raw mut __begin2,
                        ));
                    }
                }
                libc::puts(c"|".as_ptr());
            }
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator :: operator_inc_5 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    0
}
pub unsafe fn raw_address_62(
    object: LvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >,
) -> *mut ::libc::c_void {
    let object =  object.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_20(
    mut location : *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator,
    args: RvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >,
) -> *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    let args =  args.as_ptr() as *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  ;
    {
        return {
            let __p: *mut std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator  = (raw_address_62 ( LvalueRef ::bind ( & mut ( * location ) ) , ) ).cast();
            (__p).write(*args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
impl Swappable
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    type IndirectionResult = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ;    unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let a = a.as_ptr() as *const Self;
        Self::operator_deref(LvalueRef::bind(&raw const (*a)))
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_5(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_6(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std_ranges_iota_view_int__int___Iterator {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_ranges_iota_view_int__int___Iterator {
    type IndirectionResult = i32;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> i32 {
        let a = a.as_ptr() as *const Self;
        Self::operator_deref(LvalueRef::bind(&raw const (*a)))
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_ranges_iota_view_int__int___Iterator {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_5(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_ranges_iota_view_int__int___Iterator {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_ranges_iota_view_int__int___Iterator {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_ranges_iota_view_int__int___Iterator {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_::copy_assign is never defined") } }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const iter_move_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_5);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_6);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_7);
    std::cell::LazyCell::force(&*&raw const begin_8);
    std::cell::LazyCell::force(&*&raw const end_9);
    std::cell::LazyCell::force(&*&raw const size_10);
    std::cell::LazyCell::force(&*&raw const empty_11);
    std::cell::LazyCell::force(&*&raw const enable_view_13);
    std::cell::LazyCell::force(&*&raw const enable_view_14);
    std::cell::LazyCell::force(&*&raw const enable_view_15);
    std::cell::LazyCell::force(&*&raw const enable_view_16);
    std::cell::LazyCell::force(&*&raw const advance_17);
    std::cell::LazyCell::force(&*&raw const prev_18);
    std::cell::LazyCell::force(&*&raw const trivial__22);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_23);
    std::cell::LazyCell::force(&*&raw const _S_store_size_32);
    std::cell::LazyCell::force(&*&raw const search_36);
    std::cell::LazyCell::force(&*&raw const single_38);
    std::cell::LazyCell::force(&*&raw const iota_39);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_call_op_43);
    std::cell::LazyCell::force(&*&raw const all_44);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_45);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_47);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_49);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_call_op_51);
    std::cell::LazyCell::force(&*&raw const join_52);
    std::cell::LazyCell::force(&*&raw const _S_arity_53);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_54);
    std::cell::LazyCell::force(&*&raw const _S_arity_57);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_58);
    std::cell::LazyCell::force(&*&raw const split_59);
    std::cell::LazyCell::force(&*&raw const elements_60);
    std::cell::LazyCell::force(&*&raw const elements_61);
}
