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
pub struct std_piecewise_construct_t {
    __empty: EmptyObject,
}
pub static mut piecewise_construct_0: std::cell::LazyCell<std_piecewise_construct_t> =
    std::cell::LazyCell::new(|| unsafe { <std_piecewise_construct_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<libc::c_char>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut libc::c_char;
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub __base: std___cpp2rust_tuple_elements_1__char_refref_,
    pub element: *mut i32,
}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_;
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<libc::c_char>,
    ) {
        let first = first.as_ptr() as *mut libc::c_char;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_1__char_refref_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: *mut libc::c_char,
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__char_refref_;
        (&raw mut (*this).element).write((*_a0).element);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__int_refref_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: *mut i32,
}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref_;
        (&raw mut (*this).element).write((*_a0).element);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_1_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
) -> LvalueRef<i32> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
) -> LvalueRef<libc::c_char> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__char_refref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref_;
    return LvalueRef::bind((*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_int_refref__char_refref_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<libc::c_char>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut libc::c_char;
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int_refref__char_refref__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_refref__char_refref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
}
impl std_tuple_int_refref__char_refref_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_int_refref__char_refref_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_tuple_int_refref__char_refref_;
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
impl std_tuple_int_refref_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<i32>) {
        let values = values.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int_refref__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_refref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref_,
}
impl std_tuple_int_refref_ {
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_tuple_int_refref_>) {
        let _a0 = _a0.as_ptr() as *mut std_tuple_int_refref_;
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
pub unsafe fn get_4(t: LvalueRef<std_tuple_int_refref__char_refref_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int_refref__char_refref_;
    return LvalueRef::bind(
        (__cpp2rust_element_1(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_5(t: LvalueRef<std_tuple_int_refref__char_refref_>) -> LvalueRef<libc::c_char> {
    let t = t.as_ptr() as *mut std_tuple_int_refref__char_refref_;
    return LvalueRef::bind(
        (__cpp2rust_element_2(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut libc::c_char,
    );
}
pub unsafe fn get_6(t: LvalueRef<std_tuple_int_refref_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int_refref_;
    return LvalueRef::bind(
        (__cpp2rust_element_3(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn forward_as_tuple_7(
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<libc::c_char>,
) -> std_tuple_int_refref__char_refref_ {
    let values_0 = values_0.as_ptr() as *mut i32;
    let values_1 = values_1.as_ptr() as *mut libc::c_char;
    return {
        let mut __v: std_tuple_int_refref__char_refref_ = ZeroInitialization::zero_init();
        std_tuple_int_refref__char_refref_::constructor_3_1(
            &raw mut __v,
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn forward_as_tuple_8(values: RvalueRef<i32>) -> std_tuple_int_refref_ {
    let values = values.as_ptr() as *mut i32;
    return {
        let mut __v: std_tuple_int_refref_ = ZeroInitialization::zero_init();
        std_tuple_int_refref_::constructor_3_1(&raw mut __v, RvalueRef::bind(values));
        __v
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(y, CxxVector<(Vec<libc::c_char>, CxxVector<i32>)>, |y| {
        Constructor::construct(y, ())
    });
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        &mut *CxxVector::emplace_back(
            (&mut y).bind_lvalue(),
            (
                <LvalueRef<Const<std_piecewise_construct_t>>>::bind(
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut piecewise_construct_0)),
                ),
                <RvalueRef<std_tuple_int_refref__char_refref_>>::bind(
                    &mut ({
                        temporary!(__tmp_0 = 2);
                        temporary!(__tmp_1 = 'z' as libc::c_char);
                        forward_as_tuple_7(
                            RvalueRef::bind(&mut __tmp_0),
                            RvalueRef::bind(&mut __tmp_1),
                        )
                    }),
                ),
                <RvalueRef<std_tuple_int_refref_>>::bind(
                    &mut ({
                        temporary!(__tmp_2 = 4);
                        forward_as_tuple_8(RvalueRef::bind(&mut __tmp_2))
                    }),
                ),
            ),
        )
    };
    libc::printf(
        c"%s %zu\n".as_ptr() as *const libc::c_char,
        ((*(y).element(0_usize)).0).as_ptr(),
        ((*(y).element(0_usize)).1).size(),
    );
    0
}
pub unsafe fn allocator_allocate_9(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_10(
    self_: LvalueRef<CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (Vec<libc::c_char>, CxxVector<i32>) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>;
    return <CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_max_size_11(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_12(
    _a0: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(Vec<libc::c_char>, CxxVector<i32>)>() as u64)
        as usize;
}
pub unsafe fn allocator_construct_13(
    _a0: LvalueRef<CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>>,
    mut object: *mut (Vec<libc::c_char>, CxxVector<i32>),
    args: RvalueRef<(Vec<libc::c_char>, CxxVector<i32>)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, CxxVector<i32>);
    {
        let __p: *mut (Vec<libc::c_char>, CxxVector<i32>) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_14(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_destroy_15(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_16(
    _a0: LvalueRef<CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>>,
    mut object: *mut (Vec<libc::c_char>, CxxVector<i32>),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_pair_indexes_0__1_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_pair_indexes_0_ {
    __empty: EmptyObject,
}
pub unsafe fn pair_piecewise_17(
    __return: *mut (Vec<libc::c_char>, CxxVector<i32>),
    first: LvalueRef<std_tuple_int_refref__char_refref_>,
    second: LvalueRef<std_tuple_int_refref_>,
    mut _a2: cpp2rust_library_pair_indexes_0__1_,
    mut _a3: cpp2rust_library_pair_indexes_0_,
) {
    let first = first.as_ptr() as *mut std_tuple_int_refref__char_refref_;
    let second = second.as_ptr() as *mut std_tuple_int_refref_;
    {
        (&raw mut (*__return).0).write({
            let mut __tmp_3 =
                { (*((get_4(LvalueRef::bind(first))).as_ptr() as *mut i32)) as usize };
            vec![
                *((get_5(LvalueRef::bind(first),)).as_ptr() as *mut libc::c_char);
                (__tmp_3) as usize
            ]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>()
        });
        Constructor::construct(
            &raw mut (*__return).1,
            ((*((get_6(LvalueRef::bind(second))).as_ptr() as *mut i32)) as usize,),
        );
    };
    return;
}
pub unsafe fn pair_construct_18(
    __return: *mut (Vec<libc::c_char>, CxxVector<i32>),
    mut _a0: std_piecewise_construct_t,
    mut first: std_tuple_int_refref__char_refref_,
    mut second: std_tuple_int_refref_,
) {
    pair_piecewise_17(
        __return,
        LvalueRef::bind(&mut first),
        LvalueRef::bind(&mut second),
        <cpp2rust_library_pair_indexes_0__1_>::default(),
        <cpp2rust_library_pair_indexes_0_>::default(),
    );
    return;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>,
        (
            LvalueRef<Const<std_piecewise_construct_t>>,
            RvalueRef<std_tuple_int_refref__char_refref_>,
            RvalueRef<std_tuple_int_refref_>,
        ),
        OrphanRuleMarker,
    > for (Vec<libc::c_char>, CxxVector<i32>)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>>,
        p: *mut (Vec<libc::c_char>, CxxVector<i32>),
        __args: (
            LvalueRef<Const<std_piecewise_construct_t>>,
            RvalueRef<std_tuple_int_refref__char_refref_>,
            RvalueRef<std_tuple_int_refref_>,
        ),
    ) {
        let (args_2, args_3, args_4) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>;
        let args_2 = args_2.as_ptr() as *const std_piecewise_construct_t;
        let args_3 = args_3.as_ptr() as *mut std_tuple_int_refref__char_refref_;
        let args_4 = args_4.as_ptr() as *mut std_tuple_int_refref_;
        &({
            let __p: *mut (Vec<libc::c_char>, CxxVector<i32>) = (p as *mut ::libc::c_void).cast();
            pair_construct_18(
                __p,
                *args_2,
                {
                    let mut __v: std_tuple_int_refref__char_refref_ =
                        ZeroInitialization::zero_init();
                    std_tuple_int_refref__char_refref_::constructor_5(
                        &raw mut __v,
                        RvalueRef::bind(args_3),
                    );
                    __v
                },
                {
                    let mut __v: std_tuple_int_refref_ = ZeroInitialization::zero_init();
                    std_tuple_int_refref_::constructor_5(&raw mut __v, RvalueRef::bind(args_4));
                    __v
                },
            );
            __p
        });
    }
}
impl CopyAssignable for std_tuple_int_refref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_refref__char_refref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref__char_refref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const piecewise_construct_0);
}
