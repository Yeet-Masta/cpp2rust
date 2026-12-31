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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_M_ {
    __empty: u8,
}
impl std_default_delete_M_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut M) {
        let this = (this.as_ptr() as *const std_default_delete_M_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(((::std::mem::size_of::<M>()) > (0_usize)), "sizeof(T) > 0");;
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
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_);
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
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_);
        let mut deleter: std_default_delete_M_ = <std_default_delete_M_>::default();
        std_default_delete_M_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut M) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_);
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
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_);
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_);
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
    pub unsafe fn constructor_1_1(this: *mut Self) {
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
        let other = (other.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__);
        std___unique_ptr_data_M_ptr__std_default_delete_M___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_M__std_default_delete_M__::release(LvalueRef::bind(&raw mut (*other))),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut M {
        let this = (this.as_ptr() as *const std_unique_ptr_M__std_default_delete_M__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut M {
        let this = (this.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__);
        let mut p: *mut M = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_M__std_default_delete_M__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut M = (*this).data_.pointer_;
                std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_M__std_default_delete_M__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) -> LvalueRef<std_unique_ptr_M__std_default_delete_M__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__);
        let other = (other.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__);
        ({
            let _p: *mut M = std_unique_ptr_M__std_default_delete_M__::release(LvalueRef::bind(
                &raw mut (*other),
            ));
            let _arg1: *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__assign_8_struct_M_ptr_struct_std_default_delete_struct_M__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_M__std_default_delete_M__,
    args: RvalueRef<M>,
) {
    let args = (args.as_ptr() as *mut M);
    std_unique_ptr_M__std_default_delete_M__::constructor_3_2(__return, {
        let __p: *mut M = Box::leak(Box::new(<M>::zero_init()));
        M::constructor_3(__p, RvalueRef::bind(args));
        __p
    });
    return;
}
pub static mut variant_npos_1: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).__all).write(
            <std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>::default(
            ),
        );
        (&raw mut (*this).index_).write(0_usize);
        (*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all))).as_ptr()
            as *mut *mut N)) = (Box::leak(Box::<N>::new(<N>::default())) as *mut N);
    }
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<N>) {
        let value = (value.as_ptr() as *mut N);
        (&raw mut (*this).__all).write(
            <std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>::default(
            ),
        );
        (&raw mut (*this).index_).write((0_u64 as usize));
        (*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all))).as_ptr()
            as *mut *mut N)) = (Box::leak(Box::new((*value))) as *mut N);
    }
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        value: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let value = (value.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__);
        (&raw mut (*this).__all).write(
            <std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>::default(
            ),
        );
        (&raw mut (*this).index_).write((1_u64 as usize));
        (*((__cpp2rust_alternative_3(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
            as *mut *mut std_unique_ptr_M__std_default_delete_M__)) = {
            let __p: *mut std_unique_ptr_M__std_default_delete_M__ = Box::leak(Box::new(
                <std_unique_ptr_M__std_default_delete_M__>::zero_init(),
            ));
            std_unique_ptr_M__std_default_delete_M__::constructor_6(__p, RvalueRef::bind(value));
            __p
        };
    }
}
static mut __copies_4: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (false) });
static mut __moves_7: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_10: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (false) && ((true) && (false)) });
static mut __move_assigns_13: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub __all: std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___,
    index_: usize,
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let other =
            (other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        (&raw mut (*this).__all).write(
            <std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>::default(
            ),
        );
        (&raw mut (*this).index_).write((*other).index_);
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_22_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this =
            (this.as_ptr() as *const std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        return (*this).index_;
    }
    pub unsafe fn operator_assign_12_struct_N_0_0_0(
        this: LvalueRef<Self>,
        value: RvalueRef<N>,
    ) -> LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___> {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        let value = (value.as_ptr() as *mut N);
        if (((*this).index_) == (0_u64 as usize)) {
            (*(*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                as *mut *mut N))) = (*value);
        } else {
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::emplace_13_0_struct_N_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_13_0_struct_N_0(
        this: LvalueRef<Self>,
        args: RvalueRef<N>,
    ) -> LvalueRef<N> {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        let args = (args.as_ptr() as *mut N);
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::__destroy_20_0(LvalueRef::bind(
            this,
        ));
        (*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all))).as_ptr()
            as *mut *mut N)) = (Box::leak(Box::new((*args))) as *mut N);
        (*this).index_ = (0_u64 as usize);
        return LvalueRef::bind(
            &mut (*(*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                as *mut *mut N))),
        );
    }
    unsafe fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        {
            if (((*this).index_) == (0_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p = (*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut *mut N));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut N)) = std::ptr::null_mut();
            } else {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__destroy_20_1(
                    LvalueRef::bind(this),
                );
            }
        }
    }
    unsafe fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        {
            if (((*this).index_) == (1_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p =
                        (*((__cpp2rust_alternative_3(LvalueRef::bind(&mut (*this).__all.__base)))
                            .as_ptr()
                            as *mut *mut std_unique_ptr_M__std_default_delete_M__));
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_3(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut std_unique_ptr_M__std_default_delete_M__)) = std::ptr::null_mut();
            } else {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__destroy_20_2(
                    LvalueRef::bind(this),
                );
            }
        }
    }
    unsafe fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        {}
    }
    unsafe fn __move_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        let other =
            (other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        {
            if (((*other).index_) == (0_u64 as usize)) {
                (*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut N)) = (Box::leak(Box::new(
                    (*(*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*other).__all))).as_ptr()
                        as *mut *mut N))),
                )) as *mut N);
            } else {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_22_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        let other =
            (other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        {
            if (((*other).index_) == (1_u64 as usize)) {
                (*((__cpp2rust_alternative_3(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut std_unique_ptr_M__std_default_delete_M__)) = {
                    let __p: *mut std_unique_ptr_M__std_default_delete_M__ = Box::leak(Box::new(
                        <std_unique_ptr_M__std_default_delete_M__>::zero_init(),
                    ));
                    std_unique_ptr_M__std_default_delete_M__::constructor_6(
                        __p,
                        RvalueRef::bind(
                            &mut (*(*((__cpp2rust_alternative_3(LvalueRef::bind(
                                &mut (*other).__all.__base,
                            )))
                            .as_ptr()
                                as *mut *mut std_unique_ptr_M__std_default_delete_M__))),
                        ),
                    );
                    __p
                };
            } else {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_22_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        let other =
            (other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        {}
    }
    unsafe fn __assign_moved_25_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        let other =
            (other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        {
            if (((*this).index_) == (0_u64 as usize)) {
                (*(*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut N))) =
                    (*(*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*other).__all))).as_ptr()
                        as *mut *mut N)));
            } else {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__assign_moved_25_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_25_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        let other =
            (other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        {
            if (((*this).index_) == (1_u64 as usize)) {
                ({
                    let _other: *mut std_unique_ptr_M__std_default_delete_M__ =
                        &mut (*(*((__cpp2rust_alternative_3(LvalueRef::bind(
                            &mut (*other).__all.__base,
                        )))
                        .as_ptr()
                            as *mut *mut std_unique_ptr_M__std_default_delete_M__)));
                    assign!(
                        (*(*((__cpp2rust_alternative_3(LvalueRef::bind(&mut (*this).__all.__base),))
                            .as_ptr()
                            as *mut *mut std_unique_ptr_M__std_default_delete_M__))) =
                            RvalueRef(*_other)
                    )
                });
            } else {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__assign_moved_25_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_25_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        let other =
            (other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        {}
    }
}
impl Destructible for std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::__destroy_20_0(LvalueRef::bind(
            this,
        ));
    }
}
impl MoveAssignable for std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) -> LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___> {
        let this = (this.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        let other =
            (other.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
        if (((*this).index_) == ((*other).index_)) {
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::__assign_moved_25_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::__destroy_20_0(
                LvalueRef::bind(this),
            );
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_22_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
            (*this).index_ = (*other).index_;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_unusable {
    __empty: u8,
}
impl std___cpp2rust_unusable {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___ {
    pub __base: std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___,
    pub value: *mut N,
}
impl Upcast<std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___>
    for std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___,
    ) -> *mut std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>
    for std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___,
    ) -> *mut std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___,
            __base
        )
            as *mut std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___)
    }
}
impl Upcast<std___cpp2rust_alternatives_2_>
    for std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___,
    ) -> *mut std___cpp2rust_alternatives_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_alternatives_2_)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>
    for std___cpp2rust_alternatives_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_2_,
    ) -> *mut std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___,
            __base.__base
        )
            as *mut std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___)
    }
}
impl std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___ { __base : <std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___ >::default() , value : std::ptr::null_mut() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___ {
    pub __base: std___cpp2rust_alternatives_2_,
    pub value: *mut std_unique_ptr_M__std_default_delete_M__,
}
impl Upcast<std___cpp2rust_alternatives_2_>
    for std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___,
    ) -> *mut std___cpp2rust_alternatives_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_2_)
    }
}
impl Downcast<std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___>
    for std___cpp2rust_alternatives_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_2_,
    ) -> *mut std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___,
            __base
        ) as *mut std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___)
    }
}
impl std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_2_ {
    __empty: u8,
}
impl std___cpp2rust_alternatives_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_2_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_alternatives_2_ { __empty: 0 } }
    }
}
pub unsafe fn __cpp2rust_alternative_2(
    all: LvalueRef<std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<*mut N> {
    let all = (all.as_ptr()
        as *mut std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___);
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_3(
    all: LvalueRef<std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<*mut std_unique_ptr_M__std_default_delete_M__> {
    let all = (all.as_ptr()
        as *mut std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___);
    return LvalueRef::bind(&mut (*all).value);
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {}
pub unsafe fn get_16(
    v: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<std_unique_ptr_M__std_default_delete_M__> {
    let v = (v.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
    if ((std_variant_N__std_unique_ptr_M__std_default_delete_M___::index(LvalueRef::bind(
        &raw const (*v),
    ))) != (1_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        &mut (*(*((__cpp2rust_alternative_3(LvalueRef::bind(&mut (*v).__all.__base))).as_ptr()
            as *mut *mut std_unique_ptr_M__std_default_delete_M__))),
    );
}
pub unsafe fn get_17(
    v: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<N> {
    let v = (v.as_ptr() as *mut std_variant_N__std_unique_ptr_M__std_default_delete_M___);
    if ((std_variant_N__std_unique_ptr_M__std_default_delete_M___::index(LvalueRef::bind(
        &raw const (*v),
    ))) != (0_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        &mut (*(*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*v).__all))).as_ptr()
            as *mut *mut N))),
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
        let _a0 = (_a0.as_ptr() as *mut M);
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_3(
            &raw mut (*this).l,
            RvalueRef::bind(&mut (*_a0).l),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_1_1(
            &raw mut (*this).l,
        );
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
        (std_variant_N__std_unique_ptr_M__std_default_delete_M___),
        |e| {
            temporary!(__tmp_2: N = ZeroInitialization::zero_init());
            temporary!(__tmp_1: M = ZeroInitialization::zero_init());
            temporary!(__tmp_0: std_unique_ptr_M__std_default_delete_M__ = ZeroInitialization::zero_init());
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_4_3(
                e,
                RvalueRef::bind(temporary!(
                    __tmp_0,
                    ({
                        temporary!(__tmp_1, {
                            std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_4_2(&raw mut (*&raw mut __tmp_1).l, RvalueRef::bind(temporary!(__tmp_2 = N { v : 2_f64 , } ) )) ;
                        });
                        make_unique_0(&raw mut __tmp_0, RvalueRef::bind(&mut __tmp_1))
                    })
                )),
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
        ({
            temporary!(__tmp_3 = N { v: 3_f64 });
            std_variant_N__std_unique_ptr_M__std_default_delete_M___ :: operator_assign_12_struct_N_0_0_0 ( LvalueRef::bind(&raw mut e ) , RvalueRef ::bind ( & mut __tmp_3 ) , )
        })
    };
    {
        match (({
            let mut __tmp_5 = {
                (*((get_17(LvalueRef::bind(
                    &mut (*std_unique_ptr_M__std_default_delete_M__::operator_arrow(
                        LvalueRef::bind(
                            &raw const (*((get_16(LvalueRef::bind(&mut f))).as_ptr()
                                as *mut std_unique_ptr_M__std_default_delete_M__)),
                        ),
                    ))
                    .l,
                )))
                .as_ptr() as *mut N))
                    .v
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_5));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_4,) => {
                (*__tmp_4).put(((*((get_17(LvalueRef::bind(&mut e))).as_ptr() as *mut N)).v));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut variant_npos_1);
    libcc2rs::LazyStatic::get(&raw mut __copies_4);
    libcc2rs::LazyStatic::get(&raw mut __moves_7);
    libcc2rs::LazyStatic::get(&raw mut __copy_assigns_10);
    libcc2rs::LazyStatic::get(&raw mut __move_assigns_13);
}
