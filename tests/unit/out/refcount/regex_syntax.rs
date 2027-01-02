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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, name_).cloned();
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0;
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: Ptr<i8> = field!(this, name_).cloned();
            'loop_: while ((c.read()) as i32) != 0 {
                'for_body: {
                    hash = (({ hash } ^ { ((c.read()) as u8) as usize }) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0;
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0;
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = field!(this, name_).cloned();
        let mut b: Ptr<i8> = field!(other, name_).cloned();
        'loop_: while (((a.read()) as i32) != 0) && ({ (a.read()) as i32 } == { (b.read()) as i32 })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return { ((a.read()) as u8) as i32 } - { ((b.read()) as u8) as i32 };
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn __cpp2rust_copied_0(
    __return: Ptr<CxxAllocator<i32>>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_replaces_allocator_1(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_2(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i32>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_2(
        this: Ptr<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
thread_local!(
    pub static npos_4: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_eq_5(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, size_).read() } == { field!(b, size_).read() })
        && (({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_147(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        }) == 0);
}
pub fn operator_le_6(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_147(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) <= 0;
}
pub type anon_7 = usize;
pub const anon_7___local: anon_7 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i32,
    #[offset(28)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_0: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_0,   { __cpp2rust_copied_0 ( __tmp_0.as_pointer() , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ) ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , )
                },
                field!(other, size_).read(),
            )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                n,
            )
        };
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        mut n: usize,
        mut c: i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                n,
                c,
            )
        };
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_7___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_7___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i32> = {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        };
    }
    pub fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(if this == (other) {
            (this).clone()
        } else {
            (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer()
        });
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this.clone()) , 0_usize , field!(this , size_).read() , chars , n , ) }   ).as_pointer() ) ;
    }
    pub fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        };
        n = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_).cloned().offset((pos) as isize),
                    field!(this, data_)
                        .cloned()
                        .offset((pos) as isize)
                        .offset((n) as isize),
                    ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_sub ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i32>,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        };
        n = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if chars_n == 0_usize {
            return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase ( LvalueRef::bind(this.clone()) , pos , n , ) }   ).as_pointer() ) ;
        }
        let mut size: usize = ((field!(this, size_).read()).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if size > field!(this, capacity_).read() {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            }
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (replaced).clone(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , )
                },
                pos,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy ( replaced . offset ( ( pos ) as isize ) . offset ( ( chars_n ) as isize ) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( field!(this , size_).read() ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                size,
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__compare(
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , )
                },
                field!(other, size_).read(),
            )
        };
    }
    fn __copy(mut to: Ptr<i32>, mut from: Ptr<i32>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __compare(mut a: Ptr<i32>, mut a_n: usize, mut b: Ptr<i32>, mut b_n: usize) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < a_n) && (i < b_n) {
                'for_body: {
                    if {
                        char_traits_lt_8(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_8(
                            LvalueRef::bind(b.offset((i) as isize)),
                            LvalueRef::bind(a.offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if a_n < b_n {
            -1_i32
        } else {
            if a_n > b_n { 1 } else { 0 }
        };
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            {
                throwing___throw_out_of_range_9((what).clone())
            };
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if n < (field!(this, size_).read()).wrapping_sub(pos) {
            n
        } else {
            (field!(this, size_).read()).wrapping_sub(pos)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_i32);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..({ checked_array_size_10((n).wrapping_add(1_usize)) }))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            {
                throwing___throw_length_error_11(Ptr::<i8>::from_string_literal(
                    b"basic_string::_M_create",
                ))
            };
        }
        return if (n < (2_usize).wrapping_mul({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this.clone()),
            )
        })) && (n > (anon_7___local as usize))
        {
            ( 2_usize ) . wrapping_mul (   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i32> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   ( first .read() ) as i32   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
    pub fn append_61_const_wchar_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   first .read()   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_1(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind(this.clone()) , )
                };
            }
            ({
                __cpp2rust_copy_allocator_2(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_72 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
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
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_runtime_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_runtime_error {
    fn delete_virtual(__p: Ptr<std_runtime_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
impl Destructible for std_runtime_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut p: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__>,
    ) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(  { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::__new_block_39_struct_std___cpp2rust_regex_automaton_class_std_regex_traits_char___ ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::__share_this_43_struct_std___cpp2rust_regex_automaton_class_std_regex_traits_char___ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_)
            .write(Ptr::<std___cpp2rust_regex_automaton_std_regex_traits_char__>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_char__> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned());
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, pointer_).cloned()).is_null());
    }
    fn __new_block_39_struct_std___cpp2rust_regex_automaton_class_std_regex_traits_char___(
        mut p: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(72usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_struct_std___cpp2rust_regex_automaton_class_std_regex_traits_char____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_std___cpp2rust_regex_automaton_class_std_regex_traits_char___(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__>,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::__share_42_struct_std___cpp2rust_regex_automaton_class_std_regex_traits_char____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
        >,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_1: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(temporary!(__tmp_1, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(__tmp_1.as_pointer(), LvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_2: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(temporary!(__tmp_2, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(__tmp_2.as_pointer(), RvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    fn default() -> Self {
        {
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
                pointer_: Ptr::<std___cpp2rust_regex_automaton_std_regex_traits_char__>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    pub fn constructor_9(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<
            std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__,
        >::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, pointer_).cloned()).is_null());
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
        >,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_3: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::swap ( LvalueRef::bind(temporary!(__tmp_3, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_9(__tmp_3.as_pointer(), LvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_4: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::swap ( LvalueRef::bind(temporary!(__tmp_4, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_11(__tmp_4.as_pointer(), RvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct std___control_block {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___control_block_VTable>,
    #[offset(8)]
    pub uses: i64,
    #[offset(16)]
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___control_block>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___control_block>),
    pub __destroy: fn(Ptr<std___control_block>),
    pub dispose: fn(LvalueRef<std___control_block>),
    pub deleter: fn(LvalueRef<std___control_block>, LvalueRef<Const<std_type_info>>) -> AnyPtr,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().dispose;
        __f(this)
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().deleter;
        __f(this, __a0)
    }
}
impl std___control_block {
    fn delete_virtual(__p: Ptr<std___control_block>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(1_i64);
        field!(this, weak_uses).write(1_i64);
    }
    pub fn deleter(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_type_info>>) -> AnyPtr {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        return AnyPtr::default();
    }
    pub fn acquire(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            {
                let __p = field_ptr!(block, uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub fn acquire_used(mut block: Ptr<std___control_block>) -> bool {
        if (block).is_null() {
            return false;
        }
        let uses: Value<i64> = Rc::new(RefCell::new(::libcc2rs::atomic_load(field_ptr!(
            block, uses
        ))));
        'loop_: while (*uses.borrow()) != 0_i64 {
            if ::libcc2rs::atomic_compare_exchange(
                field_ptr!(block, uses),
                uses.as_pointer(),
                { (*uses.borrow()) + 1_i64 },
                |__a, __b| __a == __b,
            ) {
                return true;
            }
        }
        return false;
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            if {
                let __p = field_ptr!(block, uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_sub(__a)).1
            } == 0_i64
            {
                {
                    std___control_block::dispose_virtual(LvalueRef::bind((block).clone()))
                };
                {
                    std___control_block::release_weak((block).clone())
                };
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            {
                let __p = field_ptr!(block, weak_uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            if {
                let __p = field_ptr!(block, weak_uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_sub(__a)).1
            } == 0_i64
            {
                {
                    let __p = (block).clone();
                    if !__p.is_null() {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(field!(_a0, uses).read());
        field!(this, weak_uses).write(field!(_a0, weak_uses).read());
    }
}
impl Destructible for std___control_block {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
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
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__>,
}
impl std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
        >(
            c"St15__pointer_blockISt26__cpp2rust_regex_automatonISt12regex_traitsIcEEE"
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___>(offset_of_field!(std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___>(offset_of_field!(std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___>(offset_of_field!(std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___>(offset_of_field!(std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___, __base))), )
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<
            std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
        >,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    fn delete_virtual(
        __p: Ptr<std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    fn destroy_virtual(
        this: LvalueRef<
            std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut p: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__>,
    ) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {}
pub fn make_shared_13(
    __return: Ptr<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    args_0: RvalueRef<std_regex_constants_syntax_option_type>,
    args_1: LvalueRef<Const<std_regex_traits_char_>>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.const_cast();
    let mut p: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__> = {
        let __p = Ptr::alloc(<std___cpp2rust_regex_automaton_std_regex_traits_char__  as ZeroInitialization>::zero_init());
        std___cpp2rust_regex_automaton_std_regex_traits_char__::constructor_1(
            __p.clone(),
            args_0.read(),
            LvalueRef::bind((args_1).clone()),
        );
        __p
    };
    std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn operator_eq_14(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::to_bool(
            LvalueRef::bind((p).clone()),
        )
    });
}
pub fn operator_eq_15(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::to_bool(
            LvalueRef::bind((p).clone()),
        )
    });
}
pub fn operator_ne_16(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return {
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::to_bool(
            LvalueRef::bind((p).clone()),
        )
    };
}
pub type std_regex_constants_syntax_option_type = u32;
pub const std_regex_constants_syntax_option_type___cpp2rust_icase:
    std_regex_constants_syntax_option_type = 1;
pub const std_regex_constants_syntax_option_type___cpp2rust_nosubs:
    std_regex_constants_syntax_option_type = 2;
pub const std_regex_constants_syntax_option_type___cpp2rust_optimize:
    std_regex_constants_syntax_option_type = 4;
pub const std_regex_constants_syntax_option_type___cpp2rust_collate:
    std_regex_constants_syntax_option_type = 8;
pub const std_regex_constants_syntax_option_type___cpp2rust_ECMAScript:
    std_regex_constants_syntax_option_type = 16;
pub const std_regex_constants_syntax_option_type___cpp2rust_basic:
    std_regex_constants_syntax_option_type = 32;
pub const std_regex_constants_syntax_option_type___cpp2rust_extended:
    std_regex_constants_syntax_option_type = 64;
pub const std_regex_constants_syntax_option_type___cpp2rust_awk:
    std_regex_constants_syntax_option_type = 128;
pub const std_regex_constants_syntax_option_type___cpp2rust_grep:
    std_regex_constants_syntax_option_type = 256;
pub const std_regex_constants_syntax_option_type___cpp2rust_egrep:
    std_regex_constants_syntax_option_type = 512;
pub const std_regex_constants_syntax_option_type___cpp2rust_polynomial:
    std_regex_constants_syntax_option_type = 1024;
pub const std_regex_constants_syntax_option_type___cpp2rust_multiline:
    std_regex_constants_syntax_option_type = 2048;
thread_local!(
    pub static icase_17: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_icase,
    ));
);
thread_local!(
    pub static nosubs_18: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_nosubs,
    ));
);
thread_local!(
    pub static collate_19: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_collate,
    ));
);
thread_local!(
    pub static ECMAScript_20: Value<std_regex_constants_syntax_option_type> = Rc::new(
        RefCell::new(std_regex_constants_syntax_option_type___cpp2rust_ECMAScript),
    );
);
thread_local!(
    pub static basic_21: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_basic,
    ));
);
thread_local!(
    pub static extended_22: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_extended,
    ));
);
thread_local!(
    pub static awk_23: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_awk,
    ));
);
thread_local!(
    pub static grep_24: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_grep,
    ));
);
thread_local!(
    pub static egrep_25: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_egrep,
    ));
);
thread_local!(
    pub static multiline_26: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_multiline,
    ));
);
thread_local!(
    pub static __multiline_27: Value<std_regex_constants_syntax_option_type> = Rc::new(
        RefCell::new(std_regex_constants_syntax_option_type___cpp2rust_multiline),
    );
);
thread_local!(
    pub static __polynomial_28: Value<std_regex_constants_syntax_option_type> = Rc::new(
        RefCell::new(std_regex_constants_syntax_option_type___cpp2rust_polynomial),
    );
);
pub fn operator_bitand_29(
    mut a: std_regex_constants_syntax_option_type,
    mut b: std_regex_constants_syntax_option_type,
) -> std_regex_constants_syntax_option_type {
    return ((a as u32) & (b as u32)) as std_regex_constants_syntax_option_type;
}
pub fn operator_bitor_30(
    mut a: std_regex_constants_syntax_option_type,
    mut b: std_regex_constants_syntax_option_type,
) -> std_regex_constants_syntax_option_type {
    return ((a as u32) | (b as u32)) as std_regex_constants_syntax_option_type;
}
pub type std_regex_constants_match_flag_type = u32;
pub const std_regex_constants_match_flag_type___cpp2rust_default:
    std_regex_constants_match_flag_type = 0;
pub const std_regex_constants_match_flag_type___cpp2rust_not_bol:
    std_regex_constants_match_flag_type = 1;
pub const std_regex_constants_match_flag_type___cpp2rust_not_eol:
    std_regex_constants_match_flag_type = 2;
pub const std_regex_constants_match_flag_type___cpp2rust_not_bow:
    std_regex_constants_match_flag_type = 4;
pub const std_regex_constants_match_flag_type___cpp2rust_not_eow:
    std_regex_constants_match_flag_type = 8;
pub const std_regex_constants_match_flag_type___cpp2rust_any: std_regex_constants_match_flag_type =
    16;
pub const std_regex_constants_match_flag_type___cpp2rust_not_null:
    std_regex_constants_match_flag_type = 32;
pub const std_regex_constants_match_flag_type___cpp2rust_continuous:
    std_regex_constants_match_flag_type = 64;
pub const std_regex_constants_match_flag_type___cpp2rust_prev_avail:
    std_regex_constants_match_flag_type = 128;
pub const std_regex_constants_match_flag_type___cpp2rust_sed: std_regex_constants_match_flag_type =
    256;
pub const std_regex_constants_match_flag_type___cpp2rust_no_copy:
    std_regex_constants_match_flag_type = 512;
pub const std_regex_constants_match_flag_type___cpp2rust_first_only:
    std_regex_constants_match_flag_type = 1024;
thread_local!(
    pub static match_default_31: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_default),
    );
);
thread_local!(
    pub static match_not_bol_32: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_bol),
    );
);
thread_local!(
    pub static match_not_eol_33: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_eol),
    );
);
thread_local!(
    pub static match_not_bow_34: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_bow),
    );
);
thread_local!(
    pub static match_not_eow_35: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_eow),
    );
);
thread_local!(
    pub static match_not_null_36: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_null),
    );
);
thread_local!(
    pub static match_continuous_37: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_continuous),
    );
);
thread_local!(
    pub static match_prev_avail_38: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_prev_avail),
    );
);
thread_local!(
    pub static format_default_39: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_default),
    );
);
pub fn operator_bitand_40(
    mut a: std_regex_constants_match_flag_type,
    mut b: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return ((a as u32) & (b as u32)) as std_regex_constants_match_flag_type;
}
pub fn operator_bitor_41(
    mut a: std_regex_constants_match_flag_type,
    mut b: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return ((a as u32) | (b as u32)) as std_regex_constants_match_flag_type;
}
pub fn operator_bitnot_42(
    mut a: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return (!(a as u32)) as std_regex_constants_match_flag_type;
}
pub fn operator_bitand_assign_43(
    a: LvalueRef<std_regex_constants_match_flag_type>,
    mut b: std_regex_constants_match_flag_type,
) -> LvalueRef<std_regex_constants_match_flag_type> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitand_40(a.read(), b) } }, (a).clone()) {
            (__tmp_6, __tmp_5) => {
                __tmp_5.write(__tmp_6);
                __tmp_5
            }
        },
    );
}
pub fn operator_bitor_assign_44(
    a: LvalueRef<std_regex_constants_match_flag_type>,
    mut b: std_regex_constants_match_flag_type,
) -> LvalueRef<std_regex_constants_match_flag_type> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_41(a.read(), b) } }, (a).clone()) {
            (__tmp_8, __tmp_7) => {
                __tmp_7.write(__tmp_8);
                __tmp_7
            }
        },
    );
}
pub type std_regex_constants_error_type = u32;
pub const std_regex_constants_error_type___cpp2rust_error_collate: std_regex_constants_error_type =
    0;
pub const std_regex_constants_error_type___cpp2rust_error_ctype: std_regex_constants_error_type = 1;
pub const std_regex_constants_error_type___cpp2rust_error_escape: std_regex_constants_error_type =
    2;
pub const std_regex_constants_error_type___cpp2rust_error_backref: std_regex_constants_error_type =
    3;
pub const std_regex_constants_error_type___cpp2rust_error_brack: std_regex_constants_error_type = 4;
pub const std_regex_constants_error_type___cpp2rust_error_paren: std_regex_constants_error_type = 5;
pub const std_regex_constants_error_type___cpp2rust_error_brace: std_regex_constants_error_type = 6;
pub const std_regex_constants_error_type___cpp2rust_error_badbrace: std_regex_constants_error_type =
    7;
pub const std_regex_constants_error_type___cpp2rust_error_range: std_regex_constants_error_type = 8;
pub const std_regex_constants_error_type___cpp2rust_error_space: std_regex_constants_error_type = 9;
pub const std_regex_constants_error_type___cpp2rust_error_badrepeat:
    std_regex_constants_error_type = 10;
pub const std_regex_constants_error_type___cpp2rust_error_complexity:
    std_regex_constants_error_type = 11;
pub const std_regex_constants_error_type___cpp2rust_error_stack: std_regex_constants_error_type =
    12;
pub const std_regex_constants_error_type___cpp2rust_error_null: std_regex_constants_error_type = 13;
pub const std_regex_constants_error_type___cpp2rust_error_grammar: std_regex_constants_error_type =
    14;
