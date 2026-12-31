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
pub struct std_nullopt_t {
    __empty: u8,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).__empty).write(0);
    }
}
pub static mut nullopt_0: libcc2rs::LazyStatic<std_nullopt_t> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let mut __v: std_nullopt_t = ZeroInitialization::zero_init();
            std_nullopt_t::constructor_1(&raw mut __v, 0);
            __v
        }
    });
impl std_optional_int_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write((Box::leak(Box::new((*value))) as *mut i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_optional_int_ {
    value_: *mut i32,
}
impl std_optional_int_ {
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: std_nullopt_t) {
        (&raw mut (*this).value_).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std_optional_int_>>) {
        let other = (other.as_ptr() as *const std_optional_int_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        if !(((*other).value_).is_null()) {
            (*this).value_ = (Box::leak(Box::new((*(*other).value_))) as *mut i32);
        }
    }
    pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std_optional_int_>) {
        let other = (other.as_ptr() as *mut std_optional_int_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        if !(((*other).value_).is_null()) {
            (*this).value_ = (Box::leak(Box::new((*(*other).value_))) as *mut i32);
        }
    }
    pub unsafe fn operator_assign_12(
        this: LvalueRef<Self>,
        mut _a0: std_nullopt_t,
    ) -> LvalueRef<std_optional_int_> {
        let this = (this.as_ptr() as *mut std_optional_int_);
        std_optional_int_::reset(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_int_);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).value_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_deref_25(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_optional_int_);
        return LvalueRef::bind(&(*(*this).value_));
    }
    pub unsafe fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_optional_int_);
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_optional_int_);
        return !(((*this).value_).is_null());
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_optional_int_);
        return !(((*this).value_).is_null());
    }
    pub unsafe fn value_or_35_int(this: LvalueRef<Const<Self>>, other: RvalueRef<i32>) -> i32 {
        let this = (this.as_ptr() as *const std_optional_int_);
        let other = (other.as_ptr() as *mut i32);
        if !(((*this).value_).is_null()) {
            return (*(*this).value_);
        }
        return ((*other) as i32);
    }
}
impl Destructible for std_optional_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_int_);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std_optional_std_basic_string_char__ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: *const [libc::c_char; 6]) {
        (&raw mut (*this).value_).write(
            (Box::leak(Box::new({
                let mut __tmp_0 = { (*value).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_0),
                    (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
                )
                .to_vec()
            })) as *mut Vec<libc::c_char>),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_optional_std_basic_string_char__ {
    value_: *mut Vec<libc::c_char>,
}
impl std_optional_std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_arrow_24(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__);
        return (*this).value_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_optional_std_basic_string_char__);
        return !(((*this).value_).is_null());
    }
    pub unsafe fn value_or_36_const_char__ref_arr5arr(
        this: RvalueRef<Self>,
        __return: *mut Vec<libc::c_char>,
        other: *const [libc::c_char; 5],
    ) {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__);
        if !(((*this).value_).is_null()) {
            __return.write(std::mem::replace((&mut (*(*this).value_)), vec![0]));
            return;
        }
        __return.write({
            let mut __tmp_1 = { (*other).as_ptr() };
            std::slice::from_raw_parts(
                (__tmp_1),
                (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
}
impl Destructible for std_optional_std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for std_optional_std_basic_string_char__ {
    fn default() -> Self {
        unsafe {
            std_optional_std_basic_string_char__ {
                value_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_optional_T_ {
    value_: *mut T,
}
impl std_optional_T_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std_optional_T_>>) {
        let other = (other.as_ptr() as *const std_optional_T_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        if !(((*other).value_).is_null()) {
            (*this).value_ = {
                let __p: *mut T = Box::leak(Box::new(<T>::zero_init()));
                T::constructor_2(__p, LvalueRef::bind(&(*(*other).value_)));
                __p
            };
        }
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_T_);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).value_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_arrow_24(this: LvalueRef<Self>) -> *mut T {
        let this = (this.as_ptr() as *mut std_optional_T_);
        return (*this).value_;
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_optional_T_);
        return !(((*this).value_).is_null());
    }
    pub unsafe fn value_32(this: LvalueRef<Self>) -> LvalueRef<T> {
        let this = (this.as_ptr() as *mut std_optional_T_);
        std_optional_T_::check(LvalueRef::bind((this).cast_const()));
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_optional_T_);
        if ((*this).value_).is_null() {
            std::process::abort();
        }
    }
    pub unsafe fn operator_assign_16_struct_T_0(
        this: LvalueRef<Self>,
        value: RvalueRef<T>,
    ) -> LvalueRef<std_optional_T_> {
        let this = (this.as_ptr() as *mut std_optional_T_);
        let value = (value.as_ptr() as *mut T);
        if !(((*this).value_).is_null()) {
            assign!((*(*this).value_) = (*value));
        } else {
            (*this).value_ = {
                let __p: *mut T = Box::leak(Box::new(<T>::zero_init()));
                T::constructor_3(__p, RvalueRef::bind(value));
                __p
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_19_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<T> {
        let this = (this.as_ptr() as *mut std_optional_T_);
        let args = (args.as_ptr() as *mut i32);
        std_optional_T_::reset(LvalueRef::bind(this));
        (*this).value_ = {
            let __p: *mut T = Box::leak(Box::new(<T>::zero_init()));
            T::constructor_1(__p, (*args));
            __p
        };
        return LvalueRef::bind(&mut (*(*this).value_));
    }
}
impl Destructible for std_optional_T_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_T_);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for std_optional_T_ {
    fn default() -> Self {
        unsafe {
            std_optional_T_ {
                value_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable {
    __empty: u8,
}
impl std_cpp2rust_optional_unusable {}
impl std_optional_int_ {}
impl std_optional_std_basic_string_char__ {}
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_optional_int_);
    let b = (b.as_ptr() as *const std_optional_int_);
    return ((std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))) as i32)
        == (std_optional_int_::has_value(LvalueRef::bind(&raw const (*b))) as i32))
        && ((!(std_optional_int_::has_value(LvalueRef::bind(&raw const (*a)))))
            || ((*((std_optional_int_::operator_deref_25(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const i32))
                == (*((std_optional_int_::operator_deref_25(LvalueRef::bind(&raw const (*b))))
                    .as_ptr() as *const i32))));
}
pub unsafe fn operator_eq_2(
    a: LvalueRef<Const<std_optional_int_>>,
    mut _a1: std_nullopt_t,
) -> bool {
    let a = (a.as_ptr() as *const std_optional_int_);
    return !(std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))));
}
pub unsafe fn operator_eq_3(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = (a.as_ptr() as *const std_optional_int_);
    let b = (b.as_ptr() as *const i32);
    return (std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))))
        && ((*((std_optional_int_::operator_deref_25(LvalueRef::bind(&raw const (*a)))).as_ptr()
            as *const i32))
            == (*b));
}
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
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct T {
    pub v: i32,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        libc::printf(c"c%d ".as_ptr() as *const libc::c_char, (v));
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<T>>) {
        let o = (o.as_ptr() as *const T);
        (&raw mut (*this).v).write((*o).v);
        libc::printf(c"cc%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<T>) {
        let o = (o.as_ptr() as *mut T);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
        libc::printf(c"m%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
}
impl CopyAssignable for T {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<T>>) -> LvalueRef<T> {
        let this = (this.as_ptr() as *mut T);
        let o = (o.as_ptr() as *const T);
        (*this).v = (*o).v;
        libc::printf(c"a%d ".as_ptr() as *const libc::c_char, ((*this).v));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut T);
        libc::printf(c"d%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
}
pub unsafe fn f_4(__return: *mut std_optional_int_, mut x: i32) {
    if ((x) > (0)) {
        {
            temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
            std_optional_int_::constructor_6_1(
                __return,
                RvalueRef::bind(temporary!(__tmp_2 = ((x) * (2)))),
            )
        };
        return;
    }
    std_optional_int_::constructor_2(__return, (*libcc2rs::LazyStatic::get(&raw mut nullopt_0)));
    return;
}
pub unsafe fn g_5(__return: *mut std_optional_std_basic_string_char__, mut b: bool) {
    if !(b) {
        __return.write(<std_optional_std_basic_string_char__>::default());
        return;
    }
    std_optional_std_basic_string_char__::constructor_6_1(
        __return,
        &std::mem::transmute(*b"hello\0"),
    );
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, (std_optional_int_), |a| f_4(a, 3,));
    object!(b, (std_optional_int_), |b| f_4(b, -1_i32,));
    {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            (std_optional_int_::has_value(LvalueRef::bind(&raw const a)) as i32),
            (*((std_optional_int_::operator_deref_26(LvalueRef::bind(&raw mut a))).as_ptr()
                as *mut i32)),
            ({
                temporary!(__tmp_3 = -7_i32);
                std_optional_int_::value_or_35_int(
                    LvalueRef::bind(&raw const b),
                    RvalueRef::bind(&mut __tmp_3),
                )
            }),
        )
    };
    {
        object!(s, (std_optional_std_basic_string_char__), |s| g_5(s, true,));
        if std_optional_std_basic_string_char__::to_bool(LvalueRef::bind(&raw const s)) {
            libc::printf(
                c"%s %zu\n".as_ptr() as *const libc::c_char,
                ((*(std_optional_std_basic_string_char__::operator_arrow_24(LvalueRef::bind(
                    &raw mut s,
                )))
                .cast_const())
                .as_ptr()),
                ((*(std_optional_std_basic_string_char__::operator_arrow_24(LvalueRef::bind(
                    &raw mut s,
                )))
                .cast_const())
                .len()
                    - 1),
            );
        }
    }
    {
        temporary!(__tmp_5: std_optional_std_basic_string_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%s\n".as_ptr() as *const libc::c_char,
            ((*temporary!(
                __tmp_4,
                std_optional_std_basic_string_char__::value_or_36_const_char__ref_arr5arr(
                    RvalueRef::bind(&mut (*(temporary!(__tmp_5, g_5(&raw mut __tmp_5, false,))))),
                    &raw mut __tmp_4,
                    &std::mem::transmute(*b"none\0"),
                )
            ))
            .as_ptr()),
        )
    };
    {
        let mut o: std_optional_T_ = <std_optional_T_>::default();
        let _dtor_o = DestroyGuard::new(&raw mut o);
        {
            temporary!(__tmp_6: T = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_6, T::constructor_1(&raw mut __tmp_6, 4));
                std_optional_T_::operator_assign_16_struct_T_0(
                    LvalueRef::bind(&raw mut o),
                    RvalueRef::bind(&mut __tmp_6),
                )
            })
        };
        object!(p, std_optional_T_::constructor_4(LvalueRef::bind(&o)));
        std_optional_T_::reset(LvalueRef::bind(&raw mut o));
        (*std_optional_T_::operator_arrow_24(LvalueRef::bind(&raw mut p))).v = 9;
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (std_optional_T_::has_value(LvalueRef::bind(&raw const o)) as i32),
            ((*((std_optional_T_::value_32(LvalueRef::bind(&raw mut p))).as_ptr() as *mut T)).v),
        );
        {
            temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_7 = 7);
                std_optional_T_::emplace_19_int(
                    LvalueRef::bind(&raw mut o),
                    RvalueRef::bind(&mut __tmp_7),
                )
            })
        };
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(v, (CxxVector<std_optional_int_>), |v| {
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: [ std_optional_int_ ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            (v),
            ((&mut (CxxInitializerList::new(
                (temporary!(__tmp_8, {
                    std_optional_int_::constructor_6_1(
                        &raw mut (*&raw mut __tmp_8)[0],
                        RvalueRef::bind(temporary!(__tmp_9 = 1)),
                    );
                    std_optional_int_::constructor_2(
                        &raw mut (*&raw mut __tmp_8)[1],
                        (*libcc2rs::LazyStatic::get(&raw mut nullopt_0)),
                    );
                    std_optional_int_::constructor_6_1(
                        &raw mut (*&raw mut __tmp_8)[2],
                        RvalueRef::bind(temporary!(__tmp_10 = 3)),
                    );
                }) as *const std_optional_int_),
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    let mut n: i32 = 0;
    {
        let mut __begin1: RandomAccessIterator<std_optional_int_> = (v).begin();
        let mut __end1: RandomAccessIterator<std_optional_int_> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut std_optional_int_ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_optional_int_));
            if std_optional_int_::to_bool(LvalueRef::bind(&raw const (*x))) {
                n += (*((std_optional_int_::operator_deref_26(LvalueRef::bind(&raw mut (*x))))
                    .as_ptr() as *mut i32));
            }
        }
    }
    {
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            (n),
            (({
                let _a: *const std_optional_int_ = &a;
                temporary!(__tmp_11 = 6);
                operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_11))
            }) as i32),
            (({
                let _a: *const std_optional_int_ = &b;
                operator_eq_2(
                    LvalueRef::bind(_a),
                    (*libcc2rs::LazyStatic::get(&raw mut nullopt_0)),
                )
            }) as i32),
        )
    };
    std_optional_int_::operator_assign_12(
        LvalueRef::bind(&raw mut a),
        (*libcc2rs::LazyStatic::get(&raw mut nullopt_0)),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (({
            let _a: *const std_optional_int_ = &a;
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32),
    );
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_optional_int_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_optional_int_::constructor_4(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_optional_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_optional_int_::constructor_5(__return, RvalueRef::bind(args));
    }
}
impl CopyAssignable for std_optional_T_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_T_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_T_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_T_::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_std_basic_string_char__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_std_basic_string_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut nullopt_0);
}
