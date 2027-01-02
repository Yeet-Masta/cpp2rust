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
pub struct std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char___ {
    __empty: EmptyObject,
}
impl std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char___ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut CxxVector<u8>) {
        let this = this.as_ptr()
            as *const std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char___;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<CxxVector<u8>>()) > (0_usize),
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std_vector_unsigned_char__std_allocator_unsigned_char___ptr__std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char_____true_
{
    pub pointer_: *mut CxxVector<u8>,
}
impl std___unique_ptr_data_std_vector_unsigned_char__std_allocator_unsigned_char___ptr__std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char_____true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut CxxVector<u8> , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut CxxVector<u8> , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std_vector_unsigned_char__std_allocator_unsigned_char___ptr__std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char_____true_  ; let mut deleter : std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char___ = <std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char___ >::default() ;
;
;
std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char___ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
impl std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ { pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut CxxVector<u8> , ) { std___unique_ptr_data_std_vector_unsigned_char__std_allocator_unsigned_char___ptr__std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char_____true_::constructor_2(&raw mut (*this).data_, p ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ { data_ : std___unique_ptr_data_std_vector_unsigned_char__std_allocator_unsigned_char___ptr__std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char_____true_ , }
impl std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ { pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<CxxVector<u8> > { let this =  this.as_ptr() as *const std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____  ; return LvalueRef ::bind ( & mut ( * ( * this ) . data_ . pointer_ ) ) ;
} }
impl Destructible for std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____  ; if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) {   { let _p: *mut CxxVector<u8>  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std_vector_unsigned_char__std_allocator_unsigned_char___ptr__std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char_____true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) }   ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
pub static mut g_0: std::cell::LazyCell<CxxVector<u8>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: CxxVector<u8> = {
            let mut __v: CxxVector<u8> = ZeroInitialization::zero_init();
            Constructor::construct(&raw mut __v, (3_usize,));
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut g_0),
            ))
        });
        __static
    }
});
pub unsafe fn get_1() -> LvalueRef<CxxVector<u8>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_0)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (*(*((get_1()).as_ptr() as *mut CxxVector<u8>)).element(1_usize)) = 4_u8;
    object!(v, std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____::constructor_3_1({ let __p: *mut CxxVector<u8>  = Box::leak(Box::new(<CxxVector<u8> >::zero_init())); Constructor::construct( __p , ( 3_usize  ,)) ;
__p } ));
    (*(    * ((std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ :: operator_deref ( LvalueRef::bind(&raw const v ) , ) ).as_ptr() as *mut CxxVector<u8> )     ).element( 2_usize  )) = 5_u8 ;
    assert!(((*(*((get_1()).as_ptr() as *mut CxxVector<u8>)).element(1_usize)) as i32) == (4));
    assert!(   (   (  *(    * ((std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ :: operator_deref ( LvalueRef::bind(&raw const v ) , ) ).as_ptr() as *mut CxxVector<u8> )     ).element( 2_usize  )  ) as i32   ) == ( 5 )    );
    return 0;
}
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<u8>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u8 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u8>;
    return <CxxAllocator<u8> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<u8>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u8>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u8>() as u64) as usize;
}
pub unsafe fn allocator_construct_4(_a0: LvalueRef<CxxAllocator<u8>>, mut object: *mut u8) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u8>;
    {
        let __p: *mut u8 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_u8);
        __p
    };
}
pub unsafe fn allocator_destroy_5(_a0: LvalueRef<CxxAllocator<u8>>, mut object: *mut u8) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u8>;
}
impl MoveAssignable for std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const g_0);
}
