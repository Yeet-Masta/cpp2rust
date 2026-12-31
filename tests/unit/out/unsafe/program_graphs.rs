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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind((__this.as_ptr() as *const std_exception)))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_exception) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = (this.as_ptr() as *mut std_exception);
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = (_a0.as_ptr() as *const std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_exception);
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, f64) ; type Pointer = *mut (Vec<libc::c_char>, f64) ; type Reference = LvalueRef<(Vec<libc::c_char>, f64) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, f64) ; type Pointer = *const (Vec<libc::c_char>, f64) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, f64) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true__
{
    type DifferenceType = isize;
    type ValueType = std_tuple_int__int__int_;
    type Pointer = *const std_tuple_int__int__int_;
    type Reference = LvalueRef<Const<std_tuple_int__int__int_>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn __invoke_0(
    f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
    args: LvalueRef<Const<Num>>,
) -> f64 {
    let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
    let args = (args.as_ptr() as *const Num);
    {
        return (*f).__base.call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_1(
    f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
    args: LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>>,
) -> f64 {
    let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
    let args = (args.as_ptr() as *const std_unique_ptr_Mul__std_default_delete_Mul__);
    {
        return (*f).__base_3.call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_2(
    f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
    args: LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__>>,
) -> f64 {
    let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
    let args = (args.as_ptr() as *const std_unique_ptr_Add__std_default_delete_Add__);
    {
        return (*f).__base_2.call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_3(
    f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
    args: LvalueRef<Const<Var>>,
) -> f64 {
    let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
    let args = (args.as_ptr() as *const Var);
    {
        return (*f).__base_1.call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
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
pub struct std_equal_to_Pt_ {
    __empty: u8,
}
impl std_equal_to_Pt_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Pt>>,
        b: LvalueRef<Const<Pt>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_Pt_);
        let a = (a.as_ptr() as *const Pt);
        let b = (b.as_ptr() as *const Pt);
        return Pt::operator_eq(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_greater_std_pair_int__int__ {
    __empty: u8,
}
impl std_greater_std_pair_int__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(i32, i32)>>,
        b: LvalueRef<Const<(i32, i32)>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_greater_std_pair_int__int__);
        let a = (a.as_ptr() as *const (i32, i32));
        let b = (b.as_ptr() as *const (i32, i32));
        return LessThanComparable::is_less((b).bind_lvalue_const(), (a).bind_lvalue_const());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: u8,
}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr()
            as *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return libcc2rs::is_lt((StrongOrdering::from((*a).compare_chars((*b).chars()))));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_tuple_int__int__int__ {
    __empty: u8,
}
impl std_less_std_tuple_int__int__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_tuple_int__int__int_>>,
        b: LvalueRef<Const<std_tuple_int__int__int_>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_tuple_int__int__int__);
        let a = (a.as_ptr() as *const std_tuple_int__int__int_);
        let b = (b.as_ptr() as *const std_tuple_int__int__int_);
        return libcc2rs::is_lt(
            ({
                let _a: *const std_tuple_int__int__int_ = a;
                operator_cmp_4(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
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
        first: LvalueRef<Const<i32>>,
        rest_2: LvalueRef<i32>,
        rest_3: LvalueRef<Const<i32>>,
    ) {
        let first = (first.as_ptr() as *const i32);
        let rest_2 = (rest_2.as_ptr() as *mut i32);
        let rest_3 = (rest_3.as_ptr() as *const i32);
        std___cpp2rust_tuple_elements_1__int__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest_2),
            LvalueRef::bind(rest_3),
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
        first: LvalueRef<i32>,
        rest: LvalueRef<Const<i32>>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *const i32);
        std___cpp2rust_tuple_elements_2__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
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
        first: LvalueRef<Const<i32>>,
    ) {
        let first = (first.as_ptr() as *const i32);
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
pub static mut value_5: libcc2rs::LazyStatic<usize> = libcc2rs::LazyStatic::new(|| unsafe { 3 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_int__int__int__ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__int__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_9(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__int__int__int_);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_10(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__int__int_);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_11(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_2__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_2__int_);
    return LvalueRef::bind(&(*elements).element);
}
impl std_tuple_int__int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<Const<i32>>,
        values_1: LvalueRef<i32>,
        values_2: LvalueRef<Const<i32>>,
    ) {
        let values_0 = (values_0.as_ptr() as *const i32);
        let values_1 = (values_1.as_ptr() as *mut i32);
        let values_2 = (values_2.as_ptr() as *const i32);
        std___cpp2rust_tuple_elements_0__int__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
            LvalueRef::bind(values_2),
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
pub unsafe fn get_12(t: LvalueRef<Const<std_tuple_int__int__int_>>) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_int__int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_9(LvalueRef::bind(&(*t).__elements))).as_ptr() as *const i32),
    );
}
pub unsafe fn get_13(t: LvalueRef<Const<std_tuple_int__int__int_>>) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_int__int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_10(LvalueRef::bind(&(*t).__elements.__base))).as_ptr() as *const i32),
    );
}
pub unsafe fn get_14(t: LvalueRef<Const<std_tuple_int__int__int_>>) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_int__int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_11(LvalueRef::bind(&(*t).__elements.__base.__base))).as_ptr()
            as *const i32),
    );
}
pub unsafe fn get_15(t: RvalueRef<std_tuple_int__int__int_>) -> RvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int__int_);
    return RvalueRef::bind(
        ((__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_16(t: RvalueRef<std_tuple_int__int__int_>) -> RvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int__int_);
    return RvalueRef::bind(
        ((__cpp2rust_element_7(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_17(t: RvalueRef<std_tuple_int__int__int_>) -> RvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int__int_);
    return RvalueRef::bind(
        ((__cpp2rust_element_8(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn __cpp2rust_element_order_18(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(*a), &(*b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_19(
    a: LvalueRef<Const<std_tuple_int__int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int__int_>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple_int__int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int__int_);
    {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const i32 = ((get_12(LvalueRef::bind(a))).as_ptr() as *const i32);
            let _b: *const i32 = ((get_12(LvalueRef::bind(b))).as_ptr() as *const i32);
            __cpp2rust_element_order_18(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        return __cpp2rust_tuple_order_20(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_20(
    a: LvalueRef<Const<std_tuple_int__int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int__int_>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple_int__int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int__int_);
    {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const i32 = ((get_13(LvalueRef::bind(a))).as_ptr() as *const i32);
            let _b: *const i32 = ((get_13(LvalueRef::bind(b))).as_ptr() as *const i32);
            __cpp2rust_element_order_18(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        return __cpp2rust_tuple_order_21(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_21(
    a: LvalueRef<Const<std_tuple_int__int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int__int_>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple_int__int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int__int_);
    {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const i32 = ((get_14(LvalueRef::bind(a))).as_ptr() as *const i32);
            let _b: *const i32 = ((get_14(LvalueRef::bind(b))).as_ptr() as *const i32);
            __cpp2rust_element_order_18(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        return __cpp2rust_tuple_order_22(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_22(
    a: LvalueRef<Const<std_tuple_int__int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int__int_>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple_int__int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int__int_);
    {
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_cmp_4(
    a: LvalueRef<Const<std_tuple_int__int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int__int_>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple_int__int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int__int_);
    return __cpp2rust_tuple_order_19(LvalueRef::bind(a), LvalueRef::bind(b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_23(
    allocator: LvalueRef<Const<CxxAllocator<(Pt, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Pt>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Pt, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut Pt);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_Pt__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_Pt__int__::constructor_2_1(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_24(
    allocator: LvalueRef<Const<CxxAllocator<Pt>>>,
    args: LvalueRef<Const<Pt>>,
) -> *mut std___cpp2rust_hash_node_Pt_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Pt>);
    let args = (args.as_ptr() as *const Pt);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_Pt_ =
                Box::leak(Box::new(<std___cpp2rust_hash_node_Pt_>::zero_init()));
            std___cpp2rust_hash_node_Pt_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_25(
    allocator: LvalueRef<Const<CxxAllocator<Pt>>>,
    args: RvalueRef<Pt>,
) -> *mut std___cpp2rust_hash_node_Pt_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Pt>);
    let args = (args.as_ptr() as *mut Pt);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_Pt_ =
                Box::leak(Box::new(<std___cpp2rust_hash_node_Pt_>::zero_init()));
            std___cpp2rust_hash_node_Pt_::constructor_1_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_26(
    allocator: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
    args: RvalueRef<std_tuple_int__int__int_>,
) -> *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_tuple_int__int__int_>);
    let args = (args.as_ptr() as *mut std_tuple_int__int__int_);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_tuple_int__int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_tuple_int__int__int__::constructor_1_1(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_27 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)> >>, args: LvalueRef<Const<(Vec<libc::c_char>, f64) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    let args = (args.as_ptr() as *const (Vec<libc::c_char>, f64));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_28 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)> >>, args: RvalueRef<(Vec<libc::c_char>, f64) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    let args = (args.as_ptr() as *mut (Vec<libc::c_char>, f64));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__::constructor_1_2(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_29(
    allocator: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
    args: LvalueRef<Const<std_tuple_int__int__int_>>,
) -> *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_tuple_int__int__int_>);
    let args = (args.as_ptr() as *const std_tuple_int__int__int_);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_tuple_int__int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_tuple_int__int__int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_30(
    allocator: LvalueRef<Const<CxxAllocator<(Pt, i32)>>>,
    args: LvalueRef<(Pt, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Pt, i32)>);
    let args = (args.as_ptr() as *mut (Pt, i32));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_Pt__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_Pt__int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_31(
    allocator: LvalueRef<Const<CxxAllocator<(Pt, i32)>>>,
    args: RvalueRef<(Pt, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Pt, i32)>);
    let args = (args.as_ptr() as *mut (Pt, i32));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_Pt__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_Pt__int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_32(
    allocator: LvalueRef<Const<CxxAllocator<Pt>>>,
    args: LvalueRef<Pt>,
) -> *mut std___cpp2rust_hash_node_Pt_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Pt>);
    let args = (args.as_ptr() as *mut Pt);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_Pt_ =
                Box::leak(Box::new(<std___cpp2rust_hash_node_Pt_>::zero_init()));
            std___cpp2rust_hash_node_Pt_::constructor_1_3(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_33(
    allocator: LvalueRef<Const<CxxAllocator<(Pt, i32)>>>,
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Pt, i32)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_34(
    allocator: LvalueRef<Const<CxxAllocator<Pt>>>,
    mut object: *mut std___cpp2rust_hash_node_Pt_,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Pt>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_35(
    allocator: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
    mut object: *mut std___cpp2rust_tree_node_std_tuple_int__int__int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_tuple_int__int__int_>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_36(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_37(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, f64)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_38(
    __return: *mut CxxAllocator<std_tuple_int__int__int_>,
    allocator: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_tuple_int__int__int_>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_39(
    __return: *mut CxxAllocator<(Pt, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(Pt, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Pt, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_40(
    __return: *mut CxxAllocator<Pt>,
    allocator: LvalueRef<Const<CxxAllocator<Pt>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Pt>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_41(
    a: LvalueRef<Const<CxxAllocator<Pt>>>,
    b: LvalueRef<Const<CxxAllocator<Pt>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Pt>);
    let b = (b.as_ptr() as *const CxxAllocator<Pt>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_42(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_43(
    a: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
    b: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<std_tuple_int__int__int_>);
    let b = (b.as_ptr() as *const CxxAllocator<std_tuple_int__int__int_>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_44(
    a: LvalueRef<Const<CxxAllocator<(Pt, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Pt, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Pt, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Pt, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_45(
    a: LvalueRef<Const<CxxAllocator<Pt>>>,
    b: LvalueRef<Const<CxxAllocator<Pt>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Pt>);
    let b = (b.as_ptr() as *const CxxAllocator<Pt>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_46(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_47(
    a: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
    b: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<std_tuple_int__int__int_>);
    let b = (b.as_ptr() as *const CxxAllocator<std_tuple_int__int__int_>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_48(
    a: LvalueRef<Const<CxxAllocator<(Pt, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Pt, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Pt, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Pt, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_49(
    allocator: LvalueRef<CxxAllocator<Pt>>,
    other: LvalueRef<CxxAllocator<Pt>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Pt>);
    let other = (other.as_ptr() as *mut CxxAllocator<Pt>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_50(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, f64)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, f64)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, f64)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, f64)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_51(
    allocator: LvalueRef<CxxAllocator<std_tuple_int__int__int_>>,
    other: LvalueRef<CxxAllocator<std_tuple_int__int__int_>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<std_tuple_int__int__int_>);
    let other = (other.as_ptr() as *mut CxxAllocator<std_tuple_int__int__int_>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_52(
    allocator: LvalueRef<CxxAllocator<(Pt, i32)>>,
    other: LvalueRef<CxxAllocator<(Pt, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Pt, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(Pt, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_53(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, f64)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, f64)>);
    let other = (other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_54(
    allocator: LvalueRef<CxxAllocator<std_tuple_int__int__int_>>,
    other: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<std_tuple_int__int__int_>);
    let other = (other.as_ptr() as *const CxxAllocator<std_tuple_int__int__int_>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_55(
    allocator: LvalueRef<CxxAllocator<(Pt, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Pt, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Pt, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(Pt, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_56(
    allocator: LvalueRef<CxxAllocator<Pt>>,
    other: LvalueRef<Const<CxxAllocator<Pt>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Pt>);
    let other = (other.as_ptr() as *const CxxAllocator<Pt>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_int_ {
    __empty: u8,
}
impl std_hash_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = (this.as_ptr() as *const std_hash_int_);
        return (value as usize);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_Pt_ {
    __empty: u8,
}
impl std_hash_Pt_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, p: LvalueRef<Const<Pt>>) -> usize {
        let this = (this.as_ptr() as *const std_hash_Pt_);
        let p = (p.as_ptr() as *const Pt);
        return {
            temporary!(__tmp_0: std_hash_int_ = ZeroInitialization::zero_init());
            temporary!(__tmp_1: std_hash_int_ = ZeroInitialization::zero_init());
            ((std_hash_int_::operator_call(
                LvalueRef::bind(&(*(temporary!(__tmp_0 = <std_hash_int_>::default())))),
                (*p).x,
            ))
            .wrapping_mul(31_usize))
            .wrapping_add(std_hash_int_::operator_call(
                LvalueRef::bind(&(*(temporary!(__tmp_1 = <std_hash_int_>::default())))),
                (*p).y,
            ))
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_logic_error), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_logic_error {
    unsafe fn upcast(__p: *mut std_logic_error) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_logic_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_logic_error {
        (derived_ptr!(__p, std_logic_error, __base) as *mut std_logic_error)
    }
}
impl Polymorphic for std_logic_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_logic_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = (this.as_ptr() as *mut std_logic_error);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                (what),
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_logic_error);
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_logic_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_logic_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace((&mut (*_a0).__what), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_out_of_range {
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>(c"St12out_of_range"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_out_of_range {
    unsafe fn upcast(__p: *mut std_out_of_range) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_out_of_range {
        (derived_ptr!(__p, std_out_of_range, __base) as *mut std_out_of_range)
    }
}
impl Upcast<std_exception> for std_out_of_range {
    unsafe fn upcast(__p: *mut std_out_of_range) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_out_of_range> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_out_of_range {
        (derived_ptr!(__p, std_out_of_range, __base.__base) as *mut std_out_of_range)
    }
}
impl Polymorphic for std_out_of_range {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_out_of_range) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_out_of_range {
    unsafe fn delete_virtual(__p: *mut std_out_of_range) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    unsafe fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = (this.as_ptr() as *mut std_out_of_range);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = (_a0.as_ptr() as *const std_out_of_range);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = (_a0.as_ptr() as *mut std_out_of_range);
        std_logic_error::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_Pt_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_set_Pt_ {
    pub unsafe fn key(value: LvalueRef<Const<Pt>>) -> LvalueRef<Const<Pt>> {
        let value = (value.as_ptr() as *const Pt);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_tuple_int__int__int__ {
    __empty: u8,
}
impl std___cpp2rust_key_of_set_std_tuple_int__int__int__ {
    pub unsafe fn key(
        value: LvalueRef<Const<std_tuple_int__int__int_>>,
    ) -> LvalueRef<Const<std_tuple_int__int__int_>> {
        let value = (value.as_ptr() as *const std_tuple_int__int__int_);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, f64) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value = (value.as_ptr() as *const (Vec<libc::c_char>, f64) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_Pt__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_Pt__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(Pt, i32)>>) -> LvalueRef<Const<Pt>> {
        let value = (value.as_ptr() as *const (Pt, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, f64)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, f64)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, f64)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__  = ( * this ) . __node_ ; __cpp2rust_delete_36 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ {
    pub __node_: *mut std___cpp2rust_hash_node_Pt_,
    pub __allocator_: *mut CxxAllocator<Pt>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__,
        >,
    ) {
        let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ );
        (&raw mut (*this).__node_).write((*other).__node_);
        (&raw mut (*this).__allocator_).write((*other).__allocator_);
        (*other).__node_ = std::ptr::null_mut();
        (*other).__allocator_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__,
        >,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ );
        let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ );
        let mut node: *mut std___cpp2rust_hash_node_Pt_ = (*this).__node_;
        (*this).__node_ = (*other).__node_;
        (*other).__node_ = node;
        let mut allocator: *mut CxxAllocator<Pt> = (*this).__allocator_;
        (*this).__allocator_ = (*other).__allocator_;
        (*other).__allocator_ = allocator;
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ );
        let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ );
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__::constructor_3(RvalueRef::bind(other )));
        std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__::swap(
            LvalueRef::bind(this),
            LvalueRef::bind(&mut taken),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ );
        if !(((*this).__node_).is_null()) {
            ({
                let _allocator: *const CxxAllocator<Pt> = &(*(*this).__allocator_);
                let _object: *mut std___cpp2rust_hash_node_Pt_ = (*this).__node_;
                __cpp2rust_delete_34(LvalueRef::bind(_allocator), _object)
            });
        }
        {
            let __p = (*this).__allocator_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ {
                __node_: std::ptr::null_mut(),
                __allocator_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__,
    pub __allocator_: *mut CxxAllocator<(Pt, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Pt, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Pt, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__  = ( * this ) . __node_ ; __cpp2rust_delete_33 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_tuple_int__int__int__,
    pub __allocator_: *mut CxxAllocator<std_tuple_int__int__int_>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ ); let mut node : *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<std_tuple_int__int__int_> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<std_tuple_int__int__int_>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_tuple_int__int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_35 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_Pt__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt___
{
    pub position: std___cpp2rust_hash_iterator_Pt__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_Pt__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_Pt__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_Pt__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_Pt__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_Pt__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt___ { position : <std___cpp2rust_hash_iterator_Pt__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int____ { pub position : std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int____ { position : <std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ { pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, f64) >>, ) { let args = (args.as_ptr() as *const (Vec<libc::c_char>, f64) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ { pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, f64) >, ) { let args = (args.as_ptr() as *mut (Vec<libc::c_char>, f64) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, f64),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ ) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_tuple_int__int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<std_tuple_int__int__int_>) {
        let args = (args.as_ptr() as *mut std_tuple_int__int__int_);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_tree_node_std_tuple_int__int__int__ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<std_tuple_int__int__int_>>,
    ) {
        let args = (args.as_ptr() as *const std_tuple_int__int__int_);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args));
    }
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
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_tree_node_std_tuple_int__int__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: std_tuple_int__int__int_,
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_tuple_int__int__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_tuple_int__int__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_tuple_int__int__int__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_tuple_int__int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_tuple_int__int__int__)
    }
}
pub unsafe fn __cpp2rust_tree_next_57(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).right)) {
        link = parent;
        parent = (*parent).parent;
    }
    return if (((*link).right) != (parent)) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_58(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).left)) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_59(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if ((parent) == (header)) {
        (*header).parent = to;
    } else if ((from) == ((*parent).left)) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_60(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_59(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_61(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_59(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_62(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if ((parent) == (header)) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if ((parent) == ((*header).left)) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if ((parent) == ((*header).right)) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = ((parent) == ((*grandparent).left));
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if ((link) == ((*parent).right)) {
                __cpp2rust_tree_rotate_left_60(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_61(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_61(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_60(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, f64) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_57 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_57 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, f64) ; type Pointer = *mut (Vec<libc::c_char>, f64) ; type Reference = LvalueRef<(Vec<libc::c_char>, f64) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *const (Vec<libc::c_char>, f64) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ ); return ( ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ ) ) . value as *mut (Vec<libc::c_char>, f64) ) ) .cast_const() ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, f64) ; type Pointer = *const (Vec<libc::c_char>, f64) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, f64) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_tuple_int__int__int_>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_tuple_int__int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_tuple_int__int__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_);
        (*this).__link_ = __cpp2rust_tree_next_57((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_);
        let mut old: std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_57((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
    type DifferenceType = isize;
    type ValueType = std_tuple_int__int__int_;
    type Pointer = *const std_tuple_int__int__int_;
    type Reference = LvalueRef<Const<std_tuple_int__int__int_>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_63(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_64(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_65(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ );
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    allocator_: CxxAllocator<(Vec<libc::c_char>, f64)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, f64)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, f64)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (Vec<libc::c_char>, f64)  = (( * values ) ).begin() ; let _last: *const (Vec<libc::c_char>, f64)  = (( * values ) ).end() ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::insert_42_const_struct_std_pair_const_class_std_basic_string_char___double__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_37 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_55 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__find_81_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); __cpp2rust_delete_36 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, f64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, f64)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_42 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_  = & position ; temporary!(__tmp_2 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_65 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_2 ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___double_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, f64) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_58 ( parent , ) ;
} return if std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_62 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); { return { temporary!(__tmp_4: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_4, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_4 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___double__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_struct_std_pair_const_class_std_basic_string_char___double__ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, f64) , mut last : *const (Vec<libc::c_char>, f64) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_5 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___double__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___double__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, f64) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, f64) ); return __cpp2rust_new_node_27 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___double_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, f64) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, f64) ); return __cpp2rust_new_node_28 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, f64)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, f64)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_53 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, f64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, f64)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_46 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, f64)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, f64)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_50 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_tuple_int__int__int__,
    allocator_: CxxAllocator<std_tuple_int__int__int_>,
}
impl std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_tuple_int__int__int__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_38 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_38 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_, bool) , value: RvalueRef<std_tuple_int__int__int_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); let value = (value.as_ptr() as *mut std_tuple_int__int__int_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_tuple_int__int__int__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_tuple_int__int__int_ ) ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_tuple_int__int__int__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_tuple_int__int__int_ ) ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((( { let _node: *mut std___cpp2rust_tree_node_std_tuple_int__int__int__  = std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__new_75_class_std_tuple_int__int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__attach ( LvalueRef::bind(this ) , parent , _node , ) } ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_tuple_int__int__int_ >>, ) -> std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); let key = (key.as_ptr() as *const std_tuple_int__int__int_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__lower_bound_79_class_std_tuple_int__int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); __cpp2rust_delete_35 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); if ( { let _a: *const CxxAllocator<std_tuple_int__int__int_>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_tuple_int__int__int_>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_43 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ = std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_6: std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_  = & position ; temporary!(__tmp_6 = std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_64 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_6 ) , ) } ) ) } { 'for_body: { ( { let _hint: std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_  = std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_tuple_int__int__int__  = std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__new_75_class_std_tuple_int__int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const std_tuple_int__int__int_ ) )  as *mut std_tuple_int__int__int_) ) ) , ) ; std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) ;
} std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_tuple_int__int__int_ >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_tuple_int__int__int__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_tuple_int__int__int__, __base) as *const std___cpp2rust_tree_node_std_tuple_int__int__int__ ) ) . value ) , ) ).as_ptr() as *const std_tuple_int__int__int_ ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_tuple_int__int__int_ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); let key = (key.as_ptr() as *const std_tuple_int__int__int_ ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_tuple_int__int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_tuple_int__int__int_ ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_58 ( parent , ) ;
} return if std_less_std_tuple_int__int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_tuple_int__int__int_ ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ , ) -> std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_tuple_int__int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_tuple_int__int__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_tuple_int__int__int_ ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_tuple_int__int__int_ ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_62 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_, bool) , mut node : *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_tuple_int__int__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_tuple_int__int__int_ ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ = std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_tuple_int__int__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_tuple_int__int__int_ ) ) , ) ;
;
;
std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ , ) -> std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); { return { temporary!(__tmp_7: (std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_7, std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_7 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_tuple_int__int__int__, __base) as *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__new_75_const_class_std_tuple_int__int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_tuple_int__int__int__, __base) as *const std___cpp2rust_tree_node_std_tuple_int__int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_class_std_tuple_int__int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_tuple_int__int__int_ >, ) -> *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); let args = (args.as_ptr() as *mut std_tuple_int__int__int_ ); return __cpp2rust_new_node_26 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_const_class_std_tuple_int__int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_tuple_int__int__int_ >>, ) -> *mut std___cpp2rust_tree_node_std_tuple_int__int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); let args = (args.as_ptr() as *const std_tuple_int__int__int_ ); return __cpp2rust_new_node_29 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_tuple_int__int__int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_tuple_int__int__int_ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); let key = (key.as_ptr() as *const std_tuple_int__int__int_ ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_tuple_int__int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_tuple_int__int__int_ ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<std_tuple_int__int__int_>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<std_tuple_int__int__int_>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_54 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<std_tuple_int__int__int_>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_tuple_int__int__int_>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_47 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<std_tuple_int__int__int_>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<std_tuple_int__int__int_>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_51 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___double__value_compare {
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___double__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_> for std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ ) -> *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ) } }
impl Downcast<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___> for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ ) -> *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___  { (derived_ptr!(__p, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___, __base) as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ ) } }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn at_6 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<Const<f64 >> { let this = (this.as_ptr() as *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::find_55 ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_  = & position ; temporary!(__tmp_8 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::end_22 ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ); operator_eq_63 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_8 ) , ) } ) } { throwing___throw_out_of_range_66 ( c"map::at" .as_ptr() , ) ;
} return LvalueRef ::bind ( & (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ :: operator_arrow ( LvalueRef::bind(&raw const position ) , ) ) ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, f64)> >, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, f64)> ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Add_ {
    __empty: u8,
}
impl std_default_delete_Add_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Add) {
        let this = (this.as_ptr() as *const std_default_delete_Add_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Add>()) > (0_usize)),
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
pub struct std_default_delete_Mul_ {
    __empty: u8,
}
impl std_default_delete_Mul_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Mul) {
        let this = (this.as_ptr() as *const std_default_delete_Mul_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Mul>()) > (0_usize)),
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
impl std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Mul,
        _a1: LvalueRef<std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_ {
    pub pointer_: *mut Mul,
}
impl std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Mul) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Mul) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_);
        let mut deleter: std_default_delete_Mul_ = <std_default_delete_Mul_>::default();
        std_default_delete_Mul_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Mul) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_);
        let mut old: *mut Mul = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_Mul_ptr_struct_std_default_delete_struct_Mul__1(
        this: LvalueRef<Self>,
        mut p: *mut Mul,
        _a1: LvalueRef<std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_>,
    ) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_);
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_);
        std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Add,
        _a1: LvalueRef<std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_ {
    pub pointer_: *mut Add,
}
impl std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Add) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Add) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_);
        let mut deleter: std_default_delete_Add_ = <std_default_delete_Add_>::default();
        std_default_delete_Add_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Add) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_);
        let mut old: *mut Add = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_Add_ptr_struct_std_default_delete_struct_Add__1(
        this: LvalueRef<Self>,
        mut p: *mut Add,
        _a1: LvalueRef<std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_>,
    ) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_);
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_);
        std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_Add__std_default_delete_Add__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_>::default());
    }
}
impl std_unique_ptr_Add__std_default_delete_Add__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut Add) {
        std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_Add__std_default_delete_Add__ {
    data_: std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_,
}
impl std_unique_ptr_Add__std_default_delete_Add__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_Add__std_default_delete_Add__);
        std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Add__std_default_delete_Add__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Add> {
        let this = (this.as_ptr() as *const std_unique_ptr_Add__std_default_delete_Add__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Add {
        let this = (this.as_ptr() as *const std_unique_ptr_Add__std_default_delete_Add__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Add {
        let this = (this.as_ptr() as *mut std_unique_ptr_Add__std_default_delete_Add__);
        let mut p: *mut Add = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Add__std_default_delete_Add__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_Add__std_default_delete_Add__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Add = (*this).data_.pointer_;
                std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_Add__std_default_delete_Add__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__>,
    ) -> LvalueRef<std_unique_ptr_Add__std_default_delete_Add__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_Add__std_default_delete_Add__);
        let other = (other.as_ptr() as *mut std_unique_ptr_Add__std_default_delete_Add__);
        ({
            let _p: *mut Add = std_unique_ptr_Add__std_default_delete_Add__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_::__assign_8_struct_Add_ptr_struct_std_default_delete_struct_Add__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_Mul__std_default_delete_Mul__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_>::default());
    }
}
impl std_unique_ptr_Mul__std_default_delete_Mul__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut Mul) {
        std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_Mul__std_default_delete_Mul__ {
    data_: std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_,
}
impl std_unique_ptr_Mul__std_default_delete_Mul__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_Mul__std_default_delete_Mul__);
        std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Mul__std_default_delete_Mul__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Mul> {
        let this = (this.as_ptr() as *const std_unique_ptr_Mul__std_default_delete_Mul__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Mul {
        let this = (this.as_ptr() as *const std_unique_ptr_Mul__std_default_delete_Mul__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Mul {
        let this = (this.as_ptr() as *mut std_unique_ptr_Mul__std_default_delete_Mul__);
        let mut p: *mut Mul = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Mul__std_default_delete_Mul__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_Mul__std_default_delete_Mul__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Mul = (*this).data_.pointer_;
                std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_Mul__std_default_delete_Mul__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__>,
    ) -> LvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_Mul__std_default_delete_Mul__);
        let other = (other.as_ptr() as *mut std_unique_ptr_Mul__std_default_delete_Mul__);
        ({
            let _p: *mut Mul = std_unique_ptr_Mul__std_default_delete_Mul__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_::__assign_8_struct_Mul_ptr_struct_std_default_delete_struct_Mul__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn make_unique_67(
    __return: *mut std_unique_ptr_Add__std_default_delete_Add__,
    args: RvalueRef<Add>,
) {
    let args = (args.as_ptr() as *mut Add);
    std_unique_ptr_Add__std_default_delete_Add__::constructor_3_2(__return, {
        let __p: *mut Add = Box::leak(Box::new(<Add>::zero_init()));
        Add::constructor_3(__p, RvalueRef::bind(args));
        __p
    });
    return;
}
pub unsafe fn make_unique_68(
    __return: *mut std_unique_ptr_Mul__std_default_delete_Mul__,
    args: RvalueRef<Mul>,
) {
    let args = (args.as_ptr() as *mut Mul);
    std_unique_ptr_Mul__std_default_delete_Mul__::constructor_3_2(__return, {
        let __p: *mut Mul = Box::leak(Box::new(<Mul>::zero_init()));
        Mul::constructor_3(__p, RvalueRef::bind(args));
        __p
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___
{
    c: CxxVector<(i32, i32)>,
    comp: std_greater_std_pair_int__int__,
}
impl std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { Constructor::construct((&raw mut (*this).c), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
 } }); (&raw mut (*this).comp).write(<std_greater_std_pair_int__int__ >::default() ); } pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___ ); return (( * this ) . c ).empty() ;
} pub unsafe fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<(i32, i32) >> { let this = (this.as_ptr() as *const std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___ ); return LvalueRef ::bind ( & *(( * this ) . c ).front() ) ;
} pub unsafe fn push_18 ( this: LvalueRef<Self> , value: RvalueRef<(i32, i32) >, ) { let this = (this.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___ ); let value = (value.as_ptr() as *mut (i32, i32) ); CxxVector::push_back((& mut ( * this ) . c ).bind_lvalue(), (value ).bind_rvalue()) ;
{ temporary!(__tmp_9: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_10: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());( { temporary!(__tmp_9 = (( * this ) . c ).begin() ); temporary!(__tmp_10 = (( * this ) . c ).end() ); let _comp: std_greater_std_pair_int__int__  = ( * this ) . comp ; push_heap_69 ( ParameterObject::bind(& mut __tmp_9) , ParameterObject::bind(& mut __tmp_10) , _comp , ) } ) } ;
} pub unsafe fn pop ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___ ); { temporary!(__tmp_11: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_12: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());( { temporary!(__tmp_11 = (( * this ) . c ).begin() ); temporary!(__tmp_12 = (( * this ) . c ).end() ); let _comp: std_greater_std_pair_int__int__  = ( * this ) . comp ; pop_heap_70 ( ParameterObject::bind(& mut __tmp_11) , ParameterObject::bind(& mut __tmp_12) , _comp , ) } ) } ;
CxxVector::pop_back((& mut ( * this ) . c ).bind_lvalue()) ;
} pub unsafe fn constructor_16(this: *mut Self, _a0: RvalueRef<std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___ ); Constructor::construct((&raw mut (*this).c), ((& mut ( * _a0 ) . c ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
 } }); (&raw mut (*this).comp).write(( * _a0 ) . comp ); } pub unsafe fn emplace_19_int_ref_int_ref ( this: LvalueRef<Self> , args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___ ); let args_0 = (args_0.as_ptr() as *mut i32 ); let args_1 = (args_1.as_ptr() as *mut i32 ); &mut *CxxVector::emplace_back((& mut ( * this ) . c ).bind_lvalue(), (<LvalueRef<i32 >>::bind(args_0 ),<LvalueRef<i32 >>::bind(args_1 ),)) ;
{ temporary!(__tmp_13: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_14: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());( { temporary!(__tmp_13 = (( * this ) . c ).begin() ); temporary!(__tmp_14 = (( * this ) . c ).end() ); let _comp: std_greater_std_pair_int__int__  = ( * this ) . comp ; push_heap_69 ( ParameterObject::bind(& mut __tmp_13) , ParameterObject::bind(& mut __tmp_14) , _comp , ) } ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ { pub __base : std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ , }
impl Upcast<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_> for std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ { unsafe fn upcast(__p: *mut std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ ) -> *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ) } }
impl Downcast<std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___> for std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ ) -> *mut std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___  { (derived_ptr!(__p, std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___, __base) as *mut std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ ) } }
impl std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ ); std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ ); std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_link {
    pub next: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_Pt_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<Pt>>) {
        let args = (args.as_ptr() as *const Pt);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_hash_node_Pt_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<Pt>) {
        let args = (args.as_ptr() as *mut Pt);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_hash_node_Pt_ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<Pt>) {
        let args = (args.as_ptr() as *mut Pt);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_Pt_ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: Pt,
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_Pt_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_hash_node_Pt_) -> *mut std___cpp2rust_hash_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link)
    }
}
impl Downcast<std___cpp2rust_hash_node_Pt_> for std___cpp2rust_hash_link {
    unsafe fn downcast(__p: *mut std___cpp2rust_hash_link) -> *mut std___cpp2rust_hash_node_Pt_ {
        (derived_ptr!(__p, std___cpp2rust_hash_node_Pt_, __base)
            as *mut std___cpp2rust_hash_node_Pt_)
    }
}
impl std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(Pt, i32)>) {
        let args = (args.as_ptr() as *mut (Pt, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Pt, i32)>) {
        let args = (args.as_ptr() as *mut (Pt, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Pt>,
    ) {
        let key = (key.as_ptr() as *mut Pt);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (Pt, i32),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__,
    ) -> *mut std___cpp2rust_hash_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link)
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_Pt__int__> for std___cpp2rust_hash_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_hash_link,
    ) -> *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_hash_node_std_pair_const_Pt__int__,
            __base
        ) as *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__)
    }
}
pub unsafe fn __cpp2rust_next_bucket_count_71(mut n: usize) -> usize {
    if ((n) < (14_usize)) {
        return ((*libcc2rs::LazyStatic::get(&raw mut small_72))[(n)] as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (((*libcc2rs::LazyStatic::get(&raw mut primes_73))[((first).wrapping_add(half))]
            as usize)
            < (n))
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if ((first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize))))
    {
        ((*libcc2rs::LazyStatic::get(&raw mut primes_73))[(first)] as usize)
    } else {
        ((n) | (1_usize))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_Pt__true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_Pt__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pt>> {
        let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_Pt__true_);
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_hash_node_Pt_, __base)
                as *mut std___cpp2rust_hash_node_Pt_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_Pt__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_Pt__true_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_Pt__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_Pt__true_);
        let mut old: std___cpp2rust_hash_iterator_Pt__true_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_Pt__true_ {
    type DifferenceType = isize;
    type ValueType = Pt;
    type Pointer = *const Pt;
    type Reference = LvalueRef<Const<Pt>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_Pt__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_Pt__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Pt, i32)> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_Pt__int__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_);
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Pt, i32);
    type Pointer = *mut (Pt, i32);
    type Reference = LvalueRef<(Pt, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_Pt__int___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_Pt__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Pt, i32);
    type Pointer = *const (Pt, i32);
    type Reference = LvalueRef<Const<(Pt, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_eq_74(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_Pt__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_Pt__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_Pt__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_Pt__true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_75(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_Pt_,
    equal_: std_equal_to_Pt_,
    allocator_: CxxAllocator<Pt>,
}
impl std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_Pt_ >>, equal: LvalueRef<Const<std_equal_to_Pt_ >>, allocator: LvalueRef<Const<CxxAllocator<Pt> >>, ) { let hash = (hash.as_ptr() as *const std_hash_Pt_ ); let equal = (equal.as_ptr() as *const std_equal_to_Pt_ ); let allocator = (allocator.as_ptr() as *const CxxAllocator<Pt> ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<Pt> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_Pt_ >>, equal: LvalueRef<Const<std_equal_to_Pt_ >>, allocator: LvalueRef<Const<CxxAllocator<Pt> >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<Pt> ); let hash = (hash.as_ptr() as *const std_hash_Pt_ ); let equal = (equal.as_ptr() as *const std_equal_to_Pt_ ); let allocator = (allocator.as_ptr() as *const CxxAllocator<Pt> ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _first: *const Pt  = (( * values ) ).begin() ; let _last: *const Pt  = (( * values ) ).end() ; std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__insert_all_78_const_struct_Pt_ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) } ) ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_40 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_Pt__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_Pt__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_Pt__true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_Pt__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_Pt__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_Pt__true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn insert_35 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_Pt__true_, bool) , value: LvalueRef<Const<Pt >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let value = (value.as_ptr() as *const Pt ); { let mut code : usize = std_hash_Pt_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_Pt_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Pt ) ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_Pt_ = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__find_88_struct_Pt ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_Pt_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Pt ) ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_Pt__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_Pt__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((( { let _node: *mut std___cpp2rust_hash_node_Pt_  = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__new_75_const_struct_Pt_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__attach ( LvalueRef::bind(this ) , _node , code , ) } ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pt >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let key = (key.as_ptr() as *const Pt ); return std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__count_87_struct_Pt ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_Pt_ , ) { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); __cpp2rust_delete_34 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); if ( { let _a: *const CxxAllocator<Pt>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Pt>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_41 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_Pt__true_ = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_15: std___cpp2rust_hash_iterator_Pt__true_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_hash_iterator_Pt__true_  = & position ; temporary!(__tmp_15 = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_74 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_15 ) , ) } ) ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_Pt__true_, bool)  = ZeroInitialization::zero_init(); ( { let _node: *mut std___cpp2rust_hash_node_Pt_  = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__new_75_struct_Pt ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_hash_iterator_Pt__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const Pt ) )  as *mut Pt) ) ) , ) ; std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __v , _node , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_Pt__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Pt >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_Pt_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_Pt_, __base) as *const std___cpp2rust_hash_node_Pt_ ) ) . value ) , ) ).as_ptr() as *const Pt ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_Pt_, __base) as *const std___cpp2rust_hash_node_Pt_ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let mut count : usize = __cpp2rust_next_bucket_count_71 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_Pt_ , mut code : usize , ) -> std___cpp2rust_hash_iterator_Pt__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_Pt__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_Pt__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_Pt__true_, bool) , mut node : *mut std___cpp2rust_hash_node_Pt_ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let mut code : usize = std_hash_Pt_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_Pt_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Pt ) ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_Pt_ = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__find_88_struct_Pt ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_Pt_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Pt ) ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_Pt__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_Pt__true_::constructor_2(&raw mut __v, (base_ptr!(found , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__attach ( LvalueRef::bind(this ) , node , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_hash_node_Pt_, __base) as *mut std___cpp2rust_hash_node_Pt_ ) , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_Pt_ = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__new_75_struct_Pt_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_Pt_, __base) as *mut std___cpp2rust_hash_node_Pt_ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_Pt_, __base) as *mut std___cpp2rust_hash_node_Pt_ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_75_const_struct_Pt_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Pt >>, ) -> *mut std___cpp2rust_hash_node_Pt_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let args = (args.as_ptr() as *const Pt ); return __cpp2rust_new_node_24 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_Pt ( this: LvalueRef<Const<Self>> , args: RvalueRef<Pt >, ) -> *mut std___cpp2rust_hash_node_Pt_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let args = (args.as_ptr() as *mut Pt ); return __cpp2rust_new_node_25 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_Pt_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Pt >, ) -> *mut std___cpp2rust_hash_node_Pt_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let args = (args.as_ptr() as *mut Pt ); return __cpp2rust_new_node_32 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_78_const_struct_Pt_ptr ( this: LvalueRef<Self> , mut first : *const Pt , mut last : *const Pt , mut buckets : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); { } ( { let _count: usize  = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
'loop_: while ( ( first ) != ( last ) ) { { let mut __v: (std___cpp2rust_hash_iterator_Pt__true_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::insert_35 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __count_87_struct_Pt ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pt >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let key = (key.as_ptr() as *const Pt ); let mut link : *mut std___cpp2rust_hash_link = (base_ptr!(( { let _key: *const Pt  = key ; let _code: usize  = std_hash_Pt_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( key ) , ) ; std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__find_88_struct_Pt ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_Pt_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Pt ) ) , ) ) { count .prefix_inc() ;
link = ( * link ) . next ;
} return count ;
} unsafe fn __find_88_struct_Pt ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pt >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_Pt_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let key = (key.as_ptr() as *const Pt ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_Pt_ = (derived_ptr!(link , std___cpp2rust_hash_node_Pt_, __base) as *mut std___cpp2rust_hash_node_Pt_ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_Pt_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Pt ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
( { let _allocator: *mut CxxAllocator<Pt>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<Pt>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_56 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<Pt>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Pt>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_45 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<Pt>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<Pt>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_49 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_Pt_,
    equal_: std_equal_to_Pt_,
    allocator_: CxxAllocator<(Pt, i32)>,
}
impl std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_Pt_ >>, equal: LvalueRef<Const<std_equal_to_Pt_ >>, allocator: LvalueRef<Const<CxxAllocator<(Pt, i32)> >>, ) { let hash = (hash.as_ptr() as *const std_hash_Pt_ ); let equal = (equal.as_ptr() as *const std_equal_to_Pt_ ); let allocator = (allocator.as_ptr() as *const CxxAllocator<(Pt, i32)> ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_39 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); __cpp2rust_delete_33 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); if ( { let _a: *const CxxAllocator<(Pt, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Pt, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_44 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ = std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_16: std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_  = & position ; temporary!(__tmp_16 = std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_75 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_16 ) , ) } ) ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_, bool)  = ZeroInitialization::zero_init(); ( { let _node: *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__  = std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__new_75_struct_std_pair_const_struct_Pt__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Pt, i32) ) ) ) , ) ; std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __v , _node , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Pt >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_Pt__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_Pt__int__ ) ) . value ) , ) ).as_ptr() as *const Pt ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_Pt__int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let mut count : usize = __cpp2rust_next_bucket_count_71 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let mut code : usize = std_hash_Pt_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_Pt__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Pt ) ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ = std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__find_88_struct_Pt ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_Pt__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Pt ) ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_::constructor_2(&raw mut __v, (base_ptr!(found , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__attach ( LvalueRef::bind(this ) , node , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ ) , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ = std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__new_75_struct_std_pair_const_struct_Pt__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_struct_Pt ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Pt >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut Pt ); return __cpp2rust_new_node_23 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_struct_Pt__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Pt, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let args = (args.as_ptr() as *mut (Pt, i32) ); return __cpp2rust_new_node_30 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_struct_Pt__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Pt, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let args = (args.as_ptr() as *mut (Pt, i32) ); return __cpp2rust_new_node_31 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_88_struct_Pt ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pt >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let key = (key.as_ptr() as *const Pt ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_Pt_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Pt ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
( { let _allocator: *mut CxxAllocator<(Pt, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Pt, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_55 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Pt, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Pt, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_48 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Pt, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Pt, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_52 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_72: libcc2rs::LazyStatic<[u32; 14]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_73: libcc2rs::LazyStatic<[u32; 239]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ { pub __base : std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ , }
impl Upcast<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_> for std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ { unsafe fn upcast(__p: *mut std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ ) -> *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ) } }
impl Downcast<std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___> for std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ ) -> *mut std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___  { (derived_ptr!(__p, std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___, __base) as *mut std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ ) } }
impl std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_17: std_hash_Pt_ = ZeroInitialization::zero_init());temporary!(__tmp_18: std_equal_to_Pt_ = ZeroInitialization::zero_init());temporary!(__tmp_19: CxxAllocator<(Pt, i32)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_17 = <std_hash_Pt_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_18 = <std_equal_to_Pt_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_19 = CxxAllocator::zero_init() ) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<Pt >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ ); let key = (key.as_ptr() as *mut Pt ); let mut code : usize = std_hash_Pt_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_Pt__int__ = std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__find_88_struct_Pt ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_20: std___cpp2rust_mapped = ZeroInitialization::zero_init());node = ( { temporary!(__tmp_20 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__new_75_struct_std___cpp2rust_mapped_struct_Pt ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_20 ) , RvalueRef ::bind ( key ) , ) } ) } ;
std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ ); std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ ); std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__ { pub __base : std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ , }
impl Upcast<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_> for std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__ { unsafe fn upcast(__p: *mut std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__ ) -> *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ) } }
impl Downcast<std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__> for std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ ) -> *mut std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__  { (derived_ptr!(__p, std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__, __base) as *mut std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__ ) } }
impl std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        {
            temporary!(__tmp_21: std_hash_Pt_ = ZeroInitialization::zero_init());
            temporary!(__tmp_22: std_equal_to_Pt_ = ZeroInitialization::zero_init());
            temporary!(__tmp_23: CxxAllocator<Pt> = ZeroInitialization::zero_init());
            std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_21 = <std_hash_Pt_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_22 = <std_equal_to_Pt_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_23 = CxxAllocator::zero_init() ) ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__);
        std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__);
        std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_13(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<Pt>>,
        mut __a1: usize,
        __a2: LvalueRef<Const<std_hash_Pt_>>,
        __a3: LvalueRef<Const<std_equal_to_Pt_>>,
        __a4: LvalueRef<Const<CxxAllocator<Pt>>>,
    ) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<Pt>);
        let __a2 = (__a2.as_ptr() as *const std_hash_Pt_);
        let __a3 = (__a3.as_ptr() as *const std_equal_to_Pt_);
        let __a4 = (__a4.as_ptr() as *const CxxAllocator<Pt>);
        std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_variant_access {
    pub __base: std_exception,
}
impl std_bad_variant_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_variant_access>(c"St18bad_variant_access"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_bad_variant_access, __base)
                as *mut std_bad_variant_access);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_variant_access>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_variant_access, __base)
                as *mut std_bad_variant_access);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_variant_access, __base)
                as *mut std_bad_variant_access);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_variant_access::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_variant_access,
                    __base
                ) as *const std_bad_variant_access),
            ))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_variant_access>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_variant_access), __base)
                as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_variant_access {
    unsafe fn upcast(__p: *mut std_bad_variant_access) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_variant_access> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_variant_access {
        (derived_ptr!(__p, std_bad_variant_access, __base) as *mut std_bad_variant_access)
    }
}
impl Polymorphic for std_bad_variant_access {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_variant_access) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_variant_access {
    unsafe fn delete_virtual(__p: *mut std_bad_variant_access) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_variant_access {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_variant_access>) {
        let __p = (this.as_ptr() as *mut std_bad_variant_access);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_variant_access {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_variant_access);
        return c"std::get: wrong index for variant".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_variant_access>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_variant_access);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_variant_access>) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_variant_access);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
}
pub static mut variant_npos_76: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub unsafe fn constructor_1_1(this: *mut Self, ) { let _noexcept = ::libcc2rs::NoExcept::new(); (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >::default() ); (&raw mut (*this).index_).write(0_usize ); ( * ((__cpp2rust_alternative_77 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut *mut Num ) ) = (Box::leak(Box::<Num >::new(<Num >::default() )) as *mut Num ) ;
} }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub unsafe fn constructor_4_2(this: *mut Self, value: LvalueRef<Const<Num >>, ) { let _noexcept = ::libcc2rs::NoExcept::new(); let value = (value.as_ptr() as *const Num ); (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >::default() ); (&raw mut (*this).index_).write(( 0_u64 as usize ) ); ( * ((__cpp2rust_alternative_77 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut *mut Num ) ) = (Box::leak(Box::new(( * value ) )) as *mut Num ) ;
} }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub unsafe fn constructor_4_3(this: *mut Self, value: LvalueRef<Const<Var >>, ) { let value = (value.as_ptr() as *const Var ); (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >::default() ); (&raw mut (*this).index_).write(( 1_u64 as usize ) ); ( * ((__cpp2rust_alternative_78 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base ) , ) ).as_ptr() as *mut *mut Var ) ) = (Box::leak(Box::new(( * value ) .clone() )) as *mut Var ) ;
} }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub unsafe fn constructor_4_4(this: *mut Self, value: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__ >, ) { let _noexcept = ::libcc2rs::NoExcept::new(); let value = (value.as_ptr() as *mut std_unique_ptr_Add__std_default_delete_Add__ ); (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >::default() ); (&raw mut (*this).index_).write(( 2_u64 as usize ) ); ( * ((__cpp2rust_alternative_79 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Add__std_default_delete_Add__ ) ) = { let __p: *mut std_unique_ptr_Add__std_default_delete_Add__  = Box::leak(Box::new(<std_unique_ptr_Add__std_default_delete_Add__ >::zero_init())); std_unique_ptr_Add__std_default_delete_Add__::constructor_6(__p, RvalueRef::bind(value )) ;
__p } ;
} }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub unsafe fn constructor_4_5(this: *mut Self, value: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__ >, ) { let _noexcept = ::libcc2rs::NoExcept::new(); let value = (value.as_ptr() as *mut std_unique_ptr_Mul__std_default_delete_Mul__ ); (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >::default() ); (&raw mut (*this).index_).write(( 3_u64 as usize ) ); ( * ((__cpp2rust_alternative_80 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Mul__std_default_delete_Mul__ ) ) = { let __p: *mut std_unique_ptr_Mul__std_default_delete_Mul__  = Box::leak(Box::new(<std_unique_ptr_Mul__std_default_delete_Mul__ >::zero_init())); std_unique_ptr_Mul__std_default_delete_Mul__::constructor_6(__p, RvalueRef::bind(value )) ;
__p } ;
} }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub unsafe fn constructor_4_6(this: *mut Self, value: RvalueRef<Num >, ) { let _noexcept = ::libcc2rs::NoExcept::new(); let value = (value.as_ptr() as *mut Num ); (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >::default() ); (&raw mut (*this).index_).write(( 0_u64 as usize ) ); ( * ((__cpp2rust_alternative_77 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut *mut Num ) ) = (Box::leak(Box::new(( * value ) )) as *mut Num ) ;
} }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub unsafe fn constructor_4_7(this: *mut Self, value: RvalueRef<Var >, ) { let _noexcept = ::libcc2rs::NoExcept::new(); let value = (value.as_ptr() as *mut Var ); (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >::default() ); (&raw mut (*this).index_).write(( 1_u64 as usize ) ); ( * ((__cpp2rust_alternative_78 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base ) , ) ).as_ptr() as *mut *mut Var ) ) = { let __p: *mut Var  = Box::leak(Box::new(<Var >::zero_init())); Var::constructor_3(__p, RvalueRef::bind(value )) ;
__p } ;
} }
static mut __copies_81: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && ((false) && (false))) });
static mut __moves_86: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
static mut __copy_assigns_91: libcc2rs::LazyStatic<bool> = libcc2rs::LazyStatic::new(|| unsafe {
    (false) && ((true) && ((true) && ((false) && (false))))
});
static mut __move_assigns_96: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && ((true) && ((true) && (true)))) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub __all : std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , index_ : usize , }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let _noexcept = ::libcc2rs::NoExcept::new(); let other = (other.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >::default() ); (&raw mut (*this).index_).write(( * other ) . index_ ); std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__move_22_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn valueless_by_exception ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); return ( ( ( * this ) . index_ ) == ( (18446744073709551615 as usize ) ) ) ;
} pub unsafe fn index ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); return ( * this ) . index_ ;
} unsafe fn __destroy_20_0 ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { if ( ( ( * this ) . index_ ) == ( ( 0_u64 as usize ) ) ) { ( * this ) . index_ = (18446744073709551615 as usize ) ;
{ let __p = ( * ((__cpp2rust_alternative_77 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut *mut Num ) ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * ((__cpp2rust_alternative_77 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut *mut Num ) ) = std::ptr::null_mut() ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__destroy_20_1 ( LvalueRef::bind(this ) , ) ;
} } } unsafe fn __destroy_20_1 ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { if ( ( ( * this ) . index_ ) == ( ( 1_u64 as usize ) ) ) { ( * this ) . index_ = (18446744073709551615 as usize ) ;
{ let __p = ( * ((__cpp2rust_alternative_78 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base ) , ) ).as_ptr() as *mut *mut Var ) ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * ((__cpp2rust_alternative_78 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base ) , ) ).as_ptr() as *mut *mut Var ) ) = std::ptr::null_mut() ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__destroy_20_2 ( LvalueRef::bind(this ) , ) ;
} } } unsafe fn __destroy_20_2 ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { if ( ( ( * this ) . index_ ) == ( ( 2_u64 as usize ) ) ) { ( * this ) . index_ = (18446744073709551615 as usize ) ;
{ let __p = ( * ((__cpp2rust_alternative_79 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Add__std_default_delete_Add__ ) ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * ((__cpp2rust_alternative_79 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Add__std_default_delete_Add__ ) ) = std::ptr::null_mut() ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__destroy_20_3 ( LvalueRef::bind(this ) , ) ;
} } } unsafe fn __destroy_20_3 ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { if ( ( ( * this ) . index_ ) == ( ( 3_u64 as usize ) ) ) { ( * this ) . index_ = (18446744073709551615 as usize ) ;
{ let __p = ( * ((__cpp2rust_alternative_80 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Mul__std_default_delete_Mul__ ) ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * ((__cpp2rust_alternative_80 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Mul__std_default_delete_Mul__ ) ) = std::ptr::null_mut() ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__destroy_20_4 ( LvalueRef::bind(this ) , ) ;
} } } unsafe fn __destroy_20_4 ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { } } unsafe fn __move_22_0 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); let other = (other.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { if ( ( ( * other ) . index_ ) == ( ( 0_u64 as usize ) ) ) { ( * ((__cpp2rust_alternative_77 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut *mut Num ) ) = (Box::leak(Box::new(( * ( * ((__cpp2rust_alternative_77 ( LvalueRef ::bind ( & mut ( * other ) . __all ) , ) ).as_ptr() as *mut *mut Num ) ) ) )) as *mut Num ) ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__move_22_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } } unsafe fn __move_22_1 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); let other = (other.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { if ( ( ( * other ) . index_ ) == ( ( 1_u64 as usize ) ) ) { ( * ((__cpp2rust_alternative_78 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base ) , ) ).as_ptr() as *mut *mut Var ) ) = { let __p: *mut Var  = Box::leak(Box::new(<Var >::zero_init())); Var::constructor_3(__p, RvalueRef::bind(& mut ( * ( * ((__cpp2rust_alternative_78 ( LvalueRef ::bind ( & mut ( * other ) . __all . __base ) , ) ).as_ptr() as *mut *mut Var ) ) ) )) ;
__p } ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__move_22_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } } unsafe fn __move_22_2 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); let other = (other.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { if ( ( ( * other ) . index_ ) == ( ( 2_u64 as usize ) ) ) { ( * ((__cpp2rust_alternative_79 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Add__std_default_delete_Add__ ) ) = { let __p: *mut std_unique_ptr_Add__std_default_delete_Add__  = Box::leak(Box::new(<std_unique_ptr_Add__std_default_delete_Add__ >::zero_init())); std_unique_ptr_Add__std_default_delete_Add__::constructor_6(__p, RvalueRef::bind(& mut ( * ( * ((__cpp2rust_alternative_79 ( LvalueRef ::bind ( & mut ( * other ) . __all . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Add__std_default_delete_Add__ ) ) ) )) ;
__p } ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__move_22_3 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } } unsafe fn __move_22_3 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); let other = (other.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { if ( ( ( * other ) . index_ ) == ( ( 3_u64 as usize ) ) ) { ( * ((__cpp2rust_alternative_80 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Mul__std_default_delete_Mul__ ) ) = { let __p: *mut std_unique_ptr_Mul__std_default_delete_Mul__  = Box::leak(Box::new(<std_unique_ptr_Mul__std_default_delete_Mul__ >::zero_init())); std_unique_ptr_Mul__std_default_delete_Mul__::constructor_6(__p, RvalueRef::bind(& mut ( * ( * ((__cpp2rust_alternative_80 ( LvalueRef ::bind ( & mut ( * other ) . __all . __base . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Mul__std_default_delete_Mul__ ) ) ) )) ;
__p } ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__move_22_4 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } } unsafe fn __move_22_4 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); let other = (other.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { } } unsafe fn __assign_moved_25_0 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); let other = (other.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { if ( ( ( * this ) . index_ ) == ( ( 0_u64 as usize ) ) ) { ( * ( * ((__cpp2rust_alternative_77 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut *mut Num ) ) ) = ( * ( * ((__cpp2rust_alternative_77 ( LvalueRef ::bind ( & mut ( * other ) . __all ) , ) ).as_ptr() as *mut *mut Num ) ) ) ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__assign_moved_25_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } } unsafe fn __assign_moved_25_1 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); let other = (other.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { if ( ( ( * this ) . index_ ) == ( ( 1_u64 as usize ) ) ) { ( { let _arg0: *mut Var  = & mut ( * ( * ((__cpp2rust_alternative_78 ( LvalueRef ::bind ( & mut ( * other ) . __all . __base ) , ) ).as_ptr() as *mut *mut Var ) ) ) ; assign!(( * ( * ((__cpp2rust_alternative_78 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base ) , ) ).as_ptr() as *mut *mut Var ) ) )  = RvalueRef(*_arg0)) } ) ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__assign_moved_25_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } } unsafe fn __assign_moved_25_2 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); let other = (other.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { if ( ( ( * this ) . index_ ) == ( ( 2_u64 as usize ) ) ) { ( { let _other: *mut std_unique_ptr_Add__std_default_delete_Add__  = & mut ( * ( * ((__cpp2rust_alternative_79 ( LvalueRef ::bind ( & mut ( * other ) . __all . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Add__std_default_delete_Add__ ) ) ) ; assign!(( * ( * ((__cpp2rust_alternative_79 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Add__std_default_delete_Add__ ) ) )  = RvalueRef(*_other)) } ) ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__assign_moved_25_3 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } } unsafe fn __assign_moved_25_3 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); let other = (other.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { if ( ( ( * this ) . index_ ) == ( ( 3_u64 as usize ) ) ) { ( { let _other: *mut std_unique_ptr_Mul__std_default_delete_Mul__  = & mut ( * ( * ((__cpp2rust_alternative_80 ( LvalueRef ::bind ( & mut ( * other ) . __all . __base . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Mul__std_default_delete_Mul__ ) ) ) ; assign!(( * ( * ((__cpp2rust_alternative_80 ( LvalueRef ::bind ( & mut ( * this ) . __all . __base . __base . __base ) , ) ).as_ptr() as *mut *mut std_unique_ptr_Mul__std_default_delete_Mul__ ) ) )  = RvalueRef(*_other)) } ) ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__assign_moved_25_4 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } } unsafe fn __assign_moved_25_4 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); let other = (other.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); { } } }
impl Destructible for std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__destroy_20_0 ( LvalueRef::bind(this ) , ) ;
} }
impl MoveAssignable for std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) -> LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ > { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); let other = (other.as_ptr() as *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ); if ( ( ( * this ) . index_ ) == ( ( * other ) . index_ ) ) { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__assign_moved_25_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__destroy_20_0 ( LvalueRef::bind(this ) , ) ;
std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__move_22_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * this ) . index_ = ( * other ) . index_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
pub static mut variant_size_v_101: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { ((4 as u64) as usize) });
pub unsafe fn __cpp2rust_index_among_103() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_104() -> usize {
    {
        return (1_usize).wrapping_add((__cpp2rust_index_among_105() as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_105() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_106() -> usize {
    {
        return (1_usize).wrapping_add((__cpp2rust_index_among_107() as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_107() -> usize {
    {
        return (1_usize).wrapping_add((__cpp2rust_index_among_108() as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_108() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_109() -> usize {
    {
        return (1_usize).wrapping_add((__cpp2rust_index_among_110() as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_110() -> usize {
    {
        return (1_usize).wrapping_add((__cpp2rust_index_among_111() as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_111() -> usize {
    {
        return (1_usize).wrapping_add((__cpp2rust_index_among_112() as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_112() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_unusable {
    __empty: u8,
}
impl std___cpp2rust_unusable {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub __base : std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , pub value : *mut Num , }
impl Upcast<std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn upcast(__p: *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  { (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl Downcast<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn downcast(__p: *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  { (derived_ptr!(__p, std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___, __base) as *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl Upcast<std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn upcast(__p: *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl Downcast<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn downcast(__p: *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  { (derived_ptr!(__p, std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___, __base.__base) as *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl Upcast<std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn upcast(__p: *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___  { (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl Downcast<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn downcast(__p: *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  { (derived_ptr!(__p, std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___, __base.__base.__base) as *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl Upcast<std___cpp2rust_alternatives_4_> for std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn upcast(__p: *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_4_  { (base_ptr!(__p, __base.__base.__base.__base) as *mut std___cpp2rust_alternatives_4_ ) } }
impl Downcast<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_4_ { unsafe fn downcast(__p: *mut std___cpp2rust_alternatives_4_ ) -> *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  { (derived_ptr!(__p, std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___, __base.__base.__base.__base) as *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { fn default() -> Self { unsafe { std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { __base : <std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >::default() , value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub __base : std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , pub value : *mut Var , }
impl Upcast<std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn upcast(__p: *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  { (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl Downcast<std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn downcast(__p: *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  { (derived_ptr!(__p, std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___, __base) as *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl Upcast<std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn upcast(__p: *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl Downcast<std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn downcast(__p: *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  { (derived_ptr!(__p, std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___, __base.__base) as *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl Upcast<std___cpp2rust_alternatives_4_> for std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn upcast(__p: *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_4_  { (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_alternatives_4_ ) } }
impl Downcast<std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_4_ { unsafe fn downcast(__p: *mut std___cpp2rust_alternatives_4_ ) -> *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  { (derived_ptr!(__p, std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___, __base.__base.__base) as *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { fn default() -> Self { unsafe { std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { __base : <std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >::default() , value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___
{
    pub __base: std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___,
    pub value: *mut std_unique_ptr_Add__std_default_delete_Add__,
}
impl Upcast<std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn upcast(__p: *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___  { (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl Downcast<std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn downcast(__p: *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  { (derived_ptr!(__p, std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___, __base) as *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl Upcast<std___cpp2rust_alternatives_4_> for std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { unsafe fn upcast(__p: *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) -> *mut std___cpp2rust_alternatives_4_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_alternatives_4_ ) } }
impl Downcast<std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> for std___cpp2rust_alternatives_4_ { unsafe fn downcast(__p: *mut std___cpp2rust_alternatives_4_ ) -> *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  { (derived_ptr!(__p, std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___, __base.__base) as *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ) } }
impl std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { fn default() -> Self { unsafe { std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { __base : <std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ >::default() , value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ {
    pub __base: std___cpp2rust_alternatives_4_,
    pub value: *mut std_unique_ptr_Mul__std_default_delete_Mul__,
}
impl Upcast<std___cpp2rust_alternatives_4_>
    for std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___,
    ) -> *mut std___cpp2rust_alternatives_4_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_4_)
    }
}
impl Downcast<std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___>
    for std___cpp2rust_alternatives_4_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_4_,
    ) -> *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___,
            __base
        )
            as *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___)
    }
}
impl std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___ {
                __base: <std___cpp2rust_alternatives_4_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_4_ {
    __empty: u8,
}
impl std___cpp2rust_alternatives_4_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_4_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_alternatives_4_ { __empty: 0 } }
    }
}
pub unsafe fn __cpp2rust_alternative_77(
    all: LvalueRef<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> LvalueRef<*mut Num> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_78(
    all: LvalueRef<std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> LvalueRef<*mut Var> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_79(
    all: LvalueRef<std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> LvalueRef<*mut std_unique_ptr_Add__std_default_delete_Add__> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_80(
    all: LvalueRef<std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___>,
) -> LvalueRef<*mut std_unique_ptr_Mul__std_default_delete_Mul__> {
    let all = (all.as_ptr()
        as *mut std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___);
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_113(
    all: LvalueRef<Const<std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> *mut Num {
    let all = (all.as_ptr() as *const std___cpp2rust_alternatives_0__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    return (*all).value;
}
pub unsafe fn __cpp2rust_alternative_114(
    all: LvalueRef<Const<std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> *mut Var {
    let all = (all.as_ptr() as *const std___cpp2rust_alternatives_1__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    return (*all).value;
}
pub unsafe fn __cpp2rust_alternative_115(
    all: LvalueRef<Const<std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> *mut std_unique_ptr_Add__std_default_delete_Add__ {
    let all = (all.as_ptr() as *const std___cpp2rust_alternatives_2__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    return (*all).value;
}
pub unsafe fn __cpp2rust_alternative_116(
    all: LvalueRef<
        Const<std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___>,
    >,
) -> *mut std_unique_ptr_Mul__std_default_delete_Mul__ {
    let all = (all.as_ptr()
        as *const std___cpp2rust_alternatives_3__std_unique_ptr_Mul__std_default_delete_Mul___);
    return (*all).value;
}
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
pub unsafe fn get_117(
    v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<Num>> {
    let v = (v.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    if ( ( std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != ( ( 0_u64 as usize ) ) ) { throwing___throw_bad_variant_access_118 ( ) ;
}
    return LvalueRef::bind(&(*__cpp2rust_alternative_113(LvalueRef::bind(&(*v).__all))));
}
pub unsafe fn get_119(
    v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<Var>> {
    let v = (v.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    if ( ( std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != ( ( 1_u64 as usize ) ) ) { throwing___throw_bad_variant_access_118 ( ) ;
}
    return LvalueRef::bind(&(*__cpp2rust_alternative_114(LvalueRef::bind(&(*v).__all.__base))));
}
pub unsafe fn get_120(
    v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__>> {
    let v = (v.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    if ( ( std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != ( ( 2_u64 as usize ) ) ) { throwing___throw_bad_variant_access_118 ( ) ;
}
    return LvalueRef::bind(
        &(*__cpp2rust_alternative_115(LvalueRef::bind(&(*v).__all.__base.__base))),
    );
}
pub unsafe fn get_121(
    v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>> {
    let v = (v.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    if ( ( std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != ( ( 3_u64 as usize ) ) ) { throwing___throw_bad_variant_access_118 ( ) ;
}
    return LvalueRef::bind(
        &(*__cpp2rust_alternative_116(LvalueRef::bind(&(*v).__all.__base.__base.__base))),
    );
}
pub unsafe fn get_122(
    v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>> {
    let v = (v.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    return LvalueRef::bind(
        ((get_121(LvalueRef::bind(v))).as_ptr()
            as *const std_unique_ptr_Mul__std_default_delete_Mul__),
    );
}
pub unsafe fn get_if_123(
    mut v : *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___,
) -> *const Num {
    return (if !((v).is_null()) {
        __cpp2rust_alternative_113(LvalueRef::bind(&(*v).__all))
    } else {
        std::ptr::null_mut()
    })
    .cast_const();
}
pub unsafe fn get_if_124(
    mut v : *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___,
) -> *const Var {
    return (if !((v).is_null()) {
        __cpp2rust_alternative_114(LvalueRef::bind(&(*v).__all.__base))
    } else {
        std::ptr::null_mut()
    })
    .cast_const();
}
pub unsafe fn get_if_125(
    mut v : *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___,
) -> *const std_unique_ptr_Add__std_default_delete_Add__ {
    return (if !((v).is_null()) {
        __cpp2rust_alternative_115(LvalueRef::bind(&(*v).__all.__base.__base))
    } else {
        std::ptr::null_mut()
    })
    .cast_const();
}
pub unsafe fn get_if_126(
    mut v : *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___,
) -> *const Num {
    return get_if_123(v);
}
pub unsafe fn get_if_127(
    mut v : *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___,
) -> *const Var {
    return get_if_124(v);
}
pub unsafe fn get_if_128(
    mut v : *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___,
) -> *const std_unique_ptr_Add__std_default_delete_Add__ {
    return get_if_125(v);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_double__1_ {
    __empty: u8,
}
impl std___cpp2rust_visitor_double__1_ {
    pub unsafe fn visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
        let v = (v.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
        return std___cpp2rust_visitor_double__1_::visit_from_2_0_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
    }
    pub unsafe fn visit_from_2_0_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
        let v = (v.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
        {
            if ( ( std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != ( ( 0_u64 as usize ) ) ) { return std___cpp2rust_visitor_double__1_::visit_from_2_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
}
        }
        return std___cpp2rust_visitor_double__0_::visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_struct_Num_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_117 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const Num ) ) , ) ;
    }
    pub unsafe fn visit_from_2_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
        let v = (v.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
        {
            if ( ( std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != ( ( 1_u64 as usize ) ) ) { return std___cpp2rust_visitor_double__1_::visit_from_2_2_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
}
        }
        return std___cpp2rust_visitor_double__0_::visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_struct_Var_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_119 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const Var ) ) , ) ;
    }
    pub unsafe fn visit_from_2_2_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
        let v = (v.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
        {
            if ( ( std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != ( ( 2_u64 as usize ) ) ) { return std___cpp2rust_visitor_double__1_::visit_from_2_3_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
}
        }
        return std___cpp2rust_visitor_double__0_::visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_unique_ptr_struct_Add__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_120 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const std_unique_ptr_Add__std_default_delete_Add__ ) ) , ) ;
    }
    pub unsafe fn visit_from_2_3_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
        let v = (v.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
        {}
        return std___cpp2rust_visitor_double__0_::visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_unique_ptr_struct_Mul__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_121 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const std_unique_ptr_Mul__std_default_delete_Mul__ ) ) , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_double__0_ {
    __empty: u8,
}
impl std___cpp2rust_visitor_double__0_ {
    pub unsafe fn visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_struct_Num_ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        args: LvalueRef<Const<Num>>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
        let args = (args.as_ptr() as *const Num);
        {
            return __invoke_0(RvalueRef::bind(f), LvalueRef::bind(args));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_struct_Var_ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        args: LvalueRef<Const<Var>>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
        let args = (args.as_ptr() as *const Var);
        {
            return __invoke_3(RvalueRef::bind(f), LvalueRef::bind(args));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_unique_ptr_struct_Add__ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        args: LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__>>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
        let args = (args.as_ptr() as *const std_unique_ptr_Add__std_default_delete_Add__);
        {
            return __invoke_2(RvalueRef::bind(f), LvalueRef::bind(args));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_unique_ptr_struct_Mul__ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        args: LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
        let args = (args.as_ptr() as *const std_unique_ptr_Mul__std_default_delete_Mul__);
        {
            return __invoke_1(RvalueRef::bind(f), LvalueRef::bind(args));
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub unsafe fn visit_129(
    f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
    variants: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> f64 {
    let f = (f.as_ptr() as *mut overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ );
    let variants = (variants.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    if ( std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::valueless_by_exception ( LvalueRef::bind(&raw const ( * variants ) ) , ) ) || ( false ) { throwing___throw_bad_variant_access_118 ( ) ;
}
    return std___cpp2rust_visitor_double__1_::visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Graph_int__Edge {
    pub to: i32,
    pub w: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Graph_int_ {
    adj_: CxxVector<CxxVector<Graph_int__Edge>>,
}
impl Graph_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        Constructor::construct((&raw mut (*this).adj_), ((n as usize),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).adj_));
            }
        });
    }
    pub unsafe fn add(this: LvalueRef<Self>, mut a: i32, mut b: i32, mut w: i32) {
        let this = (this.as_ptr() as *mut Graph_int_);
        CxxVector::push_back(
            (&mut *((*this).adj_).element((a as usize))).bind_lvalue(),
            (Graph_int__Edge { to: b, w: w }),
        );
        &mut *CxxVector::emplace_back(
            ((throwing_vector_at_130(LvalueRef::bind(&mut (*this).adj_), (b as usize))).as_ptr()
                as *mut CxxVector<Graph_int__Edge>)
                .bind_lvalue(),
            Graph_int__Edge { to: a, w: w },
        );
    }
    pub unsafe fn dijkstra(
        this: LvalueRef<Const<Self>>,
        __return: *mut CxxVector<i32>,
        mut s: i32,
    ) {
        let this = (this.as_ptr() as *const Graph_int_);
        let inf: i32 = <i32>::MAX;
        object!(d, (CxxVector<i32>), |d| Constructor::construct(
            (d),
            ((((*this).adj_).size()), (&inf).bind_lvalue_const())
        ));
        object!(q, std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___::constructor_1());
        ({
            let _args_0: *mut i32 = match ({ 0 }, (&mut *(d).element((s as usize)) as *mut i32)) {
                (__tmp_25, __tmp_24) => {
                    __tmp_24.write(__tmp_25);
                    __tmp_24
                }
            };
            let _args_1: *mut i32 = &mut s;
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___::emplace_19_int_ref_int_ref ( LvalueRef::bind(&raw mut q ) , LvalueRef ::bind ( _args_0 ) , LvalueRef ::bind ( _args_1 ) , )
        });
        'loop_: while ! ( std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___::empty ( LvalueRef::bind(&raw const q ) , ) ) { object!(__decomp_131, ((i32, i32) ), |__decomp_131| Constructor::construct((__decomp_131), ((((std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___::top ( LvalueRef::bind(&raw const q ) , ) ).as_ptr() as *const (i32, i32) ) ).bind_lvalue_const(),)) ); ;
let c : *mut i32 = &mut *(__decomp_131 ).get_mut::<0>() ;
;
let u : *mut i32 = &mut *(__decomp_131 ).get_mut::<1>() ;
;
;
std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___::pop ( LvalueRef::bind(&raw mut q ) , ) ;
if ( ( ( * c ) ) > ( (*(d ).element((( ( * u ) as usize ) ))) ) ) { continue 'loop_ ;
} { let __range3 : *const CxxVector<Graph_int__Edge> = & (*(( * this ) . adj_ ).element((( ( * u ) as usize ) ))) ;
;
;
let mut __begin0 : RandomAccessIterator<Graph_int__Edge> = (( * __range3 ) ).begin() ;
;
;
let mut __end0 : RandomAccessIterator<Graph_int__Edge> = (( * __range3 ) ).end() ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin0 ).bind_lvalue() , (& mut __end0 ).bind_lvalue_const() ) { let __decomp_132 : *const Graph_int__Edge = & ( * ((Indirection::indirection((& mut __begin0 ).bind_lvalue_const())).as_ptr() as *const Graph_int__Edge ) ) ;
;
;
{ let mut nc : i32 = ( ( ( * c ) ) + ( ( * __decomp_132 ) . w ) ) ;
;
;
if ( ( nc ) < ( (*(d ).element((( ( * __decomp_132 ) . to as usize ) ))) ) ) { { temporary!(__tmp_26: (i32, i32) = ZeroInitialization::zero_init());( { temporary!(__tmp_26 = ((match ({ nc  }, &mut ((*(d ).element((( ( * __decomp_132 ) . to as usize ) ))) )) { (__tmp_27, __tmp_28) => { (*__tmp_28) = __tmp_27;(*__tmp_28) } } ), (( * __decomp_132 ) . to )) ); std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___::push_18 ( LvalueRef::bind(&raw mut q ) , RvalueRef ::bind ( & mut __tmp_26 ) , ) } ) } ;
} } } } }
        Constructor::construct((__return), ((&mut d).bind_rvalue(),));
        return;
    }
    pub unsafe fn mst(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Graph_int_);
        object!(es, std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___::constructor_1());
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((((*this).adj_).size()) as i32)) {
                'for_body: {
                    {
                        let __range3: *const CxxVector<Graph_int__Edge> =
                            &(*((*this).adj_).element((i as usize)));
                        let mut __begin0: RandomAccessIterator<Graph_int__Edge> =
                            (*__range3).begin();
                        let mut __end0: RandomAccessIterator<Graph_int__Edge> = (*__range3).end();
                        'loop_: for _ in Iterator::new(
                            (&mut __begin0).bind_lvalue(),
                            (&mut __end0).bind_lvalue_const(),
                        ) {
                            let e: *const Graph_int__Edge =
                                &(*((Indirection::indirection((&mut __begin0).bind_lvalue_const()))
                                    .as_ptr()
                                    as *const Graph_int__Edge));
                            if ((i) < ((*e).to)) {
                                {
                                    temporary!(__tmp_29: std_tuple_int__int__int_ = ZeroInitialization::zero_init());
                                    {
                                        let mut __v: (std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_, bool)  = ZeroInitialization::zero_init();
                                        ({
                                            temporary!(
                                                __tmp_29,
                                                std_tuple_int__int__int_::constructor_3_1(
                                                    &raw mut __tmp_29,
                                                    LvalueRef::bind(&(*e).w),
                                                    LvalueRef::bind(&mut i),
                                                    LvalueRef::bind(&(*e).to)
                                                )
                                            );
                                            std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::insert_38 ( LvalueRef::bind(&raw mut es . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_29 ) , )
                                        });
                                    }
                                };
                            }
                        }
                    }
                }
                i.prefix_inc();
            }
        }
        object!(p, (CxxVector<i32>), |p| Constructor::construct(
            (p),
            ((((*this).adj_).size()),)
        ));
        {
            temporary!(__tmp_30: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_30 = (p).begin());
                temporary!(__tmp_31 = (p).end());
                iota_133(
                    ParameterObject::bind(&mut __tmp_30),
                    ParameterObject::bind(&mut __tmp_31),
                    0,
                )
            })
        };
        let mut find: FnPtr<Generic> = lambda!(
            Generic,
            {
                let p: *mut CxxVector<i32> = &mut p;
            },
            |self_: LvalueRef<FnPtr<Generic>>, mut x: i32| -> i32 {
                let self_ = (self_.as_ptr() as *mut FnPtr<Generic>);
                return if ((*(*p).element((x as usize))) == (x)) {
                    x
                } else {
                    match (
                        {
                            ({
                                let _self_: *mut FnPtr<Generic> = self_;
                                (*self_)
                                    .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                                    .call(LvalueRef::bind(_self_), (*(*p).element((x as usize))))
                            })
                        },
                        &mut (*(*p).element((x as usize))),
                    ) {
                        (__tmp_32, __tmp_33) => {
                            (*__tmp_33) = __tmp_32;
                            (*__tmp_33)
                        }
                    }
                };
            }
        );
        let mut t: i32 = 0_i32;
        {
            let mut __begin0 : std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ = std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::begin_18 ( LvalueRef::bind(&raw mut es . __base ) , ) ;
            let mut __end0 : std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ = std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::end_21 ( LvalueRef::bind(&raw mut es . __base ) , ) ;
            'loop_: while !({
                let _a: *const std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ =
                    &__begin0;
                operator_eq_64(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
            }) {
                'for_body: {
                    let mut __decomp_134 : std_tuple_int__int__int_ = ( * ((std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , ) ).as_ptr() as *const std_tuple_int__int__int_ ) ) ;
                    let w: *mut i32 =
                        ((get_15(RvalueRef::bind(&mut __decomp_134))).as_ptr() as *mut i32);
                    let a: *mut i32 =
                        ((get_16(RvalueRef::bind(&mut __decomp_134))).as_ptr() as *mut i32);
                    let b: *mut i32 =
                        ((get_17(RvalueRef::bind(&mut __decomp_134))).as_ptr() as *mut i32);
                    (*a) = ({
                        let _self_: *mut FnPtr<Generic> = &mut find;
                        find.spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                            .call(LvalueRef::bind(_self_), (*a))
                    });
                    (*b) = ({
                        let _self_: *mut FnPtr<Generic> = &mut find;
                        find.spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                            .call(LvalueRef::bind(_self_), (*b))
                    });
                    if ((*a) != (*b)) {
                        (*(p).element(((*a) as usize))) = (*b);
                        t += (*w);
                    }
                }
                std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_::operator_inc_6(
                    LvalueRef::bind(&raw mut __begin0),
                );
            }
        }
        return t;
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Graph_int_>) {
        let _a0 = (_a0.as_ptr() as *mut Graph_int_);
        Constructor::construct((&raw mut (*this).adj_), ((&mut (*_a0).adj_).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).adj_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Num {
    pub v: f64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Var {
    pub n: Vec<libc::c_char>,
}
impl Var {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Var>) {
        let _a0 = (_a0.as_ptr() as *mut Var);
        (&raw mut (*this).n).write(std::mem::replace((&mut (*_a0).n), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).n).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Add { pub l : std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , pub r : std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , }
impl Add {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Add>) {
        let _a0 = (_a0.as_ptr() as *mut Add);
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_3(&raw mut (*this).l, RvalueRef::bind(& mut ( * _a0 ) . l )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).l));
            }
        });
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_3(&raw mut (*this).r, RvalueRef::bind(& mut ( * _a0 ) . r )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).r));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_1_1(&raw mut (*this).l) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).l));
            }
        });
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_1_1(&raw mut (*this).r) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).r));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Mul { pub l : std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , pub r : std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , }
impl Mul {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Mul>) {
        let _a0 = (_a0.as_ptr() as *mut Mul);
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_3(&raw mut (*this).l, RvalueRef::bind(& mut ( * _a0 ) . l )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).l));
            }
        });
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_3(&raw mut (*this).r, RvalueRef::bind(& mut ( * _a0 ) . r )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).r));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_1_1(&raw mut (*this).l) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).l));
            }
        });
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_1_1(&raw mut (*this).r) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).r));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__
{
    pub __base: FnPtr<fn(LvalueRef<Const<Num>>) -> f64>,
    pub __base_1: FnPtr<fn(LvalueRef<Const<Var>>) -> f64>,
    pub __base_2: FnPtr<fn(LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__>>) -> f64>,
    pub __base_3: FnPtr<fn(LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>>) -> f64>,
}
pub unsafe fn eval_135(
    e: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    env: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >>,
) -> f64 {
    let e = (e.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    let env = (env.as_ptr() as *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ );
    return {
        temporary!(__tmp_34: overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_34 = overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ { __base : FnPtr::<fn(LvalueRef<Const<Num >>,) -> f64 >::new ( | n: LvalueRef<Const<Num >>, | -> f64 { unsafe { let n = (n.as_ptr() as *const Num ); return ( * n ) . v ;
} } ) .move_from() , __base_1 : lambda! ( { let env : *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ = env ;
} , | v: LvalueRef<Const<Var >>, | -> f64 { let v = (v.as_ptr() as *const Var ); return ( * ((std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::at_6 ( LvalueRef::bind(&raw const ( * env ) ) , LvalueRef ::bind ( & ( * v ) . n ) , ) ).as_ptr() as *const f64 ) ) ;
} ) .move_from() , __base_2 : lambda! ( { let env : *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ = env ;
} , | a: LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__ >>, | -> f64 { let a = (a.as_ptr() as *const std_unique_ptr_Add__std_default_delete_Add__ ); return ( ( eval_135 ( LvalueRef ::bind ( & ( * std_unique_ptr_Add__std_default_delete_Add__ :: operator_arrow ( LvalueRef::bind(&raw const ( * a ) ) , ) ) . l ) , LvalueRef ::bind ( env ) , ) ) + ( eval_135 ( LvalueRef ::bind ( & ( * std_unique_ptr_Add__std_default_delete_Add__ :: operator_arrow ( LvalueRef::bind(&raw const ( * a ) ) , ) ) . r ) , LvalueRef ::bind ( env ) , ) ) ) ;
} ) .move_from() , __base_3 : lambda! ( { let env : *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ = env ;
} , | m: LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__ >>, | -> f64 { let m = (m.as_ptr() as *const std_unique_ptr_Mul__std_default_delete_Mul__ ); return ( ( eval_135 ( LvalueRef ::bind ( & ( * std_unique_ptr_Mul__std_default_delete_Mul__ :: operator_arrow ( LvalueRef::bind(&raw const ( * m ) ) , ) ) . l ) , LvalueRef ::bind ( env ) , ) ) * ( eval_135 ( LvalueRef ::bind ( & ( * std_unique_ptr_Mul__std_default_delete_Mul__ :: operator_arrow ( LvalueRef::bind(&raw const ( * m ) ) , ) ) . r ) , LvalueRef ::bind ( env ) , ) ) ) ;
} ) .move_from() , } );
            visit_129(RvalueRef::bind(&mut __tmp_34), LvalueRef::bind(e))
        })
    };
}
pub unsafe fn copy_136(
    __return: *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___,
    e: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) {
    let e = (e.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    {
        let mut n: *const Num = get_if_126((e));
        if !(n).is_null() {
            std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_2(__return, LvalueRef::bind(& ( * n ) )) ;
            return;
        }
    }
    {
        let mut v: *const Var = get_if_127((e));
        if !(v).is_null() {
            std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_3(__return, LvalueRef::bind(& ( * v ) )) ;
            return;
        }
    }
    {
        let mut a: *const std_unique_ptr_Add__std_default_delete_Add__ = get_if_128((e));
        if !(a).is_null() {
            {
                temporary!(__tmp_36: Add = ZeroInitialization::zero_init());
                temporary!(__tmp_35: std_unique_ptr_Add__std_default_delete_Add__ = ZeroInitialization::zero_init());
                std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_4(__return, RvalueRef::bind(temporary!(__tmp_35, ( { temporary!(__tmp_36, { copy_136 ( &raw mut (*&raw mut __tmp_36).l , LvalueRef ::bind ( & ( * std_unique_ptr_Add__std_default_delete_Add__ :: operator_arrow ( LvalueRef::bind(&raw const ( ( * a ) ) ) , ) ) . l ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_36).l; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); copy_136 ( &raw mut (*&raw mut __tmp_36).r , LvalueRef ::bind ( & ( * std_unique_ptr_Add__std_default_delete_Add__ :: operator_arrow ( LvalueRef::bind(&raw const ( ( * a ) ) ) , ) ) . r ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_36).r; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); } ); make_unique_67 ( &raw mut __tmp_35 , RvalueRef ::bind ( & mut __tmp_36 ) , ) } ) ) ))
            };
            return;
        }
    }
    let m: *const std_unique_ptr_Mul__std_default_delete_Mul__ = ((get_122(LvalueRef::bind(e)))
        .as_ptr()
        as *const std_unique_ptr_Mul__std_default_delete_Mul__);
    {
        temporary!(__tmp_38: Mul = ZeroInitialization::zero_init());
        temporary!(__tmp_37: std_unique_ptr_Mul__std_default_delete_Mul__ = ZeroInitialization::zero_init());
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_5(__return, RvalueRef::bind(temporary!(__tmp_37, ( { temporary!(__tmp_38, { copy_136 ( &raw mut (*&raw mut __tmp_38).l , LvalueRef ::bind ( & ( * std_unique_ptr_Mul__std_default_delete_Mul__ :: operator_arrow ( LvalueRef::bind(&raw const ( * m ) ) , ) ) . l ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_38).l; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); copy_136 ( &raw mut (*&raw mut __tmp_38).r , LvalueRef ::bind ( & ( * std_unique_ptr_Mul__std_default_delete_Mul__ :: operator_arrow ( LvalueRef::bind(&raw const ( * m ) ) , ) ) . r ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_38).r; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); } ); make_unique_68 ( &raw mut __tmp_37 , RvalueRef ::bind ( & mut __tmp_38 ) , ) } ) ) ))
    };
    return;
}
pub unsafe fn diff_137(
    __return: *mut std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___,
    e: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    x: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let e = (e.as_ptr() as *const std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ );
    let x = (x.as_ptr() as *const Vec<libc::c_char>);
    'switch: {
        match {
            std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind(&raw const ( * e ) ) , )
        } {
            __v if __v == 0_usize => {
                {
                    temporary!(__tmp_39: Num = ZeroInitialization::zero_init());
                    std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_6(__return, RvalueRef::bind(temporary!(__tmp_39 = Num { v : 0_f64 , } ) ))
                };
                return;
            }
            __v if __v == 1_usize => {
                {
                    temporary!(__tmp_40: Num = ZeroInitialization::zero_init());
                    std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_6(__return, RvalueRef::bind(temporary!(__tmp_40 = Num { v : if (&( * ((get_119 ( LvalueRef ::bind ( e ) , ) ).as_ptr() as *const Var ) ) . n ) == (&( * x ) ) { 1_f64 } else { 0_f64 } , } ) ))
                };
                return;
            }
            __v if __v == 2_usize => {
                let a: *mut Add =
                    &mut (*((std_unique_ptr_Add__std_default_delete_Add__::operator_deref(
                        LvalueRef::bind(
                            &raw const (*((get_120(LvalueRef::bind(e))).as_ptr()
                                as *const std_unique_ptr_Add__std_default_delete_Add__)),
                        ),
                    ))
                    .as_ptr() as *mut Add));
                {
                    temporary!(__tmp_42: Add = ZeroInitialization::zero_init());
                    temporary!(__tmp_41: std_unique_ptr_Add__std_default_delete_Add__ = ZeroInitialization::zero_init());
                    std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_4(__return, RvalueRef::bind(temporary!(__tmp_41, ( { temporary!(__tmp_42, { diff_137 ( &raw mut (*&raw mut __tmp_42).l , LvalueRef ::bind ( & ( * a ) . l ) , LvalueRef ::bind ( x ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_42).l; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); diff_137 ( &raw mut (*&raw mut __tmp_42).r , LvalueRef ::bind ( & ( * a ) . r ) , LvalueRef ::bind ( x ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_42).r; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); } ); make_unique_67 ( &raw mut __tmp_41 , RvalueRef ::bind ( & mut __tmp_42 ) , ) } ) ) ))
                };
                return;
            }
            _ => {
                let m: *mut Mul =
                    &mut (*((std_unique_ptr_Mul__std_default_delete_Mul__::operator_deref(
                        LvalueRef::bind(
                            &raw const (*((get_121(LvalueRef::bind(e))).as_ptr()
                                as *const std_unique_ptr_Mul__std_default_delete_Mul__)),
                        ),
                    ))
                    .as_ptr() as *mut Mul));
                {
                    temporary!(__tmp_46: Mul = ZeroInitialization::zero_init());
                    temporary!(__tmp_45: std_unique_ptr_Mul__std_default_delete_Mul__ = ZeroInitialization::zero_init());
                    temporary!(__tmp_48: Mul = ZeroInitialization::zero_init());
                    temporary!(__tmp_47: std_unique_ptr_Mul__std_default_delete_Mul__ = ZeroInitialization::zero_init());
                    temporary!(__tmp_44: Add = ZeroInitialization::zero_init());
                    temporary!(__tmp_43: std_unique_ptr_Add__std_default_delete_Add__ = ZeroInitialization::zero_init());
                    std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_4(__return, RvalueRef::bind(temporary!(__tmp_43, ( { temporary!(__tmp_44, { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_5(&raw mut (*&raw mut __tmp_44).l, RvalueRef::bind(temporary!(__tmp_45, ( { temporary!(__tmp_46, { diff_137 ( &raw mut (*&raw mut __tmp_46).l , LvalueRef ::bind ( & ( * m ) . l ) , LvalueRef ::bind ( x ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_46).l; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); copy_136 ( &raw mut (*&raw mut __tmp_46).r , LvalueRef ::bind ( & ( * m ) . r ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_46).r; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); } ); make_unique_68 ( &raw mut __tmp_45 , RvalueRef ::bind ( & mut __tmp_46 ) , ) } ) ) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_44).l; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_5(&raw mut (*&raw mut __tmp_44).r, RvalueRef::bind(temporary!(__tmp_47, ( { temporary!(__tmp_48, { copy_136 ( &raw mut (*&raw mut __tmp_48).l , LvalueRef ::bind ( & ( * m ) . l ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_48).l; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); diff_137 ( &raw mut (*&raw mut __tmp_48).r , LvalueRef ::bind ( & ( * m ) . r ) , LvalueRef ::bind ( x ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_48).r; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); } ); make_unique_68 ( &raw mut __tmp_47 , RvalueRef ::bind ( & mut __tmp_48 ) , ) } ) ) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_44).r; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); } ); make_unique_67 ( &raw mut __tmp_43 , RvalueRef ::bind ( & mut __tmp_44 ) , ) } ) ) ))
                };
                return;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pt {
    pub x: i32,
    pub y: i32,
}
impl Pt {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Pt>>) -> bool {
        let this = (this.as_ptr() as *const Pt);
        let o = (o.as_ptr() as *const Pt);
        return (((*this).x) == ((*o).x)) && (((*this).y) == ((*o).y));
    }
}
pub unsafe fn life_138(
    cells: ParameterObject<
        std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__,
    >,
    mut gens: i32,
) -> i32 {
    let cells = (cells.as_ptr()
        as *mut std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__);
    'loop_: while (gens.postfix_dec() != 0) {
        object!(n, std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___::constructor_1());
        {
            let mut __begin2 : std___cpp2rust_hash_iterator_Pt__true_ = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::begin_21 ( LvalueRef::bind(&raw mut ( * cells ) . __base ) , ) ;
            let mut __end2 : std___cpp2rust_hash_iterator_Pt__true_ = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::end_24 ( LvalueRef::bind(&raw mut ( * cells ) . __base ) , ) ;
            'loop_: while !({
                let _a: *const std___cpp2rust_hash_iterator_Pt__true_ = &__begin2;
                operator_eq_74(LvalueRef::bind(_a), LvalueRef::bind(&__end2))
            }) {
                'for_body: {
                    let c: *const Pt = &(*((std___cpp2rust_hash_iterator_Pt__true_::operator_deref(
                        LvalueRef::bind(&raw const __begin2),
                    ))
                    .as_ptr() as *const Pt));
                    {
                        let mut dx: i32 = -1_i32;
                        'loop_: while ((dx) <= (1)) {
                            'for_body: {
                                {
                                    let mut dy: i32 = -1_i32;
                                    'loop_: while ((dy) <= (1)) {
                                        'for_body: {
                                            if (dx != 0) || (dy != 0) {
                                                {
                                                    temporary!(__tmp_49: Pt = ZeroInitialization::zero_init());
                                                    ( * ((( { temporary!(__tmp_49 = Pt { x : ( ( ( * c ) . x ) + ( dx ) ) , y : ( ( ( * c ) . y ) + ( dy ) ) , } ); std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut n ) , RvalueRef ::bind ( & mut __tmp_49 ) , ) } ) ).as_ptr() as *mut i32 ) ) .prefix_inc()
                                                };
                                            }
                                        }
                                        dy.prefix_inc();
                                    }
                                }
                            }
                            dx.prefix_inc();
                        }
                    }
                }
                std___cpp2rust_hash_iterator_Pt__true_::operator_inc_6(LvalueRef::bind(
                    &raw mut __begin2,
                ));
            }
        }
        object!(
            next,
            std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__::constructor_1(
            )
        );
        {
            let mut __begin2 : std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ = std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::begin_21 ( LvalueRef::bind(&raw mut n . __base ) , ) ;
            let mut __end2 : std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ = std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::end_24 ( LvalueRef::bind(&raw mut n . __base ) , ) ;
            'loop_: while !({
                let _a: *const std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ =
                    &__begin2;
                operator_eq_75(LvalueRef::bind(_a), LvalueRef::bind(&__end2))
            }) {
                'for_body: {
                    let __decomp_139 : *mut (Pt, i32) = & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin2 ) , ) ).as_ptr() as *mut (Pt, i32) ) ) ;
                    let p: *const Pt = &mut *(*__decomp_139).get_mut::<0>();
                    let k: *mut i32 = &mut *(*__decomp_139).get_mut::<1>();
                    if ( ( ( ( * k ) ) == ( 3 ) ) ) || ( ( ( ( ( ( * k ) ) == ( 2 ) ) ) && ( ( std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::count ( LvalueRef::bind(&raw const ( * cells ) . __base ) , LvalueRef ::bind ( & ( * p ) ) , ) != 0 ) ) ) ) { { let mut __v: (std___cpp2rust_hash_iterator_Pt__true_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::insert_35 ( LvalueRef::bind(&raw mut next . __base ) , &raw mut __v , LvalueRef ::bind ( & ( * p ) ) , ) ;
} ;
}
                }
                std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_::operator_inc_6(
                    LvalueRef::bind(&raw mut __begin2),
                );
            }
        }
        assign!((*cells) = RvalueRef(next));
    }
    let mut s: i32 = 0;
    {
        let mut __begin1 : std___cpp2rust_hash_iterator_Pt__true_ = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::begin_21 ( LvalueRef::bind(&raw mut ( * cells ) . __base ) , ) ;
        let mut __end1 : std___cpp2rust_hash_iterator_Pt__true_ = std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::end_24 ( LvalueRef::bind(&raw mut ( * cells ) . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_hash_iterator_Pt__true_ = &__begin1;
            operator_eq_74(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let c: *const Pt = &(*((std___cpp2rust_hash_iterator_Pt__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *const Pt));
                s += ((((*c).x) * (10)) + ((*c).y));
            }
            std___cpp2rust_hash_iterator_Pt__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    return s;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Mat_long__2__2_ {
    pub a: [[i64; 2]; 2],
}
impl Mat_long__2__2_ {
    pub unsafe fn operator_call_1(
        this: LvalueRef<Self>,
        mut r: usize,
        mut c: usize,
    ) -> LvalueRef<i64> {
        let this = (this.as_ptr() as *mut Mat_long__2__2_);
        return LvalueRef::bind(&mut (*this).a[(r)][(c)]);
    }
    pub unsafe fn operator_call_2(
        this: LvalueRef<Const<Self>>,
        mut r: usize,
        mut c: usize,
    ) -> LvalueRef<Const<i64>> {
        let this = (this.as_ptr() as *const Mat_long__2__2_);
        return LvalueRef::bind(&(*this).a[(r)][(c)]);
    }
    pub unsafe fn id() -> Mat_long__2__2_ {
        const _: () = assert!(((2_u64) == (2_u64)), "R == C");;
        let mut m: Mat_long__2__2_ = <Mat_long__2__2_>::default();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (2_u64 as usize)) {
                'for_body: {
                    (*(({
                        let _r: usize = i;
                        let _c: usize = i;
                        Mat_long__2__2_::operator_call_1(LvalueRef::bind(&raw mut m), _r, _c)
                    })
                    .as_ptr() as *mut i64)) = 1_i64;
                }
                i.prefix_inc();
            }
        }
        return m;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_mul_3_2(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Mat_long__2__2_>>,
    ) -> Mat_long__2__2_ {
        let this = (this.as_ptr() as *const Mat_long__2__2_);
        let o = (o.as_ptr() as *const Mat_long__2__2_);
        let mut m: Mat_long__2__2_ = <Mat_long__2__2_>::default();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (2_u64 as usize)) {
                'for_body: {
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while ((j) < (2_u64 as usize)) {
                            'for_body: {
                                {
                                    let mut k: usize = 0_usize;
                                    'loop_: while ((k) < (2_u64 as usize)) {
                                        'for_body: {
                                            (*((Mat_long__2__2_::operator_call_1(
                                                LvalueRef::bind(&raw mut m),
                                                i,
                                                j,
                                            ))
                                            .as_ptr()
                                                as *mut i64)) += (((*this).a[(i)][(k)])
                                                * (*((Mat_long__2__2_::operator_call_2(
                                                    LvalueRef::bind(&raw const (*o)),
                                                    k,
                                                    j,
                                                ))
                                                .as_ptr()
                                                    as *const i64)));
                                        }
                                        k.prefix_inc();
                                    }
                                }
                            }
                            j.prefix_inc();
                        }
                    }
                }
                i.prefix_inc();
            }
        }
        return m;
    }
}
impl Default for Mat_long__2__2_ {
    fn default() -> Self {
        unsafe {
            Mat_long__2__2_ {
                a: [[0; 2], [0; 2]],
            }
        }
    }
}
pub unsafe fn power_140(mut b: Mat_long__2__2_, mut n: u32) -> Mat_long__2__2_ {
    let mut r: Mat_long__2__2_ = Mat_long__2__2_::id();
    'loop_: while (n != 0) {
        'for_body: {
            if (((n) & (1_u32)) != 0) {
                r = Mat_long__2__2_::operator_mul_3_2(
                    LvalueRef::bind(&raw const r),
                    LvalueRef::bind(&b),
                );
            }
        }
        {
            n >>= 1;
            b = ({
                let _o: *const Mat_long__2__2_ = &b;
                Mat_long__2__2_::operator_mul_3_2(
                    LvalueRef::bind(&raw const b),
                    LvalueRef::bind(_o),
                )
            })
        };
    }
    return r;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(g, Graph_int_::constructor_1(5));
    Graph_int_::add(LvalueRef::bind(&raw mut g), 0, 1, 4);
    Graph_int_::add(LvalueRef::bind(&raw mut g), 0, 2, 1);
    Graph_int_::add(LvalueRef::bind(&raw mut g), 2, 1, 2);
    Graph_int_::add(LvalueRef::bind(&raw mut g), 1, 3, 5);
    {
        temporary!(__tmp_50: CxxVector<i32> = ZeroInitialization::zero_init());
        let __range1: *mut CxxVector<i32> = temporary!(
            __tmp_50,
            Graph_int_::dijkstra(LvalueRef::bind(&raw const g), &raw mut __tmp_50, 0,)
        );
        let mut __begin1: RandomAccessIterator<i32> = (*__range1).begin();
        let mut __end1: RandomAccessIterator<i32> = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut d: i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            {
                {
                    let mut __tmp_51 = { (if ((d) == (<i32>::MAX)) { -1_i32 } else { d }) };
                    (*libcc2rs::cout_unsafe()).put((__tmp_51));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    {
        {
            let mut __tmp_52 = { Graph_int_::mst(LvalueRef::bind(&raw const g)) };
            (*libcc2rs::cout_unsafe()).put((__tmp_52));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(e, (std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ ), |e| { temporary!(__tmp_55: Var = ZeroInitialization::zero_init());temporary!(__tmp_58: Var = ZeroInitialization::zero_init());temporary!(__tmp_59: Num = ZeroInitialization::zero_init());temporary!(__tmp_57: Add = ZeroInitialization::zero_init());temporary!(__tmp_56: std_unique_ptr_Add__std_default_delete_Add__ = ZeroInitialization::zero_init());temporary!(__tmp_54: Mul = ZeroInitialization::zero_init());temporary!(__tmp_53: std_unique_ptr_Mul__std_default_delete_Mul__ = ZeroInitialization::zero_init());std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_5(e, RvalueRef::bind(temporary!(__tmp_53, ( { temporary!(__tmp_54, { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_7(&raw mut (*&raw mut __tmp_54).l, RvalueRef::bind(temporary!(__tmp_55 = Var { n : std::slice::from_raw_parts((c"x" .as_ptr() ), (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , } ) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_54).l; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_4(&raw mut (*&raw mut __tmp_54).r, RvalueRef::bind(temporary!(__tmp_56, ( { temporary!(__tmp_57, { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_7(&raw mut (*&raw mut __tmp_57).l, RvalueRef::bind(temporary!(__tmp_58 = Var { n : std::slice::from_raw_parts((c"x" .as_ptr() ), (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , } ) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_57).l; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_6(&raw mut (*&raw mut __tmp_57).r, RvalueRef::bind(temporary!(__tmp_59 = Num { v : 3_f64 , } ) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_57).r; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); } ); make_unique_67 ( &raw mut __tmp_56 , RvalueRef ::bind ( & mut __tmp_57 ) , ) } ) ) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*&raw mut __tmp_54).r; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); } ); make_unique_68 ( &raw mut __tmp_53 , RvalueRef ::bind ( & mut __tmp_54 ) , ) } ) ) ))  });
    {
        temporary!(__tmp_64: [ (Vec<libc::c_char>, f64) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_63: CxxInitializerList<(Vec<libc::c_char>, f64)> = ZeroInitialization::zero_init());
        temporary!(__tmp_62: std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ = ZeroInitialization::zero_init());
        temporary!(__tmp_66: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_65: std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ = ZeroInitialization::zero_init());
        temporary!(__tmp_69: [ (Vec<libc::c_char>, f64) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_68: CxxInitializerList<(Vec<libc::c_char>, f64)> = ZeroInitialization::zero_init());
        temporary!(__tmp_67: std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ = ZeroInitialization::zero_init());
        {
            match (({
                {
                    let mut __tmp_61 = {
                        ({
                            temporary!(__tmp_62, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::constructor_11(&raw mut __tmp_62, ParameterObject::bind(temporary!(__tmp_63 = CxxInitializerList::new(((temporary!(__tmp_64 = [ ((std::slice::from_raw_parts((c"x" .as_ptr() ), (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (( 2 as f64 ) )) , ] )  as *const (Vec<libc::c_char>, f64) )), 1) )) ) );
                            eval_135(LvalueRef::bind(&e), LvalueRef::bind(&mut __tmp_62))
                        })
                    };
                    (*libcc2rs::cout_unsafe()).put((__tmp_61));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_60,) => {
                    (( * __tmp_60 ) ).put((( { temporary!(__tmp_65, ( { temporary!(__tmp_66 = std::slice::from_raw_parts((c"x" .as_ptr() ), (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); diff_137 ( &raw mut __tmp_65 , LvalueRef ::bind ( & e ) , LvalueRef ::bind ( & mut __tmp_66 ) , ) } ) ); temporary!(__tmp_67, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::constructor_11(&raw mut __tmp_67, ParameterObject::bind(temporary!(__tmp_68 = CxxInitializerList::new(((temporary!(__tmp_69 = [ ((std::slice::from_raw_parts((c"x" .as_ptr() ), (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (( 2 as f64 ) )) , ] )  as *const (Vec<libc::c_char>, f64) )), 1) )) ) ); eval_135 ( LvalueRef ::bind ( & mut __tmp_65 ) , LvalueRef ::bind ( & mut __tmp_67 ) , ) } ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || unsafe {
        {
            temporary!(__tmp_70: std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_70, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::constructor_1(&raw mut __tmp_70) );
                eval_135(LvalueRef::bind(&e), LvalueRef::bind(&mut __tmp_70))
            })
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_out_of_range>("St12out_of_range") {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"unbound\n".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_74: [ Pt ; 5] = ZeroInitialization::zero_init());
        temporary!(__tmp_73: CxxInitializerList<Pt> = ZeroInitialization::zero_init());
        temporary!(__tmp_75: std_hash_Pt_ = ZeroInitialization::zero_init());
        temporary!(__tmp_76: std_equal_to_Pt_ = ZeroInitialization::zero_init());
        temporary!(__tmp_77: CxxAllocator<Pt> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__ = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_71 = {
                    ({
                        temporary!(__tmp_72, std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__::constructor_13(&raw mut __tmp_72, ParameterObject::bind(temporary!(__tmp_73 = CxxInitializerList::new(((temporary!(__tmp_74 = [ Pt { x : 1 , y : 0 , } , Pt { x : 2 , y : 1 , } , Pt { x : 0 , y : 2 , } , Pt { x : 1 , y : 2 , } , Pt { x : 2 , y : 2 , } , ] )  as *const Pt )), 5) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_75 = <std_hash_Pt_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_76 = <std_equal_to_Pt_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_77 = CxxAllocator::zero_init() ) )) );
                        life_138(ParameterObject::bind(&mut __tmp_72), 8)
                    })
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_71));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    let fib: Mat_long__2__2_ = power_140(
        Mat_long__2__2_ {
            a: [[1_i64, 1_i64], [1_i64, 0_i64]],
        },
        50_u32,
    );
    const _: () = assert!(true, "fib(0, 1) == 12586269025");;
    {
        {
            let mut __tmp_78 = {
                (*((Mat_long__2__2_::operator_call_2(
                    LvalueRef::bind(&raw const fib),
                    0_usize,
                    1_usize,
                ))
                .as_ptr() as *const i64))
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_78));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn push_heap_69(
    first: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    last: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    mut comp: std_greater_std_pair_int__int__,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, i32)>);
    let mut child: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    'loop_: while ((child) > (0_isize)) {
        let mut parent: isize = (((child) - (1_isize)) / (2_isize));
        if !({
            let _a: *const (i32, i32) = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *const (i32, i32) = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr());
            std_greater_std_pair_int__int__::operator_call(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        }) {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        child = parent;
    }
}
pub unsafe fn sift_down_141(
    first: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    mut parent: i64,
    mut n: i64,
    mut comp: std_greater_std_pair_int__int__,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, i32)>);
    'loop_: while true {
        let mut child: i64 = (((2_i64) * (parent)) + (1_i64));
        if ((child) >= (n)) {
            return;
        }
        if (((child) + (1_i64)) < (n))
            && ({
                let _a: *const (i32, i32) = &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(child as isize)).bind_lvalue_const(),
                )
                .as_ptr());
                let _b: *const (i32, i32) = &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) + (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr());
                std_greater_std_pair_int__int__::operator_call(
                    LvalueRef::bind(&raw const comp),
                    LvalueRef::bind(_a),
                    LvalueRef::bind(_b),
                )
            })
        {
            child.prefix_inc();
        }
        if !({
            let _a: *const (i32, i32) = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *const (i32, i32) = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            std_greater_std_pair_int__int__::operator_call(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        }) {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub unsafe fn pop_heap_70(
    first: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    last: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    mut comp: std_greater_std_pair_int__int__,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, i32)>);
    let mut n: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    if ((n) > (0_isize)) {
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting((first).bind_lvalue_const(), (&(n)).bind_lvalue_const())
                .as_ptr())
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_79: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_79,
                    Constructor::construct((&raw mut __tmp_79), ((first).bind_lvalue_const(),))
                );
                let _parent: i64 = (((n) - (n)) as i64);
                let _n: i64 = (n as i64);
                sift_down_141(ParameterObject::bind(&mut __tmp_79), _parent, _n, comp)
            })
        };
    }
}
pub unsafe fn iota_133(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut value: i32,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)) =
                value;
            value.prefix_inc();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn throwing___throw_out_of_range_66(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_out_of_range = Box::leak(Box::new(<std_out_of_range>::zero_init()));
            std_out_of_range::constructor_2(__p, what);
            __p
        },
        "std::out_of_range",
        [
            ("St12out_of_range", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
            }),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_variant_access_118() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_variant_access =
                Box::leak(Box::new(<std_bad_variant_access>::zero_init()));
            std_bad_variant_access::constructor_1(__p);
            __p
        },
        "std::bad_variant_access",
        [
            ("St18bad_variant_access", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn throwing_vector_at_130(
    self_: LvalueRef<CxxVector<CxxVector<Graph_int__Edge>>>,
    mut n: usize,
) -> LvalueRef<CxxVector<Graph_int__Edge>> {
    let self_ = (self_.as_ptr() as *mut CxxVector<CxxVector<Graph_int__Edge>>);
    if ((n) >= ((*self_).size())) {
        {
            temporary!(__tmp_81: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_82: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_80: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_66(
                (*temporary!(
                    __tmp_80 = ({
                        let mut __tmp2 = ({
                            let mut __s = ({
                                let mut __tmp2 = ({
                                    let mut __s = ::std::slice::from_raw_parts(
                                        (c"vector::_M_range_check: __n (which is ".as_ptr()),
                                        libc::strlen(
                                            (c"vector::_M_range_check: __n (which is ".as_ptr()),
                                        ),
                                    )
                                    .to_vec();
                                    __s.extend_from_slice(
                                        (&(*temporary!(
                                            __tmp_81 = (n as u64)
                                                .format_into(&mut std::fmt::NumBuffer::new())
                                                .bytes()
                                                .map(|__b| __b as libc::c_char)
                                                .chain([0])
                                                .collect::<Vec<_>>()
                                        ))),
                                    );
                                    __s
                                });
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    (c") >= this->size() (which is ".as_ptr()),
                                    (0..)
                                        .position(|i| {
                                            *(c") >= this->size() (which is ".as_ptr()).add(i) == 0
                                        })
                                        .unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            });
                            __s.append_chars(
                                (*temporary!(
                                    __tmp_82 = (((*self_).size()) as u64)
                                        .format_into(&mut std::fmt::NumBuffer::new())
                                        .bytes()
                                        .map(|__b| __b as libc::c_char)
                                        .chain([0])
                                        .collect::<Vec<_>>()
                                ))
                                .chars(),
                            );
                            __s
                        });
                        __tmp2.pop();
                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                            (c")".as_ptr()),
                            (0..).position(|i| *(c")".as_ptr()).add(i) == 0).unwrap(),
                        ));
                        __tmp2.push(0);
                        __tmp2
                    })
                ))
                .as_ptr(),
            )
        };
    }
    return LvalueRef::bind(&mut (*(*self_).element((n))));
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, i32)>,
        (LvalueRef<i32>, LvalueRef<i32>),
        OrphanRuleMarker,
    > for (i32, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, i32)>>,
        p: *mut (i32, i32),
        __args: (LvalueRef<i32>, LvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, i32)>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut (i32, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write(((*args_2), (*args_3)));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, f64) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, f64) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, f64) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_Pt__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_hash_iterator_Pt__true_ {
    type IndirectionResult = LvalueRef<Const<Pt>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pt>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const Pt)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_Pt__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_Pt__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_
{
    type IndirectionResult = LvalueRef<(Pt, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Pt, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Pt, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_
{
    type IndirectionResult = LvalueRef<Const<std_tuple_int__int__int_>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_tuple_int__int__int_>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const std_tuple_int__int__int_)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Pt {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for Pt {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_Pt_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_Pt_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Graph_int__Edge {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_hash_iterator_Pt__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pt {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Graph_int__Edge {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_Pt__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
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
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut value_5);
    libcc2rs::LazyStatic::get(&raw mut variant_npos_76);
    libcc2rs::LazyStatic::get(&raw mut __copies_81);
    libcc2rs::LazyStatic::get(&raw mut __moves_86);
    libcc2rs::LazyStatic::get(&raw mut __copy_assigns_91);
    libcc2rs::LazyStatic::get(&raw mut __move_assigns_96);
    libcc2rs::LazyStatic::get(&raw mut variant_size_v_101);
}
