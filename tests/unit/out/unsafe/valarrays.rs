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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_valarray_bool_ {
    size_: usize,
    data_: *mut bool,
}
impl std_valarray_bool_ {
    pub unsafe fn constructor_2(this: *mut Self, mut size: usize) {
        (&raw mut (*this).size_).write(size);
        (&raw mut (*this).data_)
            .write(Box::leak((0..size).map(|_| false).collect::<Box<[bool]>>()).as_mut_ptr());
    }
    pub unsafe fn constructor_6(this: *mut Self, other: RvalueRef<std_valarray_bool_>) {
        let other = (other.as_ptr() as *mut std_valarray_bool_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).data_).write((*other).data_);
        (*other).size_ = 0_usize;
        (*other).data_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_index_21(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<bool> {
        let this = (this.as_ptr() as *mut std_valarray_bool_);
        return LvalueRef::bind(&mut (*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn operator_index_22(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<bool>> {
        let this = (this.as_ptr() as *const std_valarray_bool_);
        return LvalueRef::bind(&(*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn operator_not(this: LvalueRef<Const<Self>>, __return: *mut std_valarray_bool_) {
        let this = (this.as_ptr() as *const std_valarray_bool_);
        object!(result, std_valarray_bool_::constructor_2((*this).size_));
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*((std_valarray_bool_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                        .as_ptr() as *mut bool)) = !(*(*this).data_.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
        std_valarray_bool_::constructor_6(__return, RvalueRef::bind(&mut result));
        return;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_valarray_bool_);
        return (*this).size_;
    }
    pub unsafe fn min(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_valarray_bool_);
        return (*({
            let _first: *mut bool = (*this).data_;
            let _last: *mut bool = (*this).data_.offset(((*this).size_) as isize);
            min_element_0(_first, _last)
        }));
    }
    pub unsafe fn max(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_valarray_bool_);
        {
            temporary!(__tmp_0: *mut bool = ZeroInitialization::zero_init());
            temporary!(__tmp_1: *mut bool = ZeroInitialization::zero_init());
            return (*{
                let mut __v: *mut bool = ZeroInitialization::zero_init();
                {
                    let __it = (temporary!(__tmp_0 = (*this).data_))
                        .bind_parameter_object()
                        .as_ptr();
                    let __last =
                        (temporary!(__tmp_1 = (*this).data_.offset(((*this).size_) as isize)))
                            .bind_parameter_object()
                            .as_ptr();
                    Constructor::construct((&raw mut __v), (__it.bind_lvalue_const(),));
                    if NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            if LessThanComparable::is_less(
                                Indirection::indirection((&raw mut __v).bind_lvalue_const()),
                                Indirection::indirection(__it.bind_lvalue_const()),
                            ) {
                                CopyAssignable::copy_assign(
                                    (&raw mut __v).bind_lvalue(),
                                    __it.bind_lvalue_const(),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                    }
                };
                __v
            });
        };
    }
    pub unsafe fn cpp2rust_data_66(this: LvalueRef<Const<Self>>) -> *const bool {
        let this = (this.as_ptr() as *const std_valarray_bool_);
        return ((*this).data_).cast_const();
    }
}
impl Destructible for std_valarray_bool_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_valarray_bool_);
        {
            let __p = (*this).data_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<bool>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_valarray_unsigned_long_ {
    size_: usize,
    data_: *mut u64,
}
impl std_valarray_unsigned_long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: LvalueRef<Const<std_valarray_unsigned_long_>>,
    ) {
        let other = (other.as_ptr() as *const std_valarray_unsigned_long_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        if (((*this).size_) != (0_usize)) {
            (*this).data_ =
                Box::leak((0..(*this).size_).map(|_| 0_u64).collect::<Box<[u64]>>()).as_mut_ptr();
            {
                let mut i: usize = 0_usize;
                'loop_: while ((i) < ((*this).size_)) {
                    'for_body: {
                        (*(*this).data_.offset((i) as isize)) =
                            (*(*other).data_.offset((i) as isize));
                    }
                    i.prefix_inc();
                }
            }
        }
    }
    pub unsafe fn constructor_6(this: *mut Self, other: RvalueRef<std_valarray_unsigned_long_>) {
        let other = (other.as_ptr() as *mut std_valarray_unsigned_long_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).data_).write((*other).data_);
        (*other).size_ = 0_usize;
        (*other).data_ = std::ptr::null_mut();
    }
    pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<u64>>) {
        let values = (values.as_ptr() as *mut CxxInitializerList<u64>);
        (&raw mut (*this).size_).write((*values).size());
        (&raw mut (*this).data_).write(
            Box::leak((0..(*values).size()).map(|_| 0_u64).collect::<Box<[u64]>>()).as_mut_ptr(),
        );
        let mut i: usize = 0_usize;
        {
            let mut __begin0: *const u64 = (*values).begin();
            let mut __end0: *const u64 = (*values).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let value: *const u64 = &(*__begin0);
                (*(*this).data_.offset((i.postfix_inc()) as isize)) = (*value);
            }
        }
    }
    pub unsafe fn operator_index_22(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<u64>> {
        let this = (this.as_ptr() as *const std_valarray_unsigned_long_);
        return LvalueRef::bind(&(*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_valarray_unsigned_long_);
        return (*this).size_;
    }
    unsafe fn reallocate(this: LvalueRef<Self>, mut size: usize) {
        let this = (this.as_ptr() as *mut std_valarray_unsigned_long_);
        if (((*this).size_) != (size)) {
            {
                let __p = (*this).data_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u64>(),
                    )))
                }
            };
            (*this).data_ = std::ptr::null_mut();
            (*this).size_ = size;
            (*this).data_ =
                Box::leak((0..size).map(|_| 0_u64).collect::<Box<[u64]>>()).as_mut_ptr();
        }
    }
}
impl Destructible for std_valarray_unsigned_long_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_valarray_unsigned_long_);
        {
            let __p = (*this).data_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<u64>(),
                )))
            }
        };
    }
}
impl CopyAssignable for std_valarray_unsigned_long_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_valarray_unsigned_long_>>,
    ) -> LvalueRef<std_valarray_unsigned_long_> {
        let this = (this.as_ptr() as *mut std_valarray_unsigned_long_);
        let other = (other.as_ptr() as *const std_valarray_unsigned_long_);
        if (((this).cast_const()) != (other)) {
            std_valarray_unsigned_long_::reallocate(LvalueRef::bind(this), (*other).size_);
            {
                let mut i: usize = 0_usize;
                'loop_: while ((i) < ((*this).size_)) {
                    'for_body: {
                        (*(*this).data_.offset((i) as isize)) =
                            (*(*other).data_.offset((i) as isize));
                    }
                    i.prefix_inc();
                }
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_valarray_unsigned_long_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_valarray_unsigned_long_>,
    ) -> LvalueRef<std_valarray_unsigned_long_> {
        let this = (this.as_ptr() as *mut std_valarray_unsigned_long_);
        let other = (other.as_ptr() as *mut std_valarray_unsigned_long_);
        if ((this) != (other)) {
            {
                let __p = (*this).data_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u64>(),
                    )))
                }
            };
            (*this).size_ = (*other).size_;
            (*this).data_ = (*other).data_;
            (*other).size_ = 0_usize;
            (*other).data_ = std::ptr::null_mut();
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_valarray_unsigned_long_ {
    fn default() -> Self {
        unsafe {
            std_valarray_unsigned_long_ {
                size_: 0_usize,
                data_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_valarray_double_ {
    size_: usize,
    data_: *mut f64,
}
impl std_valarray_double_ {
    pub unsafe fn constructor_2(this: *mut Self, mut size: usize) {
        (&raw mut (*this).size_).write(size);
        (&raw mut (*this).data_)
            .write(Box::leak((0..size).map(|_| 0_f64).collect::<Box<[f64]>>()).as_mut_ptr());
    }
    pub unsafe fn constructor_5(this: *mut Self, other: LvalueRef<Const<std_valarray_double_>>) {
        let other = (other.as_ptr() as *const std_valarray_double_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        if (((*this).size_) != (0_usize)) {
            (*this).data_ =
                Box::leak((0..(*this).size_).map(|_| 0_f64).collect::<Box<[f64]>>()).as_mut_ptr();
            {
                let mut i: usize = 0_usize;
                'loop_: while ((i) < ((*this).size_)) {
                    'for_body: {
                        (*(*this).data_.offset((i) as isize)) =
                            (*(*other).data_.offset((i) as isize));
                    }
                    i.prefix_inc();
                }
            }
        }
    }
    pub unsafe fn constructor_6(this: *mut Self, other: RvalueRef<std_valarray_double_>) {
        let other = (other.as_ptr() as *mut std_valarray_double_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).data_).write((*other).data_);
        (*other).size_ = 0_usize;
        (*other).data_ = std::ptr::null_mut();
    }
    pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<f64>>) {
        let values = (values.as_ptr() as *mut CxxInitializerList<f64>);
        (&raw mut (*this).size_).write((*values).size());
        (&raw mut (*this).data_).write(
            Box::leak((0..(*values).size()).map(|_| 0_f64).collect::<Box<[f64]>>()).as_mut_ptr(),
        );
        let mut i: usize = 0_usize;
        {
            let mut __begin0: *const f64 = (*values).begin();
            let mut __end0: *const f64 = (*values).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let value: *const f64 = &(*__begin0);
                (*(*this).data_.offset((i.postfix_inc()) as isize)) = (*value);
            }
        }
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        selection: LvalueRef<Const<std_slice_array_double_>>,
    ) {
        let selection = (selection.as_ptr() as *const std_slice_array_double_);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        std_valarray_double_::select_68_class_std_slice_array_double_(
            LvalueRef::bind(this),
            LvalueRef::bind(selection),
        );
    }
    pub unsafe fn operator_index_21(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<f64> {
        let this = (this.as_ptr() as *mut std_valarray_double_);
        return LvalueRef::bind(&mut (*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn operator_index_22(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<f64>> {
        let this = (this.as_ptr() as *const std_valarray_double_);
        return LvalueRef::bind(&(*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn operator_index_23(
        this: LvalueRef<Self>,
        mut indices: std_slice,
    ) -> std_slice_array_double_ {
        let this = (this.as_ptr() as *mut std_valarray_double_);
        return {
            let mut __v: std_slice_array_double_ = ZeroInitialization::zero_init();
            std_slice_array_double_::constructor_1(
                &raw mut __v,
                (*this).data_,
                LvalueRef::bind(&indices),
            );
            __v
        };
    }
    pub unsafe fn operator_index_24(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_valarray_double_,
        mut indices: std_slice,
    ) {
        let this = (this.as_ptr() as *const std_valarray_double_);
        {
            temporary!(__tmp_2: std_slice_array_double_ = ZeroInitialization::zero_init());
            std_valarray_double_::constructor_8(
                __return,
                LvalueRef::bind(temporary!(
                    __tmp_2,
                    std_slice_array_double_::constructor_1(
                        &raw mut __tmp_2,
                        (*this).data_,
                        LvalueRef::bind(&indices)
                    )
                )),
            )
        };
        return;
    }
    pub unsafe fn operator_div_assign_37(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<f64>>,
    ) -> LvalueRef<std_valarray_double_> {
        let this = (this.as_ptr() as *mut std_valarray_double_);
        let value = (value.as_ptr() as *const f64);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*(*this).data_.offset((i) as isize)) /= (*value);
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_valarray_double_>) {
        let this = (this.as_ptr() as *mut std_valarray_double_);
        let other = (other.as_ptr() as *mut std_valarray_double_);
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            (&mut (*this).data_).bind_lvalue(),
            (&mut (*other).data_).bind_lvalue(),
        );
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_valarray_double_);
        return (*this).size_;
    }
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const std_valarray_double_);
        let mut result: f64 = (*(*this).data_.offset((0) as isize));
        {
            let mut i: usize = 1_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    result += (*(*this).data_.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
        return result;
    }
    pub unsafe fn apply_62(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_valarray_double_,
        mut f: Option<unsafe fn(f64) -> f64>,
    ) {
        let this = (this.as_ptr() as *const std_valarray_double_);
        object!(result, std_valarray_double_::constructor_2((*this).size_));
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*result.data_.offset((i) as isize)) =
                        (f).unwrap()((*(*this).data_.offset((i) as isize)));
                }
                i.prefix_inc();
            }
        }
        std_valarray_double_::constructor_6(__return, RvalueRef::bind(&mut result));
        return;
    }
    pub unsafe fn resize(this: LvalueRef<Self>, mut size: usize, mut value: f64) {
        let this = (this.as_ptr() as *mut std_valarray_double_);
        {
            let __p = (*this).data_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<f64>(),
                )))
            }
        };
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = size;
        (*this).data_ = Box::leak((0..size).map(|_| 0_f64).collect::<Box<[f64]>>()).as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (size)) {
                'for_body: {
                    (*(*this).data_.offset((i) as isize)) = value;
                }
                i.prefix_inc();
            }
        }
    }
    pub unsafe fn cpp2rust_data_65(this: LvalueRef<Self>) -> *mut f64 {
        let this = (this.as_ptr() as *mut std_valarray_double_);
        return (*this).data_;
    }
    pub unsafe fn cpp2rust_data_66(this: LvalueRef<Const<Self>>) -> *const f64 {
        let this = (this.as_ptr() as *const std_valarray_double_);
        return ((*this).data_).cast_const();
    }
    unsafe fn reallocate(this: LvalueRef<Self>, mut size: usize) {
        let this = (this.as_ptr() as *mut std_valarray_double_);
        if (((*this).size_) != (size)) {
            {
                let __p = (*this).data_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<f64>(),
                    )))
                }
            };
            (*this).data_ = std::ptr::null_mut();
            (*this).size_ = size;
            (*this).data_ =
                Box::leak((0..size).map(|_| 0_f64).collect::<Box<[f64]>>()).as_mut_ptr();
        }
    }
    unsafe fn select_68_class_std_slice_array_double_(
        this: LvalueRef<Self>,
        selection: LvalueRef<Const<std_slice_array_double_>>,
    ) {
        let this = (this.as_ptr() as *mut std_valarray_double_);
        let selection = (selection.as_ptr() as *const std_slice_array_double_);
        (*this).size_ = std_cpp2rust_selection_double__std_slice_::cpp2rust_size(LvalueRef::bind(
            &raw const (*selection).__base,
        ));
        (*this).data_ =
            Box::leak((0..(*this).size_).map(|_| 0_f64).collect::<Box<[f64]>>()).as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*(*this).data_.offset((i) as isize)) =
                        (*((std_cpp2rust_selection_double__std_slice_::cpp2rust_at(
                            LvalueRef::bind(&raw const (*selection).__base),
                            i,
                        ))
                        .as_ptr() as *mut f64));
                }
                i.prefix_inc();
            }
        }
    }
}
impl Destructible for std_valarray_double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_valarray_double_);
        {
            let __p = (*this).data_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<f64>(),
                )))
            }
        };
    }
}
impl CopyAssignable for std_valarray_double_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_valarray_double_>>,
    ) -> LvalueRef<std_valarray_double_> {
        let this = (this.as_ptr() as *mut std_valarray_double_);
        let other = (other.as_ptr() as *const std_valarray_double_);
        if (((this).cast_const()) != (other)) {
            std_valarray_double_::reallocate(LvalueRef::bind(this), (*other).size_);
            {
                let mut i: usize = 0_usize;
                'loop_: while ((i) < ((*this).size_)) {
                    'for_body: {
                        (*(*this).data_.offset((i) as isize)) =
                            (*(*other).data_.offset((i) as isize));
                    }
                    i.prefix_inc();
                }
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_valarray_double_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_valarray_double_>,
    ) -> LvalueRef<std_valarray_double_> {
        let this = (this.as_ptr() as *mut std_valarray_double_);
        let other = (other.as_ptr() as *mut std_valarray_double_);
        if ((this) != (other)) {
            {
                let __p = (*this).data_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<f64>(),
                    )))
                }
            };
            (*this).size_ = (*other).size_;
            (*this).data_ = (*other).data_;
            (*other).size_ = 0_usize;
            (*other).data_ = std::ptr::null_mut();
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_valarray_int_ {
    size_: usize,
    data_: *mut i32,
}
impl std_valarray_int_ {
    pub unsafe fn constructor_2(this: *mut Self, mut size: usize) {
        (&raw mut (*this).size_).write(size);
        (&raw mut (*this).data_)
            .write(Box::leak((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr());
    }
    pub unsafe fn constructor_4(this: *mut Self, mut values: *const i32, mut size: usize) {
        (&raw mut (*this).size_).write(size);
        (&raw mut (*this).data_)
            .write(Box::leak((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr());
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (size)) {
                'for_body: {
                    (*(*this).data_.offset((i) as isize)) = (*values.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
    }
    pub unsafe fn constructor_5(this: *mut Self, other: LvalueRef<Const<std_valarray_int_>>) {
        let other = (other.as_ptr() as *const std_valarray_int_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        if (((*this).size_) != (0_usize)) {
            (*this).data_ =
                Box::leak((0..(*this).size_).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
            {
                let mut i: usize = 0_usize;
                'loop_: while ((i) < ((*this).size_)) {
                    'for_body: {
                        (*(*this).data_.offset((i) as isize)) =
                            (*(*other).data_.offset((i) as isize));
                    }
                    i.prefix_inc();
                }
            }
        }
    }
    pub unsafe fn constructor_6(this: *mut Self, other: RvalueRef<std_valarray_int_>) {
        let other = (other.as_ptr() as *mut std_valarray_int_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).data_).write((*other).data_);
        (*other).size_ = 0_usize;
        (*other).data_ = std::ptr::null_mut();
    }
    pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<i32>>) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        (&raw mut (*this).size_).write((*values).size());
        (&raw mut (*this).data_).write(
            Box::leak((0..(*values).size()).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr(),
        );
        let mut i: usize = 0_usize;
        {
            let mut __begin0: *const i32 = (*values).begin();
            let mut __end0: *const i32 = (*values).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let value: *const i32 = &(*__begin0);
                (*(*this).data_.offset((i.postfix_inc()) as isize)) = (*value);
            }
        }
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        selection: LvalueRef<Const<std_gslice_array_int_>>,
    ) {
        let selection = (selection.as_ptr() as *const std_gslice_array_int_);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        std_valarray_int_::select_68_class_std_gslice_array_int_(
            LvalueRef::bind(this),
            LvalueRef::bind(selection),
        );
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        selection: LvalueRef<Const<std_indirect_array_int_>>,
    ) {
        let selection = (selection.as_ptr() as *const std_indirect_array_int_);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        std_valarray_int_::select_68_class_std_indirect_array_int_(
            LvalueRef::bind(this),
            LvalueRef::bind(selection),
        );
    }
    pub unsafe fn operator_index_21(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_valarray_int_);
        return LvalueRef::bind(&mut (*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn operator_index_22(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_valarray_int_);
        return LvalueRef::bind(&(*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn operator_index_25(
        this: LvalueRef<Self>,
        __return: *mut std_gslice_array_int_,
        indices: LvalueRef<Const<std_gslice>>,
    ) {
        let this = (this.as_ptr() as *mut std_valarray_int_);
        let indices = (indices.as_ptr() as *const std_gslice);
        {
            temporary!(__tmp_3: std_cpp2rust_indices = ZeroInitialization::zero_init());
            std_gslice_array_int_::constructor_1(
                __return,
                (*this).data_,
                LvalueRef::bind(temporary!(
                    __tmp_3,
                    std_valarray_int_::get_indices_69(&raw mut __tmp_3, LvalueRef::bind(indices),)
                )),
            )
        };
        return;
    }
    pub unsafe fn operator_index_27(
        this: LvalueRef<Self>,
        __return: *mut std_mask_array_int_,
        mask: LvalueRef<Const<std_valarray_bool_>>,
    ) {
        let this = (this.as_ptr() as *mut std_valarray_int_);
        let mask = (mask.as_ptr() as *const std_valarray_bool_);
        {
            temporary!(__tmp_4: std_cpp2rust_indices = ZeroInitialization::zero_init());
            std_mask_array_int_::constructor_1(
                __return,
                (*this).data_,
                LvalueRef::bind(temporary!(
                    __tmp_4,
                    std_valarray_int_::get_indices_70(&raw mut __tmp_4, LvalueRef::bind(mask),)
                )),
            )
        };
        return;
    }
    pub unsafe fn operator_index_29(
        this: LvalueRef<Self>,
        __return: *mut std_indirect_array_int_,
        indices: LvalueRef<Const<std_valarray_unsigned_long_>>,
    ) {
        let this = (this.as_ptr() as *mut std_valarray_int_);
        let indices = (indices.as_ptr() as *const std_valarray_unsigned_long_);
        {
            temporary!(__tmp_5: std_cpp2rust_indices = ZeroInitialization::zero_init());
            std_indirect_array_int_::constructor_1(
                __return,
                (*this).data_,
                LvalueRef::bind(temporary!(
                    __tmp_5,
                    std_valarray_int_::get_indices_71(&raw mut __tmp_5, LvalueRef::bind(indices),)
                )),
            )
        };
        return;
    }
    pub unsafe fn operator_index_30(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_valarray_int_,
        indices: LvalueRef<Const<std_valarray_unsigned_long_>>,
    ) {
        let this = (this.as_ptr() as *const std_valarray_int_);
        let indices = (indices.as_ptr() as *const std_valarray_unsigned_long_);
        {
            temporary!(__tmp_7: std_cpp2rust_indices = ZeroInitialization::zero_init());
            temporary!(__tmp_6: std_indirect_array_int_ = ZeroInitialization::zero_init());
            std_valarray_int_::constructor_11(
                __return,
                LvalueRef::bind(temporary!(
                    __tmp_6,
                    std_indirect_array_int_::constructor_1(
                        &raw mut __tmp_6,
                        (*this).data_,
                        LvalueRef::bind(temporary!(
                            __tmp_7,
                            std_valarray_int_::get_indices_71(
                                &raw mut __tmp_7,
                                LvalueRef::bind(indices),
                            )
                        ))
                    )
                )),
            )
        };
        return;
    }
    pub unsafe fn operator_neg(this: LvalueRef<Const<Self>>, __return: *mut std_valarray_int_) {
        let this = (this.as_ptr() as *const std_valarray_int_);
        object!(result, std_valarray_int_::constructor_2((*this).size_));
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*result.data_.offset((i) as isize)) = -(*(*this).data_.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
        std_valarray_int_::constructor_6(__return, RvalueRef::bind(&mut result));
        return;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_valarray_int_);
        return (*this).size_;
    }
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_valarray_int_);
        let mut result: i32 = (*(*this).data_.offset((0) as isize));
        {
            let mut i: usize = 1_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    result += (*(*this).data_.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
        return result;
    }
    pub unsafe fn min(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_valarray_int_);
        return (*({
            let _first: *mut i32 = (*this).data_;
            let _last: *mut i32 = (*this).data_.offset(((*this).size_) as isize);
            min_element_1(_first, _last)
        }));
    }
    pub unsafe fn max(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_valarray_int_);
        {
            temporary!(__tmp_8: *mut i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_9: *mut i32 = ZeroInitialization::zero_init());
            return (*{
                let mut __v: *mut i32 = ZeroInitialization::zero_init();
                {
                    let __it = (temporary!(__tmp_8 = (*this).data_))
                        .bind_parameter_object()
                        .as_ptr();
                    let __last =
                        (temporary!(__tmp_9 = (*this).data_.offset(((*this).size_) as isize)))
                            .bind_parameter_object()
                            .as_ptr();
                    Constructor::construct((&raw mut __v), (__it.bind_lvalue_const(),));
                    if NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            if LessThanComparable::is_less(
                                Indirection::indirection((&raw mut __v).bind_lvalue_const()),
                                Indirection::indirection(__it.bind_lvalue_const()),
                            ) {
                                CopyAssignable::copy_assign(
                                    (&raw mut __v).bind_lvalue(),
                                    __it.bind_lvalue_const(),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                    }
                };
                __v
            });
        };
    }
    pub unsafe fn shift(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_valarray_int_,
        mut n: i32,
    ) {
        let this = (this.as_ptr() as *const std_valarray_int_);
        object!(result, std_valarray_int_::constructor_2((*this).size_));
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    let mut from: usize = (i).wrapping_add(((n as isize) as usize));
                    if ((from) < ((*this).size_)) {
                        (*result.data_.offset((i) as isize)) =
                            (*(*this).data_.offset((from) as isize));
                    }
                }
                i.prefix_inc();
            }
        }
        std_valarray_int_::constructor_6(__return, RvalueRef::bind(&mut result));
        return;
    }
    pub unsafe fn cshift(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_valarray_int_,
        mut n: i32,
    ) {
        let this = (this.as_ptr() as *const std_valarray_int_);
        object!(result, std_valarray_int_::constructor_2((*this).size_));
        if (((*this).size_) == (0_usize)) {
            std_valarray_int_::constructor_6(__return, RvalueRef::bind(&mut result));
            return;
        }
        let mut size: isize = ((*this).size_ as isize);
        let mut first: isize = ((n as isize) % (size));
        if ((first) < (0_isize)) {
            first += size;
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*result.data_.offset((i) as isize)) = (*(*this).data_.offset(
                        (((i).wrapping_add((first as usize))).wrapping_rem((*this).size_)) as isize,
                    ));
                }
                i.prefix_inc();
            }
        }
        std_valarray_int_::constructor_6(__return, RvalueRef::bind(&mut result));
        return;
    }
    pub unsafe fn cpp2rust_data_66(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr() as *const std_valarray_int_);
        return ((*this).data_).cast_const();
    }
    unsafe fn get_indices_69(
        __return: *mut std_cpp2rust_indices,
        indices: LvalueRef<Const<std_gslice>>,
    ) {
        let indices = (indices.as_ptr() as *const std_gslice);
        std_gslice::cpp2rust_get_indices(LvalueRef::bind(&raw const (*indices)), __return);
        return;
    }
    unsafe fn get_indices_70(
        __return: *mut std_cpp2rust_indices,
        mask: LvalueRef<Const<std_valarray_bool_>>,
    ) {
        let mask = (mask.as_ptr() as *const std_valarray_bool_);
        let mut size: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (std_valarray_bool_::size(LvalueRef::bind(&raw const (*mask))))) {
                'for_body: {
                    size = (size).wrapping_add(
                        ((*((std_valarray_bool_::operator_index_22(
                            LvalueRef::bind(&raw const (*mask)),
                            i,
                        ))
                        .as_ptr() as *const bool)) as usize),
                    );
                }
                i.prefix_inc();
            }
        }
        object!(result, std_cpp2rust_indices::constructor_1(size));
        let mut selected: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (std_valarray_bool_::size(LvalueRef::bind(&raw const (*mask))))) {
                'for_body: {
                    if (*((std_valarray_bool_::operator_index_22(
                        LvalueRef::bind(&raw const (*mask)),
                        i,
                    ))
                    .as_ptr() as *const bool))
                    {
                        std_cpp2rust_indices::set(
                            LvalueRef::bind(&raw mut result),
                            selected.postfix_inc(),
                            i,
                        );
                    }
                }
                i.prefix_inc();
            }
        }
        std_cpp2rust_indices::constructor_2(__return, LvalueRef::bind(&result));
        return;
    }
    unsafe fn get_indices_71(
        __return: *mut std_cpp2rust_indices,
        indices: LvalueRef<Const<std_valarray_unsigned_long_>>,
    ) {
        let indices = (indices.as_ptr() as *const std_valarray_unsigned_long_);
        object!(
            result,
            std_cpp2rust_indices::constructor_1(std_valarray_unsigned_long_::size(
                LvalueRef::bind(&raw const (*indices)),
            ))
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i)
                < (std_valarray_unsigned_long_::size(LvalueRef::bind(&raw const (*indices)))))
            {
                'for_body: {
                    ({
                        let _i: usize = i;
                        let _index: usize = ((*((std_valarray_unsigned_long_::operator_index_22(
                            LvalueRef::bind(&raw const (*indices)),
                            i,
                        ))
                        .as_ptr() as *const u64))
                            as usize);
                        std_cpp2rust_indices::set(LvalueRef::bind(&raw mut result), _i, _index)
                    });
                }
                i.prefix_inc();
            }
        }
        std_cpp2rust_indices::constructor_2(__return, LvalueRef::bind(&result));
        return;
    }
    unsafe fn select_68_class_std_indirect_array_int_(
        this: LvalueRef<Self>,
        selection: LvalueRef<Const<std_indirect_array_int_>>,
    ) {
        let this = (this.as_ptr() as *mut std_valarray_int_);
        let selection = (selection.as_ptr() as *const std_indirect_array_int_);
        (*this).size_ = std_cpp2rust_selection_int__std_cpp2rust_indices_::cpp2rust_size(
            LvalueRef::bind(&raw const (*selection).__base),
        );
        (*this).data_ =
            Box::leak((0..(*this).size_).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*(*this).data_.offset((i) as isize)) =
                        (*((std_cpp2rust_selection_int__std_cpp2rust_indices_::cpp2rust_at(
                            LvalueRef::bind(&raw const (*selection).__base),
                            i,
                        ))
                        .as_ptr() as *mut i32));
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn select_68_class_std_gslice_array_int_(
        this: LvalueRef<Self>,
        selection: LvalueRef<Const<std_gslice_array_int_>>,
    ) {
        let this = (this.as_ptr() as *mut std_valarray_int_);
        let selection = (selection.as_ptr() as *const std_gslice_array_int_);
        (*this).size_ = std_cpp2rust_selection_int__std_cpp2rust_indices_::cpp2rust_size(
            LvalueRef::bind(&raw const (*selection).__base),
        );
        (*this).data_ =
            Box::leak((0..(*this).size_).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*(*this).data_.offset((i) as isize)) =
                        (*((std_cpp2rust_selection_int__std_cpp2rust_indices_::cpp2rust_at(
                            LvalueRef::bind(&raw const (*selection).__base),
                            i,
                        ))
                        .as_ptr() as *mut i32));
                }
                i.prefix_inc();
            }
        }
    }
}
impl Destructible for std_valarray_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_valarray_int_);
        {
            let __p = (*this).data_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
    }
}
pub unsafe fn begin_2(x: LvalueRef<std_valarray_double_>) -> *mut f64 {
    let x = (x.as_ptr() as *mut std_valarray_double_);
    return std_valarray_double_::cpp2rust_data_65(LvalueRef::bind(&raw mut (*x)));
}
pub unsafe fn begin_3(x: LvalueRef<Const<std_valarray_double_>>) -> *const f64 {
    let x = (x.as_ptr() as *const std_valarray_double_);
    return std_valarray_double_::cpp2rust_data_66(LvalueRef::bind(&raw const (*x)));
}
pub unsafe fn begin_4(x: LvalueRef<Const<std_valarray_int_>>) -> *const i32 {
    let x = (x.as_ptr() as *const std_valarray_int_);
    return std_valarray_int_::cpp2rust_data_66(LvalueRef::bind(&raw const (*x)));
}
pub unsafe fn begin_5(x: LvalueRef<Const<std_valarray_bool_>>) -> *const bool {
    let x = (x.as_ptr() as *const std_valarray_bool_);
    return std_valarray_bool_::cpp2rust_data_66(LvalueRef::bind(&raw const (*x)));
}
pub unsafe fn end_6(x: LvalueRef<std_valarray_double_>) -> *mut f64 {
    let x = (x.as_ptr() as *mut std_valarray_double_);
    return std_valarray_double_::cpp2rust_data_65(LvalueRef::bind(&raw mut (*x)))
        .offset((std_valarray_double_::size(LvalueRef::bind(&raw const (*x)))) as isize);
}
pub unsafe fn end_7(x: LvalueRef<Const<std_valarray_double_>>) -> *const f64 {
    let x = (x.as_ptr() as *const std_valarray_double_);
    return std_valarray_double_::cpp2rust_data_66(LvalueRef::bind(&raw const (*x)))
        .offset((std_valarray_double_::size(LvalueRef::bind(&raw const (*x)))) as isize);
}
pub unsafe fn end_8(x: LvalueRef<Const<std_valarray_int_>>) -> *const i32 {
    let x = (x.as_ptr() as *const std_valarray_int_);
    return std_valarray_int_::cpp2rust_data_66(LvalueRef::bind(&raw const (*x)))
        .offset((std_valarray_int_::size(LvalueRef::bind(&raw const (*x)))) as isize);
}
pub unsafe fn end_9(x: LvalueRef<Const<std_valarray_bool_>>) -> *const bool {
    let x = (x.as_ptr() as *const std_valarray_bool_);
    return std_valarray_bool_::cpp2rust_data_66(LvalueRef::bind(&raw const (*x)))
        .offset((std_valarray_bool_::size(LvalueRef::bind(&raw const (*x)))) as isize);
}
pub unsafe fn operator_eq_10(
    a: LvalueRef<Const<std_slice>>,
    b: LvalueRef<Const<std_slice>>,
) -> bool {
    let a = (a.as_ptr() as *const std_slice);
    let b = (b.as_ptr() as *const std_slice);
    return (((*a).start_) == ((*b).start_))
        && (((*a).size_) == ((*b).size_))
        && (((*a).stride_) == ((*b).stride_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_slice {
    start_: usize,
    size_: usize,
    stride_: usize,
}
impl std_slice {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut start: usize,
        mut size: usize,
        mut stride: usize,
    ) {
        (&raw mut (*this).start_).write(start);
        (&raw mut (*this).size_).write(size);
        (&raw mut (*this).stride_).write(stride);
    }
    pub unsafe fn start(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_slice);
        return (*this).start_;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_slice);
        return (*this).size_;
    }
    pub unsafe fn stride(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_slice);
        return (*this).stride_;
    }
    pub unsafe fn cpp2rust_index(this: LvalueRef<Const<Self>>, mut i: usize) -> usize {
        let this = (this.as_ptr() as *const std_slice);
        return ((*this).start_).wrapping_add((i).wrapping_mul((*this).stride_));
    }
}
impl Default for std_slice {
    fn default() -> Self {
        unsafe {
            std_slice {
                start_: 0_usize,
                size_: 0_usize,
                stride_: 0_usize,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_cpp2rust_indices {
    size_: usize,
    indices_: *mut usize,
}
impl std_cpp2rust_indices {
    pub unsafe fn constructor_1(this: *mut Self, mut size: usize) {
        (&raw mut (*this).size_).write(size);
        (&raw mut (*this).indices_)
            .write(Box::leak((0..size).map(|_| 0_usize).collect::<Box<[usize]>>()).as_mut_ptr());
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_cpp2rust_indices>>) {
        let other = (other.as_ptr() as *const std_cpp2rust_indices);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).indices_).write(
            Box::leak(
                (0..(*other).size_)
                    .map(|_| 0_usize)
                    .collect::<Box<[usize]>>(),
            )
            .as_mut_ptr(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*(*this).indices_.offset((i) as isize)) =
                        (*(*other).indices_.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_cpp2rust_indices);
        return (*this).size_;
    }
    pub unsafe fn cpp2rust_index(this: LvalueRef<Const<Self>>, mut i: usize) -> usize {
        let this = (this.as_ptr() as *const std_cpp2rust_indices);
        return (*(*this).indices_.offset((i) as isize));
    }
    pub unsafe fn set(this: LvalueRef<Self>, mut i: usize, mut index: usize) {
        let this = (this.as_ptr() as *mut std_cpp2rust_indices);
        (*(*this).indices_.offset((i) as isize)) = index;
    }
}
impl Destructible for std_cpp2rust_indices {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_cpp2rust_indices);
        {
            let __p = (*this).indices_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<usize>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_selection_bool__std_slice_ {
    data_: *mut bool,
    indices_: std_slice,
}
impl std_cpp2rust_selection_bool__std_slice_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
    data_: *mut bool,
    indices_: std_cpp2rust_indices,
}
impl std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_cpp2rust_selection_bool__std_cpp2rust_indices_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_cpp2rust_selection_bool__std_cpp2rust_indices_);
        (&raw mut (*this).data_).write((*_a0).data_);
        std_cpp2rust_indices::constructor_2(
            &raw mut (*this).indices_,
            LvalueRef::bind(&(*_a0).indices_),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_cpp2rust_selection_bool__std_cpp2rust_indices_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_cpp2rust_selection_bool__std_cpp2rust_indices_);
        (&raw mut (*this).data_).write((*_a0).data_);
        std_cpp2rust_indices::constructor_2(
            &raw mut (*this).indices_,
            LvalueRef::bind(&(*_a0).indices_),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_selection_unsigned_long__std_slice_ {
    data_: *mut u64,
    indices_: std_slice,
}
impl std_cpp2rust_selection_unsigned_long__std_slice_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_ {
    data_: *mut u64,
    indices_: std_cpp2rust_indices,
}
impl std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_);
        (&raw mut (*this).data_).write((*_a0).data_);
        std_cpp2rust_indices::constructor_2(
            &raw mut (*this).indices_,
            LvalueRef::bind(&(*_a0).indices_),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_);
        (&raw mut (*this).data_).write((*_a0).data_);
        std_cpp2rust_indices::constructor_2(
            &raw mut (*this).indices_,
            LvalueRef::bind(&(*_a0).indices_),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_selection_double__std_slice_ {
    data_: *mut f64,
    indices_: std_slice,
}
impl std_cpp2rust_selection_double__std_slice_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut data: *mut f64,
        indices: LvalueRef<Const<std_slice>>,
    ) {
        let indices = (indices.as_ptr() as *const std_slice);
        (&raw mut (*this).data_).write(data);
        (&raw mut (*this).indices_).write((*indices));
    }
    pub unsafe fn cpp2rust_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_cpp2rust_selection_double__std_slice_);
        return std_slice::size(LvalueRef::bind(&raw const (*this).indices_));
    }
    pub unsafe fn cpp2rust_at(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<f64> {
        let this = (this.as_ptr() as *const std_cpp2rust_selection_double__std_slice_);
        return LvalueRef::bind(
            &mut (*(*this).data_.offset(
                (std_slice::cpp2rust_index(LvalueRef::bind(&raw const (*this).indices_), i))
                    as isize,
            )),
        );
    }
    pub unsafe fn operator_mul_assign(
        this: LvalueRef<Const<Self>>,
        values: LvalueRef<Const<std_valarray_double_>>,
    ) {
        let this = (this.as_ptr() as *const std_cpp2rust_selection_double__std_slice_);
        let values = (values.as_ptr() as *const std_valarray_double_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (std_slice::size(LvalueRef::bind(&raw const (*this).indices_)))) {
                'for_body: {
                    (*((std_cpp2rust_selection_double__std_slice_::cpp2rust_at(
                        LvalueRef::bind(this),
                        i,
                    ))
                    .as_ptr() as *mut f64)) *= (*((std_valarray_double_::operator_index_22(
                        LvalueRef::bind(&raw const (*values)),
                        i,
                    ))
                    .as_ptr() as *const f64));
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn assign_14(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_cpp2rust_selection_double__std_slice_>>,
    ) {
        let this = (this.as_ptr() as *const std_cpp2rust_selection_double__std_slice_);
        let other = (other.as_ptr() as *const std_cpp2rust_selection_double__std_slice_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (std_slice::size(LvalueRef::bind(&raw const (*this).indices_)))) {
                'for_body: {
                    (*((std_cpp2rust_selection_double__std_slice_::cpp2rust_at(
                        LvalueRef::bind(this),
                        i,
                    ))
                    .as_ptr() as *mut f64)) =
                        (*((std_cpp2rust_selection_double__std_slice_::cpp2rust_at(
                            LvalueRef::bind(&raw const (*other)),
                            i,
                        ))
                        .as_ptr() as *mut f64));
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn fill(this: LvalueRef<Const<Self>>, value: LvalueRef<Const<f64>>) {
        let this = (this.as_ptr() as *const std_cpp2rust_selection_double__std_slice_);
        let value = (value.as_ptr() as *const f64);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (std_slice::size(LvalueRef::bind(&raw const (*this).indices_)))) {
                'for_body: {
                    (*((std_cpp2rust_selection_double__std_slice_::cpp2rust_at(
                        LvalueRef::bind(this),
                        i,
                    ))
                    .as_ptr() as *mut f64)) = (*value);
                }
                i.prefix_inc();
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_cpp2rust_selection_double__std_cpp2rust_indices_ {
    data_: *mut f64,
    indices_: std_cpp2rust_indices,
}
impl std_cpp2rust_selection_double__std_cpp2rust_indices_ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_cpp2rust_selection_double__std_cpp2rust_indices_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_cpp2rust_selection_double__std_cpp2rust_indices_);
        (&raw mut (*this).data_).write((*_a0).data_);
        std_cpp2rust_indices::constructor_2(
            &raw mut (*this).indices_,
            LvalueRef::bind(&(*_a0).indices_),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_cpp2rust_selection_double__std_cpp2rust_indices_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_cpp2rust_selection_double__std_cpp2rust_indices_);
        (&raw mut (*this).data_).write((*_a0).data_);
        std_cpp2rust_indices::constructor_2(
            &raw mut (*this).indices_,
            LvalueRef::bind(&(*_a0).indices_),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_cpp2rust_selection_int__std_cpp2rust_indices_ {
    data_: *mut i32,
    indices_: std_cpp2rust_indices,
}
impl std_cpp2rust_selection_int__std_cpp2rust_indices_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut data: *mut i32,
        indices: LvalueRef<Const<std_cpp2rust_indices>>,
    ) {
        let indices = (indices.as_ptr() as *const std_cpp2rust_indices);
        (&raw mut (*this).data_).write(data);
        std_cpp2rust_indices::constructor_2(&raw mut (*this).indices_, LvalueRef::bind(indices));
    }
    pub unsafe fn cpp2rust_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_cpp2rust_selection_int__std_cpp2rust_indices_);
        return std_cpp2rust_indices::size(LvalueRef::bind(&raw const (*this).indices_));
    }
    pub unsafe fn cpp2rust_at(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_cpp2rust_selection_int__std_cpp2rust_indices_);
        return LvalueRef::bind(
            &mut (*(*this).data_.offset(
                (std_cpp2rust_indices::cpp2rust_index(
                    LvalueRef::bind(&raw const (*this).indices_),
                    i,
                )) as isize,
            )),
        );
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Const<Self>>,
        values: LvalueRef<Const<std_valarray_int_>>,
    ) {
        let this = (this.as_ptr() as *const std_cpp2rust_selection_int__std_cpp2rust_indices_);
        let values = (values.as_ptr() as *const std_valarray_int_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i)
                < (std_cpp2rust_indices::size(LvalueRef::bind(&raw const (*this).indices_))))
            {
                'for_body: {
                    (*((std_cpp2rust_selection_int__std_cpp2rust_indices_::cpp2rust_at(
                        LvalueRef::bind(this),
                        i,
                    ))
                    .as_ptr() as *mut i32)) += (*((std_valarray_int_::operator_index_22(
                        LvalueRef::bind(&raw const (*values)),
                        i,
                    ))
                    .as_ptr() as *const i32));
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn fill(this: LvalueRef<Const<Self>>, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr() as *const std_cpp2rust_selection_int__std_cpp2rust_indices_);
        let value = (value.as_ptr() as *const i32);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i)
                < (std_cpp2rust_indices::size(LvalueRef::bind(&raw const (*this).indices_))))
            {
                'for_body: {
                    (*((std_cpp2rust_selection_int__std_cpp2rust_indices_::cpp2rust_at(
                        LvalueRef::bind(this),
                        i,
                    ))
                    .as_ptr() as *mut i32)) = (*value);
                }
                i.prefix_inc();
            }
        }
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_cpp2rust_selection_int__std_cpp2rust_indices_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_cpp2rust_selection_int__std_cpp2rust_indices_);
        (&raw mut (*this).data_).write((*_a0).data_);
        std_cpp2rust_indices::constructor_2(
            &raw mut (*this).indices_,
            LvalueRef::bind(&(*_a0).indices_),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_cpp2rust_selection_int__std_cpp2rust_indices_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_cpp2rust_selection_int__std_cpp2rust_indices_);
        (&raw mut (*this).data_).write((*_a0).data_);
        std_cpp2rust_indices::constructor_2(
            &raw mut (*this).indices_,
            LvalueRef::bind(&(*_a0).indices_),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_selection_int__std_slice_ {
    data_: *mut i32,
    indices_: std_slice,
}
impl std_cpp2rust_selection_int__std_slice_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std_slice_array_bool_ {
    pub __base: std_cpp2rust_selection_bool__std_slice_,
}
impl Upcast<std_cpp2rust_selection_bool__std_slice_> for std_slice_array_bool_ {
    unsafe fn upcast(
        __p: *mut std_slice_array_bool_,
    ) -> *mut std_cpp2rust_selection_bool__std_slice_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_bool__std_slice_)
    }
}
impl Downcast<std_slice_array_bool_> for std_cpp2rust_selection_bool__std_slice_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_bool__std_slice_,
    ) -> *mut std_slice_array_bool_ {
        (derived_ptr!(__p, std_slice_array_bool_, __base) as *mut std_slice_array_bool_)
    }
}
impl std_slice_array_bool_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std_slice_array_unsigned_long_ {
    pub __base: std_cpp2rust_selection_unsigned_long__std_slice_,
}
impl Upcast<std_cpp2rust_selection_unsigned_long__std_slice_> for std_slice_array_unsigned_long_ {
    unsafe fn upcast(
        __p: *mut std_slice_array_unsigned_long_,
    ) -> *mut std_cpp2rust_selection_unsigned_long__std_slice_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_unsigned_long__std_slice_)
    }
}
impl Downcast<std_slice_array_unsigned_long_> for std_cpp2rust_selection_unsigned_long__std_slice_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_unsigned_long__std_slice_,
    ) -> *mut std_slice_array_unsigned_long_ {
        (derived_ptr!(__p, std_slice_array_unsigned_long_, __base)
            as *mut std_slice_array_unsigned_long_)
    }
}
impl std_slice_array_unsigned_long_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std_slice_array_double_ {
    pub __base: std_cpp2rust_selection_double__std_slice_,
}
impl Upcast<std_cpp2rust_selection_double__std_slice_> for std_slice_array_double_ {
    unsafe fn upcast(
        __p: *mut std_slice_array_double_,
    ) -> *mut std_cpp2rust_selection_double__std_slice_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_double__std_slice_)
    }
}
impl Downcast<std_slice_array_double_> for std_cpp2rust_selection_double__std_slice_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_double__std_slice_,
    ) -> *mut std_slice_array_double_ {
        (derived_ptr!(__p, std_slice_array_double_, __base) as *mut std_slice_array_double_)
    }
}
impl std_slice_array_double_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut data: *mut f64,
        indices: LvalueRef<Const<std_slice>>,
    ) {
        let indices = (indices.as_ptr() as *const std_slice);
        std_cpp2rust_selection_double__std_slice_::constructor_1(
            &raw mut (*this).__base,
            data,
            LvalueRef::bind(indices),
        );
    }
    pub unsafe fn operator_assign_4(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_slice_array_double_>>,
    ) -> LvalueRef<std_slice_array_double_> {
        let this = (this.as_ptr() as *mut std_slice_array_double_);
        let other = (other.as_ptr() as *const std_slice_array_double_);
        std_cpp2rust_selection_double__std_slice_::assign_14(
            LvalueRef::bind(&raw const (*this).__base),
            LvalueRef::bind(&(*other).__base),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_6(this: LvalueRef<Const<Self>>, value: LvalueRef<Const<f64>>) {
        let this = (this.as_ptr() as *const std_slice_array_double_);
        let value = (value.as_ptr() as *const f64);
        std_cpp2rust_selection_double__std_slice_::fill(
            LvalueRef::bind(&raw const (*this).__base),
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std_slice_array_int_ {
    pub __base: std_cpp2rust_selection_int__std_slice_,
}
impl Upcast<std_cpp2rust_selection_int__std_slice_> for std_slice_array_int_ {
    unsafe fn upcast(
        __p: *mut std_slice_array_int_,
    ) -> *mut std_cpp2rust_selection_int__std_slice_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_int__std_slice_)
    }
}
impl Downcast<std_slice_array_int_> for std_cpp2rust_selection_int__std_slice_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_int__std_slice_,
    ) -> *mut std_slice_array_int_ {
        (derived_ptr!(__p, std_slice_array_int_, __base) as *mut std_slice_array_int_)
    }
}
impl std_slice_array_int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_gslice_array_bool_ {
    pub __base: std_cpp2rust_selection_bool__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_bool__std_cpp2rust_indices_> for std_gslice_array_bool_ {
    unsafe fn upcast(
        __p: *mut std_gslice_array_bool_,
    ) -> *mut std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_bool__std_cpp2rust_indices_)
    }
}
impl Downcast<std_gslice_array_bool_> for std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_bool__std_cpp2rust_indices_,
    ) -> *mut std_gslice_array_bool_ {
        (derived_ptr!(__p, std_gslice_array_bool_, __base) as *mut std_gslice_array_bool_)
    }
}
impl std_gslice_array_bool_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_gslice_array_bool_>>) {
        let _a0 = (_a0.as_ptr() as *const std_gslice_array_bool_);
        std_cpp2rust_selection_bool__std_cpp2rust_indices_::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_gslice_array_unsigned_long_ {
    pub __base: std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>
    for std_gslice_array_unsigned_long_
{
    unsafe fn upcast(
        __p: *mut std_gslice_array_unsigned_long_,
    ) -> *mut std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_)
    }
}
impl Downcast<std_gslice_array_unsigned_long_>
    for std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_
{
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_,
    ) -> *mut std_gslice_array_unsigned_long_ {
        (derived_ptr!(__p, std_gslice_array_unsigned_long_, __base)
            as *mut std_gslice_array_unsigned_long_)
    }
}
impl std_gslice_array_unsigned_long_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_gslice_array_unsigned_long_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_gslice_array_unsigned_long_);
        std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_gslice_array_double_ {
    pub __base: std_cpp2rust_selection_double__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_double__std_cpp2rust_indices_> for std_gslice_array_double_ {
    unsafe fn upcast(
        __p: *mut std_gslice_array_double_,
    ) -> *mut std_cpp2rust_selection_double__std_cpp2rust_indices_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_double__std_cpp2rust_indices_)
    }
}
impl Downcast<std_gslice_array_double_> for std_cpp2rust_selection_double__std_cpp2rust_indices_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_double__std_cpp2rust_indices_,
    ) -> *mut std_gslice_array_double_ {
        (derived_ptr!(__p, std_gslice_array_double_, __base) as *mut std_gslice_array_double_)
    }
}
impl std_gslice_array_double_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_gslice_array_double_>>) {
        let _a0 = (_a0.as_ptr() as *const std_gslice_array_double_);
        std_cpp2rust_selection_double__std_cpp2rust_indices_::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_gslice_array_int_ {
    pub __base: std_cpp2rust_selection_int__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_int__std_cpp2rust_indices_> for std_gslice_array_int_ {
    unsafe fn upcast(
        __p: *mut std_gslice_array_int_,
    ) -> *mut std_cpp2rust_selection_int__std_cpp2rust_indices_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_int__std_cpp2rust_indices_)
    }
}
impl Downcast<std_gslice_array_int_> for std_cpp2rust_selection_int__std_cpp2rust_indices_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_int__std_cpp2rust_indices_,
    ) -> *mut std_gslice_array_int_ {
        (derived_ptr!(__p, std_gslice_array_int_, __base) as *mut std_gslice_array_int_)
    }
}
impl std_gslice_array_int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut data: *mut i32,
        indices: LvalueRef<Const<std_cpp2rust_indices>>,
    ) {
        let indices = (indices.as_ptr() as *const std_cpp2rust_indices);
        std_cpp2rust_selection_int__std_cpp2rust_indices_::constructor_1(
            &raw mut (*this).__base,
            data,
            LvalueRef::bind(indices),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_gslice_array_int_>>) {
        let _a0 = (_a0.as_ptr() as *const std_gslice_array_int_);
        std_cpp2rust_selection_int__std_cpp2rust_indices_::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
    pub unsafe fn operator_assign_6(this: LvalueRef<Const<Self>>, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr() as *const std_gslice_array_int_);
        let value = (value.as_ptr() as *const i32);
        std_cpp2rust_selection_int__std_cpp2rust_indices_::fill(
            LvalueRef::bind(&raw const (*this).__base),
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_mask_array_bool_ {
    pub __base: std_cpp2rust_selection_bool__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_bool__std_cpp2rust_indices_> for std_mask_array_bool_ {
    unsafe fn upcast(
        __p: *mut std_mask_array_bool_,
    ) -> *mut std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_bool__std_cpp2rust_indices_)
    }
}
impl Downcast<std_mask_array_bool_> for std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_bool__std_cpp2rust_indices_,
    ) -> *mut std_mask_array_bool_ {
        (derived_ptr!(__p, std_mask_array_bool_, __base) as *mut std_mask_array_bool_)
    }
}
impl std_mask_array_bool_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_mask_array_bool_>>) {
        let _a0 = (_a0.as_ptr() as *const std_mask_array_bool_);
        std_cpp2rust_selection_bool__std_cpp2rust_indices_::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_mask_array_unsigned_long_ {
    pub __base: std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>
    for std_mask_array_unsigned_long_
{
    unsafe fn upcast(
        __p: *mut std_mask_array_unsigned_long_,
    ) -> *mut std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_)
    }
}
impl Downcast<std_mask_array_unsigned_long_>
    for std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_
{
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_,
    ) -> *mut std_mask_array_unsigned_long_ {
        (derived_ptr!(__p, std_mask_array_unsigned_long_, __base)
            as *mut std_mask_array_unsigned_long_)
    }
}
impl std_mask_array_unsigned_long_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_mask_array_unsigned_long_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_mask_array_unsigned_long_);
        std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_mask_array_double_ {
    pub __base: std_cpp2rust_selection_double__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_double__std_cpp2rust_indices_> for std_mask_array_double_ {
    unsafe fn upcast(
        __p: *mut std_mask_array_double_,
    ) -> *mut std_cpp2rust_selection_double__std_cpp2rust_indices_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_double__std_cpp2rust_indices_)
    }
}
impl Downcast<std_mask_array_double_> for std_cpp2rust_selection_double__std_cpp2rust_indices_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_double__std_cpp2rust_indices_,
    ) -> *mut std_mask_array_double_ {
        (derived_ptr!(__p, std_mask_array_double_, __base) as *mut std_mask_array_double_)
    }
}
impl std_mask_array_double_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_mask_array_double_>>) {
        let _a0 = (_a0.as_ptr() as *const std_mask_array_double_);
        std_cpp2rust_selection_double__std_cpp2rust_indices_::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_mask_array_int_ {
    pub __base: std_cpp2rust_selection_int__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_int__std_cpp2rust_indices_> for std_mask_array_int_ {
    unsafe fn upcast(
        __p: *mut std_mask_array_int_,
    ) -> *mut std_cpp2rust_selection_int__std_cpp2rust_indices_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_int__std_cpp2rust_indices_)
    }
}
impl Downcast<std_mask_array_int_> for std_cpp2rust_selection_int__std_cpp2rust_indices_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_int__std_cpp2rust_indices_,
    ) -> *mut std_mask_array_int_ {
        (derived_ptr!(__p, std_mask_array_int_, __base) as *mut std_mask_array_int_)
    }
}
impl std_mask_array_int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut data: *mut i32,
        indices: LvalueRef<Const<std_cpp2rust_indices>>,
    ) {
        let indices = (indices.as_ptr() as *const std_cpp2rust_indices);
        std_cpp2rust_selection_int__std_cpp2rust_indices_::constructor_1(
            &raw mut (*this).__base,
            data,
            LvalueRef::bind(indices),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_mask_array_int_>>) {
        let _a0 = (_a0.as_ptr() as *const std_mask_array_int_);
        std_cpp2rust_selection_int__std_cpp2rust_indices_::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
    pub unsafe fn operator_assign_6(this: LvalueRef<Const<Self>>, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr() as *const std_mask_array_int_);
        let value = (value.as_ptr() as *const i32);
        std_cpp2rust_selection_int__std_cpp2rust_indices_::fill(
            LvalueRef::bind(&raw const (*this).__base),
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_indirect_array_bool_ {
    pub __base: std_cpp2rust_selection_bool__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_bool__std_cpp2rust_indices_> for std_indirect_array_bool_ {
    unsafe fn upcast(
        __p: *mut std_indirect_array_bool_,
    ) -> *mut std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_bool__std_cpp2rust_indices_)
    }
}
impl Downcast<std_indirect_array_bool_> for std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_bool__std_cpp2rust_indices_,
    ) -> *mut std_indirect_array_bool_ {
        (derived_ptr!(__p, std_indirect_array_bool_, __base) as *mut std_indirect_array_bool_)
    }
}
impl std_indirect_array_bool_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_indirect_array_bool_>>) {
        let _a0 = (_a0.as_ptr() as *const std_indirect_array_bool_);
        std_cpp2rust_selection_bool__std_cpp2rust_indices_::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_indirect_array_unsigned_long_ {
    pub __base: std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>
    for std_indirect_array_unsigned_long_
{
    unsafe fn upcast(
        __p: *mut std_indirect_array_unsigned_long_,
    ) -> *mut std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_)
    }
}
impl Downcast<std_indirect_array_unsigned_long_>
    for std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_
{
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_,
    ) -> *mut std_indirect_array_unsigned_long_ {
        (derived_ptr!(__p, std_indirect_array_unsigned_long_, __base)
            as *mut std_indirect_array_unsigned_long_)
    }
}
impl std_indirect_array_unsigned_long_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_indirect_array_unsigned_long_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_indirect_array_unsigned_long_);
        std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_indirect_array_double_ {
    pub __base: std_cpp2rust_selection_double__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_double__std_cpp2rust_indices_> for std_indirect_array_double_ {
    unsafe fn upcast(
        __p: *mut std_indirect_array_double_,
    ) -> *mut std_cpp2rust_selection_double__std_cpp2rust_indices_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_double__std_cpp2rust_indices_)
    }
}
impl Downcast<std_indirect_array_double_> for std_cpp2rust_selection_double__std_cpp2rust_indices_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_double__std_cpp2rust_indices_,
    ) -> *mut std_indirect_array_double_ {
        (derived_ptr!(__p, std_indirect_array_double_, __base) as *mut std_indirect_array_double_)
    }
}
impl std_indirect_array_double_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_indirect_array_double_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_indirect_array_double_);
        std_cpp2rust_selection_double__std_cpp2rust_indices_::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_indirect_array_int_ {
    pub __base: std_cpp2rust_selection_int__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_int__std_cpp2rust_indices_> for std_indirect_array_int_ {
    unsafe fn upcast(
        __p: *mut std_indirect_array_int_,
    ) -> *mut std_cpp2rust_selection_int__std_cpp2rust_indices_ {
        (base_ptr!(__p, __base) as *mut std_cpp2rust_selection_int__std_cpp2rust_indices_)
    }
}
impl Downcast<std_indirect_array_int_> for std_cpp2rust_selection_int__std_cpp2rust_indices_ {
    unsafe fn downcast(
        __p: *mut std_cpp2rust_selection_int__std_cpp2rust_indices_,
    ) -> *mut std_indirect_array_int_ {
        (derived_ptr!(__p, std_indirect_array_int_, __base) as *mut std_indirect_array_int_)
    }
}
impl std_indirect_array_int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut data: *mut i32,
        indices: LvalueRef<Const<std_cpp2rust_indices>>,
    ) {
        let indices = (indices.as_ptr() as *const std_cpp2rust_indices);
        std_cpp2rust_selection_int__std_cpp2rust_indices_::constructor_1(
            &raw mut (*this).__base,
            data,
            LvalueRef::bind(indices),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_indirect_array_int_>>) {
        let _a0 = (_a0.as_ptr() as *const std_indirect_array_int_);
        std_cpp2rust_selection_int__std_cpp2rust_indices_::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_gslice {
    start_: usize,
    sizes_: std_valarray_unsigned_long_,
    strides_: std_valarray_unsigned_long_,
}
impl std_gslice {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut start: usize,
        sizes: LvalueRef<Const<std_valarray_unsigned_long_>>,
        strides: LvalueRef<Const<std_valarray_unsigned_long_>>,
    ) {
        let sizes = (sizes.as_ptr() as *const std_valarray_unsigned_long_);
        let strides = (strides.as_ptr() as *const std_valarray_unsigned_long_);
        (&raw mut (*this).start_).write(start);
        std_valarray_unsigned_long_::constructor_5(&raw mut (*this).sizes_, LvalueRef::bind(sizes));
        std_valarray_unsigned_long_::constructor_5(
            &raw mut (*this).strides_,
            LvalueRef::bind(strides),
        );
    }
    pub unsafe fn start(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_gslice);
        return (*this).start_;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>, __return: *mut std_valarray_unsigned_long_) {
        let this = (this.as_ptr() as *const std_gslice);
        std_valarray_unsigned_long_::constructor_5(__return, LvalueRef::bind(&(*this).sizes_));
        return;
    }
    pub unsafe fn stride(this: LvalueRef<Const<Self>>, __return: *mut std_valarray_unsigned_long_) {
        let this = (this.as_ptr() as *const std_gslice);
        std_valarray_unsigned_long_::constructor_5(__return, LvalueRef::bind(&(*this).strides_));
        return;
    }
    pub unsafe fn cpp2rust_get_indices(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_cpp2rust_indices,
    ) {
        let this = (this.as_ptr() as *const std_gslice);
        let mut size: usize =
            (if ((std_valarray_unsigned_long_::size(LvalueRef::bind(&raw const (*this).sizes_)))
                == (0_usize))
            {
                0
            } else {
                1
            } as usize);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i)
                < (std_valarray_unsigned_long_::size(LvalueRef::bind(&raw const (*this).sizes_))))
            {
                'for_body: {
                    size = ((size as u64).wrapping_mul(
                        (*((std_valarray_unsigned_long_::operator_index_22(
                            LvalueRef::bind(&raw const (*this).sizes_),
                            i,
                        ))
                        .as_ptr() as *const u64)),
                    )) as usize;
                }
                i.prefix_inc();
            }
        }
        object!(result, std_cpp2rust_indices::constructor_1(size));
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (size)) {
                'for_body: {
                    let mut index: usize = (*this).start_;
                    let mut rest: usize = i;
                    {
                        let mut j: usize = std_valarray_unsigned_long_::size(LvalueRef::bind(
                            &raw const (*this).sizes_,
                        ));
                        'loop_: while ((j) > (0_usize)) {
                            'for_body: {
                                index = ((index as u64).wrapping_add(
                                    ((rest as u64).wrapping_rem(
                                        (*((std_valarray_unsigned_long_::operator_index_22(
                                            LvalueRef::bind(&raw const (*this).sizes_),
                                            (j).wrapping_sub(1_usize),
                                        ))
                                        .as_ptr()
                                            as *const u64)),
                                    ))
                                    .wrapping_mul(
                                        (*((std_valarray_unsigned_long_::operator_index_22(
                                            LvalueRef::bind(&raw const (*this).strides_),
                                            (j).wrapping_sub(1_usize),
                                        ))
                                        .as_ptr()
                                            as *const u64)),
                                    ),
                                )) as usize;
                                rest = ((rest as u64).wrapping_div(
                                    (*((std_valarray_unsigned_long_::operator_index_22(
                                        LvalueRef::bind(&raw const (*this).sizes_),
                                        (j).wrapping_sub(1_usize),
                                    ))
                                    .as_ptr()
                                        as *const u64)),
                                )) as usize;
                            }
                            j.prefix_dec();
                        }
                    }
                    std_cpp2rust_indices::set(LvalueRef::bind(&raw mut result), i, index);
                }
                i.prefix_inc();
            }
        }
        std_cpp2rust_indices::constructor_2(__return, LvalueRef::bind(&result));
        return;
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_gslice>>) {
        let _a0 = (_a0.as_ptr() as *const std_gslice);
        (&raw mut (*this).start_).write((*_a0).start_);
        std_valarray_unsigned_long_::constructor_5(
            &raw mut (*this).sizes_,
            LvalueRef::bind(&(*_a0).sizes_),
        );
        std_valarray_unsigned_long_::constructor_5(
            &raw mut (*this).strides_,
            LvalueRef::bind(&(*_a0).strides_),
        );
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_gslice>) {
        let _a0 = (_a0.as_ptr() as *mut std_gslice);
        (&raw mut (*this).start_).write((*_a0).start_);
        std_valarray_unsigned_long_::constructor_6(
            &raw mut (*this).sizes_,
            RvalueRef::bind(&mut (*_a0).sizes_),
        );
        std_valarray_unsigned_long_::constructor_6(
            &raw mut (*this).strides_,
            RvalueRef::bind(&mut (*_a0).strides_),
        );
    }
}
impl Default for std_gslice {
    fn default() -> Self {
        unsafe {
            std_gslice {
                start_: 0_usize,
                sizes_: <std_valarray_unsigned_long_>::default(),
                strides_: <std_valarray_unsigned_long_>::default(),
            }
        }
    }
}
pub unsafe fn operator_mul_11(
    __return: *mut std_valarray_double_,
    a: LvalueRef<Const<std_valarray_double_>>,
    b: LvalueRef<Const<std_valarray_double_>>,
) {
    let a = (a.as_ptr() as *const std_valarray_double_);
    let b = (b.as_ptr() as *const std_valarray_double_);
    object!(
        result,
        std_valarray_double_::constructor_2(std_valarray_double_::size(LvalueRef::bind(
            &raw const (*a)
        ),))
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_double_::size(LvalueRef::bind(&raw const (*a))))) {
            'for_body: {
                (*((std_valarray_double_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut f64)) = ((*((std_valarray_double_::operator_index_22(
                    LvalueRef::bind(&raw const (*a)),
                    i,
                ))
                .as_ptr() as *const f64))
                    * (*((std_valarray_double_::operator_index_22(
                        LvalueRef::bind(&raw const (*b)),
                        i,
                    ))
                    .as_ptr() as *const f64)));
            }
            i.prefix_inc();
        }
    }
    std_valarray_double_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn operator_rem_12(
    __return: *mut std_valarray_int_,
    a: LvalueRef<Const<std_valarray_int_>>,
    b: LvalueRef<Const<i32>>,
) {
    let a = (a.as_ptr() as *const std_valarray_int_);
    let b = (b.as_ptr() as *const i32);
    object!(
        result,
        std_valarray_int_::constructor_2(
            std_valarray_int_::size(LvalueRef::bind(&raw const (*a)),)
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_int_::size(LvalueRef::bind(&raw const (*a))))) {
            'for_body: {
                (*((std_valarray_int_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut i32)) =
                    ((*((std_valarray_int_::operator_index_22(LvalueRef::bind(&raw const (*a)), i))
                        .as_ptr() as *const i32))
                        % (*b));
            }
            i.prefix_inc();
        }
    }
    std_valarray_int_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn operator_add_13(
    __return: *mut std_valarray_double_,
    a: LvalueRef<Const<std_valarray_double_>>,
    b: LvalueRef<Const<std_valarray_double_>>,
) {
    let a = (a.as_ptr() as *const std_valarray_double_);
    let b = (b.as_ptr() as *const std_valarray_double_);
    object!(
        result,
        std_valarray_double_::constructor_2(std_valarray_double_::size(LvalueRef::bind(
            &raw const (*a)
        ),))
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_double_::size(LvalueRef::bind(&raw const (*a))))) {
            'for_body: {
                (*((std_valarray_double_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut f64)) = ((*((std_valarray_double_::operator_index_22(
                    LvalueRef::bind(&raw const (*a)),
                    i,
                ))
                .as_ptr() as *const f64))
                    + (*((std_valarray_double_::operator_index_22(
                        LvalueRef::bind(&raw const (*b)),
                        i,
                    ))
                    .as_ptr() as *const f64)));
            }
            i.prefix_inc();
        }
    }
    std_valarray_double_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn operator_add_14(
    __return: *mut std_valarray_int_,
    a: LvalueRef<Const<std_valarray_int_>>,
    b: LvalueRef<Const<i32>>,
) {
    let a = (a.as_ptr() as *const std_valarray_int_);
    let b = (b.as_ptr() as *const i32);
    object!(
        result,
        std_valarray_int_::constructor_2(
            std_valarray_int_::size(LvalueRef::bind(&raw const (*a)),)
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_int_::size(LvalueRef::bind(&raw const (*a))))) {
            'for_body: {
                (*((std_valarray_int_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut i32)) =
                    ((*((std_valarray_int_::operator_index_22(LvalueRef::bind(&raw const (*a)), i))
                        .as_ptr() as *const i32))
                        + (*b));
            }
            i.prefix_inc();
        }
    }
    std_valarray_int_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn operator_sub_15(
    __return: *mut std_valarray_int_,
    a: LvalueRef<Const<std_valarray_int_>>,
    b: LvalueRef<Const<std_valarray_int_>>,
) {
    let a = (a.as_ptr() as *const std_valarray_int_);
    let b = (b.as_ptr() as *const std_valarray_int_);
    object!(
        result,
        std_valarray_int_::constructor_2(
            std_valarray_int_::size(LvalueRef::bind(&raw const (*a)),)
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_int_::size(LvalueRef::bind(&raw const (*a))))) {
            'for_body: {
                (*((std_valarray_int_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut i32)) =
                    ((*((std_valarray_int_::operator_index_22(LvalueRef::bind(&raw const (*a)), i))
                        .as_ptr() as *const i32))
                        - (*((std_valarray_int_::operator_index_22(
                            LvalueRef::bind(&raw const (*b)),
                            i,
                        ))
                        .as_ptr() as *const i32)));
            }
            i.prefix_inc();
        }
    }
    std_valarray_int_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn operator_sub_16(
    __return: *mut std_valarray_double_,
    a: LvalueRef<Const<f64>>,
    b: LvalueRef<Const<std_valarray_double_>>,
) {
    let a = (a.as_ptr() as *const f64);
    let b = (b.as_ptr() as *const std_valarray_double_);
    object!(
        result,
        std_valarray_double_::constructor_2(std_valarray_double_::size(LvalueRef::bind(
            &raw const (*b)
        ),))
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_double_::size(LvalueRef::bind(&raw const (*b))))) {
            'for_body: {
                (*((std_valarray_double_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut f64)) = ((*a)
                    - (*((std_valarray_double_::operator_index_22(
                        LvalueRef::bind(&raw const (*b)),
                        i,
                    ))
                    .as_ptr() as *const f64)));
            }
            i.prefix_inc();
        }
    }
    std_valarray_double_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn operator_shl_17(
    __return: *mut std_valarray_int_,
    a: LvalueRef<Const<std_valarray_int_>>,
    b: LvalueRef<Const<i32>>,
) {
    let a = (a.as_ptr() as *const std_valarray_int_);
    let b = (b.as_ptr() as *const i32);
    object!(
        result,
        std_valarray_int_::constructor_2(
            std_valarray_int_::size(LvalueRef::bind(&raw const (*a)),)
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_int_::size(LvalueRef::bind(&raw const (*a))))) {
            'for_body: {
                (*((std_valarray_int_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut i32)) =
                    ((*((std_valarray_int_::operator_index_22(LvalueRef::bind(&raw const (*a)), i))
                        .as_ptr() as *const i32))
                        << (*b));
            }
            i.prefix_inc();
        }
    }
    std_valarray_int_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn operator_eq_18(
    __return: *mut std_valarray_bool_,
    a: LvalueRef<Const<std_valarray_int_>>,
    b: LvalueRef<Const<std_valarray_int_>>,
) {
    let a = (a.as_ptr() as *const std_valarray_int_);
    let b = (b.as_ptr() as *const std_valarray_int_);
    object!(
        result,
        std_valarray_bool_::constructor_2(std_valarray_int_::size(LvalueRef::bind(
            &raw const (*a)
        ),))
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_int_::size(LvalueRef::bind(&raw const (*a))))) {
            'for_body: {
                (*((std_valarray_bool_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut bool)) =
                    ((*((std_valarray_int_::operator_index_22(LvalueRef::bind(&raw const (*a)), i))
                        .as_ptr() as *const i32))
                        == (*((std_valarray_int_::operator_index_22(
                            LvalueRef::bind(&raw const (*b)),
                            i,
                        ))
                        .as_ptr() as *const i32)));
            }
            i.prefix_inc();
        }
    }
    std_valarray_bool_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn operator_eq_19(
    __return: *mut std_valarray_bool_,
    a: LvalueRef<Const<std_valarray_double_>>,
    b: LvalueRef<Const<std_valarray_double_>>,
) {
    let a = (a.as_ptr() as *const std_valarray_double_);
    let b = (b.as_ptr() as *const std_valarray_double_);
    object!(
        result,
        std_valarray_bool_::constructor_2(std_valarray_double_::size(LvalueRef::bind(
            &raw const (*a)
        ),))
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_double_::size(LvalueRef::bind(&raw const (*a))))) {
            'for_body: {
                (*((std_valarray_bool_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut bool)) = ((*((std_valarray_double_::operator_index_22(
                    LvalueRef::bind(&raw const (*a)),
                    i,
                ))
                .as_ptr() as *const f64))
                    == (*((std_valarray_double_::operator_index_22(
                        LvalueRef::bind(&raw const (*b)),
                        i,
                    ))
                    .as_ptr() as *const f64)));
            }
            i.prefix_inc();
        }
    }
    std_valarray_bool_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn operator_ne_20(
    __return: *mut std_valarray_bool_,
    a: LvalueRef<Const<std_valarray_double_>>,
    b: LvalueRef<Const<std_valarray_double_>>,
) {
    let a = (a.as_ptr() as *const std_valarray_double_);
    let b = (b.as_ptr() as *const std_valarray_double_);
    object!(
        result,
        std_valarray_bool_::constructor_2(std_valarray_double_::size(LvalueRef::bind(
            &raw const (*a)
        ),))
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_double_::size(LvalueRef::bind(&raw const (*a))))) {
            'for_body: {
                (*((std_valarray_bool_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut bool)) = ((*((std_valarray_double_::operator_index_22(
                    LvalueRef::bind(&raw const (*a)),
                    i,
                ))
                .as_ptr() as *const f64))
                    != (*((std_valarray_double_::operator_index_22(
                        LvalueRef::bind(&raw const (*b)),
                        i,
                    ))
                    .as_ptr() as *const f64)));
            }
            i.prefix_inc();
        }
    }
    std_valarray_bool_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn operator_gt_21(
    __return: *mut std_valarray_bool_,
    a: LvalueRef<Const<std_valarray_int_>>,
    b: LvalueRef<Const<i32>>,
) {
    let a = (a.as_ptr() as *const std_valarray_int_);
    let b = (b.as_ptr() as *const i32);
    object!(
        result,
        std_valarray_bool_::constructor_2(std_valarray_int_::size(LvalueRef::bind(
            &raw const (*a)
        ),))
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_int_::size(LvalueRef::bind(&raw const (*a))))) {
            'for_body: {
                (*((std_valarray_bool_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut bool)) =
                    ((*((std_valarray_int_::operator_index_22(LvalueRef::bind(&raw const (*a)), i))
                        .as_ptr() as *const i32))
                        > (*b));
            }
            i.prefix_inc();
        }
    }
    std_valarray_bool_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn abs_22(
    __return: *mut std_valarray_double_,
    x: LvalueRef<Const<std_valarray_double_>>,
) {
    let x = (x.as_ptr() as *const std_valarray_double_);
    object!(
        result,
        std_valarray_double_::constructor_2(std_valarray_double_::size(LvalueRef::bind(
            &raw const (*x)
        ),))
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_double_::size(LvalueRef::bind(&raw const (*x))))) {
            'for_body: {
                (*((std_valarray_double_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut f64)) = (*((std_valarray_double_::operator_index_22(
                    LvalueRef::bind(&raw const (*x)),
                    i,
                ))
                .as_ptr() as *const f64))
                    .abs();
            }
            i.prefix_inc();
        }
    }
    std_valarray_double_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn sqrt_23(
    __return: *mut std_valarray_double_,
    x: LvalueRef<Const<std_valarray_double_>>,
) {
    let x = (x.as_ptr() as *const std_valarray_double_);
    object!(
        result,
        std_valarray_double_::constructor_2(std_valarray_double_::size(LvalueRef::bind(
            &raw const (*x)
        ),))
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_double_::size(LvalueRef::bind(&raw const (*x))))) {
            'for_body: {
                (*((std_valarray_double_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut f64)) = (*((std_valarray_double_::operator_index_22(
                    LvalueRef::bind(&raw const (*x)),
                    i,
                ))
                .as_ptr() as *const f64))
                    .sqrt();
            }
            i.prefix_inc();
        }
    }
    std_valarray_double_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn pow_24(
    __return: *mut std_valarray_double_,
    a: LvalueRef<Const<std_valarray_double_>>,
    b: LvalueRef<Const<f64>>,
) {
    let a = (a.as_ptr() as *const std_valarray_double_);
    let b = (b.as_ptr() as *const f64);
    object!(
        result,
        std_valarray_double_::constructor_2(std_valarray_double_::size(LvalueRef::bind(
            &raw const (*a)
        ),))
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (std_valarray_double_::size(LvalueRef::bind(&raw const (*a))))) {
            'for_body: {
                (*((std_valarray_double_::operator_index_21(LvalueRef::bind(&raw mut result), i))
                    .as_ptr() as *mut f64)) = (*((std_valarray_double_::operator_index_22(
                    LvalueRef::bind(&raw const (*a)),
                    i,
                ))
                .as_ptr() as *const f64))
                    .powf((*b));
            }
            i.prefix_inc();
        }
    }
    std_valarray_double_::constructor_6(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn swap_25(a: LvalueRef<std_valarray_double_>, b: LvalueRef<std_valarray_double_>) {
    let a = (a.as_ptr() as *mut std_valarray_double_);
    let b = (b.as_ptr() as *mut std_valarray_double_);
    std_valarray_double_::swap(LvalueRef::bind(&raw mut (*a)), LvalueRef::bind(b));
}
pub unsafe fn show_26(mut n: *const libc::c_char, v: LvalueRef<Const<std_valarray_double_>>) {
    let v = (v.as_ptr() as *const std_valarray_double_);
    {
        (*libcc2rs::cout_unsafe())
            .put_str(::std::ffi::CStr::from_ptr((n) as *const libc::c_char).to_bytes());
    };
    {
        let mut __begin0: *const f64 = begin_3(LvalueRef::bind(v));
        let mut __end0: *const f64 = end_7(LvalueRef::bind(v));
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut x: f64 = (*__begin0);
            {
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((x));
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
}
pub unsafe fn show_27(mut n: *const libc::c_char, v: LvalueRef<Const<std_valarray_int_>>) {
    let v = (v.as_ptr() as *const std_valarray_int_);
    {
        (*libcc2rs::cout_unsafe())
            .put_str(::std::ffi::CStr::from_ptr((n) as *const libc::c_char).to_bytes());
    };
    {
        let mut __begin0: *const i32 = begin_4(LvalueRef::bind(v));
        let mut __end0: *const i32 = end_8(LvalueRef::bind(v));
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*__begin0);
            {
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((x));
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
}
pub unsafe fn show_28(mut n: *const libc::c_char, v: LvalueRef<Const<std_valarray_bool_>>) {
    let v = (v.as_ptr() as *const std_valarray_bool_);
    {
        (*libcc2rs::cout_unsafe())
            .put_str(::std::ffi::CStr::from_ptr((n) as *const libc::c_char).to_bytes());
    };
    {
        let mut __begin0: *const bool = begin_5(LvalueRef::bind(v));
        let mut __end0: *const bool = end_9(LvalueRef::bind(v));
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut x: bool = (*__begin0);
            {
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((x));
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
}
pub unsafe fn cube_29(mut x: f64) -> f64 {
    return (((x) * (x)) * (x));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Matrix {
    r_: usize,
    c_: usize,
    d_: std_valarray_double_,
}
impl Matrix {
    pub unsafe fn constructor_1(this: *mut Self, mut r: usize, mut c: usize) {
        (&raw mut (*this).r_).write(r);
        (&raw mut (*this).c_).write(c);
        std_valarray_double_::constructor_2(&raw mut (*this).d_, (r).wrapping_mul(c));
        ({
            let _first: *mut f64 = begin_2(LvalueRef::bind(&mut (*this).d_));
            let _last: *mut f64 = end_6(LvalueRef::bind(&mut (*this).d_));
            iota_30(_first, _last, 1_f64)
        });
    }
    pub unsafe fn row(this: LvalueRef<Self>, mut i: usize) -> std_slice_array_double_ {
        let this = (this.as_ptr() as *mut Matrix);
        return ({
            let _indices: std_slice = {
                let mut __v: std_slice = ZeroInitialization::zero_init();
                std_slice::constructor_2(
                    &raw mut __v,
                    (i).wrapping_mul((*this).c_),
                    (*this).c_,
                    1_usize,
                );
                __v
            };
            std_valarray_double_::operator_index_23(LvalueRef::bind(&raw mut (*this).d_), _indices)
        });
    }
    pub unsafe fn column(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_valarray_double_,
        mut i: usize,
    ) {
        let this = (this.as_ptr() as *const Matrix);
        ({
            let _indices: std_slice = {
                let mut __v: std_slice = ZeroInitialization::zero_init();
                std_slice::constructor_2(&raw mut __v, i, (*this).r_, (*this).c_);
                __v
            };
            std_valarray_double_::operator_index_24(
                LvalueRef::bind(&raw const (*this).d_),
                __return,
                _indices,
            )
        });
        return;
    }
    pub unsafe fn times(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_valarray_double_,
        v: LvalueRef<Const<std_valarray_double_>>,
    ) {
        let this = (this.as_ptr() as *const Matrix);
        let v = (v.as_ptr() as *const std_valarray_double_);
        object!(out, std_valarray_double_::constructor_2((*this).r_));
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).r_)) {
                'for_body: {
                    {
                        temporary!(__tmp_11: std_valarray_double_ = ZeroInitialization::zero_init());
                        temporary!(__tmp_10: std_valarray_double_ = ZeroInitialization::zero_init());
                        (*((std_valarray_double_::operator_index_21(
                            LvalueRef::bind(&raw mut out),
                            i,
                        ))
                        .as_ptr() as *mut f64)) = std_valarray_double_::sum(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_10,
                                ({
                                    temporary!(
                                        __tmp_11,
                                        ({
                                            let _indices: std_slice = {
                                                let mut __v: std_slice =
                                                    ZeroInitialization::zero_init();
                                                std_slice::constructor_2(
                                                    &raw mut __v,
                                                    (i).wrapping_mul((*this).c_),
                                                    (*this).c_,
                                                    1_usize,
                                                );
                                                __v
                                            };
                                            std_valarray_double_::operator_index_24(
                                                LvalueRef::bind(&raw const (*this).d_),
                                                &raw mut __tmp_11,
                                                _indices,
                                            )
                                        })
                                    );
                                    operator_mul_11(
                                        &raw mut __tmp_10,
                                        LvalueRef::bind(&mut __tmp_11),
                                        LvalueRef::bind(v),
                                    )
                                })
                            ))),
                        ))
                    };
                }
                i.prefix_inc();
            }
        }
        std_valarray_double_::constructor_6(__return, RvalueRef::bind(&mut out));
        return;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_valarray_double_>> {
        let this = (this.as_ptr() as *const Matrix);
        return LvalueRef::bind(&(*this).d_);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Matrix>>) {
        let _a0 = (_a0.as_ptr() as *const Matrix);
        (&raw mut (*this).r_).write((*_a0).r_);
        (&raw mut (*this).c_).write((*_a0).c_);
        std_valarray_double_::constructor_5(&raw mut (*this).d_, LvalueRef::bind(&(*_a0).d_));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Matrix>) {
        let _a0 = (_a0.as_ptr() as *mut Matrix);
        (&raw mut (*this).r_).write((*_a0).r_);
        (&raw mut (*this).c_).write((*_a0).c_);
        std_valarray_double_::constructor_6(&raw mut (*this).d_, RvalueRef::bind(&mut (*_a0).d_));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, Matrix::constructor_1(3_usize, 4_usize));
    {
        temporary!(__tmp_12: std_valarray_double_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_12,
                Matrix::column(LvalueRef::bind(&raw const m), &raw mut __tmp_12, 2_usize,)
            );
            show_26(c"col".as_ptr(), LvalueRef::bind(&mut __tmp_12))
        })
    };
    {
        temporary!(__tmp_13: std_slice_array_double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_14: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_14 = 0.5_f64);
            std_slice_array_double_::operator_assign_6(
                LvalueRef::bind(
                    &(*(temporary!(__tmp_13 = Matrix::row(LvalueRef::bind(&raw mut m), 1_usize,)))),
                ),
                LvalueRef::bind(&mut __tmp_14),
            )
        })
    };
    {
        temporary!(__tmp_15: std_slice_array_double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_18: [ f64 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_17: CxxInitializerList<f64> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: std_valarray_double_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_16,
                std_valarray_double_::constructor_7(
                    &raw mut __tmp_16,
                    ParameterObject::bind(temporary!(
                        __tmp_17 = CxxInitializerList::new(
                            (temporary!(__tmp_18 = [1_f64, 2_f64, 3_f64, 4_f64,]) as *const f64),
                            4
                        )
                    ))
                )
            );
            std_cpp2rust_selection_double__std_slice_::operator_mul_assign(
                LvalueRef::bind(
                    &(*(temporary!(__tmp_15 = Matrix::row(LvalueRef::bind(&raw mut m), 2_usize,))))
                        .__base,
                ),
                LvalueRef::bind(&mut __tmp_16),
            )
        })
    };
    {
        temporary!(__tmp_19: std_slice_array_double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_20: std_slice_array_double_ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_20 = Matrix::row(LvalueRef::bind(&raw mut m), 2_usize,));
            std_slice_array_double_::operator_assign_4(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_19 = Matrix::row(LvalueRef::bind(&raw mut m), 0_usize,)
                    ))),
                ),
                LvalueRef::bind(&mut __tmp_20),
            )
        })
    };
    show_26(
        c"m".as_ptr(),
        LvalueRef::bind(
            ((Matrix::data(LvalueRef::bind(&raw const m))).as_ptr() as *const std_valarray_double_),
        ),
    );
    {
        temporary!(__tmp_24: [ f64 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_23: CxxInitializerList<f64> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: std_valarray_double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_21: std_valarray_double_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_21,
                ({
                    temporary!(
                        __tmp_22,
                        std_valarray_double_::constructor_7(
                            &raw mut __tmp_22,
                            ParameterObject::bind(temporary!(
                                __tmp_23 = CxxInitializerList::new(
                                    (temporary!(__tmp_24 = [1_f64, 0_f64, 0_f64, 1_f64,])
                                        as *const f64),
                                    4
                                )
                            ))
                        )
                    );
                    Matrix::times(
                        LvalueRef::bind(&raw const m),
                        &raw mut __tmp_21,
                        LvalueRef::bind(&mut __tmp_22),
                    )
                })
            );
            show_26(c"mv".as_ptr(), LvalueRef::bind(&mut __tmp_21))
        })
    };
    object!(v, (std_valarray_int_), |v| {
        temporary!(__tmp_26: [ i32 ; 6] = ZeroInitialization::zero_init());
        temporary!(__tmp_25: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        std_valarray_int_::constructor_7(
            v,
            ParameterObject::bind(temporary!(
                __tmp_25 = CxxInitializerList::new(
                    (temporary!(__tmp_26 = [5, 3, 8, 1, 9, 2,]) as *const i32),
                    6
                )
            )),
        )
    });
    {
        temporary!(__tmp_27: std_valarray_int_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_27,
                std_valarray_int_::shift(LvalueRef::bind(&raw const v), &raw mut __tmp_27, 2,)
            );
            show_27(c"shift".as_ptr(), LvalueRef::bind(&mut __tmp_27))
        })
    };
    {
        temporary!(__tmp_28: std_valarray_int_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_28,
                std_valarray_int_::shift(LvalueRef::bind(&raw const v), &raw mut __tmp_28, -2_i32,)
            );
            show_27(c"shift".as_ptr(), LvalueRef::bind(&mut __tmp_28))
        })
    };
    {
        temporary!(__tmp_29: std_valarray_int_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_29,
                std_valarray_int_::cshift(LvalueRef::bind(&raw const v), &raw mut __tmp_29, -1_i32,)
            );
            show_27(c"cshift".as_ptr(), LvalueRef::bind(&mut __tmp_29))
        })
    };
    {
        temporary!(__tmp_30: std_valarray_int_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_30,
                std_valarray_int_::cshift(LvalueRef::bind(&raw const v), &raw mut __tmp_30, 8,)
            );
            show_27(c"cshift".as_ptr(), LvalueRef::bind(&mut __tmp_30))
        })
    };
    {
        temporary!(__tmp_33: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_32: std_valarray_bool_ = ZeroInitialization::zero_init());
        temporary!(__tmp_31: std_mask_array_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_34: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_34 = -1_i32);
            std_mask_array_int_::operator_assign_6(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_31,
                        ({
                            temporary!(
                                __tmp_32,
                                ({
                                    let _a: *const std_valarray_int_ = &v;
                                    temporary!(__tmp_33 = 4);
                                    operator_gt_21(
                                        &raw mut __tmp_32,
                                        LvalueRef::bind(_a),
                                        LvalueRef::bind(&mut __tmp_33),
                                    )
                                })
                            );
                            std_valarray_int_::operator_index_27(
                                LvalueRef::bind(&raw mut v),
                                &raw mut __tmp_31,
                                LvalueRef::bind(&mut __tmp_32),
                            )
                        })
                    ))),
                ),
                LvalueRef::bind(&mut __tmp_34),
            )
        })
    };
    show_27(c"mask".as_ptr(), LvalueRef::bind(&v));
    object!(idx, (std_valarray_unsigned_long_), |idx| {
        temporary!(__tmp_36: [ u64 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_35: CxxInitializerList<u64> = ZeroInitialization::zero_init());
        std_valarray_unsigned_long_::constructor_7(
            idx,
            ParameterObject::bind(temporary!(
                __tmp_35 = CxxInitializerList::new(
                    (temporary!(__tmp_36 = [0_u64, 3_u64, 5_u64,]) as *const u64),
                    3
                )
            )),
        )
    });
    {
        temporary!(__tmp_37: std_indirect_array_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_40: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_39: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_38: std_valarray_int_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_38,
                std_valarray_int_::constructor_7(
                    &raw mut __tmp_38,
                    ParameterObject::bind(temporary!(
                        __tmp_39 = CxxInitializerList::new(
                            (temporary!(__tmp_40 = [10, 20, 30,]) as *const i32),
                            3
                        )
                    ))
                )
            );
            std_cpp2rust_selection_int__std_cpp2rust_indices_::operator_add_assign(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_37,
                        std_valarray_int_::operator_index_29(
                            LvalueRef::bind(&raw mut v),
                            &raw mut __tmp_37,
                            LvalueRef::bind(&idx),
                        )
                    )))
                    .__base,
                ),
                LvalueRef::bind(&mut __tmp_38),
            )
        })
    };
    show_27(c"ind".as_ptr(), LvalueRef::bind(&v));
    object!(c, std_valarray_int_::constructor_5(LvalueRef::bind(&v)));
    {
        temporary!(__tmp_41: std_valarray_int_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_41,
                std_valarray_int_::operator_index_30(
                    LvalueRef::bind(&raw const c),
                    &raw mut __tmp_41,
                    LvalueRef::bind(&idx),
                )
            );
            show_27(c"cind".as_ptr(), LvalueRef::bind(&mut __tmp_41))
        })
    };
    {
        temporary!(__tmp_46: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_45: std_valarray_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_44: std_valarray_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_48: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_43: std_valarray_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_42: std_valarray_int_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_42,
                ({
                    temporary!(
                        __tmp_43,
                        ({
                            temporary!(
                                __tmp_44,
                                ({
                                    temporary!(
                                        __tmp_45,
                                        ({
                                            let _a: *const std_valarray_int_ = &c;
                                            temporary!(__tmp_46 = 1);
                                            operator_shl_17(
                                                &raw mut __tmp_45,
                                                LvalueRef::bind(_a),
                                                LvalueRef::bind(&mut __tmp_46),
                                            )
                                        })
                                    );
                                    temporary!(__tmp_47 = 7);
                                    operator_rem_12(
                                        &raw mut __tmp_44,
                                        LvalueRef::bind(&mut __tmp_45),
                                        LvalueRef::bind(&mut __tmp_47),
                                    )
                                })
                            );
                            temporary!(__tmp_48 = 3);
                            operator_add_14(
                                &raw mut __tmp_43,
                                LvalueRef::bind(&mut __tmp_44),
                                LvalueRef::bind(&mut __tmp_48),
                            )
                        })
                    );
                    let _b: *const std_valarray_int_ = &c;
                    operator_sub_15(
                        &raw mut __tmp_42,
                        LvalueRef::bind(&mut __tmp_43),
                        LvalueRef::bind(_b),
                    )
                })
            );
            show_27(c"ops".as_ptr(), LvalueRef::bind(&mut __tmp_42))
        })
    };
    {
        temporary!(__tmp_49: std_valarray_int_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_49,
                std_valarray_int_::operator_neg(LvalueRef::bind(&raw const c), &raw mut __tmp_49,)
            );
            show_27(c"neg".as_ptr(), LvalueRef::bind(&mut __tmp_49))
        })
    };
    {
        temporary!(__tmp_51: std_valarray_bool_ = ZeroInitialization::zero_init());
        temporary!(__tmp_50: std_valarray_bool_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_50,
                std_valarray_bool_::operator_not(
                    LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_51,
                            ({
                                let _a: *const std_valarray_int_ = &c;
                                operator_eq_18(
                                    &raw mut __tmp_51,
                                    LvalueRef::bind(_a),
                                    LvalueRef::bind(&v),
                                )
                            })
                        )))
                    ),
                    &raw mut __tmp_50,
                )
            );
            show_28(c"not".as_ptr(), LvalueRef::bind(&mut __tmp_50))
        })
    };
    let mut raw_: [i32; 24] = [0_i32; 24];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (24)) {
            'for_body: {
                raw_[(i) as usize] = i;
            }
            i.prefix_inc();
        }
    }
    object!(
        g,
        std_valarray_int_::constructor_4((raw_.as_mut_ptr()).cast_const(), 24_usize)
    );
    object!(gs, (std_gslice), |gs| {
        temporary!(__tmp_54: [ u64 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_53: CxxInitializerList<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_52: std_valarray_unsigned_long_ = ZeroInitialization::zero_init());
        temporary!(__tmp_57: [ u64 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_56: CxxInitializerList<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_55: std_valarray_unsigned_long_ = ZeroInitialization::zero_init());
        std_gslice::constructor_2(
            gs,
            3_usize,
            LvalueRef::bind(temporary!(
                __tmp_52,
                std_valarray_unsigned_long_::constructor_7(
                    &raw mut __tmp_52,
                    ParameterObject::bind(temporary!(
                        __tmp_53 = CxxInitializerList::new(
                            (temporary!(__tmp_54 = [2_u64, 3_u64,]) as *const u64),
                            2
                        )
                    ))
                )
            )),
            LvalueRef::bind(temporary!(
                __tmp_55,
                std_valarray_unsigned_long_::constructor_7(
                    &raw mut __tmp_55,
                    ParameterObject::bind(temporary!(
                        __tmp_56 = CxxInitializerList::new(
                            (temporary!(__tmp_57 = [12_u64, 4_u64,]) as *const u64),
                            2
                        )
                    ))
                )
            )),
        )
    });
    {
        temporary!(__tmp_59: std_gslice_array_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_58: std_valarray_int_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_58,
                std_valarray_int_::constructor_9(
                    &raw mut __tmp_58,
                    LvalueRef::bind(temporary!(
                        __tmp_59,
                        std_valarray_int_::operator_index_25(
                            LvalueRef::bind(&raw mut g),
                            &raw mut __tmp_59,
                            LvalueRef::bind(&gs),
                        )
                    ))
                )
            );
            show_27(c"gslice".as_ptr(), LvalueRef::bind(&mut __tmp_58))
        })
    };
    {
        temporary!(__tmp_60: std_gslice_array_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_61: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_61 = 0);
            std_gslice_array_int_::operator_assign_6(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_60,
                        std_valarray_int_::operator_index_25(
                            LvalueRef::bind(&raw mut g),
                            &raw mut __tmp_60,
                            LvalueRef::bind(&gs),
                        )
                    ))),
                ),
                LvalueRef::bind(&mut __tmp_61),
            )
        })
    };
    {
        match (({
            match (({
                {
                    let mut __tmp_64 = { std_valarray_int_::sum(LvalueRef::bind(&raw const g)) };
                    (*libcc2rs::cout_unsafe()).put((__tmp_64));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_63,) => {
                    (*__tmp_63).put((std_valarray_int_::min(LvalueRef::bind(&raw const g))));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_62,) => {
                (*__tmp_62).put((std_valarray_int_::max(LvalueRef::bind(&raw const g))));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(x, (std_valarray_double_), |x| {
        temporary!(__tmp_66: [ f64 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_65: CxxInitializerList<f64> = ZeroInitialization::zero_init());
        std_valarray_double_::constructor_7(
            x,
            ParameterObject::bind(temporary!(
                __tmp_65 = CxxInitializerList::new(
                    (temporary!(__tmp_66 = [0.25_f64, 1_f64, 4_f64,]) as *const f64),
                    3
                )
            )),
        )
    });
    {
        temporary!(__tmp_69: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_68: std_valarray_double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_70: std_valarray_double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_67: std_valarray_double_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_67,
                ({
                    temporary!(
                        __tmp_68,
                        ({
                            temporary!(__tmp_69 = 2_f64);
                            pow_24(
                                &raw mut __tmp_68,
                                LvalueRef::bind(&x),
                                LvalueRef::bind(&mut __tmp_69),
                            )
                        })
                    );
                    temporary!(__tmp_70, sqrt_23(&raw mut __tmp_70, LvalueRef::bind(&x),));
                    operator_add_13(
                        &raw mut __tmp_67,
                        LvalueRef::bind(&mut __tmp_68),
                        LvalueRef::bind(&mut __tmp_70),
                    )
                })
            );
            show_26(c"f".as_ptr(), LvalueRef::bind(&mut __tmp_67))
        })
    };
    {
        temporary!(__tmp_71: std_valarray_double_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_71,
                std_valarray_double_::apply_62(
                    LvalueRef::bind(&raw const x),
                    &raw mut __tmp_71,
                    Some(cube_29 as unsafe fn(f64) -> f64),
                )
            );
            show_26(c"cube".as_ptr(), LvalueRef::bind(&mut __tmp_71))
        })
    };
    {
        temporary!(__tmp_74: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_73: std_valarray_double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_72: std_valarray_double_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_72,
                ({
                    temporary!(
                        __tmp_73,
                        ({
                            temporary!(__tmp_74 = 1_f64);
                            operator_sub_16(
                                &raw mut __tmp_73,
                                LvalueRef::bind(&mut __tmp_74),
                                LvalueRef::bind(&x),
                            )
                        })
                    );
                    abs_22(&raw mut __tmp_72, LvalueRef::bind(&mut __tmp_73))
                })
            );
            show_26(c"abs".as_ptr(), LvalueRef::bind(&mut __tmp_72))
        })
    };
    std_valarray_double_::resize(LvalueRef::bind(&raw mut x), 2_usize, 7_f64);
    show_26(c"resize".as_ptr(), LvalueRef::bind(&x));
    object!(
        y,
        std_valarray_double_::constructor_6(RvalueRef::bind(&mut x))
    );
    {
        match (({
            let mut __tmp_76 =
                { (std_valarray_double_::size(LvalueRef::bind(&raw const x)) as u64) };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_76));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_75,) => {
                (*__tmp_75).put((std_valarray_double_::size(LvalueRef::bind(&raw const y)) as u64));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    swap_25(LvalueRef::bind(&mut x), LvalueRef::bind(&mut y));
    {
        match (({
            let mut __tmp_78 =
                { (std_valarray_double_::size(LvalueRef::bind(&raw const x)) as u64) };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_78));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_77,) => {
                (*__tmp_77).put((std_valarray_double_::size(LvalueRef::bind(&raw const y)) as u64));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    assign!(y = x);
    {
        temporary!(__tmp_79: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_79 = 2_f64);
            std_valarray_double_::operator_div_assign_37(
                LvalueRef::bind(&raw mut y),
                LvalueRef::bind(&mut __tmp_79),
            )
        })
    };
    show_26(c"y".as_ptr(), LvalueRef::bind(&y));
    {
        temporary!(__tmp_82: std_valarray_bool_ = ZeroInitialization::zero_init());
        temporary!(__tmp_83: std_valarray_bool_ = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_81 = {
                    std_valarray_bool_::max(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_82,
                            ({
                                let _a: *const std_valarray_double_ = &x;
                                operator_eq_19(
                                    &raw mut __tmp_82,
                                    LvalueRef::bind(_a),
                                    LvalueRef::bind(&y),
                                )
                            })
                        ))),
                    ))
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_81));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_80,) => {
                    (*__tmp_80).put(
                        (std_valarray_bool_::min(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_83,
                                ({
                                    let _a: *const std_valarray_double_ = &x;
                                    operator_ne_20(
                                        &raw mut __tmp_83,
                                        LvalueRef::bind(_a),
                                        LvalueRef::bind(&y),
                                    )
                                })
                            ))),
                        ))),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