thread_local!(
    pub static error_collate_45: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_collate,
    ));
);
thread_local!(
    pub static error_ctype_46: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_ctype,
    ));
);
thread_local!(
    pub static error_escape_47: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_escape,
    ));
);
thread_local!(
    pub static error_backref_48: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_backref,
    ));
);
thread_local!(
    pub static error_brack_49: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_brack,
    ));
);
thread_local!(
    pub static error_paren_50: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_paren,
    ));
);
thread_local!(
    pub static error_brace_51: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_brace,
    ));
);
thread_local!(
    pub static error_badbrace_52: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_badbrace,
    ));
);
thread_local!(
    pub static error_range_53: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_range,
    ));
);
thread_local!(
    pub static error_space_54: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_space,
    ));
);
thread_local!(
    pub static error_badrepeat_55: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_badrepeat,
    ));
);
thread_local!(
    pub static error_complexity_56: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_complexity,
    ));
);
thread_local!(
    pub static error_stack_57: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_stack,
    ));
);
pub fn __cpp2rust_regex_message_58(mut code: std_regex_constants_error_type) -> Ptr<i8> {
    'switch: {
        match { code as i32 } {
            __v if __v == ((0 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Invalid collating element in regular expression",
                );
            }
            __v if __v == ((1 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Invalid character class in regular expression",
                );
            }
            __v if __v == ((2 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(b"Invalid escape in regular expression");
            }
            __v if __v == ((3 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Invalid back reference in regular expression",
                );
            }
            __v if __v == ((4 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Mismatched \'[\' and \']\' in regular expression",
                );
            }
            __v if __v == ((5 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Mismatched \'(\' and \')\' in regular expression",
                );
            }
            __v if __v == ((6 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Mismatched \'{\' and \'}\' in regular expression",
                );
            }
            __v if __v == ((7 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Invalid range in \'{}\' in regular expression",
                );
            }
            __v if __v == ((8 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Invalid character range in regular expression",
                );
            }
            __v if __v == ((9 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Insufficient memory to compile regular expression",
                );
            }
            __v if __v == ((10 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Invalid \'?\', \'*\', or \'+\' in regular expression",
                );
            }
            __v if __v == ((11 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Complexity of regex match exceeded implementation limits",
                );
            }
            __v if __v == ((12 as std_regex_constants_error_type) as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Insufficient memory to determine regex match",
                );
            }
            __v if __v == (std_regex_constants_error_type___cpp2rust_error_null as i32) => {
                return Ptr::<i8>::from_string_literal(
                    b"Unexpected null character in regular expression",
                );
            }
            __v if __v == (std_regex_constants_error_type___cpp2rust_error_grammar as i32) => {
                return Ptr::<i8>::from_string_literal(b"Conflicting regex grammar options");
            }
            _ => {
                return Ptr::<i8>::from_string_literal(b"regex error");
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std_regex_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
    #[offset(40)]
    code_: std_regex_constants_error_type,
}
impl std_regex_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_regex_error>(c"St11regex_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_regex_error>(offset_of_field!(std_regex_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_regex_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_regex_error>(offset_of_field!(std_regex_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_regex_error>(offset_of_field!(std_regex_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
}
impl std_regex_error {
    fn delete_virtual(__p: Ptr<std_regex_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_regex_error {
    fn destroy_virtual(this: LvalueRef<std_regex_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_regex_error {
    pub fn constructor_1(this: Ptr<Self>, mut code: std_regex_constants_error_type) {
        std_runtime_error::constructor_2(field_ptr!(this, __base), {
            __cpp2rust_regex_message_58(code)
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_regex_error::__VTABLE_0));
        field!(this, code_).write(code);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut code: std_regex_constants_error_type,
        mut what: Ptr<i8>,
    ) {
        std_runtime_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_regex_error::__VTABLE_0));
        field!(this, code_).write(code);
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> std_regex_constants_error_type {
        let this = this.const_cast();
        return field!(this, code_).read();
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_regex_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_3(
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
            .write(VPtr::new(&std_regex_error::__VTABLE_0));
        field!(this, code_).write(field!(_a0, code_).read());
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_regex_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_4(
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
            .write(VPtr::new(&std_regex_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_ });
    }
}
thread_local!(
    pub static upper_59: Value<u32> = Rc::new(RefCell::new(1_u32));
);
thread_local!(
    pub static lower_60: Value<u32> = Rc::new(RefCell::new(2_u32));
);
thread_local!(
    pub static alpha_61: Value<u32> = Rc::new(RefCell::new(4_u32));
);
thread_local!(
    pub static digit_62: Value<u32> = Rc::new(RefCell::new(8_u32));
);
thread_local!(
    pub static xdigit_63: Value<u32> = Rc::new(RefCell::new(16_u32));
);
thread_local!(
    pub static space_64: Value<u32> = Rc::new(RefCell::new(32_u32));
);
thread_local!(
    pub static print_65: Value<u32> = Rc::new(RefCell::new(64_u32));
);
thread_local!(
    pub static graph_66: Value<u32> = Rc::new(RefCell::new(128_u32));
);
thread_local!(
    pub static cntrl_67: Value<u32> = Rc::new(RefCell::new(256_u32));
);
thread_local!(
    pub static punct_68: Value<u32> = Rc::new(RefCell::new(512_u32));
);
thread_local!(
    pub static alnum_69: Value<u32> = Rc::new(RefCell::new(1024_u32));
);
thread_local!(
    pub static blank_70: Value<u32> = Rc::new(RefCell::new(2048_u32));
);
thread_local!(
    pub static underscore_71: Value<u32> = Rc::new(RefCell::new(4096_u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_regex_ctype {}
impl std___cpp2rust_regex_ctype {
    pub fn is_1(mut c: i8, mut mask: u32) -> bool {
        let mut u: i32 = (c as u8) as i32;
        return (((mask & (1 as u32)) != 0_u32) && (libcc2rs::ctype::isupper(u) != 0))
            || (((mask & (2 as u32)) != 0_u32) && (libcc2rs::ctype::islower(u) != 0))
            || (((mask & (4 as u32)) != 0_u32) && (libcc2rs::ctype::isalpha(u) != 0))
            || (((mask & (8 as u32)) != 0_u32) && (libcc2rs::ctype::isdigit(u) != 0))
            || (((mask & (16 as u32)) != 0_u32) && (libcc2rs::ctype::isxdigit(u) != 0))
            || (((mask & (32 as u32)) != 0_u32) && (libcc2rs::ctype::isspace(u) != 0))
            || (((mask & (64 as u32)) != 0_u32) && (libcc2rs::ctype::isprint(u) != 0))
            || (((mask & (128 as u32)) != 0_u32) && (libcc2rs::ctype::isgraph(u) != 0))
            || (((mask & (256 as u32)) != 0_u32) && (libcc2rs::ctype::iscntrl(u) != 0))
            || (((mask & (512 as u32)) != 0_u32) && (libcc2rs::ctype::ispunct(u) != 0))
            || (((mask & (1024 as u32)) != 0_u32) && (libcc2rs::ctype::isalnum(u) != 0))
            || (((mask & (2048 as u32)) != 0_u32) && (libcc2rs::ctype::isblank(u) != 0))
            || (((mask & (4096 as u32)) != 0_u32) && ((c as i32) == (('_' as i8) as i32)));
    }
    pub fn is_2(mut c: i32, mut mask: u32) -> bool {
        return (c >= 0) && (c < 128) && ({ std___cpp2rust_regex_ctype::is_1(c as i8, mask) });
    }
    pub fn to_lower_3(mut c: i8) -> i8 {
        return (libcc2rs::ctype::tolower((c as u8) as i32)) as i8;
    }
    pub fn to_upper_4(mut c: i8) -> i8 {
        return ({
            let mut __tmp_9 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_9)) {
                ((__tmp_9) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_9
            }
        }) as i8;
    }
    pub fn to_lower_5(mut c: i32) -> i32 {
        return if (c >= 0) && (c < 128) {
            ({ std___cpp2rust_regex_ctype::to_lower_3(c as i8) }) as i32
        } else {
            c
        };
    }
    pub fn to_upper_6(mut c: i32) -> i32 {
        return if (c >= 0) && (c < 128) {
            ({ std___cpp2rust_regex_ctype::to_upper_4(c as i8) }) as i32
        } else {
            c
        };
    }
    pub fn narrow_7(mut c: i8, mut _a1: i8) -> i8 {
        return c;
    }
    pub fn narrow_8(mut c: i32, mut fallback: i8) -> i8 {
        return if (c >= 0) && (c < 128) {
            c as i8
        } else {
            fallback
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_regex_traits_char_ {}
impl std_regex_traits_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn translate(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return c;
    }
    pub fn translate_nocase(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return { std___cpp2rust_regex_ctype::to_lower_3(c) };
    }
    pub fn isctype(this: LvalueRef<Const<Self>>, mut c: i8, mut mask: u32) -> bool {
        let this = this.const_cast();
        return { std___cpp2rust_regex_ctype::is_1(c, mask) };
    }
    pub fn value(this: LvalueRef<Const<Self>>, mut c: i8, mut radix: i32) -> i32 {
        let this = this.const_cast();
        let mut digit: i32 = -1_i32;
        if ((c as i32) >= (('0' as i8) as i32)) && ((c as i32) <= (('9' as i8) as i32)) {
            digit = (c as i32) - (('0' as i8) as i32);
        } else if ((c as i32) >= (('a' as i8) as i32)) && ((c as i32) <= (('f' as i8) as i32)) {
            digit = ((c as i32) - (('a' as i8) as i32)) + 10;
        } else if ((c as i32) >= (('A' as i8) as i32)) && ((c as i32) <= (('F' as i8) as i32)) {
            digit = ((c as i32) - (('A' as i8) as i32)) + 10;
        }
        return if digit < radix { digit } else { -1_i32 };
    }
    pub fn transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        first: ParameterObject<RandomAccessIterator<i8>>,
        last: ParameterObject<RandomAccessIterator<i8>>,
    ) {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let this = this.const_cast();
        {
            temporary!(__tmp_10: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_11: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_10,
                    Constructor::construct(
                        __tmp_10.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_11,
                    Constructor::construct(
                        __tmp_11.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(__tmp_12 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_72(
                    __return.clone(),
                    ParameterObject::bind(__tmp_10.as_pointer()),
                    ParameterObject::bind(__tmp_11.as_pointer()),
                    LvalueRef::bind(__tmp_12.as_pointer()),
                )
            }
        };
        return;
    }
    pub fn transform_primary_6_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        first: ParameterObject<RandomAccessIterator<i8>>,
        last: ParameterObject<RandomAccessIterator<i8>>,
    ) {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let this = this.const_cast();
        let key: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_key = DestroyGuard::new(&key);
        'loop_: while NotEqualComparable::is_not_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                {
                    let mut __tmp_13 = {
                        {
                            std___cpp2rust_regex_ctype::to_lower_3(
                                (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                    .const_cast()
                                    .read(),
                            )
                        }
                    };
                    key.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_13);
                        (*__b0).push(0)
                    })
                };
            }
            PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        }
        __return.write((*key.borrow_mut()).take_chars());
        return;
    }
    pub fn transform_primary_6_const_char_ptr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) {
        let this = this.const_cast();
        let key: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_key = DestroyGuard::new(&key);
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    let mut __tmp_14 = { { std___cpp2rust_regex_ctype::to_lower_3(first.read()) } };
                    key.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_14);
                        (*__b0).push(0)
                    })
                };
            }
            first.prefix_inc();
        }
        __return.write((*key.borrow_mut()).take_chars());
        return;
    }
    pub fn lookup_collatename_7_const_char_ptr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) {
        let this = this.const_cast();
        let name: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_name = DestroyGuard::new(&name);
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    let mut __tmp_15 =
                        { { std___cpp2rust_regex_ctype::narrow_7(first.read(), '\0' as i8) } };
                    name.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_15);
                        (*__b0).push(0)
                    })
                };
            }
            first.prefix_inc();
        }
        if (((*name.borrow()).len() - 1) == 1_usize)
            && ({ std___cpp2rust_regex_ctype::is_1({ (*name.borrow())[0_usize] }, 4 as u32) })
        {
            __return.write(
                vec![{ (*name.borrow())[0_usize] } as i8; (1_usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            );
            return;
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < 65 {
                'for_body: {
                    if ({
                        let __idx0 = (i) as usize;
                        names_73.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .with_c_str(|__s| {
                        (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
                    }) {
                        __return.write(
                            vec![i as i8; (1_usize) as usize]
                                .iter()
                                .cloned()
                                .chain(std::iter::once(0))
                                .collect::<Vec<_>>(),
                        );
                        return;
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < 6 {
                'for_body: {
                    if ({
                        let __idx0 = (i) as usize;
                        more_names_74.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .with_c_str(|__s| {
                        (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
                    }) {
                        __return.write(
                            vec![((('[' as i8) as i32) + i) as i8; (1_usize) as usize]
                                .iter()
                                .cloned()
                                .chain(std::iter::once(0))
                                .collect::<Vec<_>>(),
                        );
                        return;
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < 5 {
                'for_body: {
                    if ({
                        let __idx0 = (i) as usize;
                        last_names_75.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .with_c_str(|__s| {
                        (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
                    }) {
                        __return.write(
                            vec![((('{' as i8) as i32) + i) as i8; (1_usize) as usize]
                                .iter()
                                .cloned()
                                .chain(std::iter::once(0))
                                .collect::<Vec<_>>(),
                        );
                        return;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write(vec![0]);
        return;
    }
    pub fn lookup_classname_8_const_char_ptr(
        this: LvalueRef<Const<Self>>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        mut nocase: bool,
    ) -> u32 {
        let this = this.const_cast();
        let name: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_name = DestroyGuard::new(&name);
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    let mut __tmp_16 = {
                        {
                            std___cpp2rust_regex_ctype::to_lower_3({
                                std___cpp2rust_regex_ctype::narrow_7(first.read(), '\0' as i8)
                            })
                        }
                    };
                    name.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_16);
                        (*__b0).push(0)
                    })
                };
            }
            first.prefix_inc();
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < 15 {
                'for_body: {
                    if ({
                        let __idx0 = (i) as usize;
                        names_76.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .with_c_str(|__s| {
                        (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
                    }) {
                        let mut mask: u32 = {
                            let __idx0 = (i) as usize;
                            masks_77.with(|rc| rc.borrow()[__idx0])
                        };
                        if (nocase) && ((mask == (2 as u32)) || (mask == (1 as u32))) {
                            return 4 as u32;
                        }
                        return mask;
                    }
                }
                i.prefix_inc();
            }
        }
        return 0_u32;
    }
}
impl Default for std_regex_traits_char_ {
    fn default() -> Self {
        { std_regex_traits_char_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_regex_traits_wchar_t_ {}
impl std_regex_traits_wchar_t_ {
    pub fn translate(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.const_cast();
        return c;
    }
    pub fn translate_nocase(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.const_cast();
        return { std___cpp2rust_regex_ctype::to_lower_5(c) };
    }
    pub fn isctype(this: LvalueRef<Const<Self>>, mut c: i32, mut mask: u32) -> bool {
        let this = this.const_cast();
        return { std___cpp2rust_regex_ctype::is_2(c, mask) };
    }
    pub fn transform_5_const_wchar_t_ptr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_17: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(__return.clone(), (first ).clone() , (last ).clone() , LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
        return;
    }
    pub fn transform_primary_6_const_wchar_t_ptr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) {
        let this = this.const_cast();
        let key: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> =
            __return.clone();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return.clone(),
        );
        let _returned_key = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind((key ).clone()) ,   { std___cpp2rust_regex_ctype::to_lower_5 (   first .read()   , ) }   , )
                };
            }
            first.prefix_inc();
        }
        _returned_key.release();
        return;
    }
    pub fn lookup_classname_8_const_wchar_t_ptr(
        this: LvalueRef<Const<Self>>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
        mut nocase: bool,
    ) -> u32 {
        let this = this.const_cast();
        let name: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_name = DestroyGuard::new(&name);
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    let mut __tmp_18 = {
                        {
                            std___cpp2rust_regex_ctype::to_lower_3({
                                std___cpp2rust_regex_ctype::narrow_8(first.read(), '\0' as i8)
                            })
                        }
                    };
                    name.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_18);
                        (*__b0).push(0)
                    })
                };
            }
            first.prefix_inc();
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < 15 {
                'for_body: {
                    if ({
                        let __idx0 = (i) as usize;
                        names_78.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .with_c_str(|__s| {
                        (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
                    }) {
                        let mut mask: u32 = {
                            let __idx0 = (i) as usize;
                            masks_79.with(|rc| rc.borrow()[__idx0])
                        };
                        if (nocase) && ((mask == (2 as u32)) || (mask == (1 as u32))) {
                            return 4 as u32;
                        }
                        return mask;
                    }
                }
                i.prefix_inc();
            }
        }
        return 0_u32;
    }
}
pub type std___cpp2rust_regex_opcode = i32;
pub const std___cpp2rust_regex_opcode_dummy: std___cpp2rust_regex_opcode = 0;
pub const std___cpp2rust_regex_opcode_alternative: std___cpp2rust_regex_opcode = 1;
pub const std___cpp2rust_regex_opcode_repeat: std___cpp2rust_regex_opcode = 2;
pub const std___cpp2rust_regex_opcode_backref: std___cpp2rust_regex_opcode = 3;
pub const std___cpp2rust_regex_opcode_line_begin: std___cpp2rust_regex_opcode = 4;
pub const std___cpp2rust_regex_opcode_line_end: std___cpp2rust_regex_opcode = 5;
pub const std___cpp2rust_regex_opcode_word_boundary: std___cpp2rust_regex_opcode = 6;
pub const std___cpp2rust_regex_opcode_lookahead: std___cpp2rust_regex_opcode = 7;
pub const std___cpp2rust_regex_opcode_subexpr_begin: std___cpp2rust_regex_opcode = 8;
pub const std___cpp2rust_regex_opcode_subexpr_end: std___cpp2rust_regex_opcode = 9;
pub const std___cpp2rust_regex_opcode_match: std___cpp2rust_regex_opcode = 10;
pub const std___cpp2rust_regex_opcode_accept: std___cpp2rust_regex_opcode = 11;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct std___cpp2rust_regex_state {
    #[offset(0)]
    #[byte_size(4)]
    pub opcode: std___cpp2rust_regex_opcode,
    #[offset(8)]
    pub next: i64,
    #[offset(16)]
    pub alt: i64,
    #[offset(24)]
    pub index: usize,
    #[offset(32)]
    pub negated: bool,
}
impl std___cpp2rust_regex_state {
    pub fn has_alt(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(this, opcode).read() == std___cpp2rust_regex_opcode_alternative)
            || (field!(this, opcode).read() == std___cpp2rust_regex_opcode_repeat)
            || (field!(this, opcode).read() == std___cpp2rust_regex_opcode_lookahead);
    }
}
pub type std___cpp2rust_regex_matcher_kind = i32;
pub const std___cpp2rust_regex_matcher_kind_character: std___cpp2rust_regex_matcher_kind = 0;
pub const std___cpp2rust_regex_matcher_kind_any_ecma: std___cpp2rust_regex_matcher_kind = 1;
pub const std___cpp2rust_regex_matcher_kind_any_posix: std___cpp2rust_regex_matcher_kind = 2;
pub const std___cpp2rust_regex_matcher_kind_bracket: std___cpp2rust_regex_matcher_kind = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(184)]
pub struct std___cpp2rust_regex_matcher_std_regex_traits_char__ {
    #[offset(0)]
    #[byte_size(4)]
    pub kind: std___cpp2rust_regex_matcher_kind,
    #[offset(4)]
    pub flags: std_regex_constants_syntax_option_type,
    #[offset(8)]
    pub character: i8,
    #[offset(9)]
    pub negated: bool,
    #[offset(16)]
    #[byte_size(24)]
    pub characters: CxxVector<i8>,
    #[offset(40)]
    #[byte_size(24)]
    pub range_firsts: CxxVector<i8>,
    #[offset(64)]
    #[byte_size(24)]
    pub range_lasts: CxxVector<i8>,
    #[offset(88)]
    #[byte_size(24)]
    pub equivalences: CxxVector<Vec<i8>>,
    #[offset(112)]
    pub classes: u32,
    #[offset(120)]
    #[byte_size(24)]
    pub negated_classes: CxxVector<u32>,
    #[offset(144)]
    #[byte_size(40)]
    pub cache: CxxVector<bool>,
}
impl std___cpp2rust_regex_matcher_std_regex_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut kind: std___cpp2rust_regex_matcher_kind,
        mut flags: std_regex_constants_syntax_option_type,
    ) {
        field!(this, kind).write(kind);
        field!(this, flags).write(flags);
        field!(this, character).write(0_i8);
        field!(this, negated).write(false);
        CxxVector::construct(field_ptr!(this, characters), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, characters)));
            }
        });
        CxxVector::construct(field_ptr!(this, range_firsts), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    range_firsts
                )));
            }
        });
        CxxVector::construct(field_ptr!(this, range_lasts), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, range_lasts)));
            }
        });
        CxxVector::construct(field_ptr!(this, equivalences), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    equivalences
                )));
            }
        });
        field!(this, classes).write(0_u32);
        CxxVector::construct(field_ptr!(this, negated_classes), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    negated_classes
                )));
            }
        });
        CxxVector::construct(field_ptr!(this, cache), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cache)));
            }
        });
    }
    pub fn translate(
        this: LvalueRef<Const<Self>>,
        mut c: i8,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> i8 {
        let this = this.const_cast();
        let traits = traits.const_cast();
        if (({
            operator_bitand_29(
                field!(this, flags).read(),
                1 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            return {
                std_regex_traits_char_::translate_nocase(LvalueRef::bind((traits).clone()), c)
            };
        }
        if (({
            operator_bitand_29(
                field!(this, flags).read(),
                8 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            return { std_regex_traits_char_::translate(LvalueRef::bind((traits).clone()), c) };
        }
        return c;
    }
    pub fn add_collating_element(
        this: LvalueRef<Self>,
        name: LvalueRef<Const<Vec<i8>>>,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
        symbol: LvalueRef<Vec<i8>>,
    ) {
        let this = this.as_pointer();
        let name = name.const_cast();
        let traits = traits.const_cast();
        let symbol = symbol.as_pointer();
        {
            temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                symbol.write(
                    (temporary!(__tmp_19, {
                        std_regex_traits_char_::lookup_collatename_7_const_char_ptr(
                            LvalueRef::bind((traits).clone()),
                            __tmp_19.as_pointer(),
                            name.decay(),
                            {
                                (name.decay())
                                    .offset(((*name.upgrade().deref()).len() - 1) as isize)
                            },
                        )
                    }))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                );
            }
        };
        if (*symbol.upgrade().deref()).len() <= 1 {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_2(
                        __p.clone(),
                        0 as std_regex_constants_error_type,
                        Ptr::<i8>::from_string_literal(b"Invalid collate element."),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        CxxVector::push_back((field_ptr!(this, characters)).bind_lvalue(), {
            std___cpp2rust_regex_matcher_std_regex_traits_char__::translate(
                LvalueRef::bind(this.clone()),
                index!(symbol, 0_usize).read(),
                LvalueRef::bind((traits).clone()),
            )
        });
    }
    pub fn add_equivalence_class(
        this: LvalueRef<Self>,
        name: LvalueRef<Const<Vec<i8>>>,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) {
        let this = this.as_pointer();
        let name = name.const_cast();
        let traits = traits.const_cast();
        object!(symbol, Vec<i8>, |symbol| ({
            std_regex_traits_char_::lookup_collatename_7_const_char_ptr(
                LvalueRef::bind((traits).clone()),
                symbol.clone(),
                name.decay(),
                { (name.decay()).offset(((*name.upgrade().deref()).len() - 1) as isize) },
            )
        }));
        if (*symbol.borrow()).len() <= 1 {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_2(
                        __p.clone(),
                        0 as std_regex_constants_error_type,
                        Ptr::<i8>::from_string_literal(b"Invalid equivalence class."),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        {
            temporary!(__tmp_20: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(
                (field_ptr!(this, equivalences)).bind_lvalue(),
                (temporary!(__tmp_20, {
                    std_regex_traits_char_::transform_primary_6_const_char_ptr(
                        LvalueRef::bind((traits).clone()),
                        __tmp_20.as_pointer(),
                        symbol.decay(),
                        { (symbol.decay()).offset(((*symbol.borrow()).len() - 1) as isize) },
                    )
                }))
                .bind_rvalue(),
            )
        };
    }
    pub fn add_class(
        this: LvalueRef<Self>,
        name: LvalueRef<Const<Vec<i8>>>,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
        mut negate: bool,
    ) {
        let this = this.as_pointer();
        let name = name.const_cast();
        let traits = traits.const_cast();
        let mut mask: u32 = {
            std_regex_traits_char_::lookup_classname_8_const_char_ptr(
                LvalueRef::bind((traits).clone()),
                name.decay(),
                { (name.decay()).offset(((*name.upgrade().deref()).len() - 1) as isize) },
                (({
                    operator_bitand_29(
                        field!(this, flags).read(),
                        1 as std_regex_constants_syntax_option_type,
                    )
                }) as u32)
                    != 0_u32,
            )
        };
        if mask == 0_u32 {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_2(
                        __p.clone(),
                        0 as std_regex_constants_error_type,
                        Ptr::<i8>::from_string_literal(b"Invalid character class."),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        if negate {
            CxxVector::push_back((field_ptr!(this, negated_classes)).bind_lvalue(), mask);
        } else {
            {
                field!(this, classes).with_mut(|__v| *__v = *__v | mask)
            };
        }
    }
    pub fn add_range(this: LvalueRef<Self>, mut first: i8, mut last: i8) {
        let this = this.as_pointer();
        if (first as i32) > (last as i32) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_2(
                        __p.clone(),
                        8 as std_regex_constants_error_type,
                        Ptr::<i8>::from_string_literal(b"Invalid range in bracket expression."),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        CxxVector::push_back((field_ptr!(this, range_firsts)).bind_lvalue(), first);
        CxxVector::push_back((field_ptr!(this, range_lasts)).bind_lvalue(), last);
    }
    pub fn in_range(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
        mut c: i8,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> bool {
        let this = this.const_cast();
        let traits = traits.const_cast();
        let mut first: i8 = ({ ((*this.upgrade().deref()).range_firsts).element(i) }).read();
        let mut last: i8 = ({ ((*this.upgrade().deref()).range_lasts).element(i) }).read();
        if (({
            operator_bitand_29(
                field!(this, flags).read(),
                1 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            let mut lower: i8 = { std___cpp2rust_regex_ctype::to_lower_3(c) };
            let mut upper: i8 = { std___cpp2rust_regex_ctype::to_upper_4(c) };
            return (((first as i32) <= (lower as i32)) && ((lower as i32) <= (last as i32)))
                || (((first as i32) <= (upper as i32)) && ((upper as i32) <= (last as i32)));
        }
        if (({
            operator_bitand_29(
                field!(this, flags).read(),
                8 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            let from: Value<Vec<i8>> = Rc::new(RefCell::new(
                vec![first; (1_usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            ));
            let _dtor_from = DestroyGuard::new(&from);
            let to: Value<Vec<i8>> = Rc::new(RefCell::new(
                vec![last; (1_usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            ));
            let _dtor_to = DestroyGuard::new(&to);
            let text: Value<Vec<i8>> = Rc::new(RefCell::new(
                vec![c; (1_usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            ));
            let _dtor_text = DestroyGuard::new(&text);
            object!(key, Vec<i8>, |key| {
                temporary!(__tmp_21: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_22: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_21 = Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                    );
                    temporary!(
                        __tmp_22 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                            (text.decay()).to_last()
                        )))
                    );
                    std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind((traits ).clone()) , key.clone() , ParameterObject::bind(__tmp_21.as_pointer()) , ParameterObject::bind(__tmp_22.as_pointer()) , )
                }
            });
            return {
                temporary!(__tmp_24: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_25: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_23: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_27: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_28: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ( ( *temporary!(__tmp_23,   { temporary!(__tmp_24 = Rc::new(RefCell::new(RandomAccessIterator::Vec( from .decay()  ) ))); temporary!(__tmp_25 = Rc::new(RefCell::new(RandomAccessIterator::Vec((from .decay() ).to_last()) ))); std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind((traits ).clone()) , __tmp_23.as_pointer() , ParameterObject::bind(__tmp_24.as_pointer()) , ParameterObject::bind(__tmp_25.as_pointer()) , ) }   ) .upgrade().deref()  ).compare_chars(( *key.borrow()  ).chars()).is_le() ) && ( ( *key.borrow()  ).compare_chars(( *temporary!(__tmp_26,   { temporary!(__tmp_27 = Rc::new(RefCell::new(RandomAccessIterator::Vec( to .decay()  ) ))); temporary!(__tmp_28 = Rc::new(RefCell::new(RandomAccessIterator::Vec((to .decay() ).to_last()) ))); std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind((traits ).clone()) , __tmp_26.as_pointer() , ParameterObject::bind(__tmp_27.as_pointer()) , ParameterObject::bind(__tmp_28.as_pointer()) , ) }   ) .upgrade().deref()  ).chars()).is_le() )
            };
        }
        return ((first as i32) <= (c as i32)) && ((c as i32) <= (last as i32));
    }
    pub fn in_bracket(
        this: LvalueRef<Const<Self>>,
        mut c: i8,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> bool {
        let this = this.const_cast();
        let traits = traits.const_cast();
        let mut translated: i8 = {
            std___cpp2rust_regex_matcher_std_regex_traits_char__::translate(
                LvalueRef::bind(this.clone()),
                c,
                LvalueRef::bind((traits).clone()),
            )
        };
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).characters).size() {
                'for_body: {
                    if ((({ ((*this.upgrade().deref()).characters).element(i) }).read()) as i32)
                        == (translated as i32)
                    {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).range_firsts).size() {
                'for_body: {
                    if {
                        std___cpp2rust_regex_matcher_std_regex_traits_char__::in_range(
                            LvalueRef::bind(this.clone()),
                            i,
                            c,
                            LvalueRef::bind((traits).clone()),
                        )
                    } {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        if {
            std_regex_traits_char_::isctype(
                LvalueRef::bind((traits).clone()),
                c,
                field!(this, classes).read(),
            )
        } {
            return true;
        }
        if !(((*this.upgrade().deref()).equivalences).empty()) {
            let text: Value<Vec<i8>> = Rc::new(RefCell::new(
                vec![c; (1_usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            ));
            let _dtor_text = DestroyGuard::new(&text);
            object!(key, Vec<i8>, |key| {
                temporary!(__tmp_29: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_30: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_29 = Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                    );
                    temporary!(
                        __tmp_30 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                            (text.decay()).to_last()
                        )))
                    );
                    std_regex_traits_char_::transform_primary_6_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind((traits ).clone()) , key.clone() , ParameterObject::bind(__tmp_29.as_pointer()) , ParameterObject::bind(__tmp_30.as_pointer()) , )
                }
            });
            {
                let mut i: usize = 0_usize;
                'loop_: while i < ((*this.upgrade().deref()).equivalences).size() {
                    'for_body: {
                        if (&(*({ ((*this.upgrade().deref()).equivalences).element(i) })
                            .upgrade()
                            .deref()))
                            == (&(*key.borrow()))
                        {
                            return true;
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).negated_classes).size() {
                'for_body: {
                    if !({
                        std_regex_traits_char_::isctype(
                            LvalueRef::bind((traits).clone()),
                            c,
                            ({ ((*this.upgrade().deref()).negated_classes).element(i) }).read(),
                        )
                    }) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    pub fn fill_cache(this: LvalueRef<Self>, traits: LvalueRef<Const<std_regex_traits_char_>>) {
        let this = this.as_pointer();
        let traits = traits.const_cast();
        {
            {
                let mut i: i32 = 0;
                'loop_: while i < 256 {
                    'for_body: {
                        CxxVector::push_back(
                            (field_ptr!(this, cache)).bind_lvalue(),
                            {
                                ({
                                    std___cpp2rust_regex_matcher_std_regex_traits_char__::in_bracket(
                                        LvalueRef::bind(this.clone()),
                                        i as i8,
                                        LvalueRef::bind((traits).clone()),
                                    )
                                }) as i32
                            } != { field!(this, negated).read() as i32 },
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
    }
    pub fn ends_line_10(mut c: i8) -> bool {
        return ((c as i32) == (('\n' as i8) as i32)) || ((c as i32) == (('\r' as i8) as i32));
    }
    pub fn matches(
        this: LvalueRef<Const<Self>>,
        mut c: i8,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> bool {
        let this = this.const_cast();
        let traits = traits.const_cast();
        if field!(this, kind).read() == std___cpp2rust_regex_matcher_kind_character {
            return {
                ({
                    std___cpp2rust_regex_matcher_std_regex_traits_char__::translate(
                        LvalueRef::bind(this.clone()),
                        c,
                        LvalueRef::bind((traits).clone()),
                    )
                }) as i32
            } == { field!(this, character).read() as i32 };
        }
        if field!(this, kind).read() == std___cpp2rust_regex_matcher_kind_any_ecma {
            return !({ std___cpp2rust_regex_matcher_std_regex_traits_char__::ends_line_10(c) });
        }
        if field!(this, kind).read() == std___cpp2rust_regex_matcher_kind_any_posix {
            return (c as i32) != (0_i8 as i32);
        }
        if !(((*this.upgrade().deref()).cache).empty()) {
            return (((*this.upgrade().deref()).cache)
                .element((c as u8) as usize)
                .read()) as bool;
        }
        return {
            ({
                std___cpp2rust_regex_matcher_std_regex_traits_char__::in_bracket(
                    LvalueRef::bind(this.clone()),
                    c,
                    LvalueRef::bind((traits).clone()),
                )
            }) as i32
        } != { field!(this, negated).read() as i32 };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, kind).write({ (*_a0.upgrade().deref()).kind });
        field!(this, flags).write({ (*_a0.upgrade().deref()).flags });
        field!(this, character).write({ (*_a0.upgrade().deref()).character });
        field!(this, negated).write({ (*_a0.upgrade().deref()).negated });
        CxxVector::construct(
            field_ptr!(this, characters),
            ((field_ptr!(_a0, characters)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, characters)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, range_firsts),
            ((field_ptr!(_a0, range_firsts)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    range_firsts
                )));
            }
        });
        CxxVector::construct(
            field_ptr!(this, range_lasts),
            ((field_ptr!(_a0, range_lasts)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, range_lasts)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, equivalences),
            ((field_ptr!(_a0, equivalences)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    equivalences
                )));
            }
        });
        field!(this, classes).write({ (*_a0.upgrade().deref()).classes });
        CxxVector::construct(
            field_ptr!(this, negated_classes),
            ((field_ptr!(_a0, negated_classes)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    negated_classes
                )));
            }
        });
        CxxVector::construct(
            field_ptr!(this, cache),
            ((field_ptr!(_a0, cache)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cache)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(184)]
pub struct std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(4)]
    pub kind: std___cpp2rust_regex_matcher_kind,
    #[offset(4)]
    pub flags: std_regex_constants_syntax_option_type,
    #[offset(8)]
    pub character: i32,
    #[offset(12)]
    pub negated: bool,
    #[offset(16)]
    #[byte_size(24)]
    pub characters: CxxVector<i32>,
    #[offset(40)]
    #[byte_size(24)]
    pub range_firsts: CxxVector<i32>,
    #[offset(64)]
    #[byte_size(24)]
    pub range_lasts: CxxVector<i32>,
    #[offset(88)]
    #[byte_size(24)]
    pub equivalences:
        CxxVector<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    #[offset(112)]
    pub classes: u32,
    #[offset(120)]
    #[byte_size(24)]
    pub negated_classes: CxxVector<u32>,
    #[offset(144)]
    #[byte_size(40)]
    pub cache: CxxVector<bool>,
}
impl std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ {
    pub fn translate(
        this: LvalueRef<Const<Self>>,
        mut c: i32,
        traits: LvalueRef<Const<std_regex_traits_wchar_t_>>,
    ) -> i32 {
        let this = this.const_cast();
        let traits = traits.const_cast();
        if (({
            operator_bitand_29(
                field!(this, flags).read(),
                1 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            return {
                std_regex_traits_wchar_t_::translate_nocase(LvalueRef::bind((traits).clone()), c)
            };
        }
        if (({
            operator_bitand_29(
                field!(this, flags).read(),
                8 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            return { std_regex_traits_wchar_t_::translate(LvalueRef::bind((traits).clone()), c) };
        }
        return c;
    }
    pub fn in_range(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
        mut c: i32,
        traits: LvalueRef<Const<std_regex_traits_wchar_t_>>,
    ) -> bool {
        let this = this.const_cast();
        let traits = traits.const_cast();
        let mut first: i32 = ({ ((*this.upgrade().deref()).range_firsts).element(i) }).read();
        let mut last: i32 = ({ ((*this.upgrade().deref()).range_lasts).element(i) }).read();
        if (({
            operator_bitand_29(
                field!(this, flags).read(),
                1 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            let mut lower: i32 = { std___cpp2rust_regex_ctype::to_lower_5(c) };
            let mut upper: i32 = { std___cpp2rust_regex_ctype::to_upper_6(c) };
            return ((first <= lower) && (lower <= last)) || ((first <= upper) && (upper <= last));
        }
        if (({
            operator_bitand_29(
                field!(this, flags).read(),
                8 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            object!(
                from,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |from| {
                    temporary!(__tmp_31: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(from.clone(), 1_usize , first , LvalueRef::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
                }
            );
            object!(
                to,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |to| {
                    temporary!(__tmp_32: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(to.clone(), 1_usize , last , LvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
                }
            );
            object!(
                text,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |text| {
                    temporary!(__tmp_33: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(text.clone(), 1_usize , c , LvalueRef::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
                }
            );
            object!(
                key,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |key| ({
                    std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                        LvalueRef::bind((traits).clone()),
                        key.clone(),
                        {
                            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(text .as_pointer() ) , )
                        },
                        {
                            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(text .as_pointer() ) , )
                        },
                    )
                })
            );
            return {
                temporary!(__tmp_34: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_35: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(__tmp_34, {
                        std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                            LvalueRef::bind((traits).clone()),
                            __tmp_34.as_pointer(),
                            {
                                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(from .as_pointer() ) , )
                            },
                            {
                                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(from .as_pointer() ) , )
                            },
                        )
                    });
                    operator_le_6(
                        LvalueRef::bind(__tmp_34.as_pointer()),
                        LvalueRef::bind(key.as_pointer()),
                    )
                }) && ({
                    temporary!(__tmp_35, {
                        std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                            LvalueRef::bind((traits).clone()),
                            __tmp_35.as_pointer(),
                            {
                                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(to .as_pointer() ) , )
                            },
                            {
                                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(to .as_pointer() ) , )
                            },
                        )
                    });
                    operator_le_6(
                        LvalueRef::bind(key.as_pointer()),
                        LvalueRef::bind(__tmp_35.as_pointer()),
                    )
                })
            };
        }
        return (first <= c) && (c <= last);
    }
    pub fn in_bracket(
        this: LvalueRef<Const<Self>>,
        mut c: i32,
        traits: LvalueRef<Const<std_regex_traits_wchar_t_>>,
    ) -> bool {
        let this = this.const_cast();
        let traits = traits.const_cast();
        let mut translated: i32 = {
            std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::translate(
                LvalueRef::bind(this.clone()),
                c,
                LvalueRef::bind((traits).clone()),
            )
        };
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).characters).size() {
                'for_body: {
                    if ((({ ((*this.upgrade().deref()).characters).element(i) }).read()) as i32)
                        == translated
                    {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).range_firsts).size() {
                'for_body: {
                    if {
                        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::in_range(
                            LvalueRef::bind(this.clone()),
                            i,
                            c,
                            LvalueRef::bind((traits).clone()),
                        )
                    } {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        if {
            std_regex_traits_wchar_t_::isctype(
                LvalueRef::bind((traits).clone()),
                c,
                field!(this, classes).read(),
            )
        } {
            return true;
        }
        if !(((*this.upgrade().deref()).equivalences).empty()) {
            object!(
                text,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |text| {
                    temporary!(__tmp_36: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(text.clone(), 1_usize , c , LvalueRef::bind(temporary!(__tmp_36 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
                }
            );
            object!(
                key,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |key| ({
                    std_regex_traits_wchar_t_::transform_primary_6_const_wchar_t_ptr(
                        LvalueRef::bind((traits).clone()),
                        key.clone(),
                        {
                            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(text .as_pointer() ) , )
                        },
                        {
                            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(text .as_pointer() ) , )
                        },
                    )
                })
            );
            {
                let mut i: usize = 0_usize;
                'loop_: while i < ((*this.upgrade().deref()).equivalences).size() {
                    'for_body: {
                        if {
                            operator_eq_5(
                                LvalueRef::bind({
                                    ((*this.upgrade().deref()).equivalences).element(i)
                                }),
                                LvalueRef::bind(key.as_pointer()),
                            )
                        } {
                            return true;
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).negated_classes).size() {
                'for_body: {
                    if !({
                        std_regex_traits_wchar_t_::isctype(
                            LvalueRef::bind((traits).clone()),
                            c,
                            ({ ((*this.upgrade().deref()).negated_classes).element(i) }).read(),
                        )
                    }) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    pub fn ends_line_11(mut c: i32) -> bool {
        return (c == (10 as i32)) || (c == (13 as i32)) || (c == 8232) || (c == 8233);
    }
    pub fn matches(
        this: LvalueRef<Const<Self>>,
        mut c: i32,
        traits: LvalueRef<Const<std_regex_traits_wchar_t_>>,
    ) -> bool {
        let this = this.const_cast();
        let traits = traits.const_cast();
        if field!(this, kind).read() == std___cpp2rust_regex_matcher_kind_character {
            return {
                {
                    std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::translate(
                        LvalueRef::bind(this.clone()),
                        c,
                        LvalueRef::bind((traits).clone()),
                    )
                }
            } == { field!(this, character).read() };
        }
        if field!(this, kind).read() == std___cpp2rust_regex_matcher_kind_any_ecma {
            return !({ std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::ends_line_11(c) });
        }
        if field!(this, kind).read() == std___cpp2rust_regex_matcher_kind_any_posix {
            return c != 0_i32;
        }
        if !(((*this.upgrade().deref()).cache).empty()) {
            return (((*this.upgrade().deref()).cache)
                .element((c as u8) as usize)
                .read()) as bool;
        }
        return {
            ({
                std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::in_bracket(
                    LvalueRef::bind(this.clone()),
                    c,
                    LvalueRef::bind((traits).clone()),
                )
            }) as i32
        } != { field!(this, negated).read() as i32 };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, kind).write(field!(_a0, kind).read());
        field!(this, flags).write(field!(_a0, flags).read());
        field!(this, character).write(field!(_a0, character).read());
        field!(this, negated).write(field!(_a0, negated).read());
        CxxVector::construct(
            field_ptr!(this, characters),
            ((field_ptr!(_a0, characters)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, characters)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, range_firsts),
            ((field_ptr!(_a0, range_firsts)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    range_firsts
                )));
            }
        });
        CxxVector::construct(
            field_ptr!(this, range_lasts),
            ((field_ptr!(_a0, range_lasts)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, range_lasts)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, equivalences),
            ((field_ptr!(_a0, equivalences)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    equivalences
                )));
            }
        });
        field!(this, classes).write(field!(_a0, classes).read());
        CxxVector::construct(
            field_ptr!(this, negated_classes),
            ((field_ptr!(_a0, negated_classes)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    negated_classes
                )));
            }
        });
        CxxVector::construct(
            field_ptr!(this, cache),
            ((field_ptr!(_a0, cache)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cache)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, kind).write({ (*_a0.upgrade().deref()).kind });
        field!(this, flags).write({ (*_a0.upgrade().deref()).flags });
        field!(this, character).write({ (*_a0.upgrade().deref()).character });
        field!(this, negated).write({ (*_a0.upgrade().deref()).negated });
        CxxVector::construct(
            field_ptr!(this, characters),
            ((field_ptr!(_a0, characters)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, characters)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, range_firsts),
            ((field_ptr!(_a0, range_firsts)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    range_firsts
                )));
            }
        });
        CxxVector::construct(
            field_ptr!(this, range_lasts),
            ((field_ptr!(_a0, range_lasts)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, range_lasts)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, equivalences),
            ((field_ptr!(_a0, equivalences)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    equivalences
                )));
            }
        });
        field!(this, classes).write({ (*_a0.upgrade().deref()).classes });
        CxxVector::construct(
            field_ptr!(this, negated_classes),
            ((field_ptr!(_a0, negated_classes)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    negated_classes
                )));
            }
        });
        CxxVector::construct(
            field_ptr!(this, cache),
            ((field_ptr!(_a0, cache)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cache)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(72)]
pub struct std___cpp2rust_regex_automaton_std_regex_traits_char__ {
    #[offset(0)]
    pub flags: std_regex_constants_syntax_option_type,
    #[offset(8)]
    pub subexpressions: usize,
    #[offset(16)]
    #[byte_size(24)]
    pub states: CxxVector<std___cpp2rust_regex_state>,
    #[offset(40)]
    #[byte_size(24)]
    pub matchers: CxxVector<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
    #[offset(64)]
    #[byte_size(1)]
    pub traits: std_regex_traits_char_,
}
impl std___cpp2rust_regex_automaton_std_regex_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut flags: std_regex_constants_syntax_option_type,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) {
        let traits = traits.const_cast();
        field!(this, flags).write(flags);
        field!(this, subexpressions).write(0_usize);
        CxxVector::construct(field_ptr!(this, states), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, states)));
            }
        });
        CxxVector::construct(field_ptr!(this, matchers), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, matchers)));
            }
        });
        field!(this, traits).write(traits.read());
    }
    pub fn insert(
        this: LvalueRef<Self>,
        mut opcode: std___cpp2rust_regex_opcode,
        mut next: i64,
        mut alt: i64,
        mut index: usize,
        mut negated: bool,
    ) -> i64 {
        let this = this.as_pointer();
        let state: Value<std___cpp2rust_regex_state> =
            Rc::new(RefCell::new(<std___cpp2rust_regex_state>::default()));
        (*state.borrow_mut()).opcode = opcode;
        (*state.borrow_mut()).next = next;
        (*state.borrow_mut()).alt = alt;
        (*state.borrow_mut()).index = index;
        (*state.borrow_mut()).negated = negated;
        return {
            std___cpp2rust_regex_automaton_std_regex_traits_char__::insert_state(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(state.as_pointer()),
            )
        };
    }
    pub fn insert_state(
        this: LvalueRef<Self>,
        state: LvalueRef<Const<std___cpp2rust_regex_state>>,
    ) -> i64 {
        let this = this.as_pointer();
        let state = state.const_cast();
        CxxVector::push_back((field_ptr!(this, states)).bind_lvalue(), state.read());
        if ((*this.upgrade().deref()).states).size() > 100000_usize {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_2(__p.clone(),  9 as std_regex_constants_error_type   , Ptr::<i8 >::from_string_literal(b"Number of NFA states exceeds limit. Please use shorter regex string, or use smaller brace expression, or make _GLIBCXX_REGEX_STATE_LIMIT larger." ) ) ;
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return ((((*this.upgrade().deref()).states).size()) as i64) - 1_i64;
    }
    pub fn skip_dummies(this: LvalueRef<Const<Self>>, mut id: i64) -> i64 {
        let this = this.const_cast();
        'loop_: while (id >= 0_i64)
            && (field!(
                { ((*this.upgrade().deref()).states).element(id as usize) },
                opcode
            )
            .read()
                == std___cpp2rust_regex_opcode_dummy)
        {
            id = field!(
                { ((*this.upgrade().deref()).states).element(id as usize) },
                next
            )
            .read();
        }
        return id;
    }
    pub fn eliminate_dummies(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).states).size() {
                'for_body: {
                    let __rhs = {
                        std___cpp2rust_regex_automaton_std_regex_traits_char__::skip_dummies(
                            LvalueRef::bind(this.clone()),
                            field!({ ((*this.upgrade().deref()).states).element(i) }, next).read(),
                        )
                    };
                    field!({ ((*this.upgrade().deref()).states).element(i) }, next).write(__rhs);
                    if {
                        std___cpp2rust_regex_state::has_alt(LvalueRef::bind({
                            ((*this.upgrade().deref()).states).element(i)
                        }))
                    } {
                        let __rhs = {
                            std___cpp2rust_regex_automaton_std_regex_traits_char__::skip_dummies(
                                LvalueRef::bind(this.clone()),
                                field!({ ((*this.upgrade().deref()).states).element(i) }, alt)
                                    .read(),
                            )
                        };
                        field!({ ((*this.upgrade().deref()).states).element(i) }, alt).write(__rhs);
                    }
                }
                i.prefix_inc();
            }
        }
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, flags).write({ (*_a0.upgrade().deref()).flags });
        field!(this, subexpressions).write({ (*_a0.upgrade().deref()).subexpressions });
        CxxVector::construct(
            field_ptr!(this, states),
            ((field_ptr!(_a0, states)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, states)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, matchers),
            ((field_ptr!(_a0, matchers)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, matchers)));
            }
        });
        field!(this, traits).write({ (*_a0.upgrade().deref()).traits });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(72)]
pub struct std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__ {
    #[offset(0)]
    pub flags: std_regex_constants_syntax_option_type,
    #[offset(8)]
    pub subexpressions: usize,
    #[offset(16)]
    #[byte_size(24)]
    pub states: CxxVector<std___cpp2rust_regex_state>,
    #[offset(40)]
    #[byte_size(24)]
    pub matchers: CxxVector<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
    #[offset(64)]
    #[byte_size(1)]
    pub traits: std_regex_traits_wchar_t_,
}
impl std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, flags).write(field!(_a0, flags).read());
        field!(this, subexpressions).write(field!(_a0, subexpressions).read());
        CxxVector::construct(
            field_ptr!(this, states),
            ((field_ptr!(_a0, states)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, states)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, matchers),
            ((field_ptr!(_a0, matchers)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, matchers)));
            }
        });
        field!(this, traits).write(field!(_a0, traits).read());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, flags).write({ (*_a0.upgrade().deref()).flags });
        field!(this, subexpressions).write({ (*_a0.upgrade().deref()).subexpressions });
        CxxVector::construct(
            field_ptr!(this, states),
            ((field_ptr!(_a0, states)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, states)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, matchers),
            ((field_ptr!(_a0, matchers)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, matchers)));
            }
        });
        field!(this, traits).write({ (*_a0.upgrade().deref()).traits });
    }
}
pub type std___cpp2rust_regex_token = i32;
pub const std___cpp2rust_regex_token_anychar: std___cpp2rust_regex_token = 0;
pub const std___cpp2rust_regex_token_ord_char: std___cpp2rust_regex_token = 1;
pub const std___cpp2rust_regex_token_oct_num: std___cpp2rust_regex_token = 2;
pub const std___cpp2rust_regex_token_hex_num: std___cpp2rust_regex_token = 3;
pub const std___cpp2rust_regex_token_backref: std___cpp2rust_regex_token = 4;
pub const std___cpp2rust_regex_token_subexpr_begin: std___cpp2rust_regex_token = 5;
pub const std___cpp2rust_regex_token_subexpr_no_group_begin: std___cpp2rust_regex_token = 6;
pub const std___cpp2rust_regex_token_subexpr_lookahead_begin: std___cpp2rust_regex_token = 7;
pub const std___cpp2rust_regex_token_subexpr_end: std___cpp2rust_regex_token = 8;
pub const std___cpp2rust_regex_token_bracket_begin: std___cpp2rust_regex_token = 9;
pub const std___cpp2rust_regex_token_bracket_neg_begin: std___cpp2rust_regex_token = 10;
pub const std___cpp2rust_regex_token_bracket_end: std___cpp2rust_regex_token = 11;
pub const std___cpp2rust_regex_token_interval_begin: std___cpp2rust_regex_token = 12;
pub const std___cpp2rust_regex_token_interval_end: std___cpp2rust_regex_token = 13;
pub const std___cpp2rust_regex_token_quoted_class: std___cpp2rust_regex_token = 14;
pub const std___cpp2rust_regex_token_char_class_name: std___cpp2rust_regex_token = 15;
pub const std___cpp2rust_regex_token_collsymbol: std___cpp2rust_regex_token = 16;
pub const std___cpp2rust_regex_token_equiv_class_name: std___cpp2rust_regex_token = 17;
pub const std___cpp2rust_regex_token_opt: std___cpp2rust_regex_token = 18;
pub const std___cpp2rust_regex_token_or_: std___cpp2rust_regex_token = 19;
pub const std___cpp2rust_regex_token_closure0: std___cpp2rust_regex_token = 20;
pub const std___cpp2rust_regex_token_closure1: std___cpp2rust_regex_token = 21;
pub const std___cpp2rust_regex_token_line_begin: std___cpp2rust_regex_token = 22;
pub const std___cpp2rust_regex_token_line_end: std___cpp2rust_regex_token = 23;
pub const std___cpp2rust_regex_token_word_bound: std___cpp2rust_regex_token = 24;
pub const std___cpp2rust_regex_token_comma: std___cpp2rust_regex_token = 25;
pub const std___cpp2rust_regex_token_dup_count: std___cpp2rust_regex_token = 26;
pub const std___cpp2rust_regex_token_eof: std___cpp2rust_regex_token = 27;
pub const std___cpp2rust_regex_token_bracket_dash: std___cpp2rust_regex_token = 28;
pub type std___cpp2rust_regex_scanner_char__state = i32;
pub const std___cpp2rust_regex_scanner_char__state_normal:
    std___cpp2rust_regex_scanner_char__state = 0;
pub const std___cpp2rust_regex_scanner_char__state_in_brace:
    std___cpp2rust_regex_scanner_char__state = 1;
pub const std___cpp2rust_regex_scanner_char__state_in_bracket:
    std___cpp2rust_regex_scanner_char__state = 2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(128)]
