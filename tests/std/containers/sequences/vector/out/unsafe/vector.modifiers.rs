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
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct p2_push_back_nothrow_move_Element {
    pub value: i32,
    pub moves: i32,
    pub copies: i32,
}
impl p2_push_back_nothrow_move_Element {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (&raw mut (*this).moves).write(0);
        (&raw mut (*this).copies).write(0);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p2_push_back_nothrow_move_Element>>,
    ) {
        let other = other.as_ptr() as *const p2_push_back_nothrow_move_Element;
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).moves).write((*other).moves);
        (&raw mut (*this).copies).write(((*other).copies) + (1));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<p2_push_back_nothrow_move_Element>,
    ) {
        let other = other.as_ptr() as *mut p2_push_back_nothrow_move_Element;
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).moves).write(((*other).moves) + (1));
        (&raw mut (*this).copies).write((*other).copies);
    }
}
pub unsafe fn test_0() {
    object!(v, CxxVector<p2_push_back_nothrow_move_Element>, |v| {
        Constructor::construct(v, ())
    });
    {
        temporary!(__tmp_0: p2_push_back_nothrow_move_Element = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_0,
                p2_push_back_nothrow_move_Element::constructor_1(&raw mut __tmp_0, 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: p2_push_back_nothrow_move_Element = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_1,
                p2_push_back_nothrow_move_Element::constructor_1(&raw mut __tmp_1, 2)
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        (((*(v).element(0_usize)).value) == (1))
            && (((*(v).element(0_usize)).moves) == (2))
            && (((*(v).element(0_usize)).copies) == (0))
    );
    assert!(
        (((*(v).element(1_usize)).value) == (2))
            && (((*(v).element(1_usize)).moves) == (1))
            && (((*(v).element(1_usize)).copies) == (0))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct p2_push_back_throwing_move_copyable_Element {
    pub value: i32,
    pub moves: i32,
    pub copies: i32,
}
impl p2_push_back_throwing_move_copyable_Element {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (&raw mut (*this).moves).write(0);
        (&raw mut (*this).copies).write(0);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p2_push_back_throwing_move_copyable_Element>>,
    ) {
        let other = other.as_ptr() as *const p2_push_back_throwing_move_copyable_Element;
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).moves).write((*other).moves);
        (&raw mut (*this).copies).write(((*other).copies) + (1));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<p2_push_back_throwing_move_copyable_Element>,
    ) {
        let other = other.as_ptr() as *mut p2_push_back_throwing_move_copyable_Element;
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).moves).write(((*other).moves) + (1));
        (&raw mut (*this).copies).write((*other).copies);
    }
}
pub unsafe fn test_1() {
    object!(
        v,
        CxxVector<p2_push_back_throwing_move_copyable_Element>,
        |v| Constructor::construct(v, ())
    );
    {
        temporary!(__tmp_2: p2_push_back_throwing_move_copyable_Element = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_2,
                p2_push_back_throwing_move_copyable_Element::constructor_1(&raw mut __tmp_2, 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_3: p2_push_back_throwing_move_copyable_Element = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_3,
                p2_push_back_throwing_move_copyable_Element::constructor_1(&raw mut __tmp_3, 2)
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        (((*(v).element(0_usize)).value) == (1))
            && (((*(v).element(0_usize)).moves) == (1))
            && (((*(v).element(0_usize)).copies) == (1))
    );
    assert!(
        (((*(v).element(1_usize)).value) == (2))
            && (((*(v).element(1_usize)).moves) == (1))
            && (((*(v).element(1_usize)).copies) == (0))
    );
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct p2_push_back_throwing_move_not_copyable_Element {
    pub value: i32,
    pub moves: i32,
}
impl p2_push_back_throwing_move_not_copyable_Element {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<p2_push_back_throwing_move_not_copyable_Element>,
    ) {
        let other = other.as_ptr() as *mut p2_push_back_throwing_move_not_copyable_Element;
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).moves).write(((*other).moves) + (1));
    }
}
pub unsafe fn test_2() {
    object!(
        v,
        CxxVector<p2_push_back_throwing_move_not_copyable_Element>,
        |v| Constructor::construct(v, ())
    );
    {
        temporary!(__tmp_4: p2_push_back_throwing_move_not_copyable_Element = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_4,
                p2_push_back_throwing_move_not_copyable_Element::constructor_1(&raw mut __tmp_4, 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_5: p2_push_back_throwing_move_not_copyable_Element = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_5,
                p2_push_back_throwing_move_not_copyable_Element::constructor_1(&raw mut __tmp_5, 2)
            ))
            .bind_rvalue(),
        )
    };
    assert!((((*(v).element(0_usize)).value) == (1)) && (((*(v).element(0_usize)).moves) == (2)));
    assert!((((*(v).element(1_usize)).value) == (2)) && (((*(v).element(1_usize)).moves) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct p2_push_back_vector_of_vectors_Element {
    pub copies: i32,
}
impl p2_push_back_vector_of_vectors_Element {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p2_push_back_vector_of_vectors_Element>>,
    ) {
        let other = other.as_ptr() as *const p2_push_back_vector_of_vectors_Element;
        (&raw mut (*this).copies).write(((*other).copies) + (1));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<p2_push_back_vector_of_vectors_Element>,
    ) {
        let other = other.as_ptr() as *mut p2_push_back_vector_of_vectors_Element;
        (&raw mut (*this).copies).write((*other).copies);
    }
}
impl Default for p2_push_back_vector_of_vectors_Element {
    fn default() -> Self {
        unsafe { p2_push_back_vector_of_vectors_Element { copies: 0 } }
    }
}
pub unsafe fn test_3() {
    object!(
        inner,
        CxxVector<p2_push_back_vector_of_vectors_Element>,
        |inner| Constructor::construct(inner, (1_usize,))
    );
    object!(
        v,
        CxxVector<CxxVector<p2_push_back_vector_of_vectors_Element>>,
        |v| Constructor::construct(v, ())
    );
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut inner).bind_lvalue_const());
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut inner).bind_lvalue_const());
    assert!(((*(*(v).element(0_usize)).element(0_usize)).copies) == (1));
    assert!(((*(*(v).element(1_usize)).element(0_usize)).copies) == (1));
}
pub static mut destructions_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut assignments_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct p5_erase_range_counts_Element {
    pub value: i32,
}
impl p5_erase_range_counts_Element {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p5_erase_range_counts_Element>>,
    ) {
        let other = other.as_ptr() as *const p5_erase_range_counts_Element;
        (&raw mut (*this).value).write((*other).value);
    }
}
impl CopyAssignable for p5_erase_range_counts_Element {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<p5_erase_range_counts_Element>>,
    ) -> LvalueRef<p5_erase_range_counts_Element> {
        let this = this.as_ptr() as *mut p5_erase_range_counts_Element;
        let other = other.as_ptr() as *const p5_erase_range_counts_Element;
        (*this).value = (*other).value;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut assignments_5)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for p5_erase_range_counts_Element {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut p5_erase_range_counts_Element;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_4)).prefix_inc();
    }
}
pub unsafe fn test_6() {
    object!(v, CxxVector<p5_erase_range_counts_Element>, |v| {
        Constructor::construct(v, ())
    });
    CxxVector::reserve((&mut v).bind_lvalue(), 5_usize);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (5) {
            'for_body: {
                {
                    temporary!(__tmp_6: p5_erase_range_counts_Element = ZeroInitialization::zero_init());
                    CxxVector::push_back(
                        (&mut v).bind_lvalue(),
                        (temporary!(
                            __tmp_6,
                            p5_erase_range_counts_Element::constructor_1(&raw mut __tmp_6, i)
                        ))
                        .bind_rvalue(),
                    )
                };
            }
            i.prefix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_4)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut assignments_5)) = 0;
    {
        temporary!(__tmp_8: RandomAccessIterator<p5_erase_range_counts_Element> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<p5_erase_range_counts_Element> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<p5_erase_range_counts_Element> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<p5_erase_range_counts_Element> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_7,
                Constructor::construct(
                    &raw mut __tmp_7,
                    ((temporary!(
                        __tmp_8,
                        Addition::addition(
                            &raw mut __tmp_8,
                            (&mut ((v).begin())).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_9,
                Constructor::construct(
                    &raw mut __tmp_9,
                    ((temporary!(
                        __tmp_10,
                        Addition::addition(
                            &raw mut __tmp_10,
                            (&mut ((v).begin())).bind_lvalue_const(),
                            (&(3_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_4)) == (2));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut assignments_5)) == (2));
    assert!(
        (((v).size()) == (3_usize))
            && (((*(v).element(0_usize)).value) == (0))
            && (((*(v).element(1_usize)).value) == (3))
            && (((*(v).element(2_usize)).value) == (4))
    );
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
    test_2();
    test_3();
    test_6();
    return 0;
}
pub unsafe fn allocator_allocate_7(
    self_: LvalueRef<CxxAllocator<p2_push_back_vector_of_vectors_Element>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut p2_push_back_vector_of_vectors_Element {
    let self_ = self_.as_ptr() as *mut CxxAllocator<p2_push_back_vector_of_vectors_Element>;
    return <CxxAllocator<p2_push_back_vector_of_vectors_Element> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_8(
    self_: LvalueRef<CxxAllocator<p2_push_back_nothrow_move_Element>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut p2_push_back_nothrow_move_Element {
    let self_ = self_.as_ptr() as *mut CxxAllocator<p2_push_back_nothrow_move_Element>;
    return <CxxAllocator<p2_push_back_nothrow_move_Element> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_9(
    self_: LvalueRef<CxxAllocator<p2_push_back_throwing_move_copyable_Element>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut p2_push_back_throwing_move_copyable_Element {
    let self_ = self_.as_ptr() as *mut CxxAllocator<p2_push_back_throwing_move_copyable_Element>;
    return <CxxAllocator<p2_push_back_throwing_move_copyable_Element> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_10(
    self_: LvalueRef<CxxAllocator<p2_push_back_throwing_move_not_copyable_Element>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut p2_push_back_throwing_move_not_copyable_Element {
    let self_ =
        self_.as_ptr() as *mut CxxAllocator<p2_push_back_throwing_move_not_copyable_Element>;
    return <CxxAllocator<p2_push_back_throwing_move_not_copyable_Element > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_allocate_11(
    self_: LvalueRef<CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut CxxVector<p2_push_back_vector_of_vectors_Element> {
    let self_ =
        self_.as_ptr() as *mut CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>;
    return <CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element> > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_allocate_12(
    self_: LvalueRef<CxxAllocator<p5_erase_range_counts_Element>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut p5_erase_range_counts_Element {
    let self_ = self_.as_ptr() as *mut CxxAllocator<p5_erase_range_counts_Element>;
    return <CxxAllocator<p5_erase_range_counts_Element> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_max_size_13(
    _a0: LvalueRef<Const<CxxAllocator<p2_push_back_vector_of_vectors_Element>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<p2_push_back_vector_of_vectors_Element>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<p2_push_back_vector_of_vectors_Element>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_14(
    _a0: LvalueRef<Const<CxxAllocator<p2_push_back_nothrow_move_Element>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<p2_push_back_nothrow_move_Element>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<p2_push_back_nothrow_move_Element>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_15(
    _a0: LvalueRef<Const<CxxAllocator<p2_push_back_throwing_move_copyable_Element>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<p2_push_back_throwing_move_copyable_Element>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<p2_push_back_throwing_move_copyable_Element>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_16(
    _a0: LvalueRef<Const<CxxAllocator<p2_push_back_throwing_move_not_copyable_Element>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<p2_push_back_throwing_move_not_copyable_Element>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<p2_push_back_throwing_move_not_copyable_Element>() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_17(
    _a0: LvalueRef<Const<CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>>>,
) -> usize {
    let _a0 =
        _a0.as_ptr() as *const CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<CxxVector<p2_push_back_vector_of_vectors_Element>>() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_18(
    _a0: LvalueRef<Const<CxxAllocator<p5_erase_range_counts_Element>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<p5_erase_range_counts_Element>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<p5_erase_range_counts_Element>() as u64)
        as usize;
}
pub unsafe fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<p2_push_back_nothrow_move_Element>>,
    mut object: *mut p2_push_back_nothrow_move_Element,
    args: RvalueRef<p2_push_back_nothrow_move_Element>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p2_push_back_nothrow_move_Element>;
    let args = args.as_ptr() as *mut p2_push_back_nothrow_move_Element;
    {
        let __p: *mut p2_push_back_nothrow_move_Element = (object as *mut ::libc::c_void).cast();
        p2_push_back_nothrow_move_Element::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_20(
    _a0: LvalueRef<CxxAllocator<p2_push_back_throwing_move_copyable_Element>>,
    mut object: *mut p2_push_back_throwing_move_copyable_Element,
    args: RvalueRef<p2_push_back_throwing_move_copyable_Element>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p2_push_back_throwing_move_copyable_Element>;
    let args = args.as_ptr() as *mut p2_push_back_throwing_move_copyable_Element;
    {
        let __p: *mut p2_push_back_throwing_move_copyable_Element =
            (object as *mut ::libc::c_void).cast();
        p2_push_back_throwing_move_copyable_Element::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_21(
    _a0: LvalueRef<CxxAllocator<p2_push_back_throwing_move_copyable_Element>>,
    mut object: *mut p2_push_back_throwing_move_copyable_Element,
    args: LvalueRef<Const<p2_push_back_throwing_move_copyable_Element>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p2_push_back_throwing_move_copyable_Element>;
    let args = args.as_ptr() as *const p2_push_back_throwing_move_copyable_Element;
    {
        let __p: *mut p2_push_back_throwing_move_copyable_Element =
            (object as *mut ::libc::c_void).cast();
        p2_push_back_throwing_move_copyable_Element::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<p2_push_back_throwing_move_not_copyable_Element>>,
    mut object: *mut p2_push_back_throwing_move_not_copyable_Element,
    args: RvalueRef<p2_push_back_throwing_move_not_copyable_Element>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p2_push_back_throwing_move_not_copyable_Element>;
    let args = args.as_ptr() as *mut p2_push_back_throwing_move_not_copyable_Element;
    {
        let __p: *mut p2_push_back_throwing_move_not_copyable_Element =
            (object as *mut ::libc::c_void).cast();
        p2_push_back_throwing_move_not_copyable_Element::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_23(
    _a0: LvalueRef<CxxAllocator<p2_push_back_vector_of_vectors_Element>>,
    mut object: *mut p2_push_back_vector_of_vectors_Element,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p2_push_back_vector_of_vectors_Element>;
    {
        let __p: *mut p2_push_back_vector_of_vectors_Element =
            (object as *mut ::libc::c_void).cast();
        (__p).write(<p2_push_back_vector_of_vectors_Element>::default());
        __p
    };
}
pub unsafe fn allocator_construct_24(
    _a0: LvalueRef<CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>>,
    mut object: *mut CxxVector<p2_push_back_vector_of_vectors_Element>,
    args: LvalueRef<Const<CxxVector<p2_push_back_vector_of_vectors_Element>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>;
    let args = args.as_ptr() as *const CxxVector<p2_push_back_vector_of_vectors_Element>;
    {
        let __p: *mut CxxVector<p2_push_back_vector_of_vectors_Element> =
            (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_25(
    _a0: LvalueRef<CxxAllocator<p5_erase_range_counts_Element>>,
    mut object: *mut p5_erase_range_counts_Element,
    args: RvalueRef<p5_erase_range_counts_Element>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p5_erase_range_counts_Element>;
    let args = args.as_ptr() as *mut p5_erase_range_counts_Element;
    {
        let __p: *mut p5_erase_range_counts_Element = (object as *mut ::libc::c_void).cast();
        p5_erase_range_counts_Element::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_26(
    _a0: LvalueRef<CxxAllocator<p5_erase_range_counts_Element>>,
    mut object: *mut p5_erase_range_counts_Element,
    args: LvalueRef<Const<p5_erase_range_counts_Element>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p5_erase_range_counts_Element>;
    let args = args.as_ptr() as *const p5_erase_range_counts_Element;
    {
        let __p: *mut p5_erase_range_counts_Element = (object as *mut ::libc::c_void).cast();
        p5_erase_range_counts_Element::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_27(
    _a0: LvalueRef<CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>>,
    mut object: *mut CxxVector<p2_push_back_vector_of_vectors_Element>,
    args: RvalueRef<CxxVector<p2_push_back_vector_of_vectors_Element>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>;
    let args = args.as_ptr() as *mut CxxVector<p2_push_back_vector_of_vectors_Element>;
    {
        let __p: *mut CxxVector<p2_push_back_vector_of_vectors_Element> =
            (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_28(
    _a0: LvalueRef<CxxAllocator<p2_push_back_vector_of_vectors_Element>>,
    mut object: *mut p2_push_back_vector_of_vectors_Element,
    args: LvalueRef<Const<p2_push_back_vector_of_vectors_Element>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p2_push_back_vector_of_vectors_Element>;
    let args = args.as_ptr() as *const p2_push_back_vector_of_vectors_Element;
    {
        let __p: *mut p2_push_back_vector_of_vectors_Element =
            (object as *mut ::libc::c_void).cast();
        p2_push_back_vector_of_vectors_Element::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_29(
    _a0: LvalueRef<CxxAllocator<p2_push_back_vector_of_vectors_Element>>,
    mut object: *mut p2_push_back_vector_of_vectors_Element,
    args: RvalueRef<p2_push_back_vector_of_vectors_Element>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p2_push_back_vector_of_vectors_Element>;
    let args = args.as_ptr() as *mut p2_push_back_vector_of_vectors_Element;
    {
        let __p: *mut p2_push_back_vector_of_vectors_Element =
            (object as *mut ::libc::c_void).cast();
        p2_push_back_vector_of_vectors_Element::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_destroy_30(
    _a0: LvalueRef<CxxAllocator<p2_push_back_vector_of_vectors_Element>>,
    mut object: *mut p2_push_back_vector_of_vectors_Element,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p2_push_back_vector_of_vectors_Element>;
}
pub unsafe fn allocator_destroy_31(
    _a0: LvalueRef<CxxAllocator<p2_push_back_nothrow_move_Element>>,
    mut object: *mut p2_push_back_nothrow_move_Element,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p2_push_back_nothrow_move_Element>;
}
pub unsafe fn allocator_destroy_32(
    _a0: LvalueRef<CxxAllocator<p2_push_back_throwing_move_copyable_Element>>,
    mut object: *mut p2_push_back_throwing_move_copyable_Element,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p2_push_back_throwing_move_copyable_Element>;
}
pub unsafe fn allocator_destroy_33(
    _a0: LvalueRef<CxxAllocator<p2_push_back_throwing_move_not_copyable_Element>>,
    mut object: *mut p2_push_back_throwing_move_not_copyable_Element,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p2_push_back_throwing_move_not_copyable_Element>;
}
pub unsafe fn allocator_destroy_34(
    _a0: LvalueRef<CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>>,
    mut object: *mut CxxVector<p2_push_back_vector_of_vectors_Element>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_35(
    _a0: LvalueRef<CxxAllocator<p5_erase_range_counts_Element>>,
    mut object: *mut p5_erase_range_counts_Element,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p5_erase_range_counts_Element>;
    <p5_erase_range_counts_Element as Destructible>::destroy(LvalueRef::bind(&raw mut (*object)));
}
impl Constructor<(RvalueRef<Self>,)> for p2_push_back_nothrow_move_Element {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        p2_push_back_nothrow_move_Element::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p2_push_back_throwing_move_copyable_Element {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        p2_push_back_throwing_move_copyable_Element::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p2_push_back_throwing_move_copyable_Element {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        p2_push_back_throwing_move_copyable_Element::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p2_push_back_throwing_move_not_copyable_Element {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        p2_push_back_throwing_move_not_copyable_Element::constructor_3(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<()> for p2_push_back_vector_of_vectors_Element {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p5_erase_range_counts_Element {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        p5_erase_range_counts_Element::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p5_erase_range_counts_Element {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        p5_erase_range_counts_Element::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p2_push_back_vector_of_vectors_Element {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        p2_push_back_vector_of_vectors_Element::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p2_push_back_vector_of_vectors_Element {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        p2_push_back_vector_of_vectors_Element::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const destructions_4);
    std::cell::LazyCell::force(&*&raw const assignments_5);
}
