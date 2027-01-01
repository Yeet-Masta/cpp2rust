#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut variant_npos_0: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_variant_int__Tree_ptr_ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__int__Tree_ptr_>::default());
        (&raw mut (*this).index_).write(0_u64 as usize);
        (*((__cpp2rust_alternative_1(LvalueRef::bind(&mut (*this).__all))).as_ptr()
            as *mut *mut i32)) = Box::leak(Box::new(*value)) as *mut i32;
    }
}
impl std_variant_int__Tree_ptr_ {
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<*mut Tree_>) {
        let value = value.as_ptr() as *mut *mut Tree_;
        (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__int__Tree_ptr_>::default());
        (&raw mut (*this).index_).write(1_u64 as usize);
        (*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
            as *mut *mut *mut Tree_)) = Box::leak(Box::new(*value)) as *mut *mut Tree_;
    }
}
static mut __copies_3: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_6: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_variant_int__Tree_ptr_ {
    pub __all: std___cpp2rust_alternatives_0__int__Tree_ptr_,
    index_: usize,
}
impl std_variant_int__Tree_ptr_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let other = other.as_ptr() as *const std_variant_int__Tree_ptr_;
        (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__int__Tree_ptr_>::default());
        (&raw mut (*this).index_).write((*other).index_);
        std_variant_int__Tree_ptr_::__copy_21_0(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_variant_int__Tree_ptr_>) {
        let other = other.as_ptr() as *mut std_variant_int__Tree_ptr_;
        (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__int__Tree_ptr_>::default());
        (&raw mut (*this).index_).write((*other).index_);
        std_variant_int__Tree_ptr_::__move_22_0(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_int__Tree_ptr_;
        return (*this).index_;
    }
    pub unsafe fn emplace_13_0_int_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let args = args.as_ptr() as *mut i32;
        std_variant_int__Tree_ptr_::__destroy_20_0(LvalueRef::bind(this));
        (*((__cpp2rust_alternative_1(LvalueRef::bind(&mut (*this).__all))).as_ptr()
            as *mut *mut i32)) = Box::leak(Box::new(*args)) as *mut i32;
        (*this).index_ = 0_u64 as usize;
        return LvalueRef::bind(
            &mut (*(*((__cpp2rust_alternative_1(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                as *mut *mut i32))),
        );
    }
    pub unsafe fn emplace_13_1_struct_Tree_ptrref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<*mut Tree_>,
    ) -> LvalueRef<*mut Tree_> {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let args = args.as_ptr() as *mut *mut Tree_;
        std_variant_int__Tree_ptr_::__destroy_20_0(LvalueRef::bind(this));
        (*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
            as *mut *mut *mut Tree_)) = Box::leak(Box::new(*args)) as *mut *mut Tree_;
        (*this).index_ = 1_u64 as usize;
        return LvalueRef::bind(
            &mut (*(*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all.__base)))
                .as_ptr() as *mut *mut *mut Tree_))),
        );
    }
    unsafe fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        {
            if ((*this).index_) == (0_u64 as usize) {
                (*this).index_ = 18446744073709551615 as usize;
                {
                    let __p = *((__cpp2rust_alternative_1(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut *mut i32);
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_1(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut i32)) = std::ptr::null_mut();
            } else {
                std_variant_int__Tree_ptr_::__destroy_20_1(LvalueRef::bind(this));
            }
        }
    }
    unsafe fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        {
            if ((*this).index_) == (1_u64 as usize) {
                (*this).index_ = 18446744073709551615 as usize;
                {
                    let __p =
                        *((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all.__base)))
                            .as_ptr() as *mut *mut *mut Tree_);
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut *mut Tree_)) = std::ptr::null_mut();
            } else {
                std_variant_int__Tree_ptr_::__destroy_20_2(LvalueRef::bind(this));
            }
        }
    }
    unsafe fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        {}
    }
    unsafe fn __copy_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *const std_variant_int__Tree_ptr_;
        {
            if ((*other).index_) == (0_u64 as usize) {
                (*((__cpp2rust_alternative_1(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut i32)) = Box::leak(Box::new(*__cpp2rust_alternative_15(
                    LvalueRef::bind(&(*other).__all),
                ))) as *mut i32;
            } else {
                std_variant_int__Tree_ptr_::__copy_21_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *const std_variant_int__Tree_ptr_;
        {
            if ((*other).index_) == (1_u64 as usize) {
                (*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut *mut Tree_)) = Box::leak(Box::new(*__cpp2rust_alternative_16(
                    LvalueRef::bind(&(*other).__all.__base),
                ))) as *mut *mut Tree_;
            } else {
                std_variant_int__Tree_ptr_::__copy_21_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *const std_variant_int__Tree_ptr_;
        {}
    }
    unsafe fn __move_22_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__Tree_ptr_>) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *mut std_variant_int__Tree_ptr_;
        {
            if ((*other).index_) == (0_u64 as usize) {
                (*((__cpp2rust_alternative_1(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut i32)) = Box::leak(Box::new(
                    *(*((__cpp2rust_alternative_1(LvalueRef::bind(&mut (*other).__all))).as_ptr()
                        as *mut *mut i32)),
                )) as *mut i32;
            } else {
                std_variant_int__Tree_ptr_::__move_22_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_22_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__Tree_ptr_>) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *mut std_variant_int__Tree_ptr_;
        {
            if ((*other).index_) == (1_u64 as usize) {
                (*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut *mut Tree_)) = Box::leak(Box::new(
                    *(*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*other).__all.__base)))
                        .as_ptr() as *mut *mut *mut Tree_)),
                )) as *mut *mut Tree_;
            } else {
                std_variant_int__Tree_ptr_::__move_22_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_22_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__Tree_ptr_>) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *mut std_variant_int__Tree_ptr_;
        {}
    }
    unsafe fn __emplace_copy_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *const std_variant_int__Tree_ptr_;
        {
            if ((*other).index_) != (0_u64 as usize) {
                std_variant_int__Tree_ptr_::__emplace_copy_23_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_variant_int__Tree_ptr_::emplace_13_0_int_ref_0(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        &mut (*__cpp2rust_alternative_15(LvalueRef::bind(&(*other).__all))),
                    ),
                );
            }
        }
    }
    unsafe fn __emplace_copy_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *const std_variant_int__Tree_ptr_;
        {
            if ((*other).index_) != (1_u64 as usize) {
                std_variant_int__Tree_ptr_::__emplace_copy_23_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_variant_int__Tree_ptr_::emplace_13_1_struct_Tree_ptrref_0(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        &mut (*__cpp2rust_alternative_16(LvalueRef::bind(&(*other).__all.__base))),
                    ),
                );
            }
        }
    }
    unsafe fn __emplace_copy_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *const std_variant_int__Tree_ptr_;
        {
            std_variant_int__Tree_ptr_::__destroy_20_0(LvalueRef::bind(this));
        }
    }
    unsafe fn __assign_24_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *const std_variant_int__Tree_ptr_;
        {
            if ((*this).index_) == (0_u64 as usize) {
                (*(*((__cpp2rust_alternative_1(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut i32))) =
                    *__cpp2rust_alternative_15(LvalueRef::bind(&(*other).__all));
            } else {
                std_variant_int__Tree_ptr_::__assign_24_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_24_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *const std_variant_int__Tree_ptr_;
        {
            if ((*this).index_) == (1_u64 as usize) {
                (*(*((__cpp2rust_alternative_2(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut *mut Tree_))) =
                    *__cpp2rust_alternative_16(LvalueRef::bind(&(*other).__all.__base));
            } else {
                std_variant_int__Tree_ptr_::__assign_24_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_24_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *const std_variant_int__Tree_ptr_;
        {}
    }
}
impl Destructible for std_variant_int__Tree_ptr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        std_variant_int__Tree_ptr_::__destroy_20_0(LvalueRef::bind(this));
    }
}
impl CopyAssignable for std_variant_int__Tree_ptr_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) -> LvalueRef<std_variant_int__Tree_ptr_> {
        let this = this.as_ptr() as *mut std_variant_int__Tree_ptr_;
        let other = other.as_ptr() as *const std_variant_int__Tree_ptr_;
        if ((*this).index_) == ((*other).index_) {
            std_variant_int__Tree_ptr_::__assign_24_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            std_variant_int__Tree_ptr_::__emplace_copy_23_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_0__int__Tree_ptr_ {
    pub __base: std___cpp2rust_alternatives_1__Tree_ptr_,
    pub value: *mut i32,
}
impl std___cpp2rust_alternatives_0__int__Tree_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__int__Tree_ptr_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_0__int__Tree_ptr_ {
                __base: <std___cpp2rust_alternatives_1__Tree_ptr_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_1__Tree_ptr_ {
    pub __base: EmptyBase<std___cpp2rust_alternatives_2_>,
    pub value: *mut *mut Tree_,
}
impl std___cpp2rust_alternatives_1__Tree_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__Tree_ptr_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_1__Tree_ptr_ {
                __base: EmptyBase::new(<std___cpp2rust_alternatives_2_>::default()),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_alternatives_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_alternatives_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_2_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
pub unsafe fn __cpp2rust_alternative_1(
    all: LvalueRef<std___cpp2rust_alternatives_0__int__Tree_ptr_>,
) -> LvalueRef<*mut i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_alternatives_0__int__Tree_ptr_;
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_2(
    all: LvalueRef<std___cpp2rust_alternatives_1__Tree_ptr_>,
) -> LvalueRef<*mut *mut Tree_> {
    let all = all.as_ptr() as *mut std___cpp2rust_alternatives_1__Tree_ptr_;
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_15(
    all: LvalueRef<Const<std___cpp2rust_alternatives_0__int__Tree_ptr_>>,
) -> *mut i32 {
    let all = all.as_ptr() as *const std___cpp2rust_alternatives_0__int__Tree_ptr_;
    return (*all).value;
}
pub unsafe fn __cpp2rust_alternative_16(
    all: LvalueRef<Const<std___cpp2rust_alternatives_1__Tree_ptr_>>,
) -> *mut *mut Tree_ {
    let all = all.as_ptr() as *const std___cpp2rust_alternatives_1__Tree_ptr_;
    return (*all).value;
}
impl std_variant_int__Tree_ptr_ {}
impl std_variant_int__Tree_ptr_ {}
pub unsafe fn get_17(v: LvalueRef<Const<std_variant_int__Tree_ptr_>>) -> LvalueRef<Const<i32>> {
    let v = v.as_ptr() as *const std_variant_int__Tree_ptr_;
    if (std_variant_int__Tree_ptr_::index(LvalueRef::bind(&raw const (*v)))) != (0_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(&(*__cpp2rust_alternative_15(LvalueRef::bind(&(*v).__all))));
}
pub unsafe fn get_18(
    v: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
) -> LvalueRef<Const<*mut Tree_>> {
    let v = v.as_ptr() as *const std_variant_int__Tree_ptr_;
    if (std_variant_int__Tree_ptr_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(&(*__cpp2rust_alternative_16(LvalueRef::bind(&(*v).__all.__base))));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__
{
    pub __base: FnPtr<fn(i32) -> i32>,
    pub __base_1: FnPtr<Generic>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Tree_ {
    pub value: i32,
    pub nodes: CxxVector<std_variant_int__Tree_ptr_>,
}
impl Tree_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Tree_>>) {
        let _a0 = _a0.as_ptr() as *const Tree_;
        (&raw mut (*this).value).write((*_a0).value);
        Constructor::construct(
            &raw mut (*this).nodes,
            ((&(*_a0).nodes).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Tree_>) {
        let _a0 = _a0.as_ptr() as *mut Tree_;
        (&raw mut (*this).value).write((*_a0).value);
        Constructor::construct(&raw mut (*this).nodes, ((&mut (*_a0).nodes).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(0_i32);
        Constructor::construct(&raw mut (*this).nodes, ());
    }
}
pub unsafe fn sum_19(node: LvalueRef<Const<std_variant_int__Tree_ptr_>>) -> i32 {
    let node = node.as_ptr() as *const std_variant_int__Tree_ptr_;
    let mut visitor : overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__ = overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__ { __base : FnPtr::<fn(i32 ,) -> i32 >::new ( | mut leaf : i32 , | -> i32 { unsafe { return leaf ;
} } ) .move_from() , __base_1 : lambda! ( Generic , { } , | self_: LvalueRef<Const<overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__ >>, mut tree : *mut Tree_ , | -> i32 { let self_ =  self_.as_ptr() as *const overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__  ; let mut total : i32 = ( * tree ) . value ;
;
;
{ ;
let mut __begin2 : RandomAccessIterator<std_variant_int__Tree_ptr_> = (( * tree ) . nodes ).begin() ;
;
;
let mut __end2 : RandomAccessIterator<std_variant_int__Tree_ptr_> = (( * tree ) . nodes ).end() ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin2 ).bind_lvalue() , (& mut __end2 ).bind_lvalue_const() ) { let child : *const std_variant_int__Tree_ptr_ = & ( * ((Indirection::indirection((& mut __begin2 ).bind_lvalue_const())).as_ptr() as *mut std_variant_int__Tree_ptr_ ) ) ;
;
;
total += if   ( std_variant_int__Tree_ptr_::index ( LvalueRef::bind(&raw const ( * child ) ) , ) ) == ( 0_usize )   { ( * self_ ) . __base .call (   * ((get_17 ( LvalueRef ::bind ( child ) , ) ).as_ptr() as *const i32 )   , ) } else {   { let _self_: *const overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__  = self_ ; ( * self_ ) . __base_1 .spec::<fn(LvalueRef<Const<overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__ >>,*mut Tree_ ,) -> i32 >(0) .call ( LvalueRef ::bind ( _self_ ) ,   * ((get_18 ( LvalueRef ::bind ( child ) , ) ).as_ptr() as *const *mut Tree_ )   , ) }   } ;
} } return total ;
} ) .move_from() , } ;
    return if (std_variant_int__Tree_ptr_::index(LvalueRef::bind(&raw const (*node)))) == (0_usize)
    {
        visitor
            .__base
            .call(*((get_17(LvalueRef::bind(node))).as_ptr() as *const i32))
    } else {
        {
            let _self_: *const overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__  = & visitor ;
            visitor . __base_1 .spec::<fn(LvalueRef<Const<overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__ >>,*mut Tree_ ,) -> i32 >(0) .call ( LvalueRef ::bind ( _self_ ) ,   * ((get_18 ( LvalueRef ::bind ( node ) , ) ).as_ptr() as *const *mut Tree_ )   , )
        }
    };
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct A {
    pub v: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
impl CopyAssignable for A {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<A>>) -> LvalueRef<A> {
        let this = this.as_ptr() as *mut A;
        let o = o.as_ptr() as *const A;
        (*this).v = ((*o).v) + (5);
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for A {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<A>) -> LvalueRef<A> {
        let this = this.as_ptr() as *mut A;
        let o = o.as_ptr() as *mut A;
        (*this).v = ((*o).v) + (10);
        (*o).v = -1_i32;
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct S {
    pub a: A,
}
impl S {
    pub unsafe fn copy_assign(self_: LvalueRef<S>, _a1: LvalueRef<Const<S>>) -> LvalueRef<S> {
        let self_ = self_.as_ptr() as *mut S;
        let _a1 = _a1.as_ptr() as *const S;
        {
            let _o: *const A = &(*_a1).a;
            assign!((*self_).a = *_o)
        };
        return LvalueRef::bind(self_);
    }
    pub unsafe fn move_assign(self_: LvalueRef<S>, _a1: RvalueRef<S>) -> LvalueRef<S> {
        let self_ = self_.as_ptr() as *mut S;
        let _a1 = _a1.as_ptr() as *mut S;
        {
            let _o: *mut A = &mut (*_a1).a;
            assign!((*self_).a = RvalueRef(*_o))
        };
        return LvalueRef::bind(self_);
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
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct W {
    pub w: i32,
}
impl W {
    pub unsafe fn copy_assign(self_: LvalueRef<W>, o: LvalueRef<Const<W>>) -> LvalueRef<W> {
        let self_ = self_.as_ptr() as *mut W;
        let o = o.as_ptr() as *const W;
        (*self_).w = ((*o).w) * (2);
        return LvalueRef::bind(self_);
    }
    pub unsafe fn operator_add_assign(self_: LvalueRef<W>, mut n: i32) -> LvalueRef<W> {
        let self_ = self_.as_ptr() as *mut W;
        (*self_).w += n;
        return LvalueRef::bind(self_);
    }
    pub unsafe fn operator_eq(a: LvalueRef<Const<W>>, b: LvalueRef<Const<W>>) -> bool {
        let a = a.as_ptr() as *const W;
        let b = b.as_ptr() as *const W;
        return ((*a).w) == ((*b).w);
    }
    pub unsafe fn operator_index(a: LvalueRef<Const<W>>, mut i: i32) -> i32 {
        let a = a.as_ptr() as *const W;
        return ((*a).w) + (i);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(inner, Tree_, |inner| {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_0: [ std_variant_int__Tree_ptr_ ; 2] = ZeroInitialization::zero_init());
        {
            (&raw mut (*inner).value).write(5);
            Constructor::construct(
                &raw mut (*inner).nodes,
                ((&mut (CxxInitializerList::new(
                    temporary!(__tmp_0, {
                        std_variant_int__Tree_ptr_::constructor_4_1(
                            &raw mut (*&raw mut __tmp_0)[0],
                            RvalueRef::bind(temporary!(__tmp_1 = 1)),
                        );
                        std_variant_int__Tree_ptr_::constructor_4_1(
                            &raw mut (*&raw mut __tmp_0)[1],
                            RvalueRef::bind(temporary!(__tmp_2 = 2)),
                        );
                    }) as *const std_variant_int__Tree_ptr_,
                    2,
                )))
                    .bind_parameter_object(),),
            );
        }
    });
    object!(outer, Tree_, |outer| {
        temporary!(__tmp_4: *mut Tree_ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: [ std_variant_int__Tree_ptr_ ; 2] = ZeroInitialization::zero_init());
        {
            (&raw mut (*outer).value).write(10);
            Constructor::construct(
                &raw mut (*outer).nodes,
                ((&mut (CxxInitializerList::new(
                    temporary!(__tmp_3, {
                        std_variant_int__Tree_ptr_::constructor_4_2(
                            &raw mut (*&raw mut __tmp_3)[0],
                            RvalueRef::bind(temporary!(__tmp_4 = &mut inner as *mut Tree_)),
                        );
                        std_variant_int__Tree_ptr_::constructor_4_1(
                            &raw mut (*&raw mut __tmp_3)[1],
                            RvalueRef::bind(temporary!(__tmp_5 = 3)),
                        );
                    }) as *const std_variant_int__Tree_ptr_,
                    2,
                )))
                    .bind_parameter_object(),),
            );
        }
    });
    {
        temporary!(__tmp_7: *mut Tree_ = ZeroInitialization::zero_init());
        temporary!(__tmp_6: std_variant_int__Tree_ptr_ = ZeroInitialization::zero_init());
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
            temporary!(
                __tmp_6,
                std_variant_int__Tree_ptr_::constructor_4_2(
                    &raw mut __tmp_6,
                    RvalueRef::bind(temporary!(__tmp_7 = &mut outer as *mut Tree_))
                )
            );
            sum_19(LvalueRef::bind(&mut __tmp_6))
        })
    };
    object!(s0, S, |s0| {
        A::constructor_1(&raw mut (*s0).a, 0);
    });
    object!(s1, S, |s1| {
        A::constructor_1(&raw mut (*s1).a, 5);
    });
    {
        let _arg0: *mut S = &mut s0;
        S::copy_assign(LvalueRef::bind(_arg0), LvalueRef::bind(&s1))
    };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, s0.a.v, s1.a.v);
    {
        temporary!(__tmp_8: S = ZeroInitialization::zero_init());
        {
            let _arg0: *mut S = &mut s0;
            temporary!(__tmp_8, {
                A::constructor_1(&raw mut (*&raw mut __tmp_8).a, 5);
            });
            S::move_assign(LvalueRef::bind(_arg0), RvalueRef::bind(&mut __tmp_8))
        }
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, s0.a.v);
    {
        let _arg0: *mut S = &mut s0;
        S::move_assign(LvalueRef::bind(_arg0), RvalueRef::bind(&mut s1))
    };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, s0.a.v, s1.a.v);
    let mut a: W = W { w: 1 };
    let mut b: W = W { w: 4 };
    {
        let _self_: *mut W = &mut a;
        W::copy_assign(LvalueRef::bind(_self_), LvalueRef::bind(&b))
    };
    {
        let _self_: *mut W = &mut a;
        W::operator_add_assign(LvalueRef::bind(_self_), 3)
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        a.w,
        ({
            let _a: *const W = &a;
            W::operator_eq(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32,
        {
            let _a: *const W = &a;
            W::operator_index(LvalueRef::bind(_a), 2)
        },
    );
    let mut fact: FnPtr<Generic> = lambda!(Generic, {}, |mut self_: FnPtr<Generic>,
                                                         mut n: i32|
     -> i32 {
        return if (n) < (2) {
            1
        } else {
            (n) * ({
                let _self_: FnPtr<Generic> = self_.copy_from();
                self_
                    .copy_from()
                    .spec::<fn(FnPtr<Generic>, i32) -> i32>(0)
                    .call(_self_, (n) - (1))
            })
        };
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
        let _self_: FnPtr<Generic> = fact.copy_from();
        fact.copy_from()
            .spec::<fn(FnPtr<Generic>, i32) -> i32>(0)
            .call(_self_, 5)
    });
    0
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_variant_int__Tree_ptr_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        std_variant_int__Tree_ptr_::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_variant_int__Tree_ptr_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_variant_int__Tree_ptr_::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl MoveAssignable for std_variant_int__Tree_ptr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__Tree_ptr_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const variant_npos_0);
    std::cell::LazyCell::force(&*&raw const __copies_3);
    std::cell::LazyCell::force(&*&raw const __moves_6);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_9);
    std::cell::LazyCell::force(&*&raw const __move_assigns_12);
}