pub struct std___cpp2rust_regex_scanner_char_ {
    #[offset(0)]
    #[byte_size(4)]
    pub token: std___cpp2rust_regex_token,
    #[offset(8)]
    #[byte_size(32)]
    pub value: Vec<i8>,
    #[offset(40)]
    #[byte_size(32)]
    text_: Vec<i8>,
    #[offset(72)]
    position_: usize,
    #[offset(80)]
    flags_: std_regex_constants_syntax_option_type,
    #[offset(88)]
    #[byte_size(32)]
    special_: Vec<i8>,
    #[offset(120)]
    #[byte_size(4)]
    state_: std___cpp2rust_regex_scanner_char__state,
    #[offset(124)]
    at_bracket_start_: bool,
}
impl std___cpp2rust_regex_scanner_char_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        text: LvalueRef<Const<Vec<i8>>>,
        mut flags: std_regex_constants_syntax_option_type,
    ) {
        let text = text.const_cast();
        field!(this, token).write(std___cpp2rust_regex_token_eof);
        field!(this, value).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
        field!(this, text_).write((*text.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text_)));
            }
        });
        field!(this, position_).write(0_usize);
        field!(this, flags_).write(flags);
        field!(this, special_).write({
            let mut __bytes =
                ({ std___cpp2rust_regex_scanner_char_::special_characters(flags) }).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, special_)));
            }
        });
        field!(this, state_).write(std___cpp2rust_regex_scanner_char__state_normal);
        field!(this, at_bracket_start_).write(false);
        {
            std___cpp2rust_regex_scanner_char_::advance(LvalueRef::bind(this.clone()))
        };
    }
    pub fn advance(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if { std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this.clone())) } {
            field!(this, token).write(std___cpp2rust_regex_token_eof);
        } else if field!(this, state_).read() == std___cpp2rust_regex_scanner_char__state_normal {
            {
                std___cpp2rust_regex_scanner_char_::scan_normal(LvalueRef::bind(this.clone()))
            };
        } else if field!(this, state_).read() == std___cpp2rust_regex_scanner_char__state_in_bracket
        {
            {
                std___cpp2rust_regex_scanner_char_::scan_in_bracket(LvalueRef::bind(this.clone()))
            };
        } else {
            {
                std___cpp2rust_regex_scanner_char_::scan_in_brace(LvalueRef::bind(this.clone()))
            };
        }
    }
    fn special_characters(mut flags: std_regex_constants_syntax_option_type) -> Ptr<i8> {
        if (({ operator_bitand_29(flags, 16 as std_regex_constants_syntax_option_type) }) as u32)
            != 0_u32
        {
            return Ptr::<i8>::from_string_literal(b"^$\\.*+?()[]{}|");
        }
        if (({ operator_bitand_29(flags, 32 as std_regex_constants_syntax_option_type) }) as u32)
            != 0_u32
        {
            return Ptr::<i8>::from_string_literal(b".[\\*^$");
        }
        if (({ operator_bitand_29(flags, 256 as std_regex_constants_syntax_option_type) }) as u32)
            != 0_u32
        {
            return Ptr::<i8>::from_string_literal(b".[\\*^$\n");
        }
        if (({ operator_bitand_29(flags, 512 as std_regex_constants_syntax_option_type) }) as u32)
            != 0_u32
        {
            return Ptr::<i8>::from_string_literal(b".[\\()*+?{|^$\n");
        }
        return Ptr::<i8>::from_string_literal(b".[\\()*+?{|^$");
    }
    fn is_ecma(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_29(
                field!(this, flags_).read(),
                16 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32;
    }
    fn is_basic(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_29(field!(this, flags_).read(), {
                operator_bitor_30(
                    32 as std_regex_constants_syntax_option_type,
                    256 as std_regex_constants_syntax_option_type,
                )
            })
        }) as u32)
            != 0_u32;
    }
    fn is_awk(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_29(
                field!(this, flags_).read(),
                128 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32;
    }
    fn at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, position_).read() == (((*this.upgrade().deref()).text_).len() - 1);
    }
    fn next_is(this: LvalueRef<Const<Self>>, mut c: i8) -> bool {
        let this = this.const_cast();
        return (!({ std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this.clone())) }))
            && (((vec_elem!(this, text_, field!(this, position_).read()).read()) as i32)
                == ((c as i8) as i32));
    }
    fn next_is_digit(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (!({ std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this.clone())) }))
            && ({
                std___cpp2rust_regex_ctype::is_1(
                    vec_elem!(this, text_, field!(this, position_).read()).read(),
                    8 as u32,
                )
            });
    }
    fn set(this: LvalueRef<Self>, mut t: std___cpp2rust_regex_token, mut c: i8) {
        let this = this.as_pointer();
        field!(this, token).write(t);
        {
            basic_string_assign_80(
                LvalueRef::bind(field_ref!(this, value).as_pointer()),
                1_usize,
                c,
            )
        };
    }
    fn scan_normal(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut c: i8 = vec_elem!(
            this,
            text_,
            field!(this, position_).with_mut(|__v| __v.postfix_inc())
        )
        .read();
        let mut narrow: i8 = { std___cpp2rust_regex_ctype::narrow_7(c, ' ' as i8) };
        if ((narrow as i32) != (('\0' as i8) as i32))
            && (((*this.upgrade().deref()).special_).find_chars(&[narrow], 0_usize) == usize::MAX)
        {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                    c,
                )
            };
            return;
        }
        if (c as i32) == (('\\' as i8) as i32) {
            if { std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this.clone())) } {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                        std_regex_error::constructor_2(
                            __p.clone(),
                            2 as std_regex_constants_error_type,
                            Ptr::<i8>::from_string_literal(
                                b"Invalid escape at end of regular expression",
                            ),
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                );
            }
            if (!({ std___cpp2rust_regex_scanner_char_::is_basic(LvalueRef::bind(this.clone())) }))
                || ((!({
                    std___cpp2rust_regex_scanner_char_::next_is(
                        LvalueRef::bind(this.clone()),
                        '(' as i8,
                    )
                })) && (!({
                    std___cpp2rust_regex_scanner_char_::next_is(
                        LvalueRef::bind(this.clone()),
                        ')' as i8,
                    )
                })) && (!({
                    std___cpp2rust_regex_scanner_char_::next_is(
                        LvalueRef::bind(this.clone()),
                        '{' as i8,
                    )
                })))
            {
                {
                    std___cpp2rust_regex_scanner_char_::eat_escape(LvalueRef::bind(this.clone()))
                };
                return;
            }
            c = vec_elem!(
                this,
                text_,
                field!(this, position_).with_mut(|__v| __v.postfix_inc())
            )
            .read();
        }
        if (c as i32) == (('(' as i8) as i32) {
            {
                std___cpp2rust_regex_scanner_char_::scan_parenthesis(LvalueRef::bind(this.clone()))
            };
        } else if (c as i32) == ((')' as i8) as i32) {
            field!(this, token).write(std___cpp2rust_regex_token_subexpr_end);
        } else if (c as i32) == (('[' as i8) as i32) {
            field!(this, state_).write(std___cpp2rust_regex_scanner_char__state_in_bracket);
            field!(this, at_bracket_start_).write(true);
            if {
                std___cpp2rust_regex_scanner_char_::next_is(
                    LvalueRef::bind(this.clone()),
                    '^' as i8,
                )
            } {
                field!(this, token).write(std___cpp2rust_regex_token_bracket_neg_begin);
                field!(this, position_).with_mut(|__v| {
                    __v.prefix_inc();
                });
            } else {
                field!(this, token).write(std___cpp2rust_regex_token_bracket_begin);
            }
        } else if (c as i32) == (('{' as i8) as i32) {
            field!(this, state_).write(std___cpp2rust_regex_scanner_char__state_in_brace);
            field!(this, token).write(std___cpp2rust_regex_token_interval_begin);
        } else if (c as i32) == (0_i8 as i32) {
            if !({ std___cpp2rust_regex_scanner_char_::is_ecma(LvalueRef::bind(this.clone())) }) {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                        std_regex_error::constructor_1(
                            __p.clone(),
                            std_regex_constants_error_type___cpp2rust_error_null,
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                );
            }
            ({
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                    c,
                )
            });
        } else if (c as i32) == (('^' as i8) as i32) {
            field!(this, token).write(std___cpp2rust_regex_token_line_begin);
        } else if (c as i32) == (('$' as i8) as i32) {
            field!(this, token).write(std___cpp2rust_regex_token_line_end);
        } else if (c as i32) == (('.' as i8) as i32) {
            field!(this, token).write(std___cpp2rust_regex_token_anychar);
        } else if (c as i32) == (('*' as i8) as i32) {
            field!(this, token).write(std___cpp2rust_regex_token_closure0);
        } else if (c as i32) == (('+' as i8) as i32) {
            field!(this, token).write(std___cpp2rust_regex_token_closure1);
        } else if (c as i32) == (('?' as i8) as i32) {
            field!(this, token).write(std___cpp2rust_regex_token_opt);
        } else if ((c as i32) == (('|' as i8) as i32)) || ((c as i32) == (('\n' as i8) as i32)) {
            field!(this, token).write(std___cpp2rust_regex_token_or_);
        } else {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                    c,
                )
            };
        }
    }
    fn scan_parenthesis(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ({ std___cpp2rust_regex_scanner_char_::is_ecma(LvalueRef::bind(this.clone())) })
            && ({
                std___cpp2rust_regex_scanner_char_::next_is(
                    LvalueRef::bind(this.clone()),
                    '?' as i8,
                )
            })
        {
            field!(this, position_).with_mut(|__v| {
                __v.prefix_inc();
            });
            if { std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this.clone())) } {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                        std_regex_error::constructor_1(
                            __p.clone(),
                            5 as std_regex_constants_error_type,
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                );
            }
            let mut c: i8 = vec_elem!(this, text_, field!(this, position_).read()).read();
            if (c as i32) == ((':' as i8) as i32) {
                field!(this, token).write(std___cpp2rust_regex_token_subexpr_no_group_begin);
            } else if (c as i32) == (('=' as i8) as i32) {
                {
                    std___cpp2rust_regex_scanner_char_::set(
                        LvalueRef::bind(this.clone()),
                        std___cpp2rust_regex_token_subexpr_lookahead_begin,
                        ('p' as i8) as i8,
                    )
                };
            } else if (c as i32) == (('!' as i8) as i32) {
                {
                    std___cpp2rust_regex_scanner_char_::set(
                        LvalueRef::bind(this.clone()),
                        std___cpp2rust_regex_token_subexpr_lookahead_begin,
                        ('n' as i8) as i8,
                    )
                };
            } else {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                        std_regex_error::constructor_2(
                            __p.clone(),
                            5 as std_regex_constants_error_type,
                            Ptr::<i8>::from_string_literal(
                                b"Invalid \'(?...)\' zero-width assertion in regular expression",
                            ),
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                );
            }
            field!(this, position_).with_mut(|__v| {
                __v.prefix_inc();
            });
        } else if (({
            operator_bitand_29(
                field!(this, flags_).read(),
                2 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            field!(this, token).write(std___cpp2rust_regex_token_subexpr_no_group_begin);
        } else {
            field!(this, token).write(std___cpp2rust_regex_token_subexpr_begin);
        }
    }
    fn scan_in_bracket(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut c: i8 = vec_elem!(
            this,
            text_,
            field!(this, position_).with_mut(|__v| __v.postfix_inc())
        )
        .read();
        if (c as i32) == (('-' as i8) as i32) {
            field!(this, token).write(std___cpp2rust_regex_token_bracket_dash);
        } else if (c as i32) == (('[' as i8) as i32) {
            if { std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this.clone())) } {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                        std_regex_error::constructor_2(
                            __p.clone(),
                            4 as std_regex_constants_error_type,
                            Ptr::<i8>::from_string_literal(
                                b"Incomplete \'[[\' character class in regular expression",
                            ),
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                );
            }
            if {
                std___cpp2rust_regex_scanner_char_::next_is(
                    LvalueRef::bind(this.clone()),
                    '.' as i8,
                )
            } {
                field!(this, token).write(std___cpp2rust_regex_token_collsymbol);
                {
                    std___cpp2rust_regex_scanner_char_::eat_class(LvalueRef::bind(this.clone()))
                };
            } else if {
                std___cpp2rust_regex_scanner_char_::next_is(
                    LvalueRef::bind(this.clone()),
                    ':' as i8,
                )
            } {
                field!(this, token).write(std___cpp2rust_regex_token_char_class_name);
                {
                    std___cpp2rust_regex_scanner_char_::eat_class(LvalueRef::bind(this.clone()))
                };
            } else if {
                std___cpp2rust_regex_scanner_char_::next_is(
                    LvalueRef::bind(this.clone()),
                    '=' as i8,
                )
            } {
                field!(this, token).write(std___cpp2rust_regex_token_equiv_class_name);
                {
                    std___cpp2rust_regex_scanner_char_::eat_class(LvalueRef::bind(this.clone()))
                };
            } else {
                {
                    std___cpp2rust_regex_scanner_char_::set(
                        LvalueRef::bind(this.clone()),
                        std___cpp2rust_regex_token_ord_char,
                        c,
                    )
                };
            }
        } else if ((c as i32) == ((']' as i8) as i32))
            && (({ std___cpp2rust_regex_scanner_char_::is_ecma(LvalueRef::bind(this.clone())) })
                || (!(field!(this, at_bracket_start_).read())))
        {
            field!(this, token).write(std___cpp2rust_regex_token_bracket_end);
            field!(this, state_).write(std___cpp2rust_regex_scanner_char__state_normal);
        } else if ((c as i32) == (('\\' as i8) as i32))
            && (({ std___cpp2rust_regex_scanner_char_::is_ecma(LvalueRef::bind(this.clone())) })
                || ({ std___cpp2rust_regex_scanner_char_::is_awk(LvalueRef::bind(this.clone())) }))
        {
            {
                std___cpp2rust_regex_scanner_char_::eat_escape(LvalueRef::bind(this.clone()))
            };
        } else {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                    c,
                )
            };
        }
        field!(this, at_bracket_start_).write(false);
    }
    fn scan_in_brace(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut c: i8 = vec_elem!(
            this,
            text_,
            field!(this, position_).with_mut(|__v| __v.postfix_inc())
        )
        .read();
        if { std___cpp2rust_regex_ctype::is_1(c, 8 as u32) } {
            {
                std___cpp2rust_regex_scanner_char_::eat_digits(LvalueRef::bind(this.clone()), c)
            };
            field!(this, token).write(std___cpp2rust_regex_token_dup_count);
        } else if (c as i32) == ((',' as i8) as i32) {
            field!(this, token).write(std___cpp2rust_regex_token_comma);
        } else if { std___cpp2rust_regex_scanner_char_::is_basic(LvalueRef::bind(this.clone())) } {
            if ((c as i32) != (('\\' as i8) as i32))
                || (!({
                    std___cpp2rust_regex_scanner_char_::next_is(
                        LvalueRef::bind(this.clone()),
                        '}' as i8,
                    )
                }))
            {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                        std_regex_error::constructor_1(
                            __p.clone(),
                            7 as std_regex_constants_error_type,
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                );
            }
            field!(this, state_).write(std___cpp2rust_regex_scanner_char__state_normal);
            field!(this, token).write(std___cpp2rust_regex_token_interval_end);
            field!(this, position_).with_mut(|__v| {
                __v.prefix_inc();
            });
        } else if (c as i32) == (('}' as i8) as i32) {
            field!(this, state_).write(std___cpp2rust_regex_scanner_char__state_normal);
            field!(this, token).write(std___cpp2rust_regex_token_interval_end);
        } else {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_1(
                        __p.clone(),
                        7 as std_regex_constants_error_type,
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
    }
    fn eat_digits(this: LvalueRef<Self>, mut first: i8) {
        let this = this.as_pointer();
        {
            basic_string_assign_80(
                LvalueRef::bind(field_ref!(this, value).as_pointer()),
                1_usize,
                first,
            )
        };
        'loop_: while {
            std___cpp2rust_regex_scanner_char_::next_is_digit(LvalueRef::bind(this.clone()))
        } {
            {
                let mut __tmp_37 = {
                    vec_elem!(
                        this,
                        text_,
                        field!(this, position_).with_mut(|__v| __v.postfix_inc())
                    )
                    .read()
                };
                field!(this, value).with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_37);
                    (*__b0).push(0)
                })
            };
        }
    }
    fn eat_escape(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if { std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this.clone())) } {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_1(
                        __p.clone(),
                        2 as std_regex_constants_error_type,
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        if { std___cpp2rust_regex_scanner_char_::is_ecma(LvalueRef::bind(this.clone())) } {
            {
                std___cpp2rust_regex_scanner_char_::eat_escape_ecma(LvalueRef::bind(this.clone()))
            };
        } else {
            {
                std___cpp2rust_regex_scanner_char_::eat_escape_posix(LvalueRef::bind(this.clone()))
            };
        }
    }
    fn find_escape(mut c: i8, escaped: LvalueRef<i8>) -> bool {
        let escaped = escaped.as_pointer();
        if (c as i32) == (('b' as i8) as i32) {
            escaped.write('\x08' as i8);
        } else if (c as i32) == (('f' as i8) as i32) {
            escaped.write('\x0c' as i8);
        } else if (c as i32) == (('n' as i8) as i32) {
            escaped.write('\n' as i8);
        } else if (c as i32) == (('r' as i8) as i32) {
            escaped.write('\r' as i8);
        } else if (c as i32) == (('t' as i8) as i32) {
            escaped.write('\t' as i8);
        } else if (c as i32) == (('v' as i8) as i32) {
            escaped.write('\x0b' as i8);
        } else {
            return false;
        }
        return true;
    }
    fn eat_escape_ecma(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut c: i8 = vec_elem!(
            this,
            text_,
            field!(this, position_).with_mut(|__v| __v.postfix_inc())
        )
        .read();
        let escaped: Value<i8> = Rc::new(RefCell::new('\0' as i8));
        if ((c as i32) == (('0' as i8) as i32))
            || ((((c as i32) != (('b' as i8) as i32))
                || (field!(this, state_).read()
                    == std___cpp2rust_regex_scanner_char__state_in_bracket))
                && ({
                    std___cpp2rust_regex_scanner_char_::find_escape(
                        { std___cpp2rust_regex_ctype::narrow_7(c, '\0' as i8) },
                        LvalueRef::bind(escaped.as_pointer()),
                    )
                }))
        {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                    { (*escaped.borrow()) as i8 },
                )
            };
        } else if (c as i32) == (('b' as i8) as i32) {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_word_bound,
                    ('p' as i8) as i8,
                )
            };
        } else if (c as i32) == (('B' as i8) as i32) {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_word_bound,
                    ('n' as i8) as i8,
                )
            };
        } else if ((c as i32) == (('d' as i8) as i32))
            || ((c as i32) == (('D' as i8) as i32))
            || ((c as i32) == (('s' as i8) as i32))
            || ((c as i32) == (('S' as i8) as i32))
            || ((c as i32) == (('w' as i8) as i32))
            || ((c as i32) == (('W' as i8) as i32))
        {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_quoted_class,
                    c,
                )
            };
        } else if (c as i32) == (('c' as i8) as i32) {
            if { std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this.clone())) } {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                        std_regex_error::constructor_2(
                            __p.clone(),
                            2 as std_regex_constants_error_type,
                            Ptr::<i8>::from_string_literal(
                                b"invalid \'\\cX\' control character in regular expression",
                            ),
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                );
            }
            ({
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                    vec_elem!(
                        this,
                        text_,
                        field!(this, position_).with_mut(|__v| __v.postfix_inc())
                    )
                    .read(),
                )
            });
        } else if ((c as i32) == (('x' as i8) as i32)) || ((c as i32) == (('u' as i8) as i32)) {
            {
                std___cpp2rust_regex_scanner_char_::eat_hexadecimal(
                    LvalueRef::bind(this.clone()),
                    if (c as i32) == (('x' as i8) as i32) {
                        2
                    } else {
                        4
                    },
                )
            };
        } else if { std___cpp2rust_regex_ctype::is_1(c, 8 as u32) } {
            {
                std___cpp2rust_regex_scanner_char_::eat_digits(LvalueRef::bind(this.clone()), c)
            };
            field!(this, token).write(std___cpp2rust_regex_token_backref);
        } else {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                    c,
                )
            };
        }
    }
    fn eat_hexadecimal(this: LvalueRef<Self>, mut digits: i32) {
        let this = this.as_pointer();
        field!(this, value).with_mut(|__b0| {
            (*__b0).clear();
            (*__b0).push(0)
        });
        {
            let mut i: i32 = 0;
            'loop_: while i < digits {
                'for_body: {
                    if ({
                        std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this.clone()))
                    }) || (!({
                        std___cpp2rust_regex_ctype::is_1(
                            vec_elem!(this, text_, field!(this, position_).read()).read(),
                            16 as u32,
                        )
                    })) {
                        ::libcc2rs::throw(
                            {
                                let __p = Ptr::alloc(
                                    <std_regex_error as ZeroInitialization>::zero_init(),
                                );
                                std_regex_error::constructor_2(
                                    __p.clone(),
                                    2 as std_regex_constants_error_type,
                                    if digits == 2 {
                                        Ptr::<i8 >::from_string_literal(b"Invalid \'\\xNN\' control character in regular expression" )
                                    } else {
                                        Ptr::<i8 >::from_string_literal(b"Invalid \'\\uNNNN\' control character in regular expression" )
                                    },
                                );
                                __p
                            },
                            "regex_error",
                            [
                                ("St11regex_error", |__p| Box::new(__p)),
                                ("St13runtime_error", |__p| {
                                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                                }),
                                ("St9exception", |__p| {
                                    Box::new((__p).map_non_null(|__p| {
                                        field_ptr!(field_ptr!(__p, __base), __base)
                                    }))
                                }),
                            ],
                        );
                    }
                    {
                        let mut __tmp_38 = {
                            vec_elem!(
                                this,
                                text_,
                                field!(this, position_).with_mut(|__v| __v.postfix_inc())
                            )
                            .read()
                        };
                        field!(this, value).with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(__tmp_38);
                            (*__b0).push(0)
                        })
                    };
                }
                i.prefix_inc();
            }
        }
        field!(this, token).write(std___cpp2rust_regex_token_hex_num);
    }
    fn eat_escape_posix(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut c: i8 = vec_elem!(this, text_, field!(this, position_).read()).read();
        let mut narrow: i8 = { std___cpp2rust_regex_ctype::narrow_7(c, '\0' as i8) };
        if ((narrow as i32) != (('\0' as i8) as i32))
            && (((*this.upgrade().deref()).special_).find_chars(&[narrow], 0_usize) != usize::MAX)
        {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                    c,
                )
            };
        } else if { std___cpp2rust_regex_scanner_char_::is_awk(LvalueRef::bind(this.clone())) } {
            {
                std___cpp2rust_regex_scanner_char_::eat_escape_awk(LvalueRef::bind(this.clone()))
            };
            return;
        } else if ({ std___cpp2rust_regex_scanner_char_::is_basic(LvalueRef::bind(this.clone())) })
            && ({
                std___cpp2rust_regex_scanner_char_::next_is_digit(LvalueRef::bind(this.clone()))
            })
            && ((c as i32) != (('0' as i8) as i32))
        {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_backref,
                    c,
                )
            };
        } else {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                    c,
                )
            };
        }
        field!(this, position_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    fn eat_escape_awk(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut c: i8 = vec_elem!(
            this,
            text_,
            field!(this, position_).with_mut(|__v| __v.postfix_inc())
        )
        .read();
        let escaped: Value<i8> = Rc::new(RefCell::new('\0' as i8));
        if ((c as i32) == (('\"' as i8) as i32))
            || ((c as i32) == (('/' as i8) as i32))
            || ((c as i32) == (('\\' as i8) as i32))
        {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                    c,
                )
            };
        } else if (c as i32) == (('a' as i8) as i32) {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                    ('\x07' as i8) as i8,
                )
            };
        } else if {
            std___cpp2rust_regex_scanner_char_::find_escape(
                { std___cpp2rust_regex_ctype::narrow_7(c, '\0' as i8) },
                LvalueRef::bind(escaped.as_pointer()),
            )
        } {
            {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                    { (*escaped.borrow()) as i8 },
                )
            };
        } else if ((c as i32) >= (('0' as i8) as i32)) && ((c as i32) <= (('7' as i8) as i32)) {
            {
                basic_string_assign_80(
                    LvalueRef::bind(field_ref!(this, value).as_pointer()),
                    1_usize,
                    c,
                )
            };
            {
                let mut i: i32 = 0;
                'loop_: while (i < 2)
                    && (!({
                        std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this.clone()))
                    }))
                    && (((vec_elem!(this, text_, field!(this, position_).read()).read()) as i32)
                        >= (('0' as i8) as i32))
                    && (((vec_elem!(this, text_, field!(this, position_).read()).read()) as i32)
                        <= (('7' as i8) as i32))
                {
                    'for_body: {
                        {
                            let mut __tmp_39 = {
                                vec_elem!(
                                    this,
                                    text_,
                                    field!(this, position_).with_mut(|__v| __v.postfix_inc())
                                )
                                .read()
                            };
                            field!(this, value).with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push(__tmp_39);
                                (*__b0).push(0)
                            })
                        };
                    }
                    i.prefix_inc();
                }
            }
            field!(this, token).write(std___cpp2rust_regex_token_oct_num);
        } else {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_1(
                        __p.clone(),
                        2 as std_regex_constants_error_type,
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
    }
    fn eat_class(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut c: i8 = vec_elem!(
            this,
            text_,
            field!(this, position_).with_mut(|__v| __v.postfix_inc())
        )
        .read();
        field!(this, value).with_mut(|__b0| {
            (*__b0).clear();
            (*__b0).push(0)
        });
        'loop_: while (!({
            std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this.clone()))
        })) && (((vec_elem!(this, text_, field!(this, position_).read()).read())
            as i32)
            != (c as i32))
        {
            {
                let mut __tmp_40 = {
                    vec_elem!(
                        this,
                        text_,
                        field!(this, position_).with_mut(|__v| __v.postfix_inc())
                    )
                    .read()
                };
                field!(this, value).with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_40);
                    (*__b0).push(0)
                })
            };
        }
        if ((((*this.upgrade().deref()).text_).len() - 1)
            .wrapping_sub(field!(this, position_).read())
            < 2_usize)
            || (((vec_elem!(
                this,
                text_,
                (field!(this, position_).read()).wrapping_add(1_usize)
            )
            .read()) as i32)
                != ((']' as i8) as i32))
        {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_1(
                        __p.clone(),
                        if (c as i32) == ((':' as i8) as i32) {
                            error_ctype_46.with(|rc| *rc.borrow())
                        } else {
                            error_collate_45.with(|rc| *rc.borrow())
                        },
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        field!(this, position_).write({ (field!(this, position_).read()).wrapping_add(2_usize) });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_regex_scanner_char_>) {
        let _a0 = _a0.as_pointer();
        field!(this, token).write({ (*_a0.upgrade().deref()).token });
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
        field!(this, text_)
            .write(field!(_a0, text_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text_)));
            }
        });
        field!(this, position_).write({ (*_a0.upgrade().deref()).position_ });
        field!(this, flags_).write({ (*_a0.upgrade().deref()).flags_ });
        field!(this, special_)
            .write(field!(_a0, special_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, special_)));
            }
        });
        field!(this, state_).write({ (*_a0.upgrade().deref()).state_ });
        field!(this, at_bracket_start_).write({ (*_a0.upgrade().deref()).at_bracket_start_ });
    }
}
pub type std___cpp2rust_regex_compiler_std_regex_traits_char___last_item = i32;
pub const std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_none:
    std___cpp2rust_regex_compiler_std_regex_traits_char___last_item = 0;
pub const std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character:
    std___cpp2rust_regex_compiler_std_regex_traits_char___last_item = 1;
