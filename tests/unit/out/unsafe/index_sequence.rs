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
pub struct std_integer_sequence_unsigned_long__0__1__2_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_integer_sequence_unsigned_long__2__0_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_integer_sequence_int__0__1__2__3__4_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_integer_sequence_unsigned_long__0__1__2__3_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_integer_sequence_unsigned_long__0__1_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_0__int__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<i32>,
        rest_3: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest_2 = (rest_2.as_ptr() as *mut i32);
        let rest_3 = (rest_3.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest_2),
            RvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int__int_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int__int_>
    for std___cpp2rust_tuple_elements_0__int__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__int_>
    for std___cpp2rust_tuple_elements_1__int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__int__int_, __base)
            as *mut std___cpp2rust_tuple_elements_0__int__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__int_>
    for std___cpp2rust_tuple_elements_0__int__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2__int_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__int_>
    for std___cpp2rust_tuple_elements_2__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__int__int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_0__int__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__int_>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__int__int_,
            __base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__int__int_)
    }
}
impl std___cpp2rust_tuple_elements_0__int__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_2__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_2__int_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2__int_> for std___cpp2rust_tuple_elements_1__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__int_>
    for std___cpp2rust_tuple_elements_2__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__int__int_, __base)
            as *mut std___cpp2rust_tuple_elements_1__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_1__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__int_> for std___cpp2rust_tuple_elements_3_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int__int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_1__int__int_)
    }
}
impl std___cpp2rust_tuple_elements_1__int__int_ {}
impl std___cpp2rust_tuple_elements_2__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__int_ {
    pub __base: std___cpp2rust_tuple_elements_3_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__int_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__int_> for std___cpp2rust_tuple_elements_3_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_2__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_2__int_, __base)
            as *mut std___cpp2rust_tuple_elements_2__int_)
    }
}
impl std___cpp2rust_tuple_elements_2__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_3_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_3_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_3_ { __empty: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_0(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_2__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_2__int_);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__int__int_);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__int__int__int_);
    return LvalueRef::bind(&(*elements).element);
}
impl std_tuple_int__int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i32>,
        values_2: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut i32);
        let values_2 = (values_2.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__int__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__int__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__int__int_,
}
pub unsafe fn get_3(t: LvalueRef<Const<std_tuple_int__int__int_>>) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_int__int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_0(LvalueRef::bind(&(*t).__elements.__base.__base))).as_ptr()
            as *const i32),
    );
}
pub unsafe fn get_4(t: LvalueRef<Const<std_tuple_int__int__int_>>) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_int__int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_1(LvalueRef::bind(&(*t).__elements.__base))).as_ptr() as *const i32),
    );
}
pub unsafe fn get_5(t: LvalueRef<Const<std_tuple_int__int__int_>>) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_int__int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_2(LvalueRef::bind(&(*t).__elements))).as_ptr() as *const i32),
    );
}
pub unsafe fn make_tuple_6(
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<i32>,
    values_2: RvalueRef<i32>,
) -> std_tuple_int__int__int_ {
    let values_0 = (values_0.as_ptr() as *mut i32);
    let values_1 = (values_1.as_ptr() as *mut i32);
    let values_2 = (values_2.as_ptr() as *mut i32);
    return {
        let mut __v: std_tuple_int__int__int_ = ZeroInitialization::zero_init();
        std_tuple_int__int__int_::constructor_3_1(
            &raw mut __v,
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
        );
        __v
    };
}
pub unsafe fn pr_7(
    t: LvalueRef<Const<std_tuple_int__int__int_>>,
    mut _a1: std_integer_sequence_unsigned_long__0__1__2_,
) {
    let t = (t.as_ptr() as *const std_tuple_int__int__int_);
    {
        (libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (*((get_5(LvalueRef::bind(t))).as_ptr() as *const i32)),
        ));
        {
            (libc::printf(
                c"%d ".as_ptr() as *const libc::c_char,
                (*((get_4(LvalueRef::bind(t))).as_ptr() as *const i32)),
            ));
            (libc::printf(
                c"%d ".as_ptr() as *const libc::c_char,
                (*((get_3(LvalueRef::bind(t))).as_ptr() as *const i32)),
            ))
        }
    };
}
pub unsafe fn pr_8(
    t: LvalueRef<Const<std_tuple_int__int__int_>>,
    mut _a1: std_integer_sequence_unsigned_long__2__0_,
) {
    let t = (t.as_ptr() as *const std_tuple_int__int__int_);
    {
        (libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (*((get_3(LvalueRef::bind(t))).as_ptr() as *const i32)),
        ));
        (libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (*((get_5(LvalueRef::bind(t))).as_ptr() as *const i32)),
        ))
    };
}
pub unsafe fn pr_9(
    t: LvalueRef<Const<std_tuple_int__int__int_>>,
    mut _a1: std_integer_sequence_unsigned_long__0__1_,
) {
    let t = (t.as_ptr() as *const std_tuple_int__int__int_);
    {
        (libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (*((get_5(LvalueRef::bind(t))).as_ptr() as *const i32)),
        ));
        (libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (*((get_4(LvalueRef::bind(t))).as_ptr() as *const i32)),
        ))
    };
}
pub unsafe fn sum_10(mut _a0: std_integer_sequence_int__0__1__2__3__4_) -> i32 {
    return ((0) + ((1) + ((2) + ((3) + ((4) + (0))))));
}
pub unsafe fn sq_11(
    __return: *mut [i32; 4],
    mut _a0: std_integer_sequence_unsigned_long__0__1__2__3_,
) {
    __return.write(
        ([
            (((0_u64 as u64).wrapping_mul((0_u64 as u64))) as i32),
            (((1_u64 as u64).wrapping_mul((1_u64 as u64))) as i32),
            (((2_u64 as u64).wrapping_mul((2_u64 as u64))) as i32),
            (((3_u64 as u64).wrapping_mul((3_u64 as u64))) as i32),
        ]),
    );
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t: std_tuple_int__int__int_ = {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0 = 1);
            temporary!(__tmp_1 = 2);
            temporary!(__tmp_2 = 3);
            make_tuple_6(
                RvalueRef::bind(&mut __tmp_0),
                RvalueRef::bind(&mut __tmp_1),
                RvalueRef::bind(&mut __tmp_2),
            )
        })
    };
    pr_7(
        LvalueRef::bind(&t),
        <std_integer_sequence_unsigned_long__0__1__2_>::default(),
    );
    pr_8(
        LvalueRef::bind(&t),
        <std_integer_sequence_unsigned_long__2__0_>::default(),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (sum_10(<std_integer_sequence_int__0__1__2__3__4_>::default())),
    );
    object!(a, ([i32; 4]), |a| sq_11(
        a,
        <std_integer_sequence_unsigned_long__0__1__2__3_>::default(),
    ));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (a[(3_usize)]));
    let mut s: std_integer_sequence_unsigned_long__0__1_ =
        <std_integer_sequence_unsigned_long__0__1_>::default();
    pr_9(LvalueRef::bind(&t), s);
    0
}
impl CopyAssignable for std_tuple_int__int__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