pub unsafe fn min_element_0(mut first: *mut bool, mut last: *mut bool) -> *mut bool {
    if ((first) == (last)) {
        return last;
    }
    let mut result: *mut bool = first;
    first.prefix_inc();
    'loop_: while ((first) != (last)) {
        'for_body: {
            if (((*first) as i32) < ((*result) as i32)) {
                result = first;
            }
        }
        first.prefix_inc();
    }
    return result;
}
pub unsafe fn min_element_1(mut first: *mut i32, mut last: *mut i32) -> *mut i32 {
    if ((first) == (last)) {
        return last;
    }
    let mut result: *mut i32 = first;
    first.prefix_inc();
    'loop_: while ((first) != (last)) {
        'for_body: {
            if ((*first) < (*result)) {
                result = first;
            }
        }
        first.prefix_inc();
    }
    return result;
}
pub unsafe fn iota_30(mut first: *mut f64, mut last: *mut f64, mut value: f64) {
    'loop_: while ((first) != (last)) {
        'for_body: {
            (*first) = value;
            value.prefix_inc();
        }
        first.prefix_inc();
    }
}
impl CopyAssignable for std_valarray_bool_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_valarray_bool_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_valarray_bool_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_valarray_bool_::move_assign is never defined")
    }
}
impl CopyAssignable for std_valarray_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_valarray_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_valarray_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_valarray_int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