pub const std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_char_class:
    std___cpp2rust_regex_compiler_std_regex_traits_char___last_item = 2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_regex_compiler_std_regex_traits_char___sequence {
    #[offset(0)]
    pub start: i64,
    #[offset(8)]
    pub end: i64,
}
impl std___cpp2rust_regex_compiler_std_regex_traits_char___sequence {
    pub fn constructor_1(this: Ptr<Self>, mut id: i64) {
        field!(this, start).write(id);
        field!(this, end).write(id);
    }
    pub fn constructor_2(this: Ptr<Self>, mut start: i64, mut end: i64) {
        field!(this, start).write(start);
        field!(this, end).write(end);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(256)]
pub struct std___cpp2rust_regex_compiler_std_regex_traits_char__ {
    #[offset(0)]
    #[byte_size(16)]
    pub automaton: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___,
    #[offset(16)]
    flags_: std_regex_constants_syntax_option_type,
    #[offset(24)]
    #[byte_size(128)]
    scanner_: std___cpp2rust_regex_scanner_char_,
    #[offset(152)]
    #[byte_size(32)]
    value_: Vec<i8>,
    #[offset(184)]
    #[byte_size(24)]
    stack_: CxxVector<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>,
    #[offset(208)]
    #[byte_size(24)]
    open_: CxxVector<u64>,
    #[offset(232)]
    #[byte_size(24)]
    copies_: CxxVector<i64>,
}
impl std___cpp2rust_regex_compiler_std_regex_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        text: LvalueRef<Const<Vec<i8>>>,
        mut flags: std_regex_constants_syntax_option_type,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) {
        let text = text.const_cast();
        let traits = traits.const_cast();
        {
            temporary!(__tmp_41: Value<std_regex_constants_syntax_option_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_41 = Rc::new(RefCell::new({
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::validate(flags)
                    }))
                );
                make_shared_13(
                    field_ptr!(this, automaton),
                    RvalueRef::bind(__tmp_41.as_pointer()),
                    LvalueRef::bind((traits).clone()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, automaton)));
            }
        });
        field!(this, flags_)
            .write({ std___cpp2rust_regex_compiler_std_regex_traits_char__::validate(flags) });
        std___cpp2rust_regex_scanner_char_::constructor_1(
            field_ptr!(this, scanner_),
            LvalueRef::bind((text).clone()),
            { std___cpp2rust_regex_compiler_std_regex_traits_char__::validate(flags) },
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, scanner_)));
            }
        });
        field!(this, value_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value_)));
            }
        });
        CxxVector::construct(field_ptr!(this, stack_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stack_)));
            }
        });
        CxxVector::construct(field_ptr!(this, open_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, open_)));
            }
        });
        CxxVector::construct(field_ptr!(this, copies_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, copies_)));
            }
        });
        object!(
            all,
            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1({
                std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                    LvalueRef::bind({
                        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                    }),
                    std___cpp2rust_regex_opcode_subexpr_begin,
                    -1_i32 as i64,
                    -1_i32 as i64,
                    {
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::begin_subexpression(
                            LvalueRef::bind(this.clone()),
                        )
                    },
                    false,
                )
            })
        );
        {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::disjunction(LvalueRef::bind(
                this.clone(),
            ))
        };
        if !({
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_eof,
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_1(
                        __p.clone(),
                        5 as std_regex_constants_error_type,
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        {
            temporary!(__tmp_42: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_42 = Rc::new(RefCell::new({
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(
                            this.clone(),
                        ))
                    }))
                );
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(all.as_pointer()),
                    LvalueRef::bind(__tmp_42.as_pointer()),
                )
            }
        };
        {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(all.as_pointer()),
                {
                    std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                        LvalueRef::bind({
                            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                        }),
                        std___cpp2rust_regex_opcode_subexpr_end,
                        -1_i32 as i64,
                        -1_i32 as i64,
                        {
                            std___cpp2rust_regex_compiler_std_regex_traits_char__::end_subexpression(
                                LvalueRef::bind(this.clone()),
                            )
                        },
                        false,
                    )
                },
            )
        };
        {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(all.as_pointer()),
                {
                    std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                        LvalueRef::bind({
                            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                        }),
                        std___cpp2rust_regex_opcode_accept,
                        -1_i32 as i64,
                        -1_i32 as i64,
                        0_usize,
                        false,
                    )
                },
            )
        };
        {
            std___cpp2rust_regex_automaton_std_regex_traits_char__::eliminate_dummies(
                LvalueRef::bind({
                    std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                }),
            )
        };
    }
    fn validate(
        mut flags: std_regex_constants_syntax_option_type,
    ) -> std_regex_constants_syntax_option_type {
        let mut grammar: std_regex_constants_syntax_option_type = {
            operator_bitand_29(flags, {
                operator_bitor_30(
                    {
                        operator_bitor_30(
                            {
                                operator_bitor_30(
                                    {
                                        operator_bitor_30(
                                            {
                                                operator_bitor_30(
                                                    16 as std_regex_constants_syntax_option_type,
                                                    32 as std_regex_constants_syntax_option_type,
                                                )
                                            },
                                            64 as std_regex_constants_syntax_option_type,
                                        )
                                    },
                                    128 as std_regex_constants_syntax_option_type,
                                )
                            },
                            256 as std_regex_constants_syntax_option_type,
                        )
                    },
                    512 as std_regex_constants_syntax_option_type,
                )
            })
        };
        if (grammar as u32) == 0_u32 {
            return { operator_bitor_30(flags, 16 as std_regex_constants_syntax_option_type) };
        }
        if ((grammar as u32) & ((grammar as u32).wrapping_sub(1_u32))) != 0_u32 {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_2(
                        __p.clone(),
                        std_regex_constants_error_type___cpp2rust_error_grammar,
                        Ptr::<i8>::from_string_literal(b"conflicting grammar options"),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return flags;
    }
    fn begin_subexpression(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        let mut index : usize = field!(  { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) }   , subexpressions) .with_mut(|__v| __v. postfix_inc ()) ;
        CxxVector::push_back((field_ptr!(this, open_)).bind_lvalue(), index as u64);
        return index;
    }
    fn end_subexpression(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        let mut index: usize = (({ ((*this.upgrade().deref()).open_).back() }).read()) as usize;
        CxxVector::pop_back((field_ptr!(this, open_)).bind_lvalue());
        return index;
    }
    fn push(
        this: LvalueRef<Self>,
        mut s: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
    ) {
        let this = this.as_pointer();
        CxxVector::push_back((field_ptr!(this, stack_)).bind_lvalue(), s);
    }
    fn pop(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_regex_compiler_std_regex_traits_char___sequence {
        let this = this.as_pointer();
        let mut top: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
            *({ ((*this.upgrade().deref()).stack_).back() })
                .upgrade()
                .deref();
        CxxVector::pop_back((field_ptr!(this, stack_)).bind_lvalue());
        return top;
    }
    fn append_7(
        this: LvalueRef<Self>,
        to: LvalueRef<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>,
        mut id: i64,
    ) {
        let this = this.as_pointer();
        let to = to.as_pointer();
        let __rhs = id;
        field!( { ((*( { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) } ) .upgrade().deref()) . states ).element(   field!(to, end).read() as usize    ) }  , next) .write( __rhs ) ;
        field!(to, end).write(id);
    }
    fn append_8(
        this: LvalueRef<Self>,
        to: LvalueRef<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>,
        s: LvalueRef<Const<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    ) {
        let this = this.as_pointer();
        let to = to.as_pointer();
        let s = s.const_cast();
        let __rhs = field!(s, start).read();
        field!( { ((*( { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) } ) .upgrade().deref()) . states ).element(   field!(to, end).read() as usize    ) }  , next) .write( __rhs ) ;
        field!(to, end).write(field!(s, end).read());
    }
    fn clone(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    ) -> std___cpp2rust_regex_compiler_std_regex_traits_char___sequence {
        let this = this.as_pointer();
        let s = s.const_cast();
        {
            temporary!(__tmp_43: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_43 = Rc::new(RefCell::new(-1_i32 as i64)));
                throwing_vector_resize_81(
                    LvalueRef::bind(field_ptr!(this, copies_)),
                    {
                        ((*( { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) } ) .upgrade().deref()) . states ).size()
                    },
                    LvalueRef::bind(__tmp_43.as_pointer()),
                )
            }
        };
        object!(mut pending, CxxVector<i64>, |pending| CxxVector::construct(
            pending,
            (1_usize, field!(s, start).read())
        ));
        object!(mut originals, CxxVector<i64>, |originals| {
            CxxVector::construct(originals, ())
        });
        'loop_: while !((pending).empty()) {
            let mut id: i64 = (pending).back().read();
            CxxVector::pop_back(&mut pending);
            if (({ ((*this.upgrade().deref()).copies_).element(id as usize) }).read())
                != (-1_i32 as i64)
            {
                continue 'loop_;
            }
            let state : Value<std___cpp2rust_regex_state > = Rc::new(RefCell::new( *({ ((*( { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) } ) .upgrade().deref()) . states ).element(   id as usize    ) }) .upgrade().deref()  )) ;
            let __rhs = {
                std___cpp2rust_regex_automaton_std_regex_traits_char__::insert_state(
                    LvalueRef::bind({
                        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                    }),
                    LvalueRef::bind(state.as_pointer()),
                )
            };
            ({ ((*this.upgrade().deref()).copies_).element(id as usize) }).write(__rhs);
            CxxVector::push_back(&mut originals, id);
            if ({ std___cpp2rust_regex_state::has_alt(LvalueRef::bind(state.as_pointer())) })
                && ({ (*state.borrow()).alt } != (-1_i32 as i64))
            {
                CxxVector::push_back(&mut pending, { (*state.borrow()).alt });
            }
            if ({ id } != { field!(s, end).read() })
                && ({ (*state.borrow()).next } != (-1_i32 as i64))
            {
                CxxVector::push_back(&mut pending, { (*state.borrow()).next });
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (originals).size() {
                'for_body: {
                    let mut id: i64 = {
                        let mut __tmp_44 = { ((originals).element(i).read()) as usize };
                        { ((*this.upgrade().deref()).copies_).element(__tmp_44) }
                    }
                    .read();
                    let state : Value<std___cpp2rust_regex_state > = Rc::new(RefCell::new( *({ ((*( { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) } ) .upgrade().deref()) . states ).element(   id as usize    ) }) .upgrade().deref()  )) ;
                    if { (*state.borrow()).next } != (-1_i32 as i64) {
                        let __rhs = ({
                            ((*this.upgrade().deref()).copies_)
                                .element({ (*state.borrow()).next } as usize)
                        })
                        .read();
                        (*state.borrow_mut()).next = __rhs;
                    }
                    if ({
                        std___cpp2rust_regex_state::has_alt(LvalueRef::bind(state.as_pointer()))
                    }) && ({ (*state.borrow()).alt } != (-1_i32 as i64))
                    {
                        let __rhs = ({
                            ((*this.upgrade().deref()).copies_)
                                .element({ (*state.borrow()).alt } as usize)
                        })
                        .read();
                        (*state.borrow_mut()).alt = __rhs;
                    }
                    let __rhs = *state.borrow();
                    ({ ((*( { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) } ) .upgrade().deref()) . states ).element(   id as usize    ) }) .write( __rhs ) ;
                }
                i.prefix_inc();
            }
        }
        object!(
            copy,
            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_2(
                ({ ((*this.upgrade().deref()).copies_).element(field!(s, start).read() as usize) })
                    .read(),
                ({ ((*this.upgrade().deref()).copies_).element(field!(s, end).read() as usize) })
                    .read()
            )
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (originals).size() {
                'for_body: {
                    {
                        let mut __tmp_45 = { ((originals).element(i).read()) as usize };
                        { ((*this.upgrade().deref()).copies_).element(__tmp_45) }
                    }
                    .write(-1_i32 as i64);
                }
                i.prefix_inc();
            }
        }
        return *copy.borrow();
    }
    fn accept(this: LvalueRef<Self>, mut token: std___cpp2rust_regex_token) -> bool {
        let this = this.as_pointer();
        if field!(field!(this, scanner_), token).read() != token {
            return false;
        }
        {
            temporary!(__tmp_46: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_47: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_46 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                        field_ref!(field_ptr!(this, scanner_), value).decay()
                    )))
                );
                temporary!(
                    __tmp_47 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                        (field_ref!(field_ptr!(this, scanner_), value).decay()).to_last()
                    )))
                );
                basic_string_assign_82(
                    LvalueRef::bind(field_ref!(this, value_).as_pointer()),
                    ParameterObject::bind(__tmp_46.as_pointer()),
                    ParameterObject::bind(__tmp_47.as_pointer()),
                )
            }
        };
        {
            std___cpp2rust_regex_scanner_char_::advance(LvalueRef::bind(field_ptr!(this, scanner_)))
        };
        return true;
    }
    fn number(this: LvalueRef<Self>, mut radix: i32) -> i32 {
        let this = this.as_pointer();
        let n: Value<i32> = Rc::new(RefCell::new(0));
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (((*this.upgrade().deref()).value_).len() - 1) {
                'for_body: {
                    if (::libcc2rs::mul_overflow({ *n.borrow() }, radix, n.as_pointer()))
                        || (::libcc2rs::add_overflow(
                            { *n.borrow() },
                            {
                                std_regex_traits_char_::value(
                                    LvalueRef::bind(field_ptr!(
                                        {
                                            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                                        },
                                        traits
                                    )),
                                    vec_elem!(this, value_, i).read(),
                                    radix,
                                )
                            },
                            n.as_pointer(),
                        ))
                    {
                        ::libcc2rs::throw(
                            {
                                let __p = Ptr::alloc(
                                    <std_regex_error as ZeroInitialization>::zero_init(),
                                );
                                std_regex_error::constructor_2(
                                    __p.clone(),
                                    3 as std_regex_constants_error_type,
                                    Ptr::<i8>::from_string_literal(b"invalid back reference"),
                                );
                                __p
                            },
                            "regex_error",
                            [
                                ("St11regex_error", |__p| Box::new(__p)),
                                ("St13runtime_error", |__p| {
                                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                                }),
                                ("St9exception", |__p| {
                                    Box::new((__p).map_non_null(|__p| {
                                        field_ptr!(field_ptr!(__p, __base), __base)
                                    }))
                                }),
                            ],
                        );
                    }
                }
                i.prefix_inc();
            }
        }
        return *n.borrow();
    }
    fn disjunction(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::alternative(LvalueRef::bind(
                this.clone(),
            ))
        };
        'loop_: while {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_or_,
            )
        } {
            let left: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence> =
                Rc::new(RefCell::new({
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(
                        this.clone(),
                    ))
                }));
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::alternative(LvalueRef::bind(
                    this.clone(),
                ))
            };
            let right: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence> =
                Rc::new(RefCell::new({
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(
                        this.clone(),
                    ))
                }));
            let mut end: i64 = {
                std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                    LvalueRef::bind({
                        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                    }),
                    std___cpp2rust_regex_opcode_dummy,
                    -1_i32 as i64,
                    -1_i32 as i64,
                    0_usize,
                    false,
                )
            };
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(left.as_pointer()),
                    end,
                )
            };
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(right.as_pointer()),
                    end,
                )
            };
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<
                            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_2(__v.as_pointer(),   { std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(  { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) }   ) , std___cpp2rust_regex_opcode_alternative , { (*right.borrow()) . start  } , { (*left.borrow()) . start  } , 0_usize , false , ) }   , end ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            };
        }
    }
    fn alternative(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            all,
            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1({
                std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                    LvalueRef::bind({
                        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                    }),
                    std___cpp2rust_regex_opcode_dummy,
                    -1_i32 as i64,
                    -1_i32 as i64,
                    0_usize,
                    false,
                )
            })
        );
        'loop_: while {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::term(LvalueRef::bind(
                this.clone(),
            ))
        } {
            {
                temporary!(__tmp_48: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __object = this.clone();
                    temporary!(
                        __tmp_48 = Rc::new(RefCell::new({
                            std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(
                                LvalueRef::bind(this.clone()),
                            )
                        }))
                    );
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(all.as_pointer()),
                        LvalueRef::bind(__tmp_48.as_pointer()),
                    )
                }
            };
        }
        ({
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(all.as_pointer()),
                {
                    std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                        LvalueRef::bind({
                            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                        }),
                        std___cpp2rust_regex_opcode_dummy,
                        -1_i32 as i64,
                        -1_i32 as i64,
                        0_usize,
                        false,
                    )
                },
            )
        });
        {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                LvalueRef::bind(this.clone()),
                { *all.borrow() },
            )
        };
    }
    fn term(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::assertion(LvalueRef::bind(
                this.clone(),
            ))
        } {
            return true;
        }
        if !({
            std___cpp2rust_regex_compiler_std_regex_traits_char__::atom(LvalueRef::bind(
                this.clone(),
            ))
        }) {
            return false;
        }
        'loop_: while {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::quantifier(LvalueRef::bind(
                this.clone(),
            ))
        } {}
        return true;
    }
    fn assertion(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_line_begin,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<
                            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(__v.as_pointer(),   { std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(  { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) }   ) , std___cpp2rust_regex_opcode_line_begin ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) }   ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_line_end,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<
                            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(__v.as_pointer(),   { std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(  { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) }   ) , std___cpp2rust_regex_opcode_line_end ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) }   ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_word_bound,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<
                            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(__v.as_pointer(),   { std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(  { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) }   ) , std___cpp2rust_regex_opcode_word_boundary ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize ,   ( ( vec_elem!(this , value_, 0_usize ) .read() ) as i32 ) == ( ( 'n' as i8 ) as i32 )   , ) }   ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_subexpr_lookahead_begin,
            )
        } {
            let mut negated: bool =
                ((vec_elem!(this, value_, 0_usize).read()) as i32) == (('n' as i8) as i32);
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::disjunction(LvalueRef::bind(
                    this.clone(),
                ))
            };
            if !({
                std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_subexpr_end,
                )
            }) {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                        std_regex_error::constructor_1(
                            __p.clone(),
                            5 as std_regex_constants_error_type,
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                );
            }
            let inner: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence> =
                Rc::new(RefCell::new({
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(
                        this.clone(),
                    ))
                }));
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(inner.as_pointer()),
                    {
                        std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                            LvalueRef::bind({
                                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                            }),
                            std___cpp2rust_regex_opcode_accept,
                            -1_i32 as i64,
                            -1_i32 as i64,
                            0_usize,
                            false,
                        )
                    },
                )
            };
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<
                            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(__v.as_pointer(),   { std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(  { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) }   ) , std___cpp2rust_regex_opcode_lookahead ,   - 1_i32 as i64   , { (*inner.borrow()) . start  } , 0_usize , negated , ) }   ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            };
        } else {
            return false;
        }
        return true;
    }
    fn lazy(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return ((({
            operator_bitand_29(
                field!(this, flags_).read(),
                16 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32)
            && ({
                std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_opt,
                )
            });
    }
    fn repeat(this: LvalueRef<Self>, mut next: i64, mut alt: i64, mut is_lazy: bool) -> i64 {
        let this = this.as_pointer();
        return {
            std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                LvalueRef::bind({
                    std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                }),
                std___cpp2rust_regex_opcode_repeat,
                next,
                alt,
                0_usize,
                is_lazy,
            )
        };
    }
    fn quantifier(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_closure0,
            )
        } {
            let mut is_lazy: bool = {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::lazy(LvalueRef::bind(
                    this.clone(),
                ))
            };
            let body: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence> =
                Rc::new(RefCell::new({
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(
                        this.clone(),
                    ))
                }));
            object!(
                loop_,
                std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1({
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::repeat(
                        LvalueRef::bind(this.clone()),
                        -1_i32 as i64,
                        { (*body.borrow()).start },
                        is_lazy,
                    )
                })
            );
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(body.as_pointer()),
                    LvalueRef::bind(loop_.as_pointer()),
                )
            };
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(this.clone()),
                    { *loop_.borrow() },
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_closure1,
            )
        } {
            let mut is_lazy: bool = {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::lazy(LvalueRef::bind(
                    this.clone(),
                ))
            };
            let body: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence> =
                Rc::new(RefCell::new({
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(
                        this.clone(),
                    ))
                }));
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(body.as_pointer()),
                    {
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::repeat(
                            LvalueRef::bind(this.clone()),
                            -1_i32 as i64,
                            { (*body.borrow()).start },
                            is_lazy,
                        )
                    },
                )
            };
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(this.clone()),
                    { *body.borrow() },
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_opt,
            )
        } {
            let mut is_lazy: bool = {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::lazy(LvalueRef::bind(
                    this.clone(),
                ))
            };
            let body: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence> =
                Rc::new(RefCell::new({
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(
                        this.clone(),
                    ))
                }));
            let mut end: i64 = {
                std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                    LvalueRef::bind({
                        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                    }),
                    std___cpp2rust_regex_opcode_dummy,
                    -1_i32 as i64,
                    -1_i32 as i64,
                    0_usize,
                    false,
                )
            };
            object!(
                optional,
                std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1({
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::repeat(
                        LvalueRef::bind(this.clone()),
                        -1_i32 as i64,
                        { (*body.borrow()).start },
                        is_lazy,
                    )
                })
            );
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(body.as_pointer()),
                    end,
                )
            };
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(optional.as_pointer()),
                    end,
                )
            };
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(this.clone()),
                    { *optional.borrow() },
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_interval_begin,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::interval(LvalueRef::bind(
                    this.clone(),
                ))
            };
        } else {
            return false;
        }
        return true;
    }
    fn interval(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !({
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_dup_count,
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_1(
                        __p.clone(),
                        7 as std_regex_constants_error_type,
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        let body: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence> =
            Rc::new(RefCell::new({
                std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(
                    this.clone(),
                ))
            }));
        object!(
            all,
            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1({
                std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                    LvalueRef::bind({
                        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                    }),
                    std___cpp2rust_regex_opcode_dummy,
                    -1_i32 as i64,
                    -1_i32 as i64,
                    0_usize,
                    false,
                )
            })
        );
        let mut least: i64 = ({
            std___cpp2rust_regex_compiler_std_regex_traits_char__::number(
                LvalueRef::bind(this.clone()),
                10,
            )
        }) as i64;
        let mut optional: i64 = 0_i64;
        let mut unbounded: bool = false;
        if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_comma,
            )
        } {
            if {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_dup_count,
                )
            } {
                optional = (({
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        10,
                    )
                }) as i64)
                    - least;
            } else {
                unbounded = true;
            }
        }
        if !({
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_interval_end,
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_1(
                        __p.clone(),
                        6 as std_regex_constants_error_type,
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        let mut is_lazy: bool = {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::lazy(LvalueRef::bind(
                this.clone(),
            ))
        };
        {
            let mut i: i64 = 0_i64;
            'loop_: while i < least {
                'for_body: {
                    {
                        temporary!(__tmp_49: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __object = this.clone();
                            temporary!(
                                __tmp_49 = Rc::new(RefCell::new({
                                    std___cpp2rust_regex_compiler_std_regex_traits_char__::clone(
                                        LvalueRef::bind(this.clone()),
                                        LvalueRef::bind(body.as_pointer()),
                                    )
                                }))
                            );
                            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(all.as_pointer()),
                                LvalueRef::bind(__tmp_49.as_pointer()),
                            )
                        }
                    };
                }
                i.prefix_inc();
            }
        }
        if unbounded {
            let copy: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence> =
                Rc::new(RefCell::new({
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::clone(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(body.as_pointer()),
                    )
                }));
            object!(
                loop_,
                std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1({
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::repeat(
                        LvalueRef::bind(this.clone()),
                        -1_i32 as i64,
                        { (*copy.borrow()).start },
                        is_lazy,
                    )
                })
            );
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(copy.as_pointer()),
                    LvalueRef::bind(loop_.as_pointer()),
                )
            };
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(all.as_pointer()),
                    LvalueRef::bind(loop_.as_pointer()),
                )
            };
        } else {
            if optional < 0_i64 {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                        std_regex_error::constructor_1(
                            __p.clone(),
                            7 as std_regex_constants_error_type,
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                );
            }
            let mut end: i64 = {
                std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                    LvalueRef::bind({
                        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                    }),
                    std___cpp2rust_regex_opcode_dummy,
                    -1_i32 as i64,
                    -1_i32 as i64,
                    0_usize,
                    false,
                )
            };
            {
                let mut i: i64 = 0_i64;
                'loop_: while i < optional {
                    'for_body: {
                        let mut copy : std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =   { std___cpp2rust_regex_compiler_std_regex_traits_char__::clone ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( body .as_pointer() ) , ) }   ;
                        {
                            temporary!(__tmp_50: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                let __object = this.clone();
                                temporary!(__tmp_50, std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_2(__tmp_50.as_pointer(),   { std___cpp2rust_regex_compiler_std_regex_traits_char__::repeat ( LvalueRef::bind(this.clone()) , end , copy . start , is_lazy , ) }   , copy . end ) );
                                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                                    LvalueRef::bind(__object),
                                    LvalueRef::bind(all.as_pointer()),
                                    LvalueRef::bind(__tmp_50.as_pointer()),
                                )
                            }
                        };
                    }
                    i.prefix_inc();
                }
            }
            ({
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(all.as_pointer()),
                    end,
                )
            });
        }
        ({
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                LvalueRef::bind(this.clone()),
                { *all.borrow() },
            )
        });
    }
    fn push_matcher(
        this: LvalueRef<Self>,
        matcher: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    ) {
        let this = this.as_pointer();
        let matcher = matcher.const_cast();
        CxxVector::push_back((field_ptr!(  { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) }   , matchers) ).bind_lvalue(), ((matcher ).clone()).bind_lvalue_const()) ;
        {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                LvalueRef::bind(this.clone()),
                {
                    let __v: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(
                        __v.as_pointer(),
                        {
                            std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                                LvalueRef::bind({
                                    std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                                }),
                                std___cpp2rust_regex_opcode_match,
                                -1_i32 as i64,
                                -1_i32 as i64,
                                {
                                    ( ((*( { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) } ) .upgrade().deref()) . matchers ).size() ) . wrapping_sub ( 1_usize )
                                },
                                false,
                            )
                        },
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        };
    }
    fn group(
        this: LvalueRef<Self>,
        all: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
        mut captures: bool,
    ) {
        let this = this.as_pointer();
        let all: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence> =
            Rc::new(RefCell::new(all));
        {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::disjunction(LvalueRef::bind(
                this.clone(),
            ))
        };
        if !({
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_subexpr_end,
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_1(
                        __p.clone(),
                        5 as std_regex_constants_error_type,
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        {
            temporary!(__tmp_51: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_51 = Rc::new(RefCell::new({
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(
                            this.clone(),
                        ))
                    }))
                );
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(all.as_pointer()),
                    LvalueRef::bind(__tmp_51.as_pointer()),
                )
            }
        };
        if captures {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(all.as_pointer()),
                    {
                        std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                            LvalueRef::bind({
                                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                            }),
                            std___cpp2rust_regex_opcode_subexpr_end,
                            -1_i32 as i64,
                            -1_i32 as i64,
                            {
                                std___cpp2rust_regex_compiler_std_regex_traits_char__::end_subexpression ( LvalueRef::bind(this.clone()) , )
                            },
                            false,
                        )
                    },
                )
            };
        }
        ({
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                LvalueRef::bind(this.clone()),
                { *all.borrow() },
            )
        });
    }
    fn atom(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_anychar,
            )
        } {
            {
                temporary!(__tmp_52: Value<std___cpp2rust_regex_matcher_std_regex_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __object = this.clone();
                    temporary!(
                        __tmp_52,
                        std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_1(
                            __tmp_52.as_pointer(),
                            if (({
                                operator_bitand_29(
                                    field!(this, flags_).read(),
                                    16 as std_regex_constants_syntax_option_type,
                                )
                            }) as u32)
                                != 0_u32
                            {
                                std___cpp2rust_regex_matcher_kind_any_ecma
                            } else {
                                std___cpp2rust_regex_matcher_kind_any_posix
                            },
                            field!(this, flags_).read()
                        )
                    );
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::push_matcher(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(__tmp_52.as_pointer()),
                    )
                }
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::character(LvalueRef::bind(
                this.clone(),
            ))
        } {
            object!(
                matcher,
                std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_1(
                    std___cpp2rust_regex_matcher_kind_character,
                    field!(this, flags_).read()
                )
            );
            let __rhs = {
                std___cpp2rust_regex_matcher_std_regex_traits_char__::translate(
                    LvalueRef::bind(matcher.as_pointer()),
                    vec_elem!(this, value_, 0_usize).read(),
                    LvalueRef::bind(field_ptr!(
                        {
                            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                        },
                        traits
                    )),
                )
            };
            (*matcher.borrow_mut()).character = __rhs;
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push_matcher(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(matcher.as_pointer()),
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_backref,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::back_reference(
                    LvalueRef::bind(this.clone()),
                    ({
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::number(
                            LvalueRef::bind(this.clone()),
                            10,
                        )
                    }) as usize,
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_quoted_class,
            )
        } {
            object!(
                matcher,
                std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_1(
                    std___cpp2rust_regex_matcher_kind_bracket,
                    field!(this, flags_).read()
                )
            );
            let __rhs = {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::is_upper(
                    vec_elem!(this, value_, 0_usize).read(),
                )
            };
            (*matcher.borrow_mut()).negated = __rhs;
            {
                std___cpp2rust_regex_matcher_std_regex_traits_char__::add_class(
                    LvalueRef::bind(matcher.as_pointer()),
                    LvalueRef::bind(field_ref!(this, value_).as_pointer()),
                    LvalueRef::bind(field_ptr!(
                        {
                            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                        },
                        traits
                    )),
                    false,
                )
            };
            {
                std___cpp2rust_regex_matcher_std_regex_traits_char__::fill_cache(
                    LvalueRef::bind(matcher.as_pointer()),
                    LvalueRef::bind(field_ptr!(
                        {
                            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                        },
                        traits
                    )),
                )
            };
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push_matcher(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(matcher.as_pointer()),
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_subexpr_no_group_begin,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::group(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<
                            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(__v.as_pointer(),   { std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(  { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) }   ) , std___cpp2rust_regex_opcode_dummy ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) }   ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    false,
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_subexpr_begin,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::group(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<
                            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(__v.as_pointer(),   { std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(  { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) }   ) , std___cpp2rust_regex_opcode_subexpr_begin ,   - 1_i32 as i64   ,   - 1_i32 as i64   ,   { std___cpp2rust_regex_compiler_std_regex_traits_char__::begin_subexpression ( LvalueRef::bind(this.clone()) , ) }   , false , ) }   ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    true,
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_bracket_neg_begin,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::bracket(
                    LvalueRef::bind(this.clone()),
                    true,
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_bracket_begin,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::bracket(
                    LvalueRef::bind(this.clone()),
                    false,
                )
            };
        } else {
            return false;
        }
        return true;
    }
    fn back_reference(this: LvalueRef<Self>, mut index: usize) {
        let this = this.as_pointer();
        if (({
            operator_bitand_29(
                field!(this, flags_).read(),
                1024 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_2(
                        __p.clone(),
                        11 as std_regex_constants_error_type,
                        Ptr::<i8>::from_string_literal(
                            b"Unexpected back-reference in polynomial mode.",
                        ),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        if   index >= field!(  { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) }   , subexpressions).read()   { ::libcc2rs::throw({ let __p = Ptr::alloc(<std_regex_error  as ZeroInitialization>::zero_init()); std_regex_error::constructor_2(__p.clone(),  3 as std_regex_constants_error_type   , Ptr::<i8 >::from_string_literal(b"Back-reference index exceeds current sub-expression count." ) ) ;
__p } , "regex_error", [("St11regex_error", |__p| Box::new(__p)), ("St13runtime_error", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))), ]) ;
}
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).open_).size() {
                'for_body: {
                    if index
                        == ((({ ((*this.upgrade().deref()).open_).element(i) }).read()) as usize)
                    {
                        ::libcc2rs::throw(
                            {
                                let __p = Ptr::alloc(
                                    <std_regex_error as ZeroInitialization>::zero_init(),
                                );
                                std_regex_error::constructor_2(
                                    __p.clone(),
                                    3 as std_regex_constants_error_type,
                                    Ptr::<i8>::from_string_literal(
                                        b"Back-reference referred to an opened sub-expression.",
                                    ),
                                );
                                __p
                            },
                            "regex_error",
                            [
                                ("St11regex_error", |__p| Box::new(__p)),
                                ("St13runtime_error", |__p| {
                                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                                }),
                                ("St9exception", |__p| {
                                    Box::new((__p).map_non_null(|__p| {
                                        field_ptr!(field_ptr!(__p, __base), __base)
                                    }))
                                }),
                            ],
                        );
                    }
                }
                i.prefix_inc();
            }
        }
        ({
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                LvalueRef::bind(this.clone()),
                {
                    let __v: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(
                        __v.as_pointer(),
                        {
                            std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                                LvalueRef::bind({
                                    std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                                }),
                                std___cpp2rust_regex_opcode_backref,
                                -1_i32 as i64,
                                -1_i32 as i64,
                                index,
                                false,
                            )
                        },
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        });
    }
    fn is_upper(mut c: i8) -> bool {
        return ((c as i32) >= (('A' as i8) as i32)) && ((c as i32) <= (('Z' as i8) as i32));
    }
    fn character(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_oct_num,
            )
        } {
            let mut c: i32 = {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::number(
                    LvalueRef::bind(this.clone()),
                    8,
                )
            };
            {
                basic_string_assign_80(
                    LvalueRef::bind(field_ref!(this, value_).as_pointer()),
                    1_usize,
                    c as i8,
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_hex_num,
            )
        } {
            let mut c: i32 = {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::number(
                    LvalueRef::bind(this.clone()),
                    16,
                )
            };
            {
                basic_string_assign_80(
                    LvalueRef::bind(field_ref!(this, value_).as_pointer()),
                    1_usize,
                    c as i8,
                )
            };
        } else {
            return {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_ord_char,
                )
            };
        }
        return true;
    }
    fn bracket(this: LvalueRef<Self>, mut negated: bool) {
        let this = this.as_pointer();
        object!(
            matcher,
            std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_1(
                std___cpp2rust_regex_matcher_kind_bracket,
                field!(this, flags_).read()
            )
        );
        (*matcher.borrow_mut()).negated = negated;
        let last: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___last_item> = Rc::new(
            RefCell::new(std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_none),
        );
        let last_character: Value<i8> = Rc::new(RefCell::new(0_i8));
        if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::character(LvalueRef::bind(
                this.clone(),
            ))
        } {
            (*last.borrow_mut()) =
                std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character;
            (*last_character.borrow_mut()) = vec_elem!(this, value_, 0_usize).read();
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_bracket_dash,
            )
        } {
            (*last.borrow_mut()) =
                std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character;
            (*last_character.borrow_mut()) = '-' as i8;
        }
        'loop_: while {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::bracket_item(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(matcher.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
                LvalueRef::bind(last_character.as_pointer()),
            )
        } {}
        ({
            std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(matcher.as_pointer()),
                { *last.borrow() },
                { *last_character.borrow() },
            )
        });
        {
            std___cpp2rust_regex_matcher_std_regex_traits_char__::fill_cache(
                LvalueRef::bind(matcher.as_pointer()),
                LvalueRef::bind(field_ptr!(
                    {
                        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                    },
                    traits
                )),
            )
        };
        {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push_matcher(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(matcher.as_pointer()),
            )
        };
    }
    fn add_last(
        this: LvalueRef<Self>,
        matcher: LvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
        mut last: std___cpp2rust_regex_compiler_std_regex_traits_char___last_item,
        mut last_character: i8,
    ) {
        let this = this.as_pointer();
        let matcher = matcher.as_pointer();
        if last == std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character {
            CxxVector::push_back((field_ptr!(matcher, characters)).bind_lvalue(), {
                std___cpp2rust_regex_matcher_std_regex_traits_char__::translate(
                    LvalueRef::bind((matcher).clone()),
                    last_character,
                    LvalueRef::bind(field_ptr!(
                        {
                            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                        },
                        traits
                    )),
                )
            });
        }
    }
    fn bracket_item(
        this: LvalueRef<Self>,
        matcher: LvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
        last: LvalueRef<std___cpp2rust_regex_compiler_std_regex_traits_char___last_item>,
        last_character: LvalueRef<i8>,
    ) -> bool {
        let this = this.as_pointer();
        let matcher = matcher.as_pointer();
        let last = last.as_pointer();
        let last_character = last_character.as_pointer();
        if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_bracket_end,
            )
        } {
            return false;
        }
        if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_collsymbol,
            )
        } {
            let symbol: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
            let _dtor_symbol = DestroyGuard::new(&symbol);
            {
                std___cpp2rust_regex_matcher_std_regex_traits_char__::add_collating_element(
                    LvalueRef::bind((matcher).clone()),
                    LvalueRef::bind(field_ref!(this, value_).as_pointer()),
                    LvalueRef::bind(field_ptr!(
                        {
                            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                        },
                        traits
                    )),
                    LvalueRef::bind(symbol.as_pointer()),
                )
            };
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((matcher).clone()),
                    last.read(),
                    last_character.read(),
                )
            };
            if ((*symbol.borrow()).len() - 1) == 1_usize {
                last.write(
                    std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character,
                );
                last_character.write({ (*symbol.borrow())[0_usize] });
            } else {
                last.write(
                    std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_char_class,
                );
            }
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_equiv_class_name,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((matcher).clone()),
                    last.read(),
                    last_character.read(),
                )
            };
            last.write(std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_char_class);
            {
                std___cpp2rust_regex_matcher_std_regex_traits_char__::add_equivalence_class(
                    LvalueRef::bind((matcher).clone()),
                    LvalueRef::bind(field_ref!(this, value_).as_pointer()),
                    LvalueRef::bind(field_ptr!(
                        {
                            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                        },
                        traits
                    )),
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_char_class_name,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((matcher).clone()),
                    last.read(),
                    last_character.read(),
                )
            };
            last.write(std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_char_class);
            {
                std___cpp2rust_regex_matcher_std_regex_traits_char__::add_class(
                    LvalueRef::bind((matcher).clone()),
                    LvalueRef::bind(field_ref!(this, value_).as_pointer()),
                    LvalueRef::bind(field_ptr!(
                        {
                            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                        },
                        traits
                    )),
                    false,
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::character(LvalueRef::bind(
                this.clone(),
            ))
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((matcher).clone()),
                    last.read(),
                    last_character.read(),
                )
            };
            last.write(std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character);
            last_character.write(vec_elem!(this, value_, 0_usize).read());
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_bracket_dash,
            )
        } {
            return {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::bracket_dash(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((matcher).clone()),
                    LvalueRef::bind((last).clone()),
                    LvalueRef::bind((last_character).clone()),
                )
            };
        } else if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_quoted_class,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((matcher).clone()),
                    last.read(),
                    last_character.read(),
                )
            };
            last.write(std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_char_class);
            {
                std___cpp2rust_regex_matcher_std_regex_traits_char__::add_class(
                    LvalueRef::bind((matcher).clone()),
                    LvalueRef::bind(field_ref!(this, value_).as_pointer()),
                    LvalueRef::bind(field_ptr!(
                        {
                            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , )
                        },
                        traits
                    )),
                    {
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::is_upper(
                            vec_elem!(this, value_, 0_usize).read(),
                        )
                    },
                )
            };
        } else {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_2(
                        __p.clone(),
                        4 as std_regex_constants_error_type,
                        Ptr::<i8>::from_string_literal(
                            b"Unexpected character within \'[...]\' in regular expression",
                        ),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return true;
    }
    fn bracket_dash(
        this: LvalueRef<Self>,
        matcher: LvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
        last: LvalueRef<std___cpp2rust_regex_compiler_std_regex_traits_char___last_item>,
        last_character: LvalueRef<i8>,
    ) -> bool {
        let this = this.as_pointer();
        let matcher = matcher.as_pointer();
        let last = last.as_pointer();
        let last_character = last_character.as_pointer();
        if {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this.clone()),
                std___cpp2rust_regex_token_bracket_end,
            )
        } {
            {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((matcher).clone()),
                    last.read(),
                    last_character.read(),
                )
            };
            last.write(std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character);
            last_character.write('-' as i8);
            return false;
        }
        if (last.read())
            == std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_char_class
        {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_2(
                        __p.clone(),
                        8 as std_regex_constants_error_type,
                        Ptr::<i8>::from_string_literal(
                            b"Invalid start of \'[x-x]\' range in regular expression",
                        ),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        if (last.read())
            == std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character
        {
            if {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::character(LvalueRef::bind(
                    this.clone(),
                ))
            } {
                {
                    std___cpp2rust_regex_matcher_std_regex_traits_char__::add_range(
                        LvalueRef::bind((matcher).clone()),
                        last_character.read(),
                        vec_elem!(this, value_, 0_usize).read(),
                    )
                };
            } else if {
                std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                    LvalueRef::bind(this.clone()),
                    std___cpp2rust_regex_token_bracket_dash,
                )
            } {
                {
                    std___cpp2rust_regex_matcher_std_regex_traits_char__::add_range(
                        LvalueRef::bind((matcher).clone()),
                        last_character.read(),
                        '-' as i8,
                    )
                };
            } else {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                        std_regex_error::constructor_2(
                            __p.clone(),
                            8 as std_regex_constants_error_type,
                            Ptr::<i8>::from_string_literal(
                                b"Invalid end of \'[x-x]\' range in regular expression",
                            ),
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                );
            }
            last.write(std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_none);
        } else if (({
            operator_bitand_29(
                field!(this, flags_).read(),
                16 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            last.write(std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character);
            last_character.write('-' as i8);
        } else {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_regex_error as ZeroInitialization>::zero_init());
                    std_regex_error::constructor_2(__p.clone(),  8 as std_regex_constants_error_type   , Ptr::<i8 >::from_string_literal(b"Invalid location of \'-\' within \'[...]\' in POSIX regular expression" ) ) ;
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return true;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_regex_compiler_std_regex_traits_char__>>,
    ) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(
            field_ptr!(this, automaton),
            LvalueRef::bind(field_ptr!(_a0, automaton)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, automaton)));
            }
        });
        field!(this, flags_).write(field!(_a0, flags_).read());
        field!(this, scanner_).write(field!(_a0, scanner_).cloned());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, scanner_)));
            }
        });
        field!(this, value_).write(((*_a0.upgrade().deref()).value_).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value_)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, stack_),
            ((field_ptr!(_a0, stack_)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stack_)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, open_),
            ((field_ptr!(_a0, open_)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, open_)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, copies_),
            ((field_ptr!(_a0, copies_)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, copies_)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_regex_compiler_std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(
            field_ptr!(this, automaton),
            RvalueRef::bind(field_ptr!(_a0, automaton)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, automaton)));
            }
        });
        field!(this, flags_).write({ (*_a0.upgrade().deref()).flags_ });
        std___cpp2rust_regex_scanner_char_::constructor_4(
            field_ptr!(this, scanner_),
            RvalueRef::bind(field_ptr!(_a0, scanner_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, scanner_)));
            }
        });
        field!(this, value_)
            .write(field!(_a0, value_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value_)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, stack_),
            ((field_ptr!(_a0, stack_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stack_)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, open_),
            ((field_ptr!(_a0, open_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, open_)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, copies_),
            ((field_ptr!(_a0, copies_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, copies_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_basic_regex_char__std_regex_traits_char__ {
    #[offset(0)]
    flags_: std_regex_constants_syntax_option_type,
    #[offset(4)]
    #[byte_size(1)]
    traits_: std_regex_traits_char_,
    #[offset(8)]
    #[byte_size(16)]
    automaton_: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___,
}
impl std_basic_regex_char__std_regex_traits_char__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut s: Ptr<i8>,
        mut flags: std_regex_constants_syntax_option_type,
    ) {
        field!(this, flags_).write(<std_regex_constants_syntax_option_type>::default());
        field!(this, traits_).write(<std_regex_traits_char_>::default());
        field!(this, automaton_).write(
            <std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>::default(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, automaton_)));
            }
        });
        {
            temporary!(__tmp_53: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_53 = Rc::new(RefCell::new({
                        let mut __bytes = (s).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                std_basic_regex_char__std_regex_traits_char__::compile(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(__tmp_53.as_pointer()),
                    flags,
                )
            }
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    ) {
        let other = other.const_cast();
        field!(this, flags_).write(field!(other, flags_).read());
        field!(this, traits_).write(field!(other, traits_).read());
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(
            field_ptr!(this, automaton_),
            LvalueRef::bind(field_ptr!(other, automaton_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, automaton_)));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: RvalueRef<std_basic_regex_char__std_regex_traits_char__>,
    ) {
        let other = other.as_pointer();
        field!(this, flags_).write({ (*other.upgrade().deref()).flags_ });
        field!(this, traits_).write({ (*other.upgrade().deref()).traits_ });
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(
            field_ptr!(this, automaton_),
            RvalueRef::bind(field_ptr!(other, automaton_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, automaton_)));
            }
        });
    }
    pub fn mark_count(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return if {
            operator_ne_16(
                LvalueRef::bind(field_ptr!(this, automaton_)),
                Ptr::<()>::null().to_any(),
            )
        } {
            (   field!(  { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton_) ) , ) }   , subexpressions).read() as u32   ) . wrapping_sub ( 1_u32 )
        } else {
            0_u32
        };
    }
    pub fn __cpp2rust_automaton(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>>
    {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, automaton_));
    }
    fn compile(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
        mut flags: std_regex_constants_syntax_option_type,
    ) {
        let this = this.as_pointer();
        let s = s.const_cast();
        object!(
            compiler,
            std___cpp2rust_regex_compiler_std_regex_traits_char__::constructor_1(
                LvalueRef::bind((s).clone()),
                flags,
                LvalueRef::bind(field_ptr!(this, traits_))
            )
        );
        assign!(*field_ptr!(this, automaton_) = *field_ptr!(compiler.as_pointer(), automaton));
        field!(this, flags_).write(flags);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_basic_regex_wchar_t__std_regex_traits_wchar_t__ {
    #[offset(0)]
    flags_: std_regex_constants_syntax_option_type,
    #[offset(4)]
    #[byte_size(1)]
    traits_: std_regex_traits_wchar_t_,
    #[offset(8)]
    #[byte_size(16)]
    automaton_: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___,
}
impl std_basic_regex_wchar_t__std_regex_traits_wchar_t__ {
    pub fn constructor_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>>,
    ) {
        let other = other.const_cast();
        field!(this, flags_).write(field!(other, flags_).read());
        field!(this, traits_).write(field!(other, traits_).read());
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_9(
            field_ptr!(this, automaton_),
            LvalueRef::bind(field_ptr!(other, automaton_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, automaton_)));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: RvalueRef<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>,
    ) {
        let other = other.as_pointer();
        field!(this, flags_).write({ (*other.upgrade().deref()).flags_ });
        field!(this, traits_).write({ (*other.upgrade().deref()).traits_ });
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_11(
            field_ptr!(this, automaton_),
            RvalueRef::bind(field_ptr!(other, automaton_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, automaton_)));
            }
        });
    }
    pub fn __cpp2rust_automaton(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>>
    {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, automaton_));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_sub_match_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub first: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub second: Ptr<i8>,
    #[offset(16)]
    pub matched: bool,
}
impl std_sub_match_const_char_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_sub_match_const_char_ptr_ {
    fn default() -> Self {
        {
            std_sub_match_const_char_ptr_ {
                first: Ptr::<i8>::null(),
                second: Ptr::<i8>::null(),
                matched: false,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_sub_match_const_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub first: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub second: Ptr<i32>,
    #[offset(16)]
    pub matched: bool,
}
impl std_sub_match_const_wchar_t_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_sub_match_const_wchar_t_ptr_ {
    fn default() -> Self {
        {
            std_sub_match_const_wchar_t_ptr_ {
                first: Ptr::<i32>::null(),
                second: Ptr::<i32>::null(),
                matched: false,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    pub first: RandomAccessIterator<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub second: RandomAccessIterator<i8>,
    #[offset(16)]
    pub matched: bool,
}
impl std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, first).write(RandomAccessIterator::default());
        field!(this, second).write(RandomAccessIterator::default());
        field!(this, matched).write(false);
    }
    pub fn length(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.const_cast();
        {
            temporary!(__tmp_54: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_55: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return if field!(this, matched).read() {
                {
                    temporary!(
                        __tmp_54,
                        Constructor::construct(
                            __tmp_54.as_pointer(),
                            ((field_ptr!(this, first)).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_55,
                        Constructor::construct(
                            __tmp_55.as_pointer(),
                            ((field_ptr!(this, second)).bind_lvalue_const(),)
                        )
                    );
                    distance_105(
                        ParameterObject::bind(__tmp_54.as_pointer()),
                        ParameterObject::bind(__tmp_55.as_pointer()),
                    )
                }
            } else {
                0_isize
            };
        };
    }
    pub fn str(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            temporary!(__tmp_56: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_57: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_58: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if field!(this, matched).read() {
                {
                    temporary!(
                        __tmp_56,
                        Constructor::construct(
                            __tmp_56.as_pointer(),
                            ((field_ptr!(this, first)).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_57,
                        Constructor::construct(
                            __tmp_57.as_pointer(),
                            ((field_ptr!(this, second)).bind_lvalue_const(),)
                        )
                    );
                    temporary!(__tmp_58 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                    basic_string_construct_72(
                        __return.clone(),
                        ParameterObject::bind(__tmp_56.as_pointer()),
                        ParameterObject::bind(__tmp_57.as_pointer()),
                        LvalueRef::bind(__tmp_58.as_pointer()),
                    )
                };
            } else {
                (__return.clone()).write(vec![0]);
            }
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(144)]
pub struct std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    begin_: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    end_: Ptr<i8>,
    #[offset(16)]
    #[byte_size(8)]
    regex_: Ptr<std_basic_regex_char__std_regex_traits_char__>,
    #[offset(24)]
    flags_: std_regex_constants_match_flag_type,
    #[offset(32)]
    #[byte_size(112)]
    match__: std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
}
impl std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    > {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, match__));
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_regex_iterator_const_char_ptr__char__std_regex_traits_char__> {
        let this = this.as_pointer();
        if ! ( field!((  { std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), matched).read() ) { return LvalueRef ::bind ( (this ).clone() ) ;
}
        let mut previous : Ptr< i8 > = field!((  { std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), second).cloned() ;
        let mut start: Ptr<i8> = (previous).clone();
        if {
            field!((  { std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), first).cloned()
        } == {
            field!((  { std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), second).cloned()
        } {
            if { (start).clone() } == { field!(this, end_).cloned() } {
                field!(this, regex_)
                    .write(Ptr::<std_basic_regex_char__std_regex_traits_char__>::null());
                return LvalueRef::bind((this).clone());
            }
            if {
                regex_search_106(
                    (start).clone(),
                    field!(this, end_).cloned(),
                    LvalueRef::bind(field_ptr!(this, match__)),
                    LvalueRef::bind(field!(this, regex_).cloned()),
                    {
                        operator_bitor_41(
                            {
                                operator_bitor_41(
                                    field!(this, flags_).read(),
                                    32 as std_regex_constants_match_flag_type,
                                )
                            },
                            64 as std_regex_constants_match_flag_type,
                        )
                    },
                )
            } {
                {
                    std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::extend_prefix(
                        LvalueRef::bind(this.clone()),
                        (previous).clone(),
                    )
                };
                return LvalueRef::bind((this).clone());
            }
            start.prefix_inc();
        }
        operator_bitor_assign_44(
            LvalueRef::bind(field_ptr!(this, flags_)),
            128 as std_regex_constants_match_flag_type,
        );
        if {
            regex_search_106(
                (start).clone(),
                field!(this, end_).cloned(),
                LvalueRef::bind(field_ptr!(this, match__)),
                LvalueRef::bind(field!(this, regex_).cloned()),
                field!(this, flags_).read(),
            )
        } {
            {
                std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::extend_prefix(
                    LvalueRef::bind(this.clone()),
                    (previous).clone(),
                )
            };
        } else {
            field!(this, regex_)
                .write(Ptr::<std_basic_regex_char__std_regex_traits_char__>::null());
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_9(
        this: LvalueRef<Self>,
        __return: Ptr<std_regex_iterator_const_char_ptr__char__std_regex_traits_char__>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_regex_iterator_const_char_ptr__char__std_regex_traits_char__> =
            __return.clone();
        __return.write((*this.upgrade().deref()).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::operator_inc_8(
            LvalueRef::bind((this).clone()),
        );
        _returned_old.release();
        return;
    }
    fn extend_prefix(this: LvalueRef<Self>, mut previous: Ptr<i8>) {
        let this = this.as_pointer();
        field!(field!(field!(this, match__), prefix_), first).write((previous).clone());
        field!(field!(field!(this, match__), prefix_), matched).write(
            { field!(field!(field!(this, match__), prefix_), first).cloned() } != {
                field!(field!(field!(this, match__), prefix_), second).cloned()
            },
        );
        field!(field!(this, match__), begin_).write(field!(this, begin_).cloned());
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std_regex_iterator_const_char_ptr__char__std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, begin_).write({ (*_a0.upgrade().deref()).begin_.clone() });
        field!(this, end_).write({ (*_a0.upgrade().deref()).end_.clone() });
        field!(this, regex_).write({ (*_a0.upgrade().deref()).regex_.clone() });
        field!(this, flags_).write({ (*_a0.upgrade().deref()).flags_ });
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___::constructor_5(field_ptr!(this, match__), RvalueRef::bind(field_ptr!(_a0 , match__) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, match__)));
            }
        });
    }
}
impl IteratorTraits for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    type DifferenceType = isize;
    type ValueType =
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
    type Pointer =
        Ptr<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>;
    type Reference = LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    >;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(144)]
pub struct std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    begin_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    end_: Ptr<i32>,
    #[offset(16)]
    #[byte_size(8)]
    regex_: Ptr<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>,
    #[offset(24)]
    flags_: std_regex_constants_match_flag_type,
    #[offset(32)]
    #[byte_size(112)]
    match__: std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
}
impl std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    > {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, match__));
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__> {
        let this = this.as_pointer();
        if ! ( field!((  { std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), matched).read() ) { return LvalueRef ::bind ( (this ).clone() ) ;
}
        let mut previous : Ptr< i32 > = field!((  { std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), second).cloned() ;
        let mut start: Ptr<i32> = (previous).clone();
        if {
            field!((  { std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), first).cloned()
        } == {
            field!((  { std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), second).cloned()
        } {
            if { (start).clone() } == { field!(this, end_).cloned() } {
                field!(this, regex_)
                    .write(Ptr::<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>::null());
                return LvalueRef::bind((this).clone());
            }
            if {
                regex_search_107(
                    (start).clone(),
                    field!(this, end_).cloned(),
                    LvalueRef::bind(field_ptr!(this, match__)),
                    LvalueRef::bind(field!(this, regex_).cloned()),
                    {
                        operator_bitor_41(
                            {
                                operator_bitor_41(
                                    field!(this, flags_).read(),
                                    32 as std_regex_constants_match_flag_type,
                                )
                            },
                            64 as std_regex_constants_match_flag_type,
                        )
                    },
                )
            } {
                {
                    std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::extend_prefix ( LvalueRef::bind(this.clone()) , (previous ).clone() , )
                };
                return LvalueRef::bind((this).clone());
            }
            start.prefix_inc();
        }
        operator_bitor_assign_44(
            LvalueRef::bind(field_ptr!(this, flags_)),
            128 as std_regex_constants_match_flag_type,
        );
        if {
            regex_search_107(
                (start).clone(),
                field!(this, end_).cloned(),
                LvalueRef::bind(field_ptr!(this, match__)),
                LvalueRef::bind(field!(this, regex_).cloned()),
                field!(this, flags_).read(),
            )
        } {
            {
                std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::extend_prefix ( LvalueRef::bind(this.clone()) , (previous ).clone() , )
            };
        } else {
            field!(this, regex_)
                .write(Ptr::<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>::null());
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_9(
        this: LvalueRef<Self>,
        __return: Ptr<std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__> =
            __return.clone();
        __return.write((*this.upgrade().deref()).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::operator_inc_8(
            LvalueRef::bind((this).clone()),
        );
        _returned_old.release();
        return;
    }
    fn extend_prefix(this: LvalueRef<Self>, mut previous: Ptr<i32>) {
        let this = this.as_pointer();
        field!(field!(field!(this, match__), prefix_), first).write((previous).clone());
        field!(field!(field!(this, match__), prefix_), matched).write(
            { field!(field!(field!(this, match__), prefix_), first).cloned() } != {
                field!(field!(field!(this, match__), prefix_), second).cloned()
            },
        );
        field!(field!(this, match__), begin_).write(field!(this, begin_).cloned());
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, begin_).write({ (*_a0.upgrade().deref()).begin_.clone() });
        field!(this, end_).write({ (*_a0.upgrade().deref()).end_.clone() });
        field!(this, regex_).write({ (*_a0.upgrade().deref()).regex_.clone() });
        field!(this, flags_).write({ (*_a0.upgrade().deref()).flags_ });
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___::constructor_5(field_ptr!(this, match__), RvalueRef::bind(field_ptr!(_a0 , match__) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, match__)));
            }
        });
    }
}
impl IteratorTraits for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    type DifferenceType = isize;
    type ValueType =
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___;
    type Pointer =
        Ptr<std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___>;
    type Reference = LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    >;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(144)]
pub struct std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { #[offset(0)] #[byte_size(8)] begin_ : RandomAccessIterator<i8> , #[offset(8)] #[byte_size(8)] end_ : RandomAccessIterator<i8> , #[offset(16)] #[byte_size(8)] regex_ : Ptr< std_basic_regex_char__std_regex_traits_char__ > , #[offset(24)] flags_ : std_regex_constants_match_flag_type , #[offset(32)] #[byte_size(112)] match__ : std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ , }
impl std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , match__) ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ > { let this = this.as_pointer(); if ! ( field!((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), matched).read() ) { return LvalueRef ::bind ( (this ).clone() ) ;
} object!(previous,  RandomAccessIterator<i8>  , |previous| Constructor::construct( previous.clone() , ((field_ptr!((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast() , second) ).bind_lvalue_const(),)) ); ;
;
object!(start,  RandomAccessIterator<i8>  , |start| Constructor::construct( start.clone() , ((previous .as_pointer() ).bind_lvalue_const(),)) ); ;
;
if Cpp17EqualityComparable::is_equal((field_ptr!((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast() , first) ).bind_lvalue_const(), (field_ptr!((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast() , second) ).bind_lvalue_const()) { if Cpp17EqualityComparable::is_equal((start .as_pointer() ).bind_lvalue_const(), (field_ptr!(this , end_) ).bind_lvalue_const()) { field!(this , regex_) .write( Ptr::<std_basic_regex_char__std_regex_traits_char__>::null() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} if { temporary!(__tmp_59: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_60: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_59, Constructor::construct( __tmp_59.as_pointer() , ((start .as_pointer() ).bind_lvalue_const(),)) ); temporary!(__tmp_60, Constructor::construct( __tmp_60.as_pointer() , ((field_ptr!(this , end_) ).bind_lvalue_const(),)) ); regex_search_108 ( ParameterObject::bind(__tmp_59.as_pointer()) , ParameterObject::bind(__tmp_60.as_pointer()) , LvalueRef ::bind ( field_ptr!(this , match__) ) , LvalueRef ::bind ( field!(this , regex_).cloned() ) ,   { operator_bitor_41 (   { operator_bitor_41 ( field!(this , flags_).read() ,  32 as std_regex_constants_match_flag_type   , ) }   ,  64 as std_regex_constants_match_flag_type   , ) }   , ) }   } { { temporary!(__tmp_61: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_61, Constructor::construct( __tmp_61.as_pointer() , ((previous .as_pointer() ).bind_lvalue_const(),)) ); std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__::extend_prefix ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_61.as_pointer()) , ) }   } ;
return LvalueRef ::bind ( (this ).clone() ) ;
} PrefixIncrement::prefix_increment((start .as_pointer() ).bind_lvalue()).as_pointer() ;
} operator_bitor_assign_44 ( LvalueRef ::bind ( field_ptr!(this , flags_) ) ,  128 as std_regex_constants_match_flag_type   , ) ;
if { temporary!(__tmp_62: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_63: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_62, Constructor::construct( __tmp_62.as_pointer() , ((start .as_pointer() ).bind_lvalue_const(),)) ); temporary!(__tmp_63, Constructor::construct( __tmp_63.as_pointer() , ((field_ptr!(this , end_) ).bind_lvalue_const(),)) ); regex_search_108 ( ParameterObject::bind(__tmp_62.as_pointer()) , ParameterObject::bind(__tmp_63.as_pointer()) , LvalueRef ::bind ( field_ptr!(this , match__) ) , LvalueRef ::bind ( field!(this , regex_).cloned() ) , field!(this , flags_).read() , ) }   } { { temporary!(__tmp_64: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_64, Constructor::construct( __tmp_64.as_pointer() , ((previous .as_pointer() ).bind_lvalue_const(),)) ); std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__::extend_prefix ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_64.as_pointer()) , ) }   } ;
} else { field!(this , regex_) .write( Ptr::<std_basic_regex_char__std_regex_traits_char__>::null() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_9 ( this: LvalueRef<Self> , __return: Ptr< std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ > , mut _a0 : i32 , ) { let this = this.as_pointer(); let old: Ptr< std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ >  = __return.clone(); __return .write ( (  * this .upgrade().deref()   ).clone() ) ;
; let _returned_old = ::libcc2rs::ReturnGuard::new({ let __object = __return.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0))); } }) ;
;
std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ :: operator_inc_8 ( LvalueRef::bind((this ).clone()) , ) ;
_returned_old.release(); return ;
;
} fn extend_prefix ( this: LvalueRef<Self> , previous : ParameterObject<RandomAccessIterator<i8> > , ) { let previous = previous.as_pointer(); let this = this.as_pointer(); CopyAssignable::copy_assign((field_ptr!(field_ptr!(field_ptr!(this , match__) , prefix_) , first) ).bind_lvalue(), ((previous ).clone()).bind_lvalue_const()).as_pointer() ;
let __rhs = NotEqualComparable::is_not_equal((field_ptr!(field_ptr!(field_ptr!(this , match__) , prefix_) , first) ).bind_lvalue_const(), (field_ptr!(field_ptr!(field_ptr!(this , match__) , prefix_) , second) ).bind_lvalue_const()) ;
field!(field!(field!(this , match__), prefix_), matched) .write( __rhs ) ;
CopyAssignable::copy_assign((field_ptr!(field_ptr!(this , match__) , begin_) ).bind_lvalue(), (field_ptr!(this , begin_) ).bind_lvalue_const()).as_pointer() ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ >, ) { let _a0 = _a0.as_pointer(); Constructor::construct( field_ptr!(this, begin_) , ((field_ptr!(_a0 , begin_) ).bind_rvalue(),)) ;
Constructor::construct( field_ptr!(this, end_) , ((field_ptr!(_a0 , end_) ).bind_rvalue(),)) ;
field!(this, regex_).write({ (*_a0.upgrade().deref()) . regex_ .clone() } ); field!(this, flags_).write({ (*_a0.upgrade().deref()) . flags_  } ); std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::constructor_5(field_ptr!(this, match__), RvalueRef::bind(field_ptr!(_a0 , match__) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, match__)));
 } }); } }
