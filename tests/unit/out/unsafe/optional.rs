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
pub static mut in_place_0: std::cell::LazyCell<std_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_t>::default() });
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn __cpp2rust_construct_2(object: LvalueRef<T>, args: RvalueRef<T>) {
    let object = object.as_ptr() as *mut T;
    let args = args.as_ptr() as *mut T;
    {
        let __p: *mut T = ((object) as *mut ::libc::c_void).cast();
        T::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_3(object: LvalueRef<T>, args: LvalueRef<Const<T>>) {
    let object = object.as_ptr() as *mut T;
    let args = args.as_ptr() as *const T;
    {
        let __p: *mut T = ((object) as *mut ::libc::c_void).cast();
        T::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_4(object: LvalueRef<T>, args: RvalueRef<i32>) {
    let object = object.as_ptr() as *mut T;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut T = ((object) as *mut ::libc::c_void).cast();
        T::constructor_1(__p, *args);
        __p
    };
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
pub static mut nullopt_5: std::cell::LazyCell<std_nullopt_t> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_nullopt_t = ZeroInitialization::zero_init();
            std_nullopt_t::constructor_1(&raw mut __v, 0);
            __v
        }
    });
impl std_optional_int_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std_cpp2rust_optional_storage_int__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
    }
}
static mut trivial__7: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_int_ {
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn operator_assign_11(
        this: LvalueRef<Self>,
        mut _a0: std_nullopt_t,
    ) -> LvalueRef<std_optional_int_> {
        let this = this.as_ptr() as *mut std_optional_int_;
        std_optional_int_::reset(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_optional_int_;
        if (*this).__base.has_value_ {
            (*this).__base.has_value_ = false;
        }
    }
    pub unsafe fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std_optional_int_;
        return LvalueRef::bind(&(*this).__base.anon_6.value_);
    }
    pub unsafe fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_optional_int_;
        return LvalueRef::bind(&mut (*this).__base.anon_6.value_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_int_;
        return (*this).__base.has_value_;
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_int_;
        return (*this).__base.has_value_;
    }
    pub unsafe fn value_or_34_int(this: LvalueRef<Const<Self>>, other: RvalueRef<i32>) -> i32 {
        let this = this.as_ptr() as *const std_optional_int_;
        let other = other.as_ptr() as *mut i32;
        if (*this).__base.has_value_ {
            return (*this).__base.anon_6.value_;
        }
        return (*other) as i32;
    }
}
impl std_optional_std_basic_string_char__ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: *const [libc::c_char; 6]) {
        std_cpp2rust_optional_storage_std_basic_string_char___false_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            value,
        );
    }
}
static mut trivial__11: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_optional_std_basic_string_char__ {
    pub __base: std_cpp2rust_optional_storage_std_basic_string_char___false_,
}
impl std_optional_std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_std_basic_string_char___false_::constructor_1(
            &raw mut (*this).__base,
        );
    }
    pub unsafe fn operator_arrow_23(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *mut std_optional_std_basic_string_char__;
        return &raw mut (*(&raw const (*this).__base.anon_9.value_)
            .cast_mut()
            .cast::<Vec<libc::c_char>>());
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_std_basic_string_char__;
        return (*this).__base.has_value_;
    }
    pub unsafe fn value_or_35_const_char__ref_arr5arr(
        this: RvalueRef<Self>,
        __return: *mut Vec<libc::c_char>,
        other: *const [libc::c_char; 5],
    ) {
        let this = this.as_ptr() as *mut std_optional_std_basic_string_char__;
        if (*this).__base.has_value_ {
            __return.write(std::mem::replace(
                &mut (*(&raw const (*this).__base.anon_9.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
                vec![0],
            ));
            return;
        }
        __return.write({
            let mut __tmp_0 = { (*other).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_0,
                (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
}
static mut trivial__14: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_optional_T_ {
    pub __base: std_cpp2rust_optional_storage_T__false_,
}
impl std_optional_T_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_T__false_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std_optional_T_>>) {
        let other = other.as_ptr() as *const std_optional_T_;
        std_cpp2rust_optional_storage_T__false_::constructor_1(&raw mut (*this).__base);
        if (*other).__base.has_value_ {
            std_optional_T_::construct_36_const_struct_T_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*(&raw const (*other).__base.anon_13.value_)
                        .cast_mut()
                        .cast::<T>()),
                ),
            );
        }
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_optional_T_;
        if (*this).__base.has_value_ {
            (*this).__base.has_value_ = false;
            <T as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).__base.anon_13.value_)
                    .cast_mut()
                    .cast::<T>()),
            ));
        }
    }
    pub unsafe fn operator_arrow_23(this: LvalueRef<Self>) -> *mut T {
        let this = this.as_ptr() as *mut std_optional_T_;
        return &raw mut (*(&raw const (*this).__base.anon_13.value_)
            .cast_mut()
            .cast::<T>());
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_T_;
        return (*this).__base.has_value_;
    }
    pub unsafe fn value_31(this: LvalueRef<Self>) -> LvalueRef<T> {
        let this = this.as_ptr() as *mut std_optional_T_;
        std_optional_T_::check(LvalueRef::bind((this).cast_const()));
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_13.value_)
                .cast_mut()
                .cast::<T>()),
        );
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_optional_T_;
        if !((*this).__base.has_value_) {
            std::process::abort();
        }
    }
    pub unsafe fn operator_assign_15_struct_T_0(
        this: LvalueRef<Self>,
        value: RvalueRef<T>,
    ) -> LvalueRef<std_optional_T_> {
        let this = this.as_ptr() as *mut std_optional_T_;
        let value = value.as_ptr() as *mut T;
        if (*this).__base.has_value_ {
            assign!(
                (*(&raw const (*this).__base.anon_13.value_)
                    .cast_mut()
                    .cast::<T>()) = *value
            );
        } else {
            std_optional_T_::construct_36_struct_T(LvalueRef::bind(this), RvalueRef::bind(value));
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_18_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<T> {
        let this = this.as_ptr() as *mut std_optional_T_;
        let args = args.as_ptr() as *mut i32;
        std_optional_T_::reset(LvalueRef::bind(this));
        std_optional_T_::construct_36_int(LvalueRef::bind(this), RvalueRef::bind(args));
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_13.value_)
                .cast_mut()
                .cast::<T>()),
        );
    }
    unsafe fn construct_36_struct_T(this: LvalueRef<Self>, args: RvalueRef<T>) {
        let this = this.as_ptr() as *mut std_optional_T_;
        let args = args.as_ptr() as *mut T;
        __cpp2rust_construct_2(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_13.value_)
                    .cast_mut()
                    .cast::<T>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
    unsafe fn construct_36_const_struct_T_ref(this: LvalueRef<Self>, args: LvalueRef<Const<T>>) {
        let this = this.as_ptr() as *mut std_optional_T_;
        let args = args.as_ptr() as *const T;
        __cpp2rust_construct_3(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_13.value_)
                    .cast_mut()
                    .cast::<T>()),
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
    unsafe fn construct_36_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_optional_T_;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_4(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_13.value_)
                    .cast_mut()
                    .cast::<T>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
}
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
pub static mut cpp2rust_is_trivial_optional_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_optional_15: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_6).write(anon_6 { value_: (*args) });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_6 {
    pub none_: libc::c_char,
    pub value_: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    pub anon_6: anon_6,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_6).write(anon_6 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: *const [libc::c_char; 6],
    ) {
        (&raw mut (*this).anon_9).write(anon_9 {
            value_: ::std::mem::ManuallyDrop::new({
                let mut __tmp_1 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    __tmp_1,
                    (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
                )
                .to_vec()
            }),
        });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_9 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_9 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    pub anon_9: anon_9,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_9).write(anon_9 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl Destructible for std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_cpp2rust_optional_storage_std_basic_string_char___false_;
        if (*this).has_value_ {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).anon_9.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_9));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_13 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<T>,
}
impl Default for anon_13 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_T__false_ {
    pub anon_13: anon_13,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_T__false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_13).write(anon_13 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl Destructible for std_cpp2rust_optional_storage_T__false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_cpp2rust_optional_storage_T__false_;
        if (*this).has_value_ {
            <T as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).anon_13.value_).cast_mut().cast::<T>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_13));
    }
}
impl std_optional_int_ {}
impl std_optional_std_basic_string_char__ {}
pub unsafe fn operator_eq_31(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> bool {
    let a = a.as_ptr() as *const std_optional_int_;
    let b = b.as_ptr() as *const std_optional_int_;
    return ((std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))) as i32)
        == (std_optional_int_::has_value(LvalueRef::bind(&raw const (*b))) as i32))
        && ((!(std_optional_int_::has_value(LvalueRef::bind(&raw const (*a)))))
            || ((*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const i32))
                == (*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*b))))
                    .as_ptr() as *const i32))));
}
pub unsafe fn operator_eq_32(
    a: LvalueRef<Const<std_optional_int_>>,
    mut _a1: std_nullopt_t,
) -> bool {
    let a = a.as_ptr() as *const std_optional_int_;
    return !(std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))));
}
pub unsafe fn operator_eq_33(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = a.as_ptr() as *const std_optional_int_;
    let b = b.as_ptr() as *const i32;
    return (std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))))
        && ((*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*a)))).as_ptr()
            as *const i32))
            == (*b));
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
        libc::printf(c"c%d ".as_ptr() as *const libc::c_char, v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<T>>) {
        let o = o.as_ptr() as *const T;
        (&raw mut (*this).v).write((*o).v);
        libc::printf(c"cc%d ".as_ptr() as *const libc::c_char, (*this).v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<T>) {
        let o = o.as_ptr() as *mut T;
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
        libc::printf(c"m%d ".as_ptr() as *const libc::c_char, (*this).v);
    }
}
impl CopyAssignable for T {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<T>>) -> LvalueRef<T> {
        let this = this.as_ptr() as *mut T;
        let o = o.as_ptr() as *const T;
        (*this).v = (*o).v;
        libc::printf(c"a%d ".as_ptr() as *const libc::c_char, (*this).v);
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut T;
        libc::printf(c"d%d ".as_ptr() as *const libc::c_char, (*this).v);
    }
}
pub unsafe fn f_34(mut x: i32) -> std_optional_int_ {
    if (x) > (0) {
        return {
            temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
            {
                let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
                std_optional_int_::constructor_6_1(
                    &raw mut __v,
                    RvalueRef::bind(temporary!(__tmp_2 = (x) * (2))),
                );
                __v
            }
        };
    }
    return {
        let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
        std_optional_int_::constructor_2(
            &raw mut __v,
            *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_5),
        );
        __v
    };
}
pub unsafe fn g_35(__return: *mut std_optional_std_basic_string_char__, mut b: bool) {
    if !(b) {
        std_optional_std_basic_string_char__::constructor_1(__return);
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
    let mut a: std_optional_int_ = f_34(3);
    let mut b: std_optional_int_ = f_34(-1_i32);
    {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            std_optional_int_::has_value(LvalueRef::bind(&raw const a)) as i32,
            *((std_optional_int_::operator_deref_25(LvalueRef::bind(&raw mut a))).as_ptr()
                as *mut i32),
            {
                temporary!(__tmp_3 = -7_i32);
                std_optional_int_::value_or_34_int(
                    LvalueRef::bind(&raw const b),
                    RvalueRef::bind(&mut __tmp_3),
                )
            },
        )
    };
    {
        object!(s, std_optional_std_basic_string_char__, |s| g_35(s, true,));
        if std_optional_std_basic_string_char__::to_bool(LvalueRef::bind(&raw const s)) {
            libc::printf(
                c"%s %zu\n".as_ptr() as *const libc::c_char,
                (*(std_optional_std_basic_string_char__::operator_arrow_23(LvalueRef::bind(
                    &raw mut s,
                )))
                .cast_const())
                .as_ptr(),
                (*(std_optional_std_basic_string_char__::operator_arrow_23(LvalueRef::bind(
                    &raw mut s,
                )))
                .cast_const())
                .len()
                    - 1,
            );
        }
    }
    {
        temporary!(__tmp_5: std_optional_std_basic_string_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%s\n".as_ptr() as *const libc::c_char,
            (*temporary!(
                __tmp_4,
                std_optional_std_basic_string_char__::value_or_35_const_char__ref_arr5arr(
                    RvalueRef::bind(&mut (*(temporary!(__tmp_5, g_35(&raw mut __tmp_5, false,))))),
                    &raw mut __tmp_4,
                    &std::mem::transmute(*b"none\0"),
                )
            ))
            .as_ptr(),
        )
    };
    {
        object!(o, std_optional_T_::constructor_1());
        {
            temporary!(__tmp_6: T = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_6, T::constructor_1(&raw mut __tmp_6, 4));
                std_optional_T_::operator_assign_15_struct_T_0(
                    LvalueRef::bind(&raw mut o),
                    RvalueRef::bind(&mut __tmp_6),
                )
            }
        };
        object!(p, std_optional_T_::constructor_4(LvalueRef::bind(&o)));
        std_optional_T_::reset(LvalueRef::bind(&raw mut o));
        (*std_optional_T_::operator_arrow_23(LvalueRef::bind(&raw mut p))).v = 9;
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            std_optional_T_::has_value(LvalueRef::bind(&raw const o)) as i32,
            (*((std_optional_T_::value_31(LvalueRef::bind(&raw mut p))).as_ptr() as *mut T)).v,
        );
        {
            temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_7 = 7);
                std_optional_T_::emplace_18_int(
                    LvalueRef::bind(&raw mut o),
                    RvalueRef::bind(&mut __tmp_7),
                )
            }
        };
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(v, CxxVector<std_optional_int_>, |v| {
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: [ std_optional_int_ ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            v,
            ((&mut (CxxInitializerList::new(
                temporary!(__tmp_8, {
                    std_optional_int_::constructor_6_1(
                        &raw mut (*&raw mut __tmp_8)[0],
                        RvalueRef::bind(temporary!(__tmp_9 = 1)),
                    );
                    std_optional_int_::constructor_2(
                        &raw mut (*&raw mut __tmp_8)[1],
                        *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_5),
                    );
                    std_optional_int_::constructor_6_1(
                        &raw mut (*&raw mut __tmp_8)[2],
                        RvalueRef::bind(temporary!(__tmp_10 = 3)),
                    );
                }) as *const std_optional_int_,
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
                n += *((std_optional_int_::operator_deref_25(LvalueRef::bind(&raw mut (*x))))
                    .as_ptr() as *mut i32);
            }
        }
    }
    {
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            n,
            ({
                let _a: *const std_optional_int_ = &a;
                temporary!(__tmp_11 = 6);
                operator_eq_33(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_11))
            }) as i32,
            ({
                let _a: *const std_optional_int_ = &b;
                operator_eq_32(
                    LvalueRef::bind(_a),
                    *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_5),
                )
            }) as i32,
        )
    };
    std_optional_int_::operator_assign_11(
        LvalueRef::bind(&raw mut a),
        *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_5),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _a: *const std_optional_int_ = &a;
            operator_eq_31(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32,
    );
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_optional_int_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_optional_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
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
    std::cell::LazyCell::force(&*&raw const in_place_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const nullopt_5);
    std::cell::LazyCell::force(&*&raw const trivial__7);
    std::cell::LazyCell::force(&*&raw const trivial__11);
    std::cell::LazyCell::force(&*&raw const trivial__14);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_8);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_12);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_15);
}
