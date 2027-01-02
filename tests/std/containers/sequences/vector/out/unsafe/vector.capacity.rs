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
pub struct Foo {
    pub v: i32,
    pub w: i32,
}
impl Foo {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Foo {
    fn default() -> Self {
        unsafe { Foo { v: 0_i32, w: 7 } }
    }
}
pub unsafe fn test_0() {
    object!(v, CxxVector<Foo>, |v| Constructor::construct(v, (1_usize,)));
    (*(v).element(0_usize)).v = 5;
    (*(v).element(0_usize)).w = 9;
    CxxVector::resize((&mut v).bind_lvalue(), 0_usize);
    CxxVector::resize((&mut v).bind_lvalue(), 2_usize);
    assert!((((*(v).element(0_usize)).v) == (0)) && (((*(v).element(0_usize)).w) == (7)));
    assert!((((*(v).element(1_usize)).v) == (0)) && (((*(v).element(1_usize)).w) == (7)));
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
)]
pub struct p18_copy_insertable_only_Fixed {
    pub v: i32,
}
impl p18_copy_insertable_only_Fixed {
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<p18_copy_insertable_only_Fixed>>,
    ) {
        let this = this.as_ptr() as *mut p18_copy_insertable_only_Fixed;
        let _a0 = _a0.as_ptr() as *const p18_copy_insertable_only_Fixed;
        assert!(false);
    }
}
impl CopyAssignable for p18_copy_insertable_only_Fixed {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        p18_copy_insertable_only_Fixed::copy_assign(
            this,
            LvalueRef::bind(src.as_ptr() as *const p18_copy_insertable_only_Fixed),
        );
        this
    }
}
impl MoveAssignable for p18_copy_insertable_only_Fixed {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        p18_copy_insertable_only_Fixed::copy_assign(
            this,
            LvalueRef::bind(src.as_ptr() as *mut p18_copy_insertable_only_Fixed),
        );
        this
    }
}
pub unsafe fn test_1() {
    object!(v, CxxVector<p18_copy_insertable_only_Fixed>, |v| {
        Constructor::construct(
            v,
            ((&mut (CxxInitializerList::new(
                &mut ([p18_copy_insertable_only_Fixed { v: 1 }])
                    as *const p18_copy_insertable_only_Fixed,
                1,
            )))
                .bind_parameter_object(),),
        )
    });
    CxxVector::resize_value(
        (&mut v).bind_lvalue(),
        4_usize,
        (&mut *(v).element(0_usize)).bind_lvalue_const(),
    );
    assert!(((v).size()) == (4_usize));
    {
        let mut __begin1: RandomAccessIterator<p18_copy_insertable_only_Fixed> = (v).begin();
        let mut __end1: RandomAccessIterator<p18_copy_insertable_only_Fixed> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let f: *const p18_copy_insertable_only_Fixed =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut p18_copy_insertable_only_Fixed));
            assert!(((*f).v) == (1));
        }
    }
    CxxVector::resize_value(
        (&mut v).bind_lvalue(),
        2_usize,
        (&mut (p18_copy_insertable_only_Fixed { v: 9 })).bind_lvalue_const(),
    );
    assert!((((v).size()) == (2_usize)) && (((*(v).element(1_usize)).v) == (1)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    return 0;
}
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<Foo>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Foo {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Foo>;
    return <CxxAllocator<Foo> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<p18_copy_insertable_only_Fixed>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut p18_copy_insertable_only_Fixed {
    let self_ = self_.as_ptr() as *mut CxxAllocator<p18_copy_insertable_only_Fixed>;
    return <CxxAllocator<p18_copy_insertable_only_Fixed> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_max_size_4(_a0: LvalueRef<Const<CxxAllocator<Foo>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Foo>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Foo>() as u64) as usize;
}
pub unsafe fn allocator_max_size_5(
    _a0: LvalueRef<Const<CxxAllocator<p18_copy_insertable_only_Fixed>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<p18_copy_insertable_only_Fixed>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<p18_copy_insertable_only_Fixed>() as u64)
        as usize;
}
pub unsafe fn allocator_construct_6(_a0: LvalueRef<CxxAllocator<Foo>>, mut object: *mut Foo) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Foo>;
    {
        let __p: *mut Foo = (object as *mut ::libc::c_void).cast();
        (__p).write(<Foo>::default());
        __p
    };
}
pub unsafe fn allocator_construct_7(
    _a0: LvalueRef<CxxAllocator<Foo>>,
    mut object: *mut Foo,
    args: RvalueRef<Foo>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Foo>;
    let args = args.as_ptr() as *mut Foo;
    {
        let __p: *mut Foo = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<p18_copy_insertable_only_Fixed>>,
    mut object: *mut p18_copy_insertable_only_Fixed,
    args: LvalueRef<Const<p18_copy_insertable_only_Fixed>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p18_copy_insertable_only_Fixed>;
    let args = args.as_ptr() as *const p18_copy_insertable_only_Fixed;
    {
        let __p: *mut p18_copy_insertable_only_Fixed = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_9(
    _a0: LvalueRef<CxxAllocator<p18_copy_insertable_only_Fixed>>,
    mut object: *mut p18_copy_insertable_only_Fixed,
    args: RvalueRef<p18_copy_insertable_only_Fixed>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p18_copy_insertable_only_Fixed>;
    let args = args.as_ptr() as *mut p18_copy_insertable_only_Fixed;
    {
        let __p: *mut p18_copy_insertable_only_Fixed = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_10(_a0: LvalueRef<CxxAllocator<Foo>>, mut object: *mut Foo) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Foo>;
}
pub unsafe fn allocator_destroy_11(
    _a0: LvalueRef<CxxAllocator<p18_copy_insertable_only_Fixed>>,
    mut object: *mut p18_copy_insertable_only_Fixed,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p18_copy_insertable_only_Fixed>;
}
impl Constructor<()> for Foo {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Foo {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p18_copy_insertable_only_Fixed {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for p18_copy_insertable_only_Fixed {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
