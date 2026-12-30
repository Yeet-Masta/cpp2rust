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
pub struct std_default_delete_Temporary_ {
    __empty: u8,
}
impl std_default_delete_Temporary_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Temporary) {
        let this = (this.as_ptr() as *const std_default_delete_Temporary_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Temporary>()) > (0_usize)),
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Nested_ {
    __empty: u8,
}
impl std_default_delete_Nested_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Nested) {
        let this = (this.as_ptr() as *const std_default_delete_Nested_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Nested>()) > (0_usize)),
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ {
    __empty: u8,
}
impl std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__,
    ) {
        let this = (this.as_ptr()
            as *const std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std_unique_ptr_Temporary__std_default_delete_Temporary__>())
                > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Noncopy_ {
    __empty: u8,
}
impl std_default_delete_Noncopy_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Noncopy) {
        let this = (this.as_ptr() as *const std_default_delete_Noncopy_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Noncopy>()) > (0_usize)),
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
impl std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Temporary,
        _a1: LvalueRef<std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub pointer_: *mut Temporary,
}
impl std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Temporary) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Temporary) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_);
        let mut deleter: std_default_delete_Temporary_ = <std_default_delete_Temporary_>::default();
        std_default_delete_Temporary_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_ {
    pub pointer_: *mut Nested,
}
impl std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Nested) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Nested) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_);
        let mut deleter: std_default_delete_Nested_ = <std_default_delete_Nested_>::default();
        std_default_delete_Nested_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_
{
    pub pointer_: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__,
}
impl std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ { pub unsafe fn constructor_2 ( this: *mut Self , mut p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__ , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std_unique_ptr_Temporary__std_default_delete_Temporary__ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ ); let mut deleter : std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ = <std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ >::default() ;
;
;
std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
impl std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Noncopy,
        _a1: LvalueRef<std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub pointer_: *mut Noncopy,
}
impl std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Noncopy) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Noncopy) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_);
        let mut deleter: std_default_delete_Noncopy_ = <std_default_delete_Noncopy_>::default();
        std_default_delete_Noncopy_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Temporary) {
        std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    data_: std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_,
}
impl std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
    ) {
        let other =
            (other.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Temporary__std_default_delete_Temporary__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Temporary> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Temporary__std_default_delete_Temporary__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Temporary {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Temporary__std_default_delete_Temporary__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut Temporary {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Temporary__std_default_delete_Temporary__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Temporary {
        let this = (this.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        let mut p: *mut Temporary = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Temporary = (*this).data_.pointer_;
                std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Nested__std_default_delete_Nested__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Nested) {
        std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Nested__std_default_delete_Nested__ {
    data_: std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_,
}
impl std_unique_ptr_Nested__std_default_delete_Nested__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Nested {
        let this = (this.as_ptr() as *const std_unique_ptr_Nested__std_default_delete_Nested__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Nested__std_default_delete_Nested__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Nested__std_default_delete_Nested__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Nested = (*this).data_.pointer_;
                std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { pub unsafe fn constructor_3_1 ( this: *mut Self , mut p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__ , ) { std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_::constructor_2(&raw mut (*this).data_, p ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { data_ : std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ , }
impl std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__ > { let this = (this.as_ptr() as *const std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ ); return LvalueRef ::bind ( & mut ( * ( * this ) . data_ . pointer_ ) ) ;
} }
impl Destructible for std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ ); if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) { ( { let _p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ :: __destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) } ) ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Noncopy) {
        std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    data_: std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_,
}
impl std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Noncopy__std_default_delete_Noncopy__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Noncopy {
        let this = (this.as_ptr() as *const std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Noncopy {
        let this = (this.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        let mut p: *mut Noncopy = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Noncopy = (*this).data_.pointer_;
                std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__,
) {
    std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_3_1(__return, {
        let __p: *mut Temporary = Box::leak(Box::new(<Temporary>::zero_init()));
        Temporary::constructor_1(__p);
        __p
    });
    return;
}
pub unsafe fn make_unique_1(__return: *mut std_unique_ptr_Nested__std_default_delete_Nested__) {
    std_unique_ptr_Nested__std_default_delete_Nested__::constructor_3_1(__return, {
        let __p: *mut Nested = Box::leak(Box::new(<Nested>::zero_init()));
        Nested::constructor_1(__p);
        __p
    });
    return;
}
pub unsafe fn make_unique_2(
    __return: *mut std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____,
    args: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
) {
    let args = (args.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
    std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____::constructor_3_1(__return, { let __p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__  = Box::leak(Box::new(<std_unique_ptr_Temporary__std_default_delete_Temporary__ >::zero_init())); std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_6(__p, RvalueRef::bind(args )) ;
__p } ) ;
    return;
}
pub unsafe fn make_unique_3(__return: *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__) {
    std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_3_1(
        __return,
        (Box::leak(Box::<Noncopy>::new(<Noncopy>::default())) as *mut Noncopy),
    );
    return;
}
pub static mut made_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut visits_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Item {
    pub value: i32,
}
impl Item {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, counter: LvalueRef<i32>, mut amount: i32) {
        let counter = (counter.as_ptr() as *mut i32);
        (&raw mut (*this).value).write({
            (*counter) += amount;
            (*counter)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_4)).prefix_inc();
    }
}
impl Default for Item {
    fn default() -> Self {
        unsafe { Item { value: 0 } }
    }
}
pub unsafe fn receiver_6(m: LvalueRef<Map<i32, (i32, Item)>>) -> LvalueRef<Map<i32, (i32, Item)>> {
    let m = (m.as_ptr() as *mut Map<i32, (i32, Item)>);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_5)).prefix_inc();
    return LvalueRef::bind(m);
}
pub unsafe fn place_7(n: LvalueRef<i32>) -> LvalueRef<i32> {
    let n = (n.as_ptr() as *mut i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_5)).prefix_inc();
    return LvalueRef::bind(n);
}
pub static mut temporary_calls_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Temporary {
    pub n: i32,
    pub data: [i32; 2],
}
impl Temporary {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).n).write(5);
        (&raw mut (*this).data).write([6, 7]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_8)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Nested {
    pub inner: Temporary,
}
impl Nested {
    pub unsafe fn constructor_1(this: *mut Self) {
        Temporary::constructor_1(&raw mut (*this).inner);
    }
}
pub unsafe fn make_temporary_9() -> Temporary {
    return {
        let mut __v: Temporary = ZeroInitialization::zero_init();
        Temporary::constructor_1(&raw mut __v);
        __v
    };
}
pub unsafe fn make_nested_10() -> Nested {
    return {
        let mut __v: Nested = ZeroInitialization::zero_init();
        Nested::constructor_1(&raw mut __v);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Owner {
    pub ptr: std_unique_ptr_Temporary__std_default_delete_Temporary__,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self) {
        make_unique_0(&raw mut (*this).ptr);
    }
    pub unsafe fn value(this: LvalueRef<Self>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *mut Owner);
        return LvalueRef::bind(
            &(*std_unique_ptr_Temporary__std_default_delete_Temporary__::operator_arrow(
                LvalueRef::bind(&raw const (*this).ptr),
            ))
            .n,
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Owner>) {
        let _a0 = (_a0.as_ptr() as *mut Owner);
        std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_6(
            &raw mut (*this).ptr,
            RvalueRef::bind(&mut (*_a0).ptr),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct Noncopy {
    pub n: i32,
}
impl Noncopy {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Noncopy {
    fn default() -> Self {
        unsafe { Noncopy { n: 5 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Held {
    pub ptr: *const i32,
}
impl Held {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, n: LvalueRef<Const<i32>>) {
        let n = (n.as_ptr() as *const i32);
        (&raw mut (*this).ptr).write((n));
    }
    pub unsafe fn constructor_3(this: *mut Self, n: *const [i32; 2], mut _a1: i32) {
        (&raw mut (*this).ptr).write((*n).as_ptr());
    }
}
impl Default for Held {
    fn default() -> Self {
        unsafe {
            Held {
                ptr: std::ptr::null(),
            }
        }
    }
}
pub static mut global_values_11: std::cell::LazyCell<Map<i32, (i32, i32)>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Map<i32, (i32, i32)> = Map::new();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut global_values_11),
                ))
            });
            __static
        }
    });
pub static mut global_key_12: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut conditional_key_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut owned_key_14: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut global_a_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_b_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_choose_17: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut global_temporary_18: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __args = make_temporary_9().n;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_11)).try_emplace(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_12)),
                || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
            )
        }
    });