impl IteratorTraits for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type DifferenceType = isize ; type ValueType = std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ ; type Pointer = Ptr< std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ > ; type Reference = LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >>; type IteratorCategory = ForwardIteratorTag ; }
pub fn __cpp2rust_regex_run_109(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    results: LvalueRef<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
    mut whole: bool,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let results = results.as_pointer();
    let re = re.const_cast();
    if {
        operator_eq_14(
            LvalueRef::bind(
                ({
                    std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton(
                        LvalueRef::bind((re).clone()),
                    )
                })
                .const_cast(),
            ),
            Ptr::<()>::null().to_any(),
        )
    } {
        return false;
    }
    let automaton: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__> = ({
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::operator_deref(
            LvalueRef::bind(
                ({
                    std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton(
                        LvalueRef::bind((re).clone()),
                    )
                })
                .const_cast(),
            ),
        )
    })
    .as_pointer();
    object!(executor,  std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  , |executor| { temporary!(__tmp_65: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_66: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::constructor_1(executor.clone(), ParameterObject::bind(temporary!(__tmp_65, Constructor::construct( __tmp_65.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_66, Constructor::construct( __tmp_66.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) )) , LvalueRef::bind((automaton ).clone() ), flags )  });
    if !(if whole {
        {
            std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::match_ ( LvalueRef::bind(executor .as_pointer() ) , )
        }
    } else {
        {
            std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::search ( LvalueRef::bind(executor .as_pointer() ) , )
        }
    }) {
        {
            temporary!(__tmp_67: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_68: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_67,
                    Constructor::construct(
                        __tmp_67.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_68,
                    Constructor::construct(
                        __tmp_68.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::reset ( LvalueRef::bind((results ).clone()) , ParameterObject::bind(__tmp_67.as_pointer()) , ParameterObject::bind(__tmp_68.as_pointer()) , 0_usize , )
            }
        };
        return false;
    }
    {
        temporary!(__tmp_69: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_70: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_69,
                Constructor::construct(
                    __tmp_69.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_70,
                Constructor::construct(
                    __tmp_70.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::reset ( LvalueRef::bind((results ).clone()) , ParameterObject::bind(__tmp_69.as_pointer()) , ParameterObject::bind(__tmp_70.as_pointer()) , field!(automaton, subexpressions).read() , )
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } < { field!(automaton, subexpressions).read() } {
            'for_body: {
                if field!({ ((*executor.borrow()).results).element(i) }, matched).read() {
                    object!(match_, std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1());
                    {
                        temporary!(__tmp_72: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_71: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        MoveAssignable::move_assign(
                            (field_ptr!(match_.as_pointer(), first)).bind_lvalue(),
                            (temporary!(__tmp_71, {
                                temporary!(
                                    __tmp_72,
                                    Constructor::construct(
                                        __tmp_72.as_pointer(),
                                        (((first).clone()).bind_lvalue_const(),)
                                    )
                                );
                                next_110(
                                    __tmp_71.as_pointer(),
                                    ParameterObject::bind(__tmp_72.as_pointer()),
                                    field!({ ((*executor.borrow()).results).element(i) }, first)
                                        .read() as isize,
                                )
                            }))
                            .bind_rvalue(),
                        )
                        .as_pointer()
                    };
                    {
                        temporary!(__tmp_74: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_73: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        MoveAssignable::move_assign(
                            (field_ptr!(match_.as_pointer(), second)).bind_lvalue(),
                            (temporary!(__tmp_73, {
                                temporary!(
                                    __tmp_74,
                                    Constructor::construct(
                                        __tmp_74.as_pointer(),
                                        (((first).clone()).bind_lvalue_const(),)
                                    )
                                );
                                next_110(
                                    __tmp_73.as_pointer(),
                                    ParameterObject::bind(__tmp_74.as_pointer()),
                                    field!({ ((*executor.borrow()).results).element(i) }, second)
                                        .read() as isize,
                                )
                            }))
                            .bind_rvalue(),
                        )
                        .as_pointer()
                    };
                    (*match_.borrow_mut()).matched = true;
                    let __rhs = (*match_.borrow()).clone();
                    ({ ((*results.upgrade().deref()).matches_).element(i) }).write(__rhs);
                }
            }
            i.prefix_inc();
        }
    }
    if whole {
        CopyAssignable::copy_assign(
            (field_ptr!(field_ptr!(results, prefix_), first)).bind_lvalue(),
            ((first).clone()).bind_lvalue_const(),
        )
        .as_pointer();
        CopyAssignable::copy_assign(
            (field_ptr!(field_ptr!(results, prefix_), second)).bind_lvalue(),
            ((first).clone()).bind_lvalue_const(),
        )
        .as_pointer();
    } else {
        CopyAssignable::copy_assign(
            (field_ptr!(field_ptr!(results, prefix_), first)).bind_lvalue(),
            ((first).clone()).bind_lvalue_const(),
        )
        .as_pointer();
        CopyAssignable::copy_assign(
            (field_ptr!(field_ptr!(results, prefix_), second)).bind_lvalue(),
            (field_ptr!(
                { ((*results.upgrade().deref()).matches_).element(0_usize) },
                first
            ))
            .bind_lvalue_const(),
        )
        .as_pointer();
        let __rhs = NotEqualComparable::is_not_equal(
            (field_ptr!(field_ptr!(results, prefix_), first)).bind_lvalue_const(),
            (field_ptr!(field_ptr!(results, prefix_), second)).bind_lvalue_const(),
        );
        field!(field!(results, prefix_), matched).write(__rhs);
        CopyAssignable::copy_assign(
            (field_ptr!(field_ptr!(results, suffix_), first)).bind_lvalue(),
            (field_ptr!(
                { ((*results.upgrade().deref()).matches_).element(0_usize) },
                second
            ))
            .bind_lvalue_const(),
        )
        .as_pointer();
        let __rhs = NotEqualComparable::is_not_equal(
            (field_ptr!(field_ptr!(results, suffix_), first)).bind_lvalue_const(),
            (field_ptr!(field_ptr!(results, suffix_), second)).bind_lvalue_const(),
        );
        field!(field!(results, suffix_), matched).write(__rhs);
    }
    return true;
}
pub fn __cpp2rust_regex_run_111(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    results: LvalueRef<
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
    mut whole: bool,
) -> bool {
    let results = results.as_pointer();
    let re = re.const_cast();
    if {
        operator_eq_14(
            LvalueRef::bind(
                ({
                    std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton(
                        LvalueRef::bind((re).clone()),
                    )
                })
                .const_cast(),
            ),
            Ptr::<()>::null().to_any(),
        )
    } {
        return false;
    }
    let automaton: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__> = ({
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::operator_deref(
            LvalueRef::bind(
                ({
                    std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton(
                        LvalueRef::bind((re).clone()),
                    )
                })
                .const_cast(),
            ),
        )
    })
    .as_pointer();
    object!(
        executor,
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::constructor_1(
            (first).clone(),
            (last).clone(),
            LvalueRef::bind((automaton).clone()),
            flags
        )
    );
    if !(if whole {
        {
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::match_(
                LvalueRef::bind(executor.as_pointer()),
            )
        }
    } else {
        {
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::search(
                LvalueRef::bind(executor.as_pointer()),
            )
        }
    }) {
        {
            std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___::reset(
                LvalueRef::bind((results).clone()),
                (first).clone(),
                (last).clone(),
                0_usize,
            )
        };
        return false;
    }
    ({
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___::reset(
            LvalueRef::bind((results).clone()),
            (first).clone(),
            (last).clone(),
            field!(automaton, subexpressions).read(),
        )
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } < { field!(automaton, subexpressions).read() } {
            'for_body: {
                if field!({ ((*executor.borrow()).results).element(i) }, matched).read() {
                    let mut match_: std_sub_match_const_char_ptr_ =
                        <std_sub_match_const_char_ptr_>::default();
                    match_.first = {
                        next_112(
                            (first).clone(),
                            field!({ ((*executor.borrow()).results).element(i) }, first).read()
                                as isize,
                        )
                    };
                    match_.second = {
                        next_112(
                            (first).clone(),
                            field!({ ((*executor.borrow()).results).element(i) }, second).read()
                                as isize,
                        )
                    };
                    match_.matched = true;
                    ({ ((*results.upgrade().deref()).matches_).element(i) })
                        .write((match_).clone());
                }
            }
            i.prefix_inc();
        }
    }
    if whole {
        field!(field!(results, prefix_), first).write((first).clone());
        field!(field!(results, prefix_), second).write((first).clone());
    } else {
        field!(field!(results, prefix_), first).write((first).clone());
        let __rhs = field!(
            { ((*results.upgrade().deref()).matches_).element(0_usize) },
            first
        )
        .cloned();
        field!(field!(results, prefix_), second).write(__rhs);
        field!(field!(results, prefix_), matched).write(
            { field!(field!(results, prefix_), first).cloned() } != {
                field!(field!(results, prefix_), second).cloned()
            },
        );
        let __rhs = field!(
            { ((*results.upgrade().deref()).matches_).element(0_usize) },
            second
        )
        .cloned();
        field!(field!(results, suffix_), first).write(__rhs);
        field!(field!(results, suffix_), matched).write(
            { field!(field!(results, suffix_), first).cloned() } != {
                field!(field!(results, suffix_), second).cloned()
            },
        );
    }
    return true;
}
pub fn __cpp2rust_regex_run_113(
    mut first: Ptr<i32>,
    mut last: Ptr<i32>,
    results: LvalueRef<
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>>,
    mut flags: std_regex_constants_match_flag_type,
    mut whole: bool,
) -> bool {
    let results = results.as_pointer();
    let re = re.const_cast();
    if {
        operator_eq_15(
            LvalueRef::bind(
                ({
                    std_basic_regex_wchar_t__std_regex_traits_wchar_t__::__cpp2rust_automaton(
                        LvalueRef::bind((re).clone()),
                    )
                })
                .const_cast(),
            ),
            Ptr::<()>::null().to_any(),
        )
    } {
        return false;
    }
    let automaton: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__> = ({
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::operator_deref(
            LvalueRef::bind(
                ({
                    std_basic_regex_wchar_t__std_regex_traits_wchar_t__::__cpp2rust_automaton(
                        LvalueRef::bind((re).clone()),
                    )
                })
                .const_cast(),
            ),
        )
    })
    .as_pointer();
    object!(
        executor,
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::constructor_1(
            (first).clone(),
            (last).clone(),
            LvalueRef::bind((automaton).clone()),
            flags
        )
    );
    if !(if whole {
        {
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::match_(
                LvalueRef::bind(executor.as_pointer()),
            )
        }
    } else {
        {
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::search(
                LvalueRef::bind(executor.as_pointer()),
            )
        }
    }) {
        {
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___::reset ( LvalueRef::bind((results ).clone()) , (first ).clone() , (last ).clone() , 0_usize , )
        };
        return false;
    }
    ({
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___::reset(
            LvalueRef::bind((results).clone()),
            (first).clone(),
            (last).clone(),
            field!(automaton, subexpressions).read(),
        )
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } < { field!(automaton, subexpressions).read() } {
            'for_body: {
                if field!({ ((*executor.borrow()).results).element(i) }, matched).read() {
                    let mut match_: std_sub_match_const_wchar_t_ptr_ =
                        <std_sub_match_const_wchar_t_ptr_>::default();
                    match_.first = {
                        next_114(
                            (first).clone(),
                            field!({ ((*executor.borrow()).results).element(i) }, first).read()
                                as isize,
                        )
                    };
                    match_.second = {
                        next_114(
                            (first).clone(),
                            field!({ ((*executor.borrow()).results).element(i) }, second).read()
                                as isize,
                        )
                    };
                    match_.matched = true;
                    ({ ((*results.upgrade().deref()).matches_).element(i) })
                        .write((match_).clone());
                }
            }
            i.prefix_inc();
        }
    }
    if whole {
        field!(field!(results, prefix_), first).write((first).clone());
        field!(field!(results, prefix_), second).write((first).clone());
    } else {
        field!(field!(results, prefix_), first).write((first).clone());
        let __rhs = field!(
            { ((*results.upgrade().deref()).matches_).element(0_usize) },
            first
        )
        .cloned();
        field!(field!(results, prefix_), second).write(__rhs);
        field!(field!(results, prefix_), matched).write(
            { field!(field!(results, prefix_), first).cloned() } != {
                field!(field!(results, prefix_), second).cloned()
            },
        );
        let __rhs = field!(
            { ((*results.upgrade().deref()).matches_).element(0_usize) },
            second
        )
        .cloned();
        field!(field!(results, suffix_), first).write(__rhs);
        field!(field!(results, suffix_), matched).write(
            { field!(field!(results, suffix_), first).cloned() } != {
                field!(field!(results, suffix_), second).cloned()
            },
        );
    }
    return true;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(112)]
pub struct std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ {
    #[offset(0)]
    ready_: bool,
    #[offset(8)]
    #[byte_size(8)]
    begin_: Ptr<i8>,
    #[offset(16)]
    #[byte_size(24)]
    matches_: CxxVector<std_sub_match_const_char_ptr_>,
    #[offset(40)]
    #[byte_size(24)]
    prefix_: std_sub_match_const_char_ptr_,
    #[offset(64)]
    #[byte_size(24)]
    suffix_: std_sub_match_const_char_ptr_,
    #[offset(88)]
    #[byte_size(24)]
    unmatched_: std_sub_match_const_char_ptr_,
}
impl std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ {
    pub fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_sub_match_const_char_ptr_>> {
        let this = this.const_cast();
        return LvalueRef::bind(if i < ((*this.upgrade().deref()).matches_).size() {
            { ((*this.upgrade().deref()).matches_).element(i) }
        } else {
            field_ptr!(this, unmatched_)
        });
    }
    fn reset(this: LvalueRef<Self>, mut first: Ptr<i8>, mut last: Ptr<i8>, mut count: usize) {
        let this = this.as_pointer();
        field!(this, ready_).write(true);
        field!(this, begin_).write((first).clone());
        field!(field!(this, unmatched_), first).write((last).clone());
        field!(field!(this, unmatched_), second).write((last).clone());
        field!(field!(this, unmatched_), matched).write(false);
        CxxVector::assign_fill(
            (field_ptr!(this, matches_)).bind_lvalue(),
            count,
            field!(this, unmatched_).cloned(),
        );
        field!(this, prefix_).write(field!(this, unmatched_).cloned());
        field!(this, suffix_).write(field!(this, unmatched_).cloned());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, ready_).write({ (*_a0.upgrade().deref()).ready_ });
        field!(this, begin_).write({ (*_a0.upgrade().deref()).begin_.clone() });
        CxxVector::construct(
            field_ptr!(this, matches_),
            ((field_ptr!(_a0, matches_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, matches_)));
            }
        });
        field!(this, prefix_).write({ (*_a0.upgrade().deref()).prefix_.clone() });
        field!(this, suffix_).write({ (*_a0.upgrade().deref()).suffix_.clone() });
        field!(this, unmatched_).write({ (*_a0.upgrade().deref()).unmatched_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(112)]
pub struct std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ {
    #[offset(0)]
    ready_: bool,
    #[offset(8)]
    #[byte_size(8)]
    begin_: Ptr<i32>,
    #[offset(16)]
    #[byte_size(24)]
    matches_: CxxVector<std_sub_match_const_wchar_t_ptr_>,
    #[offset(40)]
    #[byte_size(24)]
    prefix_: std_sub_match_const_wchar_t_ptr_,
    #[offset(64)]
    #[byte_size(24)]
    suffix_: std_sub_match_const_wchar_t_ptr_,
    #[offset(88)]
    #[byte_size(24)]
    unmatched_: std_sub_match_const_wchar_t_ptr_,
}
impl std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ {
    pub fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_sub_match_const_wchar_t_ptr_>> {
        let this = this.const_cast();
        return LvalueRef::bind(if i < ((*this.upgrade().deref()).matches_).size() {
            { ((*this.upgrade().deref()).matches_).element(i) }
        } else {
            field_ptr!(this, unmatched_)
        });
    }
    fn reset(this: LvalueRef<Self>, mut first: Ptr<i32>, mut last: Ptr<i32>, mut count: usize) {
        let this = this.as_pointer();
        field!(this, ready_).write(true);
        field!(this, begin_).write((first).clone());
        field!(field!(this, unmatched_), first).write((last).clone());
        field!(field!(this, unmatched_), second).write((last).clone());
        field!(field!(this, unmatched_), matched).write(false);
        CxxVector::assign_fill(
            (field_ptr!(this, matches_)).bind_lvalue(),
            count,
            field!(this, unmatched_).cloned(),
        );
        field!(this, prefix_).write(field!(this, unmatched_).cloned());
        field!(this, suffix_).write(field!(this, unmatched_).cloned());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, ready_).write({ (*_a0.upgrade().deref()).ready_ });
        field!(this, begin_).write({ (*_a0.upgrade().deref()).begin_.clone() });
        CxxVector::construct(
            field_ptr!(this, matches_),
            ((field_ptr!(_a0, matches_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, matches_)));
            }
        });
        field!(this, prefix_).write({ (*_a0.upgrade().deref()).prefix_.clone() });
        field!(this, suffix_).write({ (*_a0.upgrade().deref()).suffix_.clone() });
        field!(this, unmatched_).write({ (*_a0.upgrade().deref()).unmatched_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(112)]
pub struct std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____
{
    #[offset(0)]
    ready_: bool,
    #[offset(8)]
    #[byte_size(8)]
    begin_: RandomAccessIterator<i8>,
    #[offset(16)]
    #[byte_size(24)]
    matches_: CxxVector<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
    #[offset(40)]
    #[byte_size(24)]
    prefix_: std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    #[offset(64)]
    #[byte_size(24)]
    suffix_: std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    #[offset(88)]
    #[byte_size(24)]
    unmatched_: std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
}
impl std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, ready_).write(false ); field!(this, begin_).write(RandomAccessIterator::default() ); CxxVector::construct( field_ptr!(this, matches_) , ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, matches_)));
 } }); std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1(field_ptr!(this, prefix_)) ;
std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1(field_ptr!(this, suffix_)) ;
std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1(field_ptr!(this, unmatched_)) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return ((*this .upgrade().deref()) . matches_ ).size() ;
} pub fn length ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> isize { let this = this.const_cast(); return   { std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::length ( LvalueRef::bind((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind((  this   ).clone()) , i , ) }   ).const_cast() ) , ) }   ;
} pub fn position ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> isize { let this = this.const_cast(); { temporary!(__tmp_75: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_76: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return   { temporary!(__tmp_75, Constructor::construct( __tmp_75.as_pointer() , ((field_ptr!(this , begin_) ).bind_lvalue_const(),)) ); temporary!(__tmp_76, Constructor::construct( __tmp_76.as_pointer() , ((field_ptr!((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind((  this   ).clone()) , i , ) }   ).const_cast() , first) ).bind_lvalue_const(),)) ); distance_105 ( ParameterObject::bind(__tmp_75.as_pointer()) , ParameterObject::bind(__tmp_76.as_pointer()) , ) }   } ;
} pub fn operator_index ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> LvalueRef<Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >> { let this = this.const_cast(); return LvalueRef ::bind ( if   i < ((*this .upgrade().deref()) . matches_ ).size()   {    { ((*this .upgrade().deref()) . matches_ ).element( i  ) }    } else {   field_ptr!(this , unmatched_)   } ) ;
} pub fn prefix ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , prefix_) ) ;
} pub fn suffix ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , suffix_) ) ;
} fn reset ( this: LvalueRef<Self> , first : ParameterObject<RandomAccessIterator<i8> > , last : ParameterObject<RandomAccessIterator<i8> > , mut count : usize , ) { let first = first.as_pointer(); let last = last.as_pointer(); let this = this.as_pointer(); field!(this , ready_) .write( true ) ;
CopyAssignable::copy_assign((field_ptr!(this , begin_) ).bind_lvalue(), ((first ).clone()).bind_lvalue_const()).as_pointer() ;
CopyAssignable::copy_assign((field_ptr!(field_ptr!(this , unmatched_) , first) ).bind_lvalue(), ((last ).clone()).bind_lvalue_const()).as_pointer() ;
CopyAssignable::copy_assign((field_ptr!(field_ptr!(this , unmatched_) , second) ).bind_lvalue(), ((last ).clone()).bind_lvalue_const()).as_pointer() ;
field!(field!(this , unmatched_), matched) .write( false ) ;
CxxVector::assign_fill((field_ptr!(this , matches_) ).bind_lvalue(),  count  ,  field!(this , unmatched_).cloned()  ) ;
field!(this , prefix_) .write( field!(this , unmatched_).cloned() ) ;
field!(this , suffix_) .write( field!(this , unmatched_).cloned() ) ;
} pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, ready_).write({ (*_a0.upgrade().deref()) . ready_  } ); Constructor::construct( field_ptr!(this, begin_) , ((field_ptr!(_a0 , begin_) ).bind_rvalue(),)) ;
CxxVector::construct( field_ptr!(this, matches_) , ((field_ptr!(_a0 , matches_) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, matches_)));
 } }); field!(this, prefix_).write({ (*_a0.upgrade().deref()) . prefix_ .clone() } ); field!(this, suffix_).write({ (*_a0.upgrade().deref()) . suffix_ .clone() } ); field!(this, unmatched_).write({ (*_a0.upgrade().deref()) . unmatched_ .clone() } ); } }
pub type std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind =
    i32;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_repeat: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 0;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_lazy_repeat: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 1;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 2;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_alternative: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 3;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 4;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_begin: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 5;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_end: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 6;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture
{
    #[offset(0)]
    pub first: i64,
    #[offset(8)]
    pub second: i64,
    #[offset(16)]
    pub matched: bool,
}
impl std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { fn default() -> Self { { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { first : 0_i64 , second : 0_i64 , matched : false , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { #[offset(0)] #[byte_size(4)] pub kind : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind , #[offset(8)] pub id : i64 , #[offset(16)] pub current : i64 , #[offset(24)] pub position : i64 , #[offset(32)] pub count : i32 , #[offset(36)] pub flag : bool , }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(208)]
pub struct std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ { #[offset(0)] #[byte_size(24)] pub results : CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> , #[offset(24)] #[byte_size(8)] automaton_ : Ptr< std___cpp2rust_regex_automaton_std_regex_traits_char__ > , #[offset(32)] #[byte_size(8)] first_ : RandomAccessIterator<i8> , #[offset(40)] #[byte_size(32)] text_ : Vec<i8> , #[offset(72)] begin_ : i64 , #[offset(80)] end_ : i64 , #[offset(88)] current_ : i64 , #[offset(96)] #[byte_size(24)] captures_ : CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> , #[offset(120)] flags_ : std_regex_constants_match_flag_type , #[offset(124)] whole_ : bool , #[offset(125)] found_ : bool , #[offset(128)] longest_ : i64 , #[offset(136)] #[byte_size(24)] repeat_position_ : CxxVector<i64> , #[offset(160)] #[byte_size(24)] repeat_count_ : CxxVector<i32> , #[offset(184)] #[byte_size(24)] frames_ : CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> , }
impl std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ { pub  fn constructor_1(this: Ptr<Self>, first: ParameterObject<RandomAccessIterator<i8> >, last: ParameterObject<RandomAccessIterator<i8> >, automaton: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_char__ >>, mut flags: std_regex_constants_match_flag_type , ) { let first = first.as_pointer(); let last = last.as_pointer(); let automaton = automaton.const_cast(); { temporary!(__tmp_77: Value<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_77 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))); throwing_vector_construct_115 ( field_ptr!(this, results) , field!(automaton, subexpressions).read() , LvalueRef ::bind ( __tmp_77.as_pointer() ) , ) }   } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, results)));
 } }); field!(this, automaton_).write((automaton ).clone() ); Constructor::construct( field_ptr!(this, first_) , (((first ).clone()).bind_lvalue_const(),)) ;
