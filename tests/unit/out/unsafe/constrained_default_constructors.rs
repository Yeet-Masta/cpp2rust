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
pub unsafe fn __cpp2rust_construct_1(
    object: LvalueRef<FnPtr<fn(i32) -> usize>>,
    args: LvalueRef<Const<FnPtr<fn(i32) -> usize>>>,
) {
    let object = object.as_ptr() as *mut FnPtr<fn(i32) -> usize>;
    let args = args.as_ptr() as *const FnPtr<fn(i32) -> usize>;
    construct_at_2(object, LvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_3(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *const i32;
    construct_at_4(object, LvalueRef::bind(args));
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
impl std_optional__lambda_at_constrained_default_constructors_cpp_39_12__ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<FnPtr<fn(i32) -> usize>>) {
        let value = value.as_ptr() as *mut FnPtr<fn(i32) -> usize>;
        std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , RvalueRef::bind(value )) ;
    }
}
static mut trivial__7: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_optional__lambda_at_constrained_default_constructors_cpp_39_12__ { pub __base : std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_ , }
impl std_optional__lambda_at_constrained_default_constructors_cpp_39_12__ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: LvalueRef<
            Const<std_optional__lambda_at_constrained_default_constructors_cpp_39_12__>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std_optional__lambda_at_constrained_default_constructors_cpp_39_12__;
        std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_::constructor_1(&raw mut (*this).__base) ;
        if (*other).__base.has_value_ {
            std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::construct_36_const_class__lambda_at_constrained_default_constructors_cpp_39_12__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_5 . value_ ).cast_mut().cast::<FnPtr<fn(i32 ,) -> usize > >()) ) , ) ;
        }
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_optional__lambda_at_constrained_default_constructors_cpp_39_12__;
        if (*this).__base.has_value_ {
            (*this).__base.has_value_ = false;
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).__base.anon_5.value_)
                    .cast_mut()
                    .cast::<FnPtr<fn(i32) -> usize>>()),
            ));
        }
    }
    pub unsafe fn operator_deref_24(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> usize>>> {
        let this = this.as_ptr()
            as *const std_optional__lambda_at_constrained_default_constructors_cpp_39_12__;
        return LvalueRef::bind(
            &(*(&raw const (*this).__base.anon_5.value_)
                .cast_mut()
                .cast::<FnPtr<fn(i32) -> usize>>()),
        );
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_optional__lambda_at_constrained_default_constructors_cpp_39_12__;
        return (*this).__base.has_value_;
    }
    pub unsafe fn emplace_18_const_class__lambda_at_constrained_default_constructors_cpp_39_12__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<FnPtr<fn(i32) -> usize>>>,
    ) -> LvalueRef<FnPtr<fn(i32) -> usize>> {
        let this = this.as_ptr()
            as *mut std_optional__lambda_at_constrained_default_constructors_cpp_39_12__;
        let args = args.as_ptr() as *const FnPtr<fn(i32) -> usize>;
        std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::reset(
            LvalueRef::bind(this),
        );
        std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::construct_36_const_class__lambda_at_constrained_default_constructors_cpp_39_12__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( args ) , ) ;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_5.value_)
                .cast_mut()
                .cast::<FnPtr<fn(i32) -> usize>>()),
        );
    }
    unsafe fn construct_36_const_class__lambda_at_constrained_default_constructors_cpp_39_12__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<FnPtr<fn(i32) -> usize>>>,
    ) {
        let this = this.as_ptr()
            as *mut std_optional__lambda_at_constrained_default_constructors_cpp_39_12__;
        let args = args.as_ptr() as *const FnPtr<fn(i32) -> usize>;
        __cpp2rust_construct_1(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_5.value_)
                    .cast_mut()
                    .cast::<FnPtr<fn(i32) -> usize>>()),
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
}
static mut trivial__10: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_int_ {
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_optional_int_;
        if (*this).__base.has_value_ {
            (*this).__base.has_value_ = false;
        }
    }
    pub unsafe fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std_optional_int_;
        return LvalueRef::bind(&(*this).__base.anon_9.value_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_int_;
        return (*this).__base.has_value_;
    }
    pub unsafe fn emplace_18_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_optional_int_;
        let args = args.as_ptr() as *const i32;
        std_optional_int_::reset(LvalueRef::bind(this));
        std_optional_int_::construct_36_const_int_ref(LvalueRef::bind(this), LvalueRef::bind(args));
        return LvalueRef::bind(&mut (*this).__base.anon_9.value_);
    }
    unsafe fn construct_36_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_optional_int_;
        let args = args.as_ptr() as *const i32;
        __cpp2rust_construct_3(
            LvalueRef::bind(&mut (*this).__base.anon_9.value_),
            LvalueRef::bind(args),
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
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_optional_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: RvalueRef<FnPtr<fn(i32) -> usize>>,
    ) {
        let args = args.as_ptr() as *mut FnPtr<fn(i32) -> usize>;
        (&raw mut (*this).anon_5).write(anon_5 {
            value_: ::std::mem::ManuallyDrop::new((*args).move_from()),
        });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_5 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<FnPtr<fn(i32) -> usize>>,
}
impl Default for anon_5 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_
{
    pub anon_5: anon_5,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_5).write(anon_5 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl Destructible
    for std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_  ;
        if (*this).has_value_ {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).anon_5.value_)
                    .cast_mut()
                    .cast::<FnPtr<fn(i32) -> usize>>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_5));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_9 {
    pub none_: libc::c_char,
    pub value_: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    pub anon_9: anon_9,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {}
impl std_optional__lambda_at_constrained_default_constructors_cpp_39_12__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, MoveAssignable)]
pub struct Box__lambda_at_constrained_default_constructors_cpp_39_12__ {
    pub __base: std_optional__lambda_at_constrained_default_constructors_cpp_39_12__,
}
impl Box__lambda_at_constrained_default_constructors_cpp_39_12__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<Box__lambda_at_constrained_default_constructors_cpp_39_12__>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const Box__lambda_at_constrained_default_constructors_cpp_39_12__;
        std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::constructor_4(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
    pub unsafe fn constructor_11_1(this: *mut Self, __a0: RvalueRef<FnPtr<fn(i32) -> usize>>) {
        let __a0 = __a0.as_ptr() as *mut FnPtr<fn(i32) -> usize>;
        std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::constructor_6_1(
            &raw mut (*this).__base,
            RvalueRef::bind(__a0),
        );
    }
}
impl CopyAssignable for Box__lambda_at_constrained_default_constructors_cpp_39_12__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Box__lambda_at_constrained_default_constructors_cpp_39_12__>>,
    ) -> LvalueRef<Box__lambda_at_constrained_default_constructors_cpp_39_12__> {
        let this =
            this.as_ptr() as *mut Box__lambda_at_constrained_default_constructors_cpp_39_12__;
        let o = o.as_ptr() as *const Box__lambda_at_constrained_default_constructors_cpp_39_12__;
        if ((this).cast_const()) != (o) {
            if std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::to_bool(
                LvalueRef::bind(&raw const (*o).__base),
            ) {
                std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::emplace_18_const_class__lambda_at_constrained_default_constructors_cpp_39_12__ref ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( & ( * ((std_optional__lambda_at_constrained_default_constructors_cpp_39_12__ :: operator_deref_24 ( LvalueRef::bind(&raw const ( * o ) . __base ) , ) ).as_ptr() as *const FnPtr<fn(i32 ,) -> usize > ) ) ) , ) ;
            } else {
                std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::reset(
                    LvalueRef::bind(&raw mut (*this).__base),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct Box_int_ {
    pub __base: std_optional_int_,
}
impl Box_int_ {}
impl CopyAssignable for Box_int_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Box_int_>>,
    ) -> LvalueRef<Box_int_> {
        let this = this.as_ptr() as *mut Box_int_;
        let o = o.as_ptr() as *const Box_int_;
        if ((this).cast_const()) != (o) {
            if std_optional_int_::to_bool(LvalueRef::bind(&raw const (*o).__base)) {
                std_optional_int_::emplace_18_const_int_ref(
                    LvalueRef::bind(&raw mut (*this).__base),
                    LvalueRef::bind(
                        &(*((std_optional_int_::operator_deref_24(LvalueRef::bind(
                            &raw const (*o).__base,
                        )))
                        .as_ptr() as *const i32)),
                    ),
                );
            } else {
                std_optional_int_::reset(LvalueRef::bind(&raw mut (*this).__base));
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct View_int___lambda_at_constrained_default_constructors_cpp_39_12__ {
    pub b: i32,
    pub f: Box__lambda_at_constrained_default_constructors_cpp_39_12__,
}
impl View_int___lambda_at_constrained_default_constructors_cpp_39_12__ {
    pub unsafe fn constructor_2(this: *mut Self, mut b: i32, mut f: FnPtr<fn(i32) -> usize>) {
        (&raw mut (*this).b).write(b);
        Box__lambda_at_constrained_default_constructors_cpp_39_12__::constructor_11_1(
            &raw mut (*this).f,
            RvalueRef::bind(&mut f),
        );
    }
    pub unsafe fn at(this: LvalueRef<Const<Self>>, mut i: i32) -> usize {
        let this = this.as_ptr()
            as *const View_int___lambda_at_constrained_default_constructors_cpp_39_12__;
        return {
            let _i: i32 = ((*this).b) + (i);
            (   * ((std_optional__lambda_at_constrained_default_constructors_cpp_39_12__ :: operator_deref_24 ( LvalueRef::bind(&raw const ( * this ) . f . __base ) , ) ).as_ptr() as *const FnPtr<fn(i32 ,) -> usize > )   ) .call ( _i , )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<View_int___lambda_at_constrained_default_constructors_cpp_39_12__>>,
    ) {
        let _a0 = _a0.as_ptr()
            as *const View_int___lambda_at_constrained_default_constructors_cpp_39_12__;
        (&raw mut (*this).b).write((*_a0).b);
        Box__lambda_at_constrained_default_constructors_cpp_39_12__::constructor_2(
            &raw mut (*this).f,
            LvalueRef::bind(&(*_a0).f),
        );
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<View_int___lambda_at_constrained_default_constructors_cpp_39_12__>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut View_int___lambda_at_constrained_default_constructors_cpp_39_12__;
        (&raw mut (*this).b).write((*_a0).b);
        Box__lambda_at_constrained_default_constructors_cpp_39_12__::constructor_2(
            &raw mut (*this).f,
            LvalueRef::bind(&(*_a0).f),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_ {
    pub b: View_int___lambda_at_constrained_default_constructors_cpp_39_12__,
    pub f: Box_int_,
}
impl View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_;
        View_int___lambda_at_constrained_default_constructors_cpp_39_12__::constructor_4(
            &raw mut (*this).b,
            LvalueRef::bind(&(*_a0).b),
        );
        (&raw mut (*this).f).write((*_a0).f);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_;
        View_int___lambda_at_constrained_default_constructors_cpp_39_12__::constructor_5(
            &raw mut (*this).b,
            RvalueRef::bind(&mut (*_a0).b),
        );
        (&raw mut (*this).f).write((*_a0).f);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut f: FnPtr<fn(i32) -> usize> = lambda!(
        {
            let s: Vec<libc::c_char> = std::slice::from_raw_parts(
                c"q".as_ptr(),
                (0..).take_while(|&i| *(c"q".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec();
        },
        |mut i: i32| -> usize {
            return ((s).len() - 1).wrapping_add(i as usize);
        }
    );
    let _dtor_f = DestroyGuard::new(&raw mut f);
    object!(
        v,
        View_int___lambda_at_constrained_default_constructors_cpp_39_12__::constructor_2(
            3,
            f.copy_from()
        )
    );
    object!(
        w,
        View_int___lambda_at_constrained_default_constructors_cpp_39_12__::constructor_4(
            LvalueRef::bind(&v)
        )
    );
    assign!(w = v);
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        View_int___lambda_at_constrained_default_constructors_cpp_39_12__::at(
            LvalueRef::bind(&raw const v),
            4,
        ),
        View_int___lambda_at_constrained_default_constructors_cpp_39_12__::at(
            LvalueRef::bind(&raw const w),
            5,
        ),
    );
    let mut p: *mut View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_ =
        std::ptr::null_mut();
    0
}
pub unsafe fn raw_address_22(object: LvalueRef<FnPtr<fn(i32) -> usize>>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut FnPtr<fn(i32) -> usize>;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_23(object: LvalueRef<i32>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut i32;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_2(
    mut location: *mut FnPtr<fn(i32) -> usize>,
    args: LvalueRef<Const<FnPtr<fn(i32) -> usize>>>,
) -> *mut FnPtr<fn(i32) -> usize> {
    let args = args.as_ptr() as *const FnPtr<fn(i32) -> usize>;
    {
        return {
            let __p: *mut FnPtr<fn(i32) -> usize> =
                (raw_address_22(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write((*args).copy_from());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_4(mut location: *mut i32, args: LvalueRef<Const<i32>>) -> *mut i32 {
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut i32 = (raw_address_23(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(*args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_0);
    std::cell::LazyCell::force(&*&raw const trivial__7);
    std::cell::LazyCell::force(&*&raw const trivial__10);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_8);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_11);
}
