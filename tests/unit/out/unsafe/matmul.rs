#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_intarrarr_ {
    __empty: EmptyObject,
}
impl std_default_delete_intarrarr_ {
    pub unsafe fn operator_call_3_int(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_intarrarr_;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr_ {
    __empty: EmptyObject,
}
impl std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr_ {
    pub unsafe fn operator_call_3_class_std_unique_ptr_intarrarr_(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__,
    ) {
        let this =  this.as_ptr() as *const std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr_  ;
        const _: () = assert!(
            (::std::mem::size_of::<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>())
                > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __n = libcc2rs::take_array_length(__p);
                for __i in (0..__n).rev() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
                }
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
            }
        };
    }
}
impl std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_ { pub unsafe fn constructor_4_1(this: *mut Self, mut p: *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__ , _a1: LvalueRef<std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_ >, mut _a2: TrueType , ) { let _a1 =  _a1.as_ptr() as *mut std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_  ; (&raw mut (*this).pointer_).write(p ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_
{
    pub pointer_: *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__,
}
impl std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__ , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__ , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_  ; let mut deleter : std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr_ = <std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr_ >::default() ;
;
;
std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr_ :: operator_call_3_class_std_unique_ptr_intarrarr_ ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_;
        let mut deleter: std_default_delete_intarrarr_ = <std_default_delete_intarrarr_>::default();
        std_default_delete_intarrarr_::operator_call_3_int(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_;
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_int_ptr_struct_std_default_delete_intarrarr__1(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>,
    ) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_;
        let _a1 = _a1.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_;
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).data_).write(
            <std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>::default(),
        );
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_,
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_intarrarr__std_default_delete_intarrarr__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    ) -> LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__> {
        let this = this.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__;
        let other = other.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut i32 = std_unique_ptr_intarrarr__std_default_delete_intarrarr__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__assign_8_int_ptr_struct_std_default_delete_intarrarr__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ { pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__ , ) { std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_::constructor_2(&raw mut (*this).data_, p ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ { data_ : std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_ , }
impl std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ { pub unsafe fn constructor_6(this: *mut Self, other: RvalueRef<std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ >, ) { let other =  other.as_ptr() as *mut std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  ; std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
} pub unsafe fn operator_index ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__ > { let this =  this.as_ptr() as *const std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  ; return LvalueRef ::bind ( & mut ( * ( * this ) . data_ . pointer_ . offset ( ( i ) as isize ) ) ) ;
} pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__ { let this =  this.as_ptr() as *mut std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  ; let mut p : *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__ = ( * this ) . data_ . pointer_ ;
;
;
( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
return p ;
} }
impl Destructible for std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  ; if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) {   { let _p: *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) }   ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
pub unsafe fn make_unique_1(
    __return: *mut std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__,
    mut size: usize,
) {
    std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__::constructor_3_1(__return, libcc2rs::leak_array( { let __n = (size ) as usize; let __p: &mut [std_unique_ptr_intarrarr__std_default_delete_intarrarr__] = Box::leak((0..__n).map(|_| <std_unique_ptr_intarrarr__std_default_delete_intarrarr__>::zero_init()).collect::<Box<[std_unique_ptr_intarrarr__std_default_delete_intarrarr__]>>()); for __i in 0..__n { std_unique_ptr_intarrarr__std_default_delete_intarrarr__::construct_1(&raw mut __p[__i]) ;
} __p } ) ) ;
    return;
}
pub unsafe fn make_unique_2(
    __return: *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__,
    mut size: usize,
) {
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_2(
        __return,
        Box::leak((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr(),
    );
    return;
}
pub unsafe fn matalloc_3(
    __return: *mut std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__,
    mut n: i32,
    mut p: i32,
    mut e: i32,
) {
    let m: *mut std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  = __return as *mut std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ ;
    make_unique_1(__return, n as usize);
    let _returned_m = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (n) {
            'for_body: {
                {
                    temporary!(__tmp_0: std_unique_ptr_intarrarr__std_default_delete_intarrarr__ = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_0, make_unique_2(&raw mut __tmp_0, p as usize,));
                        assign!(( * ((std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * m ) ) ,   i as usize   , ) ).as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__ ) )  = RvalueRef(__tmp_0))
                    }
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while (j) < (p) {
                        'for_body: {
                            ( * ((std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * ((std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * m ) ) ,   i as usize   , ) ).as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__ ) ) ) ,   j as usize   , ) ).as_ptr() as *mut i32 ) ) = e ;
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    _returned_m.release();
    return;
}
pub unsafe fn matmul_4(
    __return: *mut std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__,
    m1 : ParameterObject<std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ >,
    mut n1: i32,
    mut p1: i32,
    m2 : ParameterObject<std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ >,
    mut n2: i32,
    mut p2: i32,
) {
    let m1 =  m1.as_ptr() as *mut std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  ;
    let m2 =  m2.as_ptr() as *mut std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  ;
    let m3: *mut std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  = __return as *mut std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ ;
    matalloc_3(__return, n1, p2, 0);
    let _returned_m3 = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (n1) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    let mut sum: i32 = 0;
                    'loop_: while (j) < (p2) {
                        'for_body: {
                            {
                                let mut k: i32 = 0;
                                'loop_: while (k) < (p1) {
                                    'for_body: {
                                        sum +=   (   * ((std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * ((std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * m1 ) ) ,   i as usize   , ) ).as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__ ) ) ) ,   k as usize   , ) ).as_ptr() as *mut i32 )   ) * (   * ((std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * ((std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * m2 ) ) ,   k as usize   , ) ).as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__ ) ) ) ,   j as usize   , ) ).as_ptr() as *mut i32 )   )   ;
                                    }
                                    k.prefix_inc();
                                }
                            }
                            ( * ((std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * ((std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * m3 ) ) ,   i as usize   , ) ).as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__ ) ) ) ,   j as usize   , ) ).as_ptr() as *mut i32 ) ) = sum ;
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    _returned_m3.release();
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: i32 = 1;
    let mut p: i32 = 10;
    object!(m1,  std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  , |m1| matalloc_3 ( m1 , n , p , 1 , ) );
    object!(m2,  std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  , |m2| matalloc_3 ( m2 , p , n , 2 , ) );
    object!(m3,  std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  , |m3| { temporary!(__tmp_1: std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ = ZeroInitialization::zero_init());temporary!(__tmp_2: std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ = ZeroInitialization::zero_init());  { temporary!(__tmp_1, std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__::constructor_6(&raw mut __tmp_1, RvalueRef::bind(& mut m1 )) ); let _n1: i32  = n ; let _p1: i32  = p ; temporary!(__tmp_2, std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__::constructor_6(&raw mut __tmp_2, RvalueRef::bind(& mut m2 )) ); let _n2: i32  = p ; let _p2: i32  = n ; matmul_4 ( m3 , ParameterObject::bind(& mut __tmp_1) , _n1 , _p1 , ParameterObject::bind(& mut __tmp_2) , _n2 , _p2 , ) }    });
    assert!(   (   * ((std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * ((std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ :: operator_index ( LvalueRef::bind(&raw const m3 ) , 0_usize , ) ).as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__ ) ) ) , 0_usize , ) ).as_ptr() as *mut i32 )   ) == ( 20 )    );
    return 0;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl MoveAssignable for std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