field!(this, text_).write(vec![0] ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text_)));
 } }); field!(this, begin_).write(0_i64 ); { temporary!(__tmp_78: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_79: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));field!(this, end_).write(  ( { temporary!(__tmp_78, Constructor::construct( __tmp_78.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_79, Constructor::construct( __tmp_79.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) ); distance_105 ( ParameterObject::bind(__tmp_78.as_pointer()) , ParameterObject::bind(__tmp_79.as_pointer()) , ) } ) as i64   ); } field!(this, current_).write(0_i64 ); { temporary!(__tmp_80: Value<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_80 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))); throwing_vector_construct_115 ( field_ptr!(this, captures_) , field!(automaton, subexpressions).read() , LvalueRef ::bind ( __tmp_80.as_pointer() ) , ) }   } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, captures_)));
 } }); field!(this, flags_).write(flags ); field!(this, whole_).write(false ); field!(this, found_).write(false ); field!(this, longest_).write(  - 1_i32 as i64   ); { temporary!(__tmp_81: Value<CxxAllocator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_81 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))); throwing_vector_construct_116 ( field_ptr!(this, repeat_position_) , { ((*automaton.upgrade().deref()) . states ).size()  } , LvalueRef ::bind ( __tmp_81.as_pointer() ) , ) }   } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, repeat_position_)));
 } }); { temporary!(__tmp_82: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_82 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))); throwing_vector_construct_117 ( field_ptr!(this, repeat_count_) , { ((*automaton.upgrade().deref()) . states ).size()  } , LvalueRef ::bind ( __tmp_82.as_pointer() ) , ) }   } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, repeat_count_)));
 } }); CxxVector::construct( field_ptr!(this, frames_) , ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, frames_)));
 } }); if   ( (   { operator_bitand_40 ( flags ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   { operator_bitand_assign_43 ( LvalueRef ::bind ( field_ptr!(this , flags_) ) ,   { operator_bitnot_42 (     { operator_bitor_41 (  1 as std_regex_constants_match_flag_type   ,  4 as std_regex_constants_match_flag_type   , ) }     , ) }   , ) ;
} { temporary!(__tmp_83: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_83, Constructor::construct( __tmp_83.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) ); std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::load_4 ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_83.as_pointer()) , RandomAccessIteratorTag , ) }   } ;
} pub fn match_ ( this: LvalueRef<Self> , ) -> bool { let this = this.as_pointer(); field!(this , whole_) .write( true ) ;
return   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this.clone()) , 0_i64 , ) }   ;
} pub fn search ( this: LvalueRef<Self> , ) -> bool { let this = this.as_pointer(); if   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this.clone()) , 0_i64 , ) }   { return true ;
} if   ( (   { operator_bitand_40 ( field!(this , flags_).read() ,  64 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   { return false ;
} operator_bitor_assign_44 ( LvalueRef ::bind ( field_ptr!(this , flags_) ) ,  128 as std_regex_constants_match_flag_type   , ) ;
'loop_: while   field!(this , begin_).read() != field!(this , end_).read()   { field!(this , begin_) .with_mut(|__v| { __v. prefix_inc (); }) ;
if   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this.clone()) , 0_i64 , ) }   { return true ;
} } return false ;
} fn load_4 ( this: LvalueRef<Self> , _a0 : ParameterObject<RandomAccessIterator<i8> > , _a1 : RandomAccessIteratorTag , ) { let _a0 = _a0.as_pointer(); let this = this.as_pointer(); let _a1 : Value<RandomAccessIteratorTag >  = Rc::new(RefCell::new(_a1)) ;
} fn at_6 ( this: LvalueRef<Const<Self>> , mut position : i64 , _a1 : RandomAccessIteratorTag , ) -> i8 { let this = this.const_cast(); let _a1 : Value<RandomAccessIteratorTag >  = Rc::new(RefCell::new(_a1)) ;
return  {let __n: Value<isize> = Rc::new(RefCell::new(   position as isize    )); Subscripting::subscripting((field_ptr!(this , first_) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} .read()  ;
} fn at_8 ( this: LvalueRef<Const<Self>> , mut position : i64 , ) -> i8 { let this = this.const_cast(); return   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_6 ( LvalueRef::bind(this.clone()) , position , RandomAccessIteratorTag , ) }   ;
} fn previous ( this: LvalueRef<Const<Self>> , ) -> i8 { let this = this.const_cast(); if   field!(this , current_).read() > 0_i64   { return   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this.clone()) ,   field!(this , current_).read() - 1_i64   , ) }   ;
} object!(it,  RandomAccessIterator<i8>  , |it| Constructor::construct( it.clone() , ((field_ptr!(this , first_) ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((it .as_pointer() ).bind_lvalue()).as_pointer() ;
return  (Indirection::indirection((it .as_pointer() ).bind_lvalue_const())).const_cast() .read()  ;
} fn run ( this: LvalueRef<Self> , mut start : i64 , ) -> bool { let this = this.as_pointer(); field!(this , current_) .write( field!(this , begin_).read() ) ;
field!(this , found_) .write( false ) ;
field!(this , longest_) .write(   - 1_i32 as i64   ) ;
CopyAssignable::copy_assign((field_ptr!(this , captures_) ).bind_lvalue(), (field_ptr!(this , results) ).bind_lvalue_const()).as_pointer() ;
  { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::visit ( LvalueRef::bind(this.clone()) , start , ) }   ;
return field!(this , found_).read() ;
} fn visit ( this: LvalueRef<Self> , mut id : i64 , ) { let this = this.as_pointer(); let mut base : usize = ((*this .upgrade().deref()) . frames_ ).size() ;
;
;
'loop_: while true { 'loop_: while   id >= 0_i64   { id =   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::step ( LvalueRef::bind(this.clone()) , id , ) }   ;
} if   ((*this .upgrade().deref()) . frames_ ).size() == base   { ;
return ;
;
} let last : Value<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame > = Rc::new(RefCell::new( *({ ((*this .upgrade().deref()) . frames_ ).back() }) .upgrade().deref()  )) ;
;
;
CxxVector::pop_back((field_ptr!(this , frames_) ).bind_lvalue()) ;
field!(this , current_) .write( { (*last.borrow()) . current  } ) ;
id =   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::resume ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( last .as_pointer() ) , ) }   ;
} } fn push ( this: LvalueRef<Self> , mut kind : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind , mut id : i64 , mut position : i64 , mut count : i32 , mut flag : bool , ) { let this = this.as_pointer(); let mut f : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame = <std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >::default() ;
;
;
f . kind = kind ;
f . id = id ;
f . current = field!(this , current_).read() ;
f . position = position ;
f . count = count ;
f . flag = flag ;
CxxVector::push_back((field_ptr!(this , frames_) ).bind_lvalue(),  f  ) ;
} fn step ( this: LvalueRef<Self> , mut id : i64 , ) -> i64 { let this = this.as_pointer(); let mut state : std___cpp2rust_regex_state =  *({ ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   id as usize    ) }) .upgrade().deref()  ;
;
;
'switch: { match { state . opcode  } { __v if __v == std___cpp2rust_regex_opcode_match  => { if (   field!(this , current_).read() == field!(this , end_).read()   ) || ( ! (   { std___cpp2rust_regex_matcher_std_regex_traits_char__::matches ( LvalueRef::bind( { ((*field!(this , automaton_).cloned().upgrade().deref()) . matchers ).element( state . index  ) }  ) ,   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this.clone()) , field!(this , current_).read() , ) }   , LvalueRef ::bind ( field_ptr!(field!(this , automaton_).cloned() , traits) ) , ) }   ) ) { return   - 1_i32 as i64   ;
} field!(this , current_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return state . next ;
}, __v if __v == std___cpp2rust_regex_opcode_repeat  => { if state . negated {   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_lazy_repeat , id , 0_i64 , 0 , false , ) }   ;
return state . next ;
} return if   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::may_repeat ( LvalueRef::bind(this.clone()) , id , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_repeat , ) }   { state . alt } else { state . next } ;
}, __v if __v == std___cpp2rust_regex_opcode_alternative  => {   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_alternative , id , 0_i64 , 0 , false , ) }   ;
return state . alt ;
}, __v if __v == std___cpp2rust_regex_opcode_subexpr_begin  => {   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_begin ,   state . index as i64   , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , first).read() , 0 , false , ) }   ;
let __rhs = field!(this , current_).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , first) .write( __rhs ) ;
return state . next ;
}, __v if __v == std___cpp2rust_regex_opcode_subexpr_end  => {   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_end ,   state . index as i64   , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , second).read() , 0 , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , matched).read() , ) }   ;
let __rhs = field!(this , current_).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , second) .write( __rhs ) ;
field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , matched) .write( true ) ;
return state . next ;
}, __v if __v == std___cpp2rust_regex_opcode_line_begin  => { return if   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_line_begin ( LvalueRef::bind(this.clone()) , ) }   { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_line_end  => { return if   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_line_end ( LvalueRef::bind(this.clone()) , ) }   { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_word_boundary  => { return if   ( ( { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_word_boundary ( LvalueRef::bind(this.clone()) , ) } ) as i32 ) != ( state . negated as i32 )   { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_lookahead  => { return if   ( ( { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::look_ahead ( LvalueRef::bind(this.clone()) , state . alt , ) } ) as i32 ) != ( state . negated as i32 )   { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_backref  => { return if   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::match_back_reference ( LvalueRef::bind(this.clone()) , LvalueRef ::bind (  { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  ) , ) }   { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_accept  => {   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::accept ( LvalueRef::bind(this.clone()) , ) }   ;
return   - 1_i32 as i64   ;
}, _ => { return state . next ;
}, } } ;
panic!("ub: non-void function does not return a value") } fn resume ( this: LvalueRef<Self> , last: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >>, ) -> i64 { let this = this.as_pointer(); let last = last.const_cast(); 'switch: { match { field!(last, kind).read()  } { __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_repeat  => { let __rhs = field!(last, position).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
let __rhs = field!(last, count).read() ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_lazy_repeat  => { return if ( ! ( field!(this , found_).read() ) ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::may_repeat ( LvalueRef::bind(this.clone()) , field!(last, id).read() , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat , ) }   ) { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , alt).read() } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat  => { let __rhs = field!(last, position).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
let __rhs = field!(last, count).read() ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_alternative  => { if   ( (   { operator_bitand_29 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   { return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
} ( { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge , field!(last, id).read() , 0_i64 , 0 , field!(this , found_).read() , ) } ) ;
field!(this , found_) .write( false ) ;
return field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge  => { field!(this , found_) .write( ( field!(this , found_).read() ) || ( field!(last, flag).read() ) ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_begin  => { let __rhs = field!(last, position).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , first) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, _ => { let __rhs = field!(last, position).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , second) .write( __rhs ) ;
let __rhs = field!(last, flag).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , matched) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, } } ;
panic!("ub: non-void function does not return a value") } fn may_repeat ( this: LvalueRef<Self> , mut id : i64 , mut kind : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind , ) -> bool { let this = this.as_pointer(); let mut position : i64 =  ({ ((*this .upgrade().deref()) . repeat_position_ ).element(   id as usize    ) }) .read()  ;
;
;
let mut count : i32 =  ({ ((*this .upgrade().deref()) . repeat_count_ ).element(   id as usize    ) }) .read()  ;
;
;
let mut moved : bool = (   count == 0   ) || (   position != field!(this , current_).read()   ) ;
;
;
if ( ! ( moved ) ) && (   count >= 2   ) { return false ;
} ( { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , kind , id , position , count , false , ) } ) ;
let __rhs = field!(this , current_).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   id as usize    ) }) .write( __rhs ) ;
let __rhs = if moved { 1 } else {   count + 1   } ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   id as usize    ) }) .write( __rhs ) ;
return true ;
} fn match_back_reference ( this: LvalueRef<Self> , group: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >>, ) -> bool { let this = this.as_pointer(); let group = group.const_cast(); if ! ( field!(group, matched).read() ) { return false ;
} let mut length : i64 =  { field!(group, second).read()  } - { field!(group, first).read()  }  ;
;
;
if   length > ( field!(this , end_).read() - field!(this , current_).read() )   { return false ;
} let mut icase : bool =   ( (   { operator_bitand_29 ( field!(field!(this , automaton_).cloned(), flags).read() ,  1 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   ;
;
;
{ let mut i : i64 = 0_i64 ;
;
;
'loop_: while   i < length   { 'for_body: { let mut a : i8 =   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this.clone()) ,  { field!(group, first).read()  } + { i  }  , ) }   ;
;
;
let mut b : i8 =   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this.clone()) ,   field!(this , current_).read() + i   , ) }   ;
;
;
if if icase { ({   ( { std_regex_traits_char_::translate_nocase ( LvalueRef::bind(field_ptr!(field!(this , automaton_).cloned() , traits) ) , a , ) } ) as i32    } != {   ( { std_regex_traits_char_::translate_nocase ( LvalueRef::bind(field_ptr!(field!(this , automaton_).cloned() , traits) ) , b , ) } ) as i32    }) } else {   ( a as i32 ) != ( b as i32 )   } { return false ;
} } i . prefix_inc () ;
} } { field!(this , current_).with_mut(|__v| *__v = *__v + length ) } ;
return true ;
} fn accept ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if (   ( field!(this , whole_).read() ) && (   field!(this , current_).read() != field!(this , end_).read()   )   ) || (   (   field!(this , current_).read() == field!(this , begin_).read()   ) && (   ( (   { operator_bitand_40 ( field!(this , flags_).read() ,  32 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   )   ) { ;
return ;
;
} field!(this , found_) .write( true ) ;
if   ( (   { operator_bitand_29 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   { CopyAssignable::copy_assign((field_ptr!(this , results) ).bind_lvalue(), (field_ptr!(this , captures_) ).bind_lvalue_const()).as_pointer() ;
} else if   field!(this , longest_).read() < field!(this , current_).read()   { field!(this , longest_) .write( field!(this , current_).read() ) ;
CopyAssignable::copy_assign((field_ptr!(this , results) ).bind_lvalue(), (field_ptr!(this , captures_) ).bind_lvalue_const()).as_pointer() ;
} } fn look_ahead ( this: LvalueRef<Self> , mut start : i64 , ) -> bool { let this = this.as_pointer(); object!(results_before,  CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  , |results_before| CxxVector::construct( results_before.clone() , ((field_ptr!(this , results) ).bind_lvalue_const(),)) ); ;
;
object!(captures_before,  CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  , |captures_before| CxxVector::construct( captures_before.clone() , ((field_ptr!(this , captures_) ).bind_lvalue_const(),)) ); ;
;
object!(repeat_position,  CxxVector<i64>  , |repeat_position| { temporary!(__tmp_84: Value<CxxAllocator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_84 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))); throwing_vector_construct_116 ( repeat_position.clone() , { ((*this .upgrade().deref()) . repeat_position_ ).size()  } , LvalueRef ::bind ( __tmp_84.as_pointer() ) , ) }    }); ;
;
object!(repeat_count,  CxxVector<i32>  , |repeat_count| { temporary!(__tmp_85: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_85 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))); throwing_vector_construct_117 ( repeat_count.clone() , { ((*this .upgrade().deref()) . repeat_count_ ).size()  } , LvalueRef ::bind ( __tmp_85.as_pointer() ) , ) }    }); ;
;
object!(repeat_position_before,  CxxVector<i64>  , |repeat_position_before| CxxVector::construct( repeat_position_before.clone() , ((field_ptr!(this , repeat_position_) ).bind_lvalue_const(),)) ); ;
;
object!(repeat_count_before,  CxxVector<i32>  , |repeat_count_before| CxxVector::construct( repeat_count_before.clone() , ((field_ptr!(this , repeat_count_) ).bind_lvalue_const(),)) ); ;
;
let mut begin : i64 = field!(this , begin_).read() ;
;
;
let mut current : i64 = field!(this , current_).read() ;
;
;
let mut longest : i64 = field!(this , longest_).read() ;
;
;
let mut whole : bool = field!(this , whole_).read() ;
;
;
let mut found : bool = field!(this , found_).read() ;
;
;
field!(this , begin_) .write( field!(this , current_).read() ) ;
field!(this , whole_) .write( false ) ;
CopyAssignable::copy_assign((field_ptr!(this , results) ).bind_lvalue(), (field_ptr!(this , captures_) ).bind_lvalue_const()).as_pointer() ;
CopyAssignable::copy_assign((field_ptr!(this , repeat_position_) ).bind_lvalue(), (repeat_position .as_pointer() ).bind_lvalue_const()).as_pointer() ;
CopyAssignable::copy_assign((field_ptr!(this , repeat_count_) ).bind_lvalue(), (repeat_count .as_pointer() ).bind_lvalue_const()).as_pointer() ;
let mut matches : bool =   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this.clone()) , start , ) }   ;
;
;
CopyAssignable::copy_assign((field_ptr!(this , captures_) ).bind_lvalue(), (captures_before .as_pointer() ).bind_lvalue_const()).as_pointer() ;
if matches { { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < ((*this .upgrade().deref()) . results ).size()   { 'for_body: { if field!( { ((*this .upgrade().deref()) . results ).element( i  ) }  , matched).read() { let __rhs =  *({ ((*this .upgrade().deref()) . results ).element( i  ) }) .upgrade().deref()  ;
({ ((*this .upgrade().deref()) . captures_ ).element( i  ) }) .write( __rhs ) ;
} } i . prefix_inc () ;
} } } CopyAssignable::copy_assign((field_ptr!(this , results) ).bind_lvalue(), (results_before .as_pointer() ).bind_lvalue_const()).as_pointer() ;
CopyAssignable::copy_assign((field_ptr!(this , repeat_position_) ).bind_lvalue(), (repeat_position_before .as_pointer() ).bind_lvalue_const()).as_pointer() ;
CopyAssignable::copy_assign((field_ptr!(this , repeat_count_) ).bind_lvalue(), (repeat_count_before .as_pointer() ).bind_lvalue_const()).as_pointer() ;
field!(this , begin_) .write( begin ) ;
field!(this , current_) .write( current ) ;
field!(this , longest_) .write( longest ) ;
field!(this , whole_) .write( whole ) ;
field!(this , found_) .write( found ) ;
return matches ;
} fn is_multiline ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return (   ( (   { operator_bitand_29 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   ) && (   ( (   { operator_bitand_29 ( field!(field!(this , automaton_).cloned(), flags).read() ,  2048 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   ) ;
} fn ends_line ( mut c : i8 , ) -> bool { return (   ( c as i32 ) == ( ( '\n' as i8 ) as i32 )   ) || (   ( c as i32 ) == ( ( '\r' as i8 ) as i32 )   ) ;
} fn at_line_begin ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); if   field!(this , current_).read() == field!(this , begin_).read()   { if   ( (   { operator_bitand_40 ( field!(this , flags_).read() ,  1 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   { return false ;
} if   ( (   { operator_bitand_40 ( field!(this , flags_).read() ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) == 0_u32   { return true ;
} } return (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_multiline ( LvalueRef::bind(this.clone()) , ) }   ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::ends_line (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::previous ( LvalueRef::bind(this.clone()) , ) }   , ) }   ) ;
} fn at_line_end ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); if   field!(this , current_).read() == field!(this , end_).read()   { return   ( (   { operator_bitand_40 ( field!(this , flags_).read() ,  2 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) == 0_u32   ;
} return (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_multiline ( LvalueRef::bind(this.clone()) , ) }   ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::ends_line (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this.clone()) , field!(this , current_).read() , ) }   , ) }   ) ;
} fn is_word ( this: LvalueRef<Const<Self>> , mut c : i8 , ) -> bool { let this = this.const_cast(); let name : Value<Box<[ i8 ]> > = Rc::new(RefCell::new(Box::<[_]>::from( [   ( 'w' as i8 ) as i8   , ] ) )) ;
;
;
return   { std_regex_traits_char_::isctype ( LvalueRef::bind(field_ptr!(field!(this , automaton_).cloned() , traits) ) , c ,   { std_regex_traits_char_::lookup_classname_8_const_char_ptr ( LvalueRef::bind(field_ptr!(field!(this , automaton_).cloned() , traits) ) , name .decay() , name .decay() . offset ( ( 1 ) as isize ) , false , ) }   , ) }   ;
} fn at_word_boundary ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); if (   (   field!(this , current_).read() == field!(this , begin_).read()   ) && (   ( (   { operator_bitand_40 ( field!(this , flags_).read() ,  4 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   )   ) || (   (   field!(this , current_).read() == field!(this , end_).read()   ) && (   ( (   { operator_bitand_40 ( field!(this , flags_).read() ,  8 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   )   ) { return false ;
} let mut left : bool = (   (   field!(this , current_).read() != field!(this , begin_).read()   ) || (   ( (   { operator_bitand_40 ( field!(this , flags_).read() ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   )   ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_word ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::previous ( LvalueRef::bind(this.clone()) , ) }   , ) }   ) ;
;
;
let mut right : bool = (   field!(this , current_).read() != field!(this , end_).read()   ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_word ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this.clone()) , field!(this , current_).read() , ) }   , ) }   ) ;
;
;
return   ( left as i32 ) != ( right as i32 )   ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ >, ) { let _a0 = _a0.as_pointer(); CxxVector::construct( field_ptr!(this, results) , ((field_ptr!(_a0 , results) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, results)));
 } }); field!(this, automaton_).write(({ (*_a0.upgrade().deref()) . automaton_ .clone() } ).clone() ); Constructor::construct( field_ptr!(this, first_) , ((field_ptr!(_a0 , first_) ).bind_rvalue(),)) ;
field!(this, text_).write(field!(_a0, text_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text_)));
 } }); field!(this, begin_).write({ (*_a0.upgrade().deref()) . begin_  } ); field!(this, end_).write({ (*_a0.upgrade().deref()) . end_  } ); field!(this, current_).write({ (*_a0.upgrade().deref()) . current_  } ); CxxVector::construct( field_ptr!(this, captures_) , ((field_ptr!(_a0 , captures_) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, captures_)));
 } }); field!(this, flags_).write({ (*_a0.upgrade().deref()) . flags_  } ); field!(this, whole_).write({ (*_a0.upgrade().deref()) . whole_  } ); field!(this, found_).write({ (*_a0.upgrade().deref()) . found_  } ); field!(this, longest_).write({ (*_a0.upgrade().deref()) . longest_  } ); CxxVector::construct( field_ptr!(this, repeat_position_) , ((field_ptr!(_a0 , repeat_position_) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, repeat_position_)));
 } }); CxxVector::construct( field_ptr!(this, repeat_count_) , ((field_ptr!(_a0 , repeat_count_) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, repeat_count_)));
 } }); CxxVector::construct( field_ptr!(this, frames_) , ((field_ptr!(_a0 , frames_) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, frames_)));
 } }); } }
