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
pub struct std_in_place_index_t_0_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_1_ {
    __empty: EmptyObject,
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_1_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_M_ {
    __empty: EmptyObject,
}
impl std_default_delete_M_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut M) {
        let this = this.as_ptr() as *const std_default_delete_M_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<M>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut M,
        _a1: LvalueRef<std___unique_ptr_data_M_ptr__std_default_delete_M___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = _a1.as_ptr() as *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
    pub pointer_: *mut M,
}
impl std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut M) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut M) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_;
        let mut deleter: std_default_delete_M_ = <std_default_delete_M_>::default();
        std_default_delete_M_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut M) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_;
        let mut old: *mut M = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_M_ptr_struct_std_default_delete_struct_M__1(
        this: LvalueRef<Self>,
        mut p: *mut M,
        _a1: LvalueRef<std___unique_ptr_data_M_ptr__std_default_delete_M___true_>,
    ) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_;
        let _a1 = _a1.as_ptr() as *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_;
        std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_M__std_default_delete_M__ {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_M_ptr__std_default_delete_M___true_>::default());
    }
}
impl std_unique_ptr_M__std_default_delete_M__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut M) {
        std___unique_ptr_data_M_ptr__std_default_delete_M___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_M__std_default_delete_M__ {
    data_: std___unique_ptr_data_M_ptr__std_default_delete_M___true_,
}
impl std_unique_ptr_M__std_default_delete_M__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        std___unique_ptr_data_M_ptr__std_default_delete_M___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_M__std_default_delete_M__::release(LvalueRef::bind(&raw mut (*other))),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut M {
        let this = this.as_ptr() as *const std_unique_ptr_M__std_default_delete_M__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut M {
        let this = this.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        let mut p: *mut M = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_M__std_default_delete_M__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut M = (*this).data_.pointer_;
                std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_M__std_default_delete_M__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) -> LvalueRef<std_unique_ptr_M__std_default_delete_M__> {
        let this = this.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        let other = other.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut M = std_unique_ptr_M__std_default_delete_M__::release(LvalueRef::bind(
                &raw mut (*other),
            ));
            let _arg1: *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__assign_8_struct_M_ptr_struct_std_default_delete_struct_M__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn make_unique_2(
    __return: *mut std_unique_ptr_M__std_default_delete_M__,
    args: RvalueRef<M>,
) {
    let args = args.as_ptr() as *mut M;
    std_unique_ptr_M__std_default_delete_M__::constructor_3_2(__return, {
        let __p: *mut M = Box::leak(Box::new(<M>::zero_init()));
        M::constructor_3(__p, RvalueRef::bind(args));
        __p
    });
    return;
}
pub unsafe fn __cpp2rust_construct_3(object: LvalueRef<N>, args: RvalueRef<N>) {
    let object = object.as_ptr() as *mut N;
    let args = args.as_ptr() as *mut N;
    {
        let __p: *mut N = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_4(
    object: LvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    args: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
) {
    let object = object.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
    let args = args.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
    {
        let __p: *mut std_unique_ptr_M__std_default_delete_M__ =
            ((object) as *mut ::libc::c_void).cast();
        std_unique_ptr_M__std_default_delete_M__::constructor_6(__p, RvalueRef::bind(args));
        __p
    };
}
pub static mut variant_npos_5: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn construct_1(this: *mut Self) {
        std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0)  ) ;
    }
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<N>) {
        let value = value.as_ptr() as *mut N;
        std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::constructor_2_2(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0)  , RvalueRef::bind(value )) ;
    }
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        value: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let value = value.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::constructor_2_3(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  , RvalueRef::bind(value )) ;
    }
}
static mut __trivial_6: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __copies_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __moves_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_15: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && ((true) && (false)) });
static mut __move_assigns_18: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub __base: std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___,
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let other = other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::constructor_1(&raw mut (*this).__base) ;
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_21_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        return if std_variant_N__std_unique_ptr_M__std_default_delete_M___::valueless_by_exception(
            LvalueRef::bind(this),
        ) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn operator_assign_11_struct_N_0_0_0(
        this: LvalueRef<Self>,
        value: RvalueRef<N>,
    ) -> LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___> {
        let this = this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        let value = value.as_ptr() as *mut N;
        if ((*this).__base.__index as u64) == (0_u64) {
            (*((__cpp2rust_alternative_21(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut N)) = *value;
        } else {
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::emplace_12_0_struct_N_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_12_0_struct_N_0(
        this: LvalueRef<Self>,
        args: RvalueRef<N>,
    ) -> LvalueRef<N> {
        let this = this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        let args = args.as_ptr() as *mut N;
        {
            std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::__construct_19_0_struct_N(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_21(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut N,
        );
    }
    unsafe fn __construct_19_0_struct_N(this: LvalueRef<Self>, args: RvalueRef<N>) {
        let this = this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        let args = args.as_ptr() as *mut N;
        __cpp2rust_construct_3(
            LvalueRef::bind(
                (__cpp2rust_alternative_21(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut N,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_class_std_unique_ptr_struct_M_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        let args = args.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        __cpp2rust_construct_4(
            LvalueRef::bind(
                (__cpp2rust_alternative_22(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut std_unique_ptr_M__std_default_delete_M__,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        let other = other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__construct_19_0_struct_N(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_21(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut N,
                    ),
                );
            } else {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_21_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        let other = other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__construct_19_1_class_std_unique_ptr_struct_M_ ( LvalueRef::bind(this ) , RvalueRef ::bind (  (__cpp2rust_alternative_22 ( LvalueRef ::bind ( & mut ( * other ) . __base . __all ) , ) ).as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__   ) , ) ;
            } else {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_21_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        let other = other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        {}
    }
    unsafe fn __assign_moved_24_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        let other = other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                (*((__cpp2rust_alternative_21(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut N)) =
                    *((__cpp2rust_alternative_21(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut N);
            } else {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__assign_moved_24_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        let other = other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                {
                    let _other: *mut std_unique_ptr_M__std_default_delete_M__ =
                        (__cpp2rust_alternative_22(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr()
                            as *mut std_unique_ptr_M__std_default_delete_M__;
                    assign!(
                        (*((__cpp2rust_alternative_22(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr()
                            as *mut std_unique_ptr_M__std_default_delete_M__)) = RvalueRef(*_other)
                    )
                };
            } else {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__assign_moved_24_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        let other = other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        {}
    }
}
impl MoveAssignable for std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) -> LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___> {
        let this = this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        let other = other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::__assign_moved_24_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_21_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
pub static mut __cpp2rust_moves_into_variant_23: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_is_made_first_25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((true) && ((::std::mem::size_of::<N>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_unusable {
    __empty: EmptyObject,
}
impl std___cpp2rust_unusable {}
pub static mut __cpp2rust_is_trivial_alternative_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_7: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
impl std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<N>,
    ) {
        let args = args.as_ptr() as *mut N;
        this.write(
            std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
                first: (*args),
            },
        );
    }
}
impl std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn construct_2(this: *mut Self, mut _a0: std_in_place_index_t_0_) {
        this.write(
            std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
                first: <N>::default(),
            },
        );
    }
}
impl std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn construct_3(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let args = args.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub none: libc::c_char,
    pub first: N,
    pub rest: ::std::mem::ManuallyDrop<
        std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___,
    >,
}
impl std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(
            std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
                none: (0 as libc::c_char),
            },
        );
    }
}
impl Destructible for std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___;
    }
}
impl std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let args = args.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        this.write(unsafe { std::mem::zeroed() });
        std_unique_ptr_M__std_default_delete_M__::constructor_6(
            (&raw const (*this).first)
                .cast_mut()
                .cast::<std_unique_ptr_M__std_default_delete_M__>(),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<std_unique_ptr_M__std_default_delete_M__>,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___ {}
impl Destructible for std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_false_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_alternative_22(
    all: LvalueRef<std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<std_unique_ptr_M__std_default_delete_M__> {
    let all = all.as_ptr()
        as *mut std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_39(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___>(
                )),
            )))
            .as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_39(
    all: LvalueRef<std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<std_unique_ptr_M__std_default_delete_M__> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<std_unique_ptr_M__std_default_delete_M__>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_21(
    all: LvalueRef<std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<N> {
    let all = all.as_ptr()
        as *mut std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<N>,
    ) {
        let args = args.as_ptr() as *mut N;
        std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::construct_1(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let args = args.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::construct_3(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        (&raw mut (*this).__index).write(1_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::construct_2(
            &raw mut (*this).__all,
            index,
        );
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub __all: std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::constructor_1(
            &raw mut (*this).__all,
        );
        (&raw mut (*this).__index).write((18446744073709551615 as usize) as u8);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___  ;
        std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::__destroy_7_0 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn __destroy_7_0(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___  ;
        {
            if ((*this).__index as u64) == (0_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_21(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut N;
            } else {
                std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::__destroy_7_1 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_1(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___  ;
        {
            if ((*this).__index as u64) == (1_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                <std_unique_ptr_M__std_default_delete_M__ as Destructible>::destroy(
                    LvalueRef::bind(
                        &raw mut (*((__cpp2rust_alternative_22(LvalueRef::bind(&mut (*this).__all)))
                            .as_ptr()
                            as *mut std_unique_ptr_M__std_default_delete_M__)),
                    ),
                );
            } else {
                std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::__destroy_7_2 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_2(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___  ;
        {}
    }
}
impl Destructible
    for std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___  ;
        std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::__reset(
            LvalueRef::bind(this),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
    }
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {}
pub unsafe fn get_40(
    v: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<std_unique_ptr_M__std_default_delete_M__> {
    let v = v.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
    if (std_variant_N__std_unique_ptr_M__std_default_delete_M___::index(LvalueRef::bind(
        &raw const (*v),
    ))) != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_22(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut std_unique_ptr_M__std_default_delete_M__,
    );
}
pub unsafe fn get_41(
    v: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<N> {
    let v = v.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___;
    if (std_variant_N__std_unique_ptr_M__std_default_delete_M___::index(LvalueRef::bind(
        &raw const (*v),
    ))) != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_21(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut N,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct N {
    pub v: f64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct M {
    pub l: std_variant_N__std_unique_ptr_M__std_default_delete_M___,
}
impl M {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<M>) {
        let _a0 = _a0.as_ptr() as *mut M;
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_3(
            &raw mut (*this).l,
            RvalueRef::bind(&mut (*_a0).l),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::construct_1(&raw mut (*this).l);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        e,
        std_variant_N__std_unique_ptr_M__std_default_delete_M___,
        |e| {
            temporary!(__tmp_2: N = ZeroInitialization::zero_init());
            temporary!(__tmp_1: M = ZeroInitialization::zero_init());
            temporary!(__tmp_0: std_unique_ptr_M__std_default_delete_M__ = ZeroInitialization::zero_init());
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_4_3(
                e,
                RvalueRef::bind(temporary!(__tmp_0, {
                    temporary!(__tmp_1, {
                        std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_4_2(
                            &raw mut (*&raw mut __tmp_1).l,
                            RvalueRef::bind(temporary!(__tmp_2 = N { v: 2_f64 })),
                        );
                    });
                    make_unique_2(&raw mut __tmp_0, RvalueRef::bind(&mut __tmp_1))
                })),
            )
        }
    );
    object!(
        f,
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_3(RvalueRef::bind(
            &mut e
        ))
    );
    {
        temporary!(__tmp_3: N = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_3 = N { v: 3_f64 });
            std_variant_N__std_unique_ptr_M__std_default_delete_M___ :: operator_assign_11_struct_N_0_0_0 ( LvalueRef::bind(&raw mut e ) , RvalueRef ::bind ( & mut __tmp_3 ) , )
        }
    };
    {
        match ({
            let mut __tmp_5 = {
                (*((get_41(LvalueRef::bind(
                    &mut (*std_unique_ptr_M__std_default_delete_M__::operator_arrow(
                        LvalueRef::bind(
                            &raw const (*((get_40(LvalueRef::bind(&mut f))).as_ptr()
                                as *mut std_unique_ptr_M__std_default_delete_M__)),
                        ),
                    ))
                    .l,
                )))
                .as_ptr() as *mut N))
                    .v
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_5);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_4,) => {
                (*__tmp_4).put((*((get_41(LvalueRef::bind(&mut e))).as_ptr() as *mut N)).v);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const variant_npos_5);
    std::cell::LazyCell::force(&*&raw const __trivial_6);
    std::cell::LazyCell::force(&*&raw const __copies_9);
    std::cell::LazyCell::force(&*&raw const __moves_12);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_15);
    std::cell::LazyCell::force(&*&raw const __move_assigns_18);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_23);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_25);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_8);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_7);
}
