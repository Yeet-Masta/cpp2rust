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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_intarrarrarr3arr_ {
    __empty: EmptyObject,
}
impl std_default_delete_intarrarrarr3arr_ {
    pub unsafe fn operator_call_3_intarr3arr(this: LvalueRef<Const<Self>>, mut p: *mut [i32; 3]) {
        let this = this.as_ptr() as *const std_default_delete_intarrarrarr3arr_;
        const _: () = assert!(
            (::std::mem::size_of::<[i32; 3]>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<[i32; 3]>(),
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
pub struct std___unique_ptr_data_int__ptr_arr3arr__std_default_delete_intarrarrarr3arr___true_ {
    pub pointer_: *mut [i32; 3],
}
impl std___unique_ptr_data_int__ptr_arr3arr__std_default_delete_intarrarrarr3arr___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut [i32; 3]) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut [i32; 3]) {
        let this =  this.as_ptr() as *mut std___unique_ptr_data_int__ptr_arr3arr__std_default_delete_intarrarrarr3arr___true_  ;
        let mut deleter: std_default_delete_intarrarrarr3arr_ =
            <std_default_delete_intarrarrarr3arr_>::default();
        std_default_delete_intarrarrarr3arr_::operator_call_3_intarr3arr(
            LvalueRef::bind(&raw const deleter),
            p,
        );
    }
}
impl std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut [i32; 3]) {
        std___unique_ptr_data_int__ptr_arr3arr__std_default_delete_intarrarrarr3arr___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__ {
    data_: std___unique_ptr_data_int__ptr_arr3arr__std_default_delete_intarrarrarr3arr___true_,
}
impl std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__ {
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> *mut [i32; 3] {
        let this = this.as_ptr()
            as *const std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__;
        return &mut (*(*this).data_.pointer_.offset((i) as isize));
    }
}
impl Destructible for std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut [i32; 3] = (*this).data_.pointer_;
                std___unique_ptr_data_int__ptr_arr3arr__std_default_delete_intarrarrarr3arr___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__,
    mut size: usize,
) {
    std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__::constructor_3_1(
        __return,
        Box::leak((0..size).map(|_| [0_i32; 3]).collect::<Box<[[i32; 3]]>>()).as_mut_ptr(),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_intarr3arrarr4arr_ {
    pointer_: *mut [i32; 4],
    block_: *mut std___control_block,
}
impl std_shared_ptr_intarr3arrarr4arr_ {
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_intarr3arrarr4arr_>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_intarr3arrarr4arr_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_shared_ptr_intarr3arrarr4arr_;
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load_unsafe(&mut (*(*this).block_).uses as *mut i64)
        };
    }
    pub unsafe fn constructor_17(
        this: *mut Self,
        mut _a0: TrueType,
        mut p: *mut [i32; 4],
        mut block: *mut std___control_block,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(block);
        std_shared_ptr_intarr3arrarr4arr_::__share_this_44_intarr4arr(LvalueRef::bind(this), p);
    }
    pub unsafe fn operator_index_32_intarr4arr(
        this: LvalueRef<Const<Self>>,
        mut i: isize,
    ) -> *mut [i32; 4] {
        let this = this.as_ptr() as *const std_shared_ptr_intarr3arrarr4arr_;
        return &mut (*(*this).pointer_.offset((i) as isize));
    }
    unsafe fn __share_43_intarr4arr_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: *mut [i32; 4],
        mut _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarr3arrarr4arr_;
    }
    unsafe fn __share_this_44_intarr4arr(this: LvalueRef<Self>, mut p: *mut [i32; 4]) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarr3arrarr4arr_;
        std_shared_ptr_intarr3arrarr4arr_::__share_43_intarr4arr_struct_std_integral_constant__Bool__true_ ( LvalueRef::bind(this ) , p , TrueType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_intarr3arrarr4arr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarr3arrarr4arr_;
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_intarrarrarr5arr_ {
    pointer_: *mut [i32; 5],
    block_: *mut std___control_block,
}
impl std_shared_ptr_intarrarrarr5arr_ {
    pub unsafe fn constructor_17(
        this: *mut Self,
        mut _a0: TrueType,
        mut p: *mut [i32; 5],
        mut block: *mut std___control_block,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(block);
        std_shared_ptr_intarrarrarr5arr_::__share_this_44_intarr5arr(LvalueRef::bind(this), p);
    }
    pub unsafe fn operator_index_32_intarr5arr(
        this: LvalueRef<Const<Self>>,
        mut i: isize,
    ) -> *mut [i32; 5] {
        let this = this.as_ptr() as *const std_shared_ptr_intarrarrarr5arr_;
        return &mut (*(*this).pointer_.offset((i) as isize));
    }
    unsafe fn __share_43_intarr5arr_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: *mut [i32; 5],
        mut _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarrarrarr5arr_;
    }
    unsafe fn __share_this_44_intarr5arr(this: LvalueRef<Self>, mut p: *mut [i32; 5]) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarrarrarr5arr_;
        std_shared_ptr_intarrarrarr5arr_::__share_43_intarr5arr_struct_std_integral_constant__Bool__true_ ( LvalueRef::bind(this ) , p , TrueType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_intarrarrarr5arr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarrarrarr5arr_;
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_intarrarrarr2arr_ {
    pointer_: *mut [i32; 2],
    block_: *mut std___control_block,
}
impl std_shared_ptr_intarrarrarr2arr_ {
    pub unsafe fn constructor_17(
        this: *mut Self,
        mut _a0: TrueType,
        mut p: *mut [i32; 2],
        mut block: *mut std___control_block,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(block);
        std_shared_ptr_intarrarrarr2arr_::__share_this_44_intarr2arr(LvalueRef::bind(this), p);
    }
    pub unsafe fn operator_index_32_intarr2arr(
        this: LvalueRef<Const<Self>>,
        mut i: isize,
    ) -> *mut [i32; 2] {
        let this = this.as_ptr() as *const std_shared_ptr_intarrarrarr2arr_;
        return &mut (*(*this).pointer_.offset((i) as isize));
    }
    unsafe fn __share_43_intarr2arr_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: *mut [i32; 2],
        mut _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarrarrarr2arr_;
    }
    unsafe fn __share_this_44_intarr2arr(this: LvalueRef<Self>, mut p: *mut [i32; 2]) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarrarrarr2arr_;
        std_shared_ptr_intarrarrarr2arr_::__share_43_intarr2arr_struct_std_integral_constant__Bool__true_ ( LvalueRef::bind(this ) , p , TrueType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_intarrarrarr2arr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarrarrarr2arr_;
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_intarr2arrarr2arr_ {
    pointer_: *mut [i32; 2],
    block_: *mut std___control_block,
}
impl std_shared_ptr_intarr2arrarr2arr_ {
    pub unsafe fn constructor_17(
        this: *mut Self,
        mut _a0: TrueType,
        mut p: *mut [i32; 2],
        mut block: *mut std___control_block,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(block);
        std_shared_ptr_intarr2arrarr2arr_::__share_this_44_intarr2arr(LvalueRef::bind(this), p);
    }
    pub unsafe fn operator_index_32_intarr2arr(
        this: LvalueRef<Const<Self>>,
        mut i: isize,
    ) -> *mut [i32; 2] {
        let this = this.as_ptr() as *const std_shared_ptr_intarr2arrarr2arr_;
        return &mut (*(*this).pointer_.offset((i) as isize));
    }
    unsafe fn __share_43_intarr2arr_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: *mut [i32; 2],
        mut _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarr2arrarr2arr_;
    }
    unsafe fn __share_this_44_intarr2arr(this: LvalueRef<Self>, mut p: *mut [i32; 2]) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarr2arrarr2arr_;
        std_shared_ptr_intarr2arrarr2arr_::__share_43_intarr2arr_struct_std_integral_constant__Bool__true_ ( LvalueRef::bind(this ) , p , TrueType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_intarr2arrarr2arr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarr2arrarr2arr_;
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_int_::__new_block_40_int(p, FalseType));
        std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std_shared_ptr_int_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    unsafe fn __new_block_40_int(mut p: *mut i32, mut _a1: FalseType) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_int_ =
                        Box::leak(Box::new(<std___pointer_block_int_>::zero_init()));
                    std___pointer_block_int_::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_int_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
    }
    unsafe fn __share_this_44_int(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        std_shared_ptr_int_::__share_43_int_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        std___control_block::release((*this).block_);
    }
}
impl MoveAssignable for std_shared_ptr_int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_int_>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        {
            temporary!(__tmp_0: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_0,
                        std_shared_ptr_int_::constructor_12(
                            &raw mut __tmp_0,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_int_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_int_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
    pointer_: *mut [std_shared_ptr_int_; 2],
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_;
        let other = other.as_ptr() as *mut std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_;
        {
            temporary!(__tmp_1: std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_1 = <std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_>::default()
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn constructor_17(
        this: *mut Self,
        mut _a0: TrueType,
        mut p: *mut [std_shared_ptr_int_; 2],
        mut block: *mut std___control_block,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(block);
        std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::__share_this_44_class_std_shared_ptr_int_arr2arr ( LvalueRef::bind(this ) , p , ) ;
    }
    pub unsafe fn operator_index_32_class_std_shared_ptr_int_arr2arr(
        this: LvalueRef<Const<Self>>,
        mut i: isize,
    ) -> *mut [std_shared_ptr_int_; 2] {
        let this = this.as_ptr() as *const std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_;
        return &mut (*(*this).pointer_.offset((i) as isize));
    }
    unsafe fn __share_43_class_std_shared_ptr_int_arr2arr_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: *mut [std_shared_ptr_int_; 2],
        mut _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_;
    }
    unsafe fn __share_this_44_class_std_shared_ptr_int_arr2arr(
        this: LvalueRef<Self>,
        mut p: *mut [std_shared_ptr_int_; 2],
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_;
        std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::__share_43_class_std_shared_ptr_int_arr2arr_struct_std_integral_constant__Bool__true_ ( LvalueRef::bind(this ) , p , TrueType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_;
        std___control_block::release((*this).block_);
    }
}
impl Default for std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_weak_ptr_int_ {
    pub unsafe fn constructor_4_1(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_weak_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_weak_ptr_int_ {
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_weak_ptr_int_;
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load_unsafe(&mut (*(*this).block_).uses as *mut i64)
        };
    }
    pub unsafe fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_weak_ptr_int_;
        return (std_weak_ptr_int_::use_count(LvalueRef::bind(this))) == (0_i64);
    }
}
impl Destructible for std_weak_ptr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_weak_ptr_int_;
        std___control_block::release_weak((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___control_block {
    pub __vptr: VPtr<std___control_block_VTable>,
    pub uses: i64,
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___control_block, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___control_block),
    pub __destroy: unsafe fn(*mut std___control_block),
    pub dispose: unsafe fn(LvalueRef<std___control_block>),
    pub deleter: unsafe fn(
        LvalueRef<std___control_block>,
        LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .dispose;
        __f(this)
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .deleter;
        __f(this, __a0)
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_ptr() as *mut std___control_block;
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write(1_i64);
        (&raw mut (*this).weak_uses).write(1_i64);
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *mut std___control_block;
        let _a0 = _a0.as_ptr() as *const std_type_info;
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn acquire_used(mut block: *mut std___control_block) -> bool {
        if (block).is_null() {
            return false;
        }
        let mut uses: i64 = ::libcc2rs::atomic_load_unsafe(&mut (*block).uses as *mut i64);
        'loop_: while (uses) != (0_i64) {
            if ::libcc2rs::atomic_compare_exchange_unsafe(
                &mut (*block).uses as *mut i64,
                &mut uses as *mut i64,
                (uses) + (1_i64),
            ) {
                return true;
            }
        }
        return false;
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = __p as *mut std___control_block;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.as_ptr() as *const std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_int_ {
    pub __base: std___control_block,
    pointer_: *mut i32,
}
impl std___pointer_block_int_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_int_>(c"St15__pointer_blockIiE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_int_, __base)
                as *mut std___pointer_block_int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_int_, __base)
                as *mut std___pointer_block_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_int_, __base)
                as *mut std___pointer_block_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_int_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_int_,
                __base
            )
                as *mut std___pointer_block_int_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_int_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_int_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_int_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_int_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_int_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_int_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_int_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_int_>>) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_int_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_int_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_int_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___default_initialize {
    __empty: EmptyObject,
}
pub unsafe fn __destroy_shared_1(allocator: LvalueRef<CxxAllocator<i32>>, mut p: *mut i32) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    {
        {
            allocator_traits_destroy_2(LvalueRef::bind(allocator), p);
        }
    }
}
pub unsafe fn __destroy_shared_3(allocator: LvalueRef<CxxAllocator<i32>>, mut p: *mut [i32; 4]) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    {
        {
            let mut i: usize = (4 as u64) as usize;
            'loop_: while (i) > (0_usize) {
                'for_body: {
                    __destroy_shared_1(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr()
                            .offset(((i).wrapping_sub(1_usize)) as isize)
                            as *mut i32,
                    );
                }
                i.prefix_dec();
            }
        }
    }
}
pub unsafe fn __destroy_shared_4(allocator: LvalueRef<CxxAllocator<i32>>, mut p: *mut [i32; 5]) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    {
        {
            let mut i: usize = (5 as u64) as usize;
            'loop_: while (i) > (0_usize) {
                'for_body: {
                    __destroy_shared_1(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr()
                            .offset(((i).wrapping_sub(1_usize)) as isize)
                            as *mut i32,
                    );
                }
                i.prefix_dec();
            }
        }
    }
}
pub unsafe fn __destroy_shared_5(allocator: LvalueRef<CxxAllocator<i32>>, mut p: *mut [i32; 2]) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    {
        {
            let mut i: usize = (2 as u64) as usize;
            'loop_: while (i) > (0_usize) {
                'for_body: {
                    __destroy_shared_1(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr()
                            .offset(((i).wrapping_sub(1_usize)) as isize)
                            as *mut i32,
                    );
                }
                i.prefix_dec();
            }
        }
    }
}
pub unsafe fn __destroy_shared_6(allocator: LvalueRef<CxxAllocator<i32>>, mut p: *mut [i32; 5]) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    {
        {
            let mut i: usize = (5 as u64) as usize;
            'loop_: while (i) > (0_usize) {
                'for_body: {
                    __destroy_shared_7(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr()
                            .offset(((i).wrapping_sub(1_usize)) as isize)
                            as *mut i32,
                    );
                }
                i.prefix_dec();
            }
        }
    }
}
pub unsafe fn __destroy_shared_7(allocator: LvalueRef<CxxAllocator<i32>>, mut p: *mut i32) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    { {} }
}
pub unsafe fn __destroy_shared_8(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut p: *mut std_shared_ptr_int_,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    {
        {
            allocator_traits_destroy_9(LvalueRef::bind(allocator), p);
        }
    }
}
pub unsafe fn __destroy_shared_10(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut p: *mut [std_shared_ptr_int_; 2],
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    {
        {
            let mut i: usize = (2 as u64) as usize;
            'loop_: while (i) > (0_usize) {
                'for_body: {
                    __destroy_shared_8(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr()
                            .offset(((i).wrapping_sub(1_usize)) as isize)
                            as *mut std_shared_ptr_int_,
                    );
                }
                i.prefix_dec();
            }
        }
    }
}
pub unsafe fn __construct_shared_11(allocator: LvalueRef<CxxAllocator<i32>>, mut p: *mut [i32; 4]) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    {
        let mut size: usize = 0_usize;
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            'loop_: while (size) < ((4 as u64) as usize) {
                'for_body: {
                    __construct_shared_12(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr().offset((size) as isize) as *mut i32,
                    );
                }
                size.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while (size) > (0_usize) {
                    size.prefix_dec();
                    __destroy_shared_1(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr().offset((size) as isize) as *mut i32,
                    );
                }
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
pub unsafe fn __construct_shared_12(allocator: LvalueRef<CxxAllocator<i32>>, mut p: *mut i32) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    {
        allocator_traits_construct_13(LvalueRef::bind(allocator), p);
    }
}
pub unsafe fn __construct_shared_14(allocator: LvalueRef<CxxAllocator<i32>>, mut p: *mut [i32; 5]) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    {
        let mut size: usize = 0_usize;
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            'loop_: while (size) < ((5 as u64) as usize) {
                'for_body: {
                    __construct_shared_12(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr().offset((size) as isize) as *mut i32,
                    );
                }
                size.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while (size) > (0_usize) {
                    size.prefix_dec();
                    __destroy_shared_1(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr().offset((size) as isize) as *mut i32,
                    );
                }
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
pub unsafe fn __construct_shared_15(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut p: *mut [i32; 2],
    args: *const [i32; 2],
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    {
        let mut size: usize = 0_usize;
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            'loop_: while (size) < ((2 as u64) as usize) {
                'for_body: {
                    {
                        let _p: *mut i32 = (*p).as_mut_ptr().offset((size) as isize) as *mut i32;
                        let _args: *const i32 =
                            (*args).as_ptr().offset((size) as isize) as *const i32;
                        __construct_shared_16(
                            LvalueRef::bind(allocator),
                            _p,
                            LvalueRef::bind(_args),
                        )
                    };
                }
                size.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while (size) > (0_usize) {
                    size.prefix_dec();
                    __destroy_shared_1(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr().offset((size) as isize) as *mut i32,
                    );
                }
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
pub unsafe fn __construct_shared_16(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut p: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        allocator_traits_construct_17(LvalueRef::bind(allocator), p, LvalueRef::bind(args));
    }
}
pub unsafe fn __construct_shared_18(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut p: *mut [std_shared_ptr_int_; 2],
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    {
        let mut size: usize = 0_usize;
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            'loop_: while (size) < ((2 as u64) as usize) {
                'for_body: {
                    __construct_shared_19(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr().offset((size) as isize) as *mut std_shared_ptr_int_,
                    );
                }
                size.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while (size) > (0_usize) {
                    size.prefix_dec();
                    __destroy_shared_8(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr().offset((size) as isize) as *mut std_shared_ptr_int_,
                    );
                }
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
pub unsafe fn __construct_shared_19(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut p: *mut std_shared_ptr_int_,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    {
        allocator_traits_construct_20(LvalueRef::bind(allocator), p);
    }
}
pub unsafe fn __construct_shared_21(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut p: *mut [i32; 5],
    tag: LvalueRef<Const<std___default_initialize>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let tag = tag.as_ptr() as *const std___default_initialize;
    {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((5 as u64) as usize) {
                'for_body: {
                    __construct_shared_22(
                        LvalueRef::bind(allocator),
                        (*p).as_mut_ptr().offset((i) as isize) as *mut i32,
                        LvalueRef::bind(tag),
                    );
                }
                i.prefix_inc();
            }
        }
    }
}
pub unsafe fn __construct_shared_22(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut p: *mut i32,
    tag: LvalueRef<Const<std___default_initialize>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let tag = tag.as_ptr() as *const std___default_initialize;
    { {} }
}
impl std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        (&raw mut (*this).allocator_).write(Default::default());
        (&raw mut (*this).pointer_).write(allocator_traits_allocate_23(
            LvalueRef::bind(&mut (*this).allocator_),
            (size).wrapping_mul(4 as usize),
        ));
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            'loop_: while ((*this).size_) < (size) {
                'for_body: {
                    {
                        let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                        let _p: *mut [ i32 ; 4]  = std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
                        __construct_shared_11(LvalueRef::bind(_allocator), _p)
                    };
                }
                (*this).size_.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::clear ( LvalueRef::bind(this ) , ) ;
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
static mut units_24: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (::std::mem::size_of::<[i32; 4]>() as usize).wrapping_div(::std::mem::size_of::<i32>() as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ {
    pub __base: std___control_block,
    allocator_: CxxAllocator<i32>,
    pointer_: *mut i32,
    size_: usize,
    capacity_: usize,
}
impl std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_,
        >(c"St17__allocated_blockIA4_iSaIiESt18__value_initializeE"),
        __cast: |__this, __type| unsafe {
            let __p =  derived_ptr!(__this, std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_  ;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_  ), )
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_  , __base) as *mut std___control_block  ), )
    }
}
impl std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ {
    unsafe fn delete_virtual(
        __p: *mut std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ {
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_;
        std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::clear(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut [i32; 4] {
        let this = this.as_ptr()
            as *const std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_;
        {
            return   std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::__address_5_int ( ( * this ) . pointer_ , ) as *mut [ i32 ; 4]   ;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_;
        'loop_: while ((*this).size_) > (0_usize) {
            (*this).size_.prefix_dec();
            {
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _p: *mut [ i32 ; 4]  = std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
                __destroy_shared_3(LvalueRef::bind(_allocator), _p)
            };
        }
        ({
            let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
            let _pointer: *mut i32 = (*this).pointer_;
            let _size: usize = ((*this).capacity_).wrapping_mul(4 as usize);
            allocator_traits_deallocate_25(LvalueRef::bind(_allocator), _pointer, _size)
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        (&raw mut (*this).allocator_).write(Default::default());
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        (&raw mut (*this).allocator_).write(Default::default());
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    unsafe fn __address_5_int(mut pointer: *mut i32) -> *mut i32 {
        return pointer;
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        (&raw mut (*this).allocator_).write(Default::default());
        (&raw mut (*this).pointer_).write(allocator_traits_allocate_23(
            LvalueRef::bind(&mut (*this).allocator_),
            (size).wrapping_mul(5 as usize),
        ));
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            'loop_: while ((*this).size_) < (size) {
                'for_body: {
                    {
                        let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                        let _p: *mut [ i32 ; 5]  = std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
                        __construct_shared_14(LvalueRef::bind(_allocator), _p)
                    };
                }
                (*this).size_.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::clear ( LvalueRef::bind(this ) , ) ;
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
static mut units_26: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (::std::mem::size_of::<[i32; 5]>() as usize).wrapping_div(::std::mem::size_of::<i32>() as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ {
    pub __base: std___control_block,
    allocator_: CxxAllocator<i32>,
    pointer_: *mut i32,
    size_: usize,
    capacity_: usize,
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_,
        >(c"St17__allocated_blockIA5_iSaIiESt18__value_initializeE"),
        __cast: |__this, __type| unsafe {
            let __p =  derived_ptr!(__this, std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_  ;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_  ), )
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_  , __base) as *mut std___control_block  ), )
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ {
    unsafe fn delete_virtual(
        __p: *mut std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ {
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_;
        std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::clear(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut [i32; 5] {
        let this = this.as_ptr()
            as *const std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_;
        {
            return   std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::__address_5_int ( ( * this ) . pointer_ , ) as *mut [ i32 ; 5]   ;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_;
        'loop_: while ((*this).size_) > (0_usize) {
            (*this).size_.prefix_dec();
            {
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _p: *mut [ i32 ; 5]  = std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
                __destroy_shared_4(LvalueRef::bind(_allocator), _p)
            };
        }
        ({
            let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
            let _pointer: *mut i32 = (*this).pointer_;
            let _size: usize = ((*this).capacity_).wrapping_mul(5 as usize);
            allocator_traits_deallocate_25(LvalueRef::bind(_allocator), _pointer, _size)
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        (&raw mut (*this).allocator_).write(Default::default());
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        (&raw mut (*this).allocator_).write(Default::default());
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    unsafe fn __address_5_int(mut pointer: *mut i32) -> *mut i32 {
        return pointer;
    }
}
impl std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
        args: *const [i32; 2],
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        (&raw mut (*this).allocator_).write(Default::default());
        (&raw mut (*this).pointer_).write(allocator_traits_allocate_23(
            LvalueRef::bind(&mut (*this).allocator_),
            (size).wrapping_mul(2 as usize),
        ));
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            'loop_: while ((*this).size_) < (size) {
                'for_body: {
                    {
                        let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                        let _p: *mut [ i32 ; 2]  = std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
                        __construct_shared_15(LvalueRef::bind(_allocator), _p, args)
                    };
                }
                (*this).size_.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::clear ( LvalueRef::bind(this ) , ) ;
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
static mut units_27: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (::std::mem::size_of::<[i32; 2]>() as usize).wrapping_div(::std::mem::size_of::<i32>() as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ {
    pub __base: std___control_block,
    allocator_: CxxAllocator<i32>,
    pointer_: *mut i32,
    size_: usize,
    capacity_: usize,
}
impl std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
        >(c"St17__allocated_blockIA2_iSaIiESt18__value_initializeE"),
        __cast: |__this, __type| unsafe {
            let __p =  derived_ptr!(__this, std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_  ;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_  ), )
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_  , __base) as *mut std___control_block  ), )
    }
}
impl std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ {
    unsafe fn delete_virtual(
        __p: *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ {
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_;
        std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::clear(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut [i32; 2] {
        let this = this.as_ptr()
            as *const std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_;
        {
            return   std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::__address_5_int ( ( * this ) . pointer_ , ) as *mut [ i32 ; 2]   ;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_;
        'loop_: while ((*this).size_) > (0_usize) {
            (*this).size_.prefix_dec();
            {
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _p: *mut [ i32 ; 2]  = std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
                __destroy_shared_5(LvalueRef::bind(_allocator), _p)
            };
        }
        ({
            let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
            let _pointer: *mut i32 = (*this).pointer_;
            let _size: usize = ((*this).capacity_).wrapping_mul(2 as usize);
            allocator_traits_deallocate_25(LvalueRef::bind(_allocator), _pointer, _size)
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        (&raw mut (*this).allocator_).write(Default::default());
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        (&raw mut (*this).allocator_).write(Default::default());
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    unsafe fn __address_5_int(mut pointer: *mut i32) -> *mut i32 {
        return pointer;
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
        args: LvalueRef<Const<std___default_initialize>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        let args = args.as_ptr() as *const std___default_initialize;
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::__VTABLE_0));
        (&raw mut (*this).allocator_).write(Default::default());
        (&raw mut (*this).pointer_).write(allocator_traits_allocate_23(
            LvalueRef::bind(&mut (*this).allocator_),
            (size).wrapping_mul(5 as usize),
        ));
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            'loop_: while ((*this).size_) < (size) {
                'for_body: {
                    {
                        let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                        let _p: *mut [ i32 ; 5]  = std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
                        __construct_shared_21(
                            LvalueRef::bind(_allocator),
                            _p,
                            LvalueRef::bind(args),
                        )
                    };
                }
                (*this).size_.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::clear ( LvalueRef::bind(this ) , ) ;
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
static mut units_28: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (::std::mem::size_of::<[i32; 5]>() as usize).wrapping_div(::std::mem::size_of::<i32>() as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ {
    pub __base: std___control_block,
    allocator_: CxxAllocator<i32>,
    pointer_: *mut i32,
    size_: usize,
    capacity_: usize,
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_,
        >(c"St17__allocated_blockIA5_iSaIiESt20__default_initializeE"),
        __cast: |__this, __type| unsafe {
            let __p =  derived_ptr!(__this, std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_, __base) as *mut std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_  ;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_, __base) as *mut std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_, __base) as *mut std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_, __base) as *mut std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_  ), )
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_,
        >,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_  , __base) as *mut std___control_block  ), )
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ {
    unsafe fn delete_virtual(
        __p: *mut std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ {
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_;
        std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::clear(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut [i32; 5] {
        let this =  this.as_ptr() as *const std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_  ;
        {
            return   std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::__address_5_int ( ( * this ) . pointer_ , ) as *mut [ i32 ; 5]   ;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_;
        'loop_: while ((*this).size_) > (0_usize) {
            (*this).size_.prefix_dec();
            {
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _p: *mut [ i32 ; 5]  = std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
                __destroy_shared_6(LvalueRef::bind(_allocator), _p)
            };
        }
        ({
            let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
            let _pointer: *mut i32 = (*this).pointer_;
            let _size: usize = ((*this).capacity_).wrapping_mul(5 as usize);
            allocator_traits_deallocate_25(LvalueRef::bind(_allocator), _pointer, _size)
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_>,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *const std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_  ;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::__VTABLE_0));
        (&raw mut (*this).allocator_).write(Default::default());
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::__VTABLE_0));
        (&raw mut (*this).allocator_).write(Default::default());
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    unsafe fn __address_5_int(mut pointer: *mut i32) -> *mut i32 {
        return pointer;
    }
}
impl std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ { pub unsafe fn constructor_1_1(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_> >>, mut size: usize , ) { let allocator =  allocator.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>  ; std___control_block::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::__VTABLE_0)); (&raw mut (*this).allocator_).write(Default::default() ); (&raw mut (*this).pointer_).write(allocator_traits_allocate_29 ( LvalueRef ::bind ( & mut ( * this ) . allocator_ ) , ( size ) . wrapping_mul (  2 as usize   ) , ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).capacity_).write(size ); match ::libcc2rs::catch::<()>(&["...", ], || unsafe { 'loop_: while   ( ( * this ) . size_ ) < ( size )   { 'for_body: {   { let _allocator: *mut CxxAllocator<std_shared_ptr_int_>  = & mut ( * this ) . allocator_ ; let _p: *mut [ std_shared_ptr_int_ ; 2]  = std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ; __construct_shared_18 ( LvalueRef ::bind ( _allocator ) , _p , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
} ; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { { std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::clear ( LvalueRef::bind(this ) , ) ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
} }
static mut units_30: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (::std::mem::size_of::<[std_shared_ptr_int_; 2]>() as usize)
        .wrapping_div(::std::mem::size_of::<std_shared_ptr_int_>() as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_
{
    pub __base: std___control_block,
    allocator_: CxxAllocator<std_shared_ptr_int_>,
    pointer_: *mut std_shared_ptr_int_,
    size_: usize,
    capacity_: usize,
}
impl std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_>(c"St17__allocated_blockIA2_St10shared_ptrIiESaIS1_ESt18__value_initializeE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_, __base) as *mut std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_, __base) as *mut std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_, __base) as *mut std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_, __base) as *mut std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  , __base) as *mut std___control_block  ), ) } }
impl std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ { unsafe fn delete_virtual(__p: *mut std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ { unsafe fn destroy_virtual(this: LvalueRef<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_>) { let __p =  this.as_ptr() as *mut std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ { pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  ; std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::clear ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn get ( this: LvalueRef<Const<Self>> , ) -> *mut [ std_shared_ptr_int_ ; 2] { let this =  this.as_ptr() as *const std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  ; { return   std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::__address_5_class_std_shared_ptr_int_ ( ( * this ) . pointer_ , ) as *mut [ std_shared_ptr_int_ ; 2]   ;
} panic!("ub: non-void function does not return a value") } unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  ; 'loop_: while   ( ( * this ) . size_ ) > ( 0_usize )   { ( * this ) . size_ .prefix_dec() ;
  { let _allocator: *mut CxxAllocator<std_shared_ptr_int_>  = & mut ( * this ) . allocator_ ; let _p: *mut [ std_shared_ptr_int_ ; 2]  = std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ; __destroy_shared_10 ( LvalueRef ::bind ( _allocator ) , _p , ) }   ;
} ( { let _allocator: *mut CxxAllocator<std_shared_ptr_int_>  = & mut ( * this ) . allocator_ ; let _pointer: *mut std_shared_ptr_int_  = ( * this ) . pointer_ ; let _size: usize  = ( ( * this ) . capacity_ ) . wrapping_mul (  2 as usize   ) ; allocator_traits_deallocate_31 ( LvalueRef ::bind ( _allocator ) , _pointer , _size , ) } ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ >>, ) { let _a0 =  _a0.as_ptr() as *const std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::__VTABLE_0)); (&raw mut (*this).allocator_).write(Default::default() ); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); (&raw mut (*this).size_).write(( * _a0 ) . size_ ); (&raw mut (*this).capacity_).write(( * _a0 ) . capacity_ ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ >, ) { let _a0 =  _a0.as_ptr() as *mut std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::__VTABLE_0)); (&raw mut (*this).allocator_).write(Default::default() ); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); (&raw mut (*this).size_).write(( * _a0 ) . size_ ); (&raw mut (*this).capacity_).write(( * _a0 ) . capacity_ ); } unsafe fn __address_5_class_std_shared_ptr_int_ ( mut pointer : *mut std_shared_ptr_int_ , ) -> *mut std_shared_ptr_int_ { return pointer ;
} }
impl std_shared_ptr_int_ {}
impl std_weak_ptr_int_ {}
pub unsafe fn make_shared_32(__return: *mut std_shared_ptr_int_, args: RvalueRef<i32>) {
    let args = args.as_ptr() as *mut i32;
    let mut p: *mut i32 = Box::leak(Box::new(*args)) as *mut i32;
    std_shared_ptr_int_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn __allocate_shared_array_33(
    __return: *mut std_shared_ptr_intarr3arrarr4arr_,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<()>;
    let mut block : *mut std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ = { temporary!(__tmp_2: CxxAllocator<i32> = ZeroInitialization::zero_init());{ let __p: *mut std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_  = Box::leak(Box::new(<std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ >::zero_init())); std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::constructor_1_1(__p, LvalueRef::bind(temporary!(__tmp_2 = Default::default() ) ), size ) ;
__p } } ;
    std_shared_ptr_intarr3arrarr4arr_::constructor_17(
        __return,
        TrueType,
        std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::get(
            LvalueRef::bind(&raw const (*(block).cast_const())),
        ),
        base_ptr!(block, __base) as *mut std___control_block,
    );
    return;
}
pub unsafe fn __allocate_shared_array_34(
    __return: *mut std_shared_ptr_intarrarrarr5arr_,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<()>;
    let mut block : *mut std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ = { temporary!(__tmp_3: CxxAllocator<i32> = ZeroInitialization::zero_init());{ let __p: *mut std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_  = Box::leak(Box::new(<std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ >::zero_init())); std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::constructor_1_1(__p, LvalueRef::bind(temporary!(__tmp_3 = Default::default() ) ), size ) ;
__p } } ;
    std_shared_ptr_intarrarrarr5arr_::constructor_17(
        __return,
        TrueType,
        std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::get(
            LvalueRef::bind(&raw const (*(block).cast_const())),
        ),
        base_ptr!(block, __base) as *mut std___control_block,
    );
    return;
}
pub unsafe fn __allocate_shared_array_35(
    __return: *mut std_shared_ptr_intarrarrarr2arr_,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
    args: *const [i32; 2],
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<()>;
    let mut block : *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ = { temporary!(__tmp_4: CxxAllocator<i32> = ZeroInitialization::zero_init());{ let __p: *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_  = Box::leak(Box::new(<std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ >::zero_init())); std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::constructor_1_1(__p, LvalueRef::bind(temporary!(__tmp_4 = Default::default() ) ), size , args ) ;
__p } } ;
    std_shared_ptr_intarrarrarr2arr_::constructor_17(
        __return,
        TrueType,
        std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::get(
            LvalueRef::bind(&raw const (*(block).cast_const())),
        ),
        base_ptr!(block, __base) as *mut std___control_block,
    );
    return;
}
pub unsafe fn __allocate_shared_array_36(
    __return: *mut std_shared_ptr_intarr2arrarr2arr_,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
    args: *const [i32; 2],
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<()>;
    let mut block : *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ = { temporary!(__tmp_5: CxxAllocator<i32> = ZeroInitialization::zero_init());{ let __p: *mut std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_  = Box::leak(Box::new(<std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ >::zero_init())); std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::constructor_1_1(__p, LvalueRef::bind(temporary!(__tmp_5 = Default::default() ) ), size , args ) ;
__p } } ;
    std_shared_ptr_intarr2arrarr2arr_::constructor_17(
        __return,
        TrueType,
        std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::get(
            LvalueRef::bind(&raw const (*(block).cast_const())),
        ),
        base_ptr!(block, __base) as *mut std___control_block,
    );
    return;
}
pub unsafe fn __allocate_shared_array_37(
    __return: *mut std_shared_ptr_intarrarrarr5arr_,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
    args: LvalueRef<Const<std___default_initialize>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<()>;
    let args = args.as_ptr() as *const std___default_initialize;
    let mut block : *mut std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ = { temporary!(__tmp_6: CxxAllocator<i32> = ZeroInitialization::zero_init());{ let __p: *mut std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_  = Box::leak(Box::new(<std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ >::zero_init())); std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::constructor_1_1(__p, LvalueRef::bind(temporary!(__tmp_6 = Default::default() ) ), size , LvalueRef::bind(args )) ;
__p } } ;
    std_shared_ptr_intarrarrarr5arr_::constructor_17(
        __return,
        TrueType,
        std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::get(
            LvalueRef::bind(&raw const (*(block).cast_const())),
        ),
        base_ptr!(block, __base) as *mut std___control_block,
    );
    return;
}
pub unsafe fn __allocate_shared_array_38(
    __return: *mut std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<()>;
    let mut block : *mut std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ = { temporary!(__tmp_7: CxxAllocator<std_shared_ptr_int_> = ZeroInitialization::zero_init());{ let __p: *mut std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  = Box::leak(Box::new(<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ >::zero_init())); std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::constructor_1_1(__p, LvalueRef::bind(temporary!(__tmp_7 = Default::default() ) ), size ) ;
__p } } ;
    std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::constructor_17(__return, TrueType , std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::get ( LvalueRef::bind(&raw const ( * ( block ) .cast_const() ) ) , ) ,  base_ptr!(block , __base) as *mut std___control_block   ) ;
    return;
}
pub unsafe fn make_shared_39(__return: *mut std_shared_ptr_intarrarrarr5arr_, mut size: usize) {
    {
        temporary!(__tmp_8: CxxAllocator<()> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_8 = CxxAllocator::zero_init());
            __allocate_shared_array_34(__return, LvalueRef::bind(&mut __tmp_8), size)
        }
    };
    return;
}
pub unsafe fn make_shared_40(
    __return: *mut std_shared_ptr_intarrarrarr2arr_,
    mut size: usize,
    value: *const [i32; 2],
) {
    {
        temporary!(__tmp_9: CxxAllocator<()> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_9 = CxxAllocator::zero_init());
            __allocate_shared_array_35(__return, LvalueRef::bind(&mut __tmp_9), size, value)
        }
    };
    return;
}
pub unsafe fn make_shared_41(__return: *mut std_shared_ptr_intarr3arrarr4arr_) {
    {
        temporary!(__tmp_10: CxxAllocator<()> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_10 = CxxAllocator::zero_init());
            __allocate_shared_array_33(__return, LvalueRef::bind(&mut __tmp_10), 3 as usize)
        }
    };
    return;
}
pub unsafe fn make_shared_42(__return: *mut std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_) {
    {
        temporary!(__tmp_11: CxxAllocator<()> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_11 = CxxAllocator::zero_init());
            __allocate_shared_array_38(__return, LvalueRef::bind(&mut __tmp_11), 2 as usize)
        }
    };
    return;
}
pub unsafe fn make_shared_43(
    __return: *mut std_shared_ptr_intarr2arrarr2arr_,
    value: *const [i32; 2],
) {
    {
        temporary!(__tmp_12: CxxAllocator<()> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_12 = CxxAllocator::zero_init());
            __allocate_shared_array_36(__return, LvalueRef::bind(&mut __tmp_12), 2 as usize, value)
        }
    };
    return;
}
pub unsafe fn allocate_shared_for_overwrite_44(
    __return: *mut std_shared_ptr_intarrarrarr5arr_,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<()>;
    {
        temporary!(__tmp_13: std___default_initialize = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_13 = <std___default_initialize>::default());
            __allocate_shared_array_37(
                __return,
                LvalueRef::bind(allocator),
                size,
                LvalueRef::bind(&mut __tmp_13),
            )
        }
    };
    return;
}
pub unsafe fn make_shared_for_overwrite_45(
    __return: *mut std_shared_ptr_intarrarrarr5arr_,
    mut size: usize,
) {
    {
        temporary!(__tmp_14: CxxAllocator<()> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_14 = CxxAllocator::zero_init());
            allocate_shared_for_overwrite_44(__return, LvalueRef::bind(&mut __tmp_14), size)
        }
    };
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, std_shared_ptr_intarr3arrarr4arr_, |a| make_shared_41(a,));
    (*std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
        LvalueRef::bind(&raw const a),
        2_isize,
    ))[(3) as usize] = 7;
    (*std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
        LvalueRef::bind(&raw const a),
        0_isize,
    ))[(1) as usize] = 5;
    object!(b, std_shared_ptr_intarrarrarr5arr_, |b| make_shared_39(
        b, 6_usize,
    ));
    (*std_shared_ptr_intarrarrarr5arr_::operator_index_32_intarr5arr(
        LvalueRef::bind(&raw const b),
        5_isize,
    ))[(4) as usize] = 9;
    object!(c, std_shared_ptr_intarrarrarr2arr_, |c| {
        temporary!(__tmp_15: [ i32 ; 2] = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_15 = [1, 2,]);
            make_shared_40(c, 3_usize, &mut __tmp_15)
        }
    });
    object!(d, std_shared_ptr_intarr2arrarr2arr_, |d| {
        temporary!(__tmp_16: [ i32 ; 2] = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_16 = [3, 4,]);
            make_shared_43(d, &mut __tmp_16)
        }
    });
    libc::printf(
        c"%d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (*std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
            LvalueRef::bind(&raw const a),
            2_isize,
        ))[(3) as usize],
        (*std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
            LvalueRef::bind(&raw const a),
            0_isize,
        ))[(1) as usize],
        (*std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
            LvalueRef::bind(&raw const a),
            1_isize,
        ))[(1) as usize],
        (*std_shared_ptr_intarrarrarr5arr_::operator_index_32_intarr5arr(
            LvalueRef::bind(&raw const b),
            5_isize,
        ))[(4) as usize],
        (*std_shared_ptr_intarrarrarr5arr_::operator_index_32_intarr5arr(
            LvalueRef::bind(&raw const b),
            0_isize,
        ))[(0) as usize],
        (((*std_shared_ptr_intarrarrarr2arr_::operator_index_32_intarr2arr(
            LvalueRef::bind(&raw const c),
            2_isize,
        ))[(1) as usize])
            * (10))
            + ((*std_shared_ptr_intarr2arrarr2arr_::operator_index_32_intarr2arr(
                LvalueRef::bind(&raw const d),
                1_isize,
            ))[(0) as usize]),
    );
    object!(
        e,
        std_shared_ptr_intarr3arrarr4arr_::constructor_10(LvalueRef::bind(&a))
    );
    (*std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
        LvalueRef::bind(&raw const e),
        2_isize,
    ))[(0) as usize] = 1;
    libc::printf(
        c"%d %ld\n".as_ptr() as *const libc::c_char,
        (*std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
            LvalueRef::bind(&raw const a),
            2_isize,
        ))[(0) as usize],
        std_shared_ptr_intarr3arrarr4arr_::use_count(LvalueRef::bind(&raw const e)),
    );
    object!(f, std_shared_ptr_intarrarrarr5arr_, |f| {
        make_shared_for_overwrite_45(f, 2_usize)
    });
    (*std_shared_ptr_intarrarrarr5arr_::operator_index_32_intarr5arr(
        LvalueRef::bind(&raw const f),
        1_isize,
    ))[(4) as usize] = 3;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std_shared_ptr_intarrarrarr5arr_::operator_index_32_intarr5arr(
            LvalueRef::bind(&raw const f),
            1_isize,
        ))[(4) as usize],
    );
    object!(g, std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_, |g| {
        make_shared_42(g)
    });
    {
        temporary!(__tmp_18: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_17: std_shared_ptr_int_ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_17, {
                temporary!(__tmp_18 = 12);
                make_shared_32(&raw mut __tmp_17, RvalueRef::bind(&mut __tmp_18))
            });
            assign!(( * std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ :: operator_index_32_class_std_shared_ptr_int_arr2arr ( LvalueRef::bind(&raw const g ) , 1_isize , ) ) [ ( 0 ) as usize ]  = RvalueRef(__tmp_17))
        }
    };
    object!(w, std_weak_ptr_int_::constructor_4_1(LvalueRef::bind(& ( * std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ :: operator_index_32_class_std_shared_ptr_int_arr2arr ( LvalueRef::bind(&raw const g ) , 1_isize , ) ) [ ( 0 ) as usize ] )));
    libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,     * ((std_shared_ptr_int_ :: operator_deref ( LvalueRef::bind(&raw const ( * std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ :: operator_index_32_class_std_shared_ptr_int_arr2arr ( LvalueRef::bind(&raw const g ) , 1_isize , ) ) [ ( 0 ) as usize ] ) , ) ).as_ptr() as *mut i32 )     ,     std_weak_ptr_int_::expired ( LvalueRef::bind(&raw const w ) , ) as i32     , ) ;
    std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::reset(LvalueRef::bind(&raw mut g));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        std_weak_ptr_int_::expired(LvalueRef::bind(&raw const w)) as i32,
    );
    object!(
        u,
        std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__,
        |u| make_unique_0(u, 2_usize,)
    );
    (*std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__::operator_index(
        LvalueRef::bind(&raw const u),
        1_usize,
    ))[(2) as usize] = 8;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__::operator_index(
            LvalueRef::bind(&raw const u),
            1_usize,
        ))[(2) as usize],
        (*std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__::operator_index(
            LvalueRef::bind(&raw const u),
            0_usize,
        ))[(0) as usize],
    );
    0
}
pub unsafe fn allocator_traits_allocate_23(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut size: usize,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((allocator).bind_lvalue(), size);
}
pub unsafe fn allocator_traits_allocate_29(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut size: usize,
) -> *mut std_shared_ptr_int_ {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    return <CxxAllocator<std_shared_ptr_int_> as Cpp17Allocator>::allocate(
        (allocator).bind_lvalue(),
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_25(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut pointer: *mut i32,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate((allocator).bind_lvalue(), pointer, size);
}
pub unsafe fn allocator_traits_deallocate_31(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut pointer: *mut std_shared_ptr_int_,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    <CxxAllocator<std_shared_ptr_int_> as Cpp17Allocator>::deallocate(
        (allocator).bind_lvalue(),
        pointer,
        size,
    );
}
pub unsafe fn __allocator_construct_46(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
) {
    let _a1 = _a1.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn __allocator_construct_47(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a1 = _a1.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __allocator_construct_48(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut object: *mut std_shared_ptr_int_,
) {
    let _a1 = _a1.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    {
        let __p: *mut std_shared_ptr_int_ = (object as *mut ::libc::c_void).cast();
        (__p).write(<std_shared_ptr_int_>::default());
        __p
    };
}
pub unsafe fn allocator_traits_construct_13(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    __allocator_construct_46(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_construct_17(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    __allocator_construct_47(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        LvalueRef::bind(args),
    );
}
pub unsafe fn allocator_traits_construct_20(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut object: *mut std_shared_ptr_int_,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    __allocator_construct_48(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn __allocator_destroy_49(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
) {
    let _a1 = _a1.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn __allocator_destroy_50(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut object: *mut std_shared_ptr_int_,
) {
    let _a1 = _a1.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    <std_shared_ptr_int_ as Destructible>::destroy(LvalueRef::bind(&raw mut (*object)));
}
pub unsafe fn allocator_traits_destroy_2(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    __allocator_destroy_49(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_9(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut object: *mut std_shared_ptr_int_,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    __allocator_destroy_50(0_i64, LvalueRef::bind(allocator), object);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_int_ {
    __empty: EmptyObject,
}
impl CopyAssignable for std_shared_ptr_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_int_::copy_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarr2arrarr2arr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarr2arrarr2arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarr2arrarr2arr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarr2arrarr2arr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarr3arrarr4arr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarr3arrarr4arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarr3arrarr4arr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarr3arrarr4arr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarrarrarr2arr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarrarr2arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarrarrarr2arr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarrarr2arr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarrarrarr5arr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarrarr5arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarrarrarr5arr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarrarr5arr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_weak_ptr_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const units_24);
    std::cell::LazyCell::force(&*&raw const units_26);
    std::cell::LazyCell::force(&*&raw const units_27);
    std::cell::LazyCell::force(&*&raw const units_28);
    std::cell::LazyCell::force(&*&raw const units_30);
}
