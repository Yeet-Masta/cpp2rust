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
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__
{
    pub f: FnPtr<fn(i32) -> i32>,
    pub g: FnPtr<fn(i32) -> i32>,
    pub n: i32,
}
impl Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ { pub unsafe fn getf ( this: LvalueRef<Self> , ) -> LvalueRef<FnPtr<fn(i32 ,) -> i32 > > { let this = (this.as_ptr() as *mut Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ ); return LvalueRef ::bind ( & mut ( * this ) . f ) ;
} pub unsafe fn getg ( this: LvalueRef<Self> , ) -> LvalueRef<FnPtr<fn(i32 ,) -> i32 > > { let this = (this.as_ptr() as *mut Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ ); return LvalueRef ::bind ( & mut ( * this ) . g ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct Box__lambda_at_no_unique_address_lambdas_cpp_22_12__ {
    pub f: FnPtr<fn(i32) -> i32>,
}
impl Box__lambda_at_no_unique_address_lambdas_cpp_22_12__ {
    pub unsafe fn ptr(this: LvalueRef<Self>) -> *mut FnPtr<fn(i32) -> i32> {
        let this = (this.as_ptr() as *mut Box__lambda_at_no_unique_address_lambdas_cpp_22_12__);
        return (&mut (*this).f as *mut FnPtr<fn(i32) -> i32>);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct Box__lambda_at_no_unique_address_lambdas_cpp_23_12__ {
    pub f: FnPtr<fn(i32) -> i32>,
}
impl Box__lambda_at_no_unique_address_lambdas_cpp_23_12__ {
    pub unsafe fn ptr(this: LvalueRef<Self>) -> *mut FnPtr<fn(i32) -> i32> {
        let this = (this.as_ptr() as *mut Box__lambda_at_no_unique_address_lambdas_cpp_23_12__);
        return (&mut (*this).f as *mut FnPtr<fn(i32) -> i32>);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct Boxes__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__
{
    pub f: Box__lambda_at_no_unique_address_lambdas_cpp_22_12__,
    pub g: Box__lambda_at_no_unique_address_lambdas_cpp_23_12__,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
        unsafe {
            return ((x) + (1));
        }
    });
    let mut b: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
        unsafe {
            return ((x) * (10));
        }
    });
    let mut t : Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ = Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ { f : a .copy_from() , g : b .copy_from() , n : 3 , } ;
    libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char , ( ( * ((Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ :: getf ( LvalueRef::bind(&raw mut t ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ) ) .call ( 2 , ) ) , ( ( * ((Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ :: getg ( LvalueRef::bind(&raw mut t ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ) ) .call ( 2 , ) ) , ) ;
    let r: *mut FnPtr<fn(i32) -> i32> = &mut t.g;
    let mut p: *mut FnPtr<fn(i32) -> i32> = (&mut t.f as *mut FnPtr<fn(i32) -> i32>);
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ((*r).call(5)),
        ((*p).call(5)),
        (t.f.call(1)),
    );
    let mut v : [ Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ ; 2] = [ Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ { f : a .copy_from() , g : b .copy_from() , n : 3 , } , Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ { f : a .copy_from() , g : b .copy_from() , n : 4 , } , ] ;
    libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char , ( ( * ((Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ :: getf ( LvalueRef::bind(&raw mut v [ ( 1 ) as usize ] ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ) ) .call ( 2 , ) ) , ( ( * ((Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ :: getg ( LvalueRef::bind(&raw mut v [ ( 1 ) as usize ] ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ) ) .call ( 2 , ) ) , ) ;
    let mut x : Boxes__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ = Boxes__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ { f : Box__lambda_at_no_unique_address_lambdas_cpp_22_12__ { f : a .copy_from() , } , g : Box__lambda_at_no_unique_address_lambdas_cpp_23_12__ { f : b .copy_from() , } , } ;
    let mut q: *mut FnPtr<fn(i32) -> i32> =
        Box__lambda_at_no_unique_address_lambdas_cpp_23_12__::ptr(LvalueRef::bind(&raw mut x.g));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((*Box__lambda_at_no_unique_address_lambdas_cpp_22_12__::ptr(LvalueRef::bind(
            &raw mut x.f,
        )))
        .call(7)),
        ((*q).call(7)),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((q)
            == (Box__lambda_at_no_unique_address_lambdas_cpp_23_12__::ptr(LvalueRef::bind(
                &raw mut x.g,
            )))) as i32),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