pub type std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = i32;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_repeat: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 0;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_lazy_repeat: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 1;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 2;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_alternative: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 3;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge:
    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 4;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_begin: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 5;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_end: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 6;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
    #[offset(0)]
    pub first: i64,
    #[offset(8)]
    pub second: i64,
    #[offset(16)]
    pub matched: bool,
}
impl std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
    fn default() -> Self {
        {
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
                first: 0_i64,
                second: 0_i64,
                matched: false,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame {
    #[offset(0)]
    #[byte_size(4)]
    pub kind: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind,
    #[offset(8)]
    pub id: i64,
    #[offset(16)]
    pub current: i64,
    #[offset(24)]
    pub position: i64,
    #[offset(32)]
    pub count: i32,
    #[offset(36)]
    pub flag: bool,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(208)]
pub struct std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__ {
    #[offset(0)]
    #[byte_size(24)]
    pub results:
        CxxVector<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    #[offset(24)]
    #[byte_size(8)]
    automaton_: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__>,
    #[offset(32)]
    #[byte_size(8)]
    first_: Ptr<i8>,
    #[offset(40)]
    #[byte_size(32)]
    text_: Vec<i8>,
    #[offset(72)]
    begin_: i64,
    #[offset(80)]
    end_: i64,
    #[offset(88)]
    current_: i64,
    #[offset(96)]
    #[byte_size(24)]
    captures_:
        CxxVector<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    #[offset(120)]
    flags_: std_regex_constants_match_flag_type,
    #[offset(124)]
    whole_: bool,
    #[offset(125)]
    found_: bool,
    #[offset(128)]
    longest_: i64,
    #[offset(136)]
    #[byte_size(24)]
    repeat_position_: CxxVector<i64>,
    #[offset(160)]
    #[byte_size(24)]
    repeat_count_: CxxVector<i32>,
    #[offset(184)]
    #[byte_size(24)]
    frames_: CxxVector<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
}
impl std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        automaton: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_char__>>,
        mut flags: std_regex_constants_match_flag_type,
    ) {
        let automaton = automaton.const_cast();
        {
            temporary!(__tmp_86: Value<CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_86 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_118(
                    field_ptr!(this, results),
                    field!(automaton, subexpressions).read(),
                    LvalueRef::bind(__tmp_86.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, results)));
            }
        });
        field!(this, automaton_).write((automaton).clone());
        field!(this, first_).write((first).clone());
        field!(this, text_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text_)));
            }
        });
        field!(this, begin_).write(0_i64);
        field!(this, end_).write(({ distance_119((first).clone(), (last).clone()) }) as i64);
        field!(this, current_).write(0_i64);
        {
            temporary!(__tmp_87: Value<CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_87 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_118(
                    field_ptr!(this, captures_),
                    field!(automaton, subexpressions).read(),
                    LvalueRef::bind(__tmp_87.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, captures_)));
            }
        });
        field!(this, flags_).write(flags);
        field!(this, whole_).write(false);
        field!(this, found_).write(false);
        field!(this, longest_).write(-1_i32 as i64);
        {
            temporary!(__tmp_88: Value<CxxAllocator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_88 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_116(
                    field_ptr!(this, repeat_position_),
                    { ((*automaton.upgrade().deref()).states).size() },
                    LvalueRef::bind(__tmp_88.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    repeat_position_
                )));
            }
        });
        {
            temporary!(__tmp_89: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_89 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_117(
                    field_ptr!(this, repeat_count_),
                    { ((*automaton.upgrade().deref()).states).size() },
                    LvalueRef::bind(__tmp_89.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    repeat_count_
                )));
            }
        });
        CxxVector::construct(field_ptr!(this, frames_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, frames_)));
            }
        });
        if (({ operator_bitand_40(flags, 128 as std_regex_constants_match_flag_type) }) as u32)
            != 0_u32
        {
            operator_bitand_assign_43(LvalueRef::bind(field_ptr!(this, flags_)), {
                operator_bitnot_42({
                    operator_bitor_41(
                        1 as std_regex_constants_match_flag_type,
                        4 as std_regex_constants_match_flag_type,
                    )
                })
            });
        }
        ({
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::load_4(
                LvalueRef::bind(this.clone()),
                (last).clone(),
                RandomAccessIteratorTag,
            )
        });
    }
    pub fn match_(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        field!(this, whole_).write(true);
        return {
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::run(
                LvalueRef::bind(this.clone()),
                0_i64,
            )
        };
    }
    pub fn search(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        if {
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::run(
                LvalueRef::bind(this.clone()),
                0_i64,
            )
        } {
            return true;
        }
        if (({
            operator_bitand_40(
                field!(this, flags_).read(),
                64 as std_regex_constants_match_flag_type,
            )
        }) as u32)
            != 0_u32
        {
            return false;
        }
        operator_bitor_assign_44(
            LvalueRef::bind(field_ptr!(this, flags_)),
            128 as std_regex_constants_match_flag_type,
        );
        'loop_: while field!(this, begin_).read() != field!(this, end_).read() {
            field!(this, begin_).with_mut(|__v| {
                __v.prefix_inc();
            });
            if {
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::run(
                    LvalueRef::bind(this.clone()),
                    0_i64,
                )
            } {
                return true;
            }
        }
        return false;
    }
    fn load_4(this: LvalueRef<Self>, mut _a0: Ptr<i8>, _a1: RandomAccessIteratorTag) {
        let this = this.as_pointer();
        let _a1: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a1));
    }
    fn at_6(this: LvalueRef<Const<Self>>, mut position: i64, _a1: RandomAccessIteratorTag) -> i8 {
        let this = this.const_cast();
        let _a1: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a1));
        return elem!(field!(this, first_).cloned(), position).read();
    }
    fn at_8(this: LvalueRef<Const<Self>>, mut position: i64) -> i8 {
        let this = this.const_cast();
        return {
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_6(
                LvalueRef::bind(this.clone()),
                position,
                RandomAccessIteratorTag,
            )
        };
    }
    fn previous(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        if field!(this, current_).read() > 0_i64 {
            return {
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                    LvalueRef::bind(this.clone()),
                    field!(this, current_).read() - 1_i64,
                )
            };
        }
        let mut it: Ptr<i8> = field!(this, first_).cloned();
        it.prefix_dec();
        return it.read();
    }
    fn run(this: LvalueRef<Self>, mut start: i64) -> bool {
        let this = this.as_pointer();
        field!(this, current_).write(field!(this, begin_).read());
        field!(this, found_).write(false);
        field!(this, longest_).write(-1_i32 as i64);
        CopyAssignable::copy_assign(
            (field_ptr!(this, captures_)).bind_lvalue(),
            (field_ptr!(this, results)).bind_lvalue_const(),
        )
        .as_pointer();
        {
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::visit(
                LvalueRef::bind(this.clone()),
                start,
            )
        };
        return field!(this, found_).read();
    }
    fn visit(this: LvalueRef<Self>, mut id: i64) {
        let this = this.as_pointer();
        let mut base: usize = ((*this.upgrade().deref()).frames_).size();
        'loop_: while true {
            'loop_: while id >= 0_i64 {
                id = {
                    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::step(
                        LvalueRef::bind(this.clone()),
                        id,
                    )
                };
            }
            if ((*this.upgrade().deref()).frames_).size() == base {
                return;
            }
            let last: Value<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
            > = Rc::new(RefCell::new(
                *({ ((*this.upgrade().deref()).frames_).back() })
                    .upgrade()
                    .deref(),
            ));
            CxxVector::pop_back((field_ptr!(this, frames_)).bind_lvalue());
            field!(this, current_).write({ (*last.borrow()).current });
            id = {
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::resume(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(last.as_pointer()),
                )
            };
        }
    }
    fn push(
        this: LvalueRef<Self>,
        mut kind: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind,
        mut id: i64,
        mut position: i64,
        mut count: i32,
        mut flag: bool,
    ) {
        let this = this.as_pointer();
        let mut f: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame =
            <std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>::default(
            );
        f.kind = kind;
        f.id = id;
        f.current = field!(this, current_).read();
        f.position = position;
        f.count = count;
        f.flag = flag;
        CxxVector::push_back((field_ptr!(this, frames_)).bind_lvalue(), f);
    }
    fn step(this: LvalueRef<Self>, mut id: i64) -> i64 {
        let this = this.as_pointer();
        let mut state: std___cpp2rust_regex_state = *({
            ((*field!(this, automaton_).cloned().upgrade().deref()).states).element(id as usize)
        })
        .upgrade()
        .deref();
        'switch: {
            match { state.opcode } {
                __v if __v == std___cpp2rust_regex_opcode_match => {
                    if (field!(this, current_).read() == field!(this, end_).read())
                        || (!({
                            std___cpp2rust_regex_matcher_std_regex_traits_char__::matches(
                                LvalueRef::bind({
                                    ((*field!(this, automaton_).cloned().upgrade().deref())
                                        .matchers)
                                        .element(state.index)
                                }),
                                {
                                    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8 ( LvalueRef::bind(this.clone()) , field!(this , current_).read() , )
                                },
                                LvalueRef::bind(field_ptr!(
                                    field!(this, automaton_).cloned(),
                                    traits
                                )),
                            )
                        }))
                    {
                        return -1_i32 as i64;
                    }
                    field!(this, current_).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_repeat => {
                    if state.negated {
                        {
                            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_lazy_repeat , id , 0_i64 , 0 , false , )
                        };
                        return state.next;
                    }
                    return if {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::may_repeat ( LvalueRef::bind(this.clone()) , id , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_repeat , )
                    } {
                        state.alt
                    } else {
                        state.next
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_alternative => {
                    {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_alternative , id , 0_i64 , 0 , false , )
                    };
                    return state.alt;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_begin => {
                    {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_begin ,   state . index as i64   , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , first).read() , 0 , false , )
                    };
                    let __rhs = field!(this, current_).read();
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        first
                    )
                    .write(__rhs);
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_end => {
                    {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_end ,   state . index as i64   , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , second).read() , 0 , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , matched).read() , )
                    };
                    let __rhs = field!(this, current_).read();
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        second
                    )
                    .write(__rhs);
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        matched
                    )
                    .write(true);
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_line_begin => {
                    return if {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_line_begin ( LvalueRef::bind(this.clone()) , )
                    } {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_line_end => {
                    return if {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_line_end ( LvalueRef::bind(this.clone()) , )
                    } {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_word_boundary => {
                    return if (({
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_word_boundary ( LvalueRef::bind(this.clone()) , )
                    }) as i32)
                        != (state.negated as i32)
                    {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_lookahead => {
                    return if (({
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::look_ahead ( LvalueRef::bind(this.clone()) , state . alt , )
                    }) as i32)
                        != (state.negated as i32)
                    {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_backref => {
                    return if {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::match_back_reference ( LvalueRef::bind(this.clone()) , LvalueRef ::bind (  { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  ) , )
                    } {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_accept => {
                    {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::accept ( LvalueRef::bind(this.clone()) , )
                    };
                    return -1_i32 as i64;
                }
                _ => {
                    return state.next;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
    fn resume(
        this: LvalueRef<Self>,
        last: LvalueRef<
            Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
        >,
    ) -> i64 {
        let this = this.as_pointer();
        let last = last.const_cast();
        'switch: {
            match { field!(last, kind).read()  } { __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_repeat  => { let __rhs = field!(last, position).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
let __rhs = field!(last, count).read() ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_lazy_repeat  => { return if ( ! ( field!(this , found_).read() ) ) && (   { std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::may_repeat ( LvalueRef::bind(this.clone()) , field!(last, id).read() , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat , ) }   ) { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , alt).read() } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat  => { let __rhs = field!(last, position).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
let __rhs = field!(last, count).read() ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_alternative  => { if   ( (   { operator_bitand_29 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   { return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
} ( { std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge , field!(last, id).read() , 0_i64 , 0 , field!(this , found_).read() , ) } ) ;
field!(this , found_) .write( false ) ;
return field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge  => { field!(this , found_) .write( ( field!(this , found_).read() ) || ( field!(last, flag).read() ) ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_begin  => { let __rhs = field!(last, position).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , first) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, _ => { let __rhs = field!(last, position).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , second) .write( __rhs ) ;
let __rhs = field!(last, flag).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , matched) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, }
        };
        panic!("ub: non-void function does not return a value")
    }
    fn may_repeat(
        this: LvalueRef<Self>,
        mut id: i64,
        mut kind: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind,
    ) -> bool {
        let this = this.as_pointer();
        let mut position: i64 =
            ({ ((*this.upgrade().deref()).repeat_position_).element(id as usize) }).read();
        let mut count: i32 =
            ({ ((*this.upgrade().deref()).repeat_count_).element(id as usize) }).read();
        let mut moved: bool = (count == 0) || (position != field!(this, current_).read());
        if (!(moved)) && (count >= 2) {
            return false;
        }
        ({
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push(
                LvalueRef::bind(this.clone()),
                kind,
                id,
                position,
                count,
                false,
            )
        });
        let __rhs = field!(this, current_).read();
        ({ ((*this.upgrade().deref()).repeat_position_).element(id as usize) }).write(__rhs);
        let __rhs = if moved { 1 } else { count + 1 };
        ({ ((*this.upgrade().deref()).repeat_count_).element(id as usize) }).write(__rhs);
        return true;
    }
    fn match_back_reference(
        this: LvalueRef<Self>,
        group: LvalueRef<
            Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
        >,
    ) -> bool {
        let this = this.as_pointer();
        let group = group.const_cast();
        if !(field!(group, matched).read()) {
            return false;
        }
        let mut length: i64 = { field!(group, second).read() } - { field!(group, first).read() };
        if length > (field!(this, end_).read() - field!(this, current_).read()) {
            return false;
        }
        let mut icase: bool = (({
            operator_bitand_29(
                field!(field!(this, automaton_).cloned(), flags).read(),
                1 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32;
        {
            let mut i: i64 = 0_i64;
            'loop_: while i < length {
                'for_body: {
                    let mut a: i8 = {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                            LvalueRef::bind(this.clone()),
                            { field!(group, first).read() } + { i },
                        )
                    };
                    let mut b: i8 = {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                            LvalueRef::bind(this.clone()),
                            field!(this, current_).read() + i,
                        )
                    };
                    if if icase {
                        ({
                            ({
                                std_regex_traits_char_::translate_nocase(
                                    LvalueRef::bind(field_ptr!(
                                        field!(this, automaton_).cloned(),
                                        traits
                                    )),
                                    a,
                                )
                            }) as i32
                        } != {
                            ({
                                std_regex_traits_char_::translate_nocase(
                                    LvalueRef::bind(field_ptr!(
                                        field!(this, automaton_).cloned(),
                                        traits
                                    )),
                                    b,
                                )
                            }) as i32
                        })
                    } else {
                        (a as i32) != (b as i32)
                    } {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        {
            field!(this, current_).with_mut(|__v| *__v = *__v + length)
        };
        return true;
    }
    fn accept(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ((field!(this, whole_).read())
            && (field!(this, current_).read() != field!(this, end_).read()))
            || ((field!(this, current_).read() == field!(this, begin_).read())
                && ((({
                    operator_bitand_40(
                        field!(this, flags_).read(),
                        32 as std_regex_constants_match_flag_type,
                    )
                }) as u32)
                    != 0_u32))
        {
            return;
        }
        field!(this, found_).write(true);
        if (({
            operator_bitand_29(
                field!(field!(this, automaton_).cloned(), flags).read(),
                16 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            CopyAssignable::copy_assign(
                (field_ptr!(this, results)).bind_lvalue(),
                (field_ptr!(this, captures_)).bind_lvalue_const(),
            )
            .as_pointer();
        } else if field!(this, longest_).read() < field!(this, current_).read() {
            field!(this, longest_).write(field!(this, current_).read());
            CopyAssignable::copy_assign(
                (field_ptr!(this, results)).bind_lvalue(),
                (field_ptr!(this, captures_)).bind_lvalue_const(),
            )
            .as_pointer();
        }
    }
    fn look_ahead(this: LvalueRef<Self>, mut start: i64) -> bool {
        let this = this.as_pointer();
        object!(
            results_before,
            CxxVector<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
            |results_before| CxxVector::construct(
                results_before.clone(),
                ((field_ptr!(this, results)).bind_lvalue_const(),)
            )
        );
        object!(
            captures_before,
            CxxVector<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
            |captures_before| CxxVector::construct(
                captures_before.clone(),
                ((field_ptr!(this, captures_)).bind_lvalue_const(),)
            )
        );
        object!(repeat_position, CxxVector<i64>, |repeat_position| {
            temporary!(__tmp_90: Value<CxxAllocator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_90 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_116(
                    repeat_position.clone(),
                    { ((*this.upgrade().deref()).repeat_position_).size() },
                    LvalueRef::bind(__tmp_90.as_pointer()),
                )
            }
        });
        object!(repeat_count, CxxVector<i32>, |repeat_count| {
            temporary!(__tmp_91: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_91 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_117(
                    repeat_count.clone(),
                    { ((*this.upgrade().deref()).repeat_count_).size() },
                    LvalueRef::bind(__tmp_91.as_pointer()),
                )
            }
        });
        object!(
            repeat_position_before,
            CxxVector<i64>,
            |repeat_position_before| CxxVector::construct(
                repeat_position_before.clone(),
                ((field_ptr!(this, repeat_position_)).bind_lvalue_const(),)
            )
        );
        object!(repeat_count_before, CxxVector<i32>, |repeat_count_before| {
            CxxVector::construct(
                repeat_count_before.clone(),
                ((field_ptr!(this, repeat_count_)).bind_lvalue_const(),),
            )
        });
        let mut begin: i64 = field!(this, begin_).read();
        let mut current: i64 = field!(this, current_).read();
        let mut longest: i64 = field!(this, longest_).read();
        let mut whole: bool = field!(this, whole_).read();
        let mut found: bool = field!(this, found_).read();
        field!(this, begin_).write(field!(this, current_).read());
        field!(this, whole_).write(false);
        CopyAssignable::copy_assign(
            (field_ptr!(this, results)).bind_lvalue(),
            (field_ptr!(this, captures_)).bind_lvalue_const(),
        )
        .as_pointer();
        CopyAssignable::copy_assign(
            (field_ptr!(this, repeat_position_)).bind_lvalue(),
            (repeat_position.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        CopyAssignable::copy_assign(
            (field_ptr!(this, repeat_count_)).bind_lvalue(),
            (repeat_count.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        let mut matches: bool = {
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::run(
                LvalueRef::bind(this.clone()),
                start,
            )
        };
        CopyAssignable::copy_assign(
            (field_ptr!(this, captures_)).bind_lvalue(),
            (captures_before.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        if matches {
            {
                let mut i: usize = 0_usize;
                'loop_: while i < ((*this.upgrade().deref()).results).size() {
                    'for_body: {
                        if field!({ ((*this.upgrade().deref()).results).element(i) }, matched)
                            .read()
                        {
                            let __rhs = *({ ((*this.upgrade().deref()).results).element(i) })
                                .upgrade()
                                .deref();
                            ({ ((*this.upgrade().deref()).captures_).element(i) }).write(__rhs);
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        CopyAssignable::copy_assign(
            (field_ptr!(this, results)).bind_lvalue(),
            (results_before.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        CopyAssignable::copy_assign(
            (field_ptr!(this, repeat_position_)).bind_lvalue(),
            (repeat_position_before.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        CopyAssignable::copy_assign(
            (field_ptr!(this, repeat_count_)).bind_lvalue(),
            (repeat_count_before.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        field!(this, begin_).write(begin);
        field!(this, current_).write(current);
        field!(this, longest_).write(longest);
        field!(this, whole_).write(whole);
        field!(this, found_).write(found);
        return matches;
    }
    fn is_multiline(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((({
            operator_bitand_29(
                field!(field!(this, automaton_).cloned(), flags).read(),
                16 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32)
            && ((({
                operator_bitand_29(
                    field!(field!(this, automaton_).cloned(), flags).read(),
                    2048 as std_regex_constants_syntax_option_type,
                )
            }) as u32)
                != 0_u32);
    }
    fn ends_line(mut c: i8) -> bool {
        return ((c as i32) == (('\n' as i8) as i32)) || ((c as i32) == (('\r' as i8) as i32));
    }
    fn at_line_begin(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        if field!(this, current_).read() == field!(this, begin_).read() {
            if (({
                operator_bitand_40(
                    field!(this, flags_).read(),
                    1 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32
            {
                return false;
            }
            if (({
                operator_bitand_40(
                    field!(this, flags_).read(),
                    128 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                == 0_u32
            {
                return true;
            }
        }
        return ({
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::is_multiline(
                LvalueRef::bind(this.clone()),
            )
        }) && ({
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::ends_line({
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::previous(
                    LvalueRef::bind(this.clone()),
                )
            })
        });
    }
    fn at_line_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        if field!(this, current_).read() == field!(this, end_).read() {
            return (({
                operator_bitand_40(
                    field!(this, flags_).read(),
                    2 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                == 0_u32;
        }
        return ({
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::is_multiline(
                LvalueRef::bind(this.clone()),
            )
        }) && ({
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::ends_line({
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                    LvalueRef::bind(this.clone()),
                    field!(this, current_).read(),
                )
            })
        });
    }
    fn is_word(this: LvalueRef<Const<Self>>, mut c: i8) -> bool {
        let this = this.const_cast();
        let name: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([('w' as i8) as i8])));
        return {
            std_regex_traits_char_::isctype(
                LvalueRef::bind(field_ptr!(field!(this, automaton_).cloned(), traits)),
                c,
                {
                    std_regex_traits_char_::lookup_classname_8_const_char_ptr(
                        LvalueRef::bind(field_ptr!(field!(this, automaton_).cloned(), traits)),
                        name.decay(),
                        name.decay().offset((1) as isize),
                        false,
                    )
                },
            )
        };
    }
    fn at_word_boundary(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        if ((field!(this, current_).read() == field!(this, begin_).read())
            && ((({
                operator_bitand_40(
                    field!(this, flags_).read(),
                    4 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32))
            || ((field!(this, current_).read() == field!(this, end_).read())
                && ((({
                    operator_bitand_40(
                        field!(this, flags_).read(),
                        8 as std_regex_constants_match_flag_type,
                    )
                }) as u32)
                    != 0_u32))
        {
            return false;
        }
        let mut left: bool = ((field!(this, current_).read() != field!(this, begin_).read())
            || ((({
                operator_bitand_40(
                    field!(this, flags_).read(),
                    128 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32))
            && ({
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::is_word(
                    LvalueRef::bind(this.clone()),
                    {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::previous ( LvalueRef::bind(this.clone()) , )
                    },
                )
            });
        let mut right: bool = (field!(this, current_).read() != field!(this, end_).read())
            && ({
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::is_word(
                    LvalueRef::bind(this.clone()),
                    {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                            LvalueRef::bind(this.clone()),
                            field!(this, current_).read(),
                        )
                    },
                )
            });
        return (left as i32) != (right as i32);
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, results),
            ((field_ptr!(_a0, results)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, results)));
            }
        });
        field!(this, automaton_).write(({ (*_a0.upgrade().deref()).automaton_.clone() }).clone());
        field!(this, first_).write({ (*_a0.upgrade().deref()).first_.clone() });
        field!(this, text_)
            .write(field!(_a0, text_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text_)));
            }
        });
        field!(this, begin_).write({ (*_a0.upgrade().deref()).begin_ });
        field!(this, end_).write({ (*_a0.upgrade().deref()).end_ });
        field!(this, current_).write({ (*_a0.upgrade().deref()).current_ });
        CxxVector::construct(
            field_ptr!(this, captures_),
            ((field_ptr!(_a0, captures_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, captures_)));
            }
        });
        field!(this, flags_).write({ (*_a0.upgrade().deref()).flags_ });
        field!(this, whole_).write({ (*_a0.upgrade().deref()).whole_ });
        field!(this, found_).write({ (*_a0.upgrade().deref()).found_ });
        field!(this, longest_).write({ (*_a0.upgrade().deref()).longest_ });
        CxxVector::construct(
            field_ptr!(this, repeat_position_),
            ((field_ptr!(_a0, repeat_position_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    repeat_position_
                )));
            }
        });
        CxxVector::construct(
            field_ptr!(this, repeat_count_),
            ((field_ptr!(_a0, repeat_count_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    repeat_count_
                )));
            }
        });
        CxxVector::construct(
            field_ptr!(this, frames_),
            ((field_ptr!(_a0, frames_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, frames_)));
            }
        });
    }
}
pub type std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind =
    i32;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_repeat: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 0;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_lazy_repeat: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 1;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 2;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_alternative: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 3;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 4;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_begin: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 5;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_end: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 6;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture {
    #[offset(0)]
    pub first: i64,
    #[offset(8)]
    pub second: i64,
    #[offset(16)]
    pub matched: bool,
}
impl std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture
{
    fn default() -> Self {
        {
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture {
                first: 0_i64,
                second: 0_i64,
                matched: false,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame {
    #[offset(0)]
    #[byte_size(4)]
    pub kind:
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind,
    #[offset(8)]
    pub id: i64,
    #[offset(16)]
    pub current: i64,
    #[offset(24)]
    pub position: i64,
    #[offset(32)]
    pub count: i32,
    #[offset(36)]
    pub flag: bool,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(208)]
pub struct std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(24)]
    pub results: CxxVector<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
    #[offset(24)]
    #[byte_size(8)]
    automaton_: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__>,
    #[offset(32)]
    #[byte_size(8)]
    first_: Ptr<i32>,
    #[offset(40)]
    #[byte_size(32)]
    text_: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    #[offset(72)]
    begin_: i64,
    #[offset(80)]
    end_: i64,
    #[offset(88)]
    current_: i64,
    #[offset(96)]
    #[byte_size(24)]
    captures_: CxxVector<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
    #[offset(120)]
    flags_: std_regex_constants_match_flag_type,
    #[offset(124)]
    whole_: bool,
    #[offset(125)]
    found_: bool,
    #[offset(128)]
    longest_: i64,
    #[offset(136)]
    #[byte_size(24)]
    repeat_position_: CxxVector<i64>,
    #[offset(160)]
    #[byte_size(24)]
    repeat_count_: CxxVector<i32>,
    #[offset(184)]
    #[byte_size(24)]
    frames_: CxxVector<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
}
impl std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
        automaton: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__>>,
        mut flags: std_regex_constants_match_flag_type,
    ) {
        let automaton = automaton.const_cast();
        {
            temporary!(__tmp_92: Value<CxxAllocator<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_92 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_120(
                    field_ptr!(this, results),
                    field!(automaton, subexpressions).read(),
                    LvalueRef::bind(__tmp_92.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, results)));
            }
        });
        field!(this, automaton_).write((automaton).clone());
        field!(this, first_).write((first).clone());
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            field_ptr!(this, text_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text_)));
            }
        });
        field!(this, begin_).write(0_i64);
        field!(this, end_).write(({ distance_121((first).clone(), (last).clone()) }) as i64);
        field!(this, current_).write(0_i64);
        {
            temporary!(__tmp_93: Value<CxxAllocator<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_93 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_120(
                    field_ptr!(this, captures_),
                    field!(automaton, subexpressions).read(),
                    LvalueRef::bind(__tmp_93.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, captures_)));
            }
        });
        field!(this, flags_).write(flags);
        field!(this, whole_).write(false);
        field!(this, found_).write(false);
        field!(this, longest_).write(-1_i32 as i64);
        {
            temporary!(__tmp_94: Value<CxxAllocator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_94 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_116(
                    field_ptr!(this, repeat_position_),
                    { ((*automaton.upgrade().deref()).states).size() },
                    LvalueRef::bind(__tmp_94.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    repeat_position_
                )));
            }
        });
        {
            temporary!(__tmp_95: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_95 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_117(
                    field_ptr!(this, repeat_count_),
                    { ((*automaton.upgrade().deref()).states).size() },
                    LvalueRef::bind(__tmp_95.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    repeat_count_
                )));
            }
        });
        CxxVector::construct(field_ptr!(this, frames_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, frames_)));
            }
        });
        if (({ operator_bitand_40(flags, 128 as std_regex_constants_match_flag_type) }) as u32)
            != 0_u32
        {
            operator_bitand_assign_43(LvalueRef::bind(field_ptr!(this, flags_)), {
                operator_bitnot_42({
                    operator_bitor_41(
                        1 as std_regex_constants_match_flag_type,
                        4 as std_regex_constants_match_flag_type,
                    )
                })
            });
        }
        ({
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::load_4(
                LvalueRef::bind(this.clone()),
                (last).clone(),
                RandomAccessIteratorTag,
            )
        });
    }
    pub fn match_(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        field!(this, whole_).write(true);
        return {
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::run(
                LvalueRef::bind(this.clone()),
                0_i64,
            )
        };
    }
    pub fn search(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        if {
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::run(
                LvalueRef::bind(this.clone()),
                0_i64,
            )
        } {
            return true;
        }
        if (({
            operator_bitand_40(
                field!(this, flags_).read(),
                64 as std_regex_constants_match_flag_type,
            )
        }) as u32)
            != 0_u32
        {
            return false;
        }
        operator_bitor_assign_44(
            LvalueRef::bind(field_ptr!(this, flags_)),
            128 as std_regex_constants_match_flag_type,
        );
        'loop_: while field!(this, begin_).read() != field!(this, end_).read() {
            field!(this, begin_).with_mut(|__v| {
                __v.prefix_inc();
            });
            if {
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::run(
                    LvalueRef::bind(this.clone()),
                    0_i64,
                )
            } {
                return true;
            }
        }
        return false;
    }
    fn load_4(this: LvalueRef<Self>, mut _a0: Ptr<i32>, _a1: RandomAccessIteratorTag) {
        let this = this.as_pointer();
        let _a1: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a1));
    }
    fn at_6(this: LvalueRef<Const<Self>>, mut position: i64, _a1: RandomAccessIteratorTag) -> i32 {
        let this = this.const_cast();
        let _a1: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a1));
        return elem!(field!(this, first_).cloned(), position).read();
    }
    fn at_8(this: LvalueRef<Const<Self>>, mut position: i64) -> i32 {
        let this = this.const_cast();
        return {
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_6(
                LvalueRef::bind(this.clone()),
                position,
                RandomAccessIteratorTag,
            )
        };
    }
    fn previous(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        if field!(this, current_).read() > 0_i64 {
            return {
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8(
                    LvalueRef::bind(this.clone()),
                    field!(this, current_).read() - 1_i64,
                )
            };
        }
        let mut it: Ptr<i32> = field!(this, first_).cloned();
        it.prefix_dec();
        return it.read();
    }
    fn run(this: LvalueRef<Self>, mut start: i64) -> bool {
        let this = this.as_pointer();
        field!(this, current_).write(field!(this, begin_).read());
        field!(this, found_).write(false);
        field!(this, longest_).write(-1_i32 as i64);
        CopyAssignable::copy_assign(
            (field_ptr!(this, captures_)).bind_lvalue(),
            (field_ptr!(this, results)).bind_lvalue_const(),
        )
        .as_pointer();
        {
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::visit(
                LvalueRef::bind(this.clone()),
                start,
            )
        };
        return field!(this, found_).read();
    }
    fn visit(this: LvalueRef<Self>, mut id: i64) {
        let this = this.as_pointer();
        let mut base: usize = ((*this.upgrade().deref()).frames_).size();
        'loop_: while true {
            'loop_: while id >= 0_i64 {
                id = {
                    std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::step ( LvalueRef::bind(this.clone()) , id , )
                };
            }
            if ((*this.upgrade().deref()).frames_).size() == base {
                return;
            }
            let last: Value<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
            > = Rc::new(RefCell::new(
                *({ ((*this.upgrade().deref()).frames_).back() })
                    .upgrade()
                    .deref(),
            ));
            CxxVector::pop_back((field_ptr!(this, frames_)).bind_lvalue());
            field!(this, current_).write({ (*last.borrow()).current });
            id = {
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::resume(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(last.as_pointer()),
                )
            };
        }
    }
    fn push(
        this: LvalueRef<Self>,
        mut kind : std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind,
        mut id: i64,
        mut position: i64,
        mut count: i32,
        mut flag: bool,
    ) {
        let this = this.as_pointer();
        let mut f : std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame = <std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame >::default() ;
        f.kind = kind;
        f.id = id;
        f.current = field!(this, current_).read();
        f.position = position;
        f.count = count;
        f.flag = flag;
        CxxVector::push_back((field_ptr!(this, frames_)).bind_lvalue(), f);
    }
    fn step(this: LvalueRef<Self>, mut id: i64) -> i64 {
        let this = this.as_pointer();
        let mut state: std___cpp2rust_regex_state = *({
            ((*field!(this, automaton_).cloned().upgrade().deref()).states).element(id as usize)
        })
        .upgrade()
        .deref();
        'switch: {
            match { state.opcode } {
                __v if __v == std___cpp2rust_regex_opcode_match => {
                    if (field!(this, current_).read() == field!(this, end_).read())
                        || (!({
                            std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::matches(
                                LvalueRef::bind({
                                    ((*field!(this, automaton_).cloned().upgrade().deref())
                                        .matchers)
                                        .element(state.index)
                                }),
                                {
                                    std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(this.clone()) , field!(this , current_).read() , )
                                },
                                LvalueRef::bind(field_ptr!(
                                    field!(this, automaton_).cloned(),
                                    traits
                                )),
                            )
                        }))
                    {
                        return -1_i32 as i64;
                    }
                    field!(this, current_).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_repeat => {
                    if state.negated {
                        {
                            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_lazy_repeat , id , 0_i64 , 0 , false , )
                        };
                        return state.next;
                    }
                    return if {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::may_repeat ( LvalueRef::bind(this.clone()) , id , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_repeat , )
                    } {
                        state.alt
                    } else {
                        state.next
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_alternative => {
                    {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_alternative , id , 0_i64 , 0 , false , )
                    };
                    return state.alt;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_begin => {
                    {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_begin ,   state . index as i64   , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , first).read() , 0 , false , )
                    };
                    let __rhs = field!(this, current_).read();
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        first
                    )
                    .write(__rhs);
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_end => {
                    {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_end ,   state . index as i64   , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , second).read() , 0 , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , matched).read() , )
                    };
                    let __rhs = field!(this, current_).read();
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        second
                    )
                    .write(__rhs);
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        matched
                    )
                    .write(true);
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_line_begin => {
                    return if {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_line_begin ( LvalueRef::bind(this.clone()) , )
                    } {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_line_end => {
                    return if {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_line_end ( LvalueRef::bind(this.clone()) , )
                    } {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_word_boundary => {
                    return if (({
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_word_boundary ( LvalueRef::bind(this.clone()) , )
                    }) as i32)
                        != (state.negated as i32)
                    {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_lookahead => {
                    return if (({
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::look_ahead ( LvalueRef::bind(this.clone()) , state . alt , )
                    }) as i32)
                        != (state.negated as i32)
                    {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_backref => {
                    return if {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::match_back_reference ( LvalueRef::bind(this.clone()) , LvalueRef ::bind (  { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  ) , )
                    } {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_accept => {
                    {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::accept ( LvalueRef::bind(this.clone()) , )
                    };
                    return -1_i32 as i64;
                }
                _ => {
                    return state.next;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
    fn resume(
        this: LvalueRef<Self>,
        last: LvalueRef<
            Const<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
            >,
        >,
    ) -> i64 {
        let this = this.as_pointer();
        let last = last.const_cast();
        'switch: {
            match { field!(last, kind).read()  } { __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_repeat  => { let __rhs = field!(last, position).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
let __rhs = field!(last, count).read() ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_lazy_repeat  => { return if ( ! ( field!(this , found_).read() ) ) && (   { std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::may_repeat ( LvalueRef::bind(this.clone()) , field!(last, id).read() , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat , ) }   ) { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , alt).read() } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat  => { let __rhs = field!(last, position).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
let __rhs = field!(last, count).read() ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_alternative  => { if   ( (   { operator_bitand_29 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   { return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
} ( { std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge , field!(last, id).read() , 0_i64 , 0 , field!(this , found_).read() , ) } ) ;
field!(this , found_) .write( false ) ;
return field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge  => { field!(this , found_) .write( ( field!(this , found_).read() ) || ( field!(last, flag).read() ) ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_begin  => { let __rhs = field!(last, position).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , first) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, _ => { let __rhs = field!(last, position).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , second) .write( __rhs ) ;
let __rhs = field!(last, flag).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , matched) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, }
        };
        panic!("ub: non-void function does not return a value")
    }
    fn may_repeat(
        this: LvalueRef<Self>,
        mut id: i64,
        mut kind : std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind,
    ) -> bool {
        let this = this.as_pointer();
        let mut position: i64 =
            ({ ((*this.upgrade().deref()).repeat_position_).element(id as usize) }).read();
        let mut count: i32 =
            ({ ((*this.upgrade().deref()).repeat_count_).element(id as usize) }).read();
        let mut moved: bool = (count == 0) || (position != field!(this, current_).read());
        if (!(moved)) && (count >= 2) {
            return false;
        }
        ({
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push(
                LvalueRef::bind(this.clone()),
                kind,
                id,
                position,
                count,
                false,
            )
        });
        let __rhs = field!(this, current_).read();
        ({ ((*this.upgrade().deref()).repeat_position_).element(id as usize) }).write(__rhs);
        let __rhs = if moved { 1 } else { count + 1 };
        ({ ((*this.upgrade().deref()).repeat_count_).element(id as usize) }).write(__rhs);
        return true;
    }
    fn match_back_reference(
        this: LvalueRef<Self>,
        group: LvalueRef<
            Const<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    ) -> bool {
        let this = this.as_pointer();
        let group = group.const_cast();
        if !(field!(group, matched).read()) {
            return false;
        }
        let mut length: i64 = { field!(group, second).read() } - { field!(group, first).read() };
        if length > (field!(this, end_).read() - field!(this, current_).read()) {
            return false;
        }
        let mut icase: bool = (({
            operator_bitand_29(
                field!(field!(this, automaton_).cloned(), flags).read(),
                1 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32;
        {
            let mut i: i64 = 0_i64;
            'loop_: while i < length {
                'for_body: {
                    let mut a: i32 = {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(this.clone()) ,  { field!(group, first).read()  } + { i  }  , )
                    };
                    let mut b: i32 = {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(this.clone()) ,   field!(this , current_).read() + i   , )
                    };
                    if if icase {
                        ({
                            {
                                std_regex_traits_wchar_t_::translate_nocase(
                                    LvalueRef::bind(field_ptr!(
                                        field!(this, automaton_).cloned(),
                                        traits
                                    )),
                                    a,
                                )
                            }
                        } != {
                            {
                                std_regex_traits_wchar_t_::translate_nocase(
                                    LvalueRef::bind(field_ptr!(
                                        field!(this, automaton_).cloned(),
                                        traits
                                    )),
                                    b,
                                )
                            }
                        })
                    } else {
                        a != b
                    } {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        {
            field!(this, current_).with_mut(|__v| *__v = *__v + length)
        };
        return true;
    }
    fn accept(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ((field!(this, whole_).read())
            && (field!(this, current_).read() != field!(this, end_).read()))
            || ((field!(this, current_).read() == field!(this, begin_).read())
                && ((({
                    operator_bitand_40(
                        field!(this, flags_).read(),
                        32 as std_regex_constants_match_flag_type,
                    )
                }) as u32)
                    != 0_u32))
        {
            return;
        }
        field!(this, found_).write(true);
        if (({
            operator_bitand_29(
                field!(field!(this, automaton_).cloned(), flags).read(),
                16 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32
        {
            CopyAssignable::copy_assign(
                (field_ptr!(this, results)).bind_lvalue(),
                (field_ptr!(this, captures_)).bind_lvalue_const(),
            )
            .as_pointer();
        } else if field!(this, longest_).read() < field!(this, current_).read() {
            field!(this, longest_).write(field!(this, current_).read());
            CopyAssignable::copy_assign(
                (field_ptr!(this, results)).bind_lvalue(),
                (field_ptr!(this, captures_)).bind_lvalue_const(),
            )
            .as_pointer();
        }
    }
    fn look_ahead(this: LvalueRef<Self>, mut start: i64) -> bool {
        let this = this.as_pointer();
        object!(
            results_before,
            CxxVector<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
            |results_before| CxxVector::construct(
                results_before.clone(),
                ((field_ptr!(this, results)).bind_lvalue_const(),)
            )
        );
        object!(
            captures_before,
            CxxVector<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
            |captures_before| CxxVector::construct(
                captures_before.clone(),
                ((field_ptr!(this, captures_)).bind_lvalue_const(),)
            )
        );
        object!(repeat_position, CxxVector<i64>, |repeat_position| {
            temporary!(__tmp_96: Value<CxxAllocator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_96 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_116(
                    repeat_position.clone(),
                    { ((*this.upgrade().deref()).repeat_position_).size() },
                    LvalueRef::bind(__tmp_96.as_pointer()),
                )
            }
        });
        object!(repeat_count, CxxVector<i32>, |repeat_count| {
            temporary!(__tmp_97: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_97 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_117(
                    repeat_count.clone(),
                    { ((*this.upgrade().deref()).repeat_count_).size() },
                    LvalueRef::bind(__tmp_97.as_pointer()),
                )
            }
        });
        object!(
            repeat_position_before,
            CxxVector<i64>,
            |repeat_position_before| CxxVector::construct(
                repeat_position_before.clone(),
                ((field_ptr!(this, repeat_position_)).bind_lvalue_const(),)
            )
        );
        object!(repeat_count_before, CxxVector<i32>, |repeat_count_before| {
            CxxVector::construct(
                repeat_count_before.clone(),
                ((field_ptr!(this, repeat_count_)).bind_lvalue_const(),),
            )
        });
        let mut begin: i64 = field!(this, begin_).read();
        let mut current: i64 = field!(this, current_).read();
        let mut longest: i64 = field!(this, longest_).read();
        let mut whole: bool = field!(this, whole_).read();
        let mut found: bool = field!(this, found_).read();
        field!(this, begin_).write(field!(this, current_).read());
        field!(this, whole_).write(false);
        CopyAssignable::copy_assign(
            (field_ptr!(this, results)).bind_lvalue(),
            (field_ptr!(this, captures_)).bind_lvalue_const(),
        )
        .as_pointer();
        CopyAssignable::copy_assign(
            (field_ptr!(this, repeat_position_)).bind_lvalue(),
            (repeat_position.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        CopyAssignable::copy_assign(
            (field_ptr!(this, repeat_count_)).bind_lvalue(),
            (repeat_count.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        let mut matches: bool = {
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::run(
                LvalueRef::bind(this.clone()),
                start,
            )
        };
        CopyAssignable::copy_assign(
            (field_ptr!(this, captures_)).bind_lvalue(),
            (captures_before.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        if matches {
            {
                let mut i: usize = 0_usize;
                'loop_: while i < ((*this.upgrade().deref()).results).size() {
                    'for_body: {
                        if field!({ ((*this.upgrade().deref()).results).element(i) }, matched)
                            .read()
                        {
                            let __rhs = *({ ((*this.upgrade().deref()).results).element(i) })
                                .upgrade()
                                .deref();
                            ({ ((*this.upgrade().deref()).captures_).element(i) }).write(__rhs);
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        CopyAssignable::copy_assign(
            (field_ptr!(this, results)).bind_lvalue(),
            (results_before.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        CopyAssignable::copy_assign(
            (field_ptr!(this, repeat_position_)).bind_lvalue(),
            (repeat_position_before.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        CopyAssignable::copy_assign(
            (field_ptr!(this, repeat_count_)).bind_lvalue(),
            (repeat_count_before.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        field!(this, begin_).write(begin);
        field!(this, current_).write(current);
        field!(this, longest_).write(longest);
        field!(this, whole_).write(whole);
        field!(this, found_).write(found);
        return matches;
    }
    fn is_multiline(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((({
            operator_bitand_29(
                field!(field!(this, automaton_).cloned(), flags).read(),
                16 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32)
            && ((({
                operator_bitand_29(
                    field!(field!(this, automaton_).cloned(), flags).read(),
                    2048 as std_regex_constants_syntax_option_type,
                )
            }) as u32)
                != 0_u32);
    }
    fn ends_line(mut c: i32) -> bool {
        return (c == (('\n' as i8) as i32)) || (c == (('\r' as i8) as i32));
    }
    fn at_line_begin(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        if field!(this, current_).read() == field!(this, begin_).read() {
            if (({
                operator_bitand_40(
                    field!(this, flags_).read(),
                    1 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32
            {
                return false;
            }
            if (({
                operator_bitand_40(
                    field!(this, flags_).read(),
                    128 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                == 0_u32
            {
                return true;
            }
        }
        return ({
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::is_multiline ( LvalueRef::bind(this.clone()) , )
        }) && ({
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::ends_line(
                {
                    std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::previous ( LvalueRef::bind(this.clone()) , )
                },
            )
        });
    }
    fn at_line_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        if field!(this, current_).read() == field!(this, end_).read() {
            return (({
                operator_bitand_40(
                    field!(this, flags_).read(),
                    2 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                == 0_u32;
        }
        return ({
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::is_multiline ( LvalueRef::bind(this.clone()) , )
        }) && ({
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::ends_line(
                {
                    std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(this.clone()) , field!(this , current_).read() , )
                },
            )
        });
    }
    fn is_word(this: LvalueRef<Const<Self>>, mut c: i32) -> bool {
        let this = this.const_cast();
        let name: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([('w' as i8) as i32])));
        return {
            std_regex_traits_wchar_t_::isctype(
                LvalueRef::bind(field_ptr!(field!(this, automaton_).cloned(), traits)),
                c,
                {
                    std_regex_traits_wchar_t_::lookup_classname_8_const_wchar_t_ptr(
                        LvalueRef::bind(field_ptr!(field!(this, automaton_).cloned(), traits)),
                        name.decay(),
                        name.decay().offset((1) as isize),
                        false,
                    )
                },
            )
        };
    }
    fn at_word_boundary(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        if ((field!(this, current_).read() == field!(this, begin_).read())
            && ((({
                operator_bitand_40(
                    field!(this, flags_).read(),
                    4 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32))
            || ((field!(this, current_).read() == field!(this, end_).read())
                && ((({
                    operator_bitand_40(
                        field!(this, flags_).read(),
                        8 as std_regex_constants_match_flag_type,
                    )
                }) as u32)
                    != 0_u32))
        {
            return false;
        }
        let mut left: bool = ((field!(this, current_).read() != field!(this, begin_).read())
            || ((({
                operator_bitand_40(
                    field!(this, flags_).read(),
                    128 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32))
            && ({
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::is_word(
                    LvalueRef::bind(this.clone()),
                    {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::previous ( LvalueRef::bind(this.clone()) , )
                    },
                )
            });
        let mut right: bool = (field!(this, current_).read() != field!(this, end_).read())
            && ({
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::is_word(
                    LvalueRef::bind(this.clone()),
                    {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(this.clone()) , field!(this , current_).read() , )
                    },
                )
            });
        return (left as i32) != (right as i32);
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        CxxVector::construct(
            field_ptr!(this, results),
            ((field_ptr!(_a0, results)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, results)));
            }
        });
        field!(this, automaton_).write((field!(_a0, automaton_).cloned()).clone());
        field!(this, first_).write(field!(_a0, first_).cloned());
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            field_ptr!(this, text_),
            LvalueRef::bind(field_ptr!(_a0, text_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text_)));
            }
        });
        field!(this, begin_).write(field!(_a0, begin_).read());
        field!(this, end_).write(field!(_a0, end_).read());
        field!(this, current_).write(field!(_a0, current_).read());
        CxxVector::construct(
            field_ptr!(this, captures_),
            ((field_ptr!(_a0, captures_)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, captures_)));
            }
        });
        field!(this, flags_).write(field!(_a0, flags_).read());
        field!(this, whole_).write(field!(_a0, whole_).read());
        field!(this, found_).write(field!(_a0, found_).read());
        field!(this, longest_).write(field!(_a0, longest_).read());
        CxxVector::construct(
            field_ptr!(this, repeat_position_),
            ((field_ptr!(_a0, repeat_position_)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    repeat_position_
                )));
            }
        });
        CxxVector::construct(
            field_ptr!(this, repeat_count_),
            ((field_ptr!(_a0, repeat_count_)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    repeat_count_
                )));
            }
        });
        CxxVector::construct(
            field_ptr!(this, frames_),
            ((field_ptr!(_a0, frames_)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, frames_)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, results),
            ((field_ptr!(_a0, results)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, results)));
            }
        });
        field!(this, automaton_).write(({ (*_a0.upgrade().deref()).automaton_.clone() }).clone());
        field!(this, first_).write({ (*_a0.upgrade().deref()).first_.clone() });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            field_ptr!(this, text_),
            RvalueRef::bind(field_ptr!(_a0, text_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text_)));
            }
        });
        field!(this, begin_).write({ (*_a0.upgrade().deref()).begin_ });
        field!(this, end_).write({ (*_a0.upgrade().deref()).end_ });
        field!(this, current_).write({ (*_a0.upgrade().deref()).current_ });
        CxxVector::construct(
            field_ptr!(this, captures_),
            ((field_ptr!(_a0, captures_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, captures_)));
            }
        });
        field!(this, flags_).write({ (*_a0.upgrade().deref()).flags_ });
        field!(this, whole_).write({ (*_a0.upgrade().deref()).whole_ });
        field!(this, found_).write({ (*_a0.upgrade().deref()).found_ });
        field!(this, longest_).write({ (*_a0.upgrade().deref()).longest_ });
        CxxVector::construct(
            field_ptr!(this, repeat_position_),
            ((field_ptr!(_a0, repeat_position_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    repeat_position_
                )));
            }
        });
        CxxVector::construct(
            field_ptr!(this, repeat_count_),
            ((field_ptr!(_a0, repeat_count_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(
                    this,
                    repeat_count_
                )));
            }
        });
        CxxVector::construct(
            field_ptr!(this, frames_),
            ((field_ptr!(_a0, frames_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, frames_)));
            }
        });
    }
}
pub fn regex_match_122(
    s: LvalueRef<Const<Vec<i8>>>,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let s = s.const_cast();
    let re = re.const_cast();
    object!(results, std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::constructor_1());
    {
        temporary!(__tmp_98: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_99: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(__tmp_98 = Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay()))));
            temporary!(
                __tmp_99 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                    (s.decay()).to_last()
                )))
            );
            __cpp2rust_regex_run_109(
                ParameterObject::bind(__tmp_98.as_pointer()),
                ParameterObject::bind(__tmp_99.as_pointer()),
                LvalueRef::bind(results.as_pointer()),
                LvalueRef::bind((re).clone()),
                flags,
                true,
            )
        };
    };
}
pub fn regex_search_106(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    results: LvalueRef<
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let results = results.as_pointer();
    let re = re.const_cast();
    return {
        __cpp2rust_regex_run_111(
            first,
            last,
            LvalueRef::bind((results).clone()),
            LvalueRef::bind((re).clone()),
            flags,
            false,
        )
    };
}
pub fn regex_search_107(
    mut first: Ptr<i32>,
    mut last: Ptr<i32>,
    results: LvalueRef<
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let results = results.as_pointer();
    let re = re.const_cast();
    return {
        __cpp2rust_regex_run_113(
            first,
            last,
            LvalueRef::bind((results).clone()),
            LvalueRef::bind((re).clone()),
            flags,
            false,
        )
    };
}
pub fn regex_search_108(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    results: LvalueRef<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let results = results.as_pointer();
    let re = re.const_cast();
    {
        temporary!(__tmp_100: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_101: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_100,
                Constructor::construct(
                    __tmp_100.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_101,
                Constructor::construct(
                    __tmp_101.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            __cpp2rust_regex_run_109(
                ParameterObject::bind(__tmp_100.as_pointer()),
                ParameterObject::bind(__tmp_101.as_pointer()),
                LvalueRef::bind((results).clone()),
                LvalueRef::bind((re).clone()),
                flags,
                false,
            )
        };
    };
}
pub fn regex_search_123(
    s: LvalueRef<Const<Vec<i8>>>,
    results: LvalueRef<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let s = s.const_cast();
    let results = results.as_pointer();
    let re = re.const_cast();
    {
        temporary!(__tmp_102: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_103: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(__tmp_102 = Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay()))));
            temporary!(
                __tmp_103 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                    (s.decay()).to_last()
                )))
            );
            __cpp2rust_regex_run_109(
                ParameterObject::bind(__tmp_102.as_pointer()),
                ParameterObject::bind(__tmp_103.as_pointer()),
                LvalueRef::bind((results).clone()),
                LvalueRef::bind((re).clone()),
                flags,
                false,
            )
        };
    };
}
thread_local!(
    static names_73: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"NUL"),
        Ptr::<i8>::from_string_literal(b"SOH"),
        Ptr::<i8>::from_string_literal(b"STX"),
        Ptr::<i8>::from_string_literal(b"ETX"),
        Ptr::<i8>::from_string_literal(b"EOT"),
        Ptr::<i8>::from_string_literal(b"ENQ"),
        Ptr::<i8>::from_string_literal(b"ACK"),
        Ptr::<i8>::from_string_literal(b"alert"),
        Ptr::<i8>::from_string_literal(b"backspace"),
        Ptr::<i8>::from_string_literal(b"tab"),
        Ptr::<i8>::from_string_literal(b"newline"),
        Ptr::<i8>::from_string_literal(b"vertical-tab"),
        Ptr::<i8>::from_string_literal(b"form-feed"),
        Ptr::<i8>::from_string_literal(b"carriage-return"),
        Ptr::<i8>::from_string_literal(b"SO"),
        Ptr::<i8>::from_string_literal(b"SI"),
        Ptr::<i8>::from_string_literal(b"DLE"),
        Ptr::<i8>::from_string_literal(b"DC1"),
        Ptr::<i8>::from_string_literal(b"DC2"),
        Ptr::<i8>::from_string_literal(b"DC3"),
        Ptr::<i8>::from_string_literal(b"DC4"),
        Ptr::<i8>::from_string_literal(b"NAK"),
        Ptr::<i8>::from_string_literal(b"SYN"),
        Ptr::<i8>::from_string_literal(b"ETB"),
        Ptr::<i8>::from_string_literal(b"CAN"),
        Ptr::<i8>::from_string_literal(b"EM"),
        Ptr::<i8>::from_string_literal(b"SUB"),
        Ptr::<i8>::from_string_literal(b"ESC"),
        Ptr::<i8>::from_string_literal(b"IS4"),
        Ptr::<i8>::from_string_literal(b"IS3"),
        Ptr::<i8>::from_string_literal(b"IS2"),
        Ptr::<i8>::from_string_literal(b"IS1"),
        Ptr::<i8>::from_string_literal(b"space"),
        Ptr::<i8>::from_string_literal(b"exclamation-mark"),
        Ptr::<i8>::from_string_literal(b"quotation-mark"),
        Ptr::<i8>::from_string_literal(b"number-sign"),
        Ptr::<i8>::from_string_literal(b"dollar-sign"),
        Ptr::<i8>::from_string_literal(b"percent-sign"),
        Ptr::<i8>::from_string_literal(b"ampersand"),
        Ptr::<i8>::from_string_literal(b"apostrophe"),
        Ptr::<i8>::from_string_literal(b"left-parenthesis"),
        Ptr::<i8>::from_string_literal(b"right-parenthesis"),
        Ptr::<i8>::from_string_literal(b"asterisk"),
        Ptr::<i8>::from_string_literal(b"plus-sign"),
        Ptr::<i8>::from_string_literal(b"comma"),
        Ptr::<i8>::from_string_literal(b"hyphen"),
        Ptr::<i8>::from_string_literal(b"period"),
        Ptr::<i8>::from_string_literal(b"slash"),
        Ptr::<i8>::from_string_literal(b"zero"),
        Ptr::<i8>::from_string_literal(b"one"),
        Ptr::<i8>::from_string_literal(b"two"),
        Ptr::<i8>::from_string_literal(b"three"),
        Ptr::<i8>::from_string_literal(b"four"),
        Ptr::<i8>::from_string_literal(b"five"),
        Ptr::<i8>::from_string_literal(b"six"),
        Ptr::<i8>::from_string_literal(b"seven"),
        Ptr::<i8>::from_string_literal(b"eight"),
        Ptr::<i8>::from_string_literal(b"nine"),
        Ptr::<i8>::from_string_literal(b"colon"),
        Ptr::<i8>::from_string_literal(b"semicolon"),
        Ptr::<i8>::from_string_literal(b"less-than-sign"),
        Ptr::<i8>::from_string_literal(b"equals-sign"),
        Ptr::<i8>::from_string_literal(b"greater-than-sign"),
        Ptr::<i8>::from_string_literal(b"question-mark"),
        Ptr::<i8>::from_string_literal(b"commercial-at"),
    ])));
);
thread_local!(
    static more_names_74: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"left-square-bracket"),
        Ptr::<i8>::from_string_literal(b"backslash"),
        Ptr::<i8>::from_string_literal(b"right-square-bracket"),
        Ptr::<i8>::from_string_literal(b"circumflex"),
        Ptr::<i8>::from_string_literal(b"underscore"),
        Ptr::<i8>::from_string_literal(b"grave-accent"),
    ])));
);
thread_local!(
    static last_names_75: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"left-curly-bracket"),
        Ptr::<i8>::from_string_literal(b"vertical-line"),
        Ptr::<i8>::from_string_literal(b"right-curly-bracket"),
        Ptr::<i8>::from_string_literal(b"tilde"),
        Ptr::<i8>::from_string_literal(b"DEL"),
    ])));
);
thread_local!(
    static names_76: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"d"),
        Ptr::<i8>::from_string_literal(b"w"),
        Ptr::<i8>::from_string_literal(b"s"),
        Ptr::<i8>::from_string_literal(b"alnum"),
        Ptr::<i8>::from_string_literal(b"alpha"),
        Ptr::<i8>::from_string_literal(b"blank"),
        Ptr::<i8>::from_string_literal(b"cntrl"),
        Ptr::<i8>::from_string_literal(b"digit"),
        Ptr::<i8>::from_string_literal(b"graph"),
        Ptr::<i8>::from_string_literal(b"lower"),
        Ptr::<i8>::from_string_literal(b"print"),
        Ptr::<i8>::from_string_literal(b"punct"),
        Ptr::<i8>::from_string_literal(b"space"),
        Ptr::<i8>::from_string_literal(b"upper"),
        Ptr::<i8>::from_string_literal(b"xdigit"),
    ])));
);
thread_local!(
    static masks_77: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        8 as u32,
        (1024 as u32) | (4096 as u32),
        32 as u32,
        1024 as u32,
        4 as u32,
        2048 as u32,
        256 as u32,
        8 as u32,
        128 as u32,
        2 as u32,
        64 as u32,
        512 as u32,
        32 as u32,
        1 as u32,
        16 as u32,
    ])));
);
thread_local!(
    static names_78: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"d"),
        Ptr::<i8>::from_string_literal(b"w"),
        Ptr::<i8>::from_string_literal(b"s"),
        Ptr::<i8>::from_string_literal(b"alnum"),
        Ptr::<i8>::from_string_literal(b"alpha"),
        Ptr::<i8>::from_string_literal(b"blank"),
        Ptr::<i8>::from_string_literal(b"cntrl"),
        Ptr::<i8>::from_string_literal(b"digit"),
        Ptr::<i8>::from_string_literal(b"graph"),
        Ptr::<i8>::from_string_literal(b"lower"),
        Ptr::<i8>::from_string_literal(b"print"),
        Ptr::<i8>::from_string_literal(b"punct"),
        Ptr::<i8>::from_string_literal(b"space"),
        Ptr::<i8>::from_string_literal(b"upper"),
        Ptr::<i8>::from_string_literal(b"xdigit"),
    ])));
);
thread_local!(
    static masks_79: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        8 as u32,
        (1024 as u32) | (4096 as u32),
        32 as u32,
        1024 as u32,
        4 as u32,
        2048 as u32,
        256 as u32,
        8 as u32,
        128 as u32,
        2 as u32,
        64 as u32,
        512 as u32,
        32 as u32,
        1 as u32,
        16 as u32,
    ])));
);
pub fn show_124(
    mut pattern: Ptr<i8>,
    text: LvalueRef<Const<Vec<i8>>>,
    mut flags: std_regex_constants_syntax_option_type,
    mut mf: std_regex_constants_match_flag_type,
) {
    let text = text.const_cast();
    match ::libcc2rs::catch::<()>(&["St11regex_error"], || {
        object!(
            re,
            std_basic_regex_char__std_regex_traits_char__::constructor_2((pattern).clone(), flags)
        );
        object!(m, std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::constructor_1());
        let mut found: bool = {
            regex_search_123(
                LvalueRef::bind((text).clone()),
                LvalueRef::bind(m.as_pointer()),
                LvalueRef::bind(re.as_pointer()),
                mf,
            )
        };
        printf!(
            b"/%s/ ~ \'%s\': %d %zu",
            (pattern).clone(),
            text.decay(),
            found as i32,
            {
                std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::size ( LvalueRef::bind(m .as_pointer() ) , )
            }
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i
                < ({
                    std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::size ( LvalueRef::bind(m .as_pointer() ) , )
                })
            {
                'for_body: {
                    {
                        temporary!(__tmp_104: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        printf!( b" [%s|%td|%td|%d]" ,  temporary!(__tmp_104,   { std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::str ( LvalueRef::bind((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(m .as_pointer() ) , i , ) }   ).const_cast() ) , __tmp_104.as_pointer() , ) }   ) .decay()  ,   { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::position ( LvalueRef::bind(m .as_pointer() ) , i , ) }   ,   { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::length ( LvalueRef::bind(m .as_pointer() ) , i , ) }   ,   field!((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(m .as_pointer() ) , i , ) }   ).const_cast(), matched).read() as i32   )
                    };
                }
                i.prefix_inc();
            }
        }
        if found {
            {
                temporary!(__tmp_105: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_106: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                printf!( b" p=\'%s\' s=\'%s\'" ,  temporary!(__tmp_105,   { std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::str ( LvalueRef::bind((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::prefix ( LvalueRef::bind(m .as_pointer() ) , ) }   ).const_cast() ) , __tmp_105.as_pointer() , ) }   ) .decay()  ,  temporary!(__tmp_106,   { std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::str ( LvalueRef::bind((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::suffix ( LvalueRef::bind(m .as_pointer() ) , ) }   ).const_cast() ) , __tmp_106.as_pointer() , ) }   ) .decay()  )
            };
        }
        printf!(
            b" full=%d marks=%u\n",
            ({
                regex_match_122(
                    LvalueRef::bind((text).clone()),
                    LvalueRef::bind(re.as_pointer()),
                    mf,
                )
            }) as i32,
            {
                std_basic_regex_char__std_regex_traits_char__::mark_count(LvalueRef::bind(
                    re.as_pointer(),
                ))
            }
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_regex_error>>("St11regex_error") {
                let e: Ptr<std_regex_error> = (__thrown).clone();
                printf!(
                    b"/%s/: error %d %s\n",
                    (pattern).clone(),
                    ({ std_regex_error::code(LvalueRef::bind((e).clone()),) }) as i32,
                    { std_runtime_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)),) }
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_107: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_107 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab12cd34")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"([0-9]+)"),
                LvalueRef::bind(__tmp_107.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_108: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_108 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a|ab|abc"),
                LvalueRef::bind(__tmp_108.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_109: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_109 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a|ab|abc"),
                LvalueRef::bind(__tmp_109.as_pointer()),
                64 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_110: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_110 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abb")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(a*)(ab)*(b*)"),
                LvalueRef::bind(__tmp_110.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_111: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_111 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abb")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(a*)(ab)*(b*)"),
                LvalueRef::bind(__tmp_111.as_pointer()),
                64 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_112: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_112 = Rc::new(RefCell::new({
                    let mut __bytes =
                        (Ptr::<i8>::from_string_literal(b"key = \"some value\"")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"^(\\w+)\\s*=\\s*(\"[^\"]*\"|\\d+)$"),
                LvalueRef::bind(__tmp_112.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_113: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_113 = Rc::new(RefCell::new({
                    let mut __bytes =
                        (Ptr::<i8>::from_string_literal(b"me joe@example.com x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(\\w+)@(\\w+)\\.com"),
                LvalueRef::bind(__tmp_113.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_114: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_114 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"aXXbYYb")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a.*?b"),
                LvalueRef::bind(__tmp_114.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_115: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_115 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"aXXbYYb")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a.*b"),
                LvalueRef::bind(__tmp_115.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_116: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_116 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abababab")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(ab){2,3}"),
                LvalueRef::bind(__tmp_116.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_117: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_117 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abababab")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(ab){2,3}?"),
                LvalueRef::bind(__tmp_117.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_118: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_118 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"aaaa")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a{3}"),
                LvalueRef::bind(__tmp_118.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_119: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_119 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"aaaa")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a{2,}"),
                LvalueRef::bind(__tmp_119.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_120: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_120 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"aaab")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(a{0,2}){2}b"),
                LvalueRef::bind(__tmp_120.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_121: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_121 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"ac")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(a)(b)?(c)?"),
                LvalueRef::bind(__tmp_121.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_122: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_122 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(a)|(b)"),
                LvalueRef::bind(__tmp_122.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_123: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_123 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"zaacbbbcac")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(z)((a+)?(b+)?(c))*"),
                LvalueRef::bind(__tmp_123.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_124: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_124 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abcabcx")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(.*)\\1"),
                LvalueRef::bind(__tmp_124.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_125: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_125 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(a*)*"),
                LvalueRef::bind(__tmp_125.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_126: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_126 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(a*)+"),
                LvalueRef::bind(__tmp_126.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_127: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_127 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"ababc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(?:a|b)+c"),
                LvalueRef::bind(__tmp_127.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_128: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_128 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a foo b")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"\\bfoo\\b"),
                LvalueRef::bind(__tmp_128.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_129: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_129 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"foo")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"\\Boo"),
                LvalueRef::bind(__tmp_129.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_130: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_130 = Rc::new(RefCell::new({
                    let mut __bytes =
                        (Ptr::<i8>::from_string_literal(b"foobaz foobar")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"foo(?=bar)"),
                LvalueRef::bind(__tmp_130.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_131: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_131 = Rc::new(RefCell::new({
                    let mut __bytes =
                        (Ptr::<i8>::from_string_literal(b"foobar foobaz")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"foo(?!bar)"),
                LvalueRef::bind(__tmp_131.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_132: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_132 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"baaabac")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(?=(a+))a*b\\1"),
                LvalueRef::bind(__tmp_132.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_133: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_133 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"xy")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"x(?=^y)"),
                LvalueRef::bind(__tmp_133.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_134: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_134 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"9 x_1")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[[:alpha:]_][[:alnum:]_]*"),
                LvalueRef::bind(__tmp_134.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_135: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_135 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abcxyzabc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[^a-c]+"),
                LvalueRef::bind(__tmp_135.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_136: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_136 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"foo&")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[a-z&&]+"),
                LvalueRef::bind(__tmp_136.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_137: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_137 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"1-2")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[\\d-]+"),
                LvalueRef::bind(__tmp_137.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_138: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_138 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a-a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[a-]+"),
                LvalueRef::bind(__tmp_138.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_139: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_139 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"-a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[-a]+"),
                LvalueRef::bind(__tmp_139.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_140: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_140 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"]a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[]a]"),
                LvalueRef::bind(__tmp_140.as_pointer()),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_141: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_141 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"]ab")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[^]a]"),
                LvalueRef::bind(__tmp_141.as_pointer()),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_142: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_142 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a-x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[[.hyphen.]x]+"),
                LvalueRef::bind(__tmp_142.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_143: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_143 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"xAa")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[[=a=]]+"),
                LvalueRef::bind(__tmp_143.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_144: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_144 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"$a.b")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[\\w.]+"),
                LvalueRef::bind(__tmp_144.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_145: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_145 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"xhello C")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"HeLLo [a-f]"),
                LvalueRef::bind(__tmp_145.as_pointer()),
                {
                    operator_bitor_30(
                        16 as std_regex_constants_syntax_option_type,
                        1 as std_regex_constants_syntax_option_type,
                    )
                },
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_146: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_146 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"aA")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(a)\\1"),
                LvalueRef::bind(__tmp_146.as_pointer()),
                1 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_147: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_147 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"xy")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[^X]"),
                LvalueRef::bind(__tmp_147.as_pointer()),
                1 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_148: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_148 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abC")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[[:upper:]]+"),
                LvalueRef::bind(__tmp_148.as_pointer()),
                1 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_149: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_149 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abC")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"[A-Z]+"),
                LvalueRef::bind(__tmp_149.as_pointer()),
                8 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_150: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_150 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a\nb")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"^b"),
                LvalueRef::bind(__tmp_150.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_151: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_151 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a\nb")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"^b"),
                LvalueRef::bind(__tmp_151.as_pointer()),
                {
                    operator_bitor_30(
                        16 as std_regex_constants_syntax_option_type,
                        2048 as std_regex_constants_syntax_option_type,
                    )
                },
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_152: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_152 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a\nb")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a$"),
                LvalueRef::bind(__tmp_152.as_pointer()),
                {
                    operator_bitor_30(
                        16 as std_regex_constants_syntax_option_type,
                        2048 as std_regex_constants_syntax_option_type,
                    )
                },
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_153: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_153 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a\nb")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a$"),
                LvalueRef::bind(__tmp_153.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_154: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_154 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"xabbc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a\\(b*\\)c"),
                LvalueRef::bind(__tmp_154.as_pointer()),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_155: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_155 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"aaa")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a\\{2\\}"),
                LvalueRef::bind(__tmp_155.as_pointer()),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_156: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_156 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"aa")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"\\(a\\)\\1"),
                LvalueRef::bind(__tmp_156.as_pointer()),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_157: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_157 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a+")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a+"),
                LvalueRef::bind(__tmp_157.as_pointer()),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_158: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_158 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a|b")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a|b"),
                LvalueRef::bind(__tmp_158.as_pointer()),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_159: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_159 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a\nb"),
                LvalueRef::bind(__tmp_159.as_pointer()),
                256 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_160: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_160 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a+\nb"),
                LvalueRef::bind(__tmp_160.as_pointer()),
                512 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_161: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_161 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"A/")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"\\101\\/"),
                LvalueRef::bind(__tmp_161.as_pointer()),
                128 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_162: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_162 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abac")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(a|b)*c"),
                LvalueRef::bind(__tmp_162.as_pointer()),
                128 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_163: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_163 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(ab|a)(bc|c)?"),
                LvalueRef::bind(__tmp_163.as_pointer()),
                64 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_164: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_164 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(ab|a)(bc|c)?"),
                LvalueRef::bind(__tmp_164.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_165: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_165 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"AB\t")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"\\x41\\u0042\\t"),
                LvalueRef::bind(__tmp_165.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_166: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_166 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"A")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"\\cA"),
                LvalueRef::bind(__tmp_166.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_167: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_167 = Rc::new(RefCell::new({
                    let mut __v = Vec::with_capacity((3_usize) + 1);
                    (Ptr::<i8>::from_string_literal(b"a\0b"))
                        .with_slice(3_usize, |__s| __v.extend_from_slice(__s));
                    __v.push(0);
                    __v
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"\\0"),
                LvalueRef::bind(__tmp_167.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_168: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_168 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"."),
                LvalueRef::bind(__tmp_168.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_169: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_169 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"."),
                LvalueRef::bind(__tmp_169.as_pointer()),
                64 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_170: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_170 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b""),
                LvalueRef::bind(__tmp_170.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_171: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_171 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a||b"),
                LvalueRef::bind(__tmp_171.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_172: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_172 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"()"),
                LvalueRef::bind(__tmp_172.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_173: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_173 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"$"),
                LvalueRef::bind(__tmp_173.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_174: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_174 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"baa")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a*"),
                LvalueRef::bind(__tmp_174.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_175: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_175 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"^a"),
                LvalueRef::bind(__tmp_175.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                1 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_176: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_176 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a$"),
                LvalueRef::bind(__tmp_176.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                2 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_177: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_177 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"\\ba"),
                LvalueRef::bind(__tmp_177.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                4 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_178: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_178 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"a*"),
                LvalueRef::bind(__tmp_178.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                32 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_179: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_179 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"b"),
                LvalueRef::bind(__tmp_179.as_pointer()),
                16 as std_regex_constants_syntax_option_type,
                64 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_180: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_180 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            show_124(
                Ptr::<i8>::from_string_literal(b"(a)(b)"),
                LvalueRef::bind(__tmp_180.as_pointer()),
                2 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_182: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..39).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_181: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
            __tmp_181 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_182 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Ptr::<i8>::from_string_literal(b"("),
                        Ptr::<i8>::from_string_literal(b")"),
                        Ptr::<i8>::from_string_literal(b"a)"),
                        Ptr::<i8>::from_string_literal(b"(a"),
                        Ptr::<i8>::from_string_literal(b"*a"),
                        Ptr::<i8>::from_string_literal(b"+"),
                        Ptr::<i8>::from_string_literal(b"a**"),
                        Ptr::<i8>::from_string_literal(b"a{"),
                        Ptr::<i8>::from_string_literal(b"a{1"),
                        Ptr::<i8>::from_string_literal(b"a{x}"),
                        Ptr::<i8>::from_string_literal(b"a{2,1}"),
                        Ptr::<i8>::from_string_literal(b"a{,2}"),
                        Ptr::<i8>::from_string_literal(b"["),
                        Ptr::<i8>::from_string_literal(b"[a"),
                        Ptr::<i8>::from_string_literal(b"[b-a]"),
                        Ptr::<i8>::from_string_literal(b"[a-\\d]"),
                        Ptr::<i8>::from_string_literal(b"[\\d-z]"),
                        Ptr::<i8>::from_string_literal(b"[[:foo:]]"),
                        Ptr::<i8>::from_string_literal(b"[[:alpha"),
                        Ptr::<i8>::from_string_literal(b"[[.foo.]]"),
                        Ptr::<i8>::from_string_literal(b"[[=foo=]]"),
                        Ptr::<i8>::from_string_literal(b"\\"),
                        Ptr::<i8>::from_string_literal(b"\\1"),
                        Ptr::<i8>::from_string_literal(b"(a\\1)"),
                        Ptr::<i8>::from_string_literal(b"(?<a)"),
                        Ptr::<i8>::from_string_literal(b"(?"),
                        Ptr::<i8>::from_string_literal(b"\\xZ1"),
                        Ptr::<i8>::from_string_literal(b"\\u12"),
                        Ptr::<i8>::from_string_literal(b"\\c"),
                        Ptr::<i8>::from_string_literal(b"a{99999999999}"),
                        Ptr::<i8>::from_string_literal(b"[["),
                        Ptr::<i8>::from_string_literal(b"x{70000}{2}"),
                        Ptr::<i8>::from_string_literal(b"a??"),
                        Ptr::<i8>::from_string_literal(b"a{2}{3}"),
                        Ptr::<i8>::from_string_literal(b"|"),
                        Ptr::<i8>::from_string_literal(b"(|a)"),
                        Ptr::<i8>::from_string_literal(b"]"),
                        Ptr::<i8>::from_string_literal(b"}"),
                        Ptr::<i8>::from_string_literal(b"{1}"),
                    ])))
                )
                .decay(),
                39
            )))
        );
        let __begin1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut bad: Ptr<i8> = (*__begin1.borrow()).read();
            {
                temporary!(__tmp_183: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_183 = Rc::new(RefCell::new({
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"aaaaaa")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    show_124(
                        (bad).clone(),
                        LvalueRef::bind(__tmp_183.as_pointer()),
                        16 as std_regex_constants_syntax_option_type,
                        0 as std_regex_constants_match_flag_type,
                    )
                }
            };
        }
    }
    {
        temporary!(__tmp_185: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..9).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_184: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
            __tmp_184 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_185 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Ptr::<i8>::from_string_literal(b"[a-b-c]"),
                        Ptr::<i8>::from_string_literal(b"[--0]"),
                        Ptr::<i8>::from_string_literal(b"\\("),
                        Ptr::<i8>::from_string_literal(b"\\q"),
                        Ptr::<i8>::from_string_literal(b"a{1a}"),
                        Ptr::<i8>::from_string_literal(b"\\)"),
                        Ptr::<i8>::from_string_literal(b"*a"),
                        Ptr::<i8>::from_string_literal(b"(*a)"),
                        Ptr::<i8>::from_string_literal(b"a\\{1"),
                    ])))
                )
                .decay(),
                9
            )))
        );
        let __begin1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut bad: Ptr<i8> = (*__begin1.borrow()).read();
            {
                temporary!(__tmp_186: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_186 = Rc::new(RefCell::new({
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"b-0(q*a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    show_124(
                        (bad).clone(),
                        LvalueRef::bind(__tmp_186.as_pointer()),
                        32 as std_regex_constants_syntax_option_type,
                        0 as std_regex_constants_match_flag_type,
                    )
                }
            };
            {
                temporary!(__tmp_187: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_187 = Rc::new(RefCell::new({
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"b-0(q*a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    show_124(
                        (bad).clone(),
                        LvalueRef::bind(__tmp_187.as_pointer()),
                        64 as std_regex_constants_syntax_option_type,
                        0 as std_regex_constants_match_flag_type,
                    )
                }
            };
            {
                temporary!(__tmp_188: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_188 = Rc::new(RefCell::new({
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"b-0(q*a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    show_124(
                        (bad).clone(),
                        LvalueRef::bind(__tmp_188.as_pointer()),
                        128 as std_regex_constants_syntax_option_type,
                        0 as std_regex_constants_match_flag_type,
                    )
                }
            };
        }
    }
    match ::libcc2rs::catch::<()>(&["St11regex_error"], || {
        object!(
            r,
            std_basic_regex_char__std_regex_traits_char__::constructor_2(
                Ptr::<i8>::from_string_literal(b"a"),
                {
                    operator_bitor_30(
                        32 as std_regex_constants_syntax_option_type,
                        128 as std_regex_constants_syntax_option_type,
                    )
                }
            )
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_regex_error>>("St11regex_error") {
                let e: Ptr<std_regex_error> = (__thrown).clone();
                printf!(b"%s\n", {
                    std_runtime_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
pub fn advance_by_125(
    it: LvalueRef<RandomAccessIterator<i8>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_126(it: LvalueRef<Ptr<i8>>, mut n: i64, _a2: RandomAccessIteratorTag) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let _ptr = it.clone();
        _ptr.write(_ptr.read() + n)
    };
}
pub fn advance_by_127(it: LvalueRef<Ptr<i32>>, mut n: i64, _a2: RandomAccessIteratorTag) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let _ptr = it.clone();
        _ptr.write(_ptr.read() + n)
    };
}
pub fn advance_128(it: LvalueRef<RandomAccessIterator<i8>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_125(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_129(it: LvalueRef<Ptr<i8>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_126(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_130(it: LvalueRef<Ptr<i32>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_127(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn distance_between_131(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_between_132(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return (last - first) as i64 as isize;
}
pub fn distance_between_133(
    mut first: Ptr<i32>,
    mut last: Ptr<i32>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return (last - first) as i64 as isize;
}
pub fn distance_105(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_189: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_190: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_189,
                Constructor::construct(
                    __tmp_189.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_190,
                Constructor::construct(
                    __tmp_190.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_131(
                ParameterObject::bind(__tmp_189.as_pointer()),
                ParameterObject::bind(__tmp_190.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn distance_119(mut first: Ptr<i8>, mut last: Ptr<i8>) -> isize {
    return { distance_between_132(first, last, RandomAccessIteratorTag) };
}
pub fn distance_121(mut first: Ptr<i32>, mut last: Ptr<i32>) -> isize {
    return { distance_between_133(first, last, RandomAccessIteratorTag) };
}
pub fn next_110(
    __return: Ptr<RandomAccessIterator<i8>>,
    it: ParameterObject<RandomAccessIterator<i8>>,
    mut n: isize,
) {
    let it = it.as_pointer();
    {
        advance_128(LvalueRef::bind((it).clone()), n as i64)
    };
    Constructor::construct(__return.clone(), (((it).clone()).bind_rvalue(),));
    return;
}
pub fn next_112(it: Ptr<i8>, mut n: isize) -> Ptr<i8> {
    let it: Value<Ptr<i8>> = Rc::new(RefCell::new(it));
    {
        advance_129(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn next_114(it: Ptr<i32>, mut n: isize) -> Ptr<i32> {
    let it: Value<Ptr<i32>> = Rc::new(RefCell::new(it));
    {
        advance_130(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn allocator_max_size_134(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_135(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_136(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub fn allocator_max_size_137(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_138(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(184usize as u64)
        as usize;
}
pub fn allocator_max_size_139(
    _a0: LvalueRef<
        Const<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(16usize as u64)
        as usize;
}
pub fn allocator_max_size_140(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_141(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub fn allocator_max_size_142(_a0: LvalueRef<Const<CxxAllocator<i8>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i8>() as u64) as usize;
}
pub fn allocator_max_size_143(_a0: LvalueRef<Const<CxxAllocator<u32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u32>() as u64) as usize;
}
pub fn allocator_max_size_144(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_145(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_146(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_state>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_max_size_147(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(184usize as u64)
        as usize;
}
pub fn allocator_max_size_148(_a0: LvalueRef<Const<CxxAllocator<u64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u64>() as u64) as usize;
}
pub fn allocator_max_size_149(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_char_ptr_>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_150(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_151(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_max_size_152(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_153(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_154(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_max_size_155(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_construct_156(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_157(
    _a0: LvalueRef<CxxAllocator<i8>>,
    mut object: Ptr<i8>,
    args: RvalueRef<i8>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i8>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_158(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: RvalueRef<Vec<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn allocator_construct_159(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: Ptr<u32>,
    args: LvalueRef<Const<u32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_160(
    _a0: LvalueRef<CxxAllocator<i8>>,
    mut object: Ptr<i8>,
    args: LvalueRef<Const<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i8>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_161(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: Ptr<bool>,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_162(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_163(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_164(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    args: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            __p.clone(),
            LvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_165(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut object: Ptr<std___cpp2rust_regex_state>,
    args: LvalueRef<Const<std___cpp2rust_regex_state>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std___cpp2rust_regex_state>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_166(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut object: Ptr<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
    args: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_regex_matcher_std_regex_traits_char__>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_167(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut object: Ptr<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
    args: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>();
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_3(
            __p.clone(),
            LvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_168(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: Ptr<i64>,
    args: LvalueRef<Const<i64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_169(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: Ptr<u64>,
    args: LvalueRef<Const<u64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_170(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    mut object: Ptr<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>,
    args: LvalueRef<Const<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_171(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut object: Ptr<std_sub_match_const_char_ptr_>,
    args: LvalueRef<Const<std_sub_match_const_char_ptr_>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_sub_match_const_char_ptr_>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_172(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut object: Ptr<std_sub_match_const_wchar_t_ptr_>,
    args: LvalueRef<Const<std_sub_match_const_wchar_t_ptr_>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_sub_match_const_wchar_t_ptr_>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_173(
    _a0: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut object: Ptr<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
    args: LvalueRef<
        Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___>,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_174(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >();
        (__p.clone()).write(<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >::default() ) ;
        __p
    };
}
pub fn allocator_construct_175(_a0: LvalueRef<CxxAllocator<i64>>, mut object: Ptr<i64>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(0_i64);
        __p
    };
}
pub fn allocator_construct_176(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn allocator_construct_177(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >,
    args: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_178(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >,
    args: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_179(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_180(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: Ptr<u32>,
    args: RvalueRef<u32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_181(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: Ptr<bool>,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_182(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_183(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_184(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut object: Ptr<std___cpp2rust_regex_state>,
    args: RvalueRef<std___cpp2rust_regex_state>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std___cpp2rust_regex_state>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_185(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut object: Ptr<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
    args: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_regex_matcher_std_regex_traits_char__>();
        std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_4(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_186(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut object: Ptr<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
    args: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>();
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_4(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_187(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: Ptr<i64>,
    args: RvalueRef<i64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_188(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: Ptr<u64>,
    args: RvalueRef<u64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_189(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    mut object: Ptr<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>,
    args: RvalueRef<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_190(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut object: Ptr<std_sub_match_const_char_ptr_>,
    args: RvalueRef<std_sub_match_const_char_ptr_>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_sub_match_const_char_ptr_>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_191(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut object: Ptr<std_sub_match_const_wchar_t_ptr_>,
    args: RvalueRef<std_sub_match_const_wchar_t_ptr_>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_sub_match_const_wchar_t_ptr_>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_192(
    _a0: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut object: Ptr<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
    args: RvalueRef<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_193(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >,
    args: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_194(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >,
    args: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_195(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture >();
        (__p.clone()).write(<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture >::default() ) ;
        __p
    };
}
pub fn allocator_construct_196(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_197(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_198(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture >();
        (__p.clone()).write(<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture >::default() ) ;
        __p
    };
}
pub fn allocator_construct_199(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture>,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_200(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame>,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_201(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    args: RvalueRef<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_202(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    args: RvalueRef<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_203(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
    args: RvalueRef<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_204(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
    args: RvalueRef<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_destroy_205(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_206(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_207(_a0: LvalueRef<CxxAllocator<i64>>, mut object: Ptr<i64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_208(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_209(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut object: Ptr<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_210(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    mut object: Ptr<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_211(
    _a0: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut object: Ptr<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_212(_a0: LvalueRef<CxxAllocator<bool>>, mut object: Ptr<bool>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_213(_a0: LvalueRef<CxxAllocator<i8>>, mut object: Ptr<i8>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_214(_a0: LvalueRef<CxxAllocator<u32>>, mut object: Ptr<u32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_215(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_216(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
) {
    let _a0 = _a0.as_pointer();
    {
        <std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ as Destructible>::destroy ( LvalueRef::bind((object ).clone()) , )
    };
}
pub fn allocator_destroy_217(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut object: Ptr<std___cpp2rust_regex_state>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_218(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut object: Ptr<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_219(_a0: LvalueRef<CxxAllocator<u64>>, mut object: Ptr<u64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_220(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut object: Ptr<std_sub_match_const_char_ptr_>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_221(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut object: Ptr<std_sub_match_const_wchar_t_ptr_>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_222(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_223(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_224(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_225(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_226(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
) {
    let _a0 = _a0.as_pointer();
}
pub fn throwing_allocator_allocate_227(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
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
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_229(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(32usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(32usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_230(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i64> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i64>() as u64)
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
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i64>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}pub fn throwing_allocator_allocate_231 ( self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >, mut n : usize , mut _a2 : AnyPtr , ) -> Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >{
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(24usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn throwing_allocator_allocate_232(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_matcher_std_regex_traits_char__> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(184usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(184usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn throwing_allocator_allocate_233(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence> {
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
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn throwing_allocator_allocate_234(
    self_: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(24usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    > as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_235(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<bool> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<bool>() as u64)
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
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<bool>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_236(
    self_: LvalueRef<CxxAllocator<i8>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i8> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i8>() as u64)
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
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i8>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<i8> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_237(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u32> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<u32>() as u64)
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
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<u32>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_238(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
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
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_239(
    self_: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(32usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(32usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    > as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_240(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_state> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(40usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(40usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<std___cpp2rust_regex_state> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn throwing_allocator_allocate_241(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(184usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(184usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn throwing_allocator_allocate_242(
    self_: LvalueRef<CxxAllocator<u64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u64> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<u64>() as u64)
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
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<u64>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<u64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_243(
    self_: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_sub_match_const_char_ptr_> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(24usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<std_sub_match_const_char_ptr_> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn throwing_allocator_allocate_244(
    self_: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_sub_match_const_wchar_t_ptr_> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(24usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<std_sub_match_const_wchar_t_ptr_> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}pub fn throwing_allocator_allocate_245 ( self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >, mut n : usize , mut _a2 : AnyPtr , ) -> Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >{
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(40usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(40usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn throwing_allocator_allocate_246(
    self_: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(24usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
    > as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_247(
    self_: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(24usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    > as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_248(
    self_: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(40usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(40usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
    > as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_249(
    self_: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(40usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(40usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    > as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing___throw_length_error_11(mut what: Ptr<i8>) {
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
pub fn throwing___throw_out_of_range_9(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_228() {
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
pub fn throwing___throw_bad_array_new_length_250() {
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
pub fn checked_array_size_10(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_250()
        };
    }
    if ((n as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_228()
        };
    }
    return n;
}
pub fn allocator_operator_EqualEqual_251(
    _a0: LvalueRef<Const<CxxAllocator<i8>>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_252(
    _a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_253(
    _a0: LvalueRef<Const<CxxAllocator<u32>>>,
    _a1: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_254(
    _a0: LvalueRef<Const<CxxAllocator<bool>>>,
    _a1: LvalueRef<Const<CxxAllocator<bool>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_255(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_256(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_257(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_state>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_state>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_258(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_259(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_260(
    _a0: LvalueRef<
        Const<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    >,
    _a1: LvalueRef<
        Const<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    >,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_261(
    _a0: LvalueRef<Const<CxxAllocator<u64>>>,
    _a1: LvalueRef<Const<CxxAllocator<u64>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_262(
    _a0: LvalueRef<Const<CxxAllocator<i64>>>,
    _a1: LvalueRef<Const<CxxAllocator<i64>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_263(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_char_ptr_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_sub_match_const_char_ptr_>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_264(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_265(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_266(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_267(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_268(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_269(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn basic_string_construct_72(
    __return: Ptr<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __tmp_191 = {
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .const_cast()
                        .read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_191);
                    (*__b0).push(0)
                })
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_construct_270(
    __return: Ptr<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __tmp_192 = {
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_192);
                    (*__b0).push(0)
                })
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_assign_80(
    self_: LvalueRef<Vec<i8>>,
    mut n: usize,
    mut c: i8,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    self_.with_mut(|__b0| {
        (*__b0).clear();
        (*__b0).push(0)
    });
    return LvalueRef::bind({
        let mut __tmp_193 = { n };
        let mut __tmp_194 = { c };
        self_.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + (__tmp_193), __tmp_194);
            (*__b0).push(0);
            (self_).clone()
        })
    });
}
pub fn basic_string_assign_82(
    self_: LvalueRef<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) -> LvalueRef<Vec<i8>> {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        temporary!(__tmp_196: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_197: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_198: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_195: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            self_.write(
                (temporary!(__tmp_195, {
                    temporary!(
                        __tmp_196,
                        Constructor::construct(
                            __tmp_196.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_197,
                        Constructor::construct(
                            __tmp_197.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(__tmp_198 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                    basic_string_construct_270(
                        __tmp_195.as_pointer(),
                        ParameterObject::bind(__tmp_196.as_pointer()),
                        ParameterObject::bind(__tmp_197.as_pointer()),
                        LvalueRef::bind(__tmp_198.as_pointer()),
                    )
                }))
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            );
            (self_).clone()
        }
    });
}
pub fn char_traits_lt_8(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { a.read() } < { b.read() };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn check_memory_of_vector_271(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i64>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
}
pub fn check_memory_of_vector_272(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
}
pub fn check_memory_of_vector_273(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
}
pub fn check_memory_of_vector_274(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
}
pub fn check_memory_of_vector_275(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_228()
        };
    }
}
pub fn throwing_vector_construct_115(
    __return: Ptr< CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
) {
    let allocator = allocator.const_cast();
    if n > ((9223372036854775807_usize as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_length_error_11(Ptr::<i8>::from_string_literal(
                b"cannot create std::vector larger than max_size()",
            ))
        };
    }
    ({ check_memory_of_vector_272(n) });
    CxxVector::construct(__return.clone(), (n,));
    return;
}
pub fn throwing_vector_construct_116(
    __return: Ptr<CxxVector<i64>>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<i64>>>,
) {
    let allocator = allocator.const_cast();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i64>() as u64)
        as usize)
    {
        {
            throwing___throw_length_error_11(Ptr::<i8>::from_string_literal(
                b"cannot create std::vector larger than max_size()",
            ))
        };
    }
    ({ check_memory_of_vector_271(n) });
    CxxVector::construct(__return.clone(), (n,));
    return;
}
pub fn throwing_vector_construct_117(
    __return: Ptr<CxxVector<i32>>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
        as usize)
    {
        {
            throwing___throw_length_error_11(Ptr::<i8>::from_string_literal(
                b"cannot create std::vector larger than max_size()",
            ))
        };
    }
    ({ check_memory_of_vector_273(n) });
    CxxVector::construct(__return.clone(), (n,));
    return;
}
pub fn throwing_vector_construct_118(
    __return: Ptr<
        CxxVector<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut n: usize,
    allocator: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
) {
    let allocator = allocator.const_cast();
    if n > ((9223372036854775807_usize as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_length_error_11(Ptr::<i8>::from_string_literal(
                b"cannot create std::vector larger than max_size()",
            ))
        };
    }
    ({ check_memory_of_vector_274(n) });
    CxxVector::construct(__return.clone(), (n,));
    return;
}
pub fn throwing_vector_construct_120(
    __return: Ptr<
        CxxVector<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut n: usize,
    allocator: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
) {
    let allocator = allocator.const_cast();
    if n > ((9223372036854775807_usize as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_length_error_11(Ptr::<i8>::from_string_literal(
                b"cannot create std::vector larger than max_size()",
            ))
        };
    }
    ({ check_memory_of_vector_275(n) });
    CxxVector::construct(__return.clone(), (n,));
    return;
}
pub fn throwing_vector_resize_81(
    self_: LvalueRef<CxxVector<i64>>,
    mut n: usize,
    value: LvalueRef<Const<i64>>,
) {
    let self_ = self_.as_pointer();
    let value = value.const_cast();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        {
            throwing___throw_length_error_11(Ptr::<i8>::from_string_literal(
                b"vector::_M_fill_insert",
            ))
        };
    }
    ({ check_memory_of_vector_271(n) });
    CxxVector::resize_value(((self_).clone()).bind_lvalue(), n, value.read());
}
impl Swappable for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    type IndirectionResult = LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    >;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    > {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_8(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        Self::operator_post_inc_9(LvalueRef::bind((a).clone()), __return.clone(), 0);
    }
}
impl Swappable for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    type IndirectionResult = LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    >;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    > {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_8(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        Self::operator_post_inc_9(LvalueRef::bind((a).clone()), __return.clone(), 0);
    }
}
impl Swappable for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type IndirectionResult = LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >>; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >> { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_8 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); Self :: operator_post_inc_9 ( LvalueRef::bind((a ).clone()) , __return.clone() , 0 , ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_regex_state {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_matcher_std_regex_traits_char__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_3(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_compiler_std_regex_traits_char___sequence
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_sub_match_const_char_ptr_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_sub_match_const_wchar_t_ptr_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<()> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { fn construct ( __return: Ptr< Self > , __args: () ) { let () = __args; __return .write ( <Self >::default() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( { ( *args.upgrade().deref()  ).clone() } ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_regex_state {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_regex_matcher_std_regex_traits_char__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_4(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_4(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_compiler_std_regex_traits_char___sequence
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_sub_match_const_char_ptr_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_sub_match_const_wchar_t_ptr_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__::constructor_6(__return.clone(), RvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<()>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture
{
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<()>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture
{
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_std___cpp2rust_regex_automaton_std_regex_traits_char___ {}
libcc2rs::foreign_struct!(std_is_array_std___cpp2rust_regex_automaton_std_regex_traits_char___);
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = npos_4.with(|_| ());
    let _ = icase_17.with(|_| ());
    let _ = nosubs_18.with(|_| ());
    let _ = collate_19.with(|_| ());
    let _ = ECMAScript_20.with(|_| ());
    let _ = basic_21.with(|_| ());
    let _ = extended_22.with(|_| ());
    let _ = awk_23.with(|_| ());
    let _ = grep_24.with(|_| ());
    let _ = egrep_25.with(|_| ());
    let _ = multiline_26.with(|_| ());
    let _ = __multiline_27.with(|_| ());
    let _ = __polynomial_28.with(|_| ());
    let _ = match_default_31.with(|_| ());
    let _ = match_not_bol_32.with(|_| ());
    let _ = match_not_eol_33.with(|_| ());
    let _ = match_not_bow_34.with(|_| ());
    let _ = match_not_eow_35.with(|_| ());
    let _ = match_not_null_36.with(|_| ());
    let _ = match_continuous_37.with(|_| ());
    let _ = match_prev_avail_38.with(|_| ());
    let _ = format_default_39.with(|_| ());
    let _ = error_collate_45.with(|_| ());
    let _ = error_ctype_46.with(|_| ());
    let _ = error_escape_47.with(|_| ());
    let _ = error_backref_48.with(|_| ());
    let _ = error_brack_49.with(|_| ());
    let _ = error_paren_50.with(|_| ());
    let _ = error_brace_51.with(|_| ());
    let _ = error_badbrace_52.with(|_| ());
    let _ = error_range_53.with(|_| ());
    let _ = error_space_54.with(|_| ());
    let _ = error_badrepeat_55.with(|_| ());
    let _ = error_complexity_56.with(|_| ());
    let _ = error_stack_57.with(|_| ());
    let _ = upper_59.with(|_| ());
    let _ = lower_60.with(|_| ());
    let _ = alpha_61.with(|_| ());
    let _ = digit_62.with(|_| ());
    let _ = xdigit_63.with(|_| ());
    let _ = space_64.with(|_| ());
    let _ = print_65.with(|_| ());
    let _ = graph_66.with(|_| ());
    let _ = cntrl_67.with(|_| ());
    let _ = punct_68.with(|_| ());
    let _ = alnum_69.with(|_| ());
    let _ = blank_70.with(|_| ());
    let _ = underscore_71.with(|_| ());
}
