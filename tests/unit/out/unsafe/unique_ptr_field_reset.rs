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
pub struct std_default_delete_Data_ {
    __empty: u8,
}
impl std_default_delete_Data_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Data) {
        let this = (this.as_ptr() as *const std_default_delete_Data_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Data>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Data,
        _a1: LvalueRef<std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_ {
    pub pointer_: *mut Data,
}
impl std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Data) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_);
        let mut deleter: std_default_delete_Data_ = <std_default_delete_Data_>::default();
        std_default_delete_Data_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Data) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_);
        let mut old: *mut Data = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_Data_ptr_struct_std_default_delete_struct_Data__1(
        this: LvalueRef<Self>,
        mut p: *mut Data,
        _a1: LvalueRef<std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_>,
    ) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_);
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_);
        std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_Data__std_default_delete_Data__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Data__std_default_delete_Data__ {
    data_: std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_,
}
impl std_unique_ptr_Data__std_default_delete_Data__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Data__std_default_delete_Data__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_Data__std_default_delete_Data__);
        std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Data__std_default_delete_Data__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Data {
        let this = (this.as_ptr() as *const std_unique_ptr_Data__std_default_delete_Data__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Data {
        let this = (this.as_ptr() as *mut std_unique_ptr_Data__std_default_delete_Data__);
        let mut p: *mut Data = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut Data) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Data__std_default_delete_Data__);
        std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_Data__std_default_delete_Data__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Data__std_default_delete_Data__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Data = (*this).data_.pointer_;
                std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_Data__std_default_delete_Data__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Data__std_default_delete_Data__>,
    ) -> LvalueRef<std_unique_ptr_Data__std_default_delete_Data__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_Data__std_default_delete_Data__);
        let other = (other.as_ptr() as *mut std_unique_ptr_Data__std_default_delete_Data__);
        ({
            let _p: *mut Data = std_unique_ptr_Data__std_default_delete_Data__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_::__assign_8_struct_Data_ptr_struct_std_default_delete_struct_Data__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Data {
    pub v: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Holder {
    pub data: std_unique_ptr_Data__std_default_delete_Data__,
    pub n: i32,
}
impl Holder {
    pub unsafe fn set(this: LvalueRef<Self>, mut p: *mut Data) {
        let this = (this.as_ptr() as *mut Holder);
        std_unique_ptr_Data__std_default_delete_Data__::reset(
            LvalueRef::bind(&raw mut (*this).data),
            p,
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = (_a0.as_ptr() as *mut Holder);
        std_unique_ptr_Data__std_default_delete_Data__::constructor_6(
            &raw mut (*this).data,
            RvalueRef::bind(&mut (*_a0).data),
        );
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_Data__std_default_delete_Data__::constructor_1_1(&raw mut (*this).data);
        (&raw mut (*this).n).write(0_i32);
    }
}
pub static mut trace_0: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0 });
pub unsafe fn pick_holder_1(mut h: *mut Holder) -> *mut Holder {
    (*libcc2rs::LazyStatic::get(&raw mut trace_0)) =
        (((*libcc2rs::LazyStatic::get(&raw mut trace_0)) * (10)) + (1));
    return h;
}
pub unsafe fn make_data_2(mut v: i32) -> *mut Data {
    (*libcc2rs::LazyStatic::get(&raw mut trace_0)) =
        (((*libcc2rs::LazyStatic::get(&raw mut trace_0)) * (10)) + (2));
    return (Box::leak(Box::new(Data { v: v })) as *mut Data);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(h, Holder::constructor_1());
    h.n = 1;
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    std_unique_ptr_Data__std_default_delete_Data__::reset(
        LvalueRef::bind(&raw mut (*hp).data),
        (Box::leak(Box::new(Data { v: 3 })) as *mut Data),
    );
    assert!(
        (((*std_unique_ptr_Data__std_default_delete_Data__::operator_arrow(LvalueRef::bind(
            &raw const h.data
        ),))
        .v) == (3))
    );
    Holder::set(
        LvalueRef::bind(&raw mut h),
        (Box::leak(Box::new(Data { v: 4 })) as *mut Data),
    );
    assert!(
        (((*std_unique_ptr_Data__std_default_delete_Data__::operator_arrow(LvalueRef::bind(
            &raw const (*hp).data
        ),))
        .v) == (4))
    );
    (*std_unique_ptr_Data__std_default_delete_Data__::operator_arrow(LvalueRef::bind(
        &raw const (*hp).data,
    )))
    .v += (*hp).n;
    assert!(
        (((*std_unique_ptr_Data__std_default_delete_Data__::operator_arrow(LvalueRef::bind(
            &raw const h.data
        ),))
        .v) == (5))
    );
    std_unique_ptr_Data__std_default_delete_Data__::reset(
        LvalueRef::bind(&raw mut (*pick_holder_1(hp)).data),
        make_data_2(6),
    );
    assert!(
        (((*libcc2rs::LazyStatic::get(&raw mut trace_0)) == (12))
            && (((*std_unique_ptr_Data__std_default_delete_Data__::operator_arrow(
                LvalueRef::bind(&raw const h.data),
            ))
            .v) == (6)))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut trace_0);
}
