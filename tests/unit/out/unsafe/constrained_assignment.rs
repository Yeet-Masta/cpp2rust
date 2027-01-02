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
pub struct std_ranges___access__Begin {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__End {
    __empty: EmptyObject,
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
pub static mut begin_1: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_2: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_3: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_4: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_single_view_S__ {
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
pub static mut advance_5: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: EmptyObject,
}
pub static mut prev_6: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges___detail___box_S_ {
    _M_value: S,
}
impl std_ranges___detail___box_S_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, t_: LvalueRef<Const<S>>) {
        let t_ = t_.as_ptr() as *const S;
        S::constructor_2(&raw mut (*this)._M_value, LvalueRef::bind(t_));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std_ranges___detail___box_S_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_ranges___detail___box_S_;
        S::constructor_2(&raw mut (*this)._M_value, LvalueRef::bind(&(*_a0)._M_value));
    }
    pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std_ranges___detail___box_S_>) {
        let _a0 = _a0.as_ptr() as *mut std_ranges___detail___box_S_;
        S::constructor_2(&raw mut (*this)._M_value, LvalueRef::bind(&(*_a0)._M_value));
    }
    pub unsafe fn operator_arrow_16(this: LvalueRef<Self>) -> *mut S {
        let this = this.as_ptr() as *mut std_ranges___detail___box_S_;
        return &mut (*this)._M_value;
    }
}
impl Default for std_ranges___detail___box_S_ {
    fn default() -> Self {
        unsafe {
            std_ranges___detail___box_S_ {
                _M_value: <S>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_single_view_S_ {
    pub __base: EmptyBase<std_ranges_view_interface_std_ranges_single_view_S__>,
    _M_value: std_ranges___detail___box_S_,
}
impl std_ranges_single_view_S_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, t_: LvalueRef<Const<S>>) {
        let t_ = t_.as_ptr() as *const S;
        std_ranges___detail___box_S_::constructor_2(&raw mut (*this)._M_value, LvalueRef::bind(t_));
    }
    pub unsafe fn begin_5(this: LvalueRef<Self>) -> *mut S {
        let this = this.as_ptr() as *mut std_ranges_single_view_S_;
        return std_ranges_single_view_S_::data_10(LvalueRef::bind(this));
    }
    pub unsafe fn data_10(this: LvalueRef<Self>) -> *mut S {
        let this = this.as_ptr() as *mut std_ranges_single_view_S_;
        return std_ranges___detail___box_S_::operator_arrow_16(LvalueRef::bind(
            &raw mut (*this)._M_value,
        ));
    }
    pub unsafe fn constructor_6(this: *mut Self, _a0: LvalueRef<Const<std_ranges_single_view_S_>>) {
        let _a0 = _a0.as_ptr() as *const std_ranges_single_view_S_;
        std_ranges___detail___box_S_::constructor_5(
            &raw mut (*this)._M_value,
            LvalueRef::bind(&(*_a0)._M_value),
        );
    }
    pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std_ranges_single_view_S_>) {
        let _a0 = _a0.as_ptr() as *mut std_ranges_single_view_S_;
        std_ranges___detail___box_S_::constructor_6(
            &raw mut (*this)._M_value,
            RvalueRef::bind(&mut (*_a0)._M_value),
        );
    }
}
impl Default for std_ranges_single_view_S_ {
    fn default() -> Self {
        unsafe {
            std_ranges_single_view_S_ {
                __base: EmptyBase::new(
                    <std_ranges_view_interface_std_ranges_single_view_S__>::default(),
                ),
                _M_value: <std_ranges___detail___box_S_>::default(),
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
    pub unsafe fn operator_call_1_struct_S_ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_single_view_S_,
        e_: LvalueRef<S>,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__Single;
        let e_ = e_.as_ptr() as *mut S;
        std_ranges_single_view_S_::constructor_2(__return, LvalueRef::bind(e_));
        return;
    }
}
pub static mut single_7: std::cell::LazyCell<std_ranges_views__Single> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Single>::default() });
pub static mut elements_8: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_9: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct S {
    pub n: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<S>>) {
        let o = o.as_ptr() as *const S;
        (&raw mut (*this).n).write(((*o).n) + (1));
    }
}
impl Default for S {
    fn default() -> Self {
        unsafe { S { n: 4 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Box_S_ {
    pub value: S,
}
impl Box_S_ {
    pub unsafe fn constructor_1(this: *mut Self, v: LvalueRef<Const<S>>) {
        let v = v.as_ptr() as *const S;
        S::constructor_2(&raw mut (*this).value, LvalueRef::bind(v));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Box_S_>>) {
        let _a0 = _a0.as_ptr() as *const Box_S_;
        S::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Box_S_>) {
        let _a0 = _a0.as_ptr() as *mut Box_S_;
        S::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Holder_S_ {
    pub box_: Box_S_,
    pub k: i32,
}
impl Holder_S_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Holder_S_>>) {
        let _a0 = _a0.as_ptr() as *const Holder_S_;
        Box_S_::constructor_2(&raw mut (*this).box_, LvalueRef::bind(&(*_a0).box_));
        (&raw mut (*this).k).write((*_a0).k);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder_S_>) {
        let _a0 = _a0.as_ptr() as *mut Holder_S_;
        Box_S_::constructor_3(&raw mut (*this).box_, RvalueRef::bind(&mut (*_a0).box_));
        (&raw mut (*this).k).write((*_a0).k);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Holder_S_, |a| {
        temporary!(__tmp_0: S = ZeroInitialization::zero_init());
        {
            Box_S_::constructor_1(
                &raw mut (*a).box_,
                LvalueRef::bind(temporary!(__tmp_0 = <S>::default())),
            );
            (&raw mut (*a).k).write(0);
        }
    });
    object!(b, Holder_S_, |b| {
        temporary!(__tmp_1: S = ZeroInitialization::zero_init());
        {
            Box_S_::constructor_1(
                &raw mut (*b).box_,
                LvalueRef::bind(temporary!(__tmp_1 = <S>::default())),
            );
            (&raw mut (*b).k).write(5);
        }
    });
    b.box_.value.n = 9;
    assign!(a = b);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        a.box_.value.n,
        a.k,
    );
    let mut obj: S = <S>::default();
    object!(x, std_ranges_single_view_S_, |x| {
        std_ranges_views__Single::operator_call_1_struct_S_ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut single_7))),
            x,
            LvalueRef::bind(&mut obj),
        )
    });
    object!(
        y,
        std_ranges_single_view_S_::constructor_6(LvalueRef::bind(&x))
    );
    assign!(y = x);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std_ranges_single_view_S_::begin_5(LvalueRef::bind(&raw mut y))).n,
    );
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const begin_1);
    std::cell::LazyCell::force(&*&raw const end_2);
    std::cell::LazyCell::force(&*&raw const size_3);
    std::cell::LazyCell::force(&*&raw const empty_4);
    std::cell::LazyCell::force(&*&raw const advance_5);
    std::cell::LazyCell::force(&*&raw const prev_6);
    std::cell::LazyCell::force(&*&raw const single_7);
    std::cell::LazyCell::force(&*&raw const elements_8);
    std::cell::LazyCell::force(&*&raw const elements_9);
}