pub static mut global_conditional_19: std::cell::LazyCell<(
    BidirectionalIterator<(i32, i32)>,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        let __args = if (*std::cell::LazyCell::force_mut(&mut *&raw mut global_choose_17)) {
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_15)).prefix_inc())
        } else {
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_16)).prefix_inc())
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_11)).try_emplace(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut conditional_key_13)),
            || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
        )
    }
});
pub static mut global_owned_20: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        {
            temporary!(__tmp_0: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
            {
                let __args =
                    (*std_unique_ptr_Temporary__std_default_delete_Temporary__::operator_arrow(
                        LvalueRef::bind(
                            &(*(temporary!(__tmp_0, make_unique_0(&raw mut __tmp_0,)))),
                        ),
                    ))
                    .n;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_11)).try_emplace(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut owned_key_14)),
                    || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
                )
            }
        }
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_temporary_18)).1)
            && (((*Indirection::indirection(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_temporary_18)).0)
                    .bind_lvalue_const()
            )
            .as_ptr())
            .1) == (5)))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_20)).1)
            && (((*Indirection::indirection(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_20)).0)
                    .bind_lvalue_const()
            )
            .as_ptr())
            .1) == (5)))
    );
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut global_conditional_19)).1)
            && (((*Indirection::indirection(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_conditional_19)).0)
                    .bind_lvalue_const()
            )
            .as_ptr())
            .1) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_15)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_16)) == (1)))
    );
    let mut m: Map<i32, (i32, Item)> = Map::new();
    let _dtor_m = DestroyGuard::new(&raw mut m);
    let mut key: i32 = 0;
    let mut counter: i32 = 0;
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(&mut counter),
                <RvalueRef<i32>>::bind(temporary!(__tmp_1 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_4)) = 0;
    let mut hit: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    &mut (*(*((place_7(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32))
                        .prefix_inc()),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_2 = 2)),
            );
            (*((receiver_6(LvalueRef::bind(&mut m))).as_ptr() as *mut Map<i32, (i32, Item)>))
                .try_emplace((key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
                })
        }
    };
    assert!(
        (((((counter) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_4)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_5)) == (2)))
            && (!((hit).1)))
    );
    key.prefix_inc();
    let mut inserted: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(&mut (*counter.prefix_inc())),
                <RvalueRef<i32>>::bind(temporary!(__tmp_3 = 2)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((counter) == (7)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_4)) == (1)))
            && ((inserted).1))
    );
    let mut assigned: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ 9 }, (&mut counter as *mut i32)) {
                    (__tmp_5, __tmp_4) => {
                        __tmp_4.write(__tmp_5);
                        __tmp_4
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_6 = 2)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((counter) == (9)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_4)) == (1)))
            && (!((assigned).1)))
    );
    key.prefix_inc();
    let mut compound: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ 4 }, (&mut counter as *mut i32)) {
                    (__tmp_8, __tmp_7) => {
                        __tmp_7.write((*__tmp_7) + __tmp_8);
                        __tmp_7
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_9 = 2)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((counter) == (15))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_4)) == (2)))
            && ((compound).1))
    );
    assert!(
        ((((*Indirection::indirection((&mut (inserted).0).bind_lvalue_const()).as_ptr())
            .1
            .value)
            == (7))
            && (((*Indirection::indirection((&mut (compound).0).bind_lvalue_const()).as_ptr())
                .1
                .value)
                == (15)))
    );
    let mut array: [i32; 2] = [0, 0];
    let mut index: i32 = 0;
    key.prefix_inc();
    {
        temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(&mut (*array[(index.postfix_inc()) as usize].prefix_inc())),
                <RvalueRef<i32>>::bind(temporary!(__tmp_10 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((index) == (1)) && ((array[(0) as usize]) == (4)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_4)) == (3)))
    );
    key.prefix_inc();
    {
        temporary!(__tmp_13: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    match (
                        { 5 },
                        (&mut array[(index.postfix_inc()) as usize] as *mut i32),
                    ) {
                        (__tmp_12, __tmp_11) => {
                            __tmp_11.write(__tmp_12);
                            __tmp_11
                        }
                    },
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_13 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((index) == (2)) && ((array[(1) as usize]) == (8)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_4)) == (4)))
    );
    {
        temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ ((counter) + (1)) }, (&mut counter as *mut i32)) {
                    (__tmp_15, __tmp_14) => {
                        __tmp_14.write(__tmp_15);
                        __tmp_14
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_16 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        (((counter) == (16)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_4)) == (4)))
    );
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    let mut choose: bool = false;
    {
        temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(if choose {
                    (&mut (*a.prefix_inc()) as *mut i32)
                } else {
                    (&mut (*b.prefix_inc()) as *mut i32)
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_17 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((a) == (0)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_4)) == (4)))
    );
    choose = true;
    {
        temporary!(__tmp_18: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(if choose {
                    (&mut (*a.prefix_inc()) as *mut i32)
                } else {
                    (&mut (*b.prefix_inc()) as *mut i32)
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_18 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((a) == (1)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_4)) == (4)))
    );
    {
        temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    &mut (*({
                        counter.postfix_inc();
                        &mut counter
                    })),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_19 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        (((counter) == (17)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_4)) == (4)))
    );
    let mut unsigned_map: Map<i32, (i32, u32)> = Map::new();
    let _dtor_unsigned_map = DestroyGuard::new(&raw mut unsigned_map);
    let mut n: u32 = !0_u32;
    let mut wrapped: (BidirectionalIterator<(i32, u32)>, bool) = {
        let __args = {
            n = (n).wrapping_add(1_u32);
            n
        };
        (unsigned_map).try_emplace((key), || {
            map_emplace_constructed::<u32, CxxAllocator<(i32, u32)>, _, _>(__args)
        })
    };
    assert!(
        (((n) == (0_u32))
            && (((*Indirection::indirection((&mut (wrapped).0).bind_lvalue_const()).as_ptr()).1)
                == (0_u32)))
    );
    let mut bytes: [u8; 2] = [255_u8, 0_u8];
    index = 0;
    key.prefix_inc();
    let mut narrowed: (BidirectionalIterator<(i32, u32)>, bool) = {
        let __args = (match ({ 2 }, &mut (bytes[(index.postfix_inc()) as usize])) {
            (__tmp_20, __tmp_21) => {
                (*__tmp_21) = (((*__tmp_21) as i32) + __tmp_20) as u8;
                (*__tmp_21)
            }
        } as u32);
        (unsigned_map).try_emplace((key), || {
            map_emplace_constructed::<u32, CxxAllocator<(i32, u32)>, _, _>(__args)
        })
    };
    assert!(
        ((((index) == (1)) && ((bytes[(0) as usize] as i32) == (1)))
            && (((*Indirection::indirection((&mut (narrowed).0).bind_lvalue_const()).as_ptr()).1)
                == (1_u32)))
    );
    let mut changed: Map<i32, (i32, i32)> = Map::new();
    let _dtor_changed = DestroyGuard::new(&raw mut changed);
    (*(changed).subscript((&key), || 0_i32)) = 10;
    let mut effects: i32 = 0;
    let mut erased: (BidirectionalIterator<(i32, i32)>, bool) = {
        let __args = {
            (changed).erase_key((&key));
            (*effects.prefix_inc())
        };
        (changed).try_emplace((key), || {
            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
        })
    };
    assert!(
        ((((effects) == (1)) && ((erased).1))
            && (((*Indirection::indirection((&mut (erased).0).bind_lvalue_const()).as_ptr()).1)
                == (1)))
    );
    let mut updated: (BidirectionalIterator<(i32, i32)>, bool) = {
        let __args = {
            (*(changed).subscript((&key), || 0_i32)).prefix_inc();
            (*effects.prefix_inc())
        };
        (changed).try_emplace((key), || {
            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
        })
    };
    assert!(
        ((((effects) == (2)) && (!((updated).1)))
            && (((*Indirection::indirection((&mut (updated).0).bind_lvalue_const()).as_ptr()).1)
                == (2)))
    );
    let mut pointers: Map<i32, (i32, *mut i32)> = Map::new();
    let _dtor_pointers = DestroyGuard::new(&raw mut pointers);
    let mut p: *mut i32 = array.as_mut_ptr();
    let mut pointer: (BidirectionalIterator<(i32, *mut i32)>, bool) = {
        let __args = {
            p = (p).wrapping_add((1 as i32) as usize);
            p
        };
        (pointers).try_emplace((key), || {
            map_emplace_constructed::<*mut i32, CxxAllocator<(i32, *mut i32)>, _, _>(__args)
        })
    };
    assert!(
        (((p) == (array.as_mut_ptr().offset((1) as isize)))
            && (((*Indirection::indirection((&mut (pointer).0).bind_lvalue_const()).as_ptr()).1)
                == (p)))
    );
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                let mut values: Map<i32, (i32, i32)> = Map::new();
                let _dtor_values = DestroyGuard::new(&raw mut values);
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            (*(values).subscript((&k), || 0_i32)) = 42;
                        }
                    }
                }
                let mut moved: i32 = 0;
                let mut forwarded: i32 = 0;
                let mut xvalue: i32 = 0;
                let mut lvalue: i32 = 0;
                let mut assigned: i32 = 0;
                let mut nested: i32 = 0;
                let mut r0: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (*moved.prefix_inc());
                    (values).try_emplace((keys[(0) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut r1: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (*forwarded.prefix_inc());
                    (values).try_emplace((keys[(1) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut r2: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (*xvalue.prefix_inc());
                    (values).try_emplace((keys[(2) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut r3: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (*lvalue.prefix_inc());
                    (values).try_emplace((keys[(3) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut r4: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = {
                        assigned = 5;
                        assigned
                    };
                    (values).try_emplace((keys[(4) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut r5: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = {
                        nested += 1;
                        nested
                    };
                    (values).try_emplace((keys[(5) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                assert!(
                    (((((((moved) == (1)) && ((forwarded) == (1))) && ((xvalue) == (1)))
                        && ((lvalue) == (1)))
                        && ((assigned) == (5)))
                        && ((nested) == (1)))
                );
                assert!(
                    (((((((((r0).1) as i32) == (!(hit != 0) as i32))
                        && ((((r1).1) as i32) == (!(hit != 0) as i32)))
                        && ((((r2).1) as i32) == (!(hit != 0) as i32)))
                        && ((((r3).1) as i32) == (!(hit != 0) as i32)))
                        && ((((r4).1) as i32) == (!(hit != 0) as i32)))
                        && ((((r5).1) as i32) == (!(hit != 0) as i32)))
                );
                {
                    let mut __begin2: *const i32 = keys.as_ptr();
                    let mut __end2: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = (*__begin2);
                        assert!(
                            ((*(values).subscript((&k), || 0_i32))
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if ((k) == (4)) { 5 } else { 1 }
                                }))
                        );
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            let mut selected: Map<i32, (i32, Item)> = Map::new();
                            let _dtor_selected = DestroyGuard::new(&raw mut selected);
                            let keys: [i32; 3] = [0, 1, 2];
                            if (hit != 0) {
                                {
                                    let mut __begin4: *const i32 = keys.as_ptr();
                                    let mut __end4: *const i32 =
                                        keys.as_ptr().offset((3_i64) as isize);
                                    'loop_: for _ in Iterator::new(
                                        (&mut __begin4).bind_lvalue(),
                                        (&mut __end4).bind_lvalue_const(),
                                    ) {
                                        let mut k: i32 = (*__begin4);
                                        (*(selected)
                                            .subscript((&k), || <Item>::default_constructed()))
                                        .value = 42;
                                    }
                                }
                            }
                            let mut a: i32 = 0;
                            let mut b: i32 = 0;
                            let mut c: i32 = 0;
                            let mut d: i32 = 0;
                            let mut e: i32 = 0;
                            let mut f: i32 = 0;
                            let mut prefix: (BidirectionalIterator<(i32, Item)>, bool) = {
                                temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (&mut (*a.prefix_inc()) as *mut i32)
                                        } else {
                                            (&mut (*b.prefix_inc()) as *mut i32)
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(__tmp_22 = 2)),
                                    );
                                    (selected).try_emplace((keys[(0) as usize]), || {
                                        map_emplace_constructed::<
                                            Item,
                                            CxxAllocator<(i32, Item)>,
                                            _,
                                            _,
                                        >(__args)
                                    })
                                }
                            };
                            let mut assignment: (BidirectionalIterator<(i32, Item)>, bool) = {
                                temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (&mut (*(match ({ 5 }, (&mut c as *mut i32)) {
                                                (__tmp_24, __tmp_23) => {
                                                    __tmp_23.write(__tmp_24);
                                                    __tmp_23
                                                }
                                            }))
                                                as *mut i32)
                                        } else {
                                            (&mut (*(match ({ 6 }, (&mut d as *mut i32)) {
                                                (__tmp_26, __tmp_25) => {
                                                    __tmp_25.write(__tmp_26);
                                                    __tmp_25
                                                }
                                            }))
                                                as *mut i32)
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(__tmp_27 = 2)),
                                    );
                                    (selected).try_emplace((keys[(1) as usize]), || {
                                        map_emplace_constructed::<
                                            Item,
                                            CxxAllocator<(i32, Item)>,
                                            _,
                                            _,
                                        >(__args)
                                    })
                                }
                            };
                            let mut compound: (BidirectionalIterator<(i32, Item)>, bool) = {
                                temporary!(__tmp_32: i32 = ZeroInitialization::zero_init());
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (&mut (*(match ({ 1 }, (&mut e as *mut i32)) {
                                                (__tmp_29, __tmp_28) => {
                                                    __tmp_28.write((*__tmp_28) + __tmp_29);
                                                    __tmp_28
                                                }
                                            }))
                                                as *mut i32)
                                        } else {
                                            (&mut (*(match ({ 2 }, (&mut f as *mut i32)) {
                                                (__tmp_31, __tmp_30) => {
                                                    __tmp_30.write((*__tmp_30) + __tmp_31);
                                                    __tmp_30
                                                }
                                            }))
                                                as *mut i32)
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(__tmp_32 = 2)),
                                    );
                                    (selected).try_emplace((keys[(2) as usize]), || {
                                        map_emplace_constructed::<
                                            Item,
                                            CxxAllocator<(i32, Item)>,
                                            _,
                                            _,
                                        >(__args)
                                    })
                                }
                            };
                            assert!(
                                (((a)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 1 } else { 3 })
                                    } else {
                                        0
                                    }))
                                    && ((b)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 1 } else { 3 })
                                        })))
                            );
                            assert!(
                                (((c)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 5 } else { 7 })
                                    } else {
                                        0
                                    }))
                                    && ((d)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 6 } else { 8 })
                                        })))
                            );
                            assert!(
                                (((e)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 1 } else { 3 })
                                    } else {
                                        0
                                    }))
                                    && ((f)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 2 } else { 4 })
                                        })))
                            );
                            assert!(
                                ((((((prefix).1) as i32) == (!(hit != 0) as i32))
                                    && ((((assignment).1) as i32) == (!(hit != 0) as i32)))
                                    && ((((compound).1) as i32) == (!(hit != 0) as i32)))
                            );
                            assert!(
                                (((*Indirection::indirection(
                                    (&mut (prefix).0).bind_lvalue_const()
                                )
                                .as_ptr())
                                .1
                                .value)
                                    == (if (hit != 0) { 42 } else { 3 }))
                            );
                            assert!(
                                (((*Indirection::indirection(
                                    (&mut (assignment).0).bind_lvalue_const()
                                )
                                .as_ptr())
                                .1
                                .value)
                                    == (if (hit != 0) {
                                        42
                                    } else {
                                        if (choose != 0) { 7 } else { 8 }
                                    }))
                            );
                            assert!(
                                (((*Indirection::indirection(
                                    (&mut (compound).0).bind_lvalue_const()
                                )
                                .as_ptr())
                                .1
                                .value)
                                    == (if (hit != 0) {
                                        42
                                    } else {
                                        if (choose != 0) { 3 } else { 4 }
                                    }))
                            );
                        }
                        choose.prefix_inc();
                    }
                }
                let mut values: Map<i32, (i32, i32)> = Map::new();
                let _dtor_values = DestroyGuard::new(&raw mut values);
                let keys: [i32; 3] = [0, 1, 2];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((3_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            (*(values).subscript((&k), || 0_i32)) = 42;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_8));
                let mut index: i32 = 0;
                let mut member: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = make_temporary_9().n;
                    (values).try_emplace((keys[(0) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut nested: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = make_nested_10().inner.n;
                    (values).try_emplace((keys[(1) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut element: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = make_temporary_9().data[(index.postfix_inc()) as usize];
                    (values).try_emplace((keys[(2) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_8))
                        == ((before) + (3)))
                        && ((index) == (1)))
                );
                assert!(
                    ((((((member).1) as i32) == (!(hit != 0) as i32))
                        && ((((nested).1) as i32) == (!(hit != 0) as i32)))
                        && ((((element).1) as i32) == (!(hit != 0) as i32)))
                );
                assert!(
                    (((((*Indirection::indirection((&mut (member).0).bind_lvalue_const())
                        .as_ptr())
                    .1) == (if (hit != 0) { 42 } else { 5 }))
                        && (((*Indirection::indirection((&mut (nested).0).bind_lvalue_const())
                            .as_ptr())
                        .1) == (if (hit != 0) { 42 } else { 5 })))
                        && (((*Indirection::indirection((&mut (element).0).bind_lvalue_const())
                            .as_ptr())
                        .1) == (if (hit != 0) { 42 } else { 6 })))
                );
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            let mut references: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_references = DestroyGuard::new(&raw mut references);
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let __args = (<LvalueRef<i32>>::bind(&mut ordinary),);
                                    (references).try_emplace((key), || {
                                        map_emplace_constructed::<
                                            Held,
                                            CxxAllocator<(i32, Held)>,
                                            _,
                                            _,
                                        >(__args)
                                    })
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_8));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_33: Temporary = ZeroInitialization::zero_init());
                                {
                                    {
                                        let __args = (<RvalueRef<i32>>::bind(
                                            &mut (*if (choose != 0) {
                                                (&mut make_nested_10().inner.n as *mut i32)
                                            } else {
                                                (&mut (*(temporary!(__tmp_33 = make_temporary_9())))
                                                    .data
                                                    [(index.postfix_inc()) as usize]
                                                    as *mut i32)
                                            }),
                                        ),);
                                        (references).try_emplace((key), || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(i32, Held)>,
                                                _,
                                                _,
                                            >(__args)
                                        })
                                    };
                                    value = (*(*(references)
                                        .subscript((&key), || <Held>::default_constructed()))
                                    .ptr)
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_8
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            let mut arrays: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_arrays = DestroyGuard::new(&raw mut arrays);
                            let ordinary_array: [i32; 2] = [9, 10];
                            if (hit != 0) {
                                {
                                    let __args = {
                                        let mut __v: Held = ZeroInitialization::zero_init();
                                        Held::constructor_3(&raw mut __v, &ordinary_array, 0);
                                        __v
                                    };
                                    (arrays).try_emplace((key), || {
                                        map_emplace_constructed::<
                                            Held,
                                            CxxAllocator<(i32, Held)>,
                                            _,
                                            _,
                                        >(__args)
                                    })
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_8));
                            {
                                temporary!(__tmp_34: Temporary = ZeroInitialization::zero_init());
                                temporary!(__tmp_35: i32 = ZeroInitialization::zero_init());
                                {
                                    {
                                        let __args = (
                                            (if (choose != 0) {
                                                (&mut make_nested_10().inner.data as *mut [i32; 2])
                                            } else {
                                                (&mut (*temporary!(__tmp_34 = make_temporary_9()))
                                                    .data
                                                    as *mut [i32; 2])
                                            }
                                                as *mut [i32; 2]),
                                            <RvalueRef<i32>>::bind(temporary!(__tmp_35 = 0)),
                                        );
                                        (arrays).try_emplace((key), || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(i32, Held)>,
                                                _,
                                                _,
                                            >(__args)
                                        })
                                    };
                                    value = (*(*(arrays)
                                        .subscript((&key), || <Held>::default_constructed()))
                                    .ptr
                                    .offset((1) as isize))
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_8
                                )) == ((before) + (1)))
                                    && ((value) == (if (hit != 0) { 10 } else { 7 })))
                            );
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                let mut values: Map<i32, (i32, i32)> = Map::new();
                let _dtor_values = DestroyGuard::new(&raw mut values);
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            (*(values).subscript((&k), || 0_i32)) = 42;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_8));
                let mut index: i32 = 0;
                let mut arrow: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_36: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                    {
                        let __args = ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_36, make_unique_0 ( &raw mut __tmp_36 , ) ) ) ) ) , ) ) . n ;
                        (values).try_emplace((keys[(0) as usize]), || {
                            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                        })
                    }
                };
                let mut nested: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_37: std_unique_ptr_Nested__std_default_delete_Nested__ = ZeroInitialization::zero_init());
                    {
                        let __args =
                            (*std_unique_ptr_Nested__std_default_delete_Nested__::operator_arrow(
                                LvalueRef::bind(
                                    &(*(temporary!(__tmp_37, make_unique_1(&raw mut __tmp_37,)))),
                                ),
                            ))
                            .inner
                            .n;
                        (values).try_emplace((keys[(1) as usize]), || {
                            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                        })
                    }
                };
                let mut element: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_38: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                    {
                        let __args = ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_38, make_unique_0 ( &raw mut __tmp_38 , ) ) ) ) ) , ) ) . data [ ( index .postfix_inc() ) as usize ] ;
                        (values).try_emplace((keys[(2) as usize]), || {
                            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                        })
                    }
                };
                let mut get: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_39: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                    {
                        let __args =
                            (*std_unique_ptr_Temporary__std_default_delete_Temporary__::get(
                                LvalueRef::bind(
                                    &(*(temporary!(__tmp_39, make_unique_0(&raw mut __tmp_39,)))),
                                ),
                            ))
                            .n;
                        (values).try_emplace((keys[(3) as usize]), || {
                            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                        })
                    }
                };
                let mut deref: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_40: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                    {
                        let __args = ( ( * ((std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_40, make_unique_0 ( &raw mut __tmp_40 , ) ) ) ) ) , ) ).as_ptr() as *mut Temporary ) ) ) . n ;
                        (values).try_emplace((keys[(4) as usize]), || {
                            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                        })
                    }
                };
                let mut indirect: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_42: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                    temporary!(__tmp_41: std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ = ZeroInitialization::zero_init());
                    {
                        let __args = ( ( * ((std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_41, ( { temporary!(__tmp_42, make_unique_0 ( &raw mut __tmp_42 , ) ); make_unique_2 ( &raw mut __tmp_41 , RvalueRef ::bind ( & mut __tmp_42 ) , ) } ) ) ) ) ) , ) ).as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__ ) ) ) , ) ).as_ptr() as *mut Temporary ) ) ) . n ;
                        (values).try_emplace((keys[(5) as usize]), || {
                            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                        })
                    }
                };
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_8))
                        == ((before) + (6)))
                        && ((index) == (1)))
                );
                assert!(
                    (((((((((arrow).1) as i32) == (!(hit != 0) as i32))
                        && ((((nested).1) as i32) == (!(hit != 0) as i32)))
                        && ((((element).1) as i32) == (!(hit != 0) as i32)))
                        && ((((get).1) as i32) == (!(hit != 0) as i32)))
                        && ((((deref).1) as i32) == (!(hit != 0) as i32)))
                        && ((((indirect).1) as i32) == (!(hit != 0) as i32)))
                );
                {
                    let mut __begin2: *const i32 = keys.as_ptr();
                    let mut __end2: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = (*__begin2);
                        assert!(
                            ((*(values).subscript((&k), || 0_i32))
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if ((k) == (2)) { 6 } else { 5 }
                                }))
                        );
                    }
                }
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            let mut references: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_references = DestroyGuard::new(&raw mut references);
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let __args = (<LvalueRef<i32>>::bind(&mut ordinary),);
                                    (references).try_emplace((key), || {
                                        map_emplace_constructed::<
                                            Held,
                                            CxxAllocator<(i32, Held)>,
                                            _,
                                            _,
                                        >(__args)
                                    })
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_8));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_43: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                                temporary!(__tmp_44: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                                {
                                    {
                                        let __args = (<LvalueRef<i32>>::bind(if (choose != 0) {
                                            ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_43, make_unique_0 ( &raw mut __tmp_43 , ) ) ) ) ) , ) ) . n as *mut i32 )
                                        } else {
                                            ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_44, make_unique_0 ( &raw mut __tmp_44 , ) ) ) ) ) , ) ) . data [ ( index .postfix_inc() ) as usize ] as *mut i32 )
                                        }),);
                                        (references).try_emplace((key), || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(i32, Held)>,
                                                _,
                                                _,
                                            >(__args)
                                        })
                                    };
                                    value = (*(*(references)
                                        .subscript((&key), || <Held>::default_constructed()))
                                    .ptr)
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_8
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            let mut owners: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_owners = DestroyGuard::new(&raw mut owners);
                            {
                                temporary!(__tmp_45: Owner = ZeroInitialization::zero_init());
                                {
                                    {
                                        let __args = (<LvalueRef<Const<i32>>>::bind(
                                            ((Owner::value(LvalueRef::bind(
                                                &mut (*(temporary!(
                                                    __tmp_45,
                                                    Owner::constructor_1(&raw mut __tmp_45)
                                                ))),
                                            )))
                                            .as_ptr()
                                                as *const i32),
                                        ),);
                                        (owners).try_emplace((key), || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(i32, Held)>,
                                                _,
                                                _,
                                            >(__args)
                                        })
                                    };
                                    value = (*(*(owners)
                                        .subscript((&key), || <Held>::default_constructed()))
                                    .ptr)
                                }
                            };
                            assert!(((value) == (5)));
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    let mut move_only: Map<
        i32,
        (
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        ),
    > = Map::new();
    let _dtor_move_only = DestroyGuard::new(&raw mut move_only);
    let mut move_new: (
        BidirectionalIterator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>,
        bool,
    ) = {
        temporary!(__tmp_46: std_unique_ptr_Noncopy__std_default_delete_Noncopy__ = ZeroInitialization::zero_init());
        temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>>::bind(
                    temporary!(__tmp_46, make_unique_3(&raw mut __tmp_46,)),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_47 = 7)),
            );
            (move_only).try_emplace((key), || {
                map_emplace_constructed::<
                    (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
                    CxxAllocator<(
                        i32,
                        (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
                    )>,
                    _,
                    _,
                >(__args)
            })
        }
    };
    let mut move_hit: (
        BidirectionalIterator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>,
        bool,
    ) = {
        temporary!(__tmp_48: std_unique_ptr_Noncopy__std_default_delete_Noncopy__ = ZeroInitialization::zero_init());
        temporary!(__tmp_49: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>>::bind(
                    temporary!(__tmp_48, make_unique_3(&raw mut __tmp_48,)),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_49 = 9)),
            );
            (move_only).try_emplace((key), || {
                map_emplace_constructed::<
                    (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
                    CxxAllocator<(
                        i32,
                        (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
                    )>,
                    _,
                    _,
                >(__args)
            })
        }
    };
    assert!((((move_new).1) && (!((move_hit).1))));
    assert!(
        ((((*std_unique_ptr_Noncopy__std_default_delete_Noncopy__::operator_arrow(
            LvalueRef::bind(
                &raw const ((*Indirection::indirection((&mut (move_new).0).bind_lvalue_const())
                    .as_ptr())
                .1)
                    .0
            ),
        ))
        .n) == (5))
            && ((((*Indirection::indirection((&mut (move_hit).0).bind_lvalue_const()).as_ptr())
                .1)
                .1)
                == (7)))
    );
    let mut strings: Map<i32, (i32, Vec<libc::c_char>)> = Map::new();
    let _dtor_strings = DestroyGuard::new(&raw mut strings);
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"value".as_ptr()),
        (0..)
            .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    {
        let __args =
            ((c"original".as_ptr().cast::<[libc::c_char; 9]>() as *const [libc::c_char; 9]),);
        (strings ).try_emplace((key ), || map_emplace_constructed::<Vec<libc::c_char> , CxxAllocator<(i32, Vec<libc::c_char>)> , _, _>(__args))
    };
    let mut string_hit: (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool) = {
        let __args = (<RvalueRef<Vec<libc::c_char>>>::bind(
            &mut (*({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_5)).prefix_inc();
                &mut text
            })),
        ),);
        (strings ).try_emplace((key ), || map_emplace_constructed::<Vec<libc::c_char> , CxxAllocator<(i32, Vec<libc::c_char>)> , _, _>(__args))
    };
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_5)) == (3))
            && (!((string_hit).1)))
            && ((text) == {
                std::slice::from_raw_parts(
                    (c"value".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }))
    );
    key.prefix_inc();
    let mut string_new: (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool) = {
        let __args = (<RvalueRef<Vec<libc::c_char>>>::bind(
            &mut (*({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_5)).prefix_inc();
                &mut text
            })),
        ),);
        (strings ).try_emplace((key ), || map_emplace_constructed::<Vec<libc::c_char> , CxxAllocator<(i32, Vec<libc::c_char>)> , _, _>(__args))
    };
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_5)) == (4)) && ((string_new).1))
            && (((*Indirection::indirection((&mut (string_new).0).bind_lvalue_const()).as_ptr())
                .1)
                == {
                    std::slice::from_raw_parts(
                        (c"value".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                }))
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Self)>,
        (LvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Item
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (LvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Item::constructor_2(__p, LvalueRef::bind(args_2), (*args_3));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (LvalueRef<i32>,), OrphanRuleMarker>
    for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (LvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_2(__p, LvalueRef::bind(args));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_2(__p, LvalueRef::bind(args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Self)>,
        (*mut [i32; 2], RvalueRef<i32>),
        OrphanRuleMarker,
    > for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (*mut [i32; 2], RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_3(__p, args_2, (*args_3));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (LvalueRef<Const<i32>>,), OrphanRuleMarker>
    for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (LvalueRef<Const<i32>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args = (args.as_ptr() as *const i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_2(__p, LvalueRef::bind(args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>,
        (
            RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
            RvalueRef<i32>,
        ),
        OrphanRuleMarker,
    > for (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<
            CxxAllocator<(
                i32,
                (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
            )>,
        >,
        p: *mut (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        __args: (
            RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
            RvalueRef<i32>,
        ),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr()
            as *mut CxxAllocator<(
                i32,
                (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
            )>);
        let args_2 = (args_2.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32) =
                (p as *mut ::libc::c_void).cast();
            (__p).write((
                ({
                    let mut __v: std_unique_ptr_Noncopy__std_default_delete_Noncopy__ =
                        ZeroInitialization::zero_init();
                    std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_6(
                        &raw mut __v,
                        RvalueRef::bind(args_2),
                    );
                    __v
                }),
                (*args_3),
            ));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Vec<libc::c_char>)>,
        (*const [libc::c_char; 9],),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
        p: *mut Vec<libc::c_char>,
        __args: (*const [libc::c_char; 9],),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write({
                let mut __tmp_50 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_50),
                    (0..).take_while(|&i| *(__tmp_50).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Vec<libc::c_char>)>,
        (RvalueRef<Vec<libc::c_char>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
        p: *mut Vec<libc::c_char>,
        __args: (RvalueRef<Vec<libc::c_char>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(std::mem::replace((&mut (*args)), vec![0]));
            __p
        });
    }
}
impl Constructor<()> for Item {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<()> for Held {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl MoveAssignable for std_unique_ptr_Nested__std_default_delete_Nested__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Nested__std_default_delete_Nested__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Noncopy__std_default_delete_Noncopy__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Temporary__std_default_delete_Temporary__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const made_4);
    std::cell::LazyCell::force(&*&raw const visits_5);
    std::cell::LazyCell::force(&*&raw const temporary_calls_8);
    std::cell::LazyCell::force(&*&raw const global_values_11);
    std::cell::LazyCell::force(&*&raw const global_key_12);
    std::cell::LazyCell::force(&*&raw const conditional_key_13);
    std::cell::LazyCell::force(&*&raw const owned_key_14);
    std::cell::LazyCell::force(&*&raw const global_a_15);
    std::cell::LazyCell::force(&*&raw const global_b_16);
    std::cell::LazyCell::force(&*&raw const global_choose_17);
    std::cell::LazyCell::force(&*&raw const global_temporary_18);
    std::cell::LazyCell::force(&*&raw const global_conditional_19);
    std::cell::LazyCell::force(&*&raw const global_owned_20);
}
