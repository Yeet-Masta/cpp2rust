#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
    pub unsafe fn operator_call_1_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<libc::c_char>,
    ) -> LvalueRef<libc::c_char> {
        let this = this.as_ptr() as *const std_identity;
        let t_ = t_.as_ptr() as *mut libc::c_char;
        return LvalueRef::bind(t_);
    }
}
pub static mut disable_sized_range_1: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut enable_borrowed_range_2: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut enable_borrowed_range_3: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub unsafe fn __to_unsigned_like_4(mut t_: i64) -> u64 {
    return t_ as u64;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: EmptyObject,
}
impl std_ranges___access__Begin {
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
        {
            {
                std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Const<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
        {
            {
                std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ;
        {
            {
                std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::begin_5 ( LvalueRef::bind(&raw mut ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Const<std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *const std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ;
        {
            {
                std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::begin_6 ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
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
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
        {
            {
                std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Const<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
        {
            {
                std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ;
        {
            {
                std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::end_7 ( LvalueRef::bind(&raw mut ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Const<std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *const std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ;
        {
            {
                std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::end_8 ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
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
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
    ) -> u64 {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ =  t_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
        {
            {
                return std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::size ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >>,
    ) -> u64 {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ =  t_.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
        {
            {
                return std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::size ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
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
pub static mut begin_5: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_6: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_7: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_8: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized___
{
    __empty: EmptyObject,
}
pub static mut enable_view_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: EmptyObject,
}
pub static mut advance_10: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: EmptyObject,
}
pub static mut prev_11: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
pub unsafe fn __invoke_12(
    f: LvalueRef<std_identity>,
    args: LvalueRef<libc::c_char>,
) -> LvalueRef<libc::c_char> {
    let f = f.as_ptr() as *mut std_identity;
    let args = args.as_ptr() as *mut libc::c_char;
    {
        return LvalueRef::bind(
            &mut (*((std_identity::operator_call_1_char_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *mut libc::c_char)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_2_1(this: *mut Self, i_: ParameterObject<RandomAccessIterator<libc::c_char> >, s_: ParameterObject<RandomAccessIterator<libc::c_char> >, ) { let i_ =  i_.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let s_ =  s_.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; Constructor::construct( &raw mut (*this)._M_begin , ((i_ ).bind_rvalue(),)) ;
Constructor::construct( &raw mut (*this)._M_end , ((s_ ).bind_lvalue_const(),)) ;
std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} }
static mut _S_store_size_13: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (((true) as std_ranges_subrange_kind) == (std_ranges_subrange_kind_sized)) && (!(true))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____Size_unsigned_long__false_
{
    __empty: EmptyObject,
}
impl std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____Size_unsigned_long__false_ { pub unsafe fn constructor_1(this: *mut Self, mut _a0: u64 , ) { } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ > , _M_begin : RandomAccessIterator<libc::c_char> , _M_end : RandomAccessIterator<libc::c_char> , _M_size : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____Size_unsigned_long__false_ , }
impl std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_begin).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} pub unsafe fn begin_8 ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<libc::c_char> , ) { let this =  this.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ; Constructor::construct( __return , ((& ( * this ) . _M_begin ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<libc::c_char> , ) { let this =  this.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ; Constructor::construct( __return , ((& ( * this ) . _M_end ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> u64 { let this =  this.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ; { return __to_unsigned_like_4 (   ( ( { let _a: *const RandomAccessIterator<libc::c_char>  = & ( * this ) . _M_end ; let _b: *const RandomAccessIterator<libc::c_char>  = & ( * this ) . _M_begin ; __normal_iterator_operator_Minus_14 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) as i64 ) as i64   , ) ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___find_fn {
    __empty: EmptyObject,
}
impl std_ranges___find_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____char_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        first_: ParameterObject<RandomAccessIterator<libc::c_char>>,
        last_: ParameterObject<RandomAccessIterator<libc::c_char>>,
        value_: LvalueRef<Const<libc::c_char>>,
        mut proj_: std_identity,
    ) {
        let first_ = first_.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let last_ = last_.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let this = this.as_ptr() as *const std_ranges___find_fn;
        let value_ = value_.as_ptr() as *const libc::c_char;
        'loop_: while (NotEqualComparable::is_not_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        )) && (!(((*((__invoke_12(
            LvalueRef::bind(&mut proj_),
            LvalueRef::bind(
                &mut (*((Indirection::indirection((first_).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char)),
            ),
        ))
        .as_ptr() as *mut libc::c_char)) as i32)
            == ((*value_) as i32)))
        {
            PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
        }
        Constructor::construct(__return, ((first_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref_char_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        r_: LvalueRef<std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >,
        value_: LvalueRef<Const<libc::c_char>>,
        mut proj_: std_identity,
    ) {
        let this = this.as_ptr() as *const std_ranges___find_fn;
        let r_ =  r_.as_ptr() as *mut std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ;
        let value_ = value_.as_ptr() as *const libc::c_char;
        {
            temporary!(__tmp_0: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_1: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let __object = &raw const (*this);
                temporary!(__tmp_0, std_ranges___access__Begin :: operator_call_2_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , &raw mut __tmp_0 , LvalueRef ::bind ( r_ ) , ) );
                temporary!(__tmp_1, std_ranges___access__End :: operator_call_2_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , &raw mut __tmp_1 , LvalueRef ::bind ( r_ ) , ) );
                std_ranges___find_fn :: operator_call_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____char_struct_std_identity ( LvalueRef::bind(__object) , __return , ParameterObject::bind(& mut __tmp_0) , ParameterObject::bind(& mut __tmp_1) , LvalueRef ::bind ( value_ ) , proj_ , )
            }
        };
        return;
    }
}
pub static mut find_15: std::cell::LazyCell<std_ranges___find_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___find_fn>::default() });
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
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Common_ {
    __empty: EmptyObject,
}pub unsafe fn operator_bitor_16 ( r_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >, self__: LvalueRef<Const<std_ranges_views__Common >>, ) -> std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__{
    let r_ =  r_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
    let self__ = self__.as_ptr() as *const std_ranges_views__Common;
    return std_ranges_views__Common :: operator_call_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
}
pub static mut _S_has_simple_call_op_17: std::cell::LazyCell<bool> =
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
    pub unsafe fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >, ) -> std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_{
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ =  r_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
        {
            return (*r_).clone();
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut all_18: std::cell::LazyCell<std_ranges_views__All> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__All>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized___ > , _M_base : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , }
impl std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_1(&raw mut (*this)._M_base) ;
} pub unsafe fn constructor_2(this: *mut Self, mut r_: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , ) { (&raw mut (*this)._M_base).write(r_ .clone() ); } pub unsafe fn begin_5 ( this: LvalueRef<Self> , __return: *mut RandomAccessIterator<libc::c_char> , ) { let this =  this.as_ptr() as *mut std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; { std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , __return , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn begin_6 ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<libc::c_char> , ) { let this =  this.as_ptr() as *const std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; { std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , __return , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn end_7 ( this: LvalueRef<Self> , __return: *mut RandomAccessIterator<libc::c_char> , ) { let this =  this.as_ptr() as *mut std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; { { temporary!(__tmp_2: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());Addition::addition( __return , (temporary!(__tmp_2, std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , &raw mut __tmp_2 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )).bind_lvalue_const(), (&(  std_ranges___access__Size :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_7)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) as isize   )).bind_lvalue_const()) } ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn end_8 ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<libc::c_char> , ) { let this =  this.as_ptr() as *const std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; { { temporary!(__tmp_3: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());Addition::addition( __return , (temporary!(__tmp_3, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , &raw mut __tmp_3 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )).bind_lvalue_const(), (&(  std_ranges___access__Size :: operator_call_2_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_7)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) as isize   )).bind_lvalue_const()) } ;
return ;
;
} panic!("ub: non-void function does not return a value") } }
pub static mut _S_has_simple_call_op_19: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Common {
    pub __base:
        EmptyBase<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Common_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Common {
    pub unsafe fn operator_call_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >, ) -> std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__{
        let this = this.as_ptr() as *const std_ranges_views__Common;
        let r_ =  r_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
        {
            return {
                let mut __v: std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  = ZeroInitialization::zero_init();
                std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::constructor_2(&raw mut __v, ( * r_ ) .clone() ) ;
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut common_20: std::cell::LazyCell<std_ranges_views__Common> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Common>::default() });
pub static mut elements_21: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_22: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"0123456789".as_ptr(),
        (0..)
            .take_while(|&i| *(c"0123456789".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(r,  std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  , |r| { temporary!(__tmp_4: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_5: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(r, ParameterObject::bind(temporary!(__tmp_4 = RandomAccessIterator::Vec((s ).as_mut_ptr()) )) , ParameterObject::bind(temporary!(__tmp_5 = RandomAccessIterator::Vec((s ).as_ptr().add((s ).len() - 1).cast_mut()) )) )  });
    let mut c : std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ =   { let _r_: *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  = & mut r ; operator_bitor_16 ( LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut common_20)) ) , ) }   ;
    object!(pos2, RandomAccessIterator<libc::c_char>, |pos2| {
        temporary!(__tmp_6: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_6 = '2' as libc::c_char);
            std_ranges___find_fn :: operator_call_2_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref_char_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_15)) ) , pos2 , LvalueRef ::bind ( & mut c ) , LvalueRef ::bind ( & mut __tmp_6 ) , <std_identity >::default() , )
        }
    });
    libc::printf(
        c"%c\n".as_ptr() as *const libc::c_char,
        (*((Indirection::indirection((&mut pos2).bind_lvalue_const())).as_ptr()
            as *mut libc::c_char)) as i32,
    );
    0
}
pub unsafe fn __normal_iterator_operator_Minus_14(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return {
        temporary!(__tmp_8: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_9,
                Constructor::construct(&raw mut __tmp_9, ((a).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_8,
                Constructor::construct(&raw mut __tmp_8, ((b).bind_lvalue_const(),))
            ) as *const RandomAccessIterator<libc::c_char>,)
            {
                (__tmp_7,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut __tmp_9).bind_lvalue_const(),
                        (__tmp_7).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_1);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_2);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_3);
    std::cell::LazyCell::force(&*&raw const begin_5);
    std::cell::LazyCell::force(&*&raw const end_6);
    std::cell::LazyCell::force(&*&raw const size_7);
    std::cell::LazyCell::force(&*&raw const empty_8);
    std::cell::LazyCell::force(&*&raw const enable_view_9);
    std::cell::LazyCell::force(&*&raw const advance_10);
    std::cell::LazyCell::force(&*&raw const prev_11);
    std::cell::LazyCell::force(&*&raw const _S_store_size_13);
    std::cell::LazyCell::force(&*&raw const find_15);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_call_op_17);
    std::cell::LazyCell::force(&*&raw const all_18);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_call_op_19);
    std::cell::LazyCell::force(&*&raw const common_20);
    std::cell::LazyCell::force(&*&raw const elements_21);
    std::cell::LazyCell::force(&*&raw const elements_22);
}
