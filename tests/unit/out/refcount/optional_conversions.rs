extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_alloc {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_alloc::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_alloc {
    fn delete_virtual(__p: Ptr<std_bad_alloc>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_alloc");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_array_new_length {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_array_new_length::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                    .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                        std_bad_array_new_length,
                        __base
                    )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_array_new_length>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl std_bad_array_new_length {
    fn delete_virtual(__p: Ptr<std_bad_array_new_length>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_array_new_length");
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_bad_alloc::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.const_cast();
        std_bad_alloc::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_pointer();
        std_bad_alloc::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_optional_int__ {}
impl std_equal_to_std_optional_int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_optional_int_>>,
        b: LvalueRef<Const<std_optional_int_>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_eq_0(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_1: Value<std_in_place_t> =
        Rc::new(RefCell::new(<std_in_place_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
    args: LvalueRef<Const<std_optional_int_>>,
) -> Ptr<std___cpp2rust_hash_node_std_optional_int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_optional_int__ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_hash_node_std_optional_int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
    args: LvalueRef<std_optional_int_>,
) -> Ptr<std___cpp2rust_hash_node_std_optional_int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_optional_int__ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_hash_node_std_optional_int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
    args: RvalueRef<std_optional_int_>,
) -> Ptr<std___cpp2rust_hash_node_std_optional_int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_optional_int__ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_hash_node_std_optional_int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_5(
    allocator: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_optional_int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_6(
    __return: Ptr<CxxAllocator<std_optional_int_>>,
    allocator: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_7(
    a: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
    b: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_8(
    a: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
    b: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_9(
    allocator: LvalueRef<CxxAllocator<std_optional_int_>>,
    other: LvalueRef<CxxAllocator<std_optional_int_>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_10(
    allocator: LvalueRef<CxxAllocator<std_optional_int_>>,
    other: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_int_ {}
impl std_hash_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.const_cast();
        return value as usize;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_optional_int__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_cpp2rust_optional_hash_int__void_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i8>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char__std_char_traits_char__::__length((chars).clone())
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_0 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_12(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_logic_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_logic_error {
    fn delete_virtual(__p: Ptr<std_logic_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_logic_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_length_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl std_length_error {
    fn delete_virtual(__p: Ptr<std_length_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_length_error>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_length_error>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_out_of_range {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>(c"St12out_of_range"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl std_out_of_range {
    fn delete_virtual(__p: Ptr<std_out_of_range>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
pub fn make_unique_14(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: LvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc(args.read()),
    );
    return;
}
pub fn __cpp2rust_construct_15(object: LvalueRef<i64>, args: LvalueRef<Const<i32>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        construct_at_16((object).clone(), LvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_17(
    object: LvalueRef<std_optional_int_>,
    args: LvalueRef<std_optional_int_>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_18((object).clone(), LvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_19(object: LvalueRef<std_optional_int_>) {
    let object = object.as_pointer();
    {
        construct_at_20((object).clone())
    };
}
pub fn __cpp2rust_construct_21(object: LvalueRef<Vec<i8>>, args: Ptr<i8>) {
    let object = object.as_pointer();
    {
        construct_at_22((object).clone(), (args).clone())
    };
}
pub fn __cpp2rust_construct_23(object: LvalueRef<bool>, args: LvalueRef<Const<i32>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        construct_at_24((object).clone(), LvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_25(object: LvalueRef<Loud>, args: LvalueRef<Const<Loud>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        construct_at_26((object).clone(), LvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_27(object: LvalueRef<Loud>, args: RvalueRef<Loud>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_28((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_29(object: LvalueRef<Loud>, args: RvalueRef<i32>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_30((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_31(
    object: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_32((object).clone(), RvalueRef::bind((args).clone()))
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_optional_access {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_optional_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_optional_access>(c"St19bad_optional_access"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_optional_access>(offset_of_field!(
                std_bad_optional_access,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_optional_access>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_optional_access>(offset_of_field!(
                std_bad_optional_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_optional_access>(offset_of_field!(
                std_bad_optional_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_optional_access::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_optional_access>(offset_of_field!(
                    std_bad_optional_access,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_optional_access>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_optional_access {
    fn delete_virtual(__p: Ptr<std_bad_optional_access>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_optional_access {
    fn destroy_virtual(this: LvalueRef<std_bad_optional_access>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_optional_access {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad optional access");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_optional_access>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_optional_access::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_optional_access>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_optional_access::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_optional_access::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
thread_local!(
    pub static nullopt_33: Value<std_nullopt_t> = Rc::new(RefCell::new({
        let __v: Value<std_nullopt_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_nullopt_t::constructor_1(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
impl std_optional_int_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_int__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__35: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_optional_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_34::value_(field_ptr!(field_ptr!(this, __base), anon_34))).clone(),
        );
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn value_31(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        {
            std_optional_int_::check(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind(
            (anon_34::value_(field_ptr!(field_ptr!(this, __base), anon_34))).clone(),
        );
    }
    pub fn value_32(this: RvalueRef<Self>) -> RvalueRef<i32> {
        let this = this.as_pointer();
        {
            std_optional_int_::check(LvalueRef::bind(this.clone()))
        };
        return RvalueRef::bind(
            (anon_34::value_(field_ptr!(field_ptr!(this, __base), anon_34))).clone(),
        );
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if !(field!(field!(this, __base), has_value_).read()) {
            {
                throwing___throw_bad_optional_access_37()
            };
        }
    }
}
impl std_optional_long_ {
    pub fn constructor_7_1(this: Ptr<Self>, other: LvalueRef<Const<std_optional_int_>>) {
        let other = other.const_cast();
        std_cpp2rust_optional_storage_long__true_::constructor_1(field_ptr!(this, __base));
        if { std_optional_int_::has_value(LvalueRef::bind((other).clone())) } {
            {
                std_optional_long_::construct_36_const_int_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        ({
                            std_optional_int_::operator_deref_24(LvalueRef::bind((other).clone()))
                        })
                        .const_cast(),
                    ),
                )
            };
        }
    }
}
thread_local!(
    static trivial__39: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_optional_long_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_cpp2rust_optional_storage_long__true_,
}
impl std_optional_long_ {
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
        }
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn operator_assign_16_int_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_optional_int_>>,
    ) -> LvalueRef<std_optional_long_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if !({ std_optional_int_::has_value(LvalueRef::bind((other).clone())) }) {
            {
                std_optional_long_::reset(LvalueRef::bind(this.clone()))
            };
        } else if field!(field!(this, __base), has_value_).read() {
            let __rhs =
                (({ std_optional_int_::operator_deref_24(LvalueRef::bind((other).clone())) })
                    .const_cast()
                    .read()) as i64;
            anon_38::value_(field_ptr!(field_ptr!(this, __base), anon_38)).write(__rhs);
        } else {
            {
                std_optional_long_::construct_36_const_int_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        ({
                            std_optional_int_::operator_deref_24(LvalueRef::bind((other).clone()))
                        })
                        .const_cast(),
                    ),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    fn construct_36_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_15(
                LvalueRef::bind(
                    (anon_38::value_(field_ptr!(field_ptr!(this, __base), anon_38))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
impl std_optional_double_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<f64>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_double__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__42: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_optional_double_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_cpp2rust_optional_storage_double__true_,
}
impl std_optional_double_ {
    pub fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<f64>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_41::value_(field_ptr!(field_ptr!(this, __base), anon_41))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
}
impl std_optional_std_optional_int__ {
    pub fn constructor_6_1(this: Ptr<Self>, value: LvalueRef<std_optional_int_>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_std_optional_int___true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_1.with(|rc| *rc.borrow()),
            LvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__45: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct std_optional_std_optional_int__ {
    #[offset(0)]
    #[byte_size(12)]
    pub __base: std_cpp2rust_optional_storage_std_optional_int___true_,
}
impl std_optional_std_optional_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_std_optional_int___true_::constructor_1(field_ptr!(
            this, __base
        ));
    }
    pub fn operator_assign_11(
        this: LvalueRef<Self>,
        mut _a0: std_nullopt_t,
    ) -> LvalueRef<std_optional_std_optional_int__> {
        let this = this.as_pointer();
        {
            std_optional_std_optional_int__::reset(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
        }
    }
    pub fn operator_arrow_23(this: LvalueRef<Self>) -> Ptr<std_optional_int_> {
        let this = this.as_pointer();
        return (anon_44::value_(field_ptr!(field_ptr!(this, __base), anon_44))).clone();
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn operator_assign_15_class_std_optional_int__ref_0(
        this: LvalueRef<Self>,
        value: LvalueRef<std_optional_int_>,
    ) -> LvalueRef<std_optional_std_optional_int__> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            anon_44::value_(field_ptr!(field_ptr!(this, __base), anon_44))
                .write({ (*value.upgrade().deref()).clone() });
        } else {
            {
                std_optional_std_optional_int__::construct_36_class_std_optional_int__ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((value).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_18(this: LvalueRef<Self>) -> LvalueRef<std_optional_int_> {
        let this = this.as_pointer();
        {
            std_optional_std_optional_int__::reset(LvalueRef::bind(this.clone()))
        };
        {
            std_optional_std_optional_int__::construct_36(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind(
            (anon_44::value_(field_ptr!(field_ptr!(this, __base), anon_44))).clone(),
        );
    }
    fn construct_36_class_std_optional_int__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<std_optional_int_>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_17(
                LvalueRef::bind(
                    (anon_44::value_(field_ptr!(field_ptr!(this, __base), anon_44))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
    fn construct_36(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_construct_19(LvalueRef::bind(
                (anon_44::value_(field_ptr!(field_ptr!(this, __base), anon_44))).clone(),
            ))
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_6_1(this: Ptr<Self>, value: Ptr<i8>) {
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_1(field_ptr!(this, __base), in_place_1 .with(|rc| *rc.borrow()) , (value ).clone() ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_6_2(this: Ptr<Self>, value: RvalueRef<Vec<i8>>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_2(field_ptr!(this, __base), in_place_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_9_3(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i8>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_3(field_ptr!(this, __base), in_place_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_10_4(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        list: ParameterObject<CxxInitializerList<i8>>,
    ) {
        let list = list.as_pointer();
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_4(field_ptr!(this, __base), in_place_1 .with(|rc| *rc.borrow()) , LvalueRef::bind((list ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static trivial__48: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __base : std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_2(this: Ptr<Self>, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn operator_arrow_23(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return (anon_47::value_(field_ptr!(field_ptr!(this, __base), anon_47))).clone();
    }
    pub fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_47::value_(field_ptr!(field_ptr!(this, __base), anon_47))).clone(),
        );
    }
    pub fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_47::value_(field_ptr!(field_ptr!(this, __base), anon_47))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn value_32(this: RvalueRef<Self>) -> RvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        {
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::check(
                LvalueRef::bind(this.clone()),
            )
        };
        return RvalueRef::bind(
            (anon_47::value_(field_ptr!(field_ptr!(this, __base), anon_47))).clone(),
        );
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if !(field!(field!(this, __base), has_value_).read()) {
            {
                throwing___throw_bad_optional_access_37()
            };
        }
    }
    pub fn operator_assign_15_const_char__ref_arr6arr_0(
        this: LvalueRef<Self>,
        value: Ptr<i8>,
    ) -> LvalueRef<std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            {
                let mut __tmp_1 = { (value).clone() };
                let __s = (__tmp_1).to_c_bytes();
                anon_47::value_(field_ptr!(field_ptr!(this, __base), anon_47))
                    .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
            };
        } else {
            {
                std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_36_const_char__ref_arr6arr ( LvalueRef::bind(this.clone()) , (value ).clone() , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    fn construct_36_const_char__ref_arr6arr(this: LvalueRef<Self>, args: Ptr<i8>) {
        let this = this.as_pointer();
        {
            __cpp2rust_construct_21(
                LvalueRef::bind(
                    (anon_47::value_(field_ptr!(field_ptr!(this, __base), anon_47))).clone(),
                ),
                (args).clone(),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
impl std_optional_std_basic_string_view_char__std_char_traits_char___ {
    pub fn constructor_6_1(this: Ptr<Self>, value: Ptr<i8>) {
        std_cpp2rust_optional_storage_std_basic_string_view_char__std_char_traits_char____true_::constructor_2_1(field_ptr!(this, __base), in_place_1 .with(|rc| *rc.borrow()) , (value ).clone() ) ;
    }
}
thread_local!(
    static trivial__51: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_optional_std_basic_string_view_char__std_char_traits_char___ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base:
        std_cpp2rust_optional_storage_std_basic_string_view_char__std_char_traits_char____true_,
}
impl std_optional_std_basic_string_view_char__std_char_traits_char___ {
    pub fn operator_deref_25(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_string_view_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_50::value_(field_ptr!(field_ptr!(this, __base), anon_50))).clone(),
        );
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
}
impl std_optional_bool_ {
    pub fn constructor_7_1(this: Ptr<Self>, other: LvalueRef<Const<std_optional_int_>>) {
        let other = other.const_cast();
        std_cpp2rust_optional_storage_bool__true_::constructor_1(field_ptr!(this, __base));
        if { std_optional_int_::has_value(LvalueRef::bind((other).clone())) } {
            {
                std_optional_bool_::construct_36_const_int_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        ({
                            std_optional_int_::operator_deref_24(LvalueRef::bind((other).clone()))
                        })
                        .const_cast(),
                    ),
                )
            };
        }
    }
}
thread_local!(
    static trivial__54: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct std_optional_bool_ {
    #[offset(0)]
    #[byte_size(2)]
    pub __base: std_cpp2rust_optional_storage_bool__true_,
}
impl std_optional_bool_ {
    pub fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<bool> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_53::value_(field_ptr!(field_ptr!(this, __base), anon_53))).clone(),
        );
    }
    fn construct_36_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_23(
                LvalueRef::bind(
                    (anon_53::value_(field_ptr!(field_ptr!(this, __base), anon_53))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
impl std_optional_FromOptional_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: LvalueRef<std_optional_int_>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_FromOptional__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_1.with(|rc| *rc.borrow()),
            LvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__57: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct std_optional_FromOptional_ {
    #[offset(0)]
    #[byte_size(2)]
    pub __base: std_cpp2rust_optional_storage_FromOptional__true_,
}
impl std_optional_FromOptional_ {
    pub fn operator_arrow_23(this: LvalueRef<Self>) -> Ptr<FromOptional> {
        let this = this.as_pointer();
        return (anon_56::value_(field_ptr!(field_ptr!(this, __base), anon_56))).clone();
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
}
impl std_optional_Loud_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_Loud__false_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static trivial__60: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_optional_Loud_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_Loud__false_,
}
impl std_optional_Loud_ {
    pub fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std_optional_Loud_>>) {
        let other = other.const_cast();
        std_cpp2rust_optional_storage_Loud__false_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        if { (*other.upgrade().deref()).__base.has_value_ } {
            {
                std_optional_Loud_::construct_36_const_struct_Loud_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        (anon_59::value_(field_ptr!(field_ptr!(other, __base), anon_59))).clone(),
                    ),
                )
            };
        }
    }
    pub fn operator_assign_11(
        this: LvalueRef<Self>,
        mut _a0: std_nullopt_t,
    ) -> LvalueRef<std_optional_Loud_> {
        let this = this.as_pointer();
        {
            std_optional_Loud_::reset(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_optional_Loud_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (field!(field!(this, __base), has_value_).read())
            && ({ (*other.upgrade().deref()).__base.has_value_ })
        {
            swap(
                ((anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59))).clone())
                    .bind_lvalue(),
                ((anon_59::value_(field_ptr!(field_ptr!(other, __base), anon_59))).clone())
                    .bind_lvalue(),
            );
        } else if field!(field!(this, __base), has_value_).read() {
            {
                std_optional_Loud_::construct_36_struct_Loud(
                    LvalueRef::bind((other).clone()),
                    RvalueRef::bind(
                        (anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59))).clone(),
                    ),
                )
            };
            {
                std_optional_Loud_::reset(LvalueRef::bind(this.clone()))
            };
        } else if { (*other.upgrade().deref()).__base.has_value_ } {
            {
                std_optional_Loud_::construct_36_struct_Loud(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(
                        (anon_59::value_(field_ptr!(field_ptr!(other, __base), anon_59))).clone(),
                    ),
                )
            };
            {
                std_optional_Loud_::reset(LvalueRef::bind((other).clone()))
            };
        }
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
            {
                <Loud as Destructible>::destroy(LvalueRef::bind(
                    (anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59))).clone(),
                ))
            };
        }
    }
    pub fn operator_arrow_23(this: LvalueRef<Self>) -> Ptr<Loud> {
        let this = this.as_pointer();
        return (anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59))).clone();
    }
    pub fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Loud>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59))).clone(),
        );
    }
    pub fn operator_deref_26(this: RvalueRef<Self>) -> RvalueRef<Loud> {
        let this = this.as_pointer();
        return RvalueRef::bind(
            (anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn value_32(this: RvalueRef<Self>) -> RvalueRef<Loud> {
        let this = this.as_pointer();
        {
            std_optional_Loud_::check(LvalueRef::bind(this.clone()))
        };
        return RvalueRef::bind(
            (anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59))).clone(),
        );
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if !(field!(field!(this, __base), has_value_).read()) {
            {
                throwing___throw_bad_optional_access_37()
            };
        }
    }
    pub fn emplace_18_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<Loud> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            std_optional_Loud_::reset(LvalueRef::bind(this.clone()))
        };
        {
            std_optional_Loud_::construct_36_int(
                LvalueRef::bind(this.clone()),
                RvalueRef::bind((args).clone()),
            )
        };
        return LvalueRef::bind(
            (anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59))).clone(),
        );
    }
    pub fn value_or_34_int(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Loud>,
        other: RvalueRef<i32>,
    ) {
        let this = this.const_cast();
        let other = other.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            Loud::constructor_2(
                __return.clone(),
                LvalueRef::bind(
                    (anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59))).clone(),
                ),
            );
            return;
        }
        Loud::constructor_1(__return.clone(), other.read());
        return;
    }
    fn construct_36_const_struct_Loud_ref(this: LvalueRef<Self>, args: LvalueRef<Const<Loud>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_25(
                LvalueRef::bind(
                    (anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
    fn construct_36_struct_Loud(this: LvalueRef<Self>, args: RvalueRef<Loud>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_27(
                LvalueRef::bind(
                    (anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
    fn construct_36_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_29(
                LvalueRef::bind(
                    (anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
impl CopyAssignable for std_optional_Loud_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_optional_Loud_>>,
    ) -> LvalueRef<std_optional_Loud_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if !({ (*other.upgrade().deref()).__base.has_value_ }) {
            {
                std_optional_Loud_::reset(LvalueRef::bind(this.clone()))
            };
        } else if field!(field!(this, __base), has_value_).read() {
            assign!(
                *anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59)) =
                    *anon_59::value_(field_ptr!(field_ptr!(other, __base), anon_59))
            );
        } else {
            {
                std_optional_Loud_::construct_36_const_struct_Loud_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        (anon_59::value_(field_ptr!(field_ptr!(other, __base), anon_59))).clone(),
                    ),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_optional_Loud_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_optional_Loud_>,
    ) -> LvalueRef<std_optional_Loud_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if !({ (*other.upgrade().deref()).__base.has_value_ }) {
            {
                std_optional_Loud_::reset(LvalueRef::bind(this.clone()))
            };
        } else if field!(field!(this, __base), has_value_).read() {
            assign!(
                *anon_59::value_(field_ptr!(field_ptr!(this, __base), anon_59)) = RvalueRef(
                    *anon_59::value_(field_ptr!(field_ptr!(other, __base), anon_59))
                )
            );
        } else {
            {
                std_optional_Loud_::construct_36_struct_Loud(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(
                        (anon_59::value_(field_ptr!(field_ptr!(other, __base), anon_59))).clone(),
                    ),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_6_1(
        this: Ptr<Self>,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_::constructor_2_1(field_ptr!(this, __base), in_place_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static trivial__63: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_optional_std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_,
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: RvalueRef<std_optional_std_unique_ptr_int__std_default_delete_int___>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        if { (*other.upgrade().deref()).__base.has_value_ } {
            {
                std_optional_std_unique_ptr_int__std_default_delete_int___::construct_36_class_std_unique_ptr_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (anon_62::value_(field_ptr!(field_ptr!(other , __base) , anon_62) ) ).clone() ) , )
            };
        }
    }
    pub fn operator_deref_25(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_62::value_(field_ptr!(field_ptr!(this, __base), anon_62))).clone(),
        );
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    fn construct_36_class_std_unique_ptr_int_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_31(
                LvalueRef::bind(
                    (anon_62::value_(field_ptr!(field_ptr!(this, __base), anon_62))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
impl std_optional_std_vector_int__std_allocator_int___ {
    pub fn constructor_10_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        list: ParameterObject<CxxInitializerList<i32>>,
    ) {
        let list = list.as_pointer();
        std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_1.with(|rc| *rc.borrow()),
            LvalueRef::bind((list).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static trivial__66: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[byte_size(32)]
pub struct std_optional_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_,
}
impl std_optional_std_vector_int__std_allocator_int___ {
    pub fn operator_arrow_23(this: LvalueRef<Self>) -> Ptr<CxxVector<i32>> {
        let this = this.as_pointer();
        return (anon_65::value_(field_ptr!(field_ptr!(this, __base), anon_65))).clone();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_true_ {}
impl std_cpp2rust_optional_unusable_true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_false_ {}
impl std_cpp2rust_optional_unusable_false_ {}
thread_local!(
    pub static cpp2rust_is_trivial_optional_36: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_40: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_43: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_46: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_49: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_52: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_55: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_58: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_61: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_64: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_67: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_34).write({
            let __u: Value<anon_34> =
                Rc::new(RefCell::new(<anon_34 as ZeroInitialization>::zero_init()));
            anon_34::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_34 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_34 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_34: anon_34,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_34).write({
            let __u: Value<anon_34> =
                Rc::new(RefCell::new(<anon_34 as ZeroInitialization>::zero_init()));
            anon_34::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_38 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_38 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_cpp2rust_optional_storage_long__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_38: anon_38,
    #[offset(8)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_long__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_38).write({
            let __u: Value<anon_38> =
                Rc::new(RefCell::new(<anon_38 as ZeroInitialization>::zero_init()));
            anon_38::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_double__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        field!(this, anon_41).write({
            let __u: Value<anon_41> =
                Rc::new(RefCell::new(<anon_41 as ZeroInitialization>::zero_init()));
            anon_41::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_41 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_41 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_cpp2rust_optional_storage_double__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_41: anon_41,
    #[offset(8)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_double__true_ {}
impl std_cpp2rust_optional_storage_std_optional_int___true_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: LvalueRef<std_optional_int_>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_44).write({
            let __u: Value<anon_44> =
                Rc::new(RefCell::new(<anon_44 as ZeroInitialization>::zero_init()));
            anon_44::value_(__u.as_pointer()).write((*args.upgrade().deref()).clone());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_44 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_44 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<std_optional_int_> {
        this.reinterpret_cast()
    }
}
impl Default for anon_44 {
    fn default() -> Self {
        <anon_44 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct std_cpp2rust_optional_storage_std_optional_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_44: anon_44,
    #[offset(8)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_optional_int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_44).write({
            let __u: Value<anon_44> =
                Rc::new(RefCell::new(<anon_44 as ZeroInitialization>::zero_init()));
            anon_44::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t , args: Ptr< i8 > , ) { field!(this, anon_47).write({ let __u: Value<anon_47> = Rc::new(RefCell::new(<anon_47 as ZeroInitialization>::zero_init())); anon_47::value_(__u.as_pointer()).write( {let mut __bytes = (args ).to_c_bytes(); __bytes.push(0); __bytes} ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_47)));
 } }); field!(this, has_value_).write(true ); } }
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2_3(this: Ptr<Self>, mut _a0: std_in_place_t , args_1: RvalueRef<i32 >, args_2: RvalueRef<i8 >, ) { let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); field!(this, anon_47).write(<anon_47 as ZeroInitialization>::zero_init()); { temporary!(__tmp_2: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_2 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))); throwing_basic_string_construct_123 ( anon_47::value_( field_ptr!(this, anon_47) ) ,   (  args_1.read()  ) as usize   ,  args_2.read()  , LvalueRef ::bind ( __tmp_2.as_pointer() ) , ) }   } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_47)));
 } }); field!(this, has_value_).write(true ); } }
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2_4(this: Ptr<Self>, mut _a0: std_in_place_t , args: LvalueRef<CxxInitializerList<i8> >, ) { let args = args.as_pointer(); field!(this, anon_47).write(<anon_47 as ZeroInitialization>::zero_init()); { temporary!(__tmp_3: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_4: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_3 = Rc::new(RefCell::new(( *args.upgrade().deref()  ).clone() ))); temporary!(__tmp_4 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))); basic_string_construct_124 ( anon_47::value_( field_ptr!(this, anon_47) ) , ParameterObject::bind(__tmp_3.as_pointer()) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , ) }   } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_47)));
 } }); field!(this, has_value_).write(true ); } }
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2_2(this: Ptr<Self>, mut _a0: std_in_place_t , args: RvalueRef<Vec<i8> >, ) { let args = args.as_pointer(); field!(this, anon_47).write({ let __u: Value<anon_47> = Rc::new(RefCell::new(<anon_47 as ZeroInitialization>::zero_init())); anon_47::value_(__u.as_pointer()).write( args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_47)));
 } }); field!(this, has_value_).write(true ); } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_47 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub value_: Vec<i8>,
}
impl anon_47 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_47 {
    fn default() -> Self {
        <anon_47 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(32)]
    pub anon_47: anon_47,
    #[offset(32)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, anon_47).write({ let __u: Value<anon_47> = Rc::new(RefCell::new(<anon_47 as ZeroInitialization>::zero_init())); anon_47::none_(__u.as_pointer()).write( 0_i8 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_47)));
 } }); field!(this, has_value_).write(false ); } }
impl Destructible for std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if field!(this , has_value_).read() { Destructible::destroy(ReferenceBinding::bind_lvalue((anon_47::value_(field_ptr!(this , anon_47) ) ).clone())) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_47)));
} }
impl std_cpp2rust_optional_storage_std_basic_string_view_char__std_char_traits_char____true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: Ptr<i8>) {
        field!(this, anon_50).write(<anon_50 as ZeroInitialization>::zero_init());
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            anon_50::value_(field_ptr!(this, anon_50)),
            (args).clone(),
        );
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(16)]
pub struct anon_50 {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    __bytes: Box<[u8]>,
}
impl anon_50 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<std_basic_string_view_char__std_char_traits_char__> {
        this.reinterpret_cast()
    }
}
impl Default for anon_50 {
    fn default() -> Self {
        <anon_50 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_cpp2rust_optional_storage_std_basic_string_view_char__std_char_traits_char____true_ {
    #[offset(0)]
    #[byte_size(16)]
    pub anon_50: anon_50,
    #[offset(16)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_view_char__std_char_traits_char____true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct anon_53 {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl anon_53 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<bool> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct std_cpp2rust_optional_storage_bool__true_ {
    #[offset(0)]
    #[byte_size(1)]
    pub anon_53: anon_53,
    #[offset(1)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_bool__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_53).write({
            let __u: Value<anon_53> =
                Rc::new(RefCell::new(<anon_53 as ZeroInitialization>::zero_init()));
            anon_53::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_FromOptional__true_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: LvalueRef<std_optional_int_>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_56).write(<anon_56 as ZeroInitialization>::zero_init());
        FromOptional::constructor_1(
            anon_56::value_(field_ptr!(this, anon_56)),
            LvalueRef::bind((args).clone()),
        );
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct anon_56 {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl anon_56 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<FromOptional> {
        this.reinterpret_cast()
    }
}
impl Default for anon_56 {
    fn default() -> Self {
        <anon_56 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct std_cpp2rust_optional_storage_FromOptional__true_ {
    #[offset(0)]
    #[byte_size(1)]
    pub anon_56: anon_56,
    #[offset(1)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_FromOptional__true_ {}
impl std_cpp2rust_optional_storage_Loud__false_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_59).write(<anon_59 as ZeroInitialization>::zero_init());
        Loud::constructor_1(anon_59::value_(field_ptr!(this, anon_59)), args.read());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_59)));
            }
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(4)]
pub struct anon_59 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(4)]
    pub value_: Loud,
}
impl anon_59 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Loud> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_59 {
    fn default() -> Self {
        <anon_59 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std_cpp2rust_optional_storage_Loud__false_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_59: anon_59,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_Loud__false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_59).write({
            let __u: Value<anon_59> =
                Rc::new(RefCell::new(<anon_59 as ZeroInitialization>::zero_init()));
            anon_59::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_59)));
            }
        });
        field!(this, has_value_).write(false);
    }
}
impl Destructible for std_cpp2rust_optional_storage_Loud__false_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            {
                <Loud as Destructible>::destroy(LvalueRef::bind(
                    (anon_59::value_(field_ptr!(this, anon_59))).clone(),
                ))
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_59)));
    }
}
impl std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_62).write(<anon_62 as ZeroInitialization>::zero_init());
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            anon_62::value_(field_ptr!(this, anon_62)),
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_62)));
            }
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(8)]
pub struct anon_62 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub value_: std_unique_ptr_int__std_default_delete_int__,
}
impl anon_62 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<std_unique_ptr_int__std_default_delete_int__> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_62 {
    fn default() -> Self {
        <anon_62 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_62: anon_62,
    #[offset(8)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_62).write({
            let __u: Value<anon_62> =
                Rc::new(RefCell::new(<anon_62 as ZeroInitialization>::zero_init()));
            anon_62::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_62)));
            }
        });
        field!(this, has_value_).write(false);
    }
}
impl Destructible
    for std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            {
                <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(
                    LvalueRef::bind((anon_62::value_(field_ptr!(this, anon_62))).clone()),
                )
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_62)));
    }
}
impl std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: LvalueRef<CxxInitializerList<i32>>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_65).write(<anon_65 as ZeroInitialization>::zero_init());
        CxxVector::construct(
            anon_65::value_(field_ptr!(this, anon_65)),
            (
                ((Rc::new(RefCell::new((*args.upgrade().deref()).clone()))).as_pointer())
                    .bind_parameter_object(),
            ),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_65)));
            }
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(24)]
pub struct anon_65 {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(24)]
    pub value_: CxxVector<i32>,
}
impl anon_65 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<CxxVector<i32>> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_65 {
    fn default() -> Self {
        <anon_65 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {
    #[offset(0)]
    #[byte_size(24)]
    pub anon_65: anon_65,
    #[offset(24)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {}
impl Destructible for std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_65::value_(field_ptr!(this, anon_65))).clone(),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_65)));
    }
}
impl std_optional_int_ {}
impl std_optional_long_ {}
impl std_optional_double_ {}
impl std_optional_std_optional_int__ {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_std_basic_string_view_char__std_char_traits_char___ {}
impl std_optional_bool_ {}
impl std_optional_FromOptional_ {}
impl std_optional_Loud_ {}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {}
impl std_optional_std_vector_int__std_allocator_int___ {}
pub fn operator_eq_125(
    a: LvalueRef<Const<std_optional_Loud_>>,
    b: LvalueRef<Const<std_optional_Loud_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_optional_Loud_::has_value(LvalueRef::bind((a).clone())) }) as i32 } == {
        ({ std_optional_Loud_::has_value(LvalueRef::bind((b).clone())) }) as i32
    }) && ((!({ std_optional_Loud_::has_value(LvalueRef::bind((a).clone())) }))
        || ({
            Loud::operator_eq(
                LvalueRef::bind(
                    ({ std_optional_Loud_::operator_deref_24(LvalueRef::bind((a).clone())) })
                        .const_cast(),
                ),
                LvalueRef::bind(
                    ({ std_optional_Loud_::operator_deref_24(LvalueRef::bind((b).clone())) })
                        .const_cast(),
                ),
            )
        }));
}
pub fn operator_eq_0(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) }) as i32 } == {
        ({ std_optional_int_::has_value(LvalueRef::bind((b).clone())) }) as i32
    }) && ((!({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) }))
        || ({
            ({ std_optional_int_::operator_deref_24(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read()
        } == {
            ({ std_optional_int_::operator_deref_24(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read()
        }));
}
pub fn operator_eq_126(a: LvalueRef<Const<std_optional_int_>>, mut _a1: std_nullopt_t) -> bool {
    let a = a.const_cast();
    return !({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) });
}
pub fn operator_eq_127(
    a: LvalueRef<
        Const<std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
    b: Ptr<i8>,
) -> bool {
    let a = a.const_cast();
    return (   { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((a ).clone()) , ) }   ) && ( match ((  { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_24 ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ,) { (__tmp_5,) => { (b ).with_c_str(|__s| ( *__tmp_5.upgrade().deref()  )[..( *__tmp_5.upgrade().deref()  ).len().saturating_sub(1)] == *__s) } } ) ;
}
pub fn operator_ne_128(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<std_optional_int_>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (!({ std_optional_int_::has_value(LvalueRef::bind((b).clone())) }))
        || ({ a.read() } != {
            ({ std_optional_int_::operator_deref_24(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read()
        });
}
pub fn operator_lt_129(a: LvalueRef<Const<std_optional_int_>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (!({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) }))
        || ({
            ({ std_optional_int_::operator_deref_24(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read()
        } < { b.read() });
}
pub fn operator_lt_130(a: LvalueRef<Const<std_optional_Loud_>>, b: LvalueRef<Const<Loud>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (!({ std_optional_Loud_::has_value(LvalueRef::bind((a).clone())) }))
        || (libcc2rs::is_lt({
            Loud::operator_cmp(
                LvalueRef::bind(
                    ({ std_optional_Loud_::operator_deref_24(LvalueRef::bind((a).clone())) })
                        .const_cast(),
                ),
                LvalueRef::bind((b).clone()),
            )
        }));
}
pub fn operator_lt_131(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<std_optional_int_>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ std_optional_int_::has_value(LvalueRef::bind((b).clone())) })
        && ({ a.read() } < {
            ({ std_optional_int_::operator_deref_24(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read()
        });
}
pub fn operator_gt_132(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<std_optional_int_>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (!({ std_optional_int_::has_value(LvalueRef::bind((b).clone())) }))
        || ({ a.read() } > {
            ({ std_optional_int_::operator_deref_24(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read()
        });
}
pub fn operator_ge_133(a: LvalueRef<Const<std_optional_int_>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) })
        && ({
            ({ std_optional_int_::operator_deref_24(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read()
        } >= { b.read() });
}
pub fn operator_cmp_134(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) })
        && ({ std_optional_int_::has_value(LvalueRef::bind((b).clone())) })
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ std_optional_int_::operator_deref_24(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read()),
            &(({ std_optional_int_::operator_deref_24(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read()),
        ));
    }
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) }) as i32),
        &(({ std_optional_int_::has_value(LvalueRef::bind((b).clone())) }) as i32),
    ));
}
pub fn operator_cmp_135(
    a: LvalueRef<Const<std_optional_double_>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> libcc2rs::PartialOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({ std_optional_double_::has_value(LvalueRef::bind((a).clone())) })
        && ({ std_optional_int_::has_value(LvalueRef::bind((b).clone())) })
    {
        return libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
            &(({ std_optional_double_::operator_deref_24(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read()),
            &((({ std_optional_int_::operator_deref_24(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read()) as f64),
        ));
    }
    return libcc2rs::PartialOrdering::from(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(({ std_optional_double_::has_value(LvalueRef::bind((a).clone())) }) as i32),
        &(({ std_optional_int_::has_value(LvalueRef::bind((b).clone())) }) as i32),
    )));
}
pub fn operator_cmp_136(
    a: LvalueRef<Const<std_optional_int_>>,
    mut _a1: std_nullopt_t,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) }) as i32),
        &(false as i32),
    ));
}
pub fn operator_cmp_137(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    if { std_optional_int_::has_value(LvalueRef::bind((a).clone())) } {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ std_optional_int_::operator_deref_24(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read()),
            &(b.read()),
        ));
    }
    return *libcc2rs::strong_ordering_less().upgrade().deref();
}
pub fn swap_138(a: LvalueRef<std_optional_Loud_>, b: LvalueRef<std_optional_Loud_>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        std_optional_Loud_::swap(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    };
}
pub fn make_optional_139(value: RvalueRef<i32>) -> std_optional_int_ {
    let value = value.as_pointer();
    return {
        let __v: Value<std_optional_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_optional_int_::constructor_6_1(__v.as_pointer(), RvalueRef::bind((value).clone()));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_optional_140(
    __return: Ptr<std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    args_0: RvalueRef<i32>,
    args_1: RvalueRef<i8>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_3(__return.clone(), in_place_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((args_0 ).clone() ), RvalueRef::bind((args_1 ).clone() )) ;
    return;
}
pub fn make_optional_141(
    __return: Ptr<std_optional_std_vector_int__std_allocator_int___>,
    list: ParameterObject<CxxInitializerList<i32>>,
) {
    let list = list.as_pointer();
    {
        temporary!(__tmp_6: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_optional_std_vector_int__std_allocator_int___::constructor_10_1(
            __return.clone(),
            in_place_1.with(|rc| *rc.borrow()),
            ParameterObject::bind(temporary!(
                __tmp_6 = Rc::new(RefCell::new((*list.upgrade().deref()).clone()))
            )),
        )
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_hash_int__void_ {}
impl std_cpp2rust_optional_hash_int__void_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        value: LvalueRef<Const<std_optional_int_>>,
    ) -> usize {
        let this = this.const_cast();
        let value = value.const_cast();
        return {
            temporary!(__tmp_7: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if { std_optional_int_::has_value(LvalueRef::bind((value).clone())) } {
                {
                    std_hash_int_::operator_call(
                        LvalueRef::bind(temporary!(
                            __tmp_7 = Rc::new(RefCell::new(<std_hash_int_>::default()))
                        )),
                        ({
                            std_optional_int_::operator_deref_24(LvalueRef::bind((value).clone()))
                        })
                        .const_cast()
                        .read(),
                    )
                }
            } else {
                -3333_i32 as usize
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_optional_int__ {}
impl std___cpp2rust_key_of_set_std_optional_int__ {
    pub fn key(value: LvalueRef<Const<std_optional_int_>>) -> LvalueRef<Const<std_optional_int_>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_optional_int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<std_optional_int_>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_optional_int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_optional_int_>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_optional_int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_optional_int_> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_5 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_optional_int__>::null() , __allocator_ : Ptr::<CxxAllocator<std_optional_int_>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_optional_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_optional_int___true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_optional_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_optional_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_optional_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_optional_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int____ { position : <std___cpp2rust_hash_iterator_std_optional_int___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        {
            std___cpp2rust_hash_link {
                next: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_optional_int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<std_optional_int_>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_hash_node_std_optional_int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<std_optional_int_>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_hash_node_std_optional_int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<std_optional_int_>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_std_optional_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(8)]
    pub value: std_optional_int_,
}
pub fn __cpp2rust_next_bucket_count_142(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_143.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_144.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize)
    {
        ({
            let __idx0 = (first) as usize;
            primes_144.with(|rc| rc.borrow()[__idx0])
        }) as usize
    } else {
        n | 1_usize
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_optional_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_optional_int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_optional_int_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_optional_int__>(offset_of_field!(
                    std___cpp2rust_hash_node_std_optional_int__,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_optional_int___true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_optional_int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_optional_int___true_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    type DifferenceType = isize;
    type ValueType = std_optional_int_;
    type Pointer = Ptr<std_optional_int_>;
    type Reference = LvalueRef<Const<std_optional_int_>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_optional_int___true_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
pub fn operator_eq_145(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_optional_int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_optional_int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_optional_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_optional_int___true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_optional_int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_optional_int___true_ {
    type DifferenceType = isize;
    type ValueType = std_optional_int_;
    type Pointer = Ptr<std_optional_int_>;
    type Reference = LvalueRef<Const<std_optional_int_>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_hash_link>,
    #[offset(8)]
    #[byte_size(8)]
    buckets_: Ptr<Ptr<std___cpp2rust_hash_link>>,
    #[offset(16)]
    bucket_count_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    max_load_factor_: f32,
    #[offset(40)]
    next_resize_: usize,
    #[offset(48)]
    #[byte_size(1)]
    hash_: std_hash_std_optional_int__,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_optional_int__,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_optional_int_>,
}
impl std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_optional_int_> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_optional_int__ >>, equal: LvalueRef<Const<std_equal_to_std_optional_int__ >>, allocator: LvalueRef<Const<CxxAllocator<std_optional_int_> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__insert_all_86_const_class_std_optional_int__ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_6 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_optional_int___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_optional_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_optional_int___true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_optional_int___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_optional_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_optional_int___true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_optional_int___true_>, Value<bool>) > , value: LvalueRef<Const<std_optional_int_ >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_cpp2rust_optional_hash_int__void_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , hash_) , __base) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_optional_int__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_optional_int__ > =   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__find_97_class_std_optional_int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_optional_int__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_optional_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_optional_int___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__new_83_const_class_std_optional_int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_optional_int_ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__count_96_class_std_optional_int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_optional_int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_optional_int___true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_8: Value<std___cpp2rust_hash_iterator_std_optional_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_8 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_145 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_8.as_pointer() ) , ) }   ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_optional_int___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__new_83_class_std_optional_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_optional_int___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_optional_int___true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_optional_int_ >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_optional_int__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_optional_int__>(offset_of_field!(std___cpp2rust_hash_node_std_optional_int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_optional_int__>(offset_of_field!(std___cpp2rust_hash_node_std_optional_int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_142 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_optional_int__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_optional_int___true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_optional_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_optional_int___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_optional_int___true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_optional_int__ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_cpp2rust_optional_hash_int__void_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , hash_) , __base) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_optional_int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_optional_int__ > =   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__find_97_class_std_optional_int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_optional_int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_optional_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_optional_int___true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
let __rhs = Ptr::alloc_array((0..( { checked_array_size_146 ( count , ) } ) ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ;
field!(this , buckets_) .write( __rhs ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_optional_int__>(offset_of_field!(std___cpp2rust_hash_node_std_optional_int__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_optional_int__ > =   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__new_83_class_std_optional_int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_optional_int__>(offset_of_field!(std___cpp2rust_hash_node_std_optional_int__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_optional_int__>(offset_of_field!(std___cpp2rust_hash_node_std_optional_int__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_83_const_class_std_optional_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_optional_int_ >>, ) -> Ptr< std___cpp2rust_hash_node_std_optional_int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_class_std_optional_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_optional_int_ >, ) -> Ptr< std___cpp2rust_hash_node_std_optional_int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_class_std_optional_int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_optional_int_ >, ) -> Ptr< std___cpp2rust_hash_node_std_optional_int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_86_const_class_std_optional_int__ptr ( this: LvalueRef<Self> , mut first : Ptr< std_optional_int_ > , mut last : Ptr< std_optional_int_ > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_optional_int___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __count_96_class_std_optional_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_optional_int_ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__find_97_class_std_optional_int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_cpp2rust_optional_hash_int__void_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , hash_) , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_std_optional_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { count . prefix_inc () ;
link = field!(link , next).cloned() ;
} return count ;
} fn __find_97_class_std_optional_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_optional_int_ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_optional_int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_optional_int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_optional_int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_optional_int__>(offset_of_field!(std___cpp2rust_hash_node_std_optional_int__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_optional_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_optional_int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_143: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_144: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    ])));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ , }
impl std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<std_optional_int_> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_optional_int__ >>, __a3: LvalueRef<Const<std_equal_to_std_optional_int__ >>, __a4: LvalueRef<Const<CxxAllocator<std_optional_int_> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(4)]
pub struct Loud {
    #[offset(0)]
    pub v: i32,
}
impl Loud {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, v).write(x);
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"ctor")))
                    });
                };
                {
                    let mut __tmp_9 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_9));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
            }
        };
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Loud>>) {
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read());
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"copy")))
                    });
                };
                {
                    let mut __tmp_10 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_10));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Loud>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read());
        field!(o, v).write(-1_i32);
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"move")))
                    });
                };
                {
                    let mut __tmp_11 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_11));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
            }
        };
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Loud>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(field!(this, v).read()), &(field!(_a0, v).read())),
                )));
            if !(libcc2rs::is_eq({ *cmp.borrow() })) {
                return *cmp.borrow();
            }
        }
        return *libcc2rs::strong_ordering_equal().upgrade().deref();
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Loud>>) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return { field!(this, v).read() } == { field!(_a0, v).read() };
    }
}
impl CopyAssignable for Loud {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Loud>>) -> LvalueRef<Loud> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read());
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"copy=")))
            });
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for Loud {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Loud>) -> LvalueRef<Loud> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read());
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"move=")))
            });
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for Loud {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('~' as i8));
                };
                {
                    let mut __tmp_12 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_12));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct FromOptional {
    #[offset(0)]
    pub some: bool,
}
impl FromOptional {
    pub fn constructor_1(this: Ptr<Self>, o: LvalueRef<Const<std_optional_int_>>) {
        let o = o.const_cast();
        field!(this, some).write({ std_optional_int_::to_bool(LvalueRef::bind((o).clone())) });
    }
}
thread_local!(
    pub static conv_147: Value<bool> = Rc::new(RefCell::new(false));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, std_optional_int_, |a| {
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_optional_int_::constructor_6_1(
            a.clone(),
            RvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(3)))),
        )
    });
    object!(b, std_optional_int_::constructor_1());
    object!(c, std_optional_int_, |c| {
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_optional_int_::constructor_6_1(
            c.clone(),
            RvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(5)))),
        )
    });
    object!(
        d,
        std_optional_long_::constructor_7_1(LvalueRef::bind(a.as_pointer()))
    );
    std_optional_long_::operator_assign_16_int_0(
        LvalueRef::bind(d.as_pointer()),
        LvalueRef::bind(c.as_pointer()),
    );
    std_optional_long_::operator_assign_16_int_0(
        LvalueRef::bind(d.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    {
        temporary!(__tmp_34: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        match (
                            match (
                                match (
                                    match (
                                        match (
                                            match (
                                                match (
                                                    match (
                                                        match (
                                                            {
                                                                let mut __tmp_27 = {
                                                                    {
                                                                        std_optional_int_::has_value(
                                                                            LvalueRef::bind(
                                                                                a.as_pointer(),
                                                                            ),
                                                                        )
                                                                    }
                                                                };
                                                                libcc2rs::cout().with_mut(
                                                                    |__v: &mut Stream| {
                                                                        __v.put(__tmp_27)
                                                                    },
                                                                );
                                                                libcc2rs::cout()
                                                            },
                                                            {
                                                                {
                                                                    std_optional_long_::has_value(
                                                                        LvalueRef::bind(
                                                                            d.as_pointer(),
                                                                        ),
                                                                    )
                                                                }
                                                            },
                                                        ) {
                                                            (__tmp_26, mut __tmp_28) => {
                                                                __tmp_26.with_mut(
                                                                    |__v: &mut Stream| {
                                                                        __v.put(__tmp_28)
                                                                    },
                                                                );
                                                                (__tmp_26).clone()
                                                            }
                                                        },
                                                        {
                                                            libcc2rs::is_lt({
                                                                operator_cmp_134(
                                                                    LvalueRef::bind(a.as_pointer()),
                                                                    LvalueRef::bind(c.as_pointer()),
                                                                )
                                                            })
                                                        },
                                                    ) {
                                                        (__tmp_25, mut __tmp_29) => {
                                                            __tmp_25.with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_29)
                                                                },
                                                            );
                                                            (__tmp_25).clone()
                                                        }
                                                    },
                                                    {
                                                        libcc2rs::is_gt({
                                                            operator_cmp_134(
                                                                LvalueRef::bind(a.as_pointer()),
                                                                LvalueRef::bind(c.as_pointer()),
                                                            )
                                                        })
                                                    },
                                                ) {
                                                    (__tmp_24, mut __tmp_30) => {
                                                        __tmp_24.with_mut(|__v: &mut Stream| {
                                                            __v.put(__tmp_30)
                                                        });
                                                        (__tmp_24).clone()
                                                    }
                                                },
                                                {
                                                    libcc2rs::is_lt({
                                                        operator_cmp_134(
                                                            LvalueRef::bind(b.as_pointer()),
                                                            LvalueRef::bind(a.as_pointer()),
                                                        )
                                                    })
                                                },
                                            ) {
                                                (__tmp_23, mut __tmp_31) => {
                                                    __tmp_23.with_mut(|__v: &mut Stream| {
                                                        __v.put(__tmp_31)
                                                    });
                                                    (__tmp_23).clone()
                                                }
                                            },
                                            {
                                                libcc2rs::is_lteq({
                                                    operator_cmp_134(
                                                        LvalueRef::bind(b.as_pointer()),
                                                        LvalueRef::bind(b.as_pointer()),
                                                    )
                                                })
                                            },
                                        ) {
                                            (__tmp_22, mut __tmp_32) => {
                                                __tmp_22
                                                    .with_mut(|__v: &mut Stream| __v.put(__tmp_32));
                                                (__tmp_22).clone()
                                            }
                                        },
                                        {
                                            {
                                                temporary!(__tmp_34 = Rc::new(RefCell::new(3)));
                                                operator_ge_133(
                                                    LvalueRef::bind(a.as_pointer()),
                                                    LvalueRef::bind(__tmp_34.as_pointer()),
                                                )
                                            }
                                        },
                                    ) {
                                        (__tmp_21, mut __tmp_33) => {
                                            __tmp_21.with_mut(|__v: &mut Stream| __v.put(__tmp_33));
                                            (__tmp_21).clone()
                                        }
                                    },
                                    {
                                        {
                                            temporary!(__tmp_36 = Rc::new(RefCell::new(3)));
                                            operator_ne_128(
                                                LvalueRef::bind(__tmp_36.as_pointer()),
                                                LvalueRef::bind(a.as_pointer()),
                                            )
                                        }
                                    },
                                ) {
                                    (__tmp_20, mut __tmp_35) => {
                                        __tmp_20.with_mut(|__v: &mut Stream| __v.put(__tmp_35));
                                        (__tmp_20).clone()
                                    }
                                },
                                {
                                    {
                                        temporary!(__tmp_38 = Rc::new(RefCell::new(4)));
                                        operator_gt_132(
                                            LvalueRef::bind(__tmp_38.as_pointer()),
                                            LvalueRef::bind(a.as_pointer()),
                                        )
                                    }
                                },
                            ) {
                                (__tmp_19, mut __tmp_37) => {
                                    __tmp_19.with_mut(|__v: &mut Stream| __v.put(__tmp_37));
                                    (__tmp_19).clone()
                                }
                            },
                            {
                                {
                                    operator_eq_126(
                                        LvalueRef::bind(b.as_pointer()),
                                        nullopt_33.with(|rc| *rc.borrow()),
                                    )
                                }
                            },
                        ) {
                            (__tmp_18, mut __tmp_39) => {
                                __tmp_18.with_mut(|__v: &mut Stream| __v.put(__tmp_39));
                                (__tmp_18).clone()
                            }
                        },
                        {
                            !({
                                operator_eq_126(
                                    LvalueRef::bind(a.as_pointer()),
                                    nullopt_33.with(|rc| *rc.borrow()),
                                )
                            })
                        },
                    ) {
                        (__tmp_17, mut __tmp_40) => {
                            __tmp_17.with_mut(|__v: &mut Stream| __v.put(__tmp_40));
                            (__tmp_17).clone()
                        }
                    },
                    {
                        {
                            temporary!(__tmp_42 = Rc::new(RefCell::new(0)));
                            operator_lt_129(
                                LvalueRef::bind(b.as_pointer()),
                                LvalueRef::bind(__tmp_42.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_16, mut __tmp_41) => {
                        __tmp_16.with_mut(|__v: &mut Stream| __v.put(__tmp_41));
                        (__tmp_16).clone()
                    }
                },
                {
                    {
                        temporary!(__tmp_44 = Rc::new(RefCell::new(0)));
                        operator_lt_131(
                            LvalueRef::bind(__tmp_44.as_pointer()),
                            LvalueRef::bind(b.as_pointer()),
                        )
                    }
                },
            ) {
                (__tmp_15, mut __tmp_43) => {
                    __tmp_15.with_mut(|__v: &mut Stream| __v.put(__tmp_43));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_50: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_54: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<std_optional_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        {
                            let mut __tmp_48 = {
                                libcc2rs::is_lt({
                                    operator_cmp_134(
                                        LvalueRef::bind(a.as_pointer()),
                                        LvalueRef::bind(c.as_pointer()),
                                    )
                                })
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_48));
                            libcc2rs::cout()
                        },
                        {
                            libcc2rs::is_eq({
                                temporary!(__tmp_50 = Rc::new(RefCell::new(3)));
                                operator_cmp_137(
                                    LvalueRef::bind(a.as_pointer()),
                                    LvalueRef::bind(__tmp_50.as_pointer()),
                                )
                            })
                        },
                    ) {
                        (__tmp_47, mut __tmp_49) => {
                            __tmp_47.with_mut(|__v: &mut Stream| __v.put(__tmp_49));
                            (__tmp_47).clone()
                        }
                    },
                    {
                        libcc2rs::is_gt({
                            operator_cmp_136(
                                LvalueRef::bind(a.as_pointer()),
                                nullopt_33.with(|rc| *rc.borrow()),
                            )
                        })
                    },
                ) {
                    (__tmp_46, mut __tmp_51) => {
                        __tmp_46.with_mut(|__v: &mut Stream| __v.put(__tmp_51));
                        (__tmp_46).clone()
                    }
                },
                {
                    libcc2rs::is_lt({
                        temporary!(
                            __tmp_53,
                            std_optional_double_::constructor_6_1(
                                __tmp_53.as_pointer(),
                                RvalueRef::bind(temporary!(
                                    __tmp_54 = Rc::new(RefCell::new(1.5_f64))
                                ))
                            )
                        );
                        operator_cmp_135(
                            LvalueRef::bind(__tmp_53.as_pointer()),
                            LvalueRef::bind(a.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_45, mut __tmp_52) => {
                    __tmp_45.with_mut(|__v: &mut Stream| __v.put(__tmp_52));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(
        n,
        std_optional_std_optional_int__::constructor_6_1(LvalueRef::bind(a.as_pointer()))
    );
    object!(m, std_optional_std_optional_int__::constructor_1());
    std_optional_std_optional_int__::operator_assign_15_class_std_optional_int__ref_0(
        LvalueRef::bind(n.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    match (
        match (
            {
                let mut __tmp_57 = {
                    { std_optional_std_optional_int__::has_value(LvalueRef::bind(n.as_pointer())) }
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_57));
                libcc2rs::cout()
            },
            {
                {
                    std_optional_int_::has_value(LvalueRef::bind({
                        std_optional_std_optional_int__::operator_arrow_23(LvalueRef::bind(
                            n.as_pointer(),
                        ))
                    }))
                }
            },
        ) {
            (__tmp_56, mut __tmp_58) => {
                __tmp_56.with_mut(|__v: &mut Stream| __v.put(__tmp_58));
                (__tmp_56).clone()
            }
        },
        { { std_optional_std_optional_int__::has_value(LvalueRef::bind(m.as_pointer())) } },
    ) {
        (__tmp_55, mut __tmp_59) => {
            __tmp_55.with_mut(|__v: &mut Stream| __v.put(__tmp_59));
        }
    };
    std_optional_std_optional_int__::operator_assign_11(
        LvalueRef::bind(m.as_pointer()),
        nullopt_33.with(|rc| *rc.borrow()),
    );
    {
        std_optional_std_optional_int__::emplace_18(LvalueRef::bind(m.as_pointer()))
    };
    {
        match (
            {
                let mut __tmp_61 = {
                    { std_optional_std_optional_int__::has_value(LvalueRef::bind(m.as_pointer())) }
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_61));
                libcc2rs::cout()
            },
            {
                {
                    std_optional_int_::has_value(LvalueRef::bind({
                        std_optional_std_optional_int__::operator_arrow_23(LvalueRef::bind(
                            m.as_pointer(),
                        ))
                    }))
                }
            },
        ) {
            (__tmp_60, mut __tmp_62) => {
                __tmp_60.with_mut(|__v: &mut Stream| __v.put(__tmp_62));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(s, std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(Ptr::<i8 >::from_string_literal(b"hi" ) ));
    object!(
        t,
        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |t| {
            temporary!(__tmp_63: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_64: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_3(t.clone(), in_place_1 .with(|rc| *rc.borrow()) , RvalueRef::bind(temporary!(__tmp_63 = Rc::new(RefCell::new(3 ))) ), RvalueRef::bind(temporary!(__tmp_64 = Rc::new(RefCell::new(  'x' as i8   ))) ))
        }
    );
    object!(
        u,
        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |u| {
            temporary!(__tmp_66: Value<Box<[ i8 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_65: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_4(u.clone(), in_place_1 .with(|rc| *rc.borrow()) , ParameterObject::bind(temporary!(__tmp_65 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_66 = Rc::new(RefCell::new(Box::<[_]>::from( [   'a' as i8   ,   'b' as i8   , ] ) ))).decay()  , 2) )))) )
        }
    );
    std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_15_const_char__ref_arr6arr_0 ( LvalueRef::bind(s .as_pointer() ) , Ptr::<i8 >::from_string_literal(b"there" ) , ) ;
    object!(
        sv,
        std_optional_std_basic_string_view_char__std_char_traits_char___::constructor_6_1(
            Ptr::<i8>::from_string_literal(b"view")
        )
    );
    object!(
        fromview,
        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |fromview| {
            temporary!(__tmp_68: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_67: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if {
                std_optional_std_basic_string_view_char__std_char_traits_char___::to_bool(
                    LvalueRef::bind(sv.as_pointer()),
                )
            } {
                std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_2(fromview.clone(), RvalueRef::bind(temporary!(__tmp_67,   { temporary!(__tmp_68 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))); basic_string_construct_149 ( __tmp_67.as_pointer() , LvalueRef ::bind ( (  { std_optional_std_basic_string_view_char__std_char_traits_char___ :: operator_deref_25 ( LvalueRef::bind(sv .as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( __tmp_68.as_pointer() ) , ) }   ) )) ;
            } else {
                std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(fromview.clone(), nullopt_33 .with(|rc| *rc.borrow()) ) ;
            }
        }
    );
    {
        match (
            match (
                match (
                    match (
                        match (
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes( &(*(  { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_25 ( LvalueRef::bind(s .as_pointer() ) , ) }   ).as_pointer().upgrade().deref())  )));
                                libcc2rs::cout()
                            },
                            {
                                ( *(  { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_25 ( LvalueRef::bind(t .as_pointer() ) , ) }   ).as_pointer().upgrade().deref()  ).clone()
                            },
                        ) {
                            (__tmp_73, mut __tmp_74) => {
                                __tmp_73.with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes(&__tmp_74))
                                });
                                (__tmp_73).clone()
                            }
                        },
                        {
                            ( *(  { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_25 ( LvalueRef::bind(u .as_pointer() ) , ) }   ).as_pointer().upgrade().deref()  ).clone()
                        },
                    ) {
                        (__tmp_72, mut __tmp_75) => {
                            __tmp_72
                                .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_75)));
                            (__tmp_72).clone()
                        }
                    },
                    {
                        ( *(  { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_25 ( LvalueRef::bind(fromview .as_pointer() ) , ) }   ).as_pointer().upgrade().deref()  ).clone()
                    },
                ) {
                    (__tmp_71, mut __tmp_76) => {
                        __tmp_71.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_76)));
                        (__tmp_71).clone()
                    }
                },
                {
                    {
                        operator_eq_127(
                            LvalueRef::bind(s.as_pointer()),
                            Ptr::<i8>::from_string_literal(b"there"),
                        )
                    }
                },
            ) {
                (__tmp_70, mut __tmp_77) => {
                    __tmp_70.with_mut(|__v: &mut Stream| __v.put(__tmp_77));
                    (__tmp_70).clone()
                }
            },
            {
                (  (  * ( { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_23 ( LvalueRef::bind(s .as_pointer() ) , ) } ) .upgrade().deref()   ).len() - 1  ) as u64
            },
        ) {
            (__tmp_69, mut __tmp_78) => {
                __tmp_69.with_mut(|__v: &mut Stream| __v.put(__tmp_78));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        ob,
        std_optional_bool_::constructor_7_1(LvalueRef::bind(a.as_pointer()))
    );
    {
        {
            let mut __tmp_79 = {
                ({ std_optional_bool_::operator_deref_25(LvalueRef::bind(ob.as_pointer())) })
                    .as_pointer()
                    .read()
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_79));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        fo,
        FromOptional::constructor_1(LvalueRef::bind(a.as_pointer()))
    );
    object!(
        of,
        std_optional_FromOptional_::constructor_6_1(LvalueRef::bind(b.as_pointer()))
    );
    {
        match (
            match (
                {
                    let mut __tmp_82 = { { (*fo.borrow()).some } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_82));
                    libcc2rs::cout()
                },
                { { std_optional_FromOptional_::has_value(LvalueRef::bind(of.as_pointer())) } },
            ) {
                (__tmp_81, mut __tmp_83) => {
                    __tmp_81.with_mut(|__v: &mut Stream| __v.put(__tmp_83));
                    (__tmp_81).clone()
                }
            },
            {
                field!(
                    {
                        std_optional_FromOptional_::operator_arrow_23(LvalueRef::bind(
                            of.as_pointer(),
                        ))
                    },
                    some
                )
                .read()
            },
        ) {
            (__tmp_80, mut __tmp_84) => {
                __tmp_80.with_mut(|__v: &mut Stream| __v.put(__tmp_84));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        object!(l, std_optional_Loud_, |l| {
            temporary!(__tmp_85: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_optional_Loud_::constructor_6_1(
                l.clone(),
                RvalueRef::bind(temporary!(__tmp_85 = Rc::new(RefCell::new(1)))),
            )
        });
        object!(
            k,
            std_optional_Loud_::constructor_4(LvalueRef::bind(l.as_pointer()))
        );
        assign!(k = RvalueRef(l));
        std_optional_Loud_::operator_assign_11(
            LvalueRef::bind(l.as_pointer()),
            nullopt_33.with(|rc| *rc.borrow()),
        );
        assign!(l = k);
        {
            temporary!(__tmp_89: Value<Loud > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                {
                    let mut __tmp_87 = {
                        {
                            operator_eq_125(
                                LvalueRef::bind(l.as_pointer()),
                                LvalueRef::bind(k.as_pointer()),
                            )
                        }
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_87));
                    libcc2rs::cout()
                },
                {
                    {
                        temporary!(__tmp_89, Loud::constructor_1(__tmp_89.as_pointer(), 9));
                        operator_lt_130(
                            LvalueRef::bind(l.as_pointer()),
                            LvalueRef::bind(__tmp_89.as_pointer()),
                        )
                    }
                },
            ) {
                (__tmp_86, mut __tmp_88) => {
                    __tmp_86.with_mut(|__v: &mut Stream| __v.put(__tmp_88));
                }
            }
        };
        {
            temporary!(__tmp_90: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_90 = Rc::new(RefCell::new(7)));
                std_optional_Loud_::emplace_18_int(
                    LvalueRef::bind(l.as_pointer()),
                    RvalueRef::bind(__tmp_90.as_pointer()),
                )
            }
        };
        {
            swap_138(
                LvalueRef::bind(l.as_pointer()),
                LvalueRef::bind(k.as_pointer()),
            )
        };
        match (
            {
                let mut __tmp_92 = {
                    field!(
                        { std_optional_Loud_::operator_arrow_23(LvalueRef::bind(l.as_pointer()),) },
                        v
                    )
                    .read()
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_92));
                libcc2rs::cout()
            },
            {
                field!(
                    { std_optional_Loud_::operator_arrow_23(LvalueRef::bind(k.as_pointer()),) },
                    v
                )
                .read()
            },
        ) {
            (__tmp_91, mut __tmp_93) => {
                __tmp_91.with_mut(|__v: &mut Stream| __v.put(__tmp_93));
            }
        };
        object!(
            w,
            Loud::constructor_3(RvalueRef::bind(
                ({ std_optional_Loud_::operator_deref_26(RvalueRef::bind(k.as_pointer()),) })
                    .as_pointer()
            ))
        );
        object!(
            x,
            Loud::constructor_3(RvalueRef::bind(
                ({ std_optional_Loud_::value_32(RvalueRef::bind(l.as_pointer()),) }).as_pointer()
            ))
        );
        object!(y, Loud, |y| {
            temporary!(__tmp_94: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_94 = Rc::new(RefCell::new(4)));
                std_optional_Loud_::value_or_34_int(
                    LvalueRef::bind(k.as_pointer()),
                    y.clone(),
                    RvalueRef::bind(__tmp_94.as_pointer()),
                )
            }
        });
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        };
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    object!(
        mut v,
        CxxVector<std_optional_std_unique_ptr_int__std_default_delete_int___>,
        |v| CxxVector::construct(v, ())
    );
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while (*i.borrow()) < 5 {
            'for_body: {
                {
                    temporary!(__tmp_96: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_95: Value<std_optional_std_unique_ptr_int__std_default_delete_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back( &mut v  , (temporary!(__tmp_95, std_optional_std_unique_ptr_int__std_default_delete_int___::constructor_6_1(__tmp_95.as_pointer(), RvalueRef::bind(temporary!(__tmp_96,   { make_unique_14 ( __tmp_96.as_pointer() , LvalueRef ::bind ( i .as_pointer() ) , ) }   ) )) )).bind_rvalue())
                };
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    CxxVector::emplace_back(&mut v, ());
    let mut sum: i32 = 0;
    {
        let __begin1: Value<
            RandomAccessIterator<std_optional_std_unique_ptr_int__std_default_delete_int___>,
        > = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<
            RandomAccessIterator<std_optional_std_unique_ptr_int__std_default_delete_int___>,
        > = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<std_optional_std_unique_ptr_int__std_default_delete_int___> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            sum += if {
                std_optional_std_unique_ptr_int__std_default_delete_int___::to_bool(
                    LvalueRef::bind((e).clone()),
                )
            } {
                (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((  { std_optional_std_unique_ptr_int__std_default_delete_int___ :: operator_deref_25 ( LvalueRef::bind((e ).clone()) , ) }   ).as_pointer() ) , ) }   ).as_pointer().read()
            } else {
                100
            };
        }
    }
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(sum));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    const _: () = assert!(
        true,
        "!std::is_copy_constructible_v<std::optional<std::unique_ptr<int>>>"
    );;
    const _: () = assert!(
        true,
        "std::is_copy_constructible_v<std::optional<std::string>>"
    );;
    const _: () = assert!(
        true,
        "!conv<std::optional<std::string>, std::optional<int>>"
    );;
    const _: () = assert!(
        true,
        "!std::is_constructible_v<std::optional<int>, std::string>"
    );;
    const _: () = assert!(
        true,
        "std::is_nothrow_move_constructible_v<std::optional<std::string>>"
    );;
    const _: () = assert!(true, "std::three_way_comparable<std::optional<int>>");;
    object!(h,  std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___  , |h| { temporary!(__tmp_98: Value<Box<[ std_optional_int_ ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_97: Value<CxxInitializerList<std_optional_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_99: Value<std_hash_std_optional_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_100: Value<std_equal_to_std_optional_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_101: Value<CxxAllocator<std_optional_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___::constructor_13(h.clone(), ParameterObject::bind(temporary!(__tmp_97 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_98 = Rc::new(RefCell::new(Box::<[_]>::from( [ ( *a.borrow()  ).clone() , ( *b.borrow()  ).clone() , ( *c.borrow()  ).clone() , ( *a.borrow()  ).clone() , ] ) ))).decay()  , 4) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_99 = Rc::new(RefCell::new(<std_hash_std_optional_int__ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_100 = Rc::new(RefCell::new(<std_equal_to_std_optional_int__ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_101 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        temporary!(__tmp_106: Value<std_optional_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_109: Value<std_hash_std_optional_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_110: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_104 = {
                            ({
                                std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::size ( LvalueRef::bind(field_ptr!(h .as_pointer() , __base) ) , )
                            }) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_104));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            let __object = field_ptr!(h.as_pointer(), __base);
                            temporary!(
                                __tmp_106,
                                std_optional_int_::constructor_2(
                                    __tmp_106.as_pointer(),
                                    nullopt_33.with(|rc| *rc.borrow())
                                )
                            );
                            std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::count ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_106.as_pointer() ) , )
                        }) as u64
                    },
                ) {
                    (__tmp_103, mut __tmp_105) => {
                        __tmp_103.with_mut(|__v: &mut Stream| __v.put(__tmp_105));
                        (__tmp_103).clone()
                    }
                },
                {
                    ({
                        std_cpp2rust_optional_hash_int__void_::operator_call(
                            LvalueRef::bind(
                                match temporary!(
                                    __tmp_109 = Rc::new(RefCell::new(
                                        <std_hash_std_optional_int__>::default()
                                    ))
                                ) {
                                    __tmp_108 => field_ptr!(__tmp_108, __base),
                                },
                            ),
                            LvalueRef::bind(a.as_pointer()),
                        )
                    }) == ({
                        std_hash_int_::operator_call(
                            LvalueRef::bind(temporary!(
                                __tmp_110 = Rc::new(RefCell::new(<std_hash_int_>::default()))
                            )),
                            3,
                        )
                    })
                },
            ) {
                (__tmp_102, mut __tmp_107) => {
                    __tmp_102.with_mut(|__v: &mut Stream| __v.put(__tmp_107));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["St19bad_optional_access"], || {
        {
            let mut __tmp_111 = {
                ({ std_optional_int_::value_31(LvalueRef::bind(b.as_pointer())) })
                    .as_pointer()
                    .read()
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_111));
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_bad_optional_access>>("St19bad_optional_access")
            {
                let e: Ptr<std_bad_optional_access> = (__thrown).clone();
                {
                    {
                        let mut __tmp_112 = {
                            { std_bad_optional_access::what_virtual(LvalueRef::bind((e).clone())) }
                        };
                        libcc2rs::cout()
                            .with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_112)));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(
        mk,
        std_optional_std_vector_int__std_allocator_int___,
        |mk| {
            temporary!(__tmp_114: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_113: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_113 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_114 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,]))))
                            .decay(),
                        3
                    )))
                );
                make_optional_141(mk.clone(), ParameterObject::bind(__tmp_113.as_pointer()))
            }
        }
    );
    {
        temporary!(__tmp_120: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_119: Value<std_optional_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_123: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_124: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_122: Value<std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_117 = {
                            ( (  * ( { std_optional_std_vector_int__std_allocator_int___ :: operator_arrow_23 ( LvalueRef::bind(mk .as_pointer() ) , ) } ) .upgrade().deref()   ).size() ) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_117));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std_optional_int_::value_32(RvalueRef::bind(temporary!(
                                __tmp_119 = Rc::new(RefCell::new({
                                    temporary!(__tmp_120 = Rc::new(RefCell::new(5)));
                                    make_optional_139(RvalueRef::bind(__tmp_120.as_pointer()))
                                }))
                            )))
                        })
                        .as_pointer()
                        .read()
                    },
                ) {
                    (__tmp_116, mut __tmp_118) => {
                        __tmp_116.with_mut(|__v: &mut Stream| __v.put(__tmp_118));
                        (__tmp_116).clone()
                    }
                },
                {
                    ( *(  { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::value_32 ( RvalueRef::bind(temporary!(__tmp_122,   { temporary!(__tmp_123 = Rc::new(RefCell::new(2 ))); temporary!(__tmp_124 = Rc::new(RefCell::new(  'z' as i8   ))); make_optional_140 ( __tmp_122.as_pointer() , RvalueRef ::bind ( __tmp_123.as_pointer() ) , RvalueRef ::bind ( __tmp_124.as_pointer() ) , ) }   )) , ) }   ).as_pointer().upgrade().deref()  ).clone()
                },
            ) {
                (__tmp_115, mut __tmp_121) => {
                    __tmp_115.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_121)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    0
}
pub fn raw_address_150(object: LvalueRef<i64>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_151(object: LvalueRef<std_optional_int_>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_152(object: LvalueRef<Vec<i8>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_153(object: LvalueRef<bool>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_154(object: LvalueRef<Loud>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_155(object: LvalueRef<std_unique_ptr_int__std_default_delete_int__>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_16(mut location: Ptr<i64>, args: LvalueRef<Const<i32>>) -> Ptr<i64> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_150(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<i64>();
            (__p.clone()).write((args.read()) as i64);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_18(
    mut location: Ptr<std_optional_int_>,
    args: LvalueRef<std_optional_int_>,
) -> Ptr<std_optional_int_> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_151(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std_optional_int_>();
            (__p.clone()).write((*args.upgrade().deref()).clone());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_20(mut location: Ptr<std_optional_int_>) -> Ptr<std_optional_int_> {
    {
        return {
            let __p = ({ raw_address_151(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std_optional_int_>();
            std_optional_int_::constructor_1(__p.clone());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_22(mut location: Ptr<Vec<i8>>, args: Ptr<i8>) -> Ptr<Vec<i8>> {
    {
        return {
            let __p = ({ raw_address_152(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({
                let mut __bytes = (args).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_24(mut location: Ptr<bool>, args: LvalueRef<Const<i32>>) -> Ptr<bool> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_153(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<bool>();
            (__p.clone()).write((args.read()) != 0);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_26(mut location: Ptr<Loud>, args: LvalueRef<Const<Loud>>) -> Ptr<Loud> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_154(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Loud>();
            Loud::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_28(mut location: Ptr<Loud>, args: RvalueRef<Loud>) -> Ptr<Loud> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_154(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Loud>();
            Loud::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_30(mut location: Ptr<Loud>, args: RvalueRef<i32>) -> Ptr<Loud> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_154(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Loud>();
            Loud::constructor_1(__p.clone(), args.read());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_32(
    mut location: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> Ptr<std_unique_ptr_int__std_default_delete_int__> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_155(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std_unique_ptr_int__std_default_delete_int__>();
            std_unique_ptr_int__std_default_delete_int__::constructor_6(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn throwing_allocator_allocate_156(
    self_: LvalueRef<CxxAllocator<std_optional_std_unique_ptr_int__std_default_delete_int___>>,
    mut n: usize,
) -> Ptr<std_optional_std_unique_ptr_int__std_default_delete_int___> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(16usize as u64) as usize) {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
                std_bad_array_new_length::constructor_1(__p.clone());
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
    if n > (((1_usize << 47) as u64).wrapping_div(16usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_157()
        };
    }
    return <CxxAllocator<std_optional_std_unique_ptr_int__std_default_delete_int___ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn throwing_allocator_allocate_158(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
        as usize)
    {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
                std_bad_array_new_length::constructor_1(__p.clone());
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_157()
        };
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing___throw_length_error_159(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_length_error as ZeroInitialization>::zero_init());
            std_length_error::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::length_error",
        [
            ("St12length_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_out_of_range_160(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
            std_out_of_range::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::out_of_range",
        [
            ("St12out_of_range", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_alloc_157() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_alloc as ZeroInitialization>::zero_init());
            std_bad_alloc::constructor_1(__p.clone());
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_array_new_length_161() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
            std_bad_array_new_length::constructor_1(__p.clone());
            __p
        },
        "std::bad_array_new_length",
        [
            ("St20bad_array_new_length", |__p| Box::new(__p)),
            ("St9bad_alloc", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn checked_array_size_146(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_161()
        };
    }
    if ((n as u64).wrapping_mul(8usize as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_157()
        };
    }
    return n;
}
pub fn throwing___throw_bad_optional_access_37() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_optional_access as ZeroInitialization>::zero_init());
            std_bad_optional_access::constructor_1(__p.clone());
            __p
        },
        "std::bad_optional_access",
        [
            ("St19bad_optional_access", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn basic_string_construct_124(
    __return: Ptr<Vec<i8>>,
    list: ParameterObject<CxxInitializerList<i8>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let list = list.as_pointer();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_125 = { { (*list.upgrade().deref()).begin() } };
        let mut __tmp_126 = { (*list.upgrade().deref()).size() };
        let mut __v = Vec::with_capacity((__tmp_126) + 1);
        (__tmp_125).with_slice(__tmp_126, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_construct_149(
    __return: Ptr<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let view = view.const_cast();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_127 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_128 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __v = Vec::with_capacity((__tmp_128) + 1);
        (__tmp_127).with_slice(__tmp_128, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn char_traits_eq_12(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn check_memory_of_string_162(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i8>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_157()
        };
    }
}
pub fn throwing_basic_string_construct_123(
    __return: Ptr<Vec<i8>>,
    mut n: usize,
    mut c: i8,
    allocator: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let allocator = allocator.const_cast();
    if n >= ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i8>() as u64)
        as usize)
    {
        {
            throwing___throw_length_error_159(Ptr::<i8>::from_string_literal(
                b"basic_string::_M_create",
            ))
        };
    }
    ({ check_memory_of_string_162(n) });
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (), OrphanRuleMarker>
    for std_optional_std_unique_ptr_int__std_default_delete_int___
{
    fn emplace_construct(a: LvalueRef<CxxAllocator<Self>>, p: Ptr<Self>, __args: ()) {
        let () = __args;
        let a = a.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            std_optional_std_unique_ptr_int__std_default_delete_int___::constructor_1(__p.clone());
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Loud {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Loud::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    type IndirectionResult = LvalueRef<Const<std_optional_int_>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_optional_int_>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_optional_int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_optional_int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_optional_int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_optional_std_unique_ptr_int__std_default_delete_int___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_optional_std_unique_ptr_int__std_default_delete_int___::constructor_5(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl CopyAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_optional_std_unique_ptr_int__std_default_delete_int___ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_unique_ptr_int__std_default_delete_int___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_optional_std_vector_int__std_allocator_int___ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_vector_int__std_allocator_int___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_optional_std_vector_int__std_allocator_int___ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_vector_int__std_allocator_int___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_1.with(|_| ());
    let _ = nullopt_33.with(|_| ());
    let _ = trivial__35.with(|_| ());
    let _ = trivial__39.with(|_| ());
    let _ = trivial__42.with(|_| ());
    let _ = trivial__45.with(|_| ());
    let _ = trivial__48.with(|_| ());
    let _ = trivial__51.with(|_| ());
    let _ = trivial__54.with(|_| ());
    let _ = trivial__57.with(|_| ());
    let _ = trivial__60.with(|_| ());
    let _ = trivial__63.with(|_| ());
    let _ = trivial__66.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_36.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_40.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_43.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_46.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_49.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_52.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_55.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_58.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_61.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_64.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_67.with(|_| ());
    let _ = conv_147.with(|_| ());
}
