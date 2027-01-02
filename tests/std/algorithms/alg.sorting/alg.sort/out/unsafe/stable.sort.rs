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
pub struct p4_function_pointer_Item {
    pub key: i32,
    pub payload: i32,
}
pub unsafe fn by_key_0(
    a: LvalueRef<Const<p4_function_pointer_Item>>,
    b: LvalueRef<Const<p4_function_pointer_Item>>,
) -> bool {
    let a = a.as_ptr() as *const p4_function_pointer_Item;
    let b = b.as_ptr() as *const p4_function_pointer_Item;
    return ((*a).key) < ((*b).key);
}
pub unsafe fn test_1() {
    object!(v, CxxVector<p4_function_pointer_Item>, |v| {
        Constructor::construct(
            v,
            ((&mut (CxxInitializerList::new(
                &mut ([
                    p4_function_pointer_Item { key: 3, payload: 0 },
                    p4_function_pointer_Item { key: 1, payload: 1 },
                    p4_function_pointer_Item { key: 3, payload: 2 },
                    p4_function_pointer_Item { key: 2, payload: 3 },
                    p4_function_pointer_Item { key: 1, payload: 4 },
                ]) as *const p4_function_pointer_Item,
                5,
            )))
                .bind_parameter_object(),),
        )
    });
    stable_sort(
        (&mut ((v).begin())).bind_parameter_object(),
        (&mut ((v).end())).bind_parameter_object(),
        (&mut (Some(
            by_key_0
                as unsafe fn(
                    LvalueRef<Const<p4_function_pointer_Item>>,
                    LvalueRef<Const<p4_function_pointer_Item>>,
                ) -> bool,
        )))
            .bind_parameter_object(),
    );
    assert!((((*(v).element(0_usize)).key) == (1)) && (((*(v).element(0_usize)).payload) == (1)));
    assert!((((*(v).element(1_usize)).key) == (1)) && (((*(v).element(1_usize)).payload) == (4)));
    assert!((((*(v).element(2_usize)).key) == (2)) && (((*(v).element(2_usize)).payload) == (3)));
    assert!((((*(v).element(3_usize)).key) == (3)) && (((*(v).element(3_usize)).payload) == (0)));
    assert!((((*(v).element(4_usize)).key) == (3)) && (((*(v).element(4_usize)).payload) == (2)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_function_object_Descending {
    __empty: EmptyObject,
}
impl p4_function_object_Descending {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const p4_function_object_Descending;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) > (*b);
    }
}
pub unsafe fn test_2() {
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([2, 5, 1, 4, 3,]) as *const i32, 5)))
                .bind_parameter_object(),
        )
    ));
    stable_sort(
        (&mut ((v).begin())).bind_parameter_object(),
        (&mut ((v).end())).bind_parameter_object(),
        (&mut (<p4_function_object_Descending>::default())).bind_parameter_object(),
    );
    assert!(
        ((*(v).element(0_usize)) == (5))
            && ((*(v).element(1_usize)) == (4))
            && ((*(v).element(2_usize)) == (3))
            && ((*(v).element(3_usize)) == (2))
            && ((*(v).element(4_usize)) == (1))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_int_result_ByRemainder {
    pub divisor: i32,
}
impl p4_int_result_ByRemainder {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> i32 {
        let this = this.as_ptr() as *const p4_int_result_ByRemainder;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (((*a) % ((*this).divisor)) < ((*b) % ((*this).divisor))) as i32;
    }
}
pub unsafe fn test_3() {
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([5, 3, 4, 6, 7,]) as *const i32, 5)))
                .bind_parameter_object(),
        )
    ));
    stable_sort(
        (&mut ((v).begin())).bind_parameter_object(),
        (&mut ((v).end())).bind_parameter_object(),
        (&mut (p4_int_result_ByRemainder { divisor: 3 })).bind_parameter_object(),
    );
    assert!(
        ((*(v).element(0_usize)) == (3))
            && ((*(v).element(1_usize)) == (6))
            && ((*(v).element(2_usize)) == (4))
            && ((*(v).element(3_usize)) == (7))
            && ((*(v).element(4_usize)) == (5))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_2();
    test_3();
    return 0;
}
pub unsafe fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<p4_function_pointer_Item>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut p4_function_pointer_Item {
    let self_ = self_.as_ptr() as *mut CxxAllocator<p4_function_pointer_Item>;
    return <CxxAllocator<p4_function_pointer_Item> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_5(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_6(
    _a0: LvalueRef<Const<CxxAllocator<p4_function_pointer_Item>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<p4_function_pointer_Item>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<p4_function_pointer_Item>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<p4_function_pointer_Item>>,
    mut object: *mut p4_function_pointer_Item,
    args: LvalueRef<Const<p4_function_pointer_Item>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p4_function_pointer_Item>;
    let args = args.as_ptr() as *const p4_function_pointer_Item;
    {
        let __p: *mut p4_function_pointer_Item = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_9(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_10(
    _a0: LvalueRef<CxxAllocator<p4_function_pointer_Item>>,
    mut object: *mut p4_function_pointer_Item,
    args: RvalueRef<p4_function_pointer_Item>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p4_function_pointer_Item>;
    let args = args.as_ptr() as *mut p4_function_pointer_Item;
    {
        let __p: *mut p4_function_pointer_Item = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_11(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_12(
    _a0: LvalueRef<CxxAllocator<p4_function_pointer_Item>>,
    mut object: *mut p4_function_pointer_Item,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p4_function_pointer_Item>;
}
pub unsafe fn allocator_destroy_13(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for p4_function_object_Descending {
    type InvocableResult = bool;
    unsafe fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> bool {
        let (args_1, args_2) = __args;
        let f = f.as_ptr() as *mut Self;
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        Self::operator_call(
            LvalueRef::bind(&raw const (*f)),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        )
    }
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for p4_int_result_ByRemainder {
    type InvocableResult = i32;
    unsafe fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> i32 {
        let (args_1, args_2) = __args;
        let f = f.as_ptr() as *mut Self;
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        Self::operator_call(
            LvalueRef::bind(&raw const (*f)),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        )
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p4_function_pointer_Item {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for p4_function_pointer_Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
