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
pub struct std_default_delete_int_ptrarrarr_ {
    __empty: u8,
}
impl std_default_delete_int_ptrarrarr_ {
    pub unsafe fn operator_call_3_int_ptr(this: LvalueRef<Const<Self>>, mut p: *mut *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_int_ptrarrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<*mut i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptrptr__std_default_delete_int_ptrarrarr___true_ {
    pub pointer_: *mut *mut i32,
}
impl std___unique_ptr_data_int_ptrptr__std_default_delete_int_ptrarrarr___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut *mut i32) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_int_ptrptr__std_default_delete_int_ptrarrarr___true_);
        let mut deleter: std_default_delete_int_ptrarrarr_ =
            <std_default_delete_int_ptrarrarr_>::default();
        std_default_delete_int_ptrarrarr_::operator_call_3_int_ptr(
            LvalueRef::bind(&raw const deleter),
            p,
        );
    }
}
impl std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut *mut i32) {
        std___unique_ptr_data_int_ptrptr__std_default_delete_int_ptrarrarr___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__ {
    data_: std___unique_ptr_data_int_ptrptr__std_default_delete_int_ptrarrarr___true_,
}
impl std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__ {
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<*mut i32> {
        let this = (this.as_ptr()
            as *const std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
}
impl Destructible for std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptrptr__std_default_delete_int_ptrarrarr___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__,
    mut size: usize,
) {
    std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__::constructor_3_1(
        __return,
        Box::leak(
            (0..size)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut i32]>>(),
        )
        .as_mut_ptr(),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub x1: *mut i32,
    pub x2: *mut i32,
}
pub unsafe fn mkPair_1(x1: LvalueRef<i32>, x2: LvalueRef<i32>) -> Pair {
    let x1 = (x1.as_ptr() as *mut i32);
    let x2 = (x2.as_ptr() as *mut i32);
    return Pair { x1: x1, x2: x2 };
}
pub unsafe fn fill_2(
    arr: LvalueRef<std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__>,
    n1: LvalueRef<i32>,
) {
    let arr =
        (arr.as_ptr() as *mut std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__);
    let n1 = (n1.as_ptr() as *mut i32);
    let mut n2: i32 = (*n1);
    let mut pair: Pair = mkPair_1(LvalueRef::bind(n1), LvalueRef::bind(&mut n2));
    (*((std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__::operator_index(
        LvalueRef::bind(&raw const (*arr)),
        0_usize,
    ))
    .as_ptr() as *mut *mut i32)) = (pair.x1);
    (*((std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__::operator_index(
        LvalueRef::bind(&raw const (*arr)),
        1_usize,
    ))
    .as_ptr() as *mut *mut i32)) = (pair.x2);
}
pub unsafe fn any_3(
    arr: LvalueRef<std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__>,
    n1: LvalueRef<i32>,
) -> bool {
    let arr =
        (arr.as_ptr() as *mut std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__);
    let n1 = (n1.as_ptr() as *mut i32);
    let mut out: bool = false;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*n1)) {
            'for_body: {
                out = ( out ) || ( ( ( ( * ( * ((std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * arr ) ) , ( i as usize ) , ) ).as_ptr() as *mut *mut i32 ) ) ) ) == ( 0 ) ) ) ;
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: i32 = 2;
    object!(
        arr,
        (std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__),
        |arr| make_unique_0(arr, (n as usize),)
    );
    fill_2(LvalueRef::bind(&mut arr), LvalueRef::bind(&mut n));
    return (any_3(LvalueRef::bind(&mut arr), LvalueRef::bind(&mut n)) as i32);
}
impl MoveAssignable for std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
